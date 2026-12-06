//! Canlı yayın (RTMP / RTMPS) çıkışı.
//!
//! Kayıt hattındaki (`recorder::screen_loop`) bitmiş kareler ayrı bir ffmpeg sürecine
//! aktarılır; kayıt dosyasına yazma akışı bundan etkilenmez. Yayın bağlantısı koparsa
//! kayıt devam eder, yalnızca yayın durur ve durum mesajı güncellenir.
use crate::model::StreamConfig;
use crate::util;
use std::fs::File;
use std::io::Write;
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

/// Arayüzün okuduğu canlı yayın durumu.
#[derive(Default)]
pub struct LiveState {
    pub live: AtomicBool,
    pub sent: AtomicU64,
    pub dropped: AtomicU64,
    pub message: Mutex<String>,
}

impl LiveState {
    pub fn reset(&self) {
        self.live.store(false, Ordering::SeqCst);
        self.sent.store(0, Ordering::SeqCst);
        self.dropped.store(0, Ordering::SeqCst);
        self.set_message("");
    }

    pub fn set_message(&self, m: impl Into<String>) {
        if let Ok(mut s) = self.message.lock() {
            *s = m.into();
        }
    }

    pub fn message(&self) -> String {
        self.message.lock().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn is_live(&self) -> bool {
        self.live.load(Ordering::SeqCst)
    }
}

/// Sunucu adresi + yayın anahtarından tam adresi üretir.
pub fn build_url(c: &StreamConfig) -> Result<String, String> {
    let base = c.server_url.trim();
    if base.is_empty() {
        return Err("Yayın sunucu adresi boş.".into());
    }
    let lower = base.to_lowercase();
    if !(lower.starts_with("rtmp://") || lower.starts_with("rtmps://")) {
        return Err("Sunucu adresi rtmp:// veya rtmps:// ile başlamalıdır.".into());
    }
    let key = c.key.trim();
    if key.is_empty() {
        return Err("Yayın anahtarı (stream key) boş.".into());
    }
    Ok(format!("{}/{}", base.trim_end_matches('/'), key))
}

/// Günlük metninden yayın anahtarını / adresi gizler.
fn sanitize(text: &str, c: &StreamConfig) -> String {
    let mut t = text.to_string();
    let key = c.key.trim();
    if !key.is_empty() {
        t = t.replace(key, "***");
    }
    t
}

pub struct Streamer {
    tx: Option<mpsc::SyncSender<Vec<u8>>>,
    handle: Option<std::thread::JoinHandle<()>>,
    state: Arc<LiveState>,
}

impl Streamer {
    /// Yayın ffmpeg'ini başlatır. `audio`: dshow ses cihazı adı (None → sessiz ses izi).
    pub fn start(
        c: &StreamConfig,
        w: u32,
        h: u32,
        fps: u32,
        audio: Option<String>,
        state: Arc<LiveState>,
    ) -> Result<Streamer, String> {
        let url = build_url(c)?;
        let fps = fps.clamp(10, 60);
        let bitrate = c.bitrate.clamp(500, 20000);
        let gop = (fps * 2).to_string();

        let mut args: Vec<String> = vec![
            "-hide_banner".into(),
            "-loglevel".into(),
            "error".into(),
            "-f".into(),
            "rawvideo".into(),
            "-pix_fmt".into(),
            "bgr24".into(),
            "-s".into(),
            format!("{w}x{h}"),
            "-use_wallclock_as_timestamps".into(),
            "1".into(),
            "-i".into(),
            "pipe:0".into(),
        ];
        match audio.as_ref() {
            Some(name) => {
                for a in ["-f", "dshow", "-rtbufsize", "64M", "-i"] {
                    args.push(a.to_string());
                }
                args.push(format!("audio={name}"));
            }
            None => {
                for a in ["-f", "lavfi", "-i", "anullsrc=r=44100:cl=stereo"] {
                    args.push(a.to_string());
                }
            }
        }
        let vf = if c.height > 0 && c.height < h {
            format!("scale=-2:{},format=yuv420p", c.height)
        } else {
            "scale=trunc(iw/2)*2:trunc(ih/2)*2,format=yuv420p".to_string()
        };
        let enc: Vec<String> = vec![
            "-map".into(),
            "0:v:0".into(),
            "-map".into(),
            "1:a:0".into(),
            "-vf".into(),
            vf,
            "-r".into(),
            fps.to_string(),
            "-c:v".into(),
            "libx264".into(),
            "-preset".into(),
            "veryfast".into(),
            "-tune".into(),
            "zerolatency".into(),
            "-b:v".into(),
            format!("{bitrate}k"),
            "-maxrate".into(),
            format!("{bitrate}k"),
            "-bufsize".into(),
            format!("{}k", bitrate * 2),
            "-g".into(),
            gop.clone(),
            "-keyint_min".into(),
            gop,
            "-sc_threshold".into(),
            "0".into(),
            "-c:a".into(),
            "aac".into(),
            "-b:a".into(),
            "128k".into(),
            "-ar".into(),
            "44100".into(),
            "-ac".into(),
            "2".into(),
            "-f".into(),
            "flv".into(),
            url,
        ];
        args.extend(enc);

        let log_path = util::unique_temp("log");
        let log = File::create(&log_path).ok();
        let mut child: Child = util::ffmpeg()
            .args(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(log.map(Stdio::from).unwrap_or_else(Stdio::null))
            .spawn()
            .map_err(|_| "FFmpeg başlatılamadı. FFmpeg'in PATH'te olduğundan emin olun.".to_string())?;

        // Bağlantı / parametre hataları genellikle ilk saniyelerde ortaya çıkar.
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_millis(1500) {
            if let Ok(Some(_)) = child.try_wait() {
                let text = std::fs::read_to_string(&log_path).unwrap_or_default();
                let _ = std::fs::remove_file(&log_path);
                let tail = util::last_error_lines(&sanitize(&text, c), 6);
                return Err(if tail.is_empty() {
                    "Yayın sunucusuna bağlanılamadı.".into()
                } else {
                    format!("Yayın sunucusuna bağlanılamadı:\n{tail}")
                });
            }
            std::thread::sleep(Duration::from_millis(100));
        }

        let Some(mut stdin) = child.stdin.take() else {
            let _ = child.kill();
            return Err("Yayın girişi açılamadı.".into());
        };
        let (tx, rx) = mpsc::sync_channel::<Vec<u8>>(4);
        state.reset();
        state.live.store(true, Ordering::SeqCst);
        let st = state.clone();
        let cfg = c.clone();
        let handle = std::thread::spawn(move || {
            let mut broken = false;
            while let Ok(frame) = rx.recv() {
                if stdin.write_all(&frame).is_err() {
                    broken = true;
                    break;
                }
                st.sent.fetch_add(1, Ordering::Relaxed);
            }
            drop(stdin);
            // ffmpeg kapanırken en fazla 4 sn bekle
            if broken {
                st.live.store(false, Ordering::SeqCst);
            }
            let t = Instant::now();
            let mut exit_ok = false;
            while t.elapsed() < Duration::from_secs(4) {
                match child.try_wait() {
                    Ok(Some(s)) => {
                        exit_ok = s.success();
                        break;
                    }
                    Ok(None) => std::thread::sleep(Duration::from_millis(100)),
                    Err(_) => break,
                }
            }
            if child.try_wait().ok().flatten().is_none() {
                let _ = child.kill();
                let _ = child.wait();
            }
            if !exit_ok && broken && st.message().is_empty() {
                let text = std::fs::read_to_string(&log_path).unwrap_or_default();
                let tail = util::last_error_lines(&sanitize(&text, &cfg), 4);
                st.set_message(if tail.is_empty() {
                    "Yayın bağlantısı koptu.".to_string()
                } else {
                    format!("Yayın bağlantısı koptu:\n{tail}")
                });
            }
            let _ = std::fs::remove_file(&log_path);
            st.live.store(false, Ordering::SeqCst);
        });
        Ok(Streamer {
            tx: Some(tx),
            handle: Some(handle),
            state,
        })
    }

    /// Kareyi yayın kuyruğuna koyar; kuyruk doluysa kareyi atlar (yayın gecikmesin).
    pub fn send(&self, frame: &[u8]) {
        let Some(tx) = self.tx.as_ref() else { return };
        if !self.state.is_live() {
            return;
        }
        match tx.try_send(frame.to_vec()) {
            Ok(()) => {}
            Err(mpsc::TrySendError::Full(_)) => {
                self.state.dropped.fetch_add(1, Ordering::Relaxed);
            }
            Err(mpsc::TrySendError::Disconnected(_)) => {}
        }
    }
}

impl Drop for Streamer {
    fn drop(&mut self) {
        // kanalı kapat → yazma iş parçacığı ffmpeg'i düzgünce sonlandırır
        self.tx.take();
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
        self.state.live.store(false, Ordering::SeqCst);
    }
}
