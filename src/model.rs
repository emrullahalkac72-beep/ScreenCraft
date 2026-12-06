//! Ayarlar ve kayıt yapılandırması.
use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::util;

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Region {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

impl Region {
    pub fn valid(&self) -> bool {
        self.w > 20 && self.h > 20
    }
    pub fn label(&self) -> String {
        format!("{},{}  {}×{} px", self.x, self.y, self.w, self.h)
    }
    pub fn tuple(&self) -> (i32, i32, u32, u32) {
        (self.x, self.y, self.w, self.h)
    }
}

/// Kaydedilecek pencere (ör. web sayfasının açık olduğu tarayıcı penceresi).
/// Pencere kimlikleri oturuma özgü olduğundan ayar dosyasına yazılmaz.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WindowTarget {
    pub id: u32,
    pub title: String,
    pub app: String,
}

impl WindowTarget {
    pub fn label(&self) -> String {
        let mut t: String = self.title.chars().take(42).collect();
        if self.title.chars().count() > 42 {
            t.push('…');
        }
        if self.app.is_empty() {
            t
        } else {
            format!("{t}  ({})", self.app.trim_end_matches(".exe"))
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct RecorderConfig {
    pub screen_on: bool,
    pub webcam_on: bool,
    pub audio_on: bool,
    /// Ses kaynağı: "microphone", "system" veya "both".
    pub audio_source: String,
    pub audio_rate: u32,
    pub fps: u32,
    pub quality: u32,
    pub pip_enabled: bool,
    pub pip_pos: String,
    pub pip_size: (u32, u32),
    /// Kamera bindirme şekli: "rect" (dikdörtgen), "rounded" (yuvarlak köşe), "circle" (daire).
    pub pip_shape: String,
    pub cam_idx: usize,
    pub cam_name: String,
    pub webcam_res: (u32, u32),
    pub audio_device: String,
    pub cursor_hl: bool,
    pub cursor_color: String,
    pub cursor_sz: i32,
    pub wm_enabled: bool,
    pub wm_text: String,
    pub wm_image: Option<String>,
    pub wm_pos: String,
    pub wm_opacity: f32,
    pub region: Option<Region>,
    /// Pencere / web sayfası kaydı: seçiliyse bölge yerine bu pencere kaydedilir.
    #[serde(skip)]
    pub window: Option<WindowTarget>,
    /// Pencere kaydında üstten kırpılacak piksel (tarayıcı sekme + adres çubuğu).
    pub window_crop_top: u32,
    pub output_dir: String,
    pub zoom: f32,
    /// İmleç takipli otomatik zoom (tıklayınca yakınlaşır, bekleyince uzaklaşır).
    pub auto_zoom: bool,
    pub auto_zoom_level: f32,
    pub auto_zoom_hold: f32,
    pub auto_zoom_click_only: bool,
    /// Oturum için canlı yayın ayarı (diske yazılmaz; `Settings::stream` içinden doldurulur).
    #[serde(skip)]
    pub stream: Option<StreamConfig>,
}

impl Default for RecorderConfig {
    fn default() -> Self {
        Self {
            screen_on: true,
            webcam_on: false,
            audio_on: true,
            audio_source: "microphone".into(),
            audio_rate: 44100,
            fps: 30,
            quality: 18,
            pip_enabled: true,
            pip_pos: "bottom-right".into(),
            pip_size: (240, 135),
            pip_shape: "rounded".into(),
            cam_idx: 0,
            cam_name: String::new(),
            webcam_res: (1280, 720),
            audio_device: String::new(),
            cursor_hl: false,
            cursor_color: "#ff3333".into(),
            cursor_sz: 22,
            wm_enabled: false,
            wm_text: String::new(),
            wm_image: None,
            wm_pos: "bottom-right".into(),
            wm_opacity: 0.6,
            region: None,
            window: None,
            window_crop_top: 0,
            output_dir: util::default_output_dir().to_string_lossy().to_string(),
            zoom: 1.0,
            auto_zoom: false,
            auto_zoom_level: 2.0,
            auto_zoom_hold: 2.0,
            auto_zoom_click_only: true,
            stream: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Shortcuts {
    pub start: String,
    pub pause: String,
    pub stop: String,
    pub screenshot: String,
    pub draw: String,
}

impl Default for Shortcuts {
    fn default() -> Self {
        Self {
            start: "F9".into(),
            pause: "F10".into(),
            stop: "F11".into(),
            screenshot: "F8".into(),
            draw: "F7".into(),
        }
    }
}

/// Hazır yayın platformları: (ad, sunucu adresi). "Özel" için adres elle girilir.
pub const STREAM_PLATFORMS: [(&str, &str); 4] = [
    ("YouTube", "rtmp://a.rtmp.youtube.com/live2"),
    ("Twitch", "rtmp://live.twitch.tv/app"),
    ("Facebook", "rtmps://live-api-s.facebook.com:443/rtmp"),
    ("Özel", ""),
];

pub const STREAM_HEIGHTS: [(u32, &str); 4] = [
    (0, "Kaynak çözünürlüğü"),
    (480, "480p"),
    (720, "720p"),
    (1080, "1080p"),
];

pub const STREAM_BITRATES: [u32; 5] = [2500, 4500, 6000, 9000, 12000];

/// Canlı yayın ayarları.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct StreamConfig {
    /// Kayıt başlayınca canlı yayın da başlasın (yalnızca oturum boyunca; diske yazılmaz).
    #[serde(skip)]
    pub enabled: bool,
    pub platform: String,
    pub server_url: String,
    pub key: String,
    /// Yayın anahtarı ayar dosyasına yazılsın mı?
    pub remember_key: bool,
    pub height: u32,
    pub bitrate: u32,
}

impl Default for StreamConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            platform: "YouTube".into(),
            server_url: STREAM_PLATFORMS[0].1.into(),
            key: String::new(),
            remember_key: false,
            height: 720,
            bitrate: 4500,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub recorder: RecorderConfig,
    pub stream: StreamConfig,
    pub shortcuts: Shortcuts,
    pub screenshot_format: String,
    pub dark: bool,
    /// Timeline önizleme proxy ayarları.
    pub proxy: crate::proxy::ProxyConfig,
    /// Yapay zeka ile görsel/video üretim ayarları.
    pub ai: crate::ai::AiSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            recorder: RecorderConfig::default(),
            stream: StreamConfig::default(),
            shortcuts: Shortcuts::default(),
            screenshot_format: "png".into(),
            dark: true,
            proxy: crate::proxy::ProxyConfig::default(),
            ai: crate::ai::AiSettings::default(),
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let path = util::settings_path();
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(mut s) = serde_json::from_str::<Settings>(&text) {
                if s.recorder.output_dir.is_empty() || !Path::new(&s.recorder.output_dir).exists() {
                    s.recorder.output_dir =
                        util::default_output_dir().to_string_lossy().to_string();
                }
                return s;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        // yayın anahtarı yalnızca kullanıcı isterse diske yazılır
        let mut copy = self.clone();
        if !copy.stream.remember_key {
            copy.stream.key.clear();
        }
        // yapay zeka API anahtarları da yalnızca kullanıcı isterse saklanır
        if !copy.ai.remember_keys {
            copy.ai.keys.clear();
        }
        let text = serde_json::to_string_pretty(&copy).unwrap_or_default();
        std::fs::write(util::settings_path(), text)
    }
}

pub fn quality_label(crf: u32) -> &'static str {
    match crf {
        16 => "Çok Yüksek (CRF 16)",
        18 => "Yüksek (CRF 18)",
        23 => "Orta (CRF 23)",
        28 => "Düşük (CRF 28)",
        _ => "Yüksek (CRF 18)",
    }
}

pub const QUALITIES: [(u32, &str); 4] = [
    (16, "Çok Yüksek (CRF 16)"),
    (18, "Yüksek (CRF 18)"),
    (23, "Orta (CRF 23)"),
    (28, "Düşük (CRF 28)"),
];

pub const FPS_CHOICES: [u32; 5] = [10, 15, 24, 30, 60];

pub const PIP_SIZES: [(u32, u32, &str); 4] = [
    (160, 90, "Küçük (160×90)"),
    (240, 135, "Orta (240×135)"),
    (320, 180, "Büyük (320×180)"),
    (480, 270, "Tam (480×270)"),
];

pub const PIP_SHAPES: [(&str, &str); 3] = [
    ("rect", "Dikdörtgen"),
    ("rounded", "Yuvarlak köşe"),
    ("circle", "Daire"),
];

pub const AUDIO_RATES: [u32; 3] = [22050, 44100, 48000];

pub const POSITIONS: [&str; 5] = [
    "top-left",
    "top-right",
    "bottom-left",
    "bottom-right",
    "center",
];
pub const PIP_POSITIONS: [&str; 4] = ["bottom-right", "bottom-left", "top-right", "top-left"];
