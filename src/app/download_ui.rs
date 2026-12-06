//! "Video İndir" sayfası: bağlantıdan indirme, kalite seçimi ve Timeline'a ekleme.
use super::*;
use crate::downloader::{self, Cancel, Event, Quality, VideoInfo};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DlTask {
    Check,
    Info,
    Download,
    Tool,
}

pub struct DownloadState {
    pub url: String,
    pub quality: Quality,
    pub out_dir: String,
    pub auto_add: bool,
    pub info: Option<VideoInfo>,
    pub status: String,
    pub percent: f32,
    pub detail: String,
    /// İndirilen dosyalar (en yeni üstte).
    pub files: Vec<String>,
    pub task: Option<DlTask>,
    cancel: Cancel,
    rx: Option<mpsc::Receiver<Event>>,
    /// (yol, sürüm)
    tool: Option<(String, String)>,
    runtime: Option<&'static str>,
    checked: bool,
    check_rx: Option<mpsc::Receiver<(Option<(String, String)>, Option<&'static str>)>>,
}

impl Default for DownloadState {
    fn default() -> Self {
        Self {
            url: String::new(),
            quality: Quality::Video(1080),
            out_dir: String::new(),
            auto_add: false,
            info: None,
            status: String::new(),
            percent: 0.0,
            detail: String::new(),
            files: Vec::new(),
            task: None,
            cancel: Cancel::default(),
            rx: None,
            tool: None,
            runtime: None,
            checked: false,
            check_rx: None,
        }
    }
}

impl App {
    /// Araçları arka planda denetler (arayüz donmasın).
    fn dl_check_tools(&mut self) {
        let (tx, rx) = mpsc::channel();
        self.dl.checked = true;
        self.dl.check_rx = Some(rx);
        self.dl.task = Some(DlTask::Check);
        std::thread::spawn(move || {
            let _ = tx.send((
                downloader::find_ytdlp(),
                downloader::js_runtime().map(|r| r.0),
            ));
        });
    }

    fn dl_begin(&mut self, task: DlTask) -> (Cancel, mpsc::Sender<Event>) {
        let (tx, rx) = mpsc::channel();
        self.dl.rx = Some(rx);
        self.dl.task = Some(task);
        self.dl.cancel = Cancel::default();
        self.dl.percent = 0.0;
        self.dl.detail.clear();
        (self.dl.cancel.clone(), tx)
    }

    /// Uygulama kapanırken süren indirmeyi durdurur.
    pub fn dl_shutdown(&mut self) {
        if self.dl.rx.is_some() {
            self.dl.cancel.cancel();
        }
    }

    /// İndirme olaylarını işler; başka sayfadayken de çalışır.
    pub fn poll_downloader(&mut self, ctx: &egui::Context) {
        if let Some(rx) = self.dl.check_rx.take() {
            match rx.try_recv() {
                Ok((tool, runtime)) => {
                    self.dl.tool = tool;
                    self.dl.runtime = runtime;
                    self.dl.task = None;
                }
                Err(mpsc::TryRecvError::Empty) => {
                    self.dl.check_rx = Some(rx);
                    ctx.request_repaint_after(Duration::from_millis(150));
                }
                Err(mpsc::TryRecvError::Disconnected) => self.dl.task = None,
            }
        }
        let Some(rx) = self.dl.rx.take() else {
            return;
        };
        let mut finished = false;
        let mut recheck = false;
        loop {
            match rx.try_recv() {
                Ok(Event::Progress {
                    percent,
                    speed,
                    eta,
                }) => {
                    self.dl.percent = percent;
                    self.dl.detail = format!("{speed}  •  kalan {eta}");
                    self.dl.status = "\u{F0067} İndiriliyor...".into();
                }
                Ok(Event::Stage(s)) => {
                    self.dl.status = format!("\u{F0067} {s}");
                    self.dl.detail.clear();
                }
                Ok(Event::Info(r)) => {
                    finished = true;
                    match r {
                        Ok(info) => {
                            // Seçili kalite kaynakta yoksa en yakın alt kaliteye geç.
                            if let Quality::Video(h) = self.dl.quality {
                                let max = info.heights.first().copied().unwrap_or(0);
                                if max > 0 && h > max {
                                    self.dl.quality = Quality::Video(0);
                                }
                            }
                            self.dl.info = Some(info);
                            self.dl.status = "\u{F0062} Video bilgisi alındı.".into();
                        }
                        Err(e) => self.dl.status = format!("\u{F0064} {e}"),
                    }
                }
                Ok(Event::Done(r)) => {
                    finished = true;
                    match r {
                        Ok(path) => {
                            self.dl.percent = 100.0;
                            self.dl.detail.clear();
                            self.dl.status =
                                format!("\u{F0062} İndirildi: {}", util::basename(&path));
                            self.dl.files.retain(|f| f != &path);
                            self.dl.files.insert(0, path.clone());
                            if self.dl.auto_add {
                                self.dl_add_to_timeline(&path, ctx);
                            }
                        }
                        Err(e) => self.dl.status = format!("\u{F0064} {e}"),
                    }
                }
                Ok(Event::Tool(r)) => {
                    finished = true;
                    recheck = true;
                    self.dl.status = match r {
                        Ok(m) => format!("\u{F0062} {m}"),
                        Err(e) => format!("\u{F0064} {e}"),
                    };
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    finished = true;
                    break;
                }
            }
        }
        if finished {
            self.dl.task = None;
            if recheck {
                self.dl_check_tools();
            }
        } else {
            self.dl.rx = Some(rx);
        }
        ctx.request_repaint_after(Duration::from_millis(150));
    }

    /// Videoyu ana video kanalının, sesi ses kanalının sonuna ekler.
    pub fn dl_add_to_timeline(&mut self, path: &str, ctx: &egui::Context) {
        if !Path::new(path).is_file() || util::duration(path) <= 0.05 {
            self.error(format!("Dosya timeline'a eklenemedi:\n{path}"));
            return;
        }
        if let Err(e) = self.timeline.add_to_library(path) {
            self.error(e);
            return;
        }
        let audio = self
            .timeline
            .library
            .iter()
            .any(|m| m.path == path && m.kind == crate::timeline::MediaKind::Audio);
        if audio {
            let start = self
                .timeline
                .audios
                .iter()
                .map(|a| a.start_time + a.clip_duration())
                .fold(0.0, f64::max);
            let uid = self.timeline.add_audio(path.to_string());
            if let Some(a) = self.timeline.audios.iter_mut().find(|a| a.uid == uid) {
                a.start_time = start;
            }
        } else {
            self.timeline.add_clip(path.to_string());
            self.timeline.regenerate_thumbs(ctx);
        }
        self.dl.status = format!("\u{F0062} Timeline'a eklendi: {}", util::basename(path));
    }

    pub fn ui_download(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if !self.dl.checked {
            self.dl_check_tools();
        }
        if self.dl.out_dir.is_empty() {
            self.dl.out_dir = Path::new(&self.settings.recorder.output_dir)
                .join("Indirilenler")
                .to_string_lossy()
                .to_string();
        }
        if self.dl.task.is_some() {
            ctx.request_repaint_after(Duration::from_millis(150));
        }

        h1(ui, "\u{F0071}  Video İndir");
        muted(
            ui,
            "YouTube ve benzeri sitelerden video/ses indirin, Timeline'a ekleyin. Yalnızca indirme hakkınız olan içerikleri indirin.",
        );
        ui.add_space(6.0);

        let busy = self.dl.task.is_some();
        egui::ScrollArea::vertical()
            .id_salt("dl_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                self.dl_tool_card(ui, busy);
                ui.add_space(6.0);
                self.dl_form_card(ui, busy);
                ui.add_space(6.0);
                self.dl_files_card(ui, ctx);
            });
    }

    fn dl_tool_card(&mut self, ui: &mut egui::Ui, busy: bool) {
        let mut install = false;
        let mut update = false;
        let mut recheck = false;
        card(ui, |ui| {
            h2(ui, "İndirme aracı");
            match &self.dl.tool {
                Some((_, v)) => muted(ui, format!("yt-dlp hazır (sürüm {v}).")),
                None if self.dl.task == Some(DlTask::Check) => muted(ui, "Denetleniyor..."),
                None => {
                    ui.label(
                        RichText::new("yt-dlp bulunamadı. İndirme için gereklidir.")
                            .color(theme::yellow()),
                    );
                }
            }
            match self.dl.runtime {
                Some(r) => muted(ui, format!("JavaScript çalıştırıcısı: {r}")),
                None if self.dl.task != Some(DlTask::Check) => {
                    ui.label(
                        RichText::new(
                            "YouTube için Deno gerekli; yoksa bazı kaliteler gelmeyebilir veya indirme başarısız olur.\nKomut satırında: winget install DenoLand.Deno (ardından uygulamayı yeniden açın)",
                        )
                        .size(11.5)
                        .color(theme::yellow()),
                    );
                }
                None => {}
            }
            ui.horizontal_wrapped(|ui| {
                if self.dl.tool.is_none() {
                    install = ui
                        .add_enabled(!busy, primary_button("\u{F0071} yt-dlp'yi kur"))
                        .clicked();
                } else {
                    update = ui
                        .add_enabled(!busy, secondary_button("yt-dlp'yi güncelle"))
                        .on_hover_text("İndirme hata verirse önce güncelleyin.")
                        .clicked();
                }
                recheck = ui
                    .add_enabled(!busy, secondary_button("Yeniden denetle"))
                    .clicked();
            });
        });
        if install {
            let (cancel, tx) = self.dl_begin(DlTask::Tool);
            self.dl.status = "\u{F0067} yt-dlp indiriliyor...".into();
            downloader::install_ytdlp(cancel, tx);
        }
        if update {
            if let Some((program, _)) = self.dl.tool.clone() {
                let (cancel, tx) = self.dl_begin(DlTask::Tool);
                self.dl.status = "\u{F0067} Güncelleniyor...".into();
                downloader::update_ytdlp(program, cancel, tx);
            }
        }
        if recheck {
            self.dl_check_tools();
        }
    }

    fn dl_form_card(&mut self, ui: &mut egui::Ui, busy: bool) {
        let mut get_info = false;
        let mut start = false;
        let mut stop = false;
        card(ui, |ui| {
            h2(ui, "Bağlantı ve kalite");
            let resp = ui.add_enabled(
                !busy,
                egui::TextEdit::singleline(&mut self.dl.url)
                    .hint_text("https://www.youtube.com/watch?v=...")
                    .desired_width(f32::INFINITY),
            );
            if resp.changed() {
                self.dl.info = None;
            }
            if let Some(info) = &self.dl.info {
                ui.label(RichText::new(&info.title).strong());
                let list = info
                    .heights
                    .iter()
                    .map(|h| format!("{h}p"))
                    .collect::<Vec<_>>()
                    .join(", ");
                muted(
                    ui,
                    format!(
                        "Süre: {}   Mevcut kaliteler: {}",
                        util::human_time(info.duration),
                        if list.is_empty() { "belirtilmemiş" } else { list.as_str() }
                    ),
                );
            }
            // Bilgi alındıysa yalnız kaynakta bulunabilecek kaliteler listelenir.
            let max = self
                .dl
                .info
                .as_ref()
                .and_then(|i| i.heights.first().copied())
                .unwrap_or(u32::MAX);
            ui.horizontal(|ui| {
                ui.label("Kalite:");
                ui.add_enabled_ui(!busy, |ui| {
                    egui::ComboBox::from_id_salt("dl_quality")
                        .selected_text(self.dl.quality.label())
                        .width(220.0)
                        .show_ui(ui, |ui| {
                            let video = downloader::HEIGHTS
                                .iter()
                                .filter(|&&h| h == 0 || h <= max)
                                .map(|&h| Quality::Video(h));
                            for q in video.chain([Quality::Mp3, Quality::M4a]) {
                                ui.selectable_value(&mut self.dl.quality, q, q.label());
                            }
                        });
                });
            });
            ui.horizontal(|ui| {
                ui.label("Klasör:");
                if ui
                    .add_enabled(!busy, secondary_button("\u{F0019} Seç"))
                    .clicked()
                {
                    if let Some(dir) = rfd::FileDialog::new()
                        .set_title("İndirme Klasörü Seç")
                        .pick_folder()
                    {
                        self.dl.out_dir = dir.to_string_lossy().to_string();
                    }
                }
                muted(ui, util::shorten_tail(&self.dl.out_dir, 70));
            });
            ui.checkbox(&mut self.dl.auto_add, "İndirme bitince Timeline'a ekle");
            let ready = !busy && self.dl.tool.is_some() && !self.dl.url.trim().is_empty();
            ui.horizontal_wrapped(|ui| {
                get_info = ui
                    .add_enabled(ready, secondary_button("Bilgi Al"))
                    .clicked();
                start = ui
                    .add_enabled(ready, primary_button("\u{F0071} İndir"))
                    .clicked();
                if busy && self.dl.task != Some(DlTask::Check) {
                    stop = ui.add(danger_button("\u{F0004} İptal")).clicked();
                }
            });
            if self.dl.task == Some(DlTask::Download) {
                ui.add(egui::ProgressBar::new(self.dl.percent / 100.0).show_percentage());
                muted(ui, self.dl.detail.clone());
            }
            if !self.dl.status.is_empty() {
                ui.label(
                    RichText::new(&self.dl.status)
                        .size(12.0)
                        .color(theme::yellow()),
                );
            }
        });
        if stop {
            self.dl.cancel.cancel();
        }
        if get_info || start {
            let Some((program, _)) = self.dl.tool.clone() else {
                return;
            };
            let url = match downloader::clean_url(&self.dl.url) {
                Ok(u) => u,
                Err(e) => {
                    self.dl.status = format!("\u{F0064} {e}");
                    return;
                }
            };
            if start {
                let (cancel, tx) = self.dl_begin(DlTask::Download);
                self.dl.status = "\u{F0067} İndirme başlatılıyor...".into();
                downloader::download(
                    program,
                    url,
                    self.dl.quality,
                    self.dl.out_dir.clone(),
                    cancel,
                    tx,
                );
            } else {
                let (cancel, tx) = self.dl_begin(DlTask::Info);
                self.dl.status = "\u{F0067} Video bilgisi alınıyor...".into();
                downloader::fetch_info(program, url, cancel, tx);
            }
        }
    }

    fn dl_files_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if self.dl.files.is_empty() {
            return;
        }
        let mut add: Option<String> = None;
        let mut open_tl = false;
        let mut open_dir: Option<String> = None;
        card(ui, |ui| {
            h2(ui, "İndirilenler");
            for f in &self.dl.files {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add(primary_button("\u{F002E} Timeline'a ekle"))
                        .clicked()
                    {
                        add = Some(f.clone());
                    }
                    if ui.add(secondary_button("\u{F0019} Klasör")).clicked() {
                        open_dir = Path::new(f)
                            .parent()
                            .map(|p| p.to_string_lossy().to_string());
                    }
                    ui.label(util::shorten(&util::basename(f), 70));
                });
            }
            open_tl = ui.add(secondary_button("Timeline'ı aç")).clicked();
        });
        if let Some(p) = add {
            self.dl_add_to_timeline(&p, ctx);
        }
        if let Some(dir) = open_dir {
            std::process::Command::new("explorer").arg(dir).spawn().ok();
        }
        if open_tl {
            self.nav = Nav::Timeline;
        }
    }
}
