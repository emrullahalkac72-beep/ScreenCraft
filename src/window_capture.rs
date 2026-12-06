//! Belirli bir pencereyi / web sayfasını (tarayıcı penceresi) kaydetme.
//!
//! * Pencere listesi ve küçük önizlemeler (seçici iletişim kutusu için).
//! * Kayıt sırasında arka planda pencere görüntüsü yakalayan iş parçacığı.
//!   Pencere doğrudan yakalanır (PrintWindow); başka pencerelerin altında kalsa,
//!   taşınsa ya da ScreenCraft'ın arkasında olsa bile görüntü alınır.
//! * Bazı uygulamalar (donanım hızlandırmalı / korumalı içerik) doğrudan yakalamada
//!   siyah kare verir. Bu durumda otomatik olarak "ekrandan kırpma" yöntemine geçilir.
//!
//! Geliştirici: Emrullah ALKAÇ
use crate::model::WindowTarget;
use crate::recorder::Shared;
use image::{imageops, RgbaImage};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Bilinen tarayıcı süreç adları (küçük harf, uzantısız).
const BROWSERS: &[&str] = &[
    "chrome", "msedge", "firefox", "opera", "opera_gx", "brave", "vivaldi", "browser",
    "yandex", "chromium", "iexplore", "waterfox", "librewolf", "arc", "thorium", "floorp",
];

pub fn is_browser_app(app: &str) -> bool {
    let a = app.to_lowercase();
    let a = a.trim_end_matches(".exe");
    BROWSERS.iter().any(|b| a == *b || a.contains(b))
        || a.contains("google chrome")
        || a.contains("microsoft edge")
}

/// Seçici listesinde gösterilen pencere bilgisi.
#[derive(Clone)]
pub struct WinInfo {
    pub id: u32,
    pub title: String,
    pub app: String,
    pub w: u32,
    pub h: u32,
    pub minimized: bool,
    pub browser: bool,
    pub thumb: Option<RgbaImage>,
}

impl WinInfo {
    pub fn target(&self) -> WindowTarget {
        WindowTarget {
            id: self.id,
            title: self.title.clone(),
            app: self.app.clone(),
        }
    }
}

/// Listede gösterilmeyecek sistem pencereleri.
fn is_system_window(title: &str, app: &str) -> bool {
    let t = title.trim();
    let a = app.to_lowercase();
    t.is_empty()
        || t == "Program Manager"
        || t == "Windows Input Experience"
        || t == "Windows Giriş Deneyimi"
        || t.starts_with("ScreenCraft")
        || a.contains("textinputhost")
        || a.contains("shellexperiencehost")
        || a.contains("searchhost")
        || a.contains("startmenuexperiencehost")
        || a.contains("lockapp")
}

/// Açık pencereleri listeler (en üstteki önce). `thumb_w > 0` ise önizleme de alınır.
pub fn list_windows(thumb_w: u32) -> Vec<WinInfo> {
    let own_pid = std::process::id();
    let Ok(all) = xcap::Window::all() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for w in all {
        if w.pid().map(|p| p == own_pid).unwrap_or(false) {
            continue;
        }
        let title = w.title().unwrap_or_default();
        let app = w.app_name().unwrap_or_default();
        if is_system_window(&title, &app) {
            continue;
        }
        let (ww, wh) = (w.width().unwrap_or(0), w.height().unwrap_or(0));
        let minimized = w.is_minimized().unwrap_or(false);
        if !minimized && (ww < 120 || wh < 80) {
            continue;
        }
        let Ok(id) = w.id() else { continue };
        let thumb = if thumb_w > 0 && !minimized {
            w.capture_image().ok().filter(|i| !looks_black(i)).map(|img| {
                let tw = thumb_w.min(img.width().max(1));
                let th = ((img.height() as f32 * tw as f32 / img.width().max(1) as f32) as u32)
                    .max(1);
                imageops::resize(&img, tw, th, imageops::FilterType::Triangle)
            })
        } else {
            None
        };
        out.push(WinInfo {
            id,
            browser: is_browser_app(&app),
            title,
            app,
            w: ww,
            h: wh,
            minimized,
            thumb,
        });
    }
    out
}

/// Hedef pencereyi bulur: önce kimlik, sonra uygulama + başlık, sonra uygulama adı.
/// (Tarayıcıda sekme değişince başlık değişir; kimlik sabit kalır.)
pub fn find_window(t: &WindowTarget) -> Option<xcap::Window> {
    let mut all = xcap::Window::all().ok()?;
    if let Some(i) = all.iter().position(|w| w.id().map(|i| i == t.id).unwrap_or(false)) {
        return Some(all.swap_remove(i));
    }
    if let Some(i) = all.iter().position(|w| {
        w.app_name().map(|a| a == t.app).unwrap_or(false)
            && w.title().map(|x| x == t.title).unwrap_or(false)
    }) {
        return Some(all.swap_remove(i));
    }
    all.into_iter().find(|w| {
        !t.app.is_empty()
            && w.app_name().map(|a| a == t.app).unwrap_or(false)
            && !w.is_minimized().unwrap_or(true)
            && w.width().unwrap_or(0) >= 120
    })
}

/// Pencerenin ekran üzerindeki dikdörtgeni (x, y, w, h).
pub fn window_rect(w: &xcap::Window) -> Option<(i32, i32, u32, u32)> {
    Some((w.x().ok()?, w.y().ok()?, w.width().ok()?, w.height().ok()?))
}

/// Görüntü tamamen (ya da neredeyse tamamen) siyah mı? Seyrek örnekleme ile hızlıdır.
pub fn looks_black(img: &RgbaImage) -> bool {
    let (w, h) = (img.width(), img.height());
    if w == 0 || h == 0 {
        return true;
    }
    let mut bright = 0u32;
    let mut total = 0u32;
    for gy in 1..12u32 {
        for gx in 1..12u32 {
            let p = img.get_pixel(gx * w / 12, gy * h / 12);
            total += 1;
            if p[0] as u32 + p[1] as u32 + p[2] as u32 > 24 {
                bright += 1;
            }
        }
    }
    bright * 50 < total // %2'den az aydınlık nokta
}

/// Pencerenin bulunduğu monitörden pencere alanını kırparak görüntü alır (yedek yöntem).
fn capture_from_screen(w: &xcap::Window) -> Option<RgbaImage> {
    let (x, y, ww, wh) = window_rect(w)?;
    let mon = w.current_monitor().ok()?;
    let (mx, my) = (mon.x().ok()?, mon.y().ok()?);
    let (mw, mh) = (mon.width().ok()?.max(1), mon.height().ok()?.max(1));
    let shot = mon.capture_image().ok()?;
    let sx = shot.width() as f32 / mw as f32;
    let sy = shot.height() as f32 / mh as f32;
    let cx = (((x - mx) as f32) * sx).max(0.0) as u32;
    let cy = (((y - my) as f32) * sy).max(0.0) as u32;
    if cx >= shot.width() || cy >= shot.height() {
        return None;
    }
    let cw = ((ww as f32 * sx) as u32).min(shot.width() - cx).max(2);
    let ch = ((wh as f32 * sy) as u32).min(shot.height() - cy).max(2);
    Some(imageops::crop_imm(&shot, cx, cy, cw, ch).to_image())
}

/// Tek seferlik pencere görüntüsü (ekran görüntüsü özelliği için).
pub fn capture_once(t: &WindowTarget, crop_top: u32) -> anyhow::Result<RgbaImage> {
    let w = find_window(t)
        .ok_or_else(|| anyhow::anyhow!("Seçilen pencere bulunamadı (kapatılmış olabilir)."))?;
    if w.is_minimized().unwrap_or(false) {
        anyhow::bail!("Seçilen pencere simge durumunda. Önce pencereyi geri yükleyin.");
    }
    let img = match w.capture_image() {
        Ok(i) if !looks_black(&i) => i,
        _ => capture_from_screen(&w)
            .ok_or_else(|| anyhow::anyhow!("Pencere görüntüsü alınamadı."))?,
    };
    Ok(crop_top_rgba(img, crop_top))
}

pub fn crop_top_rgba(img: RgbaImage, crop_top: u32) -> RgbaImage {
    if crop_top == 0 || crop_top + 16 >= img.height() {
        return img;
    }
    imageops::crop_imm(&img, 0, crop_top, img.width(), img.height() - crop_top).to_image()
}

/// Kayıt sırasında yakalayıcı iş parçacığı ile ekran döngüsü arasındaki ortak durum.
#[derive(Default)]
pub struct WindowFeed {
    /// En son yakalanan kare (RGBA, genişlik, yükseklik). Ekran döngüsü `take` eder.
    pub frame: Mutex<Option<(Vec<u8>, u32, u32)>>,
    /// Pencerenin anlık ekran dikdörtgeni (imleç konumu için).
    pub rect: Mutex<Option<(i32, i32, u32, u32)>>,
    pub frames: AtomicU64,
    pub lost: AtomicBool,
    pub minimized: AtomicBool,
}

/// Yakalama döngüsü. `xcap::Window` iş parçacıkları arasında taşınmaz; bu yüzden
/// pencere bu iş parçacığının içinde yeniden bulunur.
pub fn capture_loop(target: WindowTarget, feed: Arc<WindowFeed>, shared: Arc<Shared>, fps: u32) {
    let period = Duration::from_secs_f64(1.0 / fps.clamp(5, 120) as f64);
    let Some(mut win) = find_window(&target) else {
        feed.lost.store(true, Ordering::SeqCst);
        return;
    };
    let mut use_screen = false; // yedek yöntem etkin mi?
    let mut black_streak = 0u32;
    let mut fail_streak = 0u32;
    let mut last_rect_check = Instant::now() - Duration::from_secs(1);
    while !shared.stop.load(Ordering::SeqCst) {
        let t0 = Instant::now();
        if shared.paused.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(40));
            continue;
        }
        // Konum/boyut ve simge durumu her ~100 ms'de bir güncellenir.
        if last_rect_check.elapsed() > Duration::from_millis(100) {
            last_rect_check = Instant::now();
            match window_rect(&win) {
                Some(r) => {
                    if let Ok(mut g) = feed.rect.lock() {
                        *g = Some(r);
                    }
                }
                None => {
                    // Pencere kapandı mı? Bir kez yeniden bulmayı dene.
                    match find_window(&target) {
                        Some(w) => win = w,
                        None => {
                            feed.lost.store(true, Ordering::SeqCst);
                            break;
                        }
                    }
                }
            }
            let min = win.is_minimized().unwrap_or(false);
            feed.minimized.store(min, Ordering::SeqCst);
        }
        if feed.minimized.load(Ordering::SeqCst) {
            // Simge durumundaki pencere yakalanamaz: son kare tekrar edilir.
            std::thread::sleep(Duration::from_millis(50));
            continue;
        }

        let img = if use_screen {
            capture_from_screen(&win)
        } else {
            match win.capture_image() {
                Ok(i) => {
                    fail_streak = 0;
                    if looks_black(&i) {
                        black_streak += 1;
                        // Arka arkaya siyah: doğrudan yakalama bu uygulamada çalışmıyor.
                        if black_streak >= 6 {
                            use_screen = true;
                        }
                        None
                    } else {
                        black_streak = 0;
                        Some(i)
                    }
                }
                Err(_) => {
                    fail_streak += 1;
                    if fail_streak >= 6 {
                        use_screen = true;
                    }
                    None
                }
            }
        };
        if let Some(img) = img {
            let (w, h) = (img.width(), img.height());
            if let Ok(mut g) = feed.frame.lock() {
                *g = Some((img.into_raw(), w, h));
            }
            feed.frames.fetch_add(1, Ordering::Relaxed);
        }
        let spent = t0.elapsed();
        if spent < period {
            std::thread::sleep(period - spent);
        }
    }
}

/// Pencere karesini (üstten `crop_top` piksel kırpılmış) sabit tw×th çıktıya,
/// en-boy oranını koruyarak sığdırır (kalan alan siyah). Pencere kayıt sırasında
/// yeniden boyutlandırılsa bile görüntü bozulmaz.
/// Dönen değer: (BGR kare, ölçek, x ofseti, y ofseti) — imleç eşlemesi için.
pub fn fit_rgba_to_bgr(
    raw: &[u8],
    fw: u32,
    fh: u32,
    crop_top: u32,
    tw: u32,
    th: u32,
) -> (Vec<u8>, f32, f32, f32) {
    let mut out = vec![0u8; (tw * th * 3) as usize];
    let Some(img) = RgbaImage::from_raw(fw, fh, raw.to_vec()) else {
        return (out, 1.0, 0.0, 0.0);
    };
    let img = crop_top_rgba(img, crop_top);
    let (cw, ch) = (img.width().max(1), img.height().max(1));
    let s = (tw as f32 / cw as f32).min(th as f32 / ch as f32);
    let nw = ((cw as f32 * s).round() as u32).clamp(1, tw);
    let nh = ((ch as f32 * s).round() as u32).clamp(1, th);
    let img = if nw != cw || nh != ch {
        imageops::resize(&img, nw, nh, imageops::FilterType::Triangle)
    } else {
        img
    };
    let ox = (tw - nw) / 2;
    let oy = (th - nh) / 2;
    for y in 0..nh {
        let row = ((y + oy) * tw + ox) as usize * 3;
        for x in 0..nw {
            let p = img.get_pixel(x, y);
            let i = row + x as usize * 3;
            out[i] = p[2];
            out[i + 1] = p[1];
            out[i + 2] = p[0];
        }
    }
    (out, s, ox as f32, oy as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_detection() {
        assert!(is_browser_app("chrome.exe"));
        assert!(is_browser_app("msedge"));
        assert!(is_browser_app("Firefox"));
        assert!(!is_browser_app("notepad.exe"));
    }

    #[test]
    fn fit_keeps_aspect_and_size() {
        // 200×100 pencere (üstten 20 px kırpılmış) → 100×100 çıktı
        let raw = vec![255u8; 200 * 100 * 4];
        let (bgr, s, ox, oy) = fit_rgba_to_bgr(&raw, 200, 100, 20, 100, 100);
        assert_eq!(bgr.len(), 100 * 100 * 3);
        assert!((s - 0.5).abs() < 1e-3);
        assert_eq!(ox, 0.0);
        assert_eq!(oy, 30.0); // 80*0.5 = 40 yükseklik → (100-40)/2
        assert_eq!(bgr[0], 0); // üst bant siyah
        assert_eq!(bgr[(50 * 100 + 50) * 3], 255); // orta dolu
    }

    #[test]
    fn black_detection() {
        assert!(looks_black(&RgbaImage::new(64, 64)));
        assert!(!looks_black(&RgbaImage::from_pixel(64, 64, image::Rgba([200, 200, 200, 255]))));
    }
}
