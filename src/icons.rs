//! Aptoza ikon yazı tipi: tüm simgeler vektör glif olarak `assets/aptoza_icons.ttf`
//! içinde bulunur (Unicode özel kullanım alanı U+F0000...). Böylece simgeler her
//! sistemde aynı, net ve metin rengiyle uyumlu görünür; emoji yazı tipine bağlı değildir.
//! Yazı tipi `tools/make_icons.py` ile üretilir.
use std::sync::Arc;

const ICON_FONT: &[u8] = include_bytes!("../assets/aptoza_icons.ttf");

/// İkon yazı tipini egui'ye yedek yazı tipi olarak ekler.
pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "aptoza_icons".to_owned(),
        Arc::new(egui::FontData::from_static(ICON_FONT)),
    );
    for fam in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        fonts
            .families
            .entry(fam)
            .or_default()
            .push("aptoza_icons".to_owned());
    }
    ctx.set_fonts(fonts);
}

// ---- OTOMATIK ÜRETİLDİ (tools/make_icons.py): ikon sabitleri
#[allow(dead_code)]
pub mod ic {
    pub const REC: &str = "\u{F0000}";
    pub const DOT: &str = "\u{F0001}";
    pub const PAUSE: &str = "\u{F0002}";
    pub const PLAY: &str = "\u{F0003}";
    pub const STOP: &str = "\u{F0004}";
    pub const SKIP_START: &str = "\u{F0005}";
    pub const REVERSE: &str = "\u{F0006}";
    pub const MIC: &str = "\u{F0007}";
    pub const MIC_OFF: &str = "\u{F0008}";
    pub const MIC2: &str = "\u{F0009}";
    pub const VOL: &str = "\u{F000A}";
    pub const VOL_LOW: &str = "\u{F000B}";
    pub const VOL_OFF: &str = "\u{F000C}";
    pub const HEADPHONES: &str = "\u{F000D}";
    pub const WAVE: &str = "\u{F000E}";
    pub const SILENCE: &str = "\u{F000F}";
    pub const LEVEL: &str = "\u{F0010}";
    pub const DENOISE: &str = "\u{F0011}";
    pub const WAVY: &str = "\u{F0012}";
    pub const ECHO: &str = "\u{F0013}";
    pub const COMPRESS: &str = "\u{F0014}";
    pub const BOLT: &str = "\u{F0015}";
    pub const GAUGE: &str = "\u{F0016}";
    pub const FILE_NEW: &str = "\u{F0017}";
    pub const FOLDER: &str = "\u{F0018}";
    pub const FOLDER_OPEN: &str = "\u{F0019}";
    pub const SAVE: &str = "\u{F001A}";
    pub const SAVE_AS: &str = "\u{F001B}";
    pub const EXPORT: &str = "\u{F001C}";
    pub const IMPORT: &str = "\u{F001D}";
    pub const TRASH: &str = "\u{F001E}";
    pub const CLIP: &str = "\u{F001F}";
    pub const CLIP_ADD: &str = "\u{F0020}";
    pub const MUSIC: &str = "\u{F0021}";
    pub const TEXT: &str = "\u{F0022}";
    pub const FONT: &str = "\u{F0023}";
    pub const SUBTITLE: &str = "\u{F0024}";
    pub const SHAPE: &str = "\u{F0025}";
    pub const TRANSITION: &str = "\u{F0026}";
    pub const SPLIT: &str = "\u{F0027}";
    pub const DETACH: &str = "\u{F0028}";
    pub const SCISSORS: &str = "\u{F0029}";
    pub const PENCIL: &str = "\u{F002A}";
    pub const BRUSH: &str = "\u{F002B}";
    pub const EYE: &str = "\u{F002C}";
    pub const PIN: &str = "\u{F002D}";
    pub const TRACKS: &str = "\u{F002E}";
    pub const LAYERS: &str = "\u{F002F}";
    pub const PROXY: &str = "\u{F0030}";
    pub const IMAGE: &str = "\u{F0031}";
    pub const RECT_O: &str = "\u{F0032}";
    pub const CIRCLE_O: &str = "\u{F0033}";
    pub const DIAG: &str = "\u{F0034}";
    pub const CLAPPER: &str = "\u{F0035}";
    pub const CAM: &str = "\u{F0036}";
    pub const MONITOR: &str = "\u{F0037}";
    pub const CAMERA: &str = "\u{F0038}";
    pub const SHOT: &str = "\u{F0039}";
    pub const WEBCAM: &str = "\u{F003A}";
    pub const REGION: &str = "\u{F003B}";
    pub const FULLSCREEN: &str = "\u{F003C}";
    pub const SIZE_S: &str = "\u{F003D}";
    pub const SIZE_M: &str = "\u{F003E}";
    pub const SEARCH: &str = "\u{F003F}";
    pub const ZOOM_IN: &str = "\u{F0040}";
    pub const TARGET: &str = "\u{F0041}";
    pub const SPARKLE: &str = "\u{F0042}";
    pub const WAND: &str = "\u{F0043}";
    pub const CURSOR: &str = "\u{F0044}";
    pub const DROP: &str = "\u{F0045}";
    pub const KEYBOARD: &str = "\u{F0046}";
    pub const BROADCAST: &str = "\u{F0047}";
    pub const HOME: &str = "\u{F0048}";
    pub const PALETTE: &str = "\u{F0049}";
    pub const SLIDERS: &str = "\u{F004A}";
    pub const FADERS: &str = "\u{F004B}";
    pub const RGB: &str = "\u{F004C}";
    pub const CURVE: &str = "\u{F004D}";
    pub const CUBE: &str = "\u{F004E}";
    pub const SNOW: &str = "\u{F004F}";
    pub const SUN: &str = "\u{F0050}";
    pub const MOON: &str = "\u{F0051}";
    pub const RAINBOW: &str = "\u{F0052}";
    pub const CONTRAST: &str = "\u{F0053}";
    pub const BW: &str = "\u{F0054}";
    pub const BULB: &str = "\u{F0055}";
    pub const TAG: &str = "\u{F0056}";
    pub const HASH: &str = "\u{F0057}";
    pub const USER: &str = "\u{F0058}";
    pub const YOUTUBE: &str = "\u{F0059}";
    pub const CODE: &str = "\u{F005A}";
    pub const BOOK: &str = "\u{F005B}";
    pub const LIST: &str = "\u{F005C}";
    pub const STAR5: &str = "\u{F005D}";
    pub const GEAR: &str = "\u{F005E}";
    pub const HELP: &str = "\u{F005F}";
    pub const INFO: &str = "\u{F0060}";
    pub const WARN: &str = "\u{F0061}";
    pub const CHECK: &str = "\u{F0062}";
    pub const CHECK_CIRCLE: &str = "\u{F0063}";
    pub const CROSS: &str = "\u{F0064}";
    pub const PLUS: &str = "\u{F0065}";
    pub const MINUS: &str = "\u{F0066}";
    pub const HOURGLASS: &str = "\u{F0067}";
    pub const CLOCK: &str = "\u{F0068}";
    pub const TIMER: &str = "\u{F0069}";
    pub const REFRESH: &str = "\u{F006A}";
    pub const CONVERT: &str = "\u{F006B}";
    pub const MERGE: &str = "\u{F006C}";
    pub const UNDO: &str = "\u{F006D}";
    pub const REDO: &str = "\u{F006E}";
    pub const RESET: &str = "\u{F006F}";
    pub const ARROW_UP: &str = "\u{F0070}";
    pub const ARROW_DOWN: &str = "\u{F0071}";
    pub const ARROW_LEFT: &str = "\u{F0072}";
    pub const ARROW_RIGHT: &str = "\u{F0073}";
    pub const CHEVRON_DOWN: &str = "\u{F0074}";
    pub const CHEVRON_RIGHT: &str = "\u{F0075}";
    pub const ALIGN_LEFT: &str = "\u{F0076}";
    pub const ALIGN_CENTER: &str = "\u{F0077}";
    pub const ALIGN_RIGHT: &str = "\u{F0078}";
    pub const ALIGN_TOP: &str = "\u{F0079}";
    pub const ALIGN_MID: &str = "\u{F007A}";
    pub const ALIGN_BOT: &str = "\u{F007B}";
    pub const CORNER_TL: &str = "\u{F007C}";
    pub const CORNER_TR: &str = "\u{F007D}";
    pub const CORNER_BL: &str = "\u{F007E}";
    pub const CORNER_BR: &str = "\u{F007F}";
    pub const CORNER_C: &str = "\u{F0080}";
    pub const RESIZE: &str = "\u{F0081}";
    pub const FADE: &str = "\u{F0082}";
    pub const DISSOLVE: &str = "\u{F0083}";
    pub const WIPE_L: &str = "\u{F0084}";
    pub const WIPE_R: &str = "\u{F0085}";
    pub const WIPE_U: &str = "\u{F0086}";
    pub const WIPE_D: &str = "\u{F0087}";
    pub const PIXELS: &str = "\u{F0088}";
    pub const SPIRAL: &str = "\u{F0089}";
    pub const SLICE_H: &str = "\u{F008A}";
    pub const BARS_H: &str = "\u{F008B}";
    pub const BARS_V: &str = "\u{F008C}";
    pub const FLASH: &str = "\u{F008D}";
    pub const CIRCLE_CROP: &str = "\u{F008E}";
    pub const RECT_CROP: &str = "\u{F008F}";
    pub const CIRCLE_OPEN: &str = "\u{F0090}";
    pub const CIRCLE_CLOSE: &str = "\u{F0091}";
    pub const VERT_OPEN: &str = "\u{F0092}";
    pub const VERT_CLOSE: &str = "\u{F0093}";
    pub const HORZ_OPEN: &str = "\u{F0094}";
    pub const HORZ_CLOSE: &str = "\u{F0095}";
    pub const DIAG_TL: &str = "\u{F0096}";
    pub const DIAG_TR: &str = "\u{F0097}";
    pub const DIAG_BL: &str = "\u{F0098}";
    pub const DIAG_BR: &str = "\u{F0099}";
    pub const BLUR: &str = "\u{F009A}";
    pub const SQUEEZE_H: &str = "\u{F009B}";
    pub const SQUEEZE_V: &str = "\u{F009C}";
    pub const PERSPECTIVE: &str = "\u{F009D}";
    pub const PDF: &str = "\u{F009E}";
    pub const HAND: &str = "\u{F009F}";
    pub const LASER: &str = "\u{F00A0}";
    pub const HIGHLIGHTER: &str = "\u{F00A1}";
    pub const SPOTLIGHT: &str = "\u{F00A2}";
    pub const BOARD: &str = "\u{F00A3}";
    pub const GRID: &str = "\u{F00A4}";
    pub const FIT_W: &str = "\u{F00A5}";
    pub const FIT_PAGE: &str = "\u{F00A6}";
    pub const PRESENT: &str = "\u{F00A7}";
    pub const ERASER: &str = "\u{F00A8}";
}
