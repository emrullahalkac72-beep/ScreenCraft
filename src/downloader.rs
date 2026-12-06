//! Video indirme modülü: YouTube ve benzeri sitelerden `yt-dlp` aracıyla indirir.
//! `yt-dlp` uygulamaya gömülü değildir; `~/.screencraft/bin`, uygulama klasörü
//! veya PATH içinden bulunur (ffmpeg gibi harici araç).
use crate::util;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

const YTDLP_URL: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe";

/// Video kalite seçenekleri (yükseklik); 0 = en iyi.
pub const HEIGHTS: [u32; 8] = [0, 2160, 1440, 1080, 720, 480, 360, 240];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    /// En fazla bu yükseklik; 0 = en iyi.
    Video(u32),
    Mp3,
    M4a,
}

impl Quality {
    pub fn label(self) -> String {
        match self {
            Quality::Video(0) => "En iyi kalite (MP4)".into(),
            Quality::Video(2160) => "2160p – 4K (MP4)".into(),
            Quality::Video(1440) => "1440p – 2K (MP4)".into(),
            Quality::Video(h) => format!("{h}p (MP4)"),
            Quality::Mp3 => "Yalnız ses – MP3".into(),
            Quality::M4a => "Yalnız ses – M4A".into(),
        }
    }
    /// Dosya adı eki: farklı kaliteler birbirinin üzerine yazılmasın.
    fn tag(self) -> String {
        match self {
            Quality::Video(0) => "best".into(),
            Quality::Video(h) => format!("{h}p"),
            Quality::Mp3 | Quality::M4a => "ses".into(),
        }
    }
    pub fn is_audio(self) -> bool {
        matches!(self, Quality::Mp3 | Quality::M4a)
    }
}

#[derive(Clone, Debug, Default)]
pub struct VideoInfo {
    pub url: String,
    pub title: String,
    pub duration: f64,
    /// Kaynakta bulunan video yükseklikleri (büyükten küçüğe).
    pub heights: Vec<u32>,
}

#[derive(Debug)]
pub enum Event {
    Progress {
        percent: f32,
        speed: String,
        eta: String,
    },
    Stage(String),
    Info(Result<VideoInfo, String>),
    Done(Result<String, String>),
    Tool(Result<String, String>),
}

/// Çalışan işlemi iptal edebilmek için paylaşılan durum.
#[derive(Clone, Default)]
pub struct Cancel {
    flag: Arc<AtomicBool>,
    pid: Arc<Mutex<Option<u32>>>,
}

impl Cancel {
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
        if let Ok(p) = self.pid.lock() {
            if let Some(pid) = *p {
                kill_tree(pid);
            }
        }
    }
    pub fn cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }
    fn set_pid(&self, pid: Option<u32>) {
        if let Ok(mut p) = self.pid.lock() {
            *p = pid;
        }
    }
}

/// yt-dlp alt süreçler (ffmpeg vb.) başlattığı için tüm süreç ağacı kapatılır.
fn kill_tree(pid: u32) {
    #[cfg(windows)]
    {
        let _ = util::cmd("taskkill")
            .args(["/T", "/F", "/PID", &pid.to_string()])
            .output();
    }
    #[cfg(not(windows))]
    {
        let _ = util::cmd("kill")
            .args(["-KILL", "--", &format!("-{pid}")])
            .output();
    }
}

pub fn bin_dir() -> PathBuf {
    util::home_dir().join(".screencraft").join("bin")
}

fn exe_name(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

fn works(program: &str, arg: &str) -> Option<String> {
    let out = util::cmd(program)
        .arg(arg)
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .to_string(),
    )
}

/// yt-dlp yolu ve sürümü.
pub fn find_ytdlp() -> Option<(String, String)> {
    let exe = exe_name("yt-dlp");
    let mut candidates: Vec<PathBuf> = vec![bin_dir().join(&exe)];
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
    {
        candidates.push(dir.join(&exe));
    }
    for c in candidates {
        if c.is_file() {
            let p = c.to_string_lossy().to_string();
            if let Some(v) = works(&p, "--version") {
                return Some((p, v));
            }
        }
    }
    works("yt-dlp", "--version").map(|v| ("yt-dlp".to_string(), v))
}

/// YouTube için gereken JavaScript çalıştırıcısı. Dönüş: (ad, ek argümanlar).
pub fn js_runtime() -> Option<(&'static str, Vec<String>)> {
    let local = bin_dir().join(exe_name("deno"));
    if local.is_file() {
        return Some((
            "Deno",
            vec![
                "--js-runtimes".into(),
                format!("deno:{}", local.to_string_lossy()),
            ],
        ));
    }
    if works("deno", "--version").is_some() {
        return Some(("Deno", Vec::new()));
    }
    if works("node", "--version").is_some() {
        return Some(("Node.js", vec!["--js-runtimes".into(), "node".into()]));
    }
    None
}

/// Yalnız http/https adresleri kabul edilir (komut satırı seçeneği sızmasın).
pub fn clean_url(url: &str) -> Result<String, String> {
    let u = url.trim();
    let lower = u.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://"))
        || u.chars().any(char::is_whitespace)
    {
        return Err("Geçerli bir video bağlantısı girin (https://...).".into());
    }
    Ok(u.to_string())
}

fn base_args() -> Vec<String> {
    let mut a: Vec<String> = ["--ignore-config", "--no-playlist", "--encoding", "utf-8"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    if let Some((_, extra)) = js_runtime() {
        a.extend(extra);
    }
    a
}

pub fn download_args(url: &str, q: Quality, out_dir: &str) -> Vec<String> {
    let mut a = base_args();
    let mut push = |items: &[&str]| a.extend(items.iter().map(|s| s.to_string()));
    push(&[
        "--newline",
        "--no-quiet",
        "--progress",
        "--no-simulate",
        "--no-mtime",
        "--windows-filenames",
        "--progress-template",
        "download:SC|%(progress._percent_str)s|%(progress._speed_str)s|%(progress._eta_str)s",
        "--print",
        "after_move:SCFILE|%(filepath)s",
        "-P",
        out_dir,
    ]);
    let template = format!("%(title).80s [%(id)s] {}.%(ext)s", q.tag());
    push(&["-o", &template]);
    match q {
        Quality::Video(h) => {
            // Düzenlemede sorunsuz olsun diye aynı çözünürlükte H.264 + AAC tercih edilir.
            let sort = if h == 0 {
                "res,vcodec:h264,acodec:aac".to_string()
            } else {
                format!("res:{h},vcodec:h264,acodec:aac")
            };
            push(&[
                "-f",
                "bv*+ba/b",
                "-S",
                &sort,
                "--merge-output-format",
                "mp4",
                "--remux-video",
                "mp4",
            ]);
        }
        Quality::Mp3 => push(&["-f", "ba/b", "-x", "--audio-format", "mp3", "--audio-quality", "0"]),
        Quality::M4a => push(&["-f", "ba/b", "-x", "--audio-format", "m4a", "--audio-quality", "0"]),
    }
    push(&["--", url]);
    a
}

fn spawn(program: &str, args: &[String]) -> std::io::Result<Child> {
    let mut c = util::cmd(program);
    c.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        c.process_group(0);
    }
    c.spawn()
}

/// Satır satır okur; UTF-8 olmayan baytlar okumayı durdurmaz.
fn for_lines(r: impl Read, mut f: impl FnMut(&str)) {
    let mut r = BufReader::new(r);
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match r.read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => f(String::from_utf8_lossy(&buf).trim_end_matches(['\r', '\n'])),
        }
    }
}

/// İşlemi çalıştırır; stdout satırlarını `on_line`'a verir. Hata durumunda son hata satırları.
fn run_streaming(
    program: &str,
    args: &[String],
    cancel: &Cancel,
    mut on_line: impl FnMut(&str),
) -> Result<(), String> {
    let mut child = spawn(program, args).map_err(|e| format!("{program} çalıştırılamadı: {e}"))?;
    cancel.set_pid(Some(child.id()));
    if cancel.cancelled() {
        kill_tree(child.id());
    }
    let stderr = child.stderr.take();
    let errors = std::thread::spawn(move || {
        let mut text = String::new();
        if let Some(s) = stderr {
            for_lines(s, |l| {
                text.push_str(l);
                text.push('\n');
            });
        }
        text
    });
    if let Some(out) = child.stdout.take() {
        for_lines(out, &mut on_line);
    }
    let status = child.wait().map_err(|e| e.to_string());
    cancel.set_pid(None);
    let err_text = errors.join().unwrap_or_default();
    if cancel.cancelled() {
        return Err("İptal edildi.".into());
    }
    if status?.success() {
        Ok(())
    } else {
        let only: Vec<&str> = err_text.lines().filter(|l| l.starts_with("ERROR")).collect();
        let msg = if only.is_empty() {
            util::last_error_lines(&err_text, 4)
        } else {
            only.join("\n")
        };
        Err(msg)
    }
}

/// `SC|  45.2%|  1.20MiB/s|00:12` satırını çözer.
pub fn parse_progress(line: &str) -> Option<(f32, String, String)> {
    let rest = line.trim().strip_prefix("SC|")?;
    let mut it = rest.split('|');
    let pct = it
        .next()?
        .trim()
        .trim_end_matches('%')
        .parse::<f32>()
        .ok()?;
    let speed = it.next().unwrap_or("").trim().to_string();
    let eta = it.next().unwrap_or("").trim().to_string();
    Some((pct.clamp(0.0, 100.0), speed, eta))
}

pub fn download(
    program: String,
    url: String,
    q: Quality,
    out_dir: String,
    cancel: Cancel,
    tx: Sender<Event>,
) {
    std::thread::spawn(move || {
        let result = (|| -> Result<String, String> {
            std::fs::create_dir_all(&out_dir)
                .map_err(|e| format!("Klasör oluşturulamadı: {e}"))?;
            let args = download_args(&url, q, &out_dir);
            let mut file = None;
            run_streaming(&program, &args, &cancel, |line| {
                if let Some(path) = line.strip_prefix("SCFILE|") {
                    file = Some(path.trim().to_string());
                } else if let Some((percent, speed, eta)) = parse_progress(line) {
                    let _ = tx.send(Event::Progress {
                        percent,
                        speed,
                        eta,
                    });
                } else if line.starts_with("[Merger]") {
                    let _ = tx.send(Event::Stage("Ses ve görüntü birleştiriliyor...".into()));
                } else if line.starts_with("[ExtractAudio]") {
                    let _ = tx.send(Event::Stage("Ses dönüştürülüyor...".into()));
                } else if line.starts_with("[VideoRemuxer]") {
                    let _ = tx.send(Event::Stage("MP4 biçimine aktarılıyor...".into()));
                }
            })?;
            file.filter(|f| Path::new(f).is_file())
                .ok_or_else(|| "İndirme bitti ancak dosya bulunamadı.".to_string())
        })();
        let _ = tx.send(Event::Done(result));
    });
}

pub fn parse_info(url: &str, json: &str) -> Result<VideoInfo, String> {
    let v: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("Video bilgisi okunamadı: {e}"))?;
    let mut heights: Vec<u32> = v["formats"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter(|f| f["vcodec"].as_str() != Some("none"))
                // storyboard (önizleme karesi) biçimleri video değildir
                .filter(|f| f["ext"].as_str() != Some("mhtml"))
                .filter_map(|f| f["height"].as_u64())
                .map(|h| h as u32)
                .filter(|h| *h >= 144)
                .collect()
        })
        .unwrap_or_default();
    heights.sort_unstable_by(|a, b| b.cmp(a));
    heights.dedup();
    Ok(VideoInfo {
        url: url.to_string(),
        title: v["title"].as_str().unwrap_or("Video").to_string(),
        duration: v["duration"].as_f64().unwrap_or(0.0),
        heights,
    })
}

pub fn fetch_info(program: String, url: String, cancel: Cancel, tx: Sender<Event>) {
    std::thread::spawn(move || {
        let mut args = base_args();
        args.extend(["-J".to_string(), "--".to_string(), url.clone()]);
        let mut json = String::new();
        let result = run_streaming(&program, &args, &cancel, |l| json.push_str(l))
            .and_then(|_| parse_info(&url, &json));
        let _ = tx.send(Event::Info(result));
    });
}

/// Windows: yt-dlp.exe'yi resmi GitHub sürümünden `~/.screencraft/bin` içine indirir.
pub fn install_ytdlp(cancel: Cancel, tx: Sender<Event>) {
    std::thread::spawn(move || {
        let result = (|| -> Result<String, String> {
            if !cfg!(windows) {
                return Err("Bu sistemde yt-dlp'yi paket yöneticisiyle kurun.".into());
            }
            let dir = bin_dir();
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let part = dir.join("yt-dlp.exe.part");
            let target = dir.join("yt-dlp.exe");
            let args: Vec<String> = vec![
                "-L".into(),
                "--fail".into(),
                "--silent".into(),
                "--show-error".into(),
                "-o".into(),
                part.to_string_lossy().to_string(),
                YTDLP_URL.into(),
            ];
            if let Err(e) = run_streaming("curl", &args, &cancel, |_| {}) {
                let _ = std::fs::remove_file(&part);
                return Err(format!("yt-dlp indirilemedi: {e}"));
            }
            let _ = std::fs::remove_file(&target);
            std::fs::rename(&part, &target).map_err(|e| e.to_string())?;
            Ok("yt-dlp kuruldu.".into())
        })();
        let _ = tx.send(Event::Tool(result));
    });
}

/// `yt-dlp -U`: site değişikliklerine karşı aracı günceller.
pub fn update_ytdlp(program: String, cancel: Cancel, tx: Sender<Event>) {
    std::thread::spawn(move || {
        let mut last = String::new();
        let result = run_streaming(&program, &["-U".to_string()], &cancel, |l| {
            last = l.to_string();
        })
        .map(|_| last.clone());
        let _ = tx.send(Event::Tool(result));
    });
}
