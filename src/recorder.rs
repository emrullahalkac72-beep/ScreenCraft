//! Kayıt motoru: ekran (xcap/DXGI), webcam (ffmpeg dshow), mikrofon (ffmpeg dshow),
//! canlı çizim katmanı, imleç vurgusu, filigran, zoom, PiP ve H.264 kodlama.
use crate::draw::{self, DrawOp};
use crate::model::RecorderConfig;
use crate::util;
use anyhow::{anyhow, Result};
use crossbeam_channel::{unbounded, Receiver, Sender};
use image::{imageops, RgbaImage};
use std::fs::{self, File};
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::process::{ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct WebcamFrame {
    pub w: u32,
    pub h: u32,
    pub bgr: Vec<u8>,
    pub seq: u64,
}

#[derive(Debug)]
pub enum EngineEvent {
    Done {
        ok: bool,
        path: Option<String>,
        message: Option<String>,
    },
}

#[derive(Default)]
pub struct TimeState {
    start: Option<Instant>,
    pause_at: Option<Instant>,
    pause_acc: f64,
}

pub struct Shared {
    pub active: AtomicBool,
    pub paused: AtomicBool,
    pub stop: AtomicBool,
    pub audio_muted: AtomicBool,
    pub zoom: AtomicU32,
    pub zoom_center: Mutex<Option<(f32, f32)>>,
    pub ops: Arc<Mutex<Vec<DrawOp>>>,
    pub webcam: Mutex<Option<WebcamFrame>>,
    pub webcam_ok: AtomicBool,
    pub status: Mutex<String>,
    pub error: Mutex<Option<String>>,
    pub time: Mutex<TimeState>,
    /// Canlı yayın durumu (bkz. `stream.rs`).
    pub live: Arc<crate::stream::LiveState>,
    seq: AtomicU64,
}

impl Shared {
    pub fn new(ops: Arc<Mutex<Vec<DrawOp>>>) -> Self {
        Self {
            active: AtomicBool::new(false),
            paused: AtomicBool::new(false),
            stop: AtomicBool::new(false),
            audio_muted: AtomicBool::new(false),
            zoom: AtomicU32::new(1.0f32.to_bits()),
            zoom_center: Mutex::new(None),
            ops,
            webcam: Mutex::new(None),
            webcam_ok: AtomicBool::new(false),
            status: Mutex::new("\u{F0001} Hazır".into()),
            error: Mutex::new(None),
            time: Mutex::new(TimeState::default()),
            live: Arc::new(crate::stream::LiveState::default()),
            seq: AtomicU64::new(0),
        }
    }

    pub fn elapsed(&self) -> f64 {
        let t = self.time.lock().unwrap();
        if let Some(start) = t.start {
            let mut e = start.elapsed().as_secs_f64() - t.pause_acc;
            if let Some(p) = t.pause_at {
                e -= p.elapsed().as_secs_f64();
            }
            e.max(0.0)
        } else {
            0.0
        }
    }

    pub fn elapsed_str(&self) -> String {
        util::human_time(self.elapsed())
    }

    pub fn status(&self) -> String {
        self.status.lock().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn set_status(&self, s: impl Into<String>) {
        if let Ok(mut st) = self.status.lock() {
            *st = s.into();
        }
    }

    pub fn zoom(&self) -> f32 {
        f32::from_bits(self.zoom.load(Ordering::Relaxed))
    }

    pub fn set_zoom(&self, z: f32) {
        self.zoom
            .store(z.clamp(1.0, 4.0).to_bits(), Ordering::Relaxed);
    }

    pub fn push_webcam(&self, w: u32, h: u32, bgr: Vec<u8>) {
        let seq = self.seq.fetch_add(1, Ordering::Relaxed) + 1;
        if let Ok(mut wc) = self.webcam.lock() {
            *wc = Some(WebcamFrame { w, h, bgr, seq });
        }
    }

    pub fn webcam_frame(&self) -> Option<WebcamFrame> {
        self.webcam.lock().ok().and_then(|g| g.clone())
    }
}

pub struct Engine {
    pub shared: Arc<Shared>,
    tx: Sender<EngineEvent>,
    rx: Receiver<EngineEvent>,
}

impl Engine {
    pub fn new(ops: Arc<Mutex<Vec<DrawOp>>>) -> Self {
        let (tx, rx) = unbounded();
        Self {
            shared: Arc::new(Shared::new(ops)),
            tx,
            rx,
        }
    }

    pub fn start(&self, mut cfg: RecorderConfig) -> Result<()> {
        // Ayarlar dosyası elle değiştirilmiş olsa bile encoder geçerli aralıkta kalır.
        cfg.fps = cfg.fps.clamp(10, 60);
        cfg.quality = cfg.quality.clamp(16, 28);
        cfg.audio_rate = cfg.audio_rate.clamp(8_000, 96_000);
        if self.shared.active.load(Ordering::SeqCst) {
            return Err(anyhow!("Kayıt zaten sürüyor."));
        }
        if !cfg.screen_on && !cfg.webcam_on {
            return Err(anyhow!(
                "Lütfen en az bir kayıt kaynağı etkinleştirin (Ekran veya Webcam)."
            ));
        }
        self.shared.active.store(true, Ordering::SeqCst);
        self.shared.stop.store(false, Ordering::SeqCst);
        self.shared.paused.store(false, Ordering::SeqCst);
        self.shared.audio_muted.store(false, Ordering::SeqCst);
        self.shared.live.reset();
        self.shared.set_status("\u{F0067} Başlatılıyor...");
        if let Ok(mut e) = self.shared.error.lock() {
            *e = None;
        }
        {
            let mut t = self.shared.time.lock().unwrap();
            *t = TimeState {
                start: Some(Instant::now()),
                pause_at: None,
                pause_acc: 0.0,
            };
        }
        let shared = self.shared.clone();
        let tx = self.tx.clone();
        std::thread::spawn(move || run_session(shared, cfg, tx));
        Ok(())
    }

    pub fn stop(&self) {
        self.shared.stop.store(true, Ordering::SeqCst);
        self.shared.set_status("\u{F0067} Kaydediliyor...");
    }

    pub fn pause(&self) {
        if self.shared.active.load(Ordering::SeqCst)
            && !self.shared.paused.swap(true, Ordering::SeqCst)
        {
            let mut t = self.shared.time.lock().unwrap();
            t.pause_at = Some(Instant::now());
            drop(t);
            self.shared.set_status("\u{F0002} Duraklatıldı");
        }
    }

    pub fn resume(&self) {
        if self.shared.active.load(Ordering::SeqCst)
            && self.shared.paused.swap(false, Ordering::SeqCst)
        {
            let mut t = self.shared.time.lock().unwrap();
            if let Some(p) = t.pause_at.take() {
                t.pause_acc += p.elapsed().as_secs_f64();
            }
            drop(t);
            self.shared.set_status("\u{F0001} Kayıt Yapılıyor");
        }
    }

    pub fn is_active(&self) -> bool {
        self.shared.active.load(Ordering::SeqCst)
    }

    pub fn is_paused(&self) -> bool {
        self.shared.paused.load(Ordering::SeqCst)
    }

    pub fn is_muted(&self) -> bool {
        self.shared.audio_muted.load(Ordering::SeqCst)
    }

    pub fn toggle_mute(&self) -> bool {
        let v = !self.shared.audio_muted.load(Ordering::SeqCst);
        self.shared.audio_muted.store(v, Ordering::SeqCst);
        v
    }

    pub fn poll(&self) -> Option<EngineEvent> {
        self.rx.try_recv().ok()
    }
}

// ---------------------------------------------------------------- WAV yazıcı
struct WavSink {
    file: BufWriter<File>,
    data_len: u64,
}

impl WavSink {
    fn new(path: &str, rate: u32) -> std::io::Result<Self> {
        let mut f = File::create(path)?;
        f.write_all(&[0u8; 44])?;
        let _ = rate;
        Ok(Self {
            file: BufWriter::new(f),
            data_len: 0,
        })
    }
    fn write(&mut self, data: &[u8]) {
        if self.file.write_all(data).is_ok() {
            self.data_len += data.len() as u64;
        }
    }
    fn finalize(mut self, rate: u32) {
        let _ = self.file.flush();
        let mut f = match self.file.into_inner() {
            Ok(f) => f,
            Err(_) => return,
        };
        let _ = f.seek(SeekFrom::Start(0));
        let channels: u16 = 2;
        let bits: u16 = 16;
        let byte_rate = rate * channels as u32 * (bits / 8) as u32;
        let block_align = channels * (bits / 8);
        let mut h = Vec::with_capacity(44);
        h.extend_from_slice(b"RIFF");
        h.extend_from_slice(&((36 + self.data_len) as u32).to_le_bytes());
        h.extend_from_slice(b"WAVEfmt ");
        h.extend_from_slice(&16u32.to_le_bytes());
        h.extend_from_slice(&1u16.to_le_bytes());
        h.extend_from_slice(&channels.to_le_bytes());
        h.extend_from_slice(&rate.to_le_bytes());
        h.extend_from_slice(&byte_rate.to_le_bytes());
        h.extend_from_slice(&block_align.to_le_bytes());
        h.extend_from_slice(&bits.to_le_bytes());
        h.extend_from_slice(b"data");
        h.extend_from_slice(&(self.data_len as u32).to_le_bytes());
        let _ = f.seek(SeekFrom::Start(0));
        let _ = f.write_all(&h);
        let _ = f.flush();
    }
}

// ---------------------------------------------------------------- yardımcılar
fn corner_pos(pos: &str, ow: u32, oh: u32, w: u32, h: u32, margin: i32) -> (i32, i32) {
    let (ow, oh, w, h) = (ow as i32, oh as i32, w as i32, h as i32);
    match pos {
        "top-left" => (margin, margin),
        "top-right" => (w - ow - margin, margin),
        "bottom-left" => (margin, h - oh - margin),
        "center" => ((w - ow) / 2, (h - oh) / 2),
        _ => (w - ow - margin, h - oh - margin),
    }
}

fn bgr_frame_from_rgba(
    raw: &[u8],
    fw: u32,
    fh: u32,
    crop: Option<(u32, u32, u32, u32)>,
    tw: u32,
    th: u32,
) -> Vec<u8> {
    let Some(img) = RgbaImage::from_raw(fw, fh, raw.to_vec()) else {
        return vec![0u8; (tw * th * 3) as usize];
    };
    let img = if let Some((x, y, w, h)) = crop {
        let x = x.min(fw.saturating_sub(1));
        let y = y.min(fh.saturating_sub(1));
        let w = w.min(fw - x).max(2);
        let h = h.min(fh - y).max(2);
        imageops::crop_imm(&img, x, y, w, h).to_image()
    } else {
        img
    };
    let img = if img.width() != tw || img.height() != th {
        imageops::resize(&img, tw, th, imageops::FilterType::Triangle)
    } else {
        img
    };
    let mut bgr = vec![0u8; (tw * th * 3) as usize];
    for (i, p) in img.pixels().enumerate() {
        bgr[i * 3] = p[2];
        bgr[i * 3 + 1] = p[1];
        bgr[i * 3 + 2] = p[0];
    }
    bgr
}

fn apply_zoom_bgr(frame: &mut Vec<u8>, w: u32, h: u32, zoom: f32, center: Option<(f32, f32)>) {
    if zoom <= 1.001 {
        return;
    }
    let (cx, cy) = center.unwrap_or((w as f32 / 2.0, h as f32 / 2.0));
    let nw = (w as f32 / zoom) as u32;
    let nh = (h as f32 / zoom) as u32;
    let nw = nw.max(2).min(w);
    let nh = nh.max(2).min(h);
    let x0 = (cx - nw as f32 / 2.0).max(0.0).min((w - nw) as f32) as u32;
    let y0 = (cy - nh as f32 / 2.0).max(0.0).min((h - nh) as f32) as u32;
    let mut out = vec![0u8; (w * h * 3) as usize];
    for y in 0..h {
        let sy = y0 + (y * nh / h).min(nh - 1);
        for x in 0..w {
            let sx = x0 + (x * nw / w).min(nw - 1);
            let si = ((sy * w + sx) * 3) as usize;
            let di = ((y * w + x) * 3) as usize;
            out[di..di + 3].copy_from_slice(&frame[si..si + 3]);
        }
    }
    *frame = out;
}

/// Otomatik zoom durumu: tıklamada yumuşakça yakınlaşır, imleci takip eder, `hold` sn
/// hareketsizlikte (tıklama yok) yumuşakça uzaklaşır.
struct AutoZoom {
    zoom: f32,
    cx: f32,
    cy: f32,
    last_active: f64,
    last_t: f64,
    init: bool,
}

impl AutoZoom {
    fn new() -> Self {
        Self {
            zoom: 1.0,
            cx: 0.0,
            cy: 0.0,
            last_active: f64::NEG_INFINITY,
            last_t: 0.0,
            init: false,
        }
    }

    /// Dönen değer: (zoom, merkez x, merkez y) — kare (w×h) koordinatlarında.
    #[allow(clippy::too_many_arguments)]
    fn update(
        &mut self,
        now: f64,
        level: f32,
        hold: f64,
        click_only: bool,
        cursor: Option<(f32, f32)>,
        clicked: bool,
        w: f32,
        h: f32,
    ) -> (f32, f32, f32) {
        let dt = (now - self.last_t).clamp(0.0, 0.25) as f32;
        self.last_t = now;
        if !self.init {
            self.cx = w / 2.0;
            self.cy = h / 2.0;
            self.init = true;
        }
        let cursor = cursor.map(|(x, y)| (x.clamp(0.0, w), y.clamp(0.0, h)));
        if clicked || !click_only {
            self.last_active = now;
        }
        let active = now - self.last_active <= hold;
        let target = if active { level.clamp(1.0, 6.0) } else { 1.0 };
        // Zoom kapalıyken yakınlaşma başlıyorsa odak hemen imlece alınır (ekran kaymasın).
        if active && self.zoom < 1.02 {
            if let Some((x, y)) = cursor {
                self.cx = x;
                self.cy = y;
            }
        }
        let kz = if target > self.zoom { 5.0 } else { 3.0 };
        self.zoom += (target - self.zoom) * (1.0 - (-dt * kz).exp());
        if let Some((x, y)) = cursor {
            if active {
                let a = 1.0 - (-dt * 7.0).exp();
                self.cx += (x - self.cx) * a;
                self.cy += (y - self.cy) * a;
            }
        }
        (self.zoom, self.cx, self.cy)
    }
}

/// Kesirli görüntü alanı + bilinear örnekleme: yumuşak zoom sırasında titreme olmaz.
/// Dönen değer: (x0, y0, ölçek) — kaynak koordinattan zoomlu koordinata: (x-x0)*ölçek.
fn apply_zoom_smooth(
    frame: &mut Vec<u8>,
    w: u32,
    h: u32,
    zoom: f32,
    cx: f32,
    cy: f32,
) -> Option<(f32, f32, f32)> {
    if zoom <= 1.003 || w < 2 || h < 2 {
        return None;
    }
    let (wf, hf) = (w as f32, h as f32);
    let nw = (wf / zoom).max(2.0);
    let nh = (hf / zoom).max(2.0);
    let x0 = (cx - nw / 2.0).clamp(0.0, wf - nw);
    let y0 = (cy - nh / 2.0).clamp(0.0, hf - nh);
    let (wi, hi) = (w as usize, h as usize);
    let mut xs0 = vec![0usize; wi];
    let mut xs1 = vec![0usize; wi];
    let mut xt = vec![0f32; wi];
    for x in 0..wi {
        let fx = x0 + (x as f32 + 0.5) * nw / wf - 0.5;
        let i0 = fx.floor().clamp(0.0, (wi - 1) as f32) as usize;
        xs0[x] = i0;
        xs1[x] = (i0 + 1).min(wi - 1);
        xt[x] = (fx - i0 as f32).clamp(0.0, 1.0);
    }
    let mut out = vec![0u8; wi * hi * 3];
    for y in 0..hi {
        let fy = y0 + (y as f32 + 0.5) * nh / hf - 0.5;
        let j0 = fy.floor().clamp(0.0, (hi - 1) as f32) as usize;
        let j1 = (j0 + 1).min(hi - 1);
        let ty = (fy - j0 as f32).clamp(0.0, 1.0);
        for x in 0..wi {
            let tx = xt[x];
            for c in 0..3 {
                let p00 = frame[(j0 * wi + xs0[x]) * 3 + c] as f32;
                let p01 = frame[(j0 * wi + xs1[x]) * 3 + c] as f32;
                let p10 = frame[(j1 * wi + xs0[x]) * 3 + c] as f32;
                let p11 = frame[(j1 * wi + xs1[x]) * 3 + c] as f32;
                let top = p00 + (p01 - p00) * tx;
                let bot = p10 + (p11 - p10) * tx;
                out[(y * wi + x) * 3 + c] = (top + (bot - top) * ty + 0.5) as u8;
            }
        }
    }
    *frame = out;
    Some((x0, y0, wf / nw))
}

fn paste_bgr(dst: &mut [u8], dw: u32, dh: u32, src: &[u8], sw: u32, sh: u32, ox: i32, oy: i32) {
    for y in 0..sh as i32 {
        let dy = oy + y;
        if dy < 0 || dy >= dh as i32 {
            continue;
        }
        for x in 0..sw as i32 {
            let dx = ox + x;
            if dx < 0 || dx >= dw as i32 {
                continue;
            }
            let si = ((y as u32 * sw + x as u32) * 3) as usize;
            let di = ((dy as u32 * dw + dx as u32) * 3) as usize;
            if si + 3 <= src.len() && di + 3 <= dst.len() {
                dst[di..di + 3].copy_from_slice(&src[si..si + 3]);
            }
        }
    }
}

fn darken_bgr(dst: &mut [u8], w: u32, h: u32, x: i32, y: i32, rw: i32, rh: i32, factor: f32) {
    for yy in y.max(0)..(y + rh).min(h as i32) {
        for xx in x.max(0)..(x + rw).min(w as i32) {
            let i = ((yy as u32 * w + xx as u32) * 3) as usize;
            for c in 0..3 {
                dst[i + c] = (dst[i + c] as f32 * factor) as u8;
            }
        }
    }
}

fn circle_bgr(
    buf: &mut [u8],
    w: u32,
    h: u32,
    cx: f32,
    cy: f32,
    r: f32,
    col: [u8; 3],
    thickness: i32,
    filled: bool,
) {
    let r = r.max(1.0);
    let x0 = (cx - r - 2.0).max(0.0) as i32;
    let y0 = (cy - r - 2.0).max(0.0) as i32;
    let x1 = ((cx + r + 2.0) as i32).min(w as i32 - 1);
    let y1 = ((cy + r + 2.0) as i32).min(h as i32 - 1);
    let inner = (r - thickness.max(1) as f32).max(0.0);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let d = (dx * dx + dy * dy).sqrt();
            let hit = if filled { d <= r } else { d <= r && d >= inner };
            if hit {
                let i = ((y as u32 * w + x as u32) * 3) as usize;
                buf[i..i + 3].copy_from_slice(&col);
            }
        }
    }
}

/// Kamera bindirmesi: kaynağı hedef orana göre ortadan kırpar (bozulma olmaz), seçilen
/// şekle (dikdörtgen / yuvarlak köşe / daire) göre maskeler, kenarlık ve gölge ekler.
fn draw_shaped_pip(
    bgr: &mut [u8],
    tw: u32,
    th: u32,
    src: &RgbaImage,
    shape: &str,
    pw: u32,
    ph: u32,
    pos: &str,
) {
    let (w, h) = if shape == "circle" {
        let d = pw.max(2);
        (d, d)
    } else {
        (pw.max(2), ph.max(2))
    };
    // ortadan kırp (cover)
    let (sw, sh) = (src.width(), src.height());
    let target = w as f32 / h as f32;
    let (cw, ch) = if (sw as f32 / sh as f32) > target {
        (((sh as f32 * target) as u32).clamp(2, sw), sh)
    } else {
        (sw, ((sw as f32 / target) as u32).clamp(2, sh))
    };
    let cropped = imageops::crop_imm(src, (sw - cw) / 2, (sh - ch) / 2, cw, ch).to_image();
    let small = imageops::resize(&cropped, w, h, imageops::FilterType::Triangle);

    let radius = match shape {
        "circle" => w as f32 / 2.0,
        "rounded" => (w.min(h) as f32 * 0.2).max(6.0),
        _ => 0.0,
    };
    let b = 3i32;
    let (bw, bh) = (w as i32 + 2 * b, h as i32 + 2 * b);
    let (ox, oy) = corner_pos(pos, bw as u32, bh as u32, tw, th, 20);
    let (hx, hy) = (w as f32 / 2.0, h as f32 / 2.0);
    // yuvarlatılmış dikdörtgenin işaretli uzaklığı
    let sd = |px: f32, py: f32, hx: f32, hy: f32, r: f32| -> f32 {
        let qx = px.abs() - (hx - r);
        let qy = py.abs() - (hy - r);
        let out = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
        out + qx.max(qy).min(0.0) - r
    };
    let (cx, cy) = (bw as f32 / 2.0, bh as f32 / 2.0);
    let shadow = 6i32;
    for y in -2..bh + shadow + 6 {
        let dy = oy + y;
        if dy < 0 || dy >= th as i32 {
            continue;
        }
        for x in -2..bw + shadow + 6 {
            let dx = ox + x;
            if dx < 0 || dx >= tw as i32 {
                continue;
            }
            let i = ((dy as u32 * tw + dx as u32) * 3) as usize;
            if i + 3 > bgr.len() {
                continue;
            }
            // gölge (yumuşak kenarlı)
            let (sx, sy) = (x as f32 + 0.5 - shadow as f32 - cx, y as f32 + 0.5 - shadow as f32 - cy);
            let sdw = sd(sx, sy, hx + b as f32, hy + b as f32, radius + b as f32);
            let sa = (0.5 - sdw / 6.0).clamp(0.0, 1.0) * 0.55;
            if sa > 0.0 {
                for c in 0..3 {
                    bgr[i + c] = (bgr[i + c] as f32 * (1.0 - sa)) as u8;
                }
            }
            let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let outer = (0.5 - sd(px, py, hx + b as f32, hy + b as f32, radius + b as f32)).clamp(0.0, 1.0);
            if outer <= 0.0 {
                continue;
            }
            let inner = (0.5 - sd(px, py, hx, hy, radius)).clamp(0.0, 1.0);
            let (ix, iy) = ((x - b).clamp(0, w as i32 - 1) as u32, (y - b).clamp(0, h as i32 - 1) as u32);
            let p = small.get_pixel(ix, iy);
            let img = [p[2] as f32, p[1] as f32, p[0] as f32];
            for c in 0..3 {
                let col = 220.0 * (1.0 - inner) + img[c] * inner;
                bgr[i + c] = (bgr[i + c] as f32 * (1.0 - outer) + col * outer) as u8;
            }
        }
    }
}

fn make_bordered_pip(frame: &[u8], w: u32, h: u32) -> (Vec<u8>, u32, u32) {
    let b = 3u32;
    let (nw, nh) = (w + b * 2, h + b * 2);
    let mut out = vec![220u8; (nw * nh * 3) as usize];
    paste_bgr(&mut out, nw, nh, frame, w, h, b as i32, b as i32);
    (out, nw, nh)
}

// ---------------------------------------------------------------- oturum
fn choose_monitor(cfg: &RecorderConfig) -> Result<(xcap::Monitor, i32, i32, u32, u32)> {
    let monitors = xcap::Monitor::all().map_err(|e| anyhow!("Monitör listesi: {e}"))?;
    let mon = if let Some(r) = cfg.region {
        monitors
            .iter()
            .find(|m| {
                let (mx, my) = (m.x().unwrap_or(0), m.y().unwrap_or(0));
                r.x >= mx
                    && r.y >= my
                    && r.x < mx + m.width().unwrap_or(1) as i32
                    && r.y < my + m.height().unwrap_or(1) as i32
            })
            .cloned()
            .or_else(|| {
                monitors
                    .iter()
                    .find(|m| m.is_primary().unwrap_or(false))
                    .cloned()
            })
            .or_else(|| monitors.first().cloned())
    } else {
        monitors
            .iter()
            .find(|m| m.is_primary().unwrap_or(false))
            .cloned()
            .or_else(|| monitors.first().cloned())
    };
    let mon = mon.ok_or_else(|| anyhow!("Monitör bulunamadı"))?;
    let mx = mon.x().unwrap_or(0);
    let my = mon.y().unwrap_or(0);
    let mw = mon.width().unwrap_or(1920);
    let mh = mon.height().unwrap_or(1080);
    Ok((mon, mx, my, mw, mh))
}

fn run_session(shared: Arc<Shared>, cfg: RecorderConfig, tx: Sender<EngineEvent>) {
    let result = (|| -> Result<Option<String>> {
        fs::create_dir_all(&cfg.output_dir).ok();
        let base = format!(
            "{}{}kayit_{}",
            cfg.output_dir.trim_end_matches(['\\', '/']),
            std::path::MAIN_SEPARATOR,
            util::stamp()
        );
        let vid_tmp = format!("{base}_v.mp4");
        let mic_raw_path = format!("{base}_mic.raw");
        let sys_raw_path = format!("{base}_system.raw");
        let aud_tmp = format!("{base}_a.wav");
        let out_path = format!("{base}.mp4");
        let err_log = format!("{base}_ffmpeg_err.log");

        let mon_info = choose_monitor(&cfg).ok();
        let (mut tw, mut th, region_abs, mon_origin, mon_size) = if cfg.screen_on {
            if let Some((_, mx, my, mw, mh)) = mon_info.as_ref() {
                if let Some(r) = cfg.region.filter(|r| r.valid()) {
                    (r.w, r.h, Some((r.x, r.y, r.w, r.h)), (*mx, *my), (*mw, *mh))
                } else {
                    (*mw, *mh, None, (*mx, *my), (*mw, *mh))
                }
            } else {
                (1920, 1080, None, (0, 0), (1920, 1080))
            }
        } else {
            (
                cfg.webcam_res.0,
                cfg.webcam_res.1,
                None,
                (0, 0),
                (cfg.webcam_res.0, cfg.webcam_res.1),
            )
        };
        // Pencere / web sayfası kaydı: çıktı boyutu, kayıt başındaki pencere boyutudur
        // (üstten kırpılan tarayıcı çubuğu hariç).
        let window_target = if cfg.screen_on { cfg.window.clone() } else { None };
        let crop_top = if window_target.is_some() { cfg.window_crop_top } else { 0 };
        let mut region_abs = region_abs;
        let mut mon_origin = mon_origin;
        if let Some(t) = window_target.as_ref() {
            let w = crate::window_capture::find_window(t).ok_or_else(|| {
                anyhow!("Seçilen pencere bulunamadı (kapatılmış olabilir). Lütfen pencereyi yeniden seçin.")
            })?;
            if w.is_minimized().unwrap_or(false) {
                return Err(anyhow!(
                    "Seçilen pencere simge durumunda. Kayda başlamadan önce pencereyi geri yükleyin."
                ));
            }
            let (ww, wh) = match w.capture_image() {
                Ok(img) if !crate::window_capture::looks_black(&img) => (img.width(), img.height()),
                _ => (w.width().unwrap_or(1280), w.height().unwrap_or(720)),
            };
            tw = ww.max(64);
            th = wh.saturating_sub(crop_top).max(64);
            // Çok büyük pencereler (ör. 5K) kodlayıcıyı yormasın.
            if tw > 3840 {
                th = (th as f32 * 3840.0 / tw as f32) as u32;
                tw = 3840;
            }
            region_abs = None;
            mon_origin = (0, 0);
        }
        tw = util::round_even(tw);
        th = util::round_even(th);

        // Canlı yayın (isteğe bağlı): hata olursa kayıt hiç başlamadan bildirilir
        let streamer = match cfg.stream.as_ref() {
            Some(sc) => {
                let audio = if cfg.audio_on && cfg.audio_source != "system" {
                    let n = if cfg.audio_device.is_empty() {
                        util::audio_devices().first().cloned().unwrap_or_default()
                    } else {
                        cfg.audio_device.clone()
                    };
                    if n.is_empty() {
                        None
                    } else {
                        Some(n)
                    }
                } else {
                    None
                };
                shared.set_status("\u{F0067} Yayın sunucusuna bağlanılıyor...");
                match crate::stream::Streamer::start(
                    sc,
                    tw,
                    th,
                    cfg.fps,
                    audio,
                    shared.live.clone(),
                ) {
                    Ok(s) => Some(s),
                    Err(e) => return Err(anyhow!("Canlı yayın başlatılamadı. {e}")),
                }
            }
            None => None,
        };

        // Encoder
        // Ham karelerin zaman tabanı girişte açıkça tanımlanır. `-r` yerine
        // rawvideo demuxerinin `-framerate` seçeneği kullanılır; böylece 24/30/60
        // FPS kayıtlarında kare PTS değerleri sabit ve öngörülebilir olur.
        let fps = cfg.fps.clamp(10, 60);
        let crf = cfg.quality.clamp(16, 28);
        let gop = (fps * 2).to_string();
        let mut enc_args: Vec<String> = vec![
            "-hide_banner".into(),
            "-y".into(),
            "-f".into(),
            "rawvideo".into(),
            "-vcodec".into(),
            "rawvideo".into(),
            "-s".into(),
            format!("{tw}x{th}"),
            "-pix_fmt".into(),
            "bgr24".into(),
            "-framerate".into(),
            fps.to_string(),
            "-i".into(),
            "pipe:0".into(),
            "-an".into(),
            "-c:v".into(),
            "libx264".into(),
            // `ultrafast` dosya boyutunu gereksiz büyütüyordu. `veryfast`,
            // gerçek zamanlı ekran yakalamada CPU yükü / görüntü kalitesi dengesi sağlar.
            "-preset".into(),
            "veryfast".into(),
            "-crf".into(),
            crf.to_string(),
            "-profile:v".into(),
            "high".into(),
            "-pix_fmt".into(),
            "yuv420p".into(),
            "-colorspace".into(),
            "bt709".into(),
            "-color_trc".into(),
            "bt709".into(),
            "-color_primaries".into(),
            "bt709".into(),
            "-color_range".into(),
            "tv".into(),
            "-r".into(),
            fps.to_string(),
            "-fps_mode".into(),
            "cfr".into(),
            "-g".into(),
            gop.clone(),
            "-keyint_min".into(),
            fps.to_string(),
            "-sc_threshold".into(),
            "0".into(),
            "-threads".into(),
            "0".into(),
            "-video_track_timescale".into(),
            "90000".into(),
            "-movflags".into(),
            "+faststart".into(),
            vid_tmp.clone(),
        ];
        let stderr = File::create(&err_log).ok();
        let mut enc = util::ffmpeg()
            .args(&enc_args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(stderr.map(Stdio::from).unwrap_or_else(Stdio::null))
            .spawn();
        if let Ok(proc) = enc.as_mut() {
            std::thread::sleep(Duration::from_millis(150));
            if let Ok(Some(st)) = proc.try_wait() {
                // -fps_mode desteklenmiyorsa onsuz tekrar dene
                if !st.success() {
                    enc_args.retain(|a| a.as_str() != "-fps_mode" && a.as_str() != "cfr");
                    let stderr = File::create(&err_log).ok();
                    enc = util::ffmpeg()
                        .args(&enc_args)
                        .stdin(Stdio::piped())
                        .stdout(Stdio::null())
                        .stderr(stderr.map(Stdio::from).unwrap_or_else(Stdio::null))
                        .spawn();
                }
            }
        }
        let mut enc = match enc {
            Ok(e) => e,
            Err(_) => {
                return Err(anyhow!(
                    "FFmpeg başlatılamadı. FFmpeg'in PATH'te olduğundan emin olun."
                ))
            }
        };
        let stdin = enc.stdin.take();

        // Webcam
        let webcam_thread = if cfg.webcam_on {
            let sh = shared.clone();
            let cfg2 = cfg.clone();
            Some(std::thread::spawn(move || webcam_loop(sh, cfg2)))
        } else {
            None
        };
        if cfg.webcam_on {
            // ilk kareyi bekle (en fazla ~3 sn)
            let t0 = Instant::now();
            while shared.webcam_frame().is_none() && t0.elapsed() < Duration::from_secs(3) {
                if shared.stop.load(Ordering::SeqCst) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            if shared.webcam_frame().is_none() {
                shared.webcam_ok.store(false, Ordering::SeqCst);
            }
        }

        // Ses
        let use_mic = cfg.audio_source != "system";
        let use_system = cfg.audio_source == "system" || cfg.audio_source == "both";
        let mic_thread = if cfg.audio_on && use_mic {
            let sh = shared.clone();
            let cfg2 = cfg.clone();
            let raw = mic_raw_path.clone();
            Some(std::thread::spawn(move || microphone_audio_loop(sh, cfg2, raw)))
        } else {
            None
        };
        let system_thread = if cfg.audio_on && use_system {
            let sh = shared.clone();
            let cfg2 = cfg.clone();
            let raw = sys_raw_path.clone();
            Some(std::thread::spawn(move || system_audio_loop(sh, cfg2, raw)))
        } else {
            None
        };

        // Pencere yakalayıcı (pencere / web sayfası modu)
        let window_feed = window_target
            .as_ref()
            .map(|_| Arc::new(crate::window_capture::WindowFeed::default()));
        let window_thread = match (window_target.clone(), window_feed.clone()) {
            (Some(t), Some(feed)) => {
                let sh = shared.clone();
                let fps = cfg.fps;
                Some(std::thread::spawn(move || {
                    crate::window_capture::capture_loop(t, feed, sh, fps)
                }))
            }
            _ => None,
        };

        // Ekran / video
        let sh = shared.clone();
        let cfg2 = cfg.clone();
        let (stdin, region, origin, msize) = (stdin, region_abs, mon_origin, mon_size);
        let has_mon = mon_info.is_some() && window_feed.is_none();
        let feed2 = window_feed.clone();
        let video_thread = std::thread::spawn(move || {
            screen_loop(
                sh, cfg2, stdin, tw, th, region, origin, msize, has_mon, streamer, feed2,
                crop_top,
            )
        });
        shared.set_status("\u{F0001} Kayıt Yapılıyor");

        while !shared.stop.load(Ordering::SeqCst) {
            let _ = shared.elapsed();
            if shared.paused.load(Ordering::SeqCst) {
                shared.set_status("\u{F0002} Duraklatıldı");
            } else if shared.live.is_live() {
                shared.set_status("\u{F0000} Canlı Yayın + Kayıt");
            } else {
                shared.set_status("\u{F0001} Kayıt Yapılıyor");
            }
            std::thread::sleep(Duration::from_millis(100));
        }

        let enc_status = video_thread.join().unwrap_or(None);
        let _ = enc.wait();
        if let Some(t) = window_thread {
            let _ = t.join();
        }
        if let Some(feed) = window_feed.as_ref() {
            if feed.lost.load(Ordering::SeqCst) {
                set_capture_error(
                    &shared,
                    "Kaydedilen pencere kayıt sırasında kapandı; kapanış sonrası son kare kullanıldı."
                        .into(),
                );
            }
        }
        if let Some(t) = webcam_thread {
            let _ = t.join();
        }
        if let Some(t) = mic_thread {
            let _ = t.join();
        }
        if let Some(t) = system_thread {
            let _ = t.join();
        }

        let mic_ok = fs::metadata(&mic_raw_path).map(|m| m.len() > 1024).unwrap_or(false);
        let system_ok = fs::metadata(&sys_raw_path).map(|m| m.len() > 1024).unwrap_or(false);
        let mut has_audio = false;
        if cfg.audio_on {
            let audio_result = match (mic_ok, system_ok) {
                (true, true) => combine_raw_audio(&mic_raw_path, &sys_raw_path, &aud_tmp, cfg.audio_rate),
                (true, false) => finalize_audio(&mic_raw_path, &aud_tmp, cfg.audio_rate),
                (false, true) => finalize_audio(&sys_raw_path, &aud_tmp, cfg.audio_rate),
                (false, false) => Err(anyhow!("Ses kaynağından veri alınamadı. Mikrofonu veya Windows varsayılan çıkış aygıtını kontrol edin.")),
            };
            if audio_result.is_ok() {
                has_audio = true;
            } else if let Err(e) = audio_result {
                if let Ok(mut err) = shared.error.lock() {
                    *err = Some(format!("Ses kaynağı kaydedilemedi: {e}"));
                }
            }
        }

        if !std::path::Path::new(&vid_tmp).exists() {
            let msg =
                read_log_tail(&err_log).unwrap_or_else(|| "Video dosyası oluşturulamadı.".into());
            return Err(anyhow!(msg));
        }
        let _ = enc_status;

        // Birleştirme: Kayıt sırasında zaten H.264 üretiliyor. Son aşamada
        // videoyu tekrar kodlamak FPS/zaman damgası farklılıklarına ve yavaş
        // oynatma hissine neden olabildiğinden video akışını olduğu gibi kopyala.
        // Ses kısa kalırsa apad ile sessizlik ekle; -shortest videonun süresini
        // referans alarak yalnızca sesin taşan kısmını keser.
        let mut merged = false;
        if has_audio {
            // Video süresi biliniyorsa ses tam olarak o süreye getirilir: kısa ise
            // sonuna sessizlik eklenir, uzunsa kesilir. `apad` + `-shortest` ikilisi
            // video kopyalanırken bazı FFmpeg sürümlerinde sesi birkaç yüz ms eksik/
            // fazla bırakabiliyordu.
            let vdur = util::duration(&vid_tmp);
            if vdur > 0.05 {
                let args: Vec<String> = vec![
                    "-y".into(),
                    "-i".into(),
                    vid_tmp.clone(),
                    "-i".into(),
                    aud_tmp.clone(),
                    "-map".into(),
                    "0:v:0".into(),
                    "-map".into(),
                    "1:a:0".into(),
                    "-c:v".into(),
                    "copy".into(),
                    "-c:a".into(),
                    "aac".into(),
                    "-b:a".into(),
                    "192k".into(),
                    "-af".into(),
                    format!("apad=whole_dur={vdur:.3},atrim=end={vdur:.3},asetpts=PTS-STARTPTS"),
                    "-movflags".into(),
                    "+faststart".into(),
                    out_path.clone(),
                ];
                if util::ffmpeg_ok(&args).is_ok() {
                    merged = true;
                    let _ = fs::remove_file(&vid_tmp);
                    let _ = fs::remove_file(&aud_tmp);
                }
            }
        }
        if has_audio && !merged {
            let args: Vec<String> = vec![
                "-y".into(),
                "-i".into(),
                vid_tmp.clone(),
                "-i".into(),
                aud_tmp.clone(),
                "-map".into(),
                "0:v:0".into(),
                "-map".into(),
                "1:a:0".into(),
                "-c:v".into(),
                "copy".into(),
                "-c:a".into(),
                "aac".into(),
                "-b:a".into(),
                "192k".into(),
                "-af".into(),
                "apad".into(),
                "-movflags".into(),
                "+faststart".into(),
                "-shortest".into(),
                out_path.clone(),
            ];
            if util::ffmpeg_ok(&args).is_ok() {
                merged = true;
                let _ = fs::remove_file(&vid_tmp);
                let _ = fs::remove_file(&aud_tmp);
            }
        }
        if !merged {
            // Ses birleştirme başarısız olsa bile video yeniden kodlanmadan
            // taşınır; böylece kaynak FPS/zaman damgaları korunur.
            let args: Vec<String> = vec![
                "-y".into(),
                "-i".into(),
                vid_tmp.clone(),
                "-map".into(),
                "0:v:0".into(),
                "-c:v".into(),
                "copy".into(),
                "-movflags".into(),
                "+faststart".into(),
                out_path.clone(),
            ];
            if util::ffmpeg_ok(&args).is_ok() {
                let _ = fs::remove_file(&vid_tmp);
                merged = true;
            }
        }
        if !merged {
            let _ = fs::rename(&vid_tmp, &out_path);
        }
        let _ = fs::remove_file(&mic_raw_path);
        let _ = fs::remove_file(&sys_raw_path);
        let _ = fs::remove_file(&aud_tmp);
        let _ = fs::remove_file(&err_log);

        let ok = fs::metadata(&out_path)
            .map(|m| m.len() > 2048)
            .unwrap_or(false);
        if ok {
            Ok(Some(out_path))
        } else {
            Err(anyhow!(
                "Video dosyası oluşturulamadı. FFmpeg kurulumunu, çıktı klasörü izinlerini ve disk alanını kontrol edin."
            ))
        }
    })();

    shared.set_status(match &result {
        Ok(_) => "\u{F0062} Tamamlandı",
        Err(_) => "\u{F0064} Hata",
    });
    shared.active.store(false, Ordering::SeqCst);
    let event = match result {
        Ok(Some(path)) => EngineEvent::Done {
            ok: true,
            path: Some(path),
            message: None,
        },
        Ok(None) => EngineEvent::Done {
            ok: false,
            path: None,
            message: Some("Video oluşturulamadı.".into()),
        },
        Err(e) => {
            let msg = e.to_string();
            if let Ok(mut err) = shared.error.lock() {
                *err = Some(msg.clone());
            }
            EngineEvent::Done {
                ok: false,
                path: None,
                message: Some(msg),
            }
        }
    };
    let _ = tx.send(event);
}

fn read_log_tail(path: &str) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    if text.trim().is_empty() {
        None
    } else {
        Some(format!(
            "FFmpeg hatası:\n{}",
            util::last_error_lines(&text, 8)
        ))
    }
}

fn finalize_audio(raw: &str, wav: &str, rate: u32) -> Result<()> {
    let mut src = File::open(raw)?;
    let mut dst = WavSink::new(wav, rate)?;
    let mut buf = vec![0u8; 65536];
    loop {
        let n = src.read(&mut buf)?;
        if n == 0 {
            break;
        }
        dst.write(&buf[..n]);
    }
    dst.finalize(rate);
    Ok(())
}

// ---------------------------------------------------------------- webcam
fn webcam_loop(shared: Arc<Shared>, cfg: RecorderConfig) {
    let mut name = cfg.cam_name.clone();
    if name.is_empty() {
        let vids = util::video_devices();
        name = vids
            .get(cfg.cam_idx)
            .cloned()
            .or_else(|| vids.first().cloned())
            .unwrap_or_default();
    }
    if name.is_empty() {
        if let Ok(mut e) = shared.error.lock() {
            *e = Some("Webcam bulunamadı.".into());
        }
        return;
    }
    let (w, h) = (cfg.webcam_res.0.max(2), cfg.webcam_res.1.max(2));
    // Kameralar her kare hızını/çözünürlüğü desteklemez (ör. 10, 24 veya 60 FPS).
    // Önce istenen değerlerle, olmazsa kare hızı belirtmeden, olmazsa çözünürlük de
    // belirtmeden (kameranın varsayılanı) açılmayı dener; ölçekleme ffmpeg'e bırakılır.
    let build = |with_fps: bool, with_size: bool| -> Vec<String> {
        let mut a: Vec<String> = vec![
            "-hide_banner".into(),
            "-loglevel".into(),
            "error".into(),
            "-f".into(),
            "dshow".into(),
            "-rtbufsize".into(),
            "200M".into(),
        ];
        if with_fps {
            a.push("-framerate".into());
            a.push(cfg.fps.to_string());
        }
        if with_size {
            a.push("-video_size".into());
            a.push(format!("{w}x{h}"));
        }
        a.extend([
            "-i".to_string(),
            format!("video={name}"),
            "-vf".to_string(),
            format!("scale={w}:{h}"),
            "-pix_fmt".to_string(),
            "bgr24".to_string(),
            "-f".to_string(),
            "rawvideo".to_string(),
            "pipe:1".to_string(),
        ]);
        a
    };
    let mut child: std::io::Result<std::process::Child> =
        Err(std::io::Error::other("webcam açılamadı"));
    for (with_fps, with_size) in [(true, true), (false, true), (false, false)] {
        if shared.stop.load(Ordering::SeqCst) {
            return;
        }
        let spawned = util::ffmpeg()
            .args(&build(with_fps, with_size))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        match spawned {
            Ok(mut c) => {
                std::thread::sleep(Duration::from_millis(800));
                if let Ok(Some(_)) = c.try_wait() {
                    // hemen kapandı: bu kombinasyon desteklenmiyor, sıradakini dene
                    continue;
                }
                child = Ok(c);
                break;
            }
            Err(e) => {
                child = Err(e);
                break;
            }
        }
    }
    if child.is_err() {
        if let Ok(mut e) = shared.error.lock() {
            *e = Some("Webcam açılamadı. Kamera başka bir uygulamada açık olabilir veya seçilen çözünürlüğü desteklemiyor.".into());
        }
    }
    let Ok(mut child) = child else { return };
    let Some(mut stdout) = child.stdout.take() else {
        return;
    };
    let frame_size = (w * h * 3) as usize;
    let mut buf = vec![0u8; frame_size];
    shared.webcam_ok.store(true, Ordering::SeqCst);
    while !shared.stop.load(Ordering::SeqCst) {
        if stdout.read_exact(&mut buf).is_err() {
            break;
        }
        shared.push_webcam(w, h, buf.clone());
    }
    let _ = child.kill();
    let _ = child.wait();
    shared.webcam_ok.store(false, Ordering::SeqCst);
}

// ---------------------------------------------------------------- ses
// Mikrofon DirectShow ile, sistem çıkışı ise gerçek WASAPI loopback ile yakalanır.
fn microphone_audio_loop(shared: Arc<Shared>, cfg: RecorderConfig, raw_path: String) {
    let mut name = cfg.audio_device.clone();
    if name.is_empty() {
        name = util::audio_devices().first().cloned().unwrap_or_default();
    }
    if name.is_empty() {
        set_capture_error(&shared, "Mikrofon bulunamadı; mikrofon kaydı atlandı".into());
        return;
    }
    let raw_file = match File::create(&raw_path) {
        Ok(f) => f,
        Err(e) => {
            set_capture_error(&shared, format!("Mikrofon ses dosyası oluşturulamadı: {e}"));
            return;
        }
    };
    let mut track = ClockedAudio::new(BufWriter::new(raw_file), cfg.audio_rate);
    // DirectShow ses tamponu varsayılan olarak ~500 ms'dir: veri yarım saniyelik
    // paketler hâlinde gelir ve ses videonun gerisinde kalır. 50 ms'lik tampon
    // gecikmeyi düşürür ve parçaların kayıt saatine doğru yerleştirilmesini sağlar.
    let args: Vec<String> = vec![
        "-hide_banner".into(), "-loglevel".into(), "error".into(),
        "-f".into(), "dshow".into(), "-rtbufsize".into(), "100M".into(),
        "-audio_buffer_size".into(), "50".into(),
        "-i".into(), format!("audio={name}"),
        "-ac".into(), "2".into(), "-ar".into(), cfg.audio_rate.to_string(),
        "-f".into(), "s16le".into(), "pipe:1".into(),
    ];
    let mut child = match util::ffmpeg()
        .args(&args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()
    {
        Ok(c) => c,
        Err(e) => {
            set_capture_error(&shared, format!("Mikrofon yakalama başlatılamadı: {e}"));
            return;
        }
    };
    let Some(mut stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return;
    };
    // Büyük okuma tamponu: o an borudaki paketin tamamı tek seferde alınır, böylece
    // parçanın başlangıç zamanı (şimdiki an − parça süresi) doğru hesaplanır.
    let mut buf = vec![0u8; 65536];
    while !shared.stop.load(Ordering::SeqCst) {
        let n = match stdout.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(_) => break,
        };
        let res = if shared.paused.load(Ordering::SeqCst) {
            // Duraklatmada veri atılır ama örnek (4 bayt) hizası korunur.
            track.discard(&buf[..n]);
            Ok(())
        } else {
            track.push(
                &buf[..n],
                shared.elapsed(),
                shared.audio_muted.load(Ordering::SeqCst),
            )
        };
        if res.is_err() {
            break;
        }
    }
    let _ = track.flush();
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(windows)]
fn system_audio_loop(shared: Arc<Shared>, cfg: RecorderConfig, raw_path: String) {
    use std::collections::VecDeque;
    use wasapi::{initialize_mta, AudioClient, DeviceEnumerator, Direction, SampleType, StreamMode, WaveFormat};

    let result = (|| -> Result<()> {
        initialize_mta().ok().map_err(|_| anyhow!("COM başlatılamadı"))?;
        let enumerator = DeviceEnumerator::new().map_err(|e| anyhow!("Ses aygıtları listelenemedi: {e}"))?;
        // Render aygıtı seçilir; stream Direction::Capture ile loopback modunda açılır.
        let device = enumerator.get_default_device(Direction::Render)
            .map_err(|e| anyhow!("Varsayılan Windows ses çıkışı bulunamadı: {e}"))?;
        let mut client: AudioClient = device.get_iaudioclient()
            .map_err(|e| anyhow!("WASAPI istemcisi açılamadı: {e}"))?;
        let format = WaveFormat::new(16, 16, SampleType::Int, cfg.audio_rate as usize, 2, None);
        let (default_period, _min_period) = client.get_device_period()
            .map_err(|e| anyhow!("Ses aygıtı zamanlaması alınamadı: {e}"))?;
        let mode = StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: default_period };
        client.initialize_client(&format, Direction::Capture, mode, None)
            .map_err(|e| anyhow!("Sistem sesi yakalama başlatılamadı: {e}"))?;
        let event = client.set_get_eventhandle().map_err(|e| anyhow!("Ses olayı oluşturulamadı: {e}"))?;
        let capture = client.get_audiocaptureclient().map_err(|e| anyhow!("Ses yakalama arabirimi açılamadı: {e}"))?;
        let raw_file = File::create(&raw_path)?;
        let mut track = ClockedAudio::new(BufWriter::new(raw_file), cfg.audio_rate);
        let mut queue: VecDeque<u8> = VecDeque::new();
        client.start_stream().map_err(|e| anyhow!("Sistem sesi akışı başlatılamadı: {e}"))?;
        // ÖNEMLİ: WASAPI loopback, hiçbir uygulama ses çalmıyorken paket ÜRETMEZ.
        // Eskiden gelen veri art arda eklendiği için her sessiz aralık sesten
        // "silinmiş" oluyor, sonraki sesler videoya göre giderek öne kayıyordu.
        // ClockedAudio her parçayı kayıt saatine göre yerleştirir; boşlukları
        // sessizlikle doldurur.
        while !shared.stop.load(Ordering::SeqCst) {
            let _ = event.wait_for_event(100);
            if shared.stop.load(Ordering::SeqCst) {
                break;
            }
            capture.read_from_device_to_deque(&mut queue)
                .map_err(|e| anyhow!("Sistem sesi okunamadı: {e}"))?;
            if !queue.is_empty() {
                let data: Vec<u8> = queue.drain(..).collect();
                if shared.paused.load(Ordering::SeqCst) {
                    track.discard(&data);
                } else {
                    track.push(
                        &data,
                        shared.elapsed(),
                        shared.audio_muted.load(Ordering::SeqCst),
                    )?;
                }
            }
        }
        let _ = client.stop_stream();
        wasapi::deinitialize();
        track.flush()?;
        Ok(())
    })();
    if let Err(e) = result {
        set_capture_error(&shared, format!("Sistem sesi kaydedilemedi: {e}"));
    }
}

#[cfg(not(windows))]
fn system_audio_loop(shared: Arc<Shared>, _cfg: RecorderConfig, _raw_path: String) {
    set_capture_error(&shared, "Sistem sesi yakalama yalnızca Windows sürümünde desteklenir".into());
}

fn set_capture_error(shared: &Shared, message: String) {
    if let Ok(mut error) = shared.error.lock() {
        *error = Some(message);
    }
}

/// s16le stereo: bir örnek karesi (frame) = 4 bayt.
const AUDIO_FRAME_BYTES: usize = 4;

/// Ham PCM ses parçalarını videoyla AYNI saate (`Shared::elapsed`, duraklatmalar hariç)
/// hizalayarak yazar. Video kareleri de bu saatten üretildiği için ses–görüntü uyumu
/// kayıt boyunca korunur:
/// * İlk parçadan önceki süre (aygıt açılış gecikmesi) sessizlikle doldurulur.
/// * Ses akışı saatin gerisine düşerse (WASAPI loopback'te sessiz aralıklar, kopan
///   paketler, yavaş aygıt saati) aradaki boşluk sessizlikle doldurulur.
/// * Ses akışı saatin önüne geçerse (hızlı aygıt saati) fazla kısım atılır.
/// * Yarım kalan baytlar bekletilir; kanal/örnek hizası hiçbir zaman bozulmaz.
struct ClockedAudio<W: Write> {
    sink: W,
    rate: u32,
    /// Dosyaya yazılmış örnek karesi sayısı (= ses dosyasındaki konum).
    written: u64,
    /// Henüz tam kare oluşturmayan baytlar.
    pending: Vec<u8>,
    started: bool,
}

impl<W: Write> ClockedAudio<W> {
    /// Saatin bu kadar gerisinde kalınca sessizlik eklenir (sn).
    const PAD_TOLERANCE: f64 = 0.06;
    /// Saatin bu kadar önüne geçince fazla ses atılır (sn). Paket titreşimi
    /// (jitter) yüzünden gidip gelmesin diye dolgu eşiğinden büyük tutulur.
    const DROP_TOLERANCE: f64 = 0.10;

    fn new(sink: W, rate: u32) -> Self {
        Self {
            sink,
            rate: rate.max(1),
            written: 0,
            pending: Vec::new(),
            started: false,
        }
    }

    fn take_frames(&mut self, data: &[u8]) -> Vec<u8> {
        self.pending.extend_from_slice(data);
        let whole = self.pending.len() / AUDIO_FRAME_BYTES * AUDIO_FRAME_BYTES;
        self.pending.drain(..whole).collect()
    }

    /// Duraklatma sırasında gelen veriyi atar (bayt hizasını koruyarak).
    fn discard(&mut self, data: &[u8]) {
        let _ = self.take_frames(data);
        // Duraklatma sırasında kalan 1–3 bayt, devam ettikten sonra gelen
        // örneklerle birleştirilmemeli; aksi hâlde duraklatma sınırında ses
        // örneği kayar ve kanal hizası bozulabilir.
        self.pending.clear();
    }

    /// `elapsed`: parçanın alındığı andaki kayıt süresi (sn). Parçanın son örneği
    /// bu ana, ilk örneği `elapsed - parça süresi` anına karşılık gelir.
    fn push(&mut self, data: &[u8], elapsed: f64, muted: bool) -> std::io::Result<()> {
        let chunk = self.take_frames(data);
        if chunk.is_empty() {
            return Ok(());
        }
        let rate = self.rate as f64;
        let frames = (chunk.len() / AUDIO_FRAME_BYTES) as i64;
        let start = (elapsed.max(0.0) * rate).round() as i64 - frames;
        let diff = start - self.written as i64;
        let pad_tol = if self.started {
            (rate * Self::PAD_TOLERANCE) as i64
        } else {
            0 // ilk parça: başlangıç gecikmesi tam olarak doldurulur
        };
        let drop_tol = (rate * Self::DROP_TOLERANCE) as i64;
        let mut skip = 0usize;
        if diff > pad_tol {
            self.write_silence(diff as u64)?;
        } else if !self.started && diff < 0 {
            // İlk cihaz paketi kayıt başlangıcından önceki tampon örneklerini
            // içerebilir. Bu örnekleri yazmak sesi videonun önüne taşır; yalnızca
            // kayıt başlangıcından sonraki örnekleri tut.
            skip = ((-diff).min(frames)) as usize;
        } else if self.started && diff < -drop_tol {
            skip = ((-diff).min(frames)) as usize;
        }
        self.started = true;
        let body = &chunk[skip * AUDIO_FRAME_BYTES..];
        if body.is_empty() {
            return Ok(());
        }
        let body_frames = (body.len() / AUDIO_FRAME_BYTES) as u64;
        if muted {
            self.write_silence(body_frames)
        } else {
            self.sink.write_all(body)?;
            self.written += body_frames;
            Ok(())
        }
    }

    fn write_silence(&mut self, frames: u64) -> std::io::Result<()> {
        let zeros = [0u8; 16384];
        let mut left = frames as usize * AUDIO_FRAME_BYTES;
        while left > 0 {
            let n = left.min(zeros.len());
            self.sink.write_all(&zeros[..n])?;
            left -= n;
        }
        self.written += frames;
        Ok(())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.sink.flush()
    }
}

/// `read` kısa dönebilir; tamponu dosya sonuna kadar doldurur.
fn read_full(f: &mut impl Read, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut got = 0;
    while got < buf.len() {
        match f.read(&mut buf[got..]) {
            Ok(0) => break,
            Ok(n) => got += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(got)
}

/// İki örneği toplar; tepe noktalarını yumuşak sınırlayıcıyla (soft clip) bastırır.
/// Eski kod (a+b)/2 yapıyordu: tek kaynak konuşurken ses yarıya (−6 dB) düşüyordu.
fn mix_samples(a: i16, b: i16) -> i16 {
    let s = a as f32 + b as f32;
    let knee = 0.85 * 32767.0;
    let mag = s.abs();
    let out = if mag <= knee {
        s
    } else {
        let room = 32767.0 - knee;
        let over = mag - knee;
        s.signum() * (knee + room * (over / (over + room)))
    };
    out.round().clamp(-32768.0, 32767.0) as i16
}

fn combine_raw_audio(mic: &str, system: &str, wav: &str, rate: u32) -> Result<()> {
    let mut mic_file = File::open(mic)?;
    let mut system_file = File::open(system)?;
    let mut dst = WavSink::new(wav, rate)?;
    let mut a = vec![0u8; 65536];
    let mut b = vec![0u8; 65536];
    loop {
        // Her iki dosyadan da aynı bayt aralığı okunur; kısa okuma iki akışı
        // birbirine göre kaydıramaz.
        let na = read_full(&mut mic_file, &mut a)?;
        let nb = read_full(&mut system_file, &mut b)?;
        let n = na.max(nb);
        let aligned = n - (n % AUDIO_FRAME_BYTES);
        if aligned == 0 {
            break;
        }
        let mut mixed = vec![0u8; aligned];
        for i in (0..aligned).step_by(2) {
            let sa = if i + 1 < na { i16::from_le_bytes([a[i], a[i + 1]]) } else { 0 };
            let sb = if i + 1 < nb { i16::from_le_bytes([b[i], b[i + 1]]) } else { 0 };
            mixed[i..i + 2].copy_from_slice(&mix_samples(sa, sb).to_le_bytes());
        }
        dst.write(&mixed);
    }
    dst.finalize(rate);
    Ok(())
}

// ---------------------------------------------------------------- ekran
fn screen_loop(
    shared: Arc<Shared>,
    cfg: RecorderConfig,
    mut stdin: Option<ChildStdin>,
    tw: u32,
    th: u32,
    region: Option<(i32, i32, u32, u32)>,
    mon_origin: (i32, i32),
    mon_size: (u32, u32),
    has_mon: bool,
    streamer: Option<crate::stream::Streamer>,
    window_feed: Option<Arc<crate::window_capture::WindowFeed>>,
    crop_top: u32,
) -> Option<std::process::ExitStatus> {
    let mut recorder = None;
    let mut last_rgba: Option<(Vec<u8>, u32, u32)> = None;
    let mut still_mon = None;
    if has_mon && cfg.screen_on {
        if let Ok((mon, _, _, _, _)) = choose_monitor(&cfg) {
            if let Ok((rec, rx)) = mon.video_recorder() {
                let _ = rec.start();
                recorder = Some((rec, rx));
            } else {
                still_mon = Some(mon);
            }
        }
    }
    let mut last_still = Instant::now() - Duration::from_secs(5);
    // filigran görseli
    let wm_img: Option<RgbaImage> = cfg
        .wm_image
        .as_ref()
        .and_then(|p| image::open(p).ok())
        .map(|i| imageops::resize(&i.to_rgba8(), 150, 60, imageops::FilterType::Lanczos3));

    // Kare sayısı, arayüzdeki kayıt sayacıyla aynı saatten (duraklatmalar hariç) hesaplanır;
    // böylece başlangıç gecikmesi ve donanım takılmaları video süresini kısaltmaz.
    let mut written = 0u64;
    let mut pipe_dead = false;
    let mut last_bgr: Option<Vec<u8>> = None;
    let mut auto_zoom = AutoZoom::new();

    while !shared.stop.load(Ordering::SeqCst) {
        if shared.paused.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(50));
            continue;
        }
        // kare topla (kanal tıkanmasın diye sürekli boşalt)
        if let Some(feed) = window_feed.as_ref() {
            // Pencere modu: yakalayıcının son karesi alınır; yeni kare yoksa öncekiyle devam.
            if let Some(f) = feed.frame.lock().ok().and_then(|mut g| g.take()) {
                last_rgba = Some(f);
            }
            std::thread::sleep(Duration::from_millis(2));
        } else if let Some((rec, rx)) = recorder.as_ref() {
            match rx.recv_timeout(Duration::from_millis(3)) {
                Ok(f) => last_rgba = Some((f.raw, f.width, f.height)),
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    let _ = rec.stop();
                    recorder = None;
                }
                Err(_) => {}
            }
        } else if cfg.screen_on {
            if last_still.elapsed() > Duration::from_millis(33) {
                if let Some(mon) = still_mon.as_ref() {
                    if let Ok(img) = mon.capture_image() {
                        // Gerçek görüntü boyutu kullanılır (DPI ölçeklemede monitör
                        // boyutu ile yakalanan piksel boyutu farklı olabilir).
                        let (iw, ih) = (img.width(), img.height());
                        last_rgba = Some((img.into_raw(), iw, ih));
                    }
                }
                last_still = Instant::now();
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        if !cfg.screen_on || last_rgba.is_none() {
            if let Some(wf) = shared.webcam_frame() {
                last_rgba = Some((bgr_to_rgba(&wf.bgr), wf.w, wf.h));
            }
        }

        let elapsed = shared.elapsed();
        // ilk kare gelene kadar (en fazla ~1.5 sn) siyah kare yazma; sonra geriye dönük doldurulur
        if cfg.screen_on && last_rgba.is_none() && elapsed < 1.5 {
            std::thread::sleep(Duration::from_millis(3));
            continue;
        }
        let expected = (elapsed * cfg.fps.clamp(10, 60) as f64).floor() as u64;
        let to_write = expected.saturating_sub(written);
        if to_write == 0 {
            std::thread::sleep(Duration::from_millis(3));
            continue;
        }
        let blank = vec![0u8; (tw * th * 3) as usize];
        // Pencere modunda karenin çıktıya yerleşimi (ölçek, x ofseti, y ofseti).
        let mut win_fit: Option<(f32, f32, f32)> = None;
        let mut bgr = if let (Some(_), Some((raw, fw, fh))) = (window_feed.as_ref(), last_rgba.as_ref()) {
            let (f, s, ox, oy) =
                crate::window_capture::fit_rgba_to_bgr(raw, *fw, *fh, crop_top, tw, th);
            win_fit = Some((s, ox, oy));
            f
        } else if let Some((raw, fw, fh)) = last_rgba.as_ref() {
            let crop = if let Some((rx, ry, rw, rh)) = region {
                let sx = if mon_size.0 > 0 {
                    *fw as f32 / mon_size.0 as f32
                } else {
                    1.0
                };
                let sy = if mon_size.1 > 0 {
                    *fh as f32 / mon_size.1 as f32
                } else {
                    1.0
                };
                Some((
                    (((rx - mon_origin.0) as f32) * sx).max(0.0) as u32,
                    (((ry - mon_origin.1) as f32) * sy).max(0.0) as u32,
                    (rw as f32 * sx) as u32,
                    (rh as f32 * sy) as u32,
                ))
            } else {
                None
            };
            bgr_frame_from_rgba(raw, *fw, *fh, crop, tw, th)
        } else {
            blank
        };

        // imlecin kare (tw×th) içindeki konumu
        let window_rect = window_feed
            .as_ref()
            .and_then(|f| f.rect.lock().ok().and_then(|g| *g));
        let cursor_in_frame: Option<(f32, f32)> = if let Some(feed_rect) = window_feed.as_ref().map(|_| window_rect) {
            // Pencere modu: imleç pencereye göre konumlanır; pencere dışındaysa çizilmez.
            let img_size = last_rgba.as_ref().map(|(_, fw, fh)| (*fw, *fh));
            match (feed_rect, util::cursor_pos(), win_fit, img_size) {
                (Some((wx, wy, ww, wh)), Some((cx, cy)), Some((s, ox, oy)), Some((fw, fh))) => {
                    // Ekran koordinatı → pencere görüntüsü pikseli (DPI / çerçeve farkına karşı ölçekli)
                    let kx = fw as f32 / ww.max(1) as f32;
                    let ky = fh as f32 / wh.max(1) as f32;
                    let lx = (cx - wx) as f32 * kx;
                    let ly = (cy - wy) as f32 * ky - crop_top as f32;
                    let vis_h = fh.saturating_sub(crop_top) as f32;
                    if lx < 0.0 || ly < 0.0 || lx > fw as f32 || ly > vis_h {
                        None
                    } else {
                        Some((lx * s + ox, ly * s + oy))
                    }
                }
                _ => None,
            }
        } else { util::cursor_pos().map(|(cx, cy)| {
            let mut x = cx as f32 - mon_origin.0 as f32;
            let mut y = cy as f32 - mon_origin.1 as f32;
            if let Some((rx, ry, rw, rh)) = region {
                x -= rx as f32;
                y -= ry as f32;
                if rw > 0 && rh > 0 {
                    x *= tw as f32 / rw as f32;
                    y *= th as f32 / rh as f32;
                }
            }
            (x, y)
        }) };
        let mut zoom_view: Option<(f32, f32, f32)> = None;
        if cfg.auto_zoom {
            let (z, zx, zy) = auto_zoom.update(
                elapsed,
                cfg.auto_zoom_level,
                cfg.auto_zoom_hold as f64,
                cfg.auto_zoom_click_only,
                cursor_in_frame,
                util::mouse_buttons_down(),
                tw as f32,
                th as f32,
            );
            zoom_view = apply_zoom_smooth(&mut bgr, tw, th, z, zx, zy);
        } else {
            apply_zoom_bgr(
                &mut bgr,
                tw,
                th,
                shared.zoom(),
                *shared.zoom_center.lock().unwrap(),
            );
        }

        // PiP
        if cfg.pip_enabled && cfg.webcam_on {
            if let Some(wf) = shared.webcam_frame() {
                let (pw, ph) = (
                    util::round_even(cfg.pip_size.0),
                    util::round_even(cfg.pip_size.1),
                );
                if let Some(src) = RgbaImage::from_raw(wf.w, wf.h, bgr_to_rgba(&wf.bgr)) {
                    draw_shaped_pip(&mut bgr, tw, th, &src, &cfg.pip_shape, pw, ph, &cfg.pip_pos);
                }
            }
        }

        // çizim
        let ops = shared.ops.lock().map(|o| o.clone()).unwrap_or_default();
        if !ops.is_empty() {
            let layer = draw::rasterize(&ops, tw, th);
            draw::composite_over_bgr(&mut bgr, tw, th, &layer);
        }

        // imleç
        if cfg.cursor_hl {
            if let Some((mut x, mut y)) = cursor_in_frame {
                if let Some((vx, vy, k)) = zoom_view {
                    x = (x - vx) * k;
                    y = (y - vy) * k;
                }
                let (r, g, b) = util::hex_rgb(&cfg.cursor_color);
                let col = [b, g, r];
                let sz = cfg.cursor_sz.max(4) as f32;
                circle_bgr(&mut bgr, tw, th, x, y, sz, col, 2, false);
                circle_bgr(&mut bgr, tw, th, x, y, 4.0, col, 1, true);
                circle_bgr(&mut bgr, tw, th, x, y, sz + 4.0, col, 1, false);
            }
        }

        // filigran
        if cfg.wm_enabled {
            let mut wm_layer = vec![0u8; (tw * th * 4) as usize];
            if !cfg.wm_text.trim().is_empty() {
                let text = cfg.wm_text.as_str();
                let size = 22.0f32;
                let twidth = (text.chars().count() as f32 * size * 0.62).max(20.0) as i32;
                let theight = (size * 1.4) as i32;
                let (px, py) = corner_pos(
                    &cfg.wm_pos,
                    twidth as u32 + 8,
                    theight as u32 + 4,
                    tw,
                    th,
                    16,
                );
                // arka plan
                for yy in py.max(0)..(py + theight + 4).min(th as i32) {
                    for xx in px.max(0)..(px + twidth + 8).min(tw as i32) {
                        let i = ((yy as u32 * tw + xx as u32) * 4) as usize;
                        wm_layer[i + 3] = (255.0 * cfg.wm_opacity * 0.5) as u8;
                    }
                }
                draw::draw_text_rgba(
                    &mut wm_layer,
                    tw,
                    th,
                    text,
                    (px + 4) as f32,
                    (py + 2) as f32,
                    size,
                    [255, 255, 255],
                    cfg.wm_opacity,
                );
            }
            if let Some(img) = wm_img.as_ref() {
                let (px, py) = corner_pos(&cfg.wm_pos, img.width(), img.height(), tw, th, 16);
                for y in 0..img.height() {
                    for x in 0..img.width() {
                        let (dx, dy) = (px + x as i32, py + y as i32);
                        if dx < 0 || dy < 0 || dx >= tw as i32 || dy >= th as i32 {
                            continue;
                        }
                        let p = img.get_pixel(x, y);
                        let a = p[3] as f32 / 255.0 * cfg.wm_opacity;
                        let i = ((dy as u32 * tw + dx as u32) * 4) as usize;
                        wm_layer[i] = p[0];
                        wm_layer[i + 1] = p[1];
                        wm_layer[i + 2] = p[2];
                        wm_layer[i + 3] = (a * 255.0) as u8;
                    }
                }
            }
            draw::composite_over_bgr(&mut bgr, tw, th, &wm_layer);
        }

        if let Some(s) = streamer.as_ref() {
            s.send(&bgr);
        }
        if let Some(stdin) = stdin.as_mut() {
            for _ in 0..to_write {
                if stdin.write_all(&bgr).is_err() {
                    pipe_dead = true;
                    break;
                }
            }
        } else {
            pipe_dead = true;
        }
        written += to_write;
        last_bgr = Some(bgr);
        if pipe_dead {
            break;
        }
    }

    // Durdurma anında eksik kalan kareleri son kareyle tamamla (süre tam tutsun)
    if !pipe_dead {
        let expected = (shared.elapsed() * cfg.fps.clamp(10, 60) as f64).round() as u64;
        let missing = expected.saturating_sub(written);
        if let (Some(stdin), Some(frame)) = (stdin.as_mut(), last_bgr.as_ref()) {
            for _ in 0..missing {
                if stdin.write_all(frame).is_err() {
                    break;
                }
            }
        }
    }

    if let Some((rec, _rx)) = recorder {
        let _ = rec.stop();
    }
    drop(stdin);
    drop(streamer); // yayın ffmpeg'ini düzgünce kapatır
    None
}

fn bgr_to_rgba(bgr: &[u8]) -> Vec<u8> {
    let mut out = vec![255u8; bgr.len() / 3 * 4];
    for i in 0..bgr.len() / 3 {
        out[i * 4] = bgr[i * 3 + 2];
        out[i * 4 + 1] = bgr[i * 3 + 1];
        out[i * 4 + 2] = bgr[i * 3];
        out[i * 4 + 3] = 255;
    }
    out
}

/// Webcam çözünürlük sorgusu (dshow destekli çözünürlükler denenir).
pub fn query_webcam_resolutions(cam_idx: usize) -> Vec<(u32, u32)> {
    let vids = util::video_devices();
    let name = vids
        .get(cam_idx)
        .cloned()
        .or_else(|| vids.first().cloned())
        .unwrap_or_default();
    if name.is_empty() {
        return vec![(1280, 720)];
    }
    let mut supported = Vec::new();
    for (w, h) in [
        (3840, 2160),
        (1920, 1080),
        (1280, 720),
        (854, 480),
        (640, 360),
    ] {
        let child = util::ffmpeg()
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "dshow",
                "-video_size",
                &format!("{w}x{h}"),
                "-i",
                &format!("video={name}"),
                "-frames:v",
                "1",
                "-f",
                "null",
                "-",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        if let Ok(mut c) = child {
            std::thread::sleep(Duration::from_millis(700));
            match c.try_wait() {
                Ok(Some(st)) if st.success() => supported.push((w, h)),
                Ok(Some(_)) => {}
                _ => {
                    let _ = c.kill();
                }
            }
        }
    }
    if supported.is_empty() {
        vec![(1280, 720)]
    } else {
        supported
    }
}

/// Kamera cihaz listesinin boş olması durumunda kullanılacak komut denemesi.
pub fn camera_command_debug(name: &str) -> Command {
    let mut c = util::ffmpeg();
    c.args([
        "-f",
        "dshow",
        "-i",
        &format!("video={name}"),
        "-frames:v",
        "1",
        "-f",
        "null",
        "-",
    ]);
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_screen_short_clip() {
        let dir = std::env::temp_dir().join("aptoza_record_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut cfg = crate::model::RecorderConfig::default();
        cfg.screen_on = true;
        cfg.webcam_on = false;
        cfg.audio_on = false;
        cfg.fps = 30;
        cfg.quality = 26;
        cfg.output_dir = dir.to_string_lossy().to_string();

        let eng = Engine::new(Arc::new(Mutex::new(Vec::new())));
        eng.start(cfg).expect("kayıt başlatılamadı");
        std::thread::sleep(Duration::from_secs(3));
        eng.stop();

        let mut done = None;
        for _ in 0..300 {
            if let Some(EngineEvent::Done { ok, path, message }) = eng.poll() {
                done = Some((ok, path, message));
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let (ok, path, message) = done.expect("kayıt tamamlanmadı");
        assert!(ok, "kayıt hatası: {message:?}");
        let path = path.expect("çıktı yolu yok");
        let meta = std::fs::metadata(&path).expect("kayıt dosyası yok");
        assert!(meta.len() > 10_000, "kayıt çok küçük: {}", meta.len());
        let dur = crate::util::duration(&path);
        assert!(dur > 1.5, "kayıt süresi beklenenden kısa: {dur}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod auto_zoom_tests {
    use super::*;

    #[test]
    fn auto_zoom_in_on_click_then_out_after_hold() {
        let mut az = AutoZoom::new();
        let (w, h) = (1920.0, 1080.0);
        let mut t = 0.0;
        // tıklamadan zoom yok
        for _ in 0..30 {
            t += 1.0 / 30.0;
            let (z, _, _) = az.update(t, 2.0, 1.5, true, Some((400.0, 300.0)), false, w, h);
            assert!(z < 1.01);
        }
        // tıkla: 1 sn içinde yakınlaşır ve imlece odaklanır
        let mut last = (1.0, 0.0, 0.0);
        for i in 0..30 {
            t += 1.0 / 30.0;
            last = az.update(t, 2.0, 1.5, true, Some((400.0, 300.0)), i == 0, w, h);
        }
        assert!(last.0 > 1.8, "zoom {}", last.0);
        assert!((last.1 - 400.0).abs() < 30.0 && (last.2 - 300.0).abs() < 30.0);
        // tıklama yok: hold sonrası uzaklaşır
        for _ in 0..150 {
            t += 1.0 / 30.0;
            last = az.update(t, 2.0, 1.5, true, Some((400.0, 300.0)), false, w, h);
        }
        assert!(last.0 < 1.05, "zoom {}", last.0);
    }

    #[test]
    fn smooth_zoom_view_and_size() {
        let (w, h) = (64u32, 48u32);
        let mut f = vec![128u8; (w * h * 3) as usize];
        let v = apply_zoom_smooth(&mut f, w, h, 2.0, 10.0, 10.0).unwrap();
        assert_eq!(f.len(), (w * h * 3) as usize);
        assert!((v.2 - 2.0).abs() < 1e-3 && v.0 == 0.0 && v.1 == 0.0);
        assert!(apply_zoom_smooth(&mut f, w, h, 1.0, 0.0, 0.0).is_none());
    }
}

#[cfg(test)]
mod audio_sync_tests {
    use super::*;

    #[test]
    fn loopback_silence_gaps_are_filled() {
        let rate = 48000u32;
        let mut t = ClockedAudio::new(Vec::new(), rate);
        let mut el = 0.5;
        while el < 1.0 {
            el += 0.01;
            t.push(&vec![1u8; 480 * 4], el, false).unwrap();
        }
        // 1.0–3.0 sn arası hiç paket yok (sistemde ses çalmıyor)
        el = 3.0;
        while el < 4.0 {
            el += 0.01;
            t.push(&vec![1u8; 480 * 4], el, false).unwrap();
        }
        let secs = t.written as f64 / rate as f64;
        assert!((secs - 4.0).abs() < 0.03, "süre {secs}");
        let at = |s: f64| t.sink[(s * rate as f64) as usize * 4];
        assert_eq!(at(0.3), 0);
        assert_eq!(at(0.8), 1);
        assert_eq!(at(2.0), 0);
        assert_eq!(at(3.5), 1);
    }

    #[test]
    fn device_clock_drift_stays_bounded() {
        for frames in [479usize, 481] {
            let mut t = ClockedAudio::new(Vec::new(), 48000);
            let mut el = 0.0;
            for _ in 0..60000 {
                el += 0.01;
                t.push(&vec![0u8; frames * 4], el, false).unwrap();
            }
            let d = t.written as f64 / 48000.0 - el;
            assert!(d.abs() < 0.11, "sapma {d}");
        }
    }

    #[test]
    fn unaligned_reads_keep_frame_alignment() {
        let mut t = ClockedAudio::new(Vec::new(), 48000);
        t.push(&[1, 2, 3], 0.0, false).unwrap();
        t.discard(&[4, 5]);
        // `elapsed`, parçanın son örneğinin kayıt saatidir; tek karelik parça
        // 1/48000 sn sürer. 0.0 verilirse ilk parça kayıt öncesi sayılıp atılır.
        t.push(&[6, 7, 8, 9, 10], 1.0 / 48000.0, false).unwrap();
        // Duraklatma öncesi/ sırasında kalan parçalı örnekler atılmalı.
        assert_eq!(t.sink, vec![6, 7, 8, 9]);
    }

    #[test]
    fn first_buffer_does_not_include_pre_recording_audio() {
        let rate = 1000u32;
        let mut t = ClockedAudio::new(Vec::new(), rate);
        // 100 örnek, kayıt saatinin 50 ms öncesinden başlayıp 50 ms sonrasında biter.
        let mut data = Vec::with_capacity(100 * AUDIO_FRAME_BYTES);
        for _ in 0..100 {
            data.extend_from_slice(&[1, 0, 1, 0]);
        }
        t.push(&data, 0.05, false).unwrap();
        assert_eq!(t.written, 50);
        assert_eq!(t.sink.len(), 50 * AUDIO_FRAME_BYTES);
    }

    #[test]
    fn mix_does_not_halve_single_source() {
        assert_eq!(mix_samples(1000, 0), 1000);
        // İki tam ölçekli kaynak taşmadan, tepe sınıra yakın kalmalı.
        let peak = mix_samples(30000, 30000);
        assert!(peak > 32000, "tepe {peak}");
        let neg = mix_samples(-30000, -30000);
        assert!(neg < -32000, "tepe {neg}");
    }
}
