//! Ortak yardımcılar: ffmpeg/ffprobe, dosya yolları, ekran görüntüsü, aygıt listeleri.
use anyhow::{anyhow, Context, Result};
use chrono::Local;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Windows'ta konsol penceresi açmadan komut oluşturur.
pub fn cmd(program: &str) -> Command {
    let mut c = Command::new(program);
    #[cfg(windows)]
    c.creation_flags(CREATE_NO_WINDOW);
    c
}

pub fn ffmpeg() -> Command {
    cmd("ffmpeg")
}

pub fn ffprobe_bin() -> Command {
    cmd("ffprobe")
}

pub fn ffplay() -> Command {
    cmd("ffplay")
}

pub fn run(program: &str, args: &[String]) -> Result<Output> {
    let out = cmd(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .with_context(|| format!("{program} çalıştırılamadı"))?;
    Ok(out)
}

pub fn ffmpeg_ok(args: &[String]) -> Result<(), String> {
    let out = run("ffmpeg", args).map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(last_error_lines(&String::from_utf8_lossy(&out.stderr), 8))
    }
}

pub fn last_error_lines(text: &str, n: usize) -> String {
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let start = lines.len().saturating_sub(n);
    lines[start..].join("\n")
}

pub fn which(name: &str) -> bool {
    run(name, &["-version".to_string()])
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn stamp() -> String {
    Local::now().format("%Y%m%d_%H%M%S").to_string()
}

pub fn human_time(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    format!("{:02}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60)
}

pub fn mmss(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    format!("{:02}:{:02}", s / 60, s % 60)
}

pub fn home_dir() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
}

pub fn default_output_dir() -> PathBuf {
    home_dir().join("Videos")
}

pub fn settings_path() -> PathBuf {
    home_dir().join(".ekran_kayit_pro.json")
}

/// Timeline otomatik kayıt (kurtarma) dosyası.
pub fn autosave_path() -> PathBuf {
    home_dir().join(".aptoza_timeline_autosave.aptproj")
}

pub fn temp_dir() -> PathBuf {
    std::env::temp_dir()
}

/// Her çağrıda benzersiz geçici dosya yolu (aynı saniyede birden çok iş parçacığı çakışmasın).
pub fn unique_temp(ext: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    temp_dir().join(format!(
        "aptoza_{}_{}_{}.{}",
        std::process::id(),
        stamp(),
        n,
        ext
    ))
}

pub fn ensure_parent(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)
            .with_context(|| format!("Çıktı klasörü oluşturulamadı: {}", parent.display()))?;
    }
    Ok(())
}

pub fn round_even(v: u32) -> u32 {
    let v = v.max(2);
    v - (v % 2)
}

/// ffprobe süresi (saniye).
pub fn duration(path: &str) -> f64 {
    let out = ffprobe_bin()
        .args([
            "-v",
            "quiet",
            "-show_entries",
            "format=duration",
            "-of",
            "csv=p=0",
            path,
        ])
        .output();
    match out {
        Ok(o) => String::from_utf8_lossy(&o.stdout)
            .trim()
            .parse::<f64>()
            .unwrap_or(0.0),
        Err(_) => 0.0,
    }
}

/// İlk ses akışının örnekleme frekansı (Hz); okunamazsa None.
pub fn audio_sample_rate(path: &str) -> Option<u32> {
    let out = ffprobe_bin()
        .args([
            "-v",
            "error",
            "-select_streams",
            "a:0",
            "-show_entries",
            "stream=sample_rate",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            path,
        ])
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|v| *v >= 8000)
}

/// İlk video akışının kare hızı; okunamazsa 30.
pub fn video_fps(path: &str) -> f64 {
    let out = ffprobe_bin()
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=r_frame_rate",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            path,
        ])
        .output();
    let Ok(o) = out else { return 30.0 };
    let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
    let v = match s.split_once('/') {
        Some((a, b)) => {
            let (a, b) = (
                a.parse::<f64>().unwrap_or(0.0),
                b.parse::<f64>().unwrap_or(1.0),
            );
            if b > 0.0 {
                a / b
            } else {
                0.0
            }
        }
        None => s.parse::<f64>().unwrap_or(0.0),
    };
    if v.is_finite() && (1.0..=120.0).contains(&v) {
        v
    } else {
        30.0
    }
}

pub fn has_audio(path: &str) -> bool {
    let out = ffprobe_bin()
        .args([
            "-v",
            "error",
            "-select_streams",
            "a:0",
            "-show_entries",
            "stream=codec_name",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            path,
        ])
        .output();
    out.map(|o| !String::from_utf8_lossy(&o.stdout).trim().is_empty())
        .unwrap_or(false)
}

pub fn dimensions(path: &str) -> (u32, u32) {
    let out = ffprobe_bin()
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height",
            "-of",
            "csv=p=0",
            path,
        ])
        .output();
    if let Ok(o) = out {
        let s = String::from_utf8_lossy(&o.stdout);
        let mut it = s.trim().split(',');
        if let (Some(w), Some(h)) = (it.next(), it.next()) {
            if let (Ok(w), Ok(h)) = (w.trim().parse::<u32>(), h.trim().parse::<u32>()) {
                return (w, h);
            }
        }
    }
    (1920, 1080)
}

/// `dimensions` sonucunu yola göre önbellekler (ffprobe'u tekrar tekrar çalıştırmamak için).
pub fn dimensions_cached(path: &str) -> (u32, u32) {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<String, (u32, u32)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(g) = cache.lock() {
        if let Some(v) = g.get(path) {
            return *v;
        }
    }
    let v = dimensions(path);
    if let Ok(mut g) = cache.lock() {
        g.insert(path.to_string(), v);
    }
    v
}

pub fn hex_rgb(hex: &str) -> (u8, u8, u8) {
    let h = hex.trim_start_matches('#');
    // `get` char sınırı dışına denk gelirse panik yerine None döner (UTF-8 güvenli).
    match (h.get(0..2), h.get(2..4), h.get(4..6)) {
        (Some(r), Some(g), Some(b)) => (
            u8::from_str_radix(r, 16).unwrap_or(255),
            u8::from_str_radix(g, 16).unwrap_or(255),
            u8::from_str_radix(b, 16).unwrap_or(255),
        ),
        _ => (255, 255, 255),
    }
}

pub fn rgb_hex(r: u8, g: u8, b: u8) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub fn ff_hex(hex: &str) -> String {
    let (r, g, b) = hex_rgb(hex);
    format!("{r:02X}{g:02X}{b:02X}")
}

/// ffmpeg drawtext için metin kaçışı.
pub fn escape_drawtext(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace(':', "\\:")
        .replace(',', "\\,")
        .replace('%', "\\%")
}

pub fn windows_font() -> String {
    let win = std::env::var("windir").unwrap_or_else(|_| "C:\\Windows".into());
    format!(
        "{}/Fonts/arial.ttf",
        win.replace('\\', "/").replace(':', "\\:")
    )
}

/// Metin katmanlarında seçilebilen yazı tipi aileleri (Windows yazı tipleri).
pub const FONT_FAMILIES: [&str; 12] = [
    "Arial",
    "Segoe UI",
    "Calibri",
    "Verdana",
    "Tahoma",
    "Times New Roman",
    "Georgia",
    "Trebuchet MS",
    "Impact",
    "Comic Sans MS",
    "Consolas",
    "Courier New",
];

/// (normal, kalın, italik, kalın+italik) dosya adları.
fn font_files(family: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    match family {
        "Segoe UI" => (
            "segoeui.ttf",
            "segoeuib.ttf",
            "segoeuii.ttf",
            "segoeuiz.ttf",
        ),
        "Calibri" => (
            "calibri.ttf",
            "calibrib.ttf",
            "calibrii.ttf",
            "calibriz.ttf",
        ),
        "Verdana" => (
            "verdana.ttf",
            "verdanab.ttf",
            "verdanai.ttf",
            "verdanaz.ttf",
        ),
        "Tahoma" => ("tahoma.ttf", "tahomabd.ttf", "tahoma.ttf", "tahomabd.ttf"),
        "Times New Roman" => ("times.ttf", "timesbd.ttf", "timesi.ttf", "timesbi.ttf"),
        "Georgia" => (
            "georgia.ttf",
            "georgiab.ttf",
            "georgiai.ttf",
            "georgiaz.ttf",
        ),
        "Trebuchet MS" => ("trebuc.ttf", "trebucbd.ttf", "trebucit.ttf", "trebucbi.ttf"),
        "Impact" => ("impact.ttf", "impact.ttf", "impact.ttf", "impact.ttf"),
        "Comic Sans MS" => ("comic.ttf", "comicbd.ttf", "comic.ttf", "comicbd.ttf"),
        "Consolas" => (
            "consola.ttf",
            "consolab.ttf",
            "consolai.ttf",
            "consolaz.ttf",
        ),
        "Courier New" => ("cour.ttf", "courbd.ttf", "couri.ttf", "courbi.ttf"),
        _ => ("arial.ttf", "arialbd.ttf", "ariali.ttf", "arialbi.ttf"),
    }
}

/// Yazı tipi dosyasının yolu (kaçışsız, `/` ayraçlı). Bulunamazsa Arial'a, o da yoksa
/// sistemde bulunan bir yedek yazı tipine düşer.
pub fn font_path(family: &str, bold: bool, italic: bool) -> String {
    let win = std::env::var("windir").unwrap_or_else(|_| "C:\\Windows".into());
    let dir = format!("{}/Fonts", win.replace('\\', "/"));
    let (r, b, i, bi) = font_files(family);
    let pick = match (bold, italic) {
        (true, true) => bi,
        (true, false) => b,
        (false, true) => i,
        _ => r,
    };
    let candidates = [
        format!("{dir}/{pick}"),
        format!("{dir}/{r}"),
        format!("{dir}/arial.ttf"),
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf".to_string(),
        "/usr/share/fonts/TTF/DejaVuSans.ttf".to_string(),
        "/Library/Fonts/Arial.ttf".to_string(),
    ];
    for c in candidates.iter() {
        if Path::new(c).is_file() {
            return c.clone();
        }
    }
    format!("{dir}/arial.ttf")
}

/// ffmpeg filtre seçeneği içinde kullanılacak dosya yolu kaçışı.
pub fn ff_path(p: &str) -> String {
    // Çağıranlar sonucu tek tırnak içine koyar. Yoldaki ' için tırnak kapatılır, hem filtre
    // grafiği hem seçenek çözümleyicisinden geçecek `\\\'` yazılır ve tırnak yeniden açılır.
    p.replace('\\', "/")
        .replace(':', "\\:")
        .replace('\'', r"'\\\''")
}

/// Videonun ekranda görünen boyutu (telefon videolarındaki 90°/270° döndürme bilgisi dahil).
pub fn display_dimensions(path: &str) -> (u32, u32) {
    let (w, h) = dimensions(path);
    let out = ffprobe_bin()
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream_side_data=rotation:stream_tags=rotate",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            path,
        ])
        .output();
    let rot = out
        .ok()
        .and_then(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .find_map(|l| l.trim().parse::<f64>().ok())
        })
        .unwrap_or(0.0);
    if (rot.abs().round() as i64) % 180 == 90 {
        (h, w)
    } else {
        (w, h)
    }
}

/// Filtre grafiğiyle ffmpeg çalıştırır. Windows komut satırı sınırı (~32 bin karakter)
/// uzun alt yazı / geçiş zincirlerinde aşıldığından, uzun grafikler dosyadan okutulur.
pub fn ffmpeg_graph(
    inputs: &[String],
    graph: &str,
    output: &[String],
    script: &Path,
) -> Result<(), String> {
    let build = |flag: &str, value: &str| -> Vec<String> {
        let mut a = inputs.to_vec();
        a.push(flag.to_string());
        a.push(value.to_string());
        a.extend_from_slice(output);
        a
    };
    let exec = |args: Vec<String>| run("ffmpeg", &args).map_err(|e| format!("{e:#}"));
    let o = if graph.len() < 6000 {
        exec(build("-filter_complex", graph))?
    } else {
        fs::write(script, graph).map_err(|e| e.to_string())?;
        let file = script.to_string_lossy().to_string();
        // ffmpeg 7+: -/filter_complex, eski sürümler: -filter_complex_script
        let first = exec(build("-/filter_complex", &file))?;
        if !first.status.success()
            && String::from_utf8_lossy(&first.stderr).contains("Unrecognized option")
        {
            exec(build("-filter_complex_script", &file))?
        } else {
            first
        }
    };
    if o.status.success() {
        return Ok(());
    }
    let err = String::from_utf8_lossy(&o.stderr);
    let interesting: Vec<&str> = err
        .lines()
        .filter(|l| {
            ["Error", "error", "Invalid", "No such", "failed", "matches no"]
                .iter()
                .any(|k| l.contains(k))
        })
        .collect();
    Err(if interesting.is_empty() {
        last_error_lines(&err, 8)
    } else {
        last_error_lines(&interesting.join("\n"), 6)
    })
}

/// dshow aygıtlarını listeler (video/audio adları).
pub fn dshow_devices(kind: &str) -> Vec<String> {
    let out = ffmpeg()
        .args([
            "-hide_banner",
            "-list_devices",
            "true",
            "-f",
            "dshow",
            "-i",
            "dummy",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output();
    let mut names = Vec::new();
    if let Ok(o) = out {
        let text = String::from_utf8_lossy(&o.stderr).to_string();
        for line in text.lines() {
            let low = line.to_lowercase();
            if low.contains(&format!("({kind})")) {
                if let (Some(a), Some(b)) = (line.find('"'), line.rfind('"')) {
                    if b > a + 1 {
                        names.push(line[a + 1..b].to_string());
                    }
                }
            }
        }
    }
    names
}

pub fn audio_devices() -> Vec<String> {
    dshow_devices("audio")
}

pub fn video_devices() -> Vec<String> {
    dshow_devices("video")
}

/// Ana monitör / bölge yakalama (xcap) - RGBA döner.
pub fn capture_rgba(region: Option<(i32, i32, u32, u32)>) -> Result<image::RgbaImage> {
    let monitors = xcap::Monitor::all().context("Monitörler listelenemedi")?;
    let mon = monitors
        .iter()
        .find(|m| m.is_primary().unwrap_or(false))
        .or_else(|| monitors.first())
        .ok_or_else(|| anyhow!("Monitör bulunamadı"))?;
    let img = mon.capture_image().context("Ekran görüntüsü alınamadı")?;
    if let Some((x, y, w, h)) = region {
        let mx = mon.x().unwrap_or(0);
        let my = mon.y().unwrap_or(0);
        let rx = (x - mx).max(0) as u32;
        let ry = (y - my).max(0) as u32;
        let rw = w.min(img.width().saturating_sub(rx));
        let rh = h.min(img.height().saturating_sub(ry));
        if rw > 1 && rh > 1 {
            return Ok(image::imageops::crop_imm(&img, rx, ry, rw, rh).to_image());
        }
    }
    Ok(img)
}

pub fn save_rgba(path: &Path, img: &image::RgbaImage, fmt: &str) -> Result<()> {
    ensure_parent(path)?;
    let format = match fmt.to_lowercase().as_str() {
        "jpg" | "jpeg" => image::ImageFormat::Jpeg,
        "bmp" => image::ImageFormat::Bmp,
        "webp" => image::ImageFormat::WebP,
        "tiff" | "tif" => image::ImageFormat::Tiff,
        _ => image::ImageFormat::Png,
    };
    image::save_buffer_with_format(
        path,
        img.as_raw(),
        img.width(),
        img.height(),
        image::ColorType::Rgba8,
        format,
    )
    .with_context(|| format!("Görsel kaydedilemedi: {}", path.display()))
}

pub fn load_rgba(path: &str) -> Result<image::RgbaImage> {
    Ok(image::open(path).context("Görsel açılamadı")?.to_rgba8())
}

pub fn icon_data() -> Option<egui::IconData> {
    let data = include_bytes!("../ScreenCraft.ico");
    let dir = ico::IconDir::read(std::io::Cursor::new(data.as_slice())).ok()?;
    let mut best: Option<ico::IconImage> = None;
    for e in dir.entries() {
        if let Ok(img) = e.decode() {
            if best
                .as_ref()
                .map(|b| b.width() * b.height() < img.width() * img.height())
                .unwrap_or(true)
            {
                best = Some(img);
            }
        }
    }
    let img = best?;
    Some(egui::IconData {
        rgba: img.rgba_data().to_vec(),
        width: img.width(),
        height: img.height(),
    })
}

#[cfg(windows)]
pub fn cursor_pos() -> Option<(i32, i32)> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut p = POINT { x: 0, y: 0 };
    let ok = unsafe { GetCursorPos(&mut p) };
    if ok != 0 {
        Some((p.x, p.y))
    } else {
        None
    }
}

#[cfg(not(windows))]
pub fn cursor_pos() -> Option<(i32, i32)> {
    None
}

/// Sol veya sağ fare tuşu şu an basılı mı?
#[cfg(windows)]
pub fn mouse_buttons_down() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    unsafe {
        ((GetAsyncKeyState(0x01) as u16) & 0x8000 != 0)
            || ((GetAsyncKeyState(0x02) as u16) & 0x8000 != 0)
    }
}

#[cfg(not(windows))]
pub fn mouse_buttons_down() -> bool {
    false
}

/// Arka planda ffmpeg çalıştırıp bittiğinde dosya üretir; durumu string olarak paylaşır.
pub fn spawn_job<F>(status: std::sync::Arc<std::sync::Mutex<String>>, job: F)
where
    F: FnOnce() -> Result<String> + Send + 'static,
{
    std::thread::spawn(move || {
        if let Ok(mut s) = status.lock() {
            *s = "\u{F0067} İşleniyor... Lütfen bekleyin.".into();
        }
        match job() {
            Ok(msg) => {
                if let Ok(mut s) = status.lock() {
                    *s = msg;
                }
            }
            Err(e) => {
                if let Ok(mut s) = status.lock() {
                    *s = format!("\u{F0064} Hata: {}", shorten_tail(&e.to_string(), 400));
                }
            }
        }
    });
}

pub fn shorten(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(n).collect();
        out.push('…');
        out
    }
}

pub fn shorten_tail(s: &str, n: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= n {
        return s.to_string();
    }
    let start = chars.len().saturating_sub(n.saturating_sub(1));
    format!("…{}", chars[start..].iter().collect::<String>())
}

pub fn basename(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string())
}

pub fn list_dir_files(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(dir)
        .map(|rd| rd.filter_map(|e| e.ok().map(|x| x.path())).collect())
        .unwrap_or_default();
    v.sort();
    v
}

pub fn read_all_stdout(mut child: std::process::Child) -> Vec<u8> {
    let mut buf = Vec::new();
    if let Some(mut s) = child.stdout.take() {
        let _ = s.read_to_end(&mut buf);
    }
    buf
}

pub fn now_instant() -> Instant {
    Instant::now()
}

pub fn sleep_ms(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}
