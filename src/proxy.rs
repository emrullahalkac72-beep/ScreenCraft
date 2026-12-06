//! Proxy video sistemi: büyük/ağır kaynak videoların düşük çözünürlüklü, sık anahtar kareli
//! kopyalarını arka planda üretir. Timeline önizlemesi (kare çözme/sarma) proxy'yi kullanır;
//! dışa aktarma HER ZAMAN orijinal dosyalarla yapılır.
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{Arc, Mutex, MutexGuard};

use serde::{Deserialize, Serialize};

use crate::util;

/// Seçilebilir proxy yükseklikleri.
pub const HEIGHTS: [(u32, &str); 3] = [
    (360, "360p (en hızlı)"),
    (540, "540p (dengeli)"),
    (720, "720p (daha net)"),
];

/// Proxy ayarları (ayar dosyasında saklanır).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ProxyConfig {
    /// Önizlemede proxy kullan.
    pub enabled: bool,
    /// Proxy yüksekliği (piksel).
    pub height: u32,
    /// Timeline'a eklenen klipler için proxy'yi otomatik üret.
    pub auto: bool,
}

impl Default for ProxyConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            height: 540,
            auto: true,
        }
    }
}

/// Bir kaynağın proxy durumu.
#[derive(Clone, Debug, PartialEq)]
pub enum ProxyState {
    /// Proxy dosyası hazır.
    Ready,
    /// Şu an üretiliyor (0..1).
    Working(f32),
    /// Kuyrukta bekliyor.
    Queued,
    /// Üretilemedi (hata metni).
    Failed(String),
    /// Kaynak zaten proxy yüksekliğinden küçük/eşit: proxy gerekmez.
    NotNeeded,
    /// Henüz oluşturulmadı.
    Missing,
}

pub fn cache_dir() -> PathBuf {
    util::home_dir().join(".aptoza_proxy")
}

/// Kararlı (sürümden bağımsız) FNV-1a özeti.
fn fnv1a(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in data {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Kaynak yolu + boyut + değişme zamanı: dosya değişirse proxy de yenilenir.
fn source_key(src: &str) -> String {
    let canonical = std::fs::canonicalize(src)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| src.to_string());
    let (len, mtime_ns) = std::fs::metadata(src)
        .map(|m| {
            let t = m
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            (m.len(), t)
        })
        .unwrap_or((0, 0));
    format!("{:016x}", fnv1a(format!("{canonical}|{len}|{mtime_ns}").as_bytes()))
}

pub fn proxy_path(src: &str, height: u32) -> PathBuf {
    cache_dir().join(format!("{}_{}p.mp4", source_key(src), height))
}

/// Hazır proxy dosyası varsa yolunu verir.
pub fn existing(src: &str, height: u32) -> Option<PathBuf> {
    let p = proxy_path(src, height);
    match std::fs::metadata(&p) {
        Ok(m) if m.is_file() && m.len() > 0 => Some(p),
        _ => None,
    }
}

/// Önizleme için kullanılacak kaynak: proxy açık ve hazırsa (proxy yolu, ölçek oranı),
/// değilse (orijinal yol, 1.0). Ölçek oranı, piksel bazlı efektleri (blur) uyarlamak içindir.
pub fn preview_source(src: &str, enabled: bool, height: u32) -> (String, f32) {
    if enabled {
        if let Some(p) = existing(src, height) {
            let oh = util::dimensions_cached(src).1.max(1) as f32;
            let ratio = (height as f32 / oh).clamp(0.05, 1.0);
            return (p.to_string_lossy().to_string(), ratio);
        }
    }
    (src.to_string(), 1.0)
}

/// Önbellekteki toplam boyut (bayt) ve dosya sayısı.
pub fn cache_stats() -> (u64, usize) {
    let mut total = 0u64;
    let mut n = 0usize;
    if let Ok(rd) = std::fs::read_dir(cache_dir()) {
        for e in rd.flatten() {
            if let Ok(m) = e.metadata() {
                if m.is_file() {
                    total += m.len();
                    n += 1;
                }
            }
        }
    }
    (total, n)
}

/// Önbelleği siler; silinen dosya sayısını döndürür.
pub fn clear_cache() -> usize {
    let mut n = 0;
    if let Ok(rd) = std::fs::read_dir(cache_dir()) {
        for e in rd.flatten() {
            if e.path().is_file() && std::fs::remove_file(e.path()).is_ok() {
                n += 1;
            }
        }
    }
    n
}

#[derive(Default)]
struct Inner {
    queue: VecDeque<(String, u32)>,
    current: Option<(String, u32, f32)>,
    running: bool,
    cancel: bool,
    failed: HashMap<String, String>,
    skipped: HashSet<(String, u32)>,
    /// Her iş bittiğinde artar: arayüz önizlemeyi yenilesin diye.
    generation: u64,
}

/// Arka plan proxy üreticisi (tek işçi iş parçacığı, sırayla çalışır).
#[derive(Clone, Default)]
pub struct Manager {
    inner: Arc<Mutex<Inner>>,
}

fn lock(m: &Mutex<Inner>) -> MutexGuard<'_, Inner> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Manager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Proxy üretimini kuyruğa ekler (zaten hazır/kuyrukta/üretiliyorsa yok sayılır).
    pub fn enqueue(&self, src: &str, height: u32) {
        if existing(src, height).is_some() {
            return;
        }
        let spawn = {
            let mut g = lock(&self.inner);
            let key = (src.to_string(), height);
            if g.skipped.contains(&key)
                || g.queue.iter().any(|q| *q == key)
                || g.current.as_ref().map(|c| (&c.0, c.1)) == Some((&key.0, key.1))
            {
                return;
            }
            g.failed.remove(src);
            g.queue.push_back(key);
            g.cancel = false;
            if g.running {
                false
            } else {
                g.running = true;
                true
            }
        };
        if spawn {
            let inner = self.inner.clone();
            std::thread::spawn(move || worker(inner));
        }
    }

    /// Kuyruğu boşaltır ve çalışan işi durdurur.
    pub fn cancel_all(&self) {
        let mut g = lock(&self.inner);
        g.queue.clear();
        if g.current.is_some() {
            g.cancel = true;
        }
    }

    pub fn state(&self, src: &str, height: u32) -> ProxyState {
        if existing(src, height).is_some() {
            return ProxyState::Ready;
        }
        let g = lock(&self.inner);
        if let Some((s, h, p)) = &g.current {
            if s == src && *h == height {
                return ProxyState::Working(*p);
            }
        }
        if g.queue.iter().any(|(s, h)| s == src && *h == height) {
            return ProxyState::Queued;
        }
        if g.skipped.contains(&(src.to_string(), height)) {
            return ProxyState::NotNeeded;
        }
        if let Some(e) = g.failed.get(src) {
            return ProxyState::Failed(e.clone());
        }
        ProxyState::Missing
    }

    /// (kuyrukta bekleyen, şu an üretilen yol + ilerleme)
    pub fn activity(&self) -> (usize, Option<(String, f32)>) {
        let g = lock(&self.inner);
        (
            g.queue.len(),
            g.current.as_ref().map(|c| (c.0.clone(), c.2)),
        )
    }

    pub fn is_busy(&self) -> bool {
        let g = lock(&self.inner);
        g.running || !g.queue.is_empty()
    }

    pub fn generation(&self) -> u64 {
        lock(&self.inner).generation
    }
}

enum Outcome {
    Made,
    Skipped,
    Cancelled,
}

fn worker(inner: Arc<Mutex<Inner>>) {
    loop {
        let (src, height) = {
            let mut g = lock(&inner);
            match g.queue.pop_front() {
                Some((s, h)) => {
                    g.current = Some((s.clone(), h, 0.0));
                    g.cancel = false;
                    (s, h)
                }
                None => {
                    g.running = false;
                    g.current = None;
                    g.cancel = false;
                    return;
                }
            }
        };
        let res = run_job(&inner, &src, height);
        let mut g = lock(&inner);
        match res {
            Ok(Outcome::Made) | Ok(Outcome::Cancelled) => {}
            Ok(Outcome::Skipped) => {
                g.skipped.insert((src.clone(), height));
            }
            Err(e) => {
                g.failed.insert(src.clone(), e);
            }
        }
        g.current = None;
        g.generation += 1;
    }
}

fn run_job(inner: &Arc<Mutex<Inner>>, src: &str, height: u32) -> Result<Outcome, String> {
    if !std::path::Path::new(src).exists() {
        return Err("Kaynak dosya bulunamadı".into());
    }
    let (_w, h) = util::dimensions_cached(src);
    if h <= height + 8 {
        return Ok(Outcome::Skipped);
    }
    let dur = util::duration(src).max(0.1);
    let out = proxy_path(src, height);
    std::fs::create_dir_all(cache_dir()).map_err(|e| format!("Önbellek klasörü açılamadı: {e}"))?;
    let tmp = out.with_extension("tmp.mp4");
    let _ = std::fs::remove_file(&tmp);

    // Sık anahtar kare (-g 12) → hızlı sarma; ultrafast → hızlı üretim; ses önizleme için tutulur.
    let args: Vec<String> = vec![
        "-y".into(),
        "-hide_banner".into(),
        "-loglevel".into(),
        "error".into(),
        "-nostats".into(),
        "-progress".into(),
        "pipe:1".into(),
        "-i".into(),
        src.into(),
        "-map".into(),
        "0:v:0".into(),
        "-map".into(),
        "0:a:0?".into(),
        "-vf".into(),
        format!("scale=-2:{height}:flags=bilinear,format=yuv420p"),
        "-c:v".into(),
        "libx264".into(),
        "-preset".into(),
        "ultrafast".into(),
        "-crf".into(),
        "28".into(),
        "-g".into(),
        "12".into(),
        "-keyint_min".into(),
        "12".into(),
        "-sc_threshold".into(),
        "0".into(),
        "-c:a".into(),
        "aac".into(),
        "-b:a".into(),
        "96k".into(),
        "-movflags".into(),
        "+faststart".into(),
        tmp.to_string_lossy().to_string(),
    ];
    let mut child = util::cmd("ffmpeg")
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("ffmpeg çalıştırılamadı: {e}"))?;

    if let Some(stdout) = child.stdout.take() {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if let Some(v) = line.strip_prefix("out_time_ms=") {
                if let Ok(us) = v.trim().parse::<f64>() {
                    let p = ((us / 1_000_000.0) / dur).clamp(0.0, 1.0) as f32;
                    let mut g = lock(inner);
                    if let Some(c) = g.current.as_mut() {
                        c.2 = p;
                    }
                }
            }
            if lock(inner).cancel {
                let _ = child.kill();
                let _ = child.wait();
                let _ = std::fs::remove_file(&tmp);
                return Ok(Outcome::Cancelled);
            }
        }
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    if !status.success() {
        let _ = std::fs::remove_file(&tmp);
        if lock(inner).cancel {
            return Ok(Outcome::Cancelled);
        }
        return Err(format!(
            "ffmpeg proxy üretemedi (kod {})",
            status.code().unwrap_or(-1)
        ));
    }
    // Windows'ta rename mevcut hedefi atomik olarak değiştirmeyebilir.
    // Yalnızca geçerli proxy bulunmadığı için eski/boş hedefi temizle.
    let _ = std::fs::remove_file(&out);
    std::fs::rename(&tmp, &out).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("Proxy dosyası yazılamadı: {e}")
    })?;
    Ok(Outcome::Made)
}
