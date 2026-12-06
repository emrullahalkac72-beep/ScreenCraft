//! ScreenCraft ana arayüzü: kenar çubuğu, sekmeler, kayıt kontrolü, kısayollar,
//! zamanlayıcı, çizim katmanı ve bölge seçici.
mod ai_view;
mod color_panel;
mod download_ui;
mod edit;
mod overlay;
mod pdf_view;
mod record;
mod timeline_ui;
mod window_pick;

use crate::draw::DrawState;
use crate::media::{AudioEffectsParams, ImageItem};
use crate::model::{self, RecorderConfig, Region, Settings};
use crate::recorder::{self, Engine, EngineEvent};
use crate::theme;
use crate::timeline::{TimelineDrag, TimelineState, Uid};
use crate::util;
use eframe::egui;
use egui::{Color32, RichText};
use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use std::path::Path;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

// ------------------------------------------------------------------ yardımcılar
pub fn h1(ui: &mut egui::Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .size(24.0)
            .strong()
            .color(theme::accent()),
    );
}

pub fn h2(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(17.0).strong().color(theme::txt()));
}

pub fn muted(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(RichText::new(text.into()).size(11.5).color(theme::txt2()));
}

pub fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    theme::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
}

pub fn primary_button(text: &str) -> egui::Button<'static> {
    egui::Button::new(
        RichText::new(text.to_string())
            .size(13.0)
            .strong()
            .color(Color32::WHITE),
    )
    .fill(theme::accent())
    .corner_radius(8)
    .min_size(egui::vec2(0.0, 34.0))
}

pub fn secondary_button(text: &str) -> egui::Button<'static> {
    egui::Button::new(
        RichText::new(text.to_string())
            .size(12.0)
            .color(theme::txt()),
    )
    .fill(theme::card2())
    .corner_radius(8)
    .min_size(egui::vec2(0.0, 30.0))
}

pub fn danger_button(text: &str) -> egui::Button<'static> {
    egui::Button::new(
        RichText::new(text.to_string())
            .size(12.0)
            .strong()
            .color(Color32::WHITE),
    )
    .fill(theme::red())
    .corner_radius(8)
    .min_size(egui::vec2(0.0, 30.0))
}

pub fn combo_u32(ui: &mut egui::Ui, id: &str, value: &mut u32, choices: &[u32]) {
    egui::ComboBox::from_id_salt(id)
        .selected_text(value.to_string())
        .width(150.0)
        .show_ui(ui, |ui| {
            for &c in choices {
                ui.selectable_value(value, c, c.to_string());
            }
        });
}

pub fn load_tex(
    ctx: &egui::Context,
    path: &Path,
    name: impl Into<String>,
) -> Option<egui::TextureHandle> {
    let img = image::open(path).ok()?.to_rgba8();
    Some(ctx.load_texture(
        name,
        egui::ColorImage::from_rgba_unmultiplied(
            [img.width() as usize, img.height() as usize],
            img.as_raw(),
        ),
        egui::TextureOptions::LINEAR,
    ))
}

pub fn tex_from_rgba(
    ctx: &egui::Context,
    img: &image::RgbaImage,
    name: impl Into<String>,
) -> egui::TextureHandle {
    ctx.load_texture(
        name,
        egui::ColorImage::from_rgba_unmultiplied(
            [img.width() as usize, img.height() as usize],
            img.as_raw(),
        ),
        egui::TextureOptions::LINEAR,
    )
}

// ------------------------------------------------------------------ durum tipleri
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    Record,
    Edit,
    Timeline,
    Audio,
    Download,
    Pdf,
    Ai,
    Settings,
    Help,
}

impl Nav {
    pub const ALL: [Nav; 9] = [
        Nav::Record,
        Nav::Edit,
        Nav::Timeline,
        Nav::Audio,
        Nav::Download,
        Nav::Pdf,
        Nav::Ai,
        Nav::Settings,
        Nav::Help,
    ];
    pub fn icon(self) -> &'static str {
        match self {
            Nav::Record => "\u{F0036}",
            Nav::Edit => "\u{F002A}",
            Nav::Timeline => "\u{F002E}",
            Nav::Audio => "\u{F000E}",
            Nav::Download => "\u{F0071}",
            Nav::Pdf => "\u{F009E}",
            Nav::Ai => "\u{F0043}",
            Nav::Settings => "\u{F005E}",
            Nav::Help => "\u{F005F}",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Nav::Record => "Kayıt",
            Nav::Edit => "Düzenleme",
            Nav::Timeline => "Timeline",
            Nav::Audio => "Ses Editörü",
            Nav::Download => "Video İndir",
            Nav::Pdf => "PDF Anlatım",
            Nav::Ai => "Yapay Zeka",
            Nav::Settings => "Ayarlar",
            Nav::Help => "Yardım",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum HotAction {
    Start,
    Pause,
    Stop,
    Screenshot,
    Draw,
}

impl HotAction {
    pub const ALL: [HotAction; 5] = [
        HotAction::Start,
        HotAction::Pause,
        HotAction::Stop,
        HotAction::Screenshot,
        HotAction::Draw,
    ];
    pub fn label(self) -> &'static str {
        match self {
            HotAction::Start => "Kayıt Başlat",
            HotAction::Pause => "Duraklat / Devam",
            HotAction::Stop => "Durdur",
            HotAction::Screenshot => "Ekran Görüntüsü",
            HotAction::Draw => "Çizim Modu Aç/Kapat",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            HotAction::Start => "\u{F0000}",
            HotAction::Pause => "\u{F0002}",
            HotAction::Stop => "\u{F0004}",
            HotAction::Screenshot => "\u{F0039}",
            HotAction::Draw => "\u{F002B}",
        }
    }
}

#[derive(Clone, Default)]
pub struct TrimForm {
    pub src: String,
    pub t0: String,
    pub t1: String,
    pub status: String,
    pub dur: String,
}

#[derive(Clone)]
pub struct MergeForm {
    pub list: Vec<String>,
    pub sel: Option<usize>,
    pub status: String,
    pub fmt: String,
}

impl Default for MergeForm {
    fn default() -> Self {
        Self {
            list: Vec::new(),
            sel: None,
            status: String::new(),
            fmt: "mp4".into(),
        }
    }
}

#[derive(Clone, Default)]
pub struct ConvertForm {
    pub src: String,
    pub fmt: String,
    pub status: String,
}

#[derive(Clone)]
pub struct AudioForms {
    pub tab: usize,
    pub trim: TrimForm,
    pub split_src: String,
    pub split_time: String,
    pub split_status: String,
    pub split_dur: String,
    pub conv_src: String,
    pub conv_fmt: String,
    pub conv_br: String,
    pub conv_status: String,
    pub merge: Vec<String>,
    pub merge_sel: Option<usize>,
    pub merge_fmt: String,
    pub merge_status: String,
}

impl Default for AudioForms {
    fn default() -> Self {
        Self {
            tab: 0,
            trim: TrimForm::default(),
            split_src: String::new(),
            split_time: String::new(),
            split_status: String::new(),
            split_dur: String::new(),
            conv_src: String::new(),
            conv_fmt: "mp3".into(),
            conv_br: "192k".into(),
            conv_status: String::new(),
            merge: Vec::new(),
            merge_sel: None,
            merge_fmt: "mp3".into(),
            merge_status: String::new(),
        }
    }
}

pub struct AudioFx {
    pub files: Vec<String>,
    pub src: String,
    pub status: String,
    pub params: AudioEffectsParams,
    pub wave_tex: Option<egui::TextureHandle>,
    pub wave_key: String,
    pub wave_busy: bool,
    pub preview: Option<std::process::Child>,
    pub wave_rx: Option<mpsc::Receiver<anyhow::Result<std::path::PathBuf>>>,
    pub preview_rx: Option<mpsc::Receiver<anyhow::Result<(std::path::PathBuf, Option<String>)>>>,
    pub preview_busy: bool,
}

impl Default for AudioFx {
    fn default() -> Self {
        Self {
            files: Vec::new(),
            src: String::new(),
            status: String::new(),
            params: AudioEffectsParams::default(),
            wave_tex: None,
            wave_key: String::new(),
            wave_busy: false,
            preview: None,
            wave_rx: None,
            preview_rx: None,
            preview_busy: false,
        }
    }
}

pub struct Img2Vid {
    pub items: Vec<ImageItem>,
    pub res: String,
    pub custom_w: String,
    pub custom_h: String,
    pub def_dur: String,
    pub out: String,
    pub status: String,
    pub effects_idx: Option<usize>,
    pub fx_tex: Option<egui::TextureHandle>,
    pub fx_key: u64,
    pub fx_dirty: Option<Instant>,
}

impl Default for Img2Vid {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            res: "1920x1080".into(),
            custom_w: "1920".into(),
            custom_h: "1080".into(),
            def_dur: "5.0".into(),
            out: String::new(),
            status: String::new(),
            effects_idx: None,
            fx_tex: None,
            fx_key: 0,
            fx_dirty: None,
        }
    }
}

pub struct Scheduler {
    pub start: chrono::DateTime<chrono::Local>,
    pub end: chrono::DateTime<chrono::Local>,
    /// Zamanlı kayıt başlatıldı mı? (bitişten sonra yeniden başlamayı engeller)
    pub started: bool,
}

// ------------------------------------------------------------------ App
pub struct App {
    pub settings: Settings,
    pub engine: Engine,
    pub draw: DrawState,
    pub nav: Nav,
    pub timeline: TimelineState,
    pub edit_tab: usize,
    pub pdf: pdf_view::PdfState,

    pub tl_tab: usize,
    pub tl_drag: Option<TimelineDrag>,
    pub tl_preview_rx: Option<mpsc::Receiver<(Uid, i64, anyhow::Result<std::path::PathBuf>)>>,
    pub tl_preview_busy: bool,
    pub tl_fx_rx: Option<
        mpsc::Receiver<(
            u64,
            anyhow::Result<std::path::PathBuf>,
            Option<color_panel::Hist>,
        )>,
    >,
    pub tl_fx_busy: bool,
    /// Efekt penceresi sekmesi: 0 = Efekt & Filtre, 1 = Renk Düzenleme.
    pub tl_fx_mode: u8,
    pub tl_auto_len: f32,
    pub tl_auto_tdur: f32,
    pub tl_auto_random: bool,
    pub tl_auto_msg: String,
    /// Önizlemede orijinali (efektsiz) göster.
    pub tl_fx_compare: bool,
    /// Son önizleme karesinin histogramı.
    pub tl_hist: Option<color_panel::Hist>,
    /// Proxy video üreticisi.
    pub proxy: crate::proxy::Manager,
    pub tl_proxy_open: bool,
    /// Proxy otomatik üretim imzası (klip listesi/ayar değişince yeniden kuyruğa alınır).
    pub tl_proxy_sig: u64,
    /// Son görülen proxy üretim sayacı (önizlemeyi yenilemek için).
    pub tl_proxy_gen: u64,
    /// Üst video katmanı önizleme kareleri: uid -> (zaman anahtarı, efekt özeti, doku).
    pub tl_layer_tex: std::collections::HashMap<Uid, (i64, u64, egui::TextureHandle)>,
    pub tl_layer_busy: std::collections::HashSet<Uid>,
    pub tl_layer_fail: std::collections::HashSet<(Uid, i64, u64)>,
    pub tl_layer_tx: mpsc::Sender<(Uid, i64, u64, anyhow::Result<std::path::PathBuf>)>,
    pub tl_layer_rx: mpsc::Receiver<(Uid, i64, u64, anyhow::Result<std::path::PathBuf>)>,
    pub tl_fx_dirty: Option<Instant>,
    pub tl_export_open: bool,
    pub tl_export_out: String,
    pub tl_audio_on: bool,
    pub tl_asset_tex: std::collections::HashMap<String, egui::TextureHandle>,
    pub tl_overlap_warn: bool,
    pub tl_playing_clip: Option<Uid>,
    pub tl_pending: Option<TlPending>,
    /// Kayıt sırasında ana pencere simge durumuna alınır; önceki konum/boyut burada saklanır.
    pub main_hidden: Option<(egui::Pos2, egui::Vec2)>,
    /// Kullanıcı kayıt sırasında araç panelinden ana sayfayı açtıysa pencere yeniden küçülmez.
    pub main_user_shown: bool,
    pub tl_allow_close: bool,
    pub tl_last_autosave: Option<Instant>,
    pub recover_prompt: bool,

    pub notice: Option<(bool, String)>,
    /// Kayıt bittiğinde bilgi penceresinde "Timeline'da aç" düğmesi için video yolu.
    pub notice_video: Option<String>,
    pub recording_stopping: bool,
    pub draw_mode: bool,
    pub tool_open: bool,
    pub overlay_ops: Vec<crate::draw::DrawOp>,
    pub overlay_text: Option<(egui::Pos2, String)>,
    pub overlay_last_pt: Option<egui::Pos2>,
    pub overlay_freehand: Vec<(f32, f32)>,

    pub webcam_tex: Option<egui::TextureHandle>,
    pub webcam_seq: u64,
    pub show_cam_preview: bool,
    pub cam_res_list: Vec<(u32, u32)>,
    pub cam_res_busy: bool,
    pub cam_res_rx: Option<mpsc::Receiver<Vec<(u32, u32)>>>,

    pub trim: TrimForm,
    pub merge: MergeForm,
    pub convert: ConvertForm,
    pub audio: AudioForms,
    pub afx: AudioFx,
    pub dl: download_ui::DownloadState,
    pub img2vid: Img2Vid,
    pub ai: ai_view::AiState,

    pub sched_start_text: String,
    pub sched_end_text: String,
    pub sched_status: String,
    pub scheduler: Option<Scheduler>,
    pub hotkey_capture: Option<HotAction>,
    pub hotkey_captured: String,
    pub hotkey_mgr: Option<GlobalHotKeyManager>,
    pub hotkey_ids: Vec<(u32, HotAction)>,
    pub hotkey_error: String,

    pub region_select: Option<image::RgbaImage>,
    pub region_tex: Option<egui::TextureHandle>,
    pub region_drag: Option<(egui::Pos2, egui::Pos2)>,
    pub region_mon: (i32, i32),
    /// Pencere / web sayfası seçici iletişim kutusu.
    pub win_picker: Option<window_pick::WinPicker>,
    /// Seçili pencerenin önbelleğe alınmış ekran dikdörtgeni.
    pub win_rect_cache: Option<(Instant, Option<(i32, i32, u32, u32)>)>,

    pub fx_dirty: Option<Instant>,
    pub job_status: SharedStatus,
    pub show_webcam_window: bool,
    pub preview_audio: Option<std::process::Child>,
    pub last_tick: Instant,
}

impl App {
    pub fn new() -> Self {
        let settings = Settings::load();
        theme::set_dark(settings.dark);
        let draw = DrawState::default();
        let engine = Engine::new(draw.ops.clone());
        let (tl_layer_tx, tl_layer_rx) = mpsc::channel();
        let mut app = Self {
            settings,
            engine,
            draw,
            nav: Nav::Record,
            timeline: TimelineState::default(),
            edit_tab: 0,
            pdf: Default::default(),
            tl_tab: 0,
            tl_drag: None,
            tl_preview_rx: None,
            tl_preview_busy: false,
            tl_fx_rx: None,
            tl_fx_busy: false,
            tl_fx_mode: 0,
            tl_auto_len: 15.0,
            tl_auto_tdur: 0.6,
            tl_auto_random: true,
            tl_auto_msg: String::new(),
            tl_fx_compare: false,
            tl_hist: None,
            proxy: crate::proxy::Manager::new(),
            tl_proxy_open: false,
            tl_proxy_sig: 0,
            tl_proxy_gen: 0,
            tl_layer_tex: std::collections::HashMap::new(),
            tl_layer_busy: std::collections::HashSet::new(),
            tl_layer_fail: std::collections::HashSet::new(),
            tl_layer_tx,
            tl_layer_rx,
            tl_fx_dirty: None,
            tl_export_open: false,
            tl_export_out: String::new(),
            tl_audio_on: true,
            tl_asset_tex: Default::default(),
            tl_overlap_warn: false,
            tl_playing_clip: None,
            tl_pending: None,
            main_hidden: None,
            main_user_shown: false,
            tl_allow_close: false,
            tl_last_autosave: None,
            recover_prompt: false,
            notice: None,
            notice_video: None,
            recording_stopping: false,
            draw_mode: false,
            tool_open: false,
            overlay_ops: Vec::new(),
            overlay_text: None,
            overlay_last_pt: None,
            overlay_freehand: Vec::new(),
            webcam_tex: None,
            webcam_seq: 0,
            show_cam_preview: true,
            cam_res_list: vec![(1280, 720)],
            cam_res_busy: false,
            cam_res_rx: None,
            trim: TrimForm::default(),
            merge: MergeForm::default(),
            convert: ConvertForm {
                fmt: "mp4".into(),
                ..Default::default()
            },
            audio: AudioForms::default(),
            afx: AudioFx::default(),
            dl: Default::default(),
            img2vid: Img2Vid::default(),
            ai: ai_view::AiState::default(),
            sched_start_text: String::new(),
            sched_end_text: String::new(),
            sched_status: String::new(),
            scheduler: None,
            hotkey_capture: None,
            hotkey_captured: String::new(),
            hotkey_mgr: None,
            hotkey_ids: Vec::new(),
            hotkey_error: String::new(),
            region_select: None,
            region_tex: None,
            region_drag: None,
            region_mon: (0, 0),
            win_picker: None,
            win_rect_cache: None,
            fx_dirty: None,
            job_status: Arc::new(Mutex::new(String::new())),
            show_webcam_window: true,
            preview_audio: None,
            last_tick: Instant::now(),
        };
        app.img2vid.out = Path::new(&app.settings.recorder.output_dir)
            .join("gorsel_video.mp4")
            .to_string_lossy()
            .to_string();
        app.register_hotkeys();
        app.recover_prompt = util::autosave_path().exists();
        app
    }

    // -------------------------------------------------------------- bildirim
    pub fn info(&mut self, text: impl Into<String>) {
        self.notice_video = None;
        self.notice = Some((false, text.into()));
    }

    pub fn error(&mut self, text: impl Into<String>) {
        self.notice_video = None;
        self.notice = Some((true, text.into()));
    }

    pub fn job_text(&self) -> String {
        self.job_status
            .lock()
            .map(|s| s.clone())
            .unwrap_or_default()
    }

    pub fn run_job<F>(&mut self, job: F)
    where
        F: FnOnce() -> anyhow::Result<String> + Send + 'static,
    {
        util::spawn_job(self.job_status.clone(), job);
    }

    pub fn show_job_status(&self, ui: &mut egui::Ui) {
        let s = self.job_text();
        if s.is_empty() {
            return;
        }
        let col = if s.starts_with('\u{F0062}') {
            theme::accent()
        } else if s.starts_with('\u{F0064}') {
            theme::red()
        } else {
            theme::yellow()
        };
        ui.label(RichText::new(s).size(12.0).color(col));
    }

    pub fn show_notice(&mut self, ctx: &egui::Context) {
        let Some((is_err, text)) = self.notice.clone() else {
            return;
        };
        let mut open = true;
        let mut open_in_timeline: Option<String> = None;
        egui::Window::new(if is_err { "\u{F0061} Hata" } else { "\u{F0060} Bilgi" })
            .collapsible(false)
            .resizable(true)
            .default_width(460.0)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(&text)
                        .color(if is_err { theme::red() } else { theme::txt() })
                        .size(13.0),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if let Some(video) = self.notice_video.clone() {
                        if ui.add(primary_button("\u{F002E} Timeline'da aç")).clicked() {
                            open_in_timeline = Some(video);
                        }
                    }
                    let tamam = if self.notice_video.is_some() {
                        ui.add(secondary_button("Tamam"))
                    } else {
                        ui.add(primary_button("Tamam"))
                    };
                    if tamam.clicked() {
                        self.notice = None;
                        self.notice_video = None;
                    }
                });
            });
        if !open {
            self.notice = None;
            self.notice_video = None;
        }
        if let Some(path) = open_in_timeline {
            self.notice = None;
            self.notice_video = None;
            if util::duration(&path) <= 0.05 {
                self.error(format!("Video açılamadı (süre okunamadı):\n{path}"));
                return;
            }
            let _ = self.timeline.add_to_library(&path);
            self.timeline.add_clip(path);
            self.timeline.regenerate_thumbs(ctx);
            self.nav = Nav::Timeline;
            if let Ok(mut st) = self.timeline.status.lock() {
                *st = "\u{F0062} Kaydedilen video timeline'a eklendi.".to_string();
            }
        }
    }

    // -------------------------------------------------------------- kayıt
    pub fn apply_engine_settings(&mut self) {
        if self.settings.recorder.webcam_res.0 < 2 || self.settings.recorder.webcam_res.1 < 2 {
            self.settings.recorder.webcam_res = (1280, 720);
        }
    }

    pub fn start_recording(&mut self) {
        if self.engine.is_active() || self.recording_stopping {
            return;
        }
        self.apply_engine_settings();
        let mut cfg: RecorderConfig = self.settings.recorder.clone();
        if self.settings.stream.enabled {
            if let Err(e) = crate::stream::build_url(&self.settings.stream) {
                self.error(format!(
                    "Canlı yayın ayarı eksik: {e}\nAyarlar > Canlı Yayın bölümünü kontrol edin."
                ));
                return;
            }
            cfg.stream = Some(self.settings.stream.clone());
        }
        if !cfg.screen_on && !cfg.webcam_on {
            self.error("Lütfen en az bir kayıt kaynağı etkinleştirin (Ekran Kaydı veya Webcam).");
            return;
        }
        match self.engine.start(cfg) {
            Ok(()) => {
                self.show_webcam_window = true;
                if self.draw_mode {
                    self.draw.clear();
                }
                self.draw_mode = self.settings.recorder.screen_on && self.draw_mode;
                // kayıt sırasında yalnızca çizim/kayıt araç paneli görünür kalır
                self.tool_open = true;
                self.settings.save().ok();
            }
            Err(e) => self.error(format!("Kayıt başlatılamadı: {e}")),
        }
    }

    pub fn stop_recording(&mut self) {
        if !self.engine.is_active() || self.recording_stopping {
            return;
        }
        self.recording_stopping = true;
        self.engine.stop();
        self.draw_mode = false;
        self.tool_open = false;
        self.stop_preview_audio();
    }

    pub fn pause_resume(&mut self) {
        if !self.engine.is_active() {
            return;
        }
        if self.engine.is_paused() {
            self.engine.resume();
        } else {
            self.engine.pause();
        }
    }

    pub fn process_engine(&mut self) {
        while let Some(ev) = self.engine.poll() {
            let EngineEvent::Done { ok, path, message } = ev;
            self.recording_stopping = false;
            self.show_webcam_window = false;
            self.webcam_tex = None;
            if ok {
                let p = path.unwrap_or_default();
                let warning = self.engine.shared.error.lock().ok().and_then(|e| e.clone());
                let message = if let Some(w) = warning {
                    format!("\u{F0063} Video kaydedildi:\n{}\n\nSes uyarısı: {}", p, w)
                } else {
                    format!("\u{F0063} Video kaydedildi:\n{}", p)
                };
                self.notice = Some((false, message));
                self.notice_video = if p.is_empty() { None } else { Some(p) };
            } else {
                self.notice_video = None;
                self.notice = Some((
                    true,
                    message.unwrap_or_else(|| {
                        "Video kaydedilemedi. FFmpeg kurulumunu, çıktı klasörü izinlerini ve disk alanını kontrol edin.".into()
                    }),
                ));
            }
        }
    }

    pub fn update_webcam(&mut self, ctx: &egui::Context) {
        if !self.engine.is_active() || !self.settings.recorder.webcam_on {
            return;
        }
        let Some(fr) = self.engine.shared.webcam_frame() else {
            return;
        };
        if fr.seq == self.webcam_seq {
            return;
        }
        self.webcam_seq = fr.seq;
        let mut rgba = Vec::with_capacity((fr.w * fr.h * 4) as usize);
        for px in fr.bgr.chunks_exact(3) {
            rgba.extend_from_slice(&[px[2], px[1], px[0], 255]);
        }
        self.webcam_tex = Some(ctx.load_texture(
            "webcam_live",
            egui::ColorImage::from_rgba_unmultiplied([fr.w as usize, fr.h as usize], &rgba),
            egui::TextureOptions::LINEAR,
        ));
    }

    pub fn take_screenshot(&mut self) {
        let fmt = self.settings.screenshot_format.clone();
        let name = format!("screenshot_{}.{}", util::stamp(), fmt);
        let start_dir = Path::new(&self.settings.recorder.output_dir);
        let Some(path) = rfd::FileDialog::new()
            .set_title("Ekran Görüntüsünü Kaydet")
            .set_directory(start_dir)
            .set_file_name(&name)
            .add_filter(fmt.to_uppercase(), &[fmt.as_str()])
            .save_file()
        else {
            return;
        };
        let shot = if let Some(t) = self.settings.recorder.window.clone() {
            crate::window_capture::capture_once(&t, self.settings.recorder.window_crop_top)
        } else {
            util::capture_rgba(self.settings.recorder.region.map(|r| r.tuple()))
        };
        match shot {
            Ok(img) => match util::save_rgba(&path, &img, &fmt) {
                Ok(()) => self.info(format!(
                    "\u{F0039} Ekran görüntüsü kaydedildi:\n{}",
                    path.display()
                )),
                Err(e) => self.error(format!("Görsel kaydedilemedi: {e}")),
            },
            Err(e) => self.error(format!("Ekran görüntüsü alınamadı: {e}")),
        }
    }

    // -------------------------------------------------------------- bölge
    pub fn start_region_select(&mut self, ctx: &egui::Context) {
        let monitors = match xcap::Monitor::all() {
            Ok(m) => m,
            Err(e) => {
                self.error(format!("Monitörler listelenemedi: {e}"));
                return;
            }
        };
        let mon = monitors
            .iter()
            .find(|m| m.is_primary().unwrap_or(false))
            .or_else(|| monitors.first())
            .cloned();
        let Some(mon) = mon else {
            self.error("Monitör bulunamadı.");
            return;
        };
        let (mx, my) = (mon.x().unwrap_or(0), mon.y().unwrap_or(0));
        match mon.capture_image() {
            Ok(img) => {
                let tex = tex_from_rgba(ctx, &img, "region_shot");
                self.region_mon = (mx, my);
                self.region_tex = Some(tex);
                self.region_select = Some(img);
                self.region_drag = None;
            }
            Err(e) => self.error(format!("Ekran görüntüsü alınamadı: {e}")),
        }
    }

    pub fn set_region(&mut self, r: Option<Region>) {
        if r.is_some() {
            self.settings.recorder.window = None; // bölge seçimi pencere modunun yerine geçer
        }
        self.settings.recorder.region = r;
        self.settings.save().ok();
    }

    // -------------------------------------------------------------- çizim
    pub fn toggle_draw(&mut self, ctx: &egui::Context) {
        self.draw_mode = !self.draw_mode;
        self.tool_open = self.draw_mode;
        if !self.draw_mode {
            self.overlay_text = None;
            self.draw.clear();
            self.overlay_ops.clear();
        }
        ctx.request_repaint();
    }

    pub fn clear_overlay(&mut self) {
        self.overlay_ops.clear();
        self.draw.clear();
        self.draw.drag_start = None;
        self.overlay_freehand.clear();
        self.overlay_last_pt = None;
    }

    pub fn set_zoom(&mut self, z: f32) {
        self.settings.recorder.zoom = z.clamp(1.0, 4.0);
        self.engine.shared.set_zoom(self.settings.recorder.zoom);
    }

    // -------------------------------------------------------------- kısayollar
    pub fn register_hotkeys(&mut self) {
        self.hotkey_mgr = None;
        self.hotkey_ids.clear();
        self.hotkey_error.clear();
        let mgr = match GlobalHotKeyManager::new() {
            Ok(m) => m,
            Err(e) => {
                self.hotkey_error = format!("Global kısayollar başlatılamadı: {e}");
                return;
            }
        };
        let list: Vec<(HotAction, String)> = vec![
            (HotAction::Start, self.settings.shortcuts.start.clone()),
            (HotAction::Pause, self.settings.shortcuts.pause.clone()),
            (HotAction::Stop, self.settings.shortcuts.stop.clone()),
            (
                HotAction::Screenshot,
                self.settings.shortcuts.screenshot.clone(),
            ),
            (HotAction::Draw, self.settings.shortcuts.draw.clone()),
        ];
        let mut errors = Vec::new();
        for (action, text) in list {
            let t = text.trim();
            if t.is_empty() || t == "—" || t == "-" {
                continue;
            }
            match t.parse::<HotKey>() {
                Ok(hk) => match mgr.register(hk) {
                    Ok(()) => self.hotkey_ids.push((hk.id(), action)),
                    Err(e) => errors.push(format!("{}: {e}", t)),
                },
                Err(e) => errors.push(format!("{}: geçersiz ({e})", t)),
            }
        }
        if !errors.is_empty() {
            self.hotkey_error = errors.join("  |  ");
        }
        self.hotkey_mgr = Some(mgr);
    }

    pub fn shortcut_text(&self, a: HotAction) -> &str {
        match a {
            HotAction::Start => &self.settings.shortcuts.start,
            HotAction::Pause => &self.settings.shortcuts.pause,
            HotAction::Stop => &self.settings.shortcuts.stop,
            HotAction::Screenshot => &self.settings.shortcuts.screenshot,
            HotAction::Draw => &self.settings.shortcuts.draw,
        }
    }

    /// Aynı tuş birleşimi başka bir işleve atanmışsa o işlevin adını döndürür.
    pub fn shortcut_conflict(&self, a: HotAction, text: &str) -> Option<&'static str> {
        let id = text.trim().parse::<HotKey>().ok()?.id();
        [
            (HotAction::Start, "Kaydı başlat"),
            (HotAction::Pause, "Duraklat / sürdür"),
            (HotAction::Stop, "Kaydı durdur"),
            (HotAction::Screenshot, "Ekran görüntüsü"),
            (HotAction::Draw, "Çizim modu"),
        ]
        .into_iter()
        .filter(|(x, _)| *x != a)
        .find(|(x, _)| {
            self.shortcut_text(*x)
                .trim()
                .parse::<HotKey>()
                .map(|h| h.id() == id)
                .unwrap_or(false)
        })
        .map(|(_, n)| n)
    }

    pub fn set_shortcut(&mut self, a: HotAction, text: String) {
        match a {
            HotAction::Start => self.settings.shortcuts.start = text,
            HotAction::Pause => self.settings.shortcuts.pause = text,
            HotAction::Stop => self.settings.shortcuts.stop = text,
            HotAction::Screenshot => self.settings.shortcuts.screenshot = text,
            HotAction::Draw => self.settings.shortcuts.draw = text,
        }
        self.register_hotkeys();
    }

    fn poll_hotkeys(&mut self, ctx: &egui::Context) {
        if self.hotkey_ids.is_empty() || self.hotkey_capture.is_some() {
            // Olayları biriktirme: kısayol atanırken/kayıtsızken gelen olaylar sonradan tetiklenmesin.
            for _ in GlobalHotKeyEvent::receiver().try_iter() {}
            return;
        }
        let mut action = None;
        for ev in GlobalHotKeyEvent::receiver().try_iter() {
            if ev.state != HotKeyState::Pressed {
                continue;
            }
            if let Some((_, a)) = self.hotkey_ids.iter().find(|(id, _)| *id == ev.id) {
                action = Some(*a);
                break;
            }
        }
        if let Some(a) = action {
            self.run_hot_action(a, ctx);
        }
    }

    pub fn run_hot_action(&mut self, a: HotAction, ctx: &egui::Context) {
        match a {
            HotAction::Start => self.start_recording(),
            HotAction::Pause => self.pause_resume(),
            HotAction::Stop => self.stop_recording(),
            HotAction::Screenshot => self.take_screenshot(),
            HotAction::Draw => self.toggle_draw(ctx),
        }
    }

    pub fn capture_hotkey(&mut self, ctx: &egui::Context) {
        if self.hotkey_capture.is_none() {
            return;
        }
        let mut pressed: Option<String> = None;
        let mut cancel = false;
        ctx.input(|i| {
            if i.key_pressed(egui::Key::Escape) {
                cancel = true;
            }
            for ev in &i.events {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = ev
                {
                    if let Some(name) = egui_key_name(*key) {
                        let mut s = String::new();
                        if modifiers.ctrl {
                            s.push_str("ctrl+");
                        }
                        if modifiers.shift {
                            s.push_str("shift+");
                        }
                        if modifiers.alt {
                            s.push_str("alt+");
                        }
                        if modifiers.command && !modifiers.ctrl {
                            s.push_str("super+");
                        }
                        s.push_str(&name);
                        pressed = Some(s);
                    }
                }
            }
        });
        if let Some(p) = pressed {
            self.hotkey_captured = p;
        }
        if cancel {
            self.hotkey_capture = None;
            self.hotkey_captured.clear();
        }
    }

    // -------------------------------------------------------------- zamanlayıcı
    pub fn set_scheduler(&mut self) {
        use chrono::{Local, Timelike};
        let parse = |s: &str| -> Option<(u32, u32)> {
            let (h, m) = s.split_once(':')?;
            Some((h.trim().parse().ok()?, m.trim().parse().ok()?))
        };
        let Some((sh, sm)) = parse(&self.sched_start_text) else {
            self.error("Başlangıç saati SS:DD biçiminde olmalıdır (örn. 14:30).");
            return;
        };
        let Some((eh, em)) = parse(&self.sched_end_text) else {
            self.error("Bitiş saati SS:DD biçiminde olmalıdır (örn. 15:00).");
            return;
        };
        if sh > 23 || eh > 23 || sm > 59 || em > 59 {
            self.error("Saat değerleri geçersiz.");
            return;
        }
        let now = Local::now();
        let mut start = now
            .with_hour(sh)
            .and_then(|d| d.with_minute(sm))
            .and_then(|d| d.with_second(0))
            .unwrap_or(now);
        let mut end = now
            .with_hour(eh)
            .and_then(|d| d.with_minute(em))
            .and_then(|d| d.with_second(0))
            .unwrap_or(now);
        if start < now {
            start += chrono::Duration::days(1);
        }
        if end < start {
            end += chrono::Duration::days(1);
        }
        self.sched_status = format!(
            "\u{F0068} Bekleniyor... Başlangıç: {}  |  Bitiş: {}",
            start.format("%H:%M"),
            end.format("%H:%M")
        );
        self.scheduler = Some(Scheduler {
            start,
            end,
            started: false,
        });
    }

    pub fn start_preview_audio(&mut self, clip: &crate::timeline::Clip, rel: f64) {
        self.stop_preview_audio();
        if clip.mute {
            return;
        }
        let args = vec![
            "-nodisp".into(),
            "-autoexit".into(),
            "-loglevel".into(),
            "quiet".into(),
            "-ss".into(),
            format!("{:.3}", clip.trim_start + rel),
            "-t".into(),
            format!("{:.3}", (clip.clip_duration() - rel).clamp(0.2, 60.0)),
            "-i".into(),
            clip.path.clone(),
        ];
        if let Ok(child) = util::ffplay()
            .args(&args)
            .stdin(std::process::Stdio::null())
            .spawn()
        {
            self.preview_audio = Some(child);
        }
    }

    /// Bağımsız ses parçasını (kırpma + ses seviyesi + efektler) ffplay ile dinletir.
    pub fn start_preview_audio_track(&mut self, a: &crate::timeline::AudioTrack) {
        self.stop_preview_audio();
        let mut args: Vec<String> = vec![
            "-nodisp".into(),
            "-autoexit".into(),
            "-loglevel".into(),
            "quiet".into(),
            "-ss".into(),
            format!("{:.3}", a.trim_start),
            "-t".into(),
            format!("{:.3}", a.clip_duration().clamp(0.2, 60.0)),
        ];
        let filters = a.fx_filters();
        if !filters.is_empty() {
            args.extend(["-af".into(), filters.join(",")]);
        }
        args.extend(["-i".into(), a.path.clone()]);
        if let Ok(child) = util::ffplay()
            .args(&args)
            .stdin(std::process::Stdio::null())
            .spawn()
        {
            self.preview_audio = Some(child);
        }
    }

    pub fn stop_preview_audio(&mut self) {
        if let Some(mut c) = self.preview_audio.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }

    // -------------------------------------------------------------- kenar çubuğu
    fn sidebar(&mut self, ui: &mut egui::Ui, _ctx: &egui::Context) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(6.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("\u{F0042} ScreenCraft")
                            .size(26.0)
                            .strong()
                            .color(theme::accent()),
                    );
                    muted(ui, "Modern Ekran Kaydedici");
                });
                ui.add_space(6.0);
                ui.separator();
                let mut switch_to = None;
                for nav in Nav::ALL {
                    let selected = self.nav == nav;
                    let text = RichText::new(format!("{}  {}", nav.icon(), nav.label()))
                        .size(13.0)
                        .strong()
                        .color(if selected {
                            Color32::WHITE
                        } else {
                            theme::txt()
                        });
                    let btn = egui::Button::new(text)
                        .fill(if selected {
                            theme::accent2()
                        } else {
                            theme::card2()
                        })
                        .corner_radius(8)
                        .min_size(egui::vec2(ui.available_width(), 38.0));
                    if ui.add(btn).clicked() {
                        switch_to = Some(nav);
                    }
                }
                if let Some(n) = switch_to {
                    self.nav = n;
                }
                ui.add_space(4.0);
                if ui
                    .add(
                        primary_button("\u{F0049}  Araç Paneli")
                            .min_size(egui::vec2(ui.available_width(), 36.0)),
                    )
                    .clicked()
                {
                    self.tool_open = !self.tool_open;
                }
                ui.separator();

                ui.label(
                    RichText::new("\u{F0039} Ekran Görüntüsü")
                        .size(12.0)
                        .strong()
                        .color(theme::accent2()),
                );
                let mut fmt = self.settings.screenshot_format.clone();
                egui::ComboBox::from_id_salt("ss_fmt")
                    .selected_text(fmt.to_uppercase())
                    .width(ui.available_width() - 8.0)
                    .show_ui(ui, |ui| {
                        for f in ["png", "jpg", "bmp", "webp", "tiff"] {
                            ui.selectable_value(&mut fmt, f.to_string(), f.to_uppercase());
                        }
                    });
                self.settings.screenshot_format = fmt;
                if ui
                    .add(
                        primary_button("\u{F0039}  Ekran Görüntüsü Al")
                            .min_size(egui::vec2(ui.available_width(), 34.0)),
                    )
                    .clicked()
                {
                    self.take_screenshot();
                }
                ui.separator();

                let active = self.engine.is_active();
                let paused = self.engine.is_paused();
                let (status, status_col) = if self.recording_stopping {
                    ("\u{F0067} Kaydediliyor...".to_string(), theme::yellow())
                } else if active && paused {
                    ("\u{F0002} Duraklatıldı".to_string(), theme::yellow())
                } else if active {
                    ("\u{F0001} Kayıt Yapılıyor".to_string(), theme::red())
                } else {
                    ("\u{F0001} Hazır".to_string(), theme::green())
                };
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(status).size(12.0).strong().color(status_col));
                    let t = if active {
                        self.engine.shared.elapsed_str()
                    } else {
                        "00:00:00".into()
                    };
                    ui.label(
                        RichText::new(t)
                            .size(28.0)
                            .strong()
                            .monospace()
                            .color(theme::accent()),
                    );
                });

                let start_enabled = !active && !self.recording_stopping;
                if ui
                    .add_enabled(
                        start_enabled,
                        primary_button("\u{F0000} Başlat").min_size(egui::vec2(ui.available_width(), 38.0)),
                    )
                    .clicked()
                {
                    self.start_recording();
                }
                let pause_text = if paused {
                    "\u{F0003} Devam Et"
                } else {
                    "\u{F0002} Duraklat"
                };
                if ui
                    .add_enabled(
                        active && !self.recording_stopping,
                        secondary_button(pause_text)
                            .min_size(egui::vec2(ui.available_width(), 34.0)),
                    )
                    .clicked()
                {
                    self.pause_resume();
                }
                if ui
                    .add_enabled(
                        active && !self.recording_stopping,
                        danger_button("\u{F0004} Durdur").min_size(egui::vec2(ui.available_width(), 34.0)),
                    )
                    .clicked()
                {
                    self.stop_recording();
                }
                let muted = self.engine.is_muted();
                let mic_text = if muted {
                    "\u{F0008} Mikrofon Kapalı"
                } else {
                    "\u{F0007} Mikrofon Açık"
                };
                if ui
                    .add_enabled(
                        active && self.settings.recorder.audio_on,
                        secondary_button(mic_text).min_size(egui::vec2(ui.available_width(), 32.0)),
                    )
                    .clicked()
                {
                    self.engine.toggle_mute();
                }
                ui.add_space(8.0);
            });
    }

    // -------------------------------------------------------------- güncelleme
    fn tick(&mut self, ctx: &egui::Context) {
        if self.engine.is_active() {
            if self.settings.recorder.zoom > 1.001 {
                if let Some((x, y)) = util::cursor_pos() {
                    let (ox, oy) = self
                        .capture_rect()
                        .map(|r| (r.0, r.1))
                        .unwrap_or((0, 0));
                    let cz = self.engine.shared.zoom_center.lock();
                    if let Ok(mut g) = cz {
                        *g = Some(((x - ox) as f32, (y - oy) as f32));
                    }
                }
            }
            let fps = self.settings.recorder.fps.max(5) as u64;
            ctx.request_repaint_after(Duration::from_millis((1000 / fps).max(15)));
        } else if self.draw_mode {
            ctx.request_repaint_after(Duration::from_millis(33));
        }

        if let Some(mut sched) = self.scheduler.take() {
            let now = chrono::Local::now();
            if !sched.started {
                if now >= sched.end {
                    // başlangıç kaçırıldı ve bitiş de geçti
                    self.sched_status = "\u{F0061} Zamanlanmış kayıt zamanı geçti, iptal edildi.".into();
                    ctx.request_repaint();
                    return;
                }
                if now >= sched.start && !self.engine.is_active() && !self.recording_stopping {
                    self.start_recording();
                    if self.engine.is_active() {
                        sched.started = true;
                        self.sched_status = "\u{F0000} Zamanlı kayıt yapılıyor...".into();
                    } else {
                        self.sched_status = "\u{F0064} Zamanlı kayıt başlatılamadı.".into();
                        ctx.request_repaint();
                        return;
                    }
                }
            } else if self.engine.is_active() {
                if now >= sched.end && !self.recording_stopping {
                    self.stop_recording();
                }
            } else if !self.recording_stopping {
                // kayıt bitti (zamanlı ya da elle durduruldu): zamanlayıcı görevini tamamladı
                self.sched_status = "\u{F0062} Zamanlanmış kayıt tamamlandı.".into();
                ctx.request_repaint();
                return;
            }
            self.scheduler = Some(sched);
            ctx.request_repaint_after(Duration::from_millis(500));
        }

        if let Some(rx) = self.cam_res_rx.take() {
            match rx.try_recv() {
                Ok(list) => {
                    self.cam_res_busy = false;
                    if !list.is_empty() {
                        self.cam_res_list = list;
                        self.settings.recorder.webcam_res = self.cam_res_list[0];
                    }
                }
                Err(mpsc::TryRecvError::Empty) => self.cam_res_rx = Some(rx),
                Err(mpsc::TryRecvError::Disconnected) => self.cam_res_busy = false,
            }
        }

        if self.settings.recorder.zoom < 0.99 {
            self.settings.recorder.zoom = 1.0;
        }

        if Instant::now().duration_since(self.last_tick) > Duration::from_millis(750) {
            self.last_tick = Instant::now();
            if let Some(mut child) = self.preview_audio.take() {
                match child.try_wait() {
                    Ok(Some(_)) => {}
                    _ => self.preview_audio = Some(child),
                }
            }
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        if self.hotkey_capture.is_some() {
            self.capture_hotkey(ctx);
            // Escape tuşu capture_hotkey içinde yakalama durumunu kapatır.
            // Bu durumda unwrap kullanmak uygulamayı panikle kapatıyordu.
            let Some(action) = self.hotkey_capture else {
                return;
            };
            let mut close = false;
            let mut clear = false;
            egui::Window::new("Kısayol Ata")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(
                        RichText::new(format!("« {} »\niçin bir tuşa basın:", action.label()))
                            .size(14.0),
                    );
                    ui.add_space(6.0);
                    let shown = if self.hotkey_captured.is_empty() {
                        "..."
                    } else {
                        self.hotkey_captured.as_str()
                    };
                    ui.label(
                        RichText::new(shown)
                            .monospace()
                            .size(18.0)
                            .strong()
                            .color(theme::accent2()),
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.add(primary_button("\u{F0062}  Uygula")).clicked()
                            && !self.hotkey_captured.is_empty()
                        {
                            let cand = self.hotkey_captured.clone();
                            if let Some(other) = self.shortcut_conflict(action, &cand) {
                                // aynı kısayol iki işleve atanamaz: ikincisi sessizce çalışmaz
                                self.error(format!(
                                    "“{cand}” kısayolu zaten “{other}” işlevine atanmış. Farklı bir tuş seçin veya önce onu temizleyin."
                                ));
                            } else {
                                self.set_shortcut(action, cand);
                                close = true;
                            }
                        }
                        if ui.add(danger_button("\u{F0064}  Temizle")).clicked() {
                            clear = true;
                        }
                        if ui.add(secondary_button("İptal")).clicked() {
                            close = true;
                        }
                    });
                });
            if clear {
                self.set_shortcut(action, "—".into());
                close = true;
            }
            if close {
                self.hotkey_capture = None;
                self.hotkey_captured.clear();
            }
        }
    }
}

fn egui_key_name(key: egui::Key) -> Option<String> {
    use egui::Key as K;
    let s = match key {
        K::F1 => "f1",
        K::F2 => "f2",
        K::F3 => "f3",
        K::F4 => "f4",
        K::F5 => "f5",
        K::F6 => "f6",
        K::F7 => "f7",
        K::F8 => "f8",
        K::F9 => "f9",
        K::F10 => "f10",
        K::F11 => "f11",
        K::F12 => "f12",
        K::F13 => "f13",
        K::F14 => "f14",
        K::F15 => "f15",
        K::F16 => "f16",
        K::F17 => "f17",
        K::F18 => "f18",
        K::F19 => "f19",
        K::F20 => "f20",
        K::A => "a",
        K::B => "b",
        K::C => "c",
        K::D => "d",
        K::E => "e",
        K::F => "f",
        K::G => "g",
        K::H => "h",
        K::I => "i",
        K::J => "j",
        K::K => "k",
        K::L => "l",
        K::M => "m",
        K::N => "n",
        K::O => "o",
        K::P => "p",
        K::Q => "q",
        K::R => "r",
        K::S => "s",
        K::T => "t",
        K::U => "u",
        K::V => "v",
        K::W => "w",
        K::X => "x",
        K::Y => "y",
        K::Z => "z",
        K::Num0 => "0",
        K::Num1 => "1",
        K::Num2 => "2",
        K::Num3 => "3",
        K::Num4 => "4",
        K::Num5 => "5",
        K::Num6 => "6",
        K::Num7 => "7",
        K::Num8 => "8",
        K::Num9 => "9",
        K::Space => "space",
        K::Enter => "enter",
        K::Tab => "tab",
        K::Backspace => "backspace",
        K::Delete => "delete",
        K::Home => "home",
        K::End => "end",
        K::PageUp => "pageup",
        K::PageDown => "pagedown",
        K::Insert => "insert",
        K::ArrowUp => "up",
        K::ArrowDown => "down",
        K::ArrowLeft => "left",
        K::ArrowRight => "right",
        K::Minus => "-",
        K::Plus | K::Equals => "=",
        K::Comma => ",",
        K::Period => ".",
        K::Slash => "/",
        K::Backslash => "\\",
        K::Semicolon => ";",
        K::Quote => "'",
        K::OpenBracket => "[",
        K::CloseBracket => "]",
        K::Backtick => "`",
        _ => return None,
    };
    Some(s.to_string())
}

impl eframe::App for App {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.dl_shutdown();
    }

    /// Saydam çizim penceresinin arkasının görünmesi için tamamen şeffaf temizleme.
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        theme::set_dark(self.settings.dark);
        theme::apply(ctx);

        self.process_engine();
        self.tl_housekeeping(ctx);
        self.poll_hotkeys(ctx);
        self.update_webcam(ctx);
        self.tick(ctx);

        // timeline dışa aktarma durumunu izle
        if self.timeline.exporting {
            let st = self
                .timeline
                .status
                .lock()
                .map(|s| s.clone())
                .unwrap_or_default();
            if !st.starts_with('\u{F0067}') && !st.is_empty() {
                self.timeline.exporting = false;
                ctx.request_repaint();
            }
        }

        self.update_main_collapse(ctx);
        let collapsed = self.main_hidden.is_some();

        if !collapsed {
            self.main_toolbar(ctx);
        }
        egui::SidePanel::left("sidebar")
            .exact_width(222.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::card())
                    .inner_margin(egui::Margin::symmetric(8, 6)),
            )
            .show_animated(ctx, !collapsed, |ui| self.sidebar(ui, ctx));

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme::bg())
                    .inner_margin(egui::Margin::symmetric(4, 4)),
            )
            .show(ctx, |ui| {
                if collapsed {
                    return;
                }
                match self.nav {
                    Nav::Record => self.ui_record(ui),
                    Nav::Edit => self.ui_edit(ui),
                    Nav::Timeline => self.ui_timeline(ui, ctx),
                    Nav::Audio => self.ui_audio(ui),
                    Nav::Download => self.ui_download(ui, ctx),
                    Nav::Pdf => pdf_view::ui(&mut self.pdf, ui),
                    Nav::Settings => self.ui_settings(ui),
                    Nav::Ai => self.ui_ai(ui),
                    Nav::Help => self.ui_help(ui),
                }
            });

        if self.draw_mode {
            self.draw_overlay_viewport(ctx);
        } else {
            #[cfg(windows)]
            overlay::destroy_display();
        }
        if self.tool_open || collapsed {
            self.tools_viewport(ctx);
        }
        if self.show_webcam_window
            && self.engine.is_active()
            && self.settings.recorder.webcam_on
            && self.show_cam_preview
        {
            self.webcam_viewport(ctx);
        }
        if self.region_select.is_some() {
            self.region_viewport(ctx);
        }
        if self.win_picker.is_some() {
            self.window_picker_dialog(ctx);
        }

        self.img_effects_window(ctx);
        self.timeline_dialogs(ctx);
        self.tl_unsaved_dialogs(ctx);
        self.poll_downloader(ctx);
        self.show_notice(ctx);
        self.dialogs(ctx);
    }
}

/// Kaydedilmemiş timeline değişikliği varken bekleyen eylem.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TlPending {
    OpenProject,
    NewProject,
    Close,
}

// yeniden kullanılan tipler
pub type SharedStatus = Arc<Mutex<String>>;
