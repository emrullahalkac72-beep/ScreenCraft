//! Timeline veri modeli, klip efektleri, geçişler, varlıklar ve dışa aktarma.
use crate::util;
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::sync::{Arc, Mutex};

/// Medya kütüphanesi öğe türü.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MediaKind {
    #[default]
    Video,
    Audio,
    Image,
}

impl MediaKind {
    pub fn label(self) -> &'static str {
        match self {
            MediaKind::Video => "Video",
            MediaKind::Audio => "Ses",
            MediaKind::Image => "Görsel",
        }
    }

    /// Uzantıdan tür tahmini (desteklenmiyorsa None).
    pub fn from_path(path: &str) -> Option<MediaKind> {
        let ext = std::path::Path::new(path)
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())?;
        match ext.as_str() {
            "mp4" | "avi" | "mkv" | "mov" | "webm" | "flv" | "m4v" | "wmv" => {
                Some(MediaKind::Video)
            }
            "mp3" | "wav" | "aac" | "ogg" | "flac" | "m4a" | "opus" | "wma" => {
                Some(MediaKind::Audio)
            }
            "png" | "jpg" | "jpeg" | "bmp" | "webp" | "gif" | "tif" | "tiff" => {
                Some(MediaKind::Image)
            }
            _ => None,
        }
    }
}

/// Medya kütüphanesindeki bir dosya (projeyle birlikte kaydedilir).
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct MediaItem {
    pub path: String,
    pub name: String,
    pub kind: MediaKind,
    pub duration: f64,
}

pub const REF_W: u32 = 1920;
pub const REF_H: u32 = 1080;

pub type Uid = u64;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ClipEffects {
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub gamma: f32,
    pub hue: f32,
    pub blur: f32,
    pub bw: bool,
    pub sepia: bool,
    pub red_filter: bool,
    pub blue_filter: bool,
    pub vignette: bool,
    pub sharpen: bool,
    pub invert: bool,
    pub mirror: bool,
    pub vflip: bool,
    pub rotate: bool,
    pub fade_in: f32,
    pub fade_out: f32,
    // ---- Renk düzenleme paneli (eski projelerde yoksa varsayılan = etkisiz)
    /// Sıcaklık: -1 (soğuk/mavi) … +1 (sıcak/turuncu)
    pub temperature: f32,
    /// Renk tonu (tint): -1 (yeşil) … +1 (magenta)
    pub tint: f32,
    /// Canlılık (vibrance): -1 … +1
    pub vibrance: f32,
    /// Gölgeleri aç/kapat: -1 … +1
    pub shadows: f32,
    /// Vurguları aç/kapat: -1 … +1
    pub highlights: f32,
    /// Siyah noktası: 0 … 0.5
    pub black_point: f32,
    /// Beyaz noktası: 0.5 … 1
    pub white_point: f32,
    /// Kanal kazançları (R, G, B): 0.5 … 1.5
    pub r_gain: f32,
    pub g_gain: f32,
    pub b_gain: f32,
    /// Renk dengesi (R, G, B): gölgeler / orta tonlar / vurgular, her biri -1 … +1
    pub bal_shadows: [f32; 3],
    pub bal_mids: [f32; 3],
    pub bal_highs: [f32; 3],
    /// Eğri ön ayarı (CURVE_PRESETS indeksi, 0 = yok)
    pub curve: usize,
    /// 3B LUT dosyası (.cube / .3dl / .dat / .m3d), boşsa kullanılmaz
    pub lut_path: String,
}

/// Renk panelindeki eğri ön ayarları: (ad, ffmpeg `curves` preset adı)
pub const CURVE_PRESETS: [(&str, &str); 8] = [
    ("Yok", ""),
    ("Hafif kontrast (S-eğrisi)", "medium_contrast"),
    ("Güçlü kontrast (S-eğrisi)", "strong_contrast"),
    ("Doğrusal kontrast", "linear_contrast"),
    ("Aydınlat", "lighter"),
    ("Koyulaştır", "darker"),
    ("Vintage", "vintage"),
    ("Çapraz işlem", "cross_process"),
];

impl ClipEffects {
    /// Renk panelinde (renk düzenleme) herhangi bir ayar değişmiş mi?
    pub fn has_color_grade(&self) -> bool {
        self.temperature != 0.0
            || self.tint != 0.0
            || self.vibrance != 0.0
            || self.shadows != 0.0
            || self.highlights != 0.0
            || self.black_point > 0.0
            || self.white_point < 1.0
            || self.r_gain != 1.0
            || self.g_gain != 1.0
            || self.b_gain != 1.0
            || self.bal_shadows != [0.0; 3]
            || self.bal_mids != [0.0; 3]
            || self.bal_highs != [0.0; 3]
            || self.curve != 0
            || !self.lut_path.trim().is_empty()
    }

    /// Yalnızca renk düzenleme ayarlarını (ve parlaklık/kontrast/doygunluk/gama/ton) sıfırlar;
    /// döndürme, blur, fade gibi diğer efektler korunur.
    pub fn reset_color(&mut self) {
        let d = ClipEffects::default();
        self.brightness = d.brightness;
        self.contrast = d.contrast;
        self.saturation = d.saturation;
        self.gamma = d.gamma;
        self.hue = d.hue;
        self.temperature = d.temperature;
        self.tint = d.tint;
        self.vibrance = d.vibrance;
        self.shadows = d.shadows;
        self.highlights = d.highlights;
        self.black_point = d.black_point;
        self.white_point = d.white_point;
        self.r_gain = d.r_gain;
        self.g_gain = d.g_gain;
        self.b_gain = d.b_gain;
        self.bal_shadows = d.bal_shadows;
        self.bal_mids = d.bal_mids;
        self.bal_highs = d.bal_highs;
        self.curve = d.curve;
        self.lut_path = d.lut_path;
    }
}

impl Default for ClipEffects {
    fn default() -> Self {
        Self {
            brightness: 0.0,
            contrast: 1.0,
            saturation: 1.0,
            gamma: 1.0,
            hue: 0.0,
            blur: 0.0,
            bw: false,
            sepia: false,
            red_filter: false,
            blue_filter: false,
            vignette: false,
            sharpen: false,
            invert: false,
            mirror: false,
            vflip: false,
            rotate: false,
            fade_in: 0.0,
            fade_out: 0.0,
            temperature: 0.0,
            tint: 0.0,
            vibrance: 0.0,
            shadows: 0.0,
            highlights: 0.0,
            black_point: 0.0,
            white_point: 1.0,
            r_gain: 1.0,
            g_gain: 1.0,
            b_gain: 1.0,
            bal_shadows: [0.0; 3],
            bal_mids: [0.0; 3],
            bal_highs: [0.0; 3],
            curve: 0,
            lut_path: String::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Clip {
    pub uid: Uid,
    pub path: String,
    pub name: String,
    pub duration: f64,
    pub trim_start: f64,
    pub trim_end: f64,
    pub speed: f32,
    pub scale_w: u32,
    pub scale_h: u32,
    pub timeline_start: f64,
    pub mute: bool,
    pub effects: ClipEffects,
    /// Katman: 0 = ana hat, 1..=LAYER_COUNT = üst video katmanları (V2, V3, V4).
    #[serde(default)]
    pub track: usize,
    /// Üst katman: merkezin kare içindeki konumu (0..1 = kare genişliği / yüksekliği oranı).
    #[serde(default = "d_half")]
    pub ov_x: f32,
    #[serde(default = "d_half")]
    pub ov_y: f32,
    /// Üst katman: genişliğin kare genişliğine oranı (1.0 = tam genişlik).
    #[serde(default = "d_ov_w")]
    pub ov_w: f32,
    /// Üst katman: opaklık 0..1.
    #[serde(default = "d_one")]
    pub ov_opacity: f32,
    /// Üst katman: döndürme ve animasyon.
    #[serde(default)]
    pub motion: crate::motion::Motion,
}

/// Ana hattın üstündeki video katmanı sayısı.
pub const LAYER_COUNT: usize = 3;
/// Metin ve şekil/görsel satırı sayısı.
pub const TEXT_ROWS: usize = 4;
pub const ASSET_ROWS: usize = 4;

fn d_half() -> f32 {
    0.5
}
fn d_ov_w() -> f32 {
    0.35
}
fn d_one() -> f32 {
    1.0
}

impl Clip {
    pub fn new(uid: Uid, path: String) -> Self {
        let duration = util::duration(&path);
        let name = util::basename(&path);
        Self {
            uid,
            path,
            name,
            duration,
            trim_start: 0.0,
            trim_end: if duration > 0.05 { duration } else { 0.05 },
            speed: 1.0,
            scale_w: 0,
            scale_h: 0,
            timeline_start: 0.0,
            mute: false,
            effects: ClipEffects::default(),
            track: 0,
            ov_x: 0.5,
            ov_y: 0.5,
            ov_w: 0.35,
            ov_opacity: 1.0,
            motion: Default::default(),
        }
    }
    pub fn clip_duration(&self) -> f64 {
        ((self.trim_end - self.trim_start) / self.speed.max(0.01) as f64).max(0.01)
    }
    pub fn timeline_end(&self) -> f64 {
        self.timeline_start + self.clip_duration()
    }
}

/// Metin / alt yazı katmanı. x,y: referans (1920x1080) koordinatında bağlantı noktası;
/// hizaya göre metin bloğunun sol/orta/sağ kenarı, `anchor_bottom` ise alt kenarıdır.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct TextOverlay {
    pub uid: Uid,
    pub text: String,
    pub x: i32,
    pub y: i32,
    pub size: u32,
    pub color: String,
    pub start_time: f64,
    pub end_time: f64,
    /// Yazı tipi ailesi (util::FONT_FAMILIES).
    pub font: String,
    pub bold: bool,
    pub italic: bool,
    /// 0 sol, 1 orta, 2 sağ (textfx::ALIGN_*).
    pub align: u8,
    pub opacity: f32,
    /// Kenarlık kalınlığı (referans piksel), 0 = yok.
    pub outline_w: u32,
    pub outline_color: String,
    pub shadow: bool,
    pub shadow_color: String,
    pub bg_on: bool,
    pub bg_color: String,
    pub bg_opacity: f32,
    /// Ekran dışına taşmayı engelle (satır kır / küçült / içeri kaydır).
    pub fit_screen: bool,
    /// y değeri metin bloğunun alt kenarıdır (alt yazı).
    pub anchor_bottom: bool,
    /// Alt yazı mı (SRT dışa aktarma ve toplu stil için).
    pub subtitle: bool,
    /// Giriş animasyonu: 0 yok, 1 solma, 2 kayma, 3 daktilo (textfx::ANIM_*).
    pub anim_in: u8,
    /// Çıkış animasyonu: 0 yok, 1 solma.
    pub anim_out: u8,
    /// Solma/kayma süresi; daktilo için toplam yazılma süresi (sn).
    pub anim_dur: f32,
    /// Kayma yönü: 0 alttan, 1 üstten, 2 soldan, 3 sağdan.
    pub anim_dir: u8,
    /// Kelime vurgulama: 0 yok, 1 birikimli, 2 yalnızca okunan kelime.
    pub highlight_mode: u8,
    pub highlight_color: String,
    /// Metin satırı (katman): 0..TEXT_ROWS. Üstteki satır önizlemede/dışa aktarmada üstte çizilir.
    pub row: usize,
    /// Döndürme ve ek animasyon.
    pub motion: crate::motion::Motion,
}

impl Default for TextOverlay {
    fn default() -> Self {
        Self::new(0)
    }
}

impl TextOverlay {
    pub fn new(uid: Uid) -> Self {
        Self {
            uid,
            text: "Metin".into(),
            x: 100,
            y: 100,
            size: 32,
            color: "#ffffff".into(),
            start_time: 0.0,
            end_time: 5.0,
            font: "Arial".into(),
            bold: false,
            italic: false,
            align: crate::textfx::ALIGN_LEFT,
            opacity: 1.0,
            outline_w: 0,
            outline_color: "#000000".into(),
            shadow: false,
            shadow_color: "#000000".into(),
            bg_on: false,
            bg_color: "#000000".into(),
            bg_opacity: 0.6,
            fit_screen: true,
            anchor_bottom: false,
            subtitle: false,
            anim_in: 0,
            anim_out: 0,
            anim_dur: 0.5,
            anim_dir: 0,
            highlight_mode: 0,
            highlight_color: "#ffd400".into(),
            motion: Default::default(),
            row: 0,
        }
    }

    /// Klasik alt yazı görünümü: altta ortalı, kalın, kenarlıklı, yarı saydam kutulu.
    pub fn apply_subtitle_style(&mut self) {
        self.size = 44;
        self.color = "#ffffff".into();
        self.bold = true;
        self.italic = false;
        self.align = crate::textfx::ALIGN_CENTER;
        self.x = (crate::textfx::REF_W / 2.0) as i32;
        self.y = 1020;
        self.anchor_bottom = true;
        self.outline_w = 3;
        self.outline_color = "#000000".into();
        self.shadow = false;
        self.bg_on = true;
        self.bg_color = "#000000".into();
        self.bg_opacity = 0.55;
        self.opacity = 1.0;
        self.fit_screen = true;
        self.subtitle = true;
    }

    /// Başlık görünümü: üstte ortalı, büyük, kalın, kenarlık + gölge.
    pub fn apply_title_style(&mut self) {
        self.size = 90;
        self.color = "#ffffff".into();
        self.bold = true;
        self.italic = false;
        self.align = crate::textfx::ALIGN_CENTER;
        self.x = (crate::textfx::REF_W / 2.0) as i32;
        self.y = 140;
        self.anchor_bottom = false;
        self.outline_w = 4;
        self.outline_color = "#000000".into();
        self.shadow = true;
        self.bg_on = false;
        self.opacity = 1.0;
        self.fit_screen = true;
        self.subtitle = false;
    }

    /// Metin, süre ve kimlik dışındaki tüm görünüm ayarlarını başka bir katmandan kopyalar.
    pub fn copy_style_from(&mut self, o: &TextOverlay) {
        self.motion = o.motion;
        self.x = o.x;
        self.y = o.y;
        self.size = o.size;
        self.color = o.color.clone();
        self.font = o.font.clone();
        self.bold = o.bold;
        self.italic = o.italic;
        self.align = o.align;
        self.opacity = o.opacity;
        self.outline_w = o.outline_w;
        self.outline_color = o.outline_color.clone();
        self.shadow = o.shadow;
        self.shadow_color = o.shadow_color.clone();
        self.bg_on = o.bg_on;
        self.bg_color = o.bg_color.clone();
        self.bg_opacity = o.bg_opacity;
        self.fit_screen = o.fit_screen;
        self.anchor_bottom = o.anchor_bottom;
        self.anim_in = o.anim_in;
        self.anim_out = o.anim_out;
        self.anim_dur = o.anim_dur;
        self.anim_dir = o.anim_dir;
        self.highlight_mode = o.highlight_mode;
        self.highlight_color = o.highlight_color.clone();
    }

    pub fn anim(&self) -> crate::textfx::Anim {
        crate::textfx::Anim {
            kind_in: self.anim_in,
            kind_out: self.anim_out,
            dur: self.anim_dur,
            dir: self.anim_dir,
        }
    }

    pub fn params(&self) -> crate::textfx::Params<'_> {
        crate::textfx::Params {
            text: &self.text,
            size: self.size as f32,
            x: self.x as f32,
            y: self.y as f32,
            align: self.align,
            anchor_bottom: self.anchor_bottom,
            fit: self.fit_screen,
            bg: self.bg_on,
            outline: self.outline_w as f32,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AudioTrack {
    pub uid: Uid,
    pub path: String,
    pub name: String,
    pub duration: f64,
    pub trim_start: f64,
    pub trim_end: f64,
    pub start_time: f64,
    pub volume: f32,
    /// Parça başına ses efektleri (gürültü temizleme, ekolayzer, normalleştirme...).
    /// Eski proje dosyalarında yoksa varsayılan (efektsiz) kullanılır.
    #[serde(default)]
    pub fx: crate::media::AudioEffectsParams,
}

impl AudioTrack {
    pub fn new(uid: Uid, path: String) -> Self {
        let duration = util::duration(&path);
        let name = util::basename(&path);
        Self {
            uid,
            path,
            name,
            duration,
            trim_start: 0.0,
            trim_end: if duration > 0.05 { duration } else { 0.05 },
            start_time: 0.0,
            volume: 1.0,
            fx: crate::media::AudioEffectsParams::default(),
        }
    }
    pub fn clip_duration(&self) -> f64 {
        (self.trim_end - self.trim_start).max(0.01)
    }
    /// Parçanın ses seviyesi + efektleri için ffmpeg `-af` filtre listesi.
    /// Hız efekti timeline süresini bozacağı için parça içinde kullanılmaz.
    pub fn fx_filters(&self) -> Vec<String> {
        let mut p = self.fx.clone();
        p.volume = self.volume;
        p.speed = 1.0;
        let rate = util::audio_sample_rate(&self.path).unwrap_or(44100);
        crate::media::AudioEffectsEngine::build_filters(&p, Some(self.clip_duration()), rate)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssetKind {
    Rect,
    Circle,
    Line,
    Image,
}

impl AssetKind {
    pub fn label(self) -> &'static str {
        match self {
            AssetKind::Rect => "\u{F0032} Dikdörtgen",
            AssetKind::Circle => "\u{F0033} Daire",
            AssetKind::Line => "\u{F0034} Çizgi",
            AssetKind::Image => "\u{F0031} Görsel",
        }
    }
    pub fn code(self) -> &'static str {
        match self {
            AssetKind::Rect => "rect",
            AssetKind::Circle => "circle",
            AssetKind::Line => "line",
            AssetKind::Image => "image",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Asset {
    pub uid: Uid,
    pub kind: AssetKind,
    pub path: String,
    pub x_px: i32,
    pub y_px: i32,
    pub w_px: i32,
    pub h_px: i32,
    pub start_time: f64,
    pub end_time: f64,
    pub color: String,
    pub thickness: i32,
    pub opacity: f32,
    /// Şekil/görsel satırı (katman): 0..ASSET_ROWS.
    #[serde(default)]
    pub row: usize,
    /// Döndürme ve animasyon.
    #[serde(default)]
    pub motion: crate::motion::Motion,
}

impl Asset {
    pub fn name(&self) -> String {
        match self.kind {
            AssetKind::Image => format!("\u{F0031} {}", util::shorten(&util::basename(&self.path), 18)),
            AssetKind::Rect => format!("\u{F0032} RECT {},{}", self.x_px, self.y_px),
            AssetKind::Circle => format!("\u{F0033} CIRCLE {},{}", self.x_px, self.y_px),
            AssetKind::Line => format!("\u{F0034} LINE {},{}", self.x_px, self.y_px),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Transition {
    pub effect: String,
    pub duration: f64,
}

impl Transition {
    pub fn cut() -> Self {
        Self {
            effect: "cut".into(),
            duration: 0.5,
        }
    }
    pub fn is_cut(&self) -> bool {
        self.effect == "cut" || self.effect == "jumpcut"
    }
    pub fn display(&self) -> String {
        let (name, em) = display_for(&self.effect);
        format!("{em} {name}")
    }
}

pub const TRANSITIONS: [(&str, &str, &str, &str); 38] = [
    ("Cut", "cut", "Doğrudan kesim – geçiş yok", "\u{F0029}"),
    ("Fade", "fade", "Yumuşak kararma ve açılma", "\u{F0082}"),
    (
        "Dissolve",
        "dissolve",
        "Görüntüler çözülerek birleşir",
        "\u{F0083}",
    ),
    ("Wipe Left", "wipeleft", "Yeni görüntü soldan açılır", "\u{F0084}"),
    (
        "Wipe Right",
        "wiperight",
        "Yeni görüntü sağdan açılır",
        "\u{F0085}",
    ),
    (
        "Wipe Up",
        "wipeup",
        "Yeni görüntü alttan/yukarı açılır",
        "\u{F0086}",
    ),
    ("Wipe Down", "wipedown", "Yeni görüntü yukarıdan iner", "\u{F0087}"),
    ("Zoom In", "zoomin", "Yakınlaşarak geçiş", "\u{F0040}"),
    ("Jump Cut", "jumpcut", "Anlık kesme", "\u{F0015}"),
    ("Light Leak", "fadewhite", "Parlak ışık sızması", "\u{F0055}"),
    ("Glitch", "pixelize", "Piksel parçalanması", "\u{F0088}"),
    ("Paper Tear", "diagtl", "Köşeden çapraz açılma", "\u{F0096}"),
    ("Wormhole", "radial", "Dairesel girdap", "\u{F0089}"),
    ("Warp Slice", "hlslice", "Yatay dilimleme efekti", "\u{F008A}"),
    ("Flash", "fadeblack", "Kısa flaşlı kararma", "\u{F008D}"),
    ("Cross Dissolve", "smoothleft", "Yumuşak çapraz geçiş", "\u{F006B}"),
    ("Circle Crop", "circlecrop", "Daire biçiminde kırpma", "\u{F008E}"),
    ("Push Left", "slideleft", "Yeni sahne soldan iter", "\u{F0073}"),
    ("Push Right", "slideright", "Yeni sahne sağdan iter", "\u{F0072}"),
    ("Push Up", "slideup", "Yeni sahne aşağıdan iter", "\u{F0070}"),
    ("Push Down", "slidedown", "Yeni sahne yukarıdan iter", "\u{F0071}"),
    (
        "Circle Open",
        "circleopen",
        "Daire genişleyerek açılır",
        "\u{F0090}",
    ),
    (
        "Circle Close",
        "circleclose",
        "Daire daralarak kapatır",
        "\u{F0091}",
    ),
    ("Vertical Open", "vertopen", "Dikey çizgiden açılma", "\u{F0092}"),
    ("Vertical Close", "vertclose", "Dikey çizgiye kapanma", "\u{F0093}"),
    ("Horizontal Open", "horzopen", "Yatay çizgiden açılma", "\u{F0094}"),
    (
        "Horizontal Close",
        "horzclose",
        "Yatay çizgiye kapanma",
        "\u{F0095}",
    ),
    (
        "Diagonal Top Right",
        "diagtr",
        "Sağ üst köşeden çapraz geçiş",
        "\u{F0097}",
    ),
    (
        "Diagonal Bottom Left",
        "diagbl",
        "Sol alt köşeden çapraz geçiş",
        "\u{F0098}",
    ),
    (
        "Diagonal Bottom Right",
        "diagbr",
        "Sağ alt köşeden çapraz geçiş",
        "\u{F0099}",
    ),
    ("Blur", "hblur", "Bulanıklaşarak geçiş", "\u{F009A}"),
    ("Gray Fade", "fadegrays", "Gri tonlarla solma", "\u{F0053}"),
    (
        "Squeeze Horizontal",
        "squeezeh",
        "Yatay sıkışma efekti",
        "\u{F009B}",
    ),
    ("Squeeze Vertical", "squeezev", "Dikey sıkışma efekti", "\u{F009C}"),
    ("Distance", "distance", "Derinlik hissi veren geçiş", "\u{F009D}"),
    ("Rectangle Crop", "rectcrop", "Dikdörtgen açılma", "\u{F008F}"),
    ("Vertical Slice", "vuslice", "Dikey dilimlerle geçiş", "\u{F008C}"),
    ("Horizontal Slice", "hrslice", "Yatay dilimlerle geçiş", "\u{F008B}"),
];

pub fn display_for(fx: &str) -> (&'static str, &'static str) {
    for (name, f, _d, em) in TRANSITIONS {
        if f == fx {
            return (name, em);
        }
    }
    ("Cut", "\u{F0029}")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
    None,
    Clip(Uid),
    Audio(Uid),
    Text(Uid),
    Asset(Uid),
    /// Üst video katmanındaki klip.
    Layer(Uid),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragMode {
    Move,
    TrimL,
    TrimR,
}

#[derive(Clone, Copy, Debug)]
pub struct TimelineDrag {
    pub kind: u8, // 0 video, 1 ses, 2 metin, 3 şekil
    pub uid: Uid,
    pub mode: DragMode,
    pub offset: f32,
}

pub struct AssetEditorState {
    pub editing: Option<Uid>,
    pub kind: AssetKind,
    pub path: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub start: f32,
    pub end: f32,
    pub color: String,
    pub thickness: i32,
    pub opacity: f32,
    pub error: String,
}

impl AssetEditorState {
    pub fn new() -> Self {
        Self {
            editing: None,
            kind: AssetKind::Rect,
            path: String::new(),
            x: 100,
            y: 100,
            w: 400,
            h: 200,
            start: 0.0,
            end: 5.0,
            color: "#ff0000".into(),
            thickness: 3,
            opacity: 1.0,
            error: String::new(),
        }
    }
    pub fn from_asset(a: &Asset) -> Self {
        Self {
            editing: Some(a.uid),
            kind: a.kind,
            path: a.path.clone(),
            x: a.x_px,
            y: a.y_px,
            w: a.w_px,
            h: a.h_px,
            start: a.start_time as f32,
            end: a.end_time as f32,
            color: a.color.clone(),
            thickness: a.thickness,
            opacity: a.opacity,
            error: String::new(),
        }
    }
}

pub struct TextEditorState {
    pub editing: Option<Uid>,
    pub ov: TextOverlay,
}

impl TextEditorState {
    pub fn new() -> Self {
        Self {
            editing: None,
            ov: TextOverlay::new(0),
        }
    }
    pub fn new_subtitle(start: f64) -> Self {
        let mut ov = TextOverlay::new(0);
        ov.apply_subtitle_style();
        ov.text = "Alt yazı metni".into();
        ov.start_time = start;
        ov.end_time = start + 3.0;
        Self { editing: None, ov }
    }
    pub fn from_overlay(o: &TextOverlay) -> Self {
        Self {
            editing: Some(o.uid),
            ov: o.clone(),
        }
    }
}

pub struct TimelineState {
    pub clips: Vec<Clip>,
    /// Üst video katmanları (V2..V4); ana hat `clips` içindedir.
    pub layers: Vec<Clip>,
    pub audios: Vec<AudioTrack>,
    pub texts: Vec<TextOverlay>,
    pub assets: Vec<Asset>,
    pub transitions: HashMap<(Uid, Uid), Transition>,
    pub thumbs: HashMap<Uid, egui::TextureHandle>,
    /// Medya kütüphanesi (projeyle kaydedilir).
    pub library: Vec<MediaItem>,
    /// Kütüphane küçük resimleri (yol -> doku; None = üretilemedi). Arayüz durumu.
    pub lib_thumbs: HashMap<String, Option<egui::TextureHandle>>,
    /// Kütüphane filtresi: 0 tümü, 1 video, 2 ses, 3 görsel.
    pub lib_filter: usize,
    pub lib_search: String,
    pub selected: Selection,
    pub px_per_sec: f32,
    pub scroll: f32,
    pub playhead: f64,
    pub playing: bool,
    pub last_tick: Option<std::time::Instant>,
    pub status: Arc<Mutex<String>>,
    pub exporting: bool,
    pub preview_tex: Option<egui::TextureHandle>,
    pub preview_key: Option<(Uid, i64)>,
    pub effects_open: bool,
    pub effects_uid: Option<Uid>,
    pub effects_tex: Option<egui::TextureHandle>,
    pub effects_key: Option<(Uid, u64)>,
    pub asset_editor: Option<AssetEditorState>,
    pub text_editor: Option<TextEditorState>,
    pub transition_pair: Option<(Uid, Uid)>,
    pub transition_sel: usize,
    pub transition_dur: f32,
    pub export_res: String,
    /// Açık proje dosyası (kaydet için).
    pub project_path: Option<String>,
    /// Son kaydedilen/açılan durumun özeti (kaydedilmemiş değişiklik tespiti için).
    pub saved_snapshot: String,
    /// En son otomatik kaydedilen durumun özeti.
    pub autosaved_snapshot: String,
    /// Kurtarma dosyasından okunan özgün proje yolu.
    pub recovered_source: Option<String>,
    /// Geri al / yinele geçmişi.
    pub history: UndoStack,
    /// Mıknatıs: sürüklerken kenarlara / imlece yapış.
    pub snap: bool,
    /// Ripple silme: klip silinince sonrakiler kayar.
    pub ripple: bool,
    /// Yapışma anında gösterilen kılavuz çizgisi (sn).
    pub snap_guide: Option<f64>,
    next_uid: Uid,
}

/// Anlık görüntü (JSON) tabanlı geri al / yinele yığını.
#[derive(Default)]
pub struct UndoStack {
    pub undo: Vec<String>,
    pub redo: Vec<String>,
    /// Son işlenen durumun özeti.
    pub current: String,
    pub last_check: Option<std::time::Instant>,
}

const UNDO_LIMIT: usize = 100;

impl Default for TimelineState {
    fn default() -> Self {
        Self {
            clips: Vec::new(),
            layers: Vec::new(),
            audios: Vec::new(),
            texts: Vec::new(),
            assets: Vec::new(),
            transitions: HashMap::new(),
            thumbs: HashMap::new(),
            library: Vec::new(),
            lib_thumbs: HashMap::new(),
            lib_filter: 0,
            lib_search: String::new(),
            selected: Selection::None,
            px_per_sec: 60.0,
            scroll: 0.0,
            playhead: 0.0,
            playing: false,
            last_tick: None,
            status: Arc::new(Mutex::new(String::new())),
            exporting: false,
            preview_tex: None,
            preview_key: None,
            effects_open: false,
            effects_uid: None,
            effects_tex: None,
            effects_key: None,
            asset_editor: None,
            text_editor: None,
            transition_pair: None,
            transition_sel: 0,
            transition_dur: 0.5,
            export_res: "Orijinal".into(),
            project_path: None,
            saved_snapshot: String::new(),
            autosaved_snapshot: String::new(),
            recovered_source: None,
            history: UndoStack::default(),
            snap: true,
            ripple: true,
            snap_guide: None,
            next_uid: 1,
        }
    }
}

/// Diske kaydedilen timeline projesi (.aptproj, JSON).
#[derive(Serialize, Deserialize)]
pub struct Project {
    pub version: u32,
    pub clips: Vec<Clip>,
    /// Üst video katmanları (eski projelerde yok).
    #[serde(default)]
    pub layers: Vec<Clip>,
    pub audios: Vec<AudioTrack>,
    pub texts: Vec<TextOverlay>,
    pub assets: Vec<Asset>,
    /// Medya kütüphanesi
    #[serde(default)]
    pub library: Vec<MediaItem>,
    /// (önceki klip, sonraki klip, geçiş)
    pub transitions: Vec<(Uid, Uid, Transition)>,
    pub export_res: String,
    pub px_per_sec: f32,
    pub playhead: f64,
    pub transition_sel: usize,
    pub transition_dur: f32,
    pub next_uid: Uid,
    /// Otomatik kayıtta, kaydın ait olduğu proje dosyası (kurtarmada geri verilir).
    #[serde(default)]
    pub source_path: Option<String>,
}

pub const PROJECT_EXT: &str = "aptproj";

impl TimelineState {
    /// Yalnızca içeriği temsil eden özet (zoom, imleç vb. arayüz durumu hariç).
    pub fn snapshot(&self) -> String {
        let mut p = self.to_project();
        p.playhead = 0.0;
        p.px_per_sec = 0.0;
        p.transition_sel = 0;
        p.transition_dur = 0.0;
        p.next_uid = 0;
        p.source_path = None;
        serde_json::to_string(&p).unwrap_or_default()
    }

    // ------------------------------------------------------------ geri al / yinele
    /// Geçmişi sıfırlar (proje açılınca).
    pub fn history_reset(&mut self) {
        self.history = UndoStack {
            current: self.snapshot(),
            ..UndoStack::default()
        };
    }

    /// Mevcut durum son işlenenden farklıysa geri al yığınına bir adım olarak ekler.
    pub fn history_commit(&mut self) {
        let snap = self.snapshot();
        if self.history.current.is_empty() {
            self.history.current = snap;
            return;
        }
        if snap == self.history.current {
            return;
        }
        let prev = std::mem::replace(&mut self.history.current, snap);
        self.history.undo.push(prev);
        if self.history.undo.len() > UNDO_LIMIT {
            self.history.undo.remove(0);
        }
        self.history.redo.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.history.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.history.redo.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        self.history_commit();
        let Some(prev) = self.history.undo.pop() else {
            return false;
        };
        if !self.apply_snapshot(&prev) {
            return false;
        }
        let cur = std::mem::replace(&mut self.history.current, prev);
        self.history.redo.push(cur);
        true
    }

    pub fn redo(&mut self) -> bool {
        self.history_commit();
        let Some(next) = self.history.redo.pop() else {
            return false;
        };
        if !self.apply_snapshot(&next) {
            return false;
        }
        let cur = std::mem::replace(&mut self.history.current, next);
        self.history.undo.push(cur);
        true
    }

    /// Bir özeti geri yükler; zoom, imleç, sonraki uid gibi arayüz durumu korunur.
    fn apply_snapshot(&mut self, snap: &str) -> bool {
        let Ok(p) = serde_json::from_str::<Project>(snap) else {
            return false;
        };
        let max_uid = p
            .clips
            .iter()
            .map(|c| c.uid)
            .chain(p.audios.iter().map(|a| a.uid))
            .chain(p.layers.iter().map(|c| c.uid))
            .chain(p.texts.iter().map(|t| t.uid))
            .chain(p.assets.iter().map(|a| a.uid))
            .max()
            .unwrap_or(0);
        self.clips = p.clips;
        self.layers = p.layers;
        self.audios = p.audios;
        self.texts = p.texts;
        self.assets = p.assets;
        self.library = p.library;
        self.transitions = p
            .transitions
            .into_iter()
            .map(|(a, b, t)| ((a, b), t))
            .collect();
        self.export_res = p.export_res;
        self.next_uid = self.next_uid.max(max_uid + 1);
        self.thumbs
            .retain(|uid, _| self.clips.iter().any(|c| c.uid == *uid));
        let still = match self.selected {
            Selection::None => true,
            Selection::Clip(u) => self.clips.iter().any(|c| c.uid == u),
            Selection::Audio(u) => self.audios.iter().any(|a| a.uid == u),
            Selection::Text(u) => self.texts.iter().any(|t| t.uid == u),
            Selection::Asset(u) => self.assets.iter().any(|a| a.uid == u),
            Selection::Layer(u) => self.layers.iter().any(|c| c.uid == u),
        };
        if !still {
            self.selected = Selection::None;
        }
        self.preview_key = None;
        self.effects_key = None;
        self.snap_guide = None;
        true
    }

    // ------------------------------------------------------------ mıknatıs
    /// Yapışma hedefleri (sn): 0, imleç ve sürüklenen öğe dışındaki tüm öğelerin kenarları.
    /// `kind`: 0 klip, 1 ses, 2 metin, 3 şekil/görsel.
    pub fn snap_targets(&self, kind: u8, uid: Uid) -> Vec<f64> {
        let mut v = vec![0.0, self.playhead];
        for c in &self.clips {
            if !(kind == 0 && c.uid == uid) {
                v.push(c.timeline_start);
                v.push(c.timeline_end());
            }
        }
        for c in &self.layers {
            if !(kind == 4 && c.uid == uid) {
                v.push(c.timeline_start);
                v.push(c.timeline_end());
            }
        }
        for a in &self.audios {
            if !(kind == 1 && a.uid == uid) {
                v.push(a.start_time);
                v.push(a.start_time + a.clip_duration());
            }
        }
        for t in &self.texts {
            if !(kind == 2 && t.uid == uid) {
                v.push(t.start_time);
                v.push(t.end_time);
            }
        }
        for a in &self.assets {
            if !(kind == 3 && a.uid == uid) {
                v.push(a.start_time);
                v.push(a.end_time);
            }
        }
        v
    }

    pub fn has_content(&self) -> bool {
        !(self.clips.is_empty()
            && self.layers.is_empty()
            && self.audios.is_empty()
            && self.texts.is_empty()
            && self.assets.is_empty())
    }

    /// Kaydedilmemiş değişiklik var mı?
    pub fn is_dirty(&self) -> bool {
        if !self.has_content() && self.saved_snapshot.is_empty() {
            return false;
        }
        self.snapshot() != self.saved_snapshot
    }

    pub fn mark_saved(&mut self) {
        self.saved_snapshot = self.snapshot();
    }

    /// Kurtarma için otomatik kayıt (kullanıcının proje dosyasına dokunmaz).
    pub fn autosave(&mut self) -> Result<()> {
        let snap = self.snapshot();
        if snap == self.autosaved_snapshot {
            return Ok(());
        }
        let json = serde_json::to_string(&self.to_project())?;
        let path = util::autosave_path();
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, json)?;
        fs::rename(&tmp, &path).or_else(|_| {
            fs::copy(&tmp, &path)?;
            let _ = fs::remove_file(&tmp);
            Ok::<(), std::io::Error>(())
        })?;
        self.autosaved_snapshot = snap;
        Ok(())
    }

    pub fn remove_autosave(&mut self) {
        let _ = fs::remove_file(util::autosave_path());
        self.autosaved_snapshot.clear();
    }

    pub fn to_project(&self) -> Project {
        let mut transitions: Vec<(Uid, Uid, Transition)> = self
            .transitions
            .iter()
            .map(|((a, b), t)| (*a, *b, t.clone()))
            .collect();
        transitions.sort_by_key(|(a, b, _)| (*a, *b));
        Project {
            version: 1,
            clips: self.clips.clone(),
            layers: self.layers.clone(),
            audios: self.audios.clone(),
            texts: self.texts.clone(),
            assets: self.assets.clone(),
            library: self.library.clone(),
            transitions,
            export_res: self.export_res.clone(),
            px_per_sec: self.px_per_sec,
            playhead: self.playhead,
            transition_sel: self.transition_sel,
            transition_dur: self.transition_dur,
            next_uid: self.next_uid,
            source_path: self.project_path.clone(),
        }
    }

    /// Projeyi JSON olarak yazar (önce geçici dosyaya, sonra yeniden adlandırarak).
    pub fn save_project(&mut self, path: &str) -> Result<()> {
        let json = serde_json::to_string_pretty(&self.to_project())?;
        let tmp = format!("{path}.tmp");
        fs::write(&tmp, json)?;
        fs::rename(&tmp, path).or_else(|_| {
            fs::copy(&tmp, path)?;
            let _ = fs::remove_file(&tmp);
            Ok::<(), std::io::Error>(())
        })?;
        self.project_path = Some(path.to_string());
        self.mark_saved();
        Ok(())
    }

    /// Proje dosyasını okur ve timeline durumunu tamamen onunla değiştirir.
    /// Dönüş: eksik (diskte bulunamayan) medya dosyalarının listesi.
    pub fn load_project(&mut self, path: &str) -> Result<Vec<String>> {
        let text = fs::read_to_string(path)?;
        let p: Project =
            serde_json::from_str(&text).map_err(|e| anyhow!("Proje dosyası okunamadı: {e}"))?;
        let mut missing: Vec<String> = Vec::new();
        for c in p.clips.iter().chain(p.layers.iter()) {
            if !std::path::Path::new(&c.path).exists() {
                missing.push(c.path.clone());
            }
        }
        for a in &p.audios {
            if !std::path::Path::new(&a.path).exists() {
                missing.push(a.path.clone());
            }
        }
        for a in &p.assets {
            if a.kind == AssetKind::Image
                && !a.path.is_empty()
                && !std::path::Path::new(&a.path).exists()
            {
                missing.push(a.path.clone());
            }
        }
        missing.sort();
        missing.dedup();

        let max_uid = p
            .clips
            .iter()
            .map(|c| c.uid)
            .chain(p.audios.iter().map(|a| a.uid))
            .chain(p.layers.iter().map(|c| c.uid))
            .chain(p.texts.iter().map(|t| t.uid))
            .chain(p.assets.iter().map(|a| a.uid))
            .max()
            .unwrap_or(0);

        self.clips = p.clips;
        self.layers = p.layers;
        self.audios = p.audios;
        self.texts = p.texts;
        self.assets = p.assets;
        self.library = p.library;
        self.transitions = p
            .transitions
            .into_iter()
            .map(|(a, b, t)| ((a, b), t))
            .collect();
        self.export_res = p.export_res;
        self.px_per_sec = p.px_per_sec.clamp(5.0, 300.0);
        self.playhead = p.playhead.max(0.0);
        self.transition_sel = p.transition_sel;
        self.transition_dur = p.transition_dur;
        self.next_uid = p.next_uid.max(max_uid + 1);
        // geçici arayüz durumunu sıfırla
        self.thumbs.clear();
        self.lib_thumbs.clear();
        self.selected = Selection::None;
        self.playing = false;
        self.last_tick = None;
        self.scroll = 0.0;
        self.preview_tex = None;
        self.preview_key = None;
        self.effects_open = false;
        self.effects_uid = None;
        self.effects_tex = None;
        self.effects_key = None;
        self.asset_editor = None;
        self.text_editor = None;
        self.transition_pair = None;
        self.recovered_source = p.source_path;
        self.project_path = Some(path.to_string());
        self.mark_saved();
        self.history_reset();
        Ok(missing)
    }
}

impl TimelineState {
    fn uid(&mut self) -> Uid {
        self.next_uid += 1;
        self.next_uid
    }

    pub fn add_clip(&mut self, path: String) -> Uid {
        let uid = self.uid();
        let mut c = Clip::new(uid, path);
        c.timeline_start = self
            .clips
            .iter()
            .map(|c| c.timeline_end())
            .fold(0.0, f64::max);
        self.clips.push(c);
        self.selected = Selection::Clip(uid);
        uid
    }

    pub fn add_audio(&mut self, path: String) -> Uid {
        let uid = self.uid();
        let a = AudioTrack::new(uid, path);
        self.audios.push(a);
        self.selected = Selection::Audio(uid);
        uid
    }

    /// Dosyayı kütüphaneye ekler (zaten varsa eklemez). Dönüş: yeni eklendi mi.
    pub fn add_to_library(&mut self, path: &str) -> Result<bool, String> {
        if self.library.iter().any(|m| m.path == path) {
            return Ok(false);
        }
        let Some(kind) = MediaKind::from_path(path) else {
            return Err(format!("Desteklenmeyen dosya türü:\n{path}"));
        };
        let duration = match kind {
            MediaKind::Image => 0.0,
            _ => {
                let d = util::duration(path);
                if d <= 0.05 {
                    return Err(format!("Süre okunamadı:\n{path}"));
                }
                d
            }
        };
        self.library.push(MediaItem {
            path: path.to_string(),
            name: util::basename(path),
            kind,
            duration,
        });
        Ok(true)
    }

    /// Kütüphane öğesinin küçük resmini (yoksa) üretir. Çağrı başına en fazla `budget` adet.
    pub fn ensure_lib_thumbs(&mut self, ctx: &egui::Context, mut budget: usize) {
        let todo: Vec<(String, MediaKind, f64)> = self
            .library
            .iter()
            .filter(|m| m.kind != MediaKind::Audio && !self.lib_thumbs.contains_key(&m.path))
            .map(|m| (m.path.clone(), m.kind, m.duration))
            .collect();
        for (path, kind, dur) in todo {
            if budget == 0 {
                ctx.request_repaint();
                break;
            }
            budget -= 1;
            let mut tex = None;
            if std::path::Path::new(&path).exists() {
                let img = match kind {
                    MediaKind::Image => image::open(&path)
                        .ok()
                        .map(|i| i.thumbnail(256, 160).to_rgba8()),
                    _ => make_thumb(&path, (dur / 3.0).min(1.5).max(0.0))
                        .ok()
                        .and_then(|p| {
                            let r = image::open(&p).ok().map(|i| i.to_rgba8());
                            let _ = fs::remove_file(p);
                            r
                        }),
                };
                if let Some(img) = img {
                    let ci = egui::ColorImage::from_rgba_unmultiplied(
                        [img.width() as usize, img.height() as usize],
                        img.as_raw(),
                    );
                    tex = Some(ctx.load_texture(
                        format!("libthumb{path}"),
                        ci,
                        egui::TextureOptions::LINEAR,
                    ));
                }
            }
            self.lib_thumbs.insert(path, tex);
        }
    }

    pub fn add_asset(&mut self, a: Asset) {
        let uid = self.uid();
        let mut a = a;
        a.uid = uid;
        a.row = self.free_asset_row(a.start_time, a.end_time);
        self.assets.push(a);
        self.selected = Selection::Asset(uid);
    }

    pub fn add_text(&mut self, mut ov: TextOverlay) -> Uid {
        let uid = self.uid();
        ov.uid = uid;
        ov.row = self.free_text_row(ov.start_time, ov.end_time);
        self.texts.push(ov);
        self.selected = Selection::Text(uid);
        uid
    }

    /// Verilen aralıkta boş olan ilk metin satırı (hepsi doluysa 0).
    pub fn free_text_row(&self, s: f64, e: f64) -> usize {
        (0..TEXT_ROWS)
            .find(|r| !self.texts.iter().any(|t| t.row == *r && t.start_time < e && t.end_time > s))
            .unwrap_or(0)
    }

    /// Verilen aralıkta boş olan ilk şekil/görsel satırı (hepsi doluysa 0).
    pub fn free_asset_row(&self, s: f64, e: f64) -> usize {
        (0..ASSET_ROWS)
            .find(|r| !self.assets.iter().any(|a| a.row == *r && a.start_time < e && a.end_time > s))
            .unwrap_or(0)
    }

    pub fn save_asset(&mut self, mut a: Asset) {
        let old_uid = a.uid;
        if let Some(pos) = self.assets.iter().position(|x| x.uid == old_uid) {
            a.row = self.assets[pos].row;
            a.motion = self.assets[pos].motion;
            self.assets[pos] = a;
            self.selected = Selection::Asset(old_uid);
        } else {
            let uid = self.uid();
            a.uid = uid;
            a.row = self.free_asset_row(a.start_time, a.end_time);
            self.assets.push(a);
            self.selected = Selection::Asset(uid);
        }
    }

    pub fn save_text(&mut self, mut ov: TextOverlay) {
        let old_uid = ov.uid;
        if let Some(pos) = self.texts.iter().position(|x| x.uid == old_uid) {
            ov.row = self.texts[pos].row;
            self.texts[pos] = ov;
            self.selected = Selection::Text(old_uid);
        } else {
            let uid = self.uid();
            ov.uid = uid;
            ov.row = self.free_text_row(ov.start_time, ov.end_time);
            self.texts.push(ov);
            self.selected = Selection::Text(uid);
        }
    }

    pub fn selected_clip(&self) -> Option<&Clip> {
        match self.selected {
            Selection::Clip(uid) => self.clips.iter().find(|c| c.uid == uid),
            _ => None,
        }
    }
    pub fn selected_clip_mut(&mut self) -> Option<&mut Clip> {
        match self.selected {
            Selection::Clip(uid) => self.clips.iter_mut().find(|c| c.uid == uid),
            _ => None,
        }
    }
    /// Ana hat veya üst katmandaki klibi uid ile bulur.
    pub fn clip_any(&self, uid: Uid) -> Option<&Clip> {
        self.clips
            .iter()
            .chain(self.layers.iter())
            .find(|c| c.uid == uid)
    }
    pub fn clip_any_mut(&mut self, uid: Uid) -> Option<&mut Clip> {
        if let Some(i) = self.clips.iter().position(|c| c.uid == uid) {
            return self.clips.get_mut(i);
        }
        self.layers.iter_mut().find(|c| c.uid == uid)
    }

    /// Üst video katmanına klip ekler: `start` sn'den başlar; çakışmayan ilk katmanı seçer.
    pub fn add_layer(&mut self, path: String, start: f64) -> Uid {
        let uid = self.uid();
        let mut c = Clip::new(uid, path);
        c.timeline_start = start.max(0.0);
        let (s, e) = (c.timeline_start, c.timeline_end());
        let mut track = 1;
        for tr in 1..=LAYER_COUNT {
            let busy = self
                .layers
                .iter()
                .any(|o| o.track == tr && o.timeline_start < e && o.timeline_end() > s);
            if !busy {
                track = tr;
                break;
            }
        }
        c.track = track;
        c.ov_w = 0.35;
        c.ov_x = 0.78;
        c.ov_y = 0.78;
        self.layers.push(c);
        self.selected = Selection::Layer(uid);
        uid
    }

    pub fn selected_audio_mut(&mut self) -> Option<&mut AudioTrack> {
        match self.selected {
            Selection::Audio(uid) => self.audios.iter_mut().find(|a| a.uid == uid),
            _ => None,
        }
    }

    pub fn duration(&self) -> f64 {
        let mut d: f64 = self
            .clips
            .iter()
            .map(|c| c.timeline_end())
            .fold(0.0, f64::max);
        d = d.max(
            self.audios
                .iter()
                .map(|a| a.start_time + a.clip_duration())
                .fold(0.0, f64::max),
        );
        d = d.max(
            self.layers
                .iter()
                .map(|c| c.timeline_end())
                .fold(0.0, f64::max),
        );
        d = d.max(self.texts.iter().map(|t| t.end_time).fold(0.0, f64::max));
        d = d.max(self.assets.iter().map(|a| a.end_time).fold(0.0, f64::max));
        d.max(1.0)
    }

    pub fn sorted_clips(&self) -> Vec<Clip> {
        let mut cs = self.clips.clone();
        cs.sort_by(|a, b| {
            a.timeline_start
                .partial_cmp(&b.timeline_start)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        cs
    }

    pub fn sorted_pairs(&self) -> Vec<(Uid, Uid)> {
        let cs = self.sorted_clips();
        cs.windows(2).map(|w| (w[0].uid, w[1].uid)).collect()
    }

    pub fn transition(&self, a: Uid, b: Uid) -> Transition {
        self.transitions
            .get(&(a, b))
            .cloned()
            .unwrap_or_else(Transition::cut)
    }

    pub fn set_transition(&mut self, a: Uid, b: Uid, t: Transition) {
        self.transitions.insert((a, b), t);
    }

    pub fn clip_at(&self, t: f64) -> Option<&Clip> {
        self.clips
            .iter()
            .filter(|c| t >= c.timeline_start && t <= c.timeline_end())
            .min_by(|a, b| {
                a.timeline_start
                    .partial_cmp(&b.timeline_start)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    }

    pub fn delete_selected(&mut self) {
        match self.selected {
            Selection::None => {}
            Selection::Clip(uid) => {
                let removed = self
                    .clips
                    .iter()
                    .find(|c| c.uid == uid)
                    .map(|c| (c.timeline_start, c.timeline_end()));
                self.clips.retain(|c| c.uid != uid);
                self.transitions.retain(|(a, b), _| *a != uid && *b != uid);
                self.thumbs.remove(&uid);
                if self.ripple {
                    if let Some((s, e)) = removed {
                        self.ripple_shift(s, e);
                    }
                }
            }
            Selection::Layer(uid) => {
                self.layers.retain(|c| c.uid != uid);
                self.thumbs.remove(&uid);
            }
            Selection::Audio(uid) => self.audios.retain(|a| a.uid != uid),
            Selection::Text(uid) => self.texts.retain(|t| t.uid != uid),
            Selection::Asset(uid) => self.assets.retain(|a| a.uid != uid),
        }
        self.selected = Selection::None;
    }

    /// [s, e) zaman aralığı silindiğinde tüm katmanları senkron tutar:
    /// - aralıktan sonra başlayanlar aralık uzunluğu kadar sola kayar,
    /// - aralığı tamamen kapsayan/kısmen kesen metin ve şekiller kısalır,
    /// - aralığı kesen ses parçaları ikiye bölünür (sağ parça kaynak içindeki konumunu
    ///   koruyarak sola kayar), böylece görüntü ile ses kaymaz,
    /// - tamamen aralığın içinde kalanlar silinir.
    fn ripple_shift(&mut self, s: f64, e: f64) {
        let d = e - s;
        if d <= 0.0 {
            return;
        }
        let eps = 1e-6;
        for c in self.clips.iter_mut() {
            if c.timeline_start >= e - eps {
                c.timeline_start = (c.timeline_start - d).max(0.0);
            }
        }
        for c in self.layers.iter_mut() {
            if c.timeline_start >= e - eps {
                c.timeline_start = (c.timeline_start - d).max(0.0);
            }
        }

        // ses parçaları
        let old_audios = std::mem::take(&mut self.audios);
        let mut audios: Vec<AudioTrack> = Vec::with_capacity(old_audios.len() + 1);
        for a in old_audios {
            let a0 = a.start_time;
            let a1 = a0 + a.clip_duration();
            if a1 <= s + eps {
                audios.push(a);
            } else if a0 >= e - eps {
                let mut a = a;
                a.start_time = (a.start_time - d).max(0.0);
                audios.push(a);
            } else {
                let keep_left = a0 < s - eps;
                let keep_right = a1 > e + eps;
                if keep_left {
                    let mut left = a.clone();
                    left.trim_end = a.trim_start + (s - a0);
                    audios.push(left);
                }
                if keep_right {
                    let mut right = a.clone();
                    if keep_left {
                        right.uid = self.uid();
                    }
                    right.start_time = s;
                    right.trim_start = a.trim_start + (e - a0);
                    audios.push(right);
                }
            }
        }
        self.audios = audios;

        // metinler
        let old_texts = std::mem::take(&mut self.texts);
        for mut t in old_texts {
            if let Some((n0, n1)) = ripple_range(t.start_time, t.end_time, s, e) {
                t.start_time = n0;
                t.end_time = n1;
                self.texts.push(t);
            }
        }
        // şekil / görsel katmanları
        let old_assets = std::mem::take(&mut self.assets);
        for mut a in old_assets {
            if let Some((n0, n1)) = ripple_range(a.start_time, a.end_time, s, e) {
                a.start_time = n0;
                a.end_time = n1;
                self.assets.push(a);
            }
        }

        if self.playhead >= e {
            self.playhead = (self.playhead - d).max(0.0);
        } else if self.playhead > s {
            self.playhead = s;
        }
    }

    /// Seçili video klibi `seg_len` saniyelik parçalara böler ve parçalar arasına
    /// (rastgele) geçiş efekti ekler. Dönüş: oluşan parça sayısı (0 = işlem yapılmadı).
    /// Son parça `seg_len`in yarısından kısaysa bir önceki parçaya katılır.
    pub fn auto_split_with_transitions(
        &mut self,
        seg_len: f64,
        tdur: f64,
        random: bool,
        fixed_effect: &str,
    ) -> usize {
        let Selection::Clip(uid) = self.selected else {
            return 0;
        };
        let Some(pos) = self.clips.iter().position(|c| c.uid == uid) else {
            return 0;
        };
        let seg_len = seg_len.max(1.0);
        let base = self.clips[pos].clone();
        let total = base.clip_duration();
        let n = (total / seg_len).floor() as usize;
        let rest = total - n as f64 * seg_len;
        // parça sınırları (timeline süresi olarak)
        let mut lens: Vec<f64> = vec![seg_len; n];
        if rest > 0.01 {
            if rest < seg_len * 0.5 && !lens.is_empty() {
                *lens.last_mut().unwrap() += rest;
            } else {
                lens.push(rest);
            }
        }
        if lens.len() < 2 {
            return 0;
        }
        let speed = (base.speed as f64).max(0.01);
        let outgoing: Vec<(Uid, Transition)> = self
            .transitions
            .iter()
            .filter(|((a, _), _)| *a == uid)
            .map(|((_, b), t)| (*b, t.clone()))
            .collect();
        for (b, _) in &outgoing {
            self.transitions.remove(&(uid, *b));
        }
        let pool: Vec<&str> = TRANSITIONS
            .iter()
            .map(|(_, f, _, _)| *f)
            .filter(|f| *f != "cut" && *f != "jumpcut")
            .collect();
        let mut seed: u64 = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15)
            | 1;
        let mut next_rand = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut t_cursor = base.timeline_start;
        let mut src = base.trim_start;
        let mut uids: Vec<Uid> = Vec::with_capacity(lens.len());
        let mut last_effect = String::new();
        for (i, l) in lens.iter().enumerate() {
            let mut c = base.clone();
            if i > 0 {
                c.effects.fade_in = 0.0;
            }
            if i + 1 < lens.len() {
                c.effects.fade_out = 0.0;
            }
            let cu = if i == 0 { uid } else { self.uid() };
            c.uid = cu;
            c.timeline_start = t_cursor;
            c.trim_start = src;
            c.trim_end = if i + 1 == lens.len() {
                base.trim_end
            } else {
                src + l * speed
            };
            if i == 0 {
                self.clips[pos] = c;
            } else {
                self.clips.push(c);
            }
            t_cursor += l;
            src += l * speed;
            uids.push(cu);
        }
        for i in 0..uids.len() - 1 {
            let max_d = (lens[i].min(lens[i + 1]) * 0.5).max(0.1);
            let d = tdur.clamp(0.1, max_d);
            let effect = if random && !pool.is_empty() {
                // art arda aynı efekt gelmesin
                let mut e = pool[(next_rand() % pool.len() as u64) as usize].to_string();
                if e == last_effect {
                    e = pool[(next_rand() % pool.len() as u64) as usize].to_string();
                }
                e
            } else if fixed_effect.is_empty() {
                "fade".to_string()
            } else {
                fixed_effect.to_string()
            };
            last_effect = effect.clone();
            self.transitions.insert(
                (uids[i], uids[i + 1]),
                Transition {
                    effect,
                    duration: d,
                },
            );
        }
        if let Some(last) = uids.last() {
            for (b, t) in outgoing {
                self.transitions.insert((*last, b), t);
            }
            self.selected = Selection::Clip(uids[0]);
        }
        uids.len()
    }

    /// Ana hattaki bir klibin süresi (hız / kırpma) değiştikten sonra sonraki öğeleri düzenler.
    /// `old_end`: değişiklikten önceki bitiş. Mıknatıslı silme (ripple) açıksa sonrasındaki her
    /// şey fark kadar kayar; kapalıysa yalnızca üst üste binecek video klipleri ileri itilir.
    pub fn settle_after_resize(&mut self, uid: Uid, old_end: f64) {
        let Some(c) = self.clips.iter().find(|c| c.uid == uid) else {
            return;
        };
        let (start, new_end) = (c.timeline_start, c.timeline_end());
        let delta = new_end - old_end;
        if delta.abs() < 1e-6 {
            return;
        }
        let after = old_end - 1e-3;
        if self.ripple {
            for o in self.clips.iter_mut().chain(self.layers.iter_mut()) {
                if o.uid != uid && o.timeline_start >= after {
                    o.timeline_start = (o.timeline_start + delta).max(0.0);
                }
            }
            for a in self.audios.iter_mut().filter(|a| a.start_time >= after) {
                a.start_time = (a.start_time + delta).max(0.0);
            }
            for x in self.texts.iter_mut().filter(|x| x.start_time >= after) {
                x.start_time = (x.start_time + delta).max(0.0);
                x.end_time = (x.end_time + delta).max(x.start_time + 0.1);
            }
            for x in self.assets.iter_mut().filter(|x| x.start_time >= after) {
                x.start_time = (x.start_time + delta).max(0.0);
                x.end_time = (x.end_time + delta).max(x.start_time + 0.1);
            }
        } else {
            let next = self
                .clips
                .iter()
                .filter(|o| o.uid != uid && o.timeline_start > start)
                .map(|o| o.timeline_start)
                .fold(f64::INFINITY, f64::min);
            let overlap = new_end - next;
            if overlap > 1e-6 {
                for o in self.clips.iter_mut() {
                    if o.uid != uid && o.timeline_start > start {
                        o.timeline_start += overlap;
                    }
                }
            }
        }
    }

    pub fn split_selected(&mut self) {
        if let Selection::Clip(uid) = self.selected {
            let Some(pos) = self.clips.iter().position(|c| c.uid == uid) else {
                return;
            };
            let t = self.playhead;
            let (start, end, speed, trim_start) = {
                let c = &self.clips[pos];
                (c.timeline_start, c.timeline_end(), c.speed, c.trim_start)
            };
            if t <= start + 0.01 || t >= end - 0.01 {
                return;
            }
            let offset = (t - start) * speed as f64;
            let mut right = self.clips[pos].clone();
            let new_uid = self.uid();
            right.uid = new_uid;
            right.timeline_start = t;
            right.trim_start = trim_start + offset;
            self.clips[pos].trim_end = trim_start + offset;
            // belirme/kararma kesim noktasında tekrarlanmasın
            right.effects.fade_in = 0.0;
            self.clips[pos].effects.fade_out = 0.0;
            self.clips.push(right);
            // Bölünen klibin SONRAKİ klibe giden geçişi artık sağ parçaya aittir; taşınmazsa
            // (sol parça, sonraki klibe komşu olmadığı için) geçiş sessizce kaybolurdu.
            let outgoing: Vec<(Uid, Transition)> = self
                .transitions
                .iter()
                .filter(|((a, _), _)| *a == uid)
                .map(|((_, b), t)| (*b, t.clone()))
                .collect();
            for (b, t) in outgoing {
                self.transitions.remove(&(uid, b));
                self.transitions.insert((new_uid, b), t);
            }
            self.selected = Selection::Clip(new_uid);
        } else if let Selection::Layer(uid) = self.selected {
            let Some(pos) = self.layers.iter().position(|c| c.uid == uid) else {
                return;
            };
            let t = self.playhead;
            let (start, end, speed, trim_start) = {
                let c = &self.layers[pos];
                (c.timeline_start, c.timeline_end(), c.speed, c.trim_start)
            };
            if t <= start + 0.01 || t >= end - 0.01 {
                return;
            }
            let offset = (t - start) * speed as f64;
            let mut right = self.layers[pos].clone();
            let new_uid = self.uid();
            right.uid = new_uid;
            right.timeline_start = t;
            right.trim_start = trim_start + offset;
            self.layers[pos].trim_end = trim_start + offset;
            right.effects.fade_in = 0.0;
            self.layers[pos].effects.fade_out = 0.0;
            right.motion.anim_in = crate::motion::NONE;
            self.layers[pos].motion.anim_out = crate::motion::NONE;
            self.layers.push(right);
            self.selected = Selection::Layer(new_uid);
        } else if let Selection::Audio(uid) = self.selected {
            let Some(pos) = self.audios.iter().position(|a| a.uid == uid) else {
                return;
            };
            let t = self.playhead;
            let a = self.audios[pos].clone();
            if t <= a.start_time + 0.01 || t >= a.start_time + a.clip_duration() - 0.01 {
                return;
            }
            let offset = t - a.start_time;
            let mut right = a.clone();
            let new_uid = self.uid();
            right.uid = new_uid;
            right.start_time = t;
            right.trim_start = a.trim_start + offset;
            self.audios[pos].trim_end = a.trim_start + offset;
            right.fx.fade_in = 0.0;
            self.audios[pos].fx.fade_out = 0.0;
            self.audios.push(right);
            self.selected = Selection::Audio(new_uid);
        }
    }

    pub fn extract_audio(&mut self, out: &str) -> Result<()> {
        let Some(c) = self.selected_clip() else {
            return Err(anyhow!("Önce bir video seçin."));
        };
        let args = vec![
            "-y".into(),
            "-ss".into(),
            format!("{:.3}", c.trim_start),
            "-t".into(),
            format!("{:.3}", (c.trim_end - c.trim_start).max(0.01)),
            "-i".into(),
            c.path.clone(),
            "-vn".into(),
            "-c:a".into(),
            "aac".into(),
            "-b:a".into(),
            "192k".into(),
            out.into(),
        ];
        util::ffmpeg_ok(&args).map_err(|e| anyhow!(e))
    }

    pub fn regenerate_thumbs(&mut self, ctx: &egui::Context) {
        let list: Vec<(Uid, String, f64)> = self
            .clips
            .iter()
            .filter(|c| !self.thumbs.contains_key(&c.uid))
            .map(|c| {
                (
                    c.uid,
                    c.path.clone(),
                    (c.trim_start + c.clip_duration() / 2.0)
                        .min(c.duration - 0.05)
                        .max(0.0),
                )
            })
            .collect();
        for (uid, path, t) in list {
            if let Ok(p) = make_thumb(&path, t) {
                if let Ok(img) = image::open(&p) {
                    let img = img.to_rgba8();
                    let ci = egui::ColorImage::from_rgba_unmultiplied(
                        [img.width() as usize, img.height() as usize],
                        img.as_raw(),
                    );
                    let tex =
                        ctx.load_texture(format!("tlthumb{uid}"), ci, egui::TextureOptions::LINEAR);
                    self.thumbs.insert(uid, tex);
                }
                let _ = fs::remove_file(p);
            }
        }
    }
}

pub fn make_thumb(path: &str, t: f64) -> Result<std::path::PathBuf> {
    let out = util::unique_temp("jpg");
    let args = vec![
        "-y".into(),
        "-ss".into(),
        format!("{t:.3}"),
        "-i".into(),
        path.into(),
        "-vframes".into(),
        "1".into(),
        "-vf".into(),
        "scale=320:-2".into(),
        out.to_string_lossy().to_string(),
    ];
    util::ffmpeg_ok(&args).map_err(|e| anyhow!(e))?;
    Ok(out)
}

/// Tek kare önizleme (klip efektleri uygulanmış) üretir.
pub fn make_preview(path: &str, t: f64, eff: &ClipEffects, out: &std::path::Path) -> Result<()> {
    let (vf, _, _) = build_clip_vf(eff, None);
    let mut args: Vec<String> = vec![
        "-y".into(),
        "-ss".into(),
        format!("{t:.3}"),
        "-i".into(),
        path.into(),
        "-vframes".into(),
        "1".into(),
    ];
    if !vf.is_empty() {
        args.push("-vf".into());
        args.push(vf.join(","));
    }
    args.push(out.to_string_lossy().to_string());
    util::ffmpeg_ok(&args).map_err(|e| anyhow::anyhow!(e))
}

/// Proxy açık ve hazırsa önizleme karesini proxy'den üretir (yoksa orijinalden).
/// Piksel bazlı bulanıklık, proxy küçüldüğü oranda azaltılır (görünüm tutarlı kalsın).
/// Dışa aktarma bu fonksiyonu KULLANMAZ; her zaman orijinal dosya işlenir.
pub fn make_preview_proxy(
    path: &str,
    t: f64,
    eff: &ClipEffects,
    out: &std::path::Path,
    use_proxy: bool,
    proxy_height: u32,
) -> Result<()> {
    let (src, ratio) = crate::proxy::preview_source(path, use_proxy, proxy_height);
    if ratio < 1.0 {
        let mut e = eff.clone();
        e.blur *= ratio;
        make_preview(&src, t, &e, out)
    } else {
        make_preview(&src, t, eff, out)
    }
}

// ------------------------------------------------ filtre üreticileri
/// Renk düzenleme panelinin ffmpeg filtreleri (siyah/beyaz noktası, sıcaklık/ton, kanal kazançları,
/// renk dengesi, gölge/vurgu, eğri, canlılık, LUT). Hiçbir ayar yoksa boş döner.
/// RGB tabanlı filtre kullanıldıysa sonda `format=yuv420p` eklenir (oynatıcı uyumluluğu).
pub fn build_color_grade_vf(eff: &ClipEffects) -> Vec<String> {
    let mut vf: Vec<String> = Vec::new();
    if !eff.has_color_grade() {
        return vf;
    }
    let c = |v: f32, lo: f32, hi: f32| v.clamp(lo, hi);
    let mut rgb_used = false;

    // siyah / beyaz noktası
    let bp = c(eff.black_point, 0.0, 0.5);
    let wp = c(eff.white_point, 0.5, 1.0);
    if bp > 0.0 || wp < 1.0 {
        vf.push(format!(
            "colorlevels=rimin={bp:.3}:gimin={bp:.3}:bimin={bp:.3}:rimax={wp:.3}:gimax={wp:.3}:bimax={wp:.3}"
        ));
        rgb_used = true;
    }

    // sıcaklık + tint + kanal kazançları tek colorchannelmixer'da birleşir
    let t = c(eff.temperature, -1.0, 1.0);
    let ti = c(eff.tint, -1.0, 1.0);
    let rr = c(eff.r_gain, 0.0, 2.0) * (1.0 + 0.30 * t) * (1.0 + 0.08 * ti);
    let gg = c(eff.g_gain, 0.0, 2.0) * (1.0 - 0.25 * ti);
    let bb = c(eff.b_gain, 0.0, 2.0) * (1.0 - 0.30 * t) * (1.0 + 0.08 * ti);
    if (rr - 1.0).abs() > 1e-4 || (gg - 1.0).abs() > 1e-4 || (bb - 1.0).abs() > 1e-4 {
        vf.push(format!(
            "colorchannelmixer=rr={:.4}:gg={:.4}:bb={:.4}",
            c(rr, -2.0, 2.0),
            c(gg, -2.0, 2.0),
            c(bb, -2.0, 2.0)
        ));
        rgb_used = true;
    }

    // renk dengesi (gölge / orta ton / vurgu)
    let (s, m, h) = (eff.bal_shadows, eff.bal_mids, eff.bal_highs);
    if s != [0.0; 3] || m != [0.0; 3] || h != [0.0; 3] {
        vf.push(format!(
            "colorbalance=rs={:.3}:gs={:.3}:bs={:.3}:rm={:.3}:gm={:.3}:bm={:.3}:rh={:.3}:gh={:.3}:bh={:.3}",
            c(s[0], -1.0, 1.0),
            c(s[1], -1.0, 1.0),
            c(s[2], -1.0, 1.0),
            c(m[0], -1.0, 1.0),
            c(m[1], -1.0, 1.0),
            c(m[2], -1.0, 1.0),
            c(h[0], -1.0, 1.0),
            c(h[1], -1.0, 1.0),
            c(h[2], -1.0, 1.0)
        ));
        rgb_used = true;
    }

    // gölge / vurgu: ana (master) eğrinin 1/4 ve 3/4 noktalarını oynat
    let sh = c(eff.shadows, -1.0, 1.0);
    let hi = c(eff.highlights, -1.0, 1.0);
    if sh != 0.0 || hi != 0.0 {
        vf.push(format!(
            "curves=master='0/0 0.25/{:.3} 0.75/{:.3} 1/1'",
            c(0.25 + sh * 0.12, 0.02, 0.60),
            c(0.75 + hi * 0.12, 0.40, 0.98)
        ));
        rgb_used = true;
    }

    // eğri ön ayarı
    if let Some((_, name)) = CURVE_PRESETS.get(eff.curve) {
        if !name.is_empty() {
            vf.push(format!("curves=preset={name}"));
            rgb_used = true;
        }
    }

    // canlılık (düşük doygunluklu renkleri daha çok artırır)
    if eff.vibrance != 0.0 {
        vf.push(format!(
            "vibrance=intensity={:.3}",
            c(eff.vibrance, -1.0, 1.0) * 2.0
        ));
        rgb_used = true;
    }

    // 3B LUT
    let lut = eff.lut_path.trim();
    if !lut.is_empty() {
        vf.push(format!("lut3d=file='{}'", util::ff_path(lut)));
        rgb_used = true;
    }

    if rgb_used {
        vf.push("format=yuv420p".into());
    }
    vf
}

pub fn build_clip_vf(eff: &ClipEffects, dur: Option<f64>) -> (Vec<String>, f32, f32) {
    let mut vf = Vec::new();
    if eff.rotate {
        vf.push("transpose=1".to_string());
    }
    if eff.mirror {
        vf.push("hflip".to_string());
    }
    if eff.vflip {
        vf.push("vflip".to_string());
    }
    if eff.invert {
        vf.push("negate".to_string());
    }
    if eff.brightness != 0.0 || eff.contrast != 1.0 || eff.saturation != 1.0 || eff.gamma != 1.0 {
        vf.push(format!(
            "eq=brightness={}:contrast={}:saturation={}:gamma={}",
            eff.brightness, eff.contrast, eff.saturation, eff.gamma
        ));
    }
    if eff.hue != 0.0 {
        vf.push(format!("hue=h={}", eff.hue));
    }
    vf.extend(build_color_grade_vf(eff));
    if eff.blur > 0.0 {
        vf.push(format!("boxblur={}:1", eff.blur));
    }
    if eff.sepia {
        vf.push("colorchannelmixer=.393:.769:.189:0:.349:.686:.168:0:.272:.534:.131".into());
    } else if eff.bw {
        vf.push("hue=s=0".into());
    } else if eff.red_filter {
        vf.push("colorchannelmixer=1:0:0:0:0:0:0:0:0:0:0:0".into());
    } else if eff.blue_filter {
        vf.push("colorchannelmixer=0:0:0:0:0:0:0:0:0:0:1:0".into());
    }
    if eff.vignette {
        vf.push("vignette".into());
    }
    if eff.sharpen {
        vf.push("unsharp=5:5:1.0:5:5:0.0".into());
    }
    let mut fi = 0.0;
    let mut fo = 0.0;
    if let Some(d) = dur {
        if eff.fade_in > 0.0 {
            vf.push(format!("fade=t=in:st=0:d={}", eff.fade_in));
            fi = eff.fade_in;
        }
        if eff.fade_out > 0.0 {
            vf.push(format!(
                "fade=t=out:st={:.3}:d={}",
                (d - eff.fade_out as f64).max(0.0),
                eff.fade_out
            ));
            fo = eff.fade_out;
        }
    }
    (vf, fi, fo)
}

/// Tek bir şeklin (dikdörtgen / elips / çizgi) etiketsiz ffmpeg filtresi.
fn shape_filter(a: &Asset, vid_w: u32, vid_h: u32, enable: &str) -> String {
    let sx = vid_w as f64 / REF_W as f64;
    let sy = vid_h as f64 / REF_H as f64;
    let px_x = (a.x_px as f64 * sx).round() as i32;
    let px_y = (a.y_px as f64 * sy).round() as i32;
    let px_w = ((a.w_px as f64 * sx).round() as i32).max(2);
    let px_h = ((a.h_px as f64 * sy).round() as i32).max(2);
    // kalınlık referans (1080p) pikselindedir
    let th = ((a.thickness as f64 * sy).round() as i32).max(1);
    let hx = util::ff_hex(&a.color);
    match a.kind {
        AssetKind::Circle => {
            let cx = px_x as f64 + px_w as f64 / 2.0;
            let cy = px_y as f64 + px_h as f64 / 2.0;
            let rx = (px_w as f64 / 2.0).max(1.0);
            let ry = (px_h as f64 / 2.0).max(1.0);
            let th = th.max(2) as f64;
            let (r_c, g_c, b_c) = util::hex_rgb(&a.color);
            let cx_n = cx / vid_w as f64;
            let cy_n = cy / vid_h as f64;
            let rx_n = rx / vid_w as f64;
            let ry_n = ry / vid_h as f64;
            let rx_in = (rx - th).max(0.001) / vid_w as f64;
            let ry_in = (ry - th).max(0.001) / vid_h as f64;
            let dist = format!(
                "pow((X/W-{cx_n:.6})/{rx_n:.6}\\,2)+pow((Y/H-{cy_n:.6})/{ry_n:.6}\\,2)"
            );
            let dist_in = format!(
                "pow((X/W-{cx_n:.6})/{rx_in:.6}\\,2)+pow((Y/H-{cy_n:.6})/{ry_in:.6}\\,2)"
            );
            let cond = format!("lte({dist}\\,1.0)*gte({dist_in}\\,1.0)");
            format!(
                "format=gbrp,geq=r='if({cond}\\,{r_c}\\,r(X\\,Y))':g='if({cond}\\,{g_c}\\,g(X\\,Y))':b='if({cond}\\,{b_c}\\,b(X\\,Y))':{enable},format=yuv420p"
            )
        }
        AssetKind::Line => {
            let h = th.max(2);
            format!("drawbox=x={px_x}:y={px_y}:w={px_w}:h={h}:color=0x{hx}:thickness=fill:{enable}")
        }
        _ => format!(
            "drawbox=x={px_x}:y={px_y}:w={px_w}:h={px_h}:color=0x{hx}:thickness={th}:{enable}"
        ),
    }
}

/// Döndürülen / büyütülen içeriğin sığacağı kare tuvalin kenarı.
fn sprite_side(bw: f64, bh: f64, vw: u32, vh: u32) -> u32 {
    let max = 2.0 * vw.max(vh) as f64;
    let side = (bw.hypot(bh) + 4.0).min(max).max(8.0);
    (side.ceil() as u32 + 1) / 2 * 2
}

/// Çizim filtrelerini (drawbox / drawtext / geq) saydam bir katmana işler, döndürüp
/// canlandırır ve `cur` üzerine bindirir. drawtext saydam zemine alfa yazmadığı için
/// aynı çizim siyah ve beyaz zemine yapılır; aradaki fark saydamlığı verir.
#[allow(clippy::too_many_arguments)]
fn motion_sprite(
    draw: &[String],
    motion: &crate::motion::Motion,
    center: (f64, f64),
    size: (f64, f64),
    canvas: (u32, u32),
    window: (f64, f64),
    offset: f64,
    total: f64,
    tag: &str,
    cur: &str,
    out: &str,
) -> Vec<String> {
    let (vw, vh) = canvas;
    let (s, e) = window;
    let side = sprite_side(size.0, size.1, vw, vh);
    let cx = center.0.clamp(0.0, vw as f64);
    let cy = center.1.clamp(0.0, vh as f64);
    let (x0, y0) = (cx.round() as u32, cy.round() as u32);
    let half = side / 2;
    let mut chains = Vec::new();
    for (name, color) in [("k", "black"), ("w", "white")] {
        chains.push(format!(
            "color=c={color}:s={vw}x{vh}:r={FPS}:d={e:.3},format=yuv444p,{},format=gbrp,pad={}:{}:{half}:{half}:color={color},crop={side}:{side}:{x0}:{y0}[{name}{tag}]",
            draw.join(","),
            vw + side,
            vh + side,
        ));
    }
    chains.push(format!("[k{tag}]split[kc{tag}][kd{tag}]"));
    chains.push(format!(
        "[w{tag}][kd{tag}]blend=all_mode=difference,extractplanes=g,negate[al{tag}]"
    ));
    chains.push(format!(
        "[kc{tag}]format=gbrap[kr{tag}];[kr{tag}][al{tag}]alphamerge,unpremultiply=inplace=1,format=rgba,{}[sp{tag}]",
        motion.sprite_filters(offset, total).join(",")
    ));
    let (dx, dy) = motion.overlay_offsets(&format!("(t{offset:+.4})"), total, vw, vh);
    chains.push(format!(
        "[{cur}][sp{tag}]overlay=x='{x0}-w/2{dx}':y='{y0}-h/2{dy}':eof_action=pass:enable='between(t,{s:.3},{e:.3})',format=yuv420p[{out}]"
    ));
    chains
}

/// Şekil ve görsel katmanlarının filtre zinciri. Katmanlar verilen sırayla (alttan üste)
/// bindirilir. Görseller `movie=` yerine ayrı `-i` girdisi olarak verilir: böylece Windows
/// sürücü harfi (`C:`) ve özel karakterli yollar filtre grafiğini bozamaz.
/// Dönüş: (ek girdi argümanları, filtre zincirleri, son video etiketi).
pub fn build_asset_vf(
    assets: &[&Asset],
    clip_start: f64,
    clip_dur: f64,
    vid_w: u32,
    vid_h: u32,
    in_label: &str,
    first_input: usize,
) -> (Vec<String>, Vec<String>, String) {
    let (vid_w, vid_h) = if vid_w == 0 || vid_h == 0 {
        (REF_W, REF_H)
    } else {
        (vid_w, vid_h)
    };
    let sx = vid_w as f64 / REF_W as f64;
    let sy = vid_h as f64 / REF_H as f64;
    let mut inputs: Vec<String> = Vec::new();
    let mut chains: Vec<String> = Vec::new();
    let mut cur = in_label.to_string();
    let mut next_input = first_input;
    for (n, a) in assets.iter().enumerate() {
        let s = (a.start_time - clip_start).max(0.0);
        let e = (a.end_time - clip_start).min(clip_dur);
        if e <= s {
            continue;
        }
        let enable = format!("enable='between(t,{s:.3},{e:.3})'");
        let px_x = (a.x_px as f64 * sx).round() as i32;
        let px_y = (a.y_px as f64 * sy).round() as i32;
        let px_w = ((a.w_px as f64 * sx).round() as i32).max(2);
        let px_h = ((a.h_px as f64 * sy).round() as i32).max(2);
        let out = format!("as{n}");
        let total = (a.end_time - a.start_time).max(0.1);
        // segmentin t=0 anında öğenin yerel zamanı
        let offset = clip_start - a.start_time;
        let moving = a.motion.active();
        match a.kind {
            AssetKind::Rect | AssetKind::Circle | AssetKind::Line => {
                let filter = shape_filter(a, vid_w, vid_h, &enable);
                if moving {
                    let h = if a.kind == AssetKind::Line {
                        ((a.thickness as f64 * sy).round() as i32).max(2)
                    } else {
                        px_h
                    };
                    chains.extend(motion_sprite(
                        &[filter],
                        &a.motion,
                        (px_x as f64 + px_w as f64 / 2.0, px_y as f64 + h as f64 / 2.0),
                        (px_w as f64, h as f64),
                        (vid_w, vid_h),
                        (s, e),
                        offset,
                        total,
                        &format!("a{n}"),
                        &cur,
                        &out,
                    ));
                } else {
                    chains.push(format!("[{cur}]{filter}[{out}]"));
                }
            }
            AssetKind::Image => {
                if !std::path::Path::new(&a.path).is_file() {
                    continue;
                }
                let gif = a.path.to_ascii_lowercase().ends_with(".gif");
                if gif {
                    inputs.extend(["-ignore_loop".into(), "0".into()]);
                }
                inputs.extend(["-i".into(), a.path.clone()]);
                let alpha = if a.opacity < 0.99 {
                    format!(",colorchannelmixer=aa={:.3}", a.opacity.clamp(0.0, 1.0))
                } else {
                    String::new()
                };
                // format=rgba: saydamlık kanalı olmayan (JPG) görsellerde opaklık çalışsın
                if moving {
                    let side = sprite_side(px_w as f64, px_h as f64, vid_w, vid_h);
                    // büyük görsel kare tuvale sığmıyorsa tuval büyütülür (pad küçültemez)
                    let side = side.max(((px_w.max(px_h) + 3) / 2 * 2) as u32);
                    let repeat = if gif {
                        format!("fps={FPS}")
                    } else {
                        format!("loop=loop=-1:size=1:start=0,setpts=N/({FPS}*TB)")
                    };
                    chains.push(format!(
                        "[{next_input}:v]scale={px_w}:{px_h},format=rgba{alpha},{repeat},trim=duration={e:.3},pad={side}:{side}:(ow-iw)/2:(oh-ih)/2:color=black@0,{}[img{n}]",
                        a.motion.sprite_filters(offset, total).join(",")
                    ));
                    let (dx, dy) = a.motion.overlay_offsets(
                        &format!("(t{offset:+.4})"),
                        total,
                        vid_w,
                        vid_h,
                    );
                    chains.push(format!(
                        "[{cur}][img{n}]overlay=x='{:.1}-w/2{dx}':y='{:.1}-h/2{dy}':eof_action=pass:{enable},format=yuv420p[{out}]",
                        px_x as f64 + px_w as f64 / 2.0,
                        px_y as f64 + px_h as f64 / 2.0
                    ));
                } else {
                    chains.push(format!(
                        "[{next_input}:v]scale={px_w}:{px_h},format=rgba{alpha}[img{n}]"
                    ));
                    chains.push(format!(
                        "[{cur}][img{n}]overlay=x={px_x}:y={px_y}:eof_action=repeat:{enable},format=yuv420p[{out}]"
                    ));
                }
                next_input += 1;
            }
        }
        cur = out;
    }
    (inputs, chains, cur)
}

// ------------------------------------------------ dışa aktarma
#[derive(Clone)]
pub struct ExportInput {
    pub clips: Vec<Clip>,
    pub layers: Vec<Clip>,
    pub audios: Vec<AudioTrack>,
    pub texts: Vec<TextOverlay>,
    pub assets: Vec<Asset>,
    pub transitions: HashMap<(Uid, Uid), Transition>,
    pub resolution: String,
    pub out: String,
}

impl TimelineState {
    pub fn export_input(&self, resolution: String, out: String) -> ExportInput {
        ExportInput {
            clips: self.clips.clone(),
            layers: self.layers.clone(),
            audios: self.audios.clone(),
            texts: self.texts.clone(),
            assets: self.assets.clone(),
            transitions: self.transitions.clone(),
            resolution,
            out,
        }
    }
}

pub fn export(inp: ExportInput, status: Arc<Mutex<String>>) {
    let res = export_inner(&inp, &status);
    if let Ok(mut s) = status.lock() {
        match res {
            Ok((path, None)) => {
                *s = format!("\u{F0062} Dışa aktarma tamamlandı: {}", util::basename(&path))
            }
            Ok((path, Some(w))) => {
                *s = format!(
                    "\u{F0061} Dışa aktarma tamamlandı ({}) ama: {}",
                    util::basename(&path),
                    util::shorten(&w, 380)
                )
            }
            Err(e) => *s = format!("\u{F0064} Export hatası: {}", util::shorten(&e.to_string(), 450)),
        }
    }
}

fn set_status(st: &Arc<Mutex<String>>, s: impl Into<String>) {
    if let Ok(mut g) = st.lock() {
        *g = s.into();
    }
}

fn text_width(font: &Option<ab_glyph::FontVec>, s: &str, px: f32) -> f32 {
    use ab_glyph::{Font, ScaleFont};
    match font {
        Some(f) => {
            let upm = f.units_per_em().unwrap_or(1000.0).max(1.0);
            let scale = ab_glyph::PxScale::from(px * f.height_unscaled() / upm);
            let sf = f.as_scaled(scale);
            let mut w = 0.0_f32;
            let mut prev: Option<ab_glyph::GlyphId> = None;
            for c in s.chars() {
                let id = sf.glyph_id(c);
                if let Some(p) = prev {
                    w += sf.kern(p, id);
                }
                w += sf.h_advance(id);
                prev = Some(id);
            }
            w
        }
        None => s.chars().count() as f32 * px * 0.55,
    }
}

fn alpha_hex(hex: &str, alpha: f32) -> String {
    format!("0x{}@{:.2}", util::ff_hex(hex), alpha.clamp(0.0, 1.0))
}

/// Bir metin katmanı için ffmpeg filtreleri: isteğe bağlı arka plan kutusu (drawbox) +
/// her satır için drawtext (kenarlık, gölge, hiza, animasyon, kelime vurgulama).
/// Metin, kaçış sorunlarını önlemek için geçici bir dosyadan okunur.
/// `clip_start`: klibin timeline başlangıcı; `rs`/`re`: klip içindeki görünme aralığı.
fn build_text_vf(
    ov: &TextOverlay,
    clip_start: f64,
    rs: f64,
    re: f64,
    vw: u32,
    vh: u32,
    tmp_dir: &std::path::Path,
    tag: &str,
    fonts: &mut HashMap<String, Option<ab_glyph::FontVec>>,
) -> Vec<String> {
    use crate::textfx as tx;
    let font_path = util::font_path(&ov.font, ov.bold, ov.italic);
    let font = fonts.entry(font_path.clone()).or_insert_with(|| {
        fs::read(&font_path)
            .ok()
            .and_then(|b| ab_glyph::FontVec::try_from_vec(b).ok())
    });
    let measure = |s: &str, px: f32| text_width(font, s, px);
    let lay = tx::layout(&ov.params(), vw as f32, vh as f32, &measure);
    let k = vh as f32 / tx::REF_H;
    let opacity = ov.opacity.clamp(0.0, 1.0);
    let ff_font = util::ff_path(&font_path);
    let anim = ov.anim();
    let total = (ov.end_time - ov.start_time).max(0.1);
    let s_rel = ov.start_time - clip_start;
    let e_rel = s_rel + total;
    let window = |t0: f64, t1: f64| -> Option<String> {
        let a = t0.max(rs);
        let b = t1.min(re);
        if b - a < 0.001 {
            None
        } else {
            Some(format!("enable='between(t,{a:.3},{b:.3})'"))
        }
    };
    let mut out: Vec<String> = Vec::new();

    // ---- arka plan kutusu (drawbox zamana bağlı ifade almaz: solma/kayma basamaklarla yapılır)
    if ov.bg_on {
        let base = ov.bg_opacity * opacity;
        let mut push_box = |t0: f64, t1: f64, alpha: f32, dx: f32, dy: f32| {
            if let Some(w) = window(t0, t1) {
                out.push(format!(
                    "drawbox=x={:.1}:y={:.1}:w={:.1}:h={:.1}:color={}:t=fill:{w}",
                    lay.box_x + dx,
                    lay.box_y + dy,
                    lay.box_w,
                    lay.box_h,
                    alpha_hex(&ov.bg_color, base * alpha)
                ));
            }
        };
        if !(anim.fades_in() || anim.fades_out()) {
            push_box(s_rel, e_rel, 1.0, 0.0, 0.0);
        } else {
            const STEPS: usize = 8;
            let din = if anim.fades_in() { anim.in_dur() } else { 0.0 };
            let dout = if anim.fades_out() {
                anim.out_dur()
            } else {
                0.0
            };
            let state = |tm: f64| tx::anim_state(&anim, tm - s_rel, total, vw as f32, vh as f32);
            if din > 0.0 {
                for i in 0..STEPS {
                    let t0 = s_rel + din * i as f64 / STEPS as f64;
                    let t1 = s_rel + din * (i + 1) as f64 / STEPS as f64;
                    let (a, dx, dy) = state((t0 + t1) / 2.0);
                    push_box(t0, t1, a, dx, dy);
                }
            }
            if e_rel - dout > s_rel + din {
                push_box(s_rel + din, e_rel - dout, 1.0, 0.0, 0.0);
            }
            if dout > 0.0 {
                for i in 0..STEPS {
                    let t0 = e_rel - dout + dout * i as f64 / STEPS as f64;
                    let t1 = e_rel - dout + dout * (i + 1) as f64 / STEPS as f64;
                    let (a, dx, dy) = state((t0 + t1) / 2.0);
                    push_box(t0, t1, a, dx, dy);
                }
            }
        }
    }

    // ---- yazı
    let border = if ov.outline_w > 0 {
        format!(
            ":borderw={}:bordercolor={}",
            ((ov.outline_w as f32 * k).round() as i32).max(1),
            alpha_hex(&ov.outline_color, opacity)
        )
    } else {
        String::new()
    };
    let shadow = if ov.shadow {
        let d = ((lay.px * 0.05).round() as i32).max(1);
        format!(
            ":shadowx={d}:shadowy={d}:shadowcolor={}",
            alpha_hex(&ov.shadow_color, 0.7 * opacity)
        )
    } else {
        String::new()
    };
    let alpha_opt = tx::ff_alpha(&anim, s_rel, e_rel)
        .map(|a| format!(":alpha='{a}'"))
        .unwrap_or_default();
    let (ox, oy) = tx::ff_offsets(&anim, s_rel, vw as f32, vh as f32);
    let mut counter = 0usize;
    let mut draw = |text: &str,
                    x_expr: String,
                    y: f32,
                    color: &str,
                    w: Option<String>|
     -> Option<String> {
        let w = w?;
        if text.trim().is_empty() {
            return None;
        }
        let file = tmp_dir.join(format!("txt_{tag}_{counter}.txt"));
        counter += 1;
        fs::write(&file, text).ok()?;
        let ff_file = util::ff_path(&file.to_string_lossy());
        let xe = match &ox {
            Some(o) => format!("{x_expr}{o}"),
            None => x_expr,
        };
        let ye = match &oy {
            Some(o) => format!("{y:.1}{o}"),
            None => format!("{y:.1}"),
        };
        Some(format!(
            "drawtext=fontfile='{ff_font}':textfile='{ff_file}':expansion=none:fontsize={:.1}:fontcolor={}{border}{shadow}{alpha_opt}:x='{xe}':y='{ye}':{w}",
            lay.px,
            alpha_hex(color, opacity)
        ))
    };

    let lines: Vec<String> = lay.lines.iter().map(|l| l.text.clone()).collect();
    if anim.kind_in == tx::ANIM_TYPE {
        // daktilo: her satır giderek uzayan önekler olarak, son konuma göre soldan hizalı çizilir
        let dur = (anim.dur as f64).clamp(0.1, 5.0).min(total * 0.8);
        for st in tx::typing_steps(&lines, dur, 120) {
            let line = &lay.lines[st.line];
            let t0 = s_rel + st.t0;
            let t1 = st.t1.map(|v| s_rel + v).unwrap_or(e_rel);
            if let Some(f) = draw(
                &st.text,
                format!("{:.1}", line.x),
                line.y,
                &ov.color,
                window(t0, t1),
            ) {
                out.push(f);
            }
        }
    } else {
        // kelime vurgulama varsa taban metin de sayısal x ile çizilir (vurgu ile hizalı kalsın)
        let numeric = ov.highlight_mode > 0;
        for line in &lay.lines {
            let x_expr = if numeric {
                format!("{:.1}", line.x)
            } else {
                match ov.align {
                    tx::ALIGN_CENTER => format!("{:.1}-text_w/2", line.x + line.w / 2.0),
                    tx::ALIGN_RIGHT => format!("{:.1}-text_w", line.x + line.w),
                    _ => format!("{:.1}", line.x),
                }
            };
            if let Some(f) = draw(&line.text, x_expr, line.y, &ov.color, window(s_rel, e_rel)) {
                out.push(f);
            }
        }
        if ov.highlight_mode > 0 {
            for sp in tx::word_spans(&lines, total) {
                let line = &lay.lines[sp.line];
                let x = line.x + text_width(font, &sp.prefix, lay.px);
                let (t0, t1) = if ov.highlight_mode == 1 {
                    (s_rel + sp.t0, e_rel)
                } else {
                    (s_rel + sp.t0, s_rel + sp.t1)
                };
                if let Some(f) = draw(
                    &sp.word,
                    format!("{x:.1}"),
                    line.y,
                    &ov.highlight_color,
                    window(t0, t1),
                ) {
                    out.push(f);
                }
            }
        }
    }
    out
}

/// Metin bloğunun merkezi ve (kenarlık, gölge, kayma payı dahil) boyutu.
fn text_bounds(
    ov: &TextOverlay,
    vw: u32,
    vh: u32,
    fonts: &mut HashMap<String, Option<ab_glyph::FontVec>>,
) -> ((f64, f64), (f64, f64)) {
    let path = util::font_path(&ov.font, ov.bold, ov.italic);
    let font = fonts.entry(path.clone()).or_insert_with(|| {
        fs::read(&path)
            .ok()
            .and_then(|b| ab_glyph::FontVec::try_from_vec(b).ok())
    });
    let measure = |s: &str, px: f32| text_width(font, s, px);
    let lay = crate::textfx::layout(&ov.params(), vw as f32, vh as f32, &measure);
    let center = (
        (lay.box_x + lay.box_w / 2.0) as f64,
        (lay.box_y + lay.box_h / 2.0) as f64,
    );
    let mut w = lay.box_w as f64 * 1.15 + lay.px as f64;
    let mut h = lay.box_h as f64 + lay.px as f64;
    if ov.anim_in == crate::textfx::ANIM_SLIDE {
        w += 0.3 * vw as f64;
        h += 0.2 * vh as f64;
    }
    (center, (w, h))
}

fn export_inner(
    inp: &ExportInput,
    status: &Arc<Mutex<String>>,
) -> Result<(String, Option<String>)> {
    if inp.clips.is_empty() {
        return Err(anyhow!("Timeline'a en az bir video ekleyin."));
    }
    let out = &inp.out;
    let out_path = std::path::Path::new(out);
    if out.trim().is_empty() || out_path.is_dir() {
        return Err(anyhow!("Geçerli bir çıktı video dosyası seçin."));
    }
    // Çıktı klasörünü hazırla; her export için benzersiz geçici klasör kullan.
    // Sabit klasörün silinmesi eşzamanlı dışa aktarmaları ve kullanıcı dosyalarını bozabiliyordu.
    let parent = out_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| std::path::Path::new("."))
        .to_path_buf();
    fs::create_dir_all(&parent)?;
    let tmp_guard = tempfile::Builder::new()
        .prefix(".aptoza_timeline_")
        .tempdir_in(&parent)?;
    let tmp_dir = tmp_guard.path().to_path_buf();

    // Kaynak kliplerin üzerine yazılmasını engelle.
    let mut sources = inp
        .clips
        .iter()
        .chain(inp.layers.iter())
        .map(|c| c.path.as_str())
        .chain(inp.audios.iter().map(|a| a.path.as_str()));
    if let Some(missing) = sources
        .clone()
        .find(|p| !std::path::Path::new(p).is_file())
    {
        return Err(anyhow!("Kaynak dosya bulunamadı: {missing}"));
    }
    if sources.any(|p| {
        let source = std::path::Path::new(p);
        source == out_path
            || (source.exists()
                && out_path.exists()
                && source.canonicalize().ok() == out_path.canonicalize().ok())
    }) {
        return Err(anyhow!(
            "Çıktı dosyası kaynak kliplerden biriyle aynı olamaz."
        ));
    }

    let mut sorted: Vec<Clip> = inp.clips.clone();
    sorted.sort_by(|a, b| {
        a.timeline_start
            .partial_cmp(&b.timeline_start)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    // Tuval boyutu: seçilen çözünürlük; "Orijinal" ise ilk klibin (ölçeklenmişse onun) boyutu.
    // TÜM parçalar bu boyuta sığdırılır; farklı boyutta tek bir parça bile birleştirmeyi bozar.
    let canvas: (u32, u32) = {
        let chosen = inp
            .resolution
            .split_once('x')
            .and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?)));
        let c0 = &sorted[0];
        let (w, h) = match chosen {
            Some(d) => d,
            None if c0.scale_w > 0 && c0.scale_h > 0 => (c0.scale_w, c0.scale_h),
            None => {
                let (w, h) = util::display_dimensions(&c0.path);
                if c0.effects.rotate {
                    (h, w)
                } else {
                    (w, h)
                }
            }
        };
        if w < 2 || h < 2 {
            (1920, 1080)
        } else {
            (util::round_even(w), util::round_even(h))
        }
    };

    // Klipler arasındaki (ve baştaki) zaman boşluklarını siyah + sessiz parçalarla doldur:
    // böylece timeline'daki süreler, ses/metin/şekil katmanlarının zamanları korunur.
    let mut with_gaps: Vec<Clip> = Vec::with_capacity(sorted.len() * 2);
    let mut cursor = 0.0f64;
    let mut gap_n: u64 = 0;
    // Geçiş tanımlı iki klip arasındaki küçük boşluk siyah parça olarak araya GİRMEZ
    // (aksi halde çift (A,B) artık komşu olmaz ve geçiş sessizce kaybolurdu). Bunun yerine
    // boşluk, önceki klibin son karesi dondurularak geçişin başlangıcına eklenir; böylece
    // timeline zamanlaması (ses/metin/şekil katmanları) korunur.
    let mut absorbed_gap: HashMap<Uid, f64> = HashMap::new();
    let mut prev_uid: Option<Uid> = None;
    for c in sorted.iter() {
        let gap = c.timeline_start - cursor;
        let has_tr = prev_uid
            .and_then(|p| inp.transitions.get(&(p, c.uid)))
            .map(|t| !t.is_cut())
            .unwrap_or(false);
        if gap > 0.05 && has_tr {
            absorbed_gap.insert(c.uid, gap);
        } else if gap > 0.05 {
            let gp = tmp_dir.join(format!("gap_{gap_n:03}.mp4"));
            let args: Vec<String> = vec![
                "-y".into(),
                "-f".into(),
                "lavfi".into(),
                "-i".into(),
                format!(
                    "color=c=black:s={}x{}:r=30:d={gap:.3}",
                    canvas.0, canvas.1
                ),
                "-f".into(),
                "lavfi".into(),
                "-i".into(),
                "anullsrc=r=44100:cl=stereo".into(),
                "-t".into(),
                format!("{gap:.3}"),
                "-c:v".into(),
                "libx264".into(),
                "-preset".into(),
                "ultrafast".into(),
                "-pix_fmt".into(),
                "yuv420p".into(),
                "-c:a".into(),
                "aac".into(),
                "-b:a".into(),
                "128k".into(),
                "-shortest".into(),
                gp.to_string_lossy().to_string(),
            ];
            util::ffmpeg_ok(&args).map_err(|e| anyhow!("Boşluk parçası hatası: {e}"))?;
            let mut g = Clip::new(u64::MAX - gap_n, gp.to_string_lossy().to_string());
            g.name = "boşluk".into();
            g.trim_start = 0.0;
            g.trim_end = gap;
            g.timeline_start = cursor;
            with_gaps.push(g);
            gap_n += 1;
        }
        with_gaps.push(c.clone());
        cursor = cursor.max(c.timeline_end());
        prev_uid = Some(c.uid);
    }
    let mut warnings: Vec<String> = Vec::new();
    let sorted = with_gaps;

    let mut processed: Vec<String> = Vec::new();
    let mut seg_durs: Vec<f64> = Vec::new();
    let mut font_cache: HashMap<String, Option<ab_glyph::FontVec>> = HashMap::new();
    // Parça uzunlukları kare sınırlarına BİRİKİMLİ olarak yuvarlanır; yuvarlama hatası
    // parça sayısıyla büyüyüp ses / alt yazı zamanlarını kaydırmaz.
    let mut exact_end = 0.0f64;
    let mut frame_end = 0u64;

    for (i, source_clip) in sorted.iter().enumerate() {
        set_status(
            status,
            format!("\u{F0067} Segment {}/{} hazırlanıyor...", i + 1, sorted.len()),
        );
        let mut clip = source_clip.clone();
        if clip.name != "boşluk" {
            sanitize_trim(&mut clip).map_err(|e| anyhow!("Segment {} hatası: {}", i + 1, e))?;
        }
        let clip = &clip;
        exact_end += clip.clip_duration();
        let next_frame = ((exact_end * FPS as f64).round() as u64).max(frame_end + 1);
        let real_out_dur = (next_frame - frame_end) as f64 / FPS as f64;
        frame_end = next_frame;

        // PCM sesli MOV: AAC'nin parça başı dolgusu birleştirmede birikmesin.
        let tmp_out = tmp_dir.join(format!("seg_{i:04}.mov"));
        let clip_has_audio = util::has_audio(&clip.path);
        let (cw, ch) = canvas;
        let mut effects = clip.effects.clone();
        if !effects.lut_path.trim().is_empty()
            && !std::path::Path::new(effects.lut_path.trim()).is_file()
        {
            warnings.push(format!("LUT dosyası bulunamadı: {}", effects.lut_path));
            effects.lut_path.clear();
        }

        // Sıra: hız → döndür/çevir → ölçek → renk efektleri → siyah bant → kare hızı.
        let mut pre: Vec<String> = Vec::new();
        if (clip.speed - 1.0).abs() > 0.001 {
            pre.push(format!(
                "setpts={:.6}*(PTS-STARTPTS)",
                1.0 / clip.speed.max(0.01) as f64
            ));
        } else {
            pre.push("setpts=PTS-STARTPTS".into());
        }
        let geometry = ClipEffects {
            rotate: effects.rotate,
            mirror: effects.mirror,
            vflip: effects.vflip,
            ..ClipEffects::default()
        };
        pre.extend(build_clip_vf(&geometry, None).0);
        effects.rotate = false;
        effects.mirror = false;
        effects.vflip = false;
        if inp.resolution == "Orijinal" && clip.scale_w > 1 && clip.scale_h > 1 {
            pre.push(format!(
                "scale={}:{}",
                clip.scale_w & !1,
                clip.scale_h & !1
            ));
        }
        pre.push(format!(
            "scale={cw}:{ch}:force_original_aspect_ratio=decrease:force_divisible_by=2:out_range=tv"
        ));
        pre.push("format=yuv420p".into());
        let (eff_vf, fi_af, fo_af) = build_clip_vf(&effects, Some(real_out_dur));
        pre.extend(eff_vf);
        pre.push(format!("pad={cw}:{ch}:(ow-iw)/2:(oh-ih)/2:color=black"));
        pre.push("setsar=1".into());
        pre.push("format=yuv420p".into());
        pre.push(format!("fps={FPS}"));
        // Video akışı ses/kapsayıcıdan kısaysa son kare tutulur (-t ile kesilir).
        pre.push("tpad=stop_mode=clone:stop=-1".into());

        let seg_start = clip.timeline_start;
        let seg_end = clip.timeline_end();
        let mut active_assets: Vec<&Asset> = inp
            .assets
            .iter()
            .filter(|a| a.start_time < seg_end && a.end_time > seg_start)
            .collect();
        // üstteki satır (S1) en üstte çizilsin: alt satırlar önce
        active_assets.sort_by_key(|a| std::cmp::Reverse(a.row));
        for a in &active_assets {
            if a.kind == AssetKind::Image && !std::path::Path::new(&a.path).is_file() {
                let w = format!("Görsel bulunamadı, atlandı: {}", a.path);
                if !warnings.contains(&w) {
                    warnings.push(w);
                }
            }
        }
        let first_image_input = if clip_has_audio { 1 } else { 2 };
        let (image_inputs, asset_chains, mut last) = build_asset_vf(
            &active_assets,
            seg_start,
            real_out_dur,
            cw,
            ch,
            "base",
            first_image_input,
        );
        let mut graph: Vec<String> = vec![format!("[0:v:0]{}[base]", pre.join(","))];
        graph.extend(asset_chains);

        // Metin / alt yazı katmanları: kare boyutuna göre ölçeklenir, ekrana sığdırılır.
        let mut active_texts: Vec<&TextOverlay> = inp
            .texts
            .iter()
            .filter(|ov| {
                ov.end_time - clip.timeline_start > 0.0
                    && ov.start_time - clip.timeline_start < real_out_dur
                    && !ov.text.trim().is_empty()
            })
            .collect();
        active_texts.sort_by_key(|o| std::cmp::Reverse(o.row));
        let mut text_vf: Vec<String> = Vec::new();
        let mut text_n = 0usize;
        for ov in active_texts {
            let rs = (ov.start_time - clip.timeline_start).max(0.0);
            let re = (ov.end_time - clip.timeline_start).min(real_out_dur);
            if re <= rs {
                continue;
            }
            let tag = format!("{i}_{}", ov.uid);
            let filters = build_text_vf(
                ov,
                clip.timeline_start,
                rs,
                re,
                cw,
                ch,
                &tmp_dir,
                &tag,
                &mut font_cache,
            );
            if filters.is_empty() {
                continue;
            }
            if !ov.motion.active() {
                text_vf.extend(filters);
                continue;
            }
            // biriken sabit metinleri önce işle: katman sırası korunur
            if !text_vf.is_empty() {
                let out = format!("tx{text_n}");
                graph.push(format!("[{last}]{}[{out}]", text_vf.join(",")));
                text_vf.clear();
                last = out;
                text_n += 1;
            }
            let (center, size) = text_bounds(ov, cw, ch, &mut font_cache);
            let out = format!("tx{text_n}");
            graph.extend(motion_sprite(
                &filters,
                &ov.motion,
                center,
                size,
                canvas,
                (rs, re),
                clip.timeline_start - ov.start_time,
                (ov.end_time - ov.start_time).max(0.1),
                &format!("t{text_n}"),
                &last,
                &out,
            ));
            last = out;
            text_n += 1;
        }
        if !text_vf.is_empty() {
            graph.push(format!("[{last}]{}[txt]", text_vf.join(",")));
            last = "txt".into();
        }
        graph.push(format!("[{last}]format=yuv420p[vout]"));

        // ses
        let mut a_filters: Vec<String> = Vec::new();
        if clip_has_audio {
            a_filters.push("asetpts=PTS-STARTPTS".into());
            a_filters.extend(atempo_chain(clip.speed.max(0.01) as f64));
            if clip.mute {
                a_filters.push("volume=0".into());
            }
            if fi_af > 0.0 {
                a_filters.push(format!("afade=t=in:st=0:d={fi_af}"));
            }
            if fo_af > 0.0 {
                a_filters.push(format!(
                    "afade=t=out:st={:.3}:d={fo_af}",
                    (real_out_dur - fo_af as f64).max(0.0)
                ));
            }
        }
        a_filters.push("aresample=44100".into());
        a_filters.push("aformat=channel_layouts=stereo".into());
        a_filters.push("apad".into());

        let mut inputs: Vec<String> = vec![
            "-y".into(),
            "-ss".into(),
            format!("{:.3}", clip.trim_start),
            "-t".into(),
            format!("{:.3}", clip.trim_end - clip.trim_start),
            "-i".into(),
            clip.path.clone(),
        ];
        if !clip_has_audio {
            // Sesi olmayan klibe sessizlik ekle: tüm segmentler aynı akış yapısında olsun.
            inputs.extend([
                "-f".into(),
                "lavfi".into(),
                "-i".into(),
                "anullsrc=r=44100:cl=stereo".into(),
            ]);
        }
        inputs.extend(image_inputs);

        let output: Vec<String> = vec![
            "-map".into(),
            "[vout]".into(),
            // Filtre grafiği kullanıldığında ses akışı açıkça eşlenmezse parça sessiz kalır.
            "-map".into(),
            if clip_has_audio { "0:a:0" } else { "1:a:0" }.into(),
            "-af".into(),
            a_filters.join(","),
            "-t".into(),
            format!("{real_out_dur:.6}"),
            "-c:v".into(),
            "libx264".into(),
            "-preset".into(),
            "veryfast".into(),
            "-crf".into(),
            "16".into(),
            "-pix_fmt".into(),
            "yuv420p".into(),
            "-r".into(),
            FPS.to_string(),
            "-c:a".into(),
            "pcm_s16le".into(),
            "-ar".into(),
            "44100".into(),
            "-ac".into(),
            "2".into(),
            tmp_out.to_string_lossy().to_string(),
        ];
        util::ffmpeg_graph(
            &inputs,
            &graph.join(";"),
            &output,
            &tmp_dir.join(format!("graph_{i:04}.txt")),
        )
        .map_err(|e| anyhow!("Segment {} ({}) hatası: {}", i + 1, clip.name, e))?;
        processed.push(tmp_out.to_string_lossy().to_string());
        seg_durs.push(real_out_dur);
    }

    set_status(status, "\u{F005E} Segmentler birleştiriliyor...");
    let mut final_vid;
    {
        let pairs = sorted
            .windows(2)
            .map(|w| (w[0].uid, w[1].uid))
            .collect::<Vec<_>>();
        let mut has_fx = false;
        for (a, b) in &pairs {
            let t = inp
                .transitions
                .get(&(*a, *b))
                .cloned()
                .unwrap_or_else(Transition::cut);
            if !t.is_cut() {
                has_fx = true;
                break;
            }
        }
        if !has_fx {
            let lst = tmp_dir.join("list.txt");
            let mut text = String::new();
            for p in &processed {
                text.push_str(&format!(
                    "file '{}'\n",
                    p.replace('\\', "/").replace('\'', "'\\''")
                ));
            }
            fs::write(&lst, text)?;
            let merged = tmp_dir.join("merged.mp4");
            let args: Vec<String> = vec![
                "-y".into(),
                "-f".into(),
                "concat".into(),
                "-safe".into(),
                "0".into(),
                "-i".into(),
                lst.to_string_lossy().to_string(),
                "-c:v".into(),
                "copy".into(),
                "-c:a".into(),
                "aac".into(),
                "-b:a".into(),
                "192k".into(),
                "-movflags".into(),
                "+faststart".into(),
                merged.to_string_lossy().to_string(),
            ];
            util::ffmpeg_ok(&args).map_err(|e| anyhow!("Birleştirme hatası: {}", e))?;
            final_vid = merged.to_string_lossy().to_string();
        } else {
            set_status(status, "\u{F005E} Geçiş efektleri uygulanıyor...");
            // Tüm parçalar aynı boyut / kare hızı / ses düzeninde üretildiği için ek
            // normalleştirme gerekmez.
            let audio_ready = processed.clone();
            let (ref_w, ref_h) = canvas;
            // Geçişler klipleri kısaltmasın: önceki akışın son karesi (boşluk + geçiş süresi
            // kadar) dondurulur (tpad), xfade klibin gerçek bitiş anında (+boşluk) başlar. Böylece
            // toplam süre klip + boşluk sürelerinin toplamına eşit kalır; ses de aynı zamandan başlar.
            let pair_gaps: Vec<f64> = sorted
                .windows(2)
                .map(|w| absorbed_gap.get(&w[1].uid).copied().unwrap_or(0.0))
                .collect();
            // Her klibin başlangıcı doğrudan timeline_start'tır (birikimli toplam yerine):
            // küçük (<0.05 sn) boşluklar ve yuvarlama hataları zamanla ses/metin katmanlarını
            // kaydırmasın. Üst üste binen klipler için en az 0.1 sn ilerleme korunur.
            let t0 = sorted[0].timeline_start;
            let mut offsets = vec![0.0f64];
            for i in 0..pairs.len() {
                let want = sorted[i + 1].timeline_start - t0;
                let _ = pair_gaps[i];
                let off = want.max(offsets[i] + seg_durs[i]);
                offsets.push(off);
            }
            // Bu ffmpeg sürümünün desteklemediği geçişler tek tek "fade"e çevrilir
            // (eskiden biri bile desteklenmese tüm geçişler iptal olurdu).
            let supported = xfade_supported();
            let eff_ok = |e: &str| -> bool {
                supported
                    .as_ref()
                    .map(|s| s.iter().any(|x| x == e))
                    .unwrap_or(true)
            };
            let make_fc = |force_effect: Option<&str>| -> String {
                let mut v_parts: Vec<String> = Vec::new();
                let mut a_parts: Vec<String> = Vec::new();
                // xfade; aynı boyut, aynı kare hızı, aynı zaman tabanı (timebase), aynı piksel
                // biçimi ve aynı SAR ister. Biri uyuşmazsa ffmpeg hata verir ve geçişler
                // sessizce atlanırdı. Tüm girişler burada ortak biçime getirilir.
                for i in 0..audio_ready.len() {
                    v_parts.push(format!(
                        "[{i}:v]settb=AVTB,setpts=PTS-STARTPTS,fps=30,scale={ref_w}:{ref_h}:force_original_aspect_ratio=decrease,pad={ref_w}:{ref_h}:(ow-iw)/2:(oh-ih)/2:color=black,setsar=1,format=yuv420p[nv{i}]"
                    ));
                }
                let mut prev = "[nv0]".to_string();
                for (i, (a, b)) in pairs.iter().enumerate() {
                    let t = inp
                        .transitions
                        .get(&(*a, *b))
                        .cloned()
                        .unwrap_or_else(Transition::cut);
                    // "jumpcut" xfade'de yok: anlık kesme olarak işlenir
                    let is_cut = t.is_cut() || t.effect == "jumpcut";
                    let mut tdur = if is_cut { 0.0 } else { t.duration };
                    tdur = tdur
                        .min(seg_durs[i] * 0.85)
                        .min(seg_durs[i + 1] * 0.85)
                        .max(0.0);
                    let off = offsets[i + 1];
                    let is_last = i == pairs.len() - 1;
                    let v_out = if is_last {
                        "[vout]".to_string()
                    } else {
                        format!("[xv{i}]")
                    };
                    let next = format!("[nv{}]", i + 1);
                    let pad = (if tdur > 0.0 { tdur } else { 0.05 }) + pair_gaps[i] + 0.3;
                    v_parts.push(format!(
                        "{prev}tpad=stop_mode=clone:stop_duration={pad:.3}[pp{i}]"
                    ));
                    if tdur > 0.0 {
                        let eff = if let Some(fallback) = force_effect {
                            fallback
                        } else if !eff_ok(t.effect.as_str()) {
                            "fade"
                        } else {
                            t.effect.as_str()
                        };
                        v_parts.push(format!(
                            "[pp{i}]{next}xfade=transition={eff}:duration={tdur:.3}:offset={off:.3}{v_out}"
                        ));
                    } else {
                        v_parts.push(format!(
                            "[pp{i}]{next}xfade=transition=fade:duration=0.001:offset={off:.3}{v_out}"
                        ));
                    }
                    prev = v_out;
                }
                for si in 0..audio_ready.len() {
                    let delay = (offsets[si] * 1000.0).round() as i64;
                    a_parts.push(format!(
                        "[{si}:a]asetpts=PTS-STARTPTS,adelay={delay}|{delay}[da{si}]"
                    ));
                }
                let mix_ins: String = (0..audio_ready.len()).map(|i| format!("[da{i}]")).collect();
                a_parts.push(format!(
                    "{mix_ins}amix=inputs={}:duration=longest:normalize=0[aout]",
                    audio_ready.len()
                ));
                format!("{};{}", v_parts.join(";"), a_parts.join(";"))
            };
            let merged = tmp_dir.join("merged.mp4");
            let run_merge = |fc: String| -> Result<(), String> {
                let mut inputs: Vec<String> = vec!["-y".into()];
                for p in &audio_ready {
                    inputs.extend(["-i".into(), p.clone()]);
                }
                let output: Vec<String> = [
                    "-map", "[vout]", "-map", "[aout]", "-c:v", "libx264", "-preset", "veryfast",
                    "-crf", "18", "-pix_fmt", "yuv420p", "-r", "30", "-c:a", "aac", "-b:a",
                    "192k", "-movflags", "+faststart",
                ]
                .iter()
                .map(|s| s.to_string())
                .chain([merged.to_string_lossy().to_string()])
                .collect();
                util::ffmpeg_graph(&inputs, &fc, &output, &tmp_dir.join("graph_xfade.txt"))
            };
            let first_err = run_merge(make_fc(None)).err();
            let mut merged_ok = first_err.is_none();
            let mut used_fallback: Option<&str> = None;
            // Önce seçilen geçiş zinciri denenir. FFmpeg çalışma anında hata verirse
            // bütün videoyu dokuz kez yeniden kodlamak yerine yalnızca bir kez Fade
            // zinciri denenir. xfade bu durumda da çalışmazsa klipler hızlıca kesmeli
            // (stream-copy) olarak birleştirilir; dışa aktarma kaybedilmez.
            if !merged_ok && eff_ok("fade") {
                set_status(status, "\u{F0061} Geçiş uyumluluğu: Fade yedek modu deneniyor...");
                let _ = fs::remove_file(&merged);
                if run_merge(make_fc(Some("fade"))).is_ok() {
                    merged_ok = true;
                    used_fallback = Some("fade");
                }
            }
            if merged_ok {
                if let Some(fallback) = used_fallback {
                    warnings.push(format!(
                        "Seçilen geçişler uygulanamadı; yedek olarak '{fallback}' kullanıldı. İlk hata: {}",
                        util::shorten(first_err.as_deref().unwrap_or(""), 140)
                    ));
                } else if first_err.is_some() {
                    warnings.push("Seçilen geçiş zinciri yerine uyumlu Fade geçişi kullanıldı.".into());
                }
                final_vid = merged.to_string_lossy().to_string();
            } else {
                // Son güvenli geri dönüş: ara segmentler zaten aynı codec, boyut,
                // FPS ve ses biçiminde üretildi. Yeniden kodlamadan birleştir.
                set_status(status, "\u{F0061} Geçişler kullanılamadı; hızlı kesmeli birleştirme yapılıyor...");
                let _ = fs::remove_file(&merged);
                let lst = tmp_dir.join("list_fallback.txt");
                let mut text = String::new();
                for p in &processed {
                    text.push_str(&format!(
                        "file '{}'\n",
                        p.replace('\\', "/").replace('\'', "'\\''")
                    ));
                }
                fs::write(&lst, text)?;
                let args: Vec<String> = vec![
                    "-y".into(), "-f".into(), "concat".into(), "-safe".into(), "0".into(),
                    "-i".into(), lst.to_string_lossy().to_string(), "-c:v".into(), "copy".into(),
                    "-c:a".into(), "aac".into(), "-b:a".into(), "192k".into(),
                    "-movflags".into(), "+faststart".into(), merged.to_string_lossy().to_string(),
                ];
                util::ffmpeg_ok(&args).map_err(|e| anyhow!(
                    "Geçiş, Fade ve hızlı birleştirme başarısız oldu. İlk geçiş hatası: {}. Birleştirme hatası: {}",
                    util::shorten(first_err.as_deref().unwrap_or("Bilinmeyen xfade hatası"), 180),
                    util::shorten(&e, 220)
                ))?;
                warnings.push("Geçiş efektleri FFmpeg tarafından işlenemediği için video geçişsiz (kesmeli) olarak dışa aktarıldı.".into());
                final_vid = merged.to_string_lossy().to_string();
            }
        }
    }

    // üst video katmanları (çok katmanlı timeline)
    if !inp.layers.is_empty() && std::path::Path::new(&final_vid).exists() {
        set_status(status, "\u{F002F} Üst video katmanları birleştiriliyor...");
        final_vid = composite_layers(&final_vid, &inp.layers, &tmp_dir)?;
    }

    // bağımsız ses katmanları
    if !inp.audios.is_empty() && std::path::Path::new(&final_vid).exists() {
        set_status(status, "\u{F000D} Ses katmanları karıştırılıyor...");
        let mut args: Vec<String> = vec!["-y".into(), "-i".into(), final_vid.clone()];
        for at in &inp.audios {
            args.extend(["-i".into(), at.path.clone()]);
        }
        let n = inp.audios.len() + 1;
        let mut filters = Vec::new();
        for (j, at) in inp.audios.iter().enumerate() {
            let delay = (at.start_time * 1000.0) as i64;
            let mut trim_part = String::new();
            if at.trim_start > 0.0 || at.trim_end < at.duration {
                trim_part = format!(
                    "atrim={:.3}:{:.3},asetpts=PTS-STARTPTS,",
                    at.trim_start, at.trim_end
                );
            }
            let fx = at.fx_filters();
            let fx_part = if fx.is_empty() {
                String::new()
            } else {
                format!("{},", fx.join(","))
            };
            filters.push(format!(
                "[{}:a]{trim_part}aformat=channel_layouts=stereo,{fx_part}aresample=44100,adelay={delay}|{delay}[a{j}]",
                j + 1
            ));
        }
        let mix_inputs: String = (0..inp.audios.len()).map(|j| format!("[a{j}]")).collect();
        filters.push(format!(
            "[0:a]{mix_inputs}amix=inputs={n}:duration=first:normalize=0,alimiter=limit=0.97[aout]"
        ));
        let fc = filters.join(";");
        args.extend([
            "-filter_complex".into(),
            fc,
            "-map".into(),
            "0:v".into(),
            "-map".into(),
            "[aout]".into(),
            "-c:v".into(),
            "copy".into(),
            "-c:a".into(),
            "aac".into(),
            "-b:a".into(),
            "192k".into(),
            "-movflags".into(),
            "+faststart".into(),
            out.clone(),
        ]);
        if let Err(e) = util::ffmpeg_ok(&args) {
            write_output(&final_vid, out)?;
            warnings.push(format!(
                "Ses katmanları karıştırılamadı, ses parçaları çıktıya eklenmedi: {}",
                util::shorten(&e, 200)
            ));
        }
    } else {
        write_output(&final_vid, out)?;
    }

    // tmp_guard, başarıda veya hata durumunda geçici dosyaları otomatik temizler.
    drop(tmp_guard);
    if !std::path::Path::new(out).exists() {
        return Err(anyhow!("Çıktı dosyası oluşturulamadı."));
    }
    let warn = if warnings.is_empty() {
        None
    } else {
        Some(warnings.join(" | "))
    };
    Ok((out.clone(), warn))
}

/// Dışa aktarmanın sabit kare hızı.
const FPS: u32 = 30;

/// Kırpma değerlerini kaynağın gerçek süresine sığdırır. Kaynak sonunu aşan bir kırpma
/// hiç kare üretmeyen (birleştirmeyi bozan) bir parçaya yol açıyordu.
fn sanitize_trim(c: &mut Clip) -> Result<()> {
    let src = util::duration(&c.path);
    if !c.trim_start.is_finite() || !c.trim_end.is_finite() {
        return Err(anyhow!("{}: kırpma değerleri geçersiz", c.name));
    }
    c.trim_start = c.trim_start.max(0.0);
    if src > 0.2 {
        c.trim_start = c.trim_start.min(src - 0.1);
        c.trim_end = c.trim_end.min(src);
    }
    c.trim_end = c.trim_end.max(c.trim_start + 0.05);
    Ok(())
}

/// Ara dosyayı hedefe yazar; hedef MP4 değilse (MKV) kapsayıcı gerçekten dönüştürülür.
fn write_output(src: &str, out: &str) -> Result<()> {
    if out.to_ascii_lowercase().ends_with(".mp4") {
        fs::copy(src, out)?;
        return Ok(());
    }
    let args: Vec<String> = ["-y", "-i", src, "-map", "0", "-c", "copy", out]
        .iter()
        .map(|s| s.to_string())
        .collect();
    util::ffmpeg_ok(&args).map_err(|e| anyhow!("Çıktı yazılamadı: {e}"))
}

/// Yüklü ffmpeg'in xfade filtresinin desteklediği geçiş adları (alınamazsa None).
fn xfade_supported() -> Option<Vec<String>> {
    let o = util::run(
        "ffmpeg",
        &["-hide_banner".into(), "-h".into(), "filter=xfade".into()],
    )
    .ok()?;
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    let names: Vec<String> = text
        .lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            let name = it.next()?;
            let val = it.next()?;
            if val.parse::<i64>().is_ok() && name.chars().all(|c| c.is_ascii_alphanumeric()) {
                Some(name.to_string())
            } else {
                None
            }
        })
        .collect();
    if names.iter().any(|n| n == "fade") {
        Some(names)
    } else {
        None
    }
}

/// atempo her sürümde yalnızca 0.5–2.0 aralığını güvenle kabul eder; dışı zincirlenir.
pub fn atempo_chain(spd: f64) -> Vec<String> {
    let mut chain = Vec::new();
    if (spd - 1.0).abs() < 1e-3 {
        return chain;
    }
    let mut spd = spd.clamp(0.05, 100.0);
    while spd > 2.0 {
        chain.push("atempo=2.0".into());
        spd /= 2.0;
    }
    while spd < 0.5 {
        chain.push("atempo=0.5".into());
        spd /= 0.5;
    }
    chain.push(format!("atempo={spd:.4}"));
    chain
}

/// Üst video katmanlarını (V2..V4) ana videonun üzerine bindirir: konum, boyut, opaklık,
/// efektler ve zamanlama uygulanır; katman sesleri ana ses ile karıştırılır.
/// Katmanlar ana videonun bittiği anda kesilir.
fn composite_layers(base: &str, layers: &[Clip], tmp_dir: &std::path::Path) -> Result<String> {
    let (bw, bh) = util::dimensions(base);
    let mut fixed: Vec<Clip> = layers.to_vec();
    for c in fixed.iter_mut() {
        sanitize_trim(c).map_err(|e| anyhow!("Üst katman hatası: {e}"))?;
        if !c.effects.lut_path.trim().is_empty()
            && !std::path::Path::new(c.effects.lut_path.trim()).is_file()
        {
            c.effects.lut_path.clear();
        }
    }
    let mut ls: Vec<&Clip> = fixed.iter().collect();
    ls.sort_by(|a, b| {
        a.track.cmp(&b.track).then(
            a.timeline_start
                .partial_cmp(&b.timeline_start)
                .unwrap_or(std::cmp::Ordering::Equal),
        )
    });
    let mut args: Vec<String> = vec!["-y".into(), "-i".into(), base.to_string()];
    let mut fc: Vec<String> = Vec::new();
    let mut a_labels = String::new();
    let mut a_count = 0usize;
    // Katmanlar ana videodan uzun sürüyorsa ana video siyahla (ve sessizlikle) uzatılır.
    let base_dur = util::duration(base);
    let max_end = ls.iter().map(|c| c.timeline_end()).fold(0.0, f64::max);
    let extra = max_end - base_dur;
    let mut prev = "[0:v]".to_string();
    let mut base_a = "[0:a]".to_string();
    if base_dur > 0.0 && extra > 0.05 {
        fc.push(format!(
            "[0:v]tpad=stop_mode=add:stop_duration={extra:.3}:color=black[b0v]"
        ));
        fc.push(format!("[0:a]apad=pad_dur={extra:.3}[b0a]"));
        prev = "[b0v]".to_string();
        base_a = "[b0a]".to_string();
    }
    let n = ls.len();
    for (i, c) in ls.iter().enumerate() {
        let idx = i + 1;
        let seg = (c.trim_end - c.trim_start).max(0.05);
        args.extend([
            "-ss".into(),
            format!("{:.3}", c.trim_start),
            "-t".into(),
            format!("{seg:.3}"),
            "-i".into(),
            c.path.clone(),
        ]);
        let spd = c.speed.max(0.01) as f64;
        let dur = c.clip_duration();
        let start = c.timeline_start.max(0.0);
        let end = start + dur;
        let w = util::round_even(((c.ov_w.clamp(0.02, 3.0) as f64) * bw as f64).round() as u32);
        let cx = c.ov_x as f64 * bw as f64;
        let cy = c.ov_y as f64 * bh as f64;

        // zaman: önce hız, sonra efektler (fade süreleri klip içinde), ölçek, opaklık, timeline'a kaydır
        let mut chain: Vec<String> = vec![format!("setpts=(PTS-STARTPTS)/{spd:.4}")];
        let (eff_vf, fi_af, fo_af) = build_clip_vf(&c.effects, Some(dur));
        chain.extend(eff_vf);
        chain.push(format!("scale={w}:-2"));
        let op = c.ov_opacity.clamp(0.0, 1.0);
        let moving = c.motion.active();
        if moving {
            chain.push(format!("fps={FPS}"));
            chain.push("format=rgba".into());
            if op < 0.999 {
                chain.push(format!("colorchannelmixer=aa={op:.3}"));
            }
            chain.push(
                "pad=w='2*ceil(hypot(iw,ih)/2)+2':h=ow:x=(ow-iw)/2:y=(oh-ih)/2:color=black@0"
                    .into(),
            );
            chain.extend(c.motion.sprite_filters(0.0, dur));
        } else if op < 0.999 {
            chain.push("format=yuva420p".into());
            chain.push(format!("colorchannelmixer=aa={op:.3}"));
        }
        chain.push(format!("setpts=PTS+{start:.3}/TB"));
        fc.push(format!("[{idx}:v]{}[lv{i}]", chain.join(",")));

        let out_label = if i + 1 == n {
            "[vout]".to_string()
        } else {
            format!("[ov{i}]")
        };
        let tail = if i + 1 == n { ",format=yuv420p" } else { "" };
        let (dx, dy) = if moving {
            c.motion
                .overlay_offsets(&format!("(t-{start:.3})"), dur, bw, bh)
        } else {
            (String::new(), String::new())
        };
        fc.push(format!(
            "{prev}[lv{i}]overlay=x='{cx:.1}-w/2{dx}':y='{cy:.1}-h/2{dy}':enable='between(t,{start:.3},{end:.3})':eof_action=pass{tail}{out_label}"
        ));
        prev = out_label;

        if !c.mute && util::has_audio(&c.path) {
            let mut af = vec!["asetpts=PTS-STARTPTS".to_string()];
            af.extend(atempo_chain(spd));
            if fi_af > 0.0 {
                af.push(format!("afade=t=in:st=0:d={fi_af}"));
            }
            if fo_af > 0.0 {
                af.push(format!(
                    "afade=t=out:st={:.3}:d={fo_af}",
                    (dur - fo_af as f64).max(0.0)
                ));
            }
            af.push("aresample=44100".into());
            af.push("aformat=channel_layouts=stereo".into());
            let delay = (start * 1000.0).round() as i64;
            af.push(format!("adelay={delay}|{delay}"));
            fc.push(format!("[{idx}:a]{}[la{i}]", af.join(",")));
            a_labels.push_str(&format!("[la{i}]"));
            a_count += 1;
        }
    }
    if a_count > 0 {
        fc.push(format!(
            "{base_a}{a_labels}amix=inputs={}:duration=first:normalize=0,alimiter=limit=0.97[aout]",
            a_count + 1
        ));
    }
    let out = tmp_dir.join("layered.mp4");
    let inputs = args;
    let mut args: Vec<String> = vec!["-map".into(), "[vout]".into()];
    if a_count > 0 {
        args.extend([
            "-map".into(),
            "[aout]".into(),
            "-c:a".into(),
            "aac".into(),
            "-b:a".into(),
            "192k".into(),
        ]);
    } else {
        if base_a == "[0:a]" {
            args.extend(["-map".into(), "0:a?".into(), "-c:a".into(), "copy".into()]);
        } else {
            args.extend([
                "-map".into(),
                base_a.clone(),
                "-c:a".into(),
                "aac".into(),
                "-b:a".into(),
                "192k".into(),
            ]);
        }
    }
    args.extend([
        "-c:v".into(),
        "libx264".into(),
        "-preset".into(),
        "fast".into(),
        "-crf".into(),
        "18".into(),
        "-pix_fmt".into(),
        "yuv420p".into(),
        "-r".into(),
        FPS.to_string(),
        "-movflags".into(),
        "+faststart".into(),
        out.to_string_lossy().to_string(),
    ]);
    util::ffmpeg_graph(
        &inputs,
        &fc.join(";"),
        &args,
        &tmp_dir.join("graph_layers.txt"),
    )
    .map_err(|e| anyhow!("Üst katman hatası: {e}"))?;
    Ok(out.to_string_lossy().to_string())
}

/// [s, e) aralığı silindiğinde [a0, a1) aralığındaki bir katmanın yeni zamanı.
/// None: katman tamamen silinen aralığın içinde kaldı (veya çok kısaldı).
fn ripple_range(a0: f64, a1: f64, s: f64, e: f64) -> Option<(f64, f64)> {
    let d = e - s;
    let eps = 1e-6;
    let (n0, n1) = if a1 <= s + eps {
        (a0, a1)
    } else if a0 >= e - eps {
        (a0 - d, a1 - d)
    } else if a0 >= s - eps && a1 <= e + eps {
        return None;
    } else if a0 < s && a1 > e {
        (a0, a1 - d)
    } else if a0 < s {
        (a0, s)
    } else {
        (s, a1 - d)
    };
    let n0 = n0.max(0.0);
    if n1 - n0 < 0.05 {
        None
    } else {
        Some((n0, n1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    fn ff(args: &[&str]) {
        let a: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        util::ffmpeg_ok(&a).expect("ffmpeg komutu başarısız");
    }

    #[test]
    fn timeline_export_with_transition_and_text() {
        let dir = std::env::temp_dir().join("aptoza_export_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a.mp4");
        let b = dir.join("b.mp4");
        ff(&[
            "-y",
            "-f",
            "lavfi",
            "-i",
            "testsrc=size=320x240:rate=30",
            "-t",
            "1",
            "-pix_fmt",
            "yuv420p",
            a.to_str().unwrap(),
        ]);
        ff(&[
            "-y",
            "-f",
            "lavfi",
            "-i",
            "smptebars=size=320x240:rate=30",
            "-t",
            "1",
            "-pix_fmt",
            "yuv420p",
            b.to_str().unwrap(),
        ]);

        let mut st = TimelineState::default();
        let ua = st.add_clip(a.to_string_lossy().to_string());
        let ub = st.add_clip(b.to_string_lossy().to_string());
        st.set_transition(
            ua,
            ub,
            Transition {
                effect: "fade".into(),
                duration: 0.4,
            },
        );
        st.add_text(TextOverlay {
            text: "Merhaba".into(),
            x: 20,
            y: 20,
            size: 36,
            start_time: 0.2,
            end_time: 1.4,
            ..TextOverlay::new(0)
        });

        let out = dir.join("out.mp4");
        let inp = st.export_input("640x360".into(), out.to_string_lossy().to_string());
        let status = Arc::new(Mutex::new(String::new()));
        export(inp, status.clone());
        let s = status.lock().unwrap().clone();
        assert!(s.starts_with('\u{F0062}'), "export durumu: {s}");
        let meta = std::fs::metadata(&out).expect("çıktı dosyası yok");
        assert!(meta.len() > 10_000, "çıktı çok küçük: {}", meta.len());
        let dur = util::duration(&out.to_string_lossy());
        assert!(dur > 1.4 && dur < 2.8, "beklenmeyen süre: {dur}");
    }

    #[test]
    fn timeline_transition_across_gap_is_applied() {
        let dir = std::env::temp_dir().join("aptoza_export_gap_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a.mp4");
        let b = dir.join("b.mp4");
        for (p, src, rate) in [(&a, "testsrc", "25"), (&b, "smptebars", "30")] {
            ff(&[
                "-y",
                "-f",
                "lavfi",
                "-i",
                &format!("{src}=size=320x240:rate={rate}"),
                "-t",
                "1",
                "-pix_fmt",
                "yuv420p",
                p.to_str().unwrap(),
            ]);
        }
        let mut st = TimelineState::default();
        let ua = st.add_clip(a.to_string_lossy().to_string());
        let ub = st.add_clip(b.to_string_lossy().to_string());
        // iki klip arasında 0.3 sn boşluk bırak
        if let Some(c) = st.clips.iter_mut().find(|c| c.uid == ub) {
            c.timeline_start += 0.3;
        }
        st.set_transition(
            ua,
            ub,
            Transition {
                effect: "wipeleft".into(),
                duration: 0.4,
            },
        );
        let out = dir.join("out.mp4");
        let inp = st.export_input("320x240".into(), out.to_string_lossy().to_string());
        let status = Arc::new(Mutex::new(String::new()));
        export(inp, status.clone());
        let s = status.lock().unwrap().clone();
        // Uyarı (⚠) yok: geçiş gerçekten uygulandı, concat'e düşülmedi.
        assert!(s.starts_with('\u{F0062}'), "export durumu: {s}");
        let dur = util::duration(&out.to_string_lossy());
        assert!(dur > 2.2 && dur < 2.5, "beklenmeyen süre: {dur}");
    }

    #[test]
    fn ripple_range_cases() {
        // [10, 20) silindi, d = 10
        assert_eq!(ripple_range(0.0, 5.0, 10.0, 20.0), Some((0.0, 5.0)));
        assert_eq!(ripple_range(25.0, 30.0, 10.0, 20.0), Some((15.0, 20.0)));
        assert_eq!(ripple_range(12.0, 18.0, 10.0, 20.0), None);
        assert_eq!(ripple_range(5.0, 30.0, 10.0, 20.0), Some((5.0, 20.0)));
        assert_eq!(ripple_range(5.0, 15.0, 10.0, 20.0), Some((5.0, 10.0)));
        assert_eq!(ripple_range(15.0, 30.0, 10.0, 20.0), Some((10.0, 20.0)));
    }
}
