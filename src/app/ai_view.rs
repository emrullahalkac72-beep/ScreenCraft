//! "Yapay Zeka" sekmesi: prompt yaz, yapay zeka aracını seç, görsel/video üret ve
//! sonucu timeline'a, medya kütüphanesine veya "Görselden Video" listesine aktar.
//!
//! İki çalışma şekli vardır:
//! * **API**: Uygulama aracın API'sine istek gönderir, sonucu indirip `Çıktı/AI` klasörüne kaydeder.
//! * **Web**: Aracın sitesi açılır, prompt panoya kopyalanır; İndirilenler klasörüne düşen yeni
//!   görsel/video otomatik algılanır ve tek tıkla içe aktarılır (API'si olmayan araçlar için).
use super::*;
use crate::ai::{self, AiEvent, AiKind, AiMode, BodyType, GenParams, Pricing, Provider};
use crate::icons::ic;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

const STYLES: [(&str, &str); 10] = [
    (
        "Fotogerçekçi",
        "photorealistic, ultra detailed, natural lighting",
    ),
    (
        "Sinematik",
        "cinematic shot, dramatic lighting, shallow depth of field",
    ),
    ("3D render", "3D render, octane, soft global illumination"),
    (
        "Mimari",
        "architectural visualization, wide angle, golden hour",
    ),
    (
        "İllüstrasyon",
        "digital illustration, clean lines, vibrant colors",
    ),
    ("Anime", "anime style, cel shading"),
    ("Suluboya", "watercolor painting, soft edges"),
    (
        "Minimal",
        "minimalist, flat design, plenty of negative space",
    ),
    (
        "Logo / ikon",
        "simple vector logo, flat, centered, white background",
    ),
    (
        "Ürün",
        "studio product photo, softbox lighting, seamless background",
    ),
];

const SIZES: [(&str, u32, u32); 6] = [
    ("1:1", 1024, 1024),
    ("16:9", 1280, 720),
    ("9:16", 720, 1280),
    ("4:3", 1024, 768),
    ("3:4", 768, 1024),
    ("21:9", 1680, 720),
];

#[derive(Clone, Copy, PartialEq)]
enum ImportHow {
    Timeline,
    Layer,
    Library,
    Img2Vid,
}

pub struct AiResult {
    path: PathBuf,
    thumb: Option<PathBuf>,
    tex: Option<egui::TextureHandle>,
    tex_tried: bool,
    provider: String,
    prompt: String,
    video: bool,
}

struct WebWatch {
    provider: String,
    dir: PathBuf,
    since: SystemTime,
    last_check: Instant,
    found: Vec<PathBuf>,
}

struct ProviderEditor {
    p: Provider,
    headers_text: String,
    models_text: String,
    json_text: String,
    is_new: bool,
    msg: String,
}

impl ProviderEditor {
    fn new(p: Provider, is_new: bool) -> Self {
        let headers_text = p
            .headers
            .iter()
            .map(|(k, v)| format!("{k}: {v}"))
            .collect::<Vec<_>>()
            .join("\n");
        let models_text = p.models.join(", ");
        Self {
            p,
            headers_text,
            models_text,
            json_text: String::new(),
            is_new,
            msg: String::new(),
        }
    }
    fn collect(&self) -> Provider {
        let mut p = self.p.clone();
        p.headers = self
            .headers_text
            .lines()
            .filter_map(|l| l.split_once(':'))
            .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
            .filter(|(k, _)| !k.is_empty())
            .collect();
        p.models = self
            .models_text
            .split([',', '\n'])
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if p.model.trim().is_empty() {
            if let Some(m) = p.models.first() {
                p.model = m.clone();
            }
        }
        p
    }
}

pub struct AiState {
    prompt: String,
    negative: String,
    seed: String,
    filter: String,
    pricing_filter: Option<Pricing>,
    show_api: bool,
    show_web: bool,
    show_key: bool,
    rx: Option<mpsc::Receiver<AiEvent>>,
    cancel: Arc<AtomicBool>,
    status: String,
    started: Option<Instant>,
    results: Vec<AiResult>,
    watch: Option<WebWatch>,
    editor: Option<ProviderEditor>,
    curl_ok: Option<bool>,
    /// Panoya kopyalanacak metin (bir sonraki karede egui ile).
    copy: Option<String>,
}

impl Default for AiState {
    fn default() -> Self {
        Self {
            prompt: String::new(),
            negative: String::new(),
            seed: String::new(),
            filter: String::new(),
            pricing_filter: None,
            show_api: true,
            show_web: true,
            show_key: false,
            rx: None,
            cancel: Arc::new(AtomicBool::new(false)),
            status: String::new(),
            started: None,
            results: Vec::new(),
            watch: None,
            editor: None,
            curl_ok: None,
            copy: None,
        }
    }
}

fn pricing_color(p: Pricing) -> Color32 {
    match p {
        Pricing::Free => theme::green(),
        Pricing::FreeTier => theme::accent(),
        Pricing::Paid => theme::yellow(),
        Pricing::Local => theme::purple(),
    }
}

fn badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    ui.label(
        RichText::new(format!(" {text} "))
            .size(10.5)
            .strong()
            .color(Color32::WHITE)
            .background_color(color),
    );
}

fn open_path(p: &Path) {
    if cfg!(windows) {
        let _ = util::cmd("cmd")
            .arg("/C")
            .arg("start")
            .arg("")
            .arg(p)
            .spawn();
    } else {
        let _ = std::process::Command::new("xdg-open").arg(p).spawn();
    }
}

fn show_in_folder(p: &Path) {
    if cfg!(windows) {
        let _ = std::process::Command::new("explorer")
            .arg(format!("/select,{}", p.display()))
            .spawn();
    } else if let Some(dir) = p.parent() {
        let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
    }
}

impl App {
    fn ai_out_dir(&self) -> PathBuf {
        let base = if self.settings.recorder.output_dir.trim().is_empty() {
            util::default_output_dir()
        } else {
            PathBuf::from(&self.settings.recorder.output_dir)
        };
        base.join("AI")
    }

    fn ai_selected_id(&self) -> String {
        match self.settings.ai.kind {
            AiKind::Video => self.settings.ai.selected_video.clone(),
            _ => self.settings.ai.selected_image.clone(),
        }
    }

    fn ai_set_selected(&mut self, id: String) {
        match self.settings.ai.kind {
            AiKind::Video => self.settings.ai.selected_video = id,
            _ => self.settings.ai.selected_image = id,
        }
        let _ = self.settings.save();
    }

    fn ai_add_result(&mut self, path: PathBuf, thumb: Option<PathBuf>, provider: String) {
        let video = ai::is_video_path(&path.to_string_lossy());
        self.ai.results.insert(
            0,
            AiResult {
                path,
                thumb,
                tex: None,
                tex_tried: false,
                provider,
                prompt: self.ai.prompt.clone(),
                video,
            },
        );
        self.ai.results.truncate(40);
    }

    /// Arka plan olaylarını ve İndirilenler izleyicisini işler.
    fn ai_poll(&mut self, ctx: &egui::Context) {
        let mut done: Option<Result<(PathBuf, Option<PathBuf>), String>> = None;
        if let Some(rx) = &self.ai.rx {
            while let Ok(ev) = rx.try_recv() {
                match ev {
                    AiEvent::Status(s) => self.ai.status = s,
                    AiEvent::Done(r) => done = Some(r),
                }
            }
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        if let Some(r) = done {
            self.ai.rx = None;
            self.ai.started = None;
            let pname = self.ai.status.split(" — ").next().unwrap_or("").to_string();
            match r {
                Ok((path, thumb)) => {
                    self.ai.status = format!("{} Hazır: {}", ic::CHECK, path.display());
                    self.ai_add_result(path, thumb, pname);
                }
                Err(e) => {
                    self.ai.status = format!("{} Üretim tamamlanamadı.", ic::WARN);
                    if e != "İptal edildi." {
                        self.error(format!("Yapay zeka üretimi başarısız:\n\n{e}"));
                    } else {
                        self.ai.status = "İptal edildi.".into();
                    }
                }
            }
        }
        if let Some(w) = &mut self.ai.watch {
            if w.last_check.elapsed() > Duration::from_millis(1500) {
                w.last_check = Instant::now();
                let now = SystemTime::now();
                for p in ai::new_media_since(&w.dir, w.since) {
                    // indirme bitmiş olsun: son değişiklikten en az 1 sn geçmiş olmalı
                    let settled = std::fs::metadata(&p)
                        .and_then(|m| m.modified())
                        .ok()
                        .and_then(|t| now.duration_since(t).ok())
                        .map(|d| d.as_millis() > 1000)
                        .unwrap_or(false);
                    if settled && !w.found.contains(&p) {
                        w.found.insert(0, p);
                    }
                }
            }
            ctx.request_repaint_after(Duration::from_millis(1500));
        }
    }

    fn ai_start(&mut self, p: &Provider) {
        let prompt = self.ai.prompt.trim().to_string();
        if prompt.is_empty() {
            self.error("Önce bir prompt (istem) yazın.");
            return;
        }
        self.settings.ai.push_history(&prompt);
        let _ = self.settings.save();
        if p.mode == AiMode::Web {
            self.ai.copy = Some(prompt.clone());
            webbrowser::open(&p.web_url).ok();
            let dir = dirs::download_dir().unwrap_or_else(|| util::home_dir().join("Downloads"));
            self.ai.watch = Some(WebWatch {
                provider: p.name.clone(),
                dir,
                since: SystemTime::now(),
                last_check: Instant::now(),
                found: Vec::new(),
            });
            self.ai.status = format!(
                "{} {} açıldı. Prompt panoya kopyalandı — sitede yapıştırın (Ctrl+V), üretin ve indirin.",
                ic::INFO,
                p.name
            );
            return;
        }
        if self.ai.curl_ok.is_none() {
            self.ai.curl_ok = Some(ai::curl_available());
        }
        if self.ai.curl_ok == Some(false) {
            self.error("curl.exe bulunamadı. Windows 10 (1803) ve sonrasında yerleşik gelir; eski sistemlerde curl'ü kurup PATH'e ekleyin.");
            return;
        }
        let key = self.settings.ai.key_for(p);
        if p.needs_key && key.is_empty() {
            self.error(format!(
                "{} için API anahtarı gerekli.\nAnahtarı sağ paneldeki alana girin{}.",
                p.name,
                if p.key_url.is_empty() {
                    String::new()
                } else {
                    format!(" (anahtar sayfası: {})", p.key_url)
                }
            ));
            return;
        }
        let a = &self.settings.ai;
        let params = GenParams {
            prompt,
            negative: self.ai.negative.trim().to_string(),
            model: a.model_for(p),
            width: a.width.max(64),
            height: a.height.max(64),
            duration: a.duration.max(1),
            seed: self.ai.seed.clone(),
            key,
        };
        self.ai.cancel = Arc::new(AtomicBool::new(false));
        self.ai.rx = Some(ai::spawn(
            p.clone(),
            params,
            self.ai_out_dir(),
            self.ai.cancel.clone(),
        ));
        self.ai.started = Some(Instant::now());
        self.ai.status = format!("{} — başlatılıyor…", p.name);
    }

    fn ai_import(&mut self, path: &Path, how: ImportHow, ctx: &egui::Context) {
        let s = path.to_string_lossy().to_string();
        if !path.exists() {
            self.error(format!("Dosya bulunamadı:\n{s}"));
            return;
        }
        let video = ai::is_video_path(&s);
        match how {
            ImportHow::Library => {
                self.tl_library_add_paths(vec![s]);
                self.info("Medya kütüphanesine eklendi (Timeline › Kütüphane).");
            }
            ImportHow::Timeline => {
                if let Err(e) = self.timeline.add_to_library(&s) {
                    self.error(e);
                    return;
                }
                if let Some(idx) = self.timeline.library.iter().position(|m| m.path == s) {
                    self.tl_library_use(idx, ctx);
                    self.nav = Nav::Timeline;
                }
            }
            ImportHow::Layer => {
                if !video {
                    self.ai_import(path, ImportHow::Timeline, ctx);
                    return;
                }
                if let Err(e) = self.timeline.add_to_library(&s) {
                    self.error(e);
                    return;
                }
                let at = self.timeline.playhead;
                self.timeline.add_layer(s, at);
                self.timeline.regenerate_thumbs(ctx);
                self.tl_set_status(format!(
                    "{} Yapay zeka videosu üst katman olarak eklendi.",
                    ic::CHECK
                ));
                self.nav = Nav::Timeline;
            }
            ImportHow::Img2Vid => {
                if video {
                    self.error("Bu seçenek yalnızca görseller içindir.");
                    return;
                }
                let dur = self
                    .img2vid
                    .def_dur
                    .trim()
                    .parse::<f32>()
                    .unwrap_or(5.0)
                    .max(0.1);
                self.img2vid.items.push(ImageItem::new(s, dur));
                self.info("Görsel, Düzenleme › Görselden Video listesine eklendi.");
            }
        }
    }

    // ================================================================== arayüz
    pub fn ui_ai(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.ai_poll(&ctx);
        let providers = self.settings.ai.providers();
        let sel_id = self.ai_selected_id();
        let want = self.settings.ai.kind;
        let selected: Option<Provider> = providers
            .iter()
            .find(|p| p.id == sel_id && p.kind.matches(want))
            .cloned()
            .or_else(|| providers.iter().find(|p| p.kind.matches(want)).cloned());

        egui::ScrollArea::vertical()
            .id_salt("ai_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                h1(ui, &format!("{} Yapay Zeka ile Görsel / Video", ic::WAND));
                muted(
                    ui,
                    "Prompt yazın, bir yapay zeka aracı seçin ve üretin. Sonucu tek tıkla timeline'a, \
                     medya kütüphanesine veya Görselden Video listesine aktarın. API'si olmayan araçlar \
                     web üzerinden açılır, indirdiğiniz dosya otomatik algılanır.",
                );
                ui.add_space(8.0);
                ui.columns(2, |cols| {
                    self.ai_left(&mut cols[0], &providers, selected.as_ref());
                    self.ai_right(&mut cols[1], selected.as_ref(), &ctx);
                });
                ui.add_space(8.0);
                self.ai_results(ui, &ctx);
            });
        self.ai_editor_window(&ctx);
        if let Some(t) = self.ai.copy.take() {
            ctx.copy_text(t);
        }
    }

    fn ai_left(&mut self, ui: &mut egui::Ui, providers: &[Provider], selected: Option<&Provider>) {
        card(ui, |ui| {
            h2(ui, &format!("{} 1. Ne üretilecek?", ic::SPARKLE));
            ui.horizontal(|ui| {
                for k in [AiKind::Image, AiKind::Video] {
                    let icon = if k == AiKind::Image {
                        ic::IMAGE
                    } else {
                        ic::CLAPPER
                    };
                    if ui
                        .selectable_label(
                            self.settings.ai.kind == k,
                            format!("{icon} {}", k.label()),
                        )
                        .clicked()
                    {
                        self.settings.ai.kind = k;
                        let _ = self.settings.save();
                    }
                }
            });
            ui.add_space(4.0);
            ui.label("Prompt (ne görmek istediğinizi anlatın):");
            ui.add(
                egui::TextEdit::multiline(&mut self.ai.prompt)
                    .hint_text("Ör: Gün batımında deniz kenarında modern beyaz bir villa, geniş cam cephe, havuz")
                    .desired_rows(5)
                    .desired_width(f32::INFINITY),
            );
            ui.horizontal_wrapped(|ui| {
                muted(ui, "Stil ekle:");
                for (name, text) in STYLES {
                    if ui.small_button(name).on_hover_text(text).clicked() {
                        if !self.ai.prompt.trim().is_empty() {
                            self.ai.prompt.push_str(", ");
                        }
                        self.ai.prompt.push_str(text);
                    }
                }
            });
            ui.horizontal(|ui| {
                if !self.settings.ai.history.is_empty() {
                    let mut pick: Option<String> = None;
                    egui::ComboBox::from_id_salt("ai_hist")
                        .selected_text(format!("{} Geçmiş", ic::CLOCK))
                        .width(120.0)
                        .show_ui(ui, |ui| {
                            for h in &self.settings.ai.history {
                                let short: String = h.chars().take(70).collect();
                                if ui.selectable_label(false, short).on_hover_text(h).clicked() {
                                    pick = Some(h.clone());
                                }
                            }
                        });
                    if let Some(h) = pick {
                        self.ai.prompt = h;
                    }
                }
                if ui.small_button(format!("{} Temizle", ic::ERASER)).clicked() {
                    self.ai.prompt.clear();
                }
            });
            ui.add_space(4.0);
            ui.label("Negatif prompt (istenmeyenler, destekleyen araçlarda):");
            ui.add(
                egui::TextEdit::singleline(&mut self.ai.negative)
                    .hint_text("bulanık, yazı, filigran, bozuk eller")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(6.0);
            let mut changed = false;
            ui.horizontal_wrapped(|ui| {
                ui.label("Boyut:");
                for (name, w, h) in SIZES {
                    let on = self.settings.ai.width == w && self.settings.ai.height == h;
                    if ui.selectable_label(on, name).clicked() {
                        self.settings.ai.width = w;
                        self.settings.ai.height = h;
                        changed = true;
                    }
                }
            });
            ui.horizontal(|ui| {
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut self.settings.ai.width)
                            .range(64..=4096)
                            .suffix(" px"),
                    )
                    .changed();
                ui.label("×");
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut self.settings.ai.height)
                            .range(64..=4096)
                            .suffix(" px"),
                    )
                    .changed();
                let (a, b) = ai::aspect_of(self.settings.ai.width, self.settings.ai.height);
                muted(ui, format!("oran {a}:{b}"));
            });
            if self.settings.ai.kind == AiKind::Video {
                ui.horizontal(|ui| {
                    ui.label("Süre:");
                    changed |= ui
                        .add(
                            egui::Slider::new(&mut self.settings.ai.duration, 2..=20).suffix(" sn"),
                        )
                        .changed();
                });
            }
            ui.horizontal(|ui| {
                ui.label("Tohum (seed):");
                ui.add(
                    egui::TextEdit::singleline(&mut self.ai.seed)
                        .hint_text("boş = rastgele")
                        .desired_width(110.0),
                );
            });
            if changed {
                let _ = self.settings.save();
            }
        });

        ui.add_space(8.0);
        card(ui, |ui| {
            h2(ui, &format!("{} 2. Yapay zeka aracı", ic::CUBE));
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.ai.filter)
                        .hint_text(format!("{} Ara (ör. gemini, flux, kling)", ic::SEARCH))
                        .desired_width(170.0),
                );
                let label = self
                    .ai
                    .pricing_filter
                    .map(|p| p.label())
                    .unwrap_or("Tüm fiyatlar");
                egui::ComboBox::from_id_salt("ai_price")
                    .selected_text(label)
                    .width(120.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.ai.pricing_filter, None, "Tüm fiyatlar");
                        for p in Pricing::ALL {
                            ui.selectable_value(&mut self.ai.pricing_filter, Some(p), p.label());
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.ai.show_api, "Uygulama içinden (API)");
                ui.checkbox(&mut self.ai.show_web, "Web sitesinde");
            });
            ui.add_space(4.0);
            let want = self.settings.ai.kind;
            let f = self.ai.filter.trim().to_lowercase();
            let sel_id = selected.map(|p| p.id.clone()).unwrap_or_default();
            let mut pick: Option<String> = None;
            egui::ScrollArea::vertical()
                .id_salt("ai_prov_list")
                .max_height(330.0)
                .show(ui, |ui| {
                    for mode in [AiMode::Api, AiMode::Web] {
                        if (mode == AiMode::Api && !self.ai.show_api)
                            || (mode == AiMode::Web && !self.ai.show_web)
                        {
                            continue;
                        }
                        let list: Vec<&Provider> = providers
                            .iter()
                            .filter(|p| p.mode == mode && p.kind.matches(want))
                            .filter(|p| {
                                self.ai
                                    .pricing_filter
                                    .map(|x| x == p.pricing)
                                    .unwrap_or(true)
                            })
                            .filter(|p| {
                                f.is_empty()
                                    || p.name.to_lowercase().contains(&f)
                                    || p.vendor.to_lowercase().contains(&f)
                                    || p.models.iter().any(|m| m.to_lowercase().contains(&f))
                            })
                            .collect();
                        if list.is_empty() {
                            continue;
                        }
                        ui.label(
                            RichText::new(if mode == AiMode::Api {
                                format!("{} Uygulama içinden üretilenler", ic::BOLT)
                            } else {
                                format!("{} Web sitesinde üretilip içe aktarılanlar", ic::BROADCAST)
                            })
                            .strong()
                            .color(theme::txt2()),
                        );
                        for p in list {
                            ui.horizontal(|ui| {
                                let txt = RichText::new(format!("{}  ·  {}", p.name, p.vendor))
                                    .color(theme::txt());
                                if ui.selectable_label(p.id == sel_id, txt).clicked() {
                                    pick = Some(p.id.clone());
                                }
                                badge(ui, p.pricing.label(), pricing_color(p.pricing));
                                if !p.builtin {
                                    badge(ui, "Özel", theme::purple());
                                }
                            });
                        }
                        ui.add_space(4.0);
                    }
                });
            if let Some(id) = pick {
                self.ai_set_selected(id);
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add(secondary_button(&format!("{} Yeni araç ekle", ic::PLUS)))
                    .clicked()
                {
                    let p = Provider {
                        id: format!("custom_{}", util::stamp()),
                        name: "Yeni yapay zeka aracı".into(),
                        kind: self.settings.ai.kind,
                        headers: vec![
                            ("Authorization".into(), "Bearer {key}".into()),
                            ("Content-Type".into(), "application/json".into()),
                        ],
                        body: r#"{"model":"{model}","prompt":"{prompt}"}"#.into(),
                        ..Default::default()
                    };
                    self.ai.editor = Some(ProviderEditor::new(p, true));
                }
                if let Some(p) = selected {
                    if ui
                        .add(secondary_button(&format!(
                            "{} Seçiliyi düzenle",
                            ic::PENCIL
                        )))
                        .clicked()
                    {
                        self.ai.editor = Some(ProviderEditor::new(p.clone(), false));
                    }
                }
                if ui
                    .add(secondary_button(&format!("{} Dışa aktar", ic::EXPORT)))
                    .on_hover_text(
                        "Eklediğiniz ve düzenlediğiniz araçları JSON dosyasına kaydeder.",
                    )
                    .clicked()
                {
                    self.ai_export_providers();
                }
                if ui
                    .add(secondary_button(&format!("{} İçe aktar", ic::IMPORT)))
                    .on_hover_text("JSON dosyasından araç şablonları yükler.")
                    .clicked()
                {
                    self.ai_import_providers();
                }
            });
        });
    }

    fn ai_right(&mut self, ui: &mut egui::Ui, selected: Option<&Provider>, ctx: &egui::Context) {
        card(ui, |ui| {
            h2(ui, &format!("{} 3. Üret", ic::WAND));
            let Some(p) = selected else {
                muted(
                    ui,
                    "Bu tür için araç bulunamadı. Filtreleri temizleyin veya yeni araç ekleyin.",
                );
                return;
            };
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(&p.name)
                        .size(16.0)
                        .strong()
                        .color(theme::accent()),
                );
                badge(ui, p.pricing.label(), pricing_color(p.pricing));
                badge(
                    ui,
                    if p.mode == AiMode::Api { "API" } else { "Web" },
                    if p.mode == AiMode::Api {
                        theme::accent2()
                    } else {
                        theme::txt2()
                    },
                );
                badge(ui, p.kind.label(), theme::txt2());
            });
            muted(ui, &p.vendor);
            if !p.note.is_empty() {
                ui.label(RichText::new(&p.note).size(12.0).color(theme::txt2()));
            }
            if !p.web_url.is_empty() {
                ui.hyperlink_to(format!("{} {}", ic::BROADCAST, p.web_url), &p.web_url);
            }
            ui.add_space(6.0);

            if p.mode == AiMode::Api {
                // model
                let mut model = self.settings.ai.model_for(p);
                let before = model.clone();
                ui.horizontal(|ui| {
                    ui.label("Model:");
                    ui.add(egui::TextEdit::singleline(&mut model).desired_width(190.0));
                    if !p.models.is_empty() {
                        egui::ComboBox::from_id_salt(("ai_models", &p.id))
                            .selected_text("Seç")
                            .width(60.0)
                            .show_ui(ui, |ui| {
                                for m in &p.models {
                                    if ui.selectable_label(*m == model, m.as_str()).clicked() {
                                        model = m.clone();
                                    }
                                }
                            });
                    }
                });
                if model != before {
                    self.settings.ai.set_model(&p.id, model);
                    let _ = self.settings.save();
                }
                // anahtar
                if p.needs_key {
                    let group = p.key_group();
                    let mut key = self
                        .settings
                        .ai
                        .keys
                        .iter()
                        .find(|(g, _)| *g == group)
                        .map(|(_, k)| k.clone())
                        .unwrap_or_default();
                    let before = key.clone();
                    ui.horizontal(|ui| {
                        ui.label(format!("{} API anahtarı:", ic::TAG));
                        ui.add(
                            egui::TextEdit::singleline(&mut key)
                                .password(!self.ai.show_key)
                                .hint_text(if p.env_var.is_empty() {
                                    "anahtarı yapıştırın".to_string()
                                } else {
                                    format!("veya {} ortam değişkeni", p.env_var)
                                })
                                .desired_width(200.0),
                        );
                        if ui
                            .small_button(ic::EYE)
                            .on_hover_text("Göster / gizle")
                            .clicked()
                        {
                            self.ai.show_key = !self.ai.show_key;
                        }
                    });
                    if key != before {
                        self.settings.ai.set_key(&group, key);
                        let _ = self.settings.save();
                    }
                    ui.horizontal_wrapped(|ui| {
                        if !p.key_url.is_empty() {
                            ui.hyperlink_to(format!("{} Anahtar al", ic::ARROW_RIGHT), &p.key_url);
                        }
                        if ui
                            .checkbox(&mut self.settings.ai.remember_keys, "Anahtarları hatırla")
                            .on_hover_text(
                                "Kapalıysa anahtarlar yalnızca uygulama açıkken bellekte tutulur.",
                            )
                            .changed()
                        {
                            let _ = self.settings.save();
                        }
                        let has = !self.settings.ai.key_for(p).is_empty();
                        if has {
                            ui.label(
                                RichText::new(format!("{} hazır", ic::CHECK)).color(theme::green()),
                            );
                        }
                    });
                }
            } else {
                muted(
                    ui,
                    "Nasıl çalışır: “Siteyi aç” deyince prompt panoya kopyalanır ve site açılır. \
                     Sitede yapıştırıp üretin, sonucu indirin; İndirilenler klasörüne düşen dosya \
                     aşağıda belirir ve tek tıkla içe aktarılır.",
                );
            }

            ui.add_space(8.0);
            let busy = self.ai.rx.is_some();
            ui.horizontal(|ui| {
                let label = if p.mode == AiMode::Api {
                    format!("{} {} Üret", ic::SPARKLE, self.settings.ai.kind.label())
                } else {
                    format!("{} Prompt'u kopyala ve siteyi aç", ic::BROADCAST)
                };
                if ui.add_enabled(!busy, primary_button(&label)).clicked() {
                    let p = p.clone();
                    self.ai_start(&p);
                }
                if busy
                    && ui
                        .add(danger_button(&format!("{} İptal", ic::STOP)))
                        .clicked()
                {
                    self.ai.cancel.store(true, Ordering::Relaxed);
                    self.ai.status = "İptal ediliyor…".into();
                }
            });
            if busy {
                ui.horizontal(|ui| {
                    ui.spinner();
                    let secs = self.ai.started.map(|t| t.elapsed().as_secs()).unwrap_or(0);
                    ui.label(format!("{}  ({} sn)", self.ai.status, secs));
                });
            } else if !self.ai.status.is_empty() {
                ui.label(
                    RichText::new(&self.ai.status)
                        .size(12.0)
                        .color(theme::txt2()),
                );
            }
        });

        // ---------------- web izleyici
        let mut stop_watch = false;
        let mut take: Vec<(PathBuf, String)> = Vec::new();
        if let Some(w) = &self.ai.watch {
            ui.add_space(8.0);
            card(ui, |ui| {
                h2(ui, &format!("{} İndirilenler izleniyor", ic::FOLDER_OPEN));
                muted(
                    ui,
                    format!(
                        "{} için yeni dosyalar bekleniyor: {}",
                        w.provider,
                        w.dir.display()
                    ),
                );
                if w.found.is_empty() {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Henüz yeni görsel/video yok…");
                    });
                }
                for f in &w.found {
                    ui.horizontal(|ui| {
                        let name = f
                            .file_name()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_default();
                        ui.label(format!("{} {name}", ic::CHECK));
                        if ui.small_button("Sonuçlara al").clicked() {
                            take.push((f.clone(), w.provider.clone()));
                        }
                    });
                }
                ui.horizontal(|ui| {
                    if !w.found.is_empty() && ui.small_button("Hepsini sonuçlara al").clicked() {
                        for f in &w.found {
                            take.push((f.clone(), w.provider.clone()));
                        }
                    }
                    if ui
                        .small_button(format!("{} İzlemeyi durdur", ic::STOP))
                        .clicked()
                    {
                        stop_watch = true;
                    }
                });
            });
        }
        for (f, prov) in take {
            if let Some(w) = &mut self.ai.watch {
                w.found.retain(|x| *x != f);
            }
            if !self.ai.results.iter().any(|r| r.path == f) {
                let thumb = if ai::is_video_path(&f.to_string_lossy()) {
                    ai::video_thumb(&f)
                } else {
                    None
                };
                self.ai_add_result(f, thumb, prov);
            }
        }
        if stop_watch {
            self.ai.watch = None;
        }

        ui.add_space(8.0);
        card(ui, |ui| {
            h2(ui, &format!("{} Hazır dosyayı içe aktar", ic::IMPORT));
            muted(
                ui,
                "Başka bir yerde ürettiğiniz görsel/videoyu da sonuç listesine ekleyebilirsiniz.",
            );
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add(secondary_button(&format!("{} Dosya seç…", ic::FOLDER)))
                    .clicked()
                {
                    if let Some(files) = rfd::FileDialog::new()
                        .add_filter(
                            "Görsel ve video",
                            &[
                                "png", "jpg", "jpeg", "webp", "gif", "bmp", "mp4", "webm", "mov",
                                "mkv",
                            ],
                        )
                        .pick_files()
                    {
                        for f in files {
                            let thumb = if ai::is_video_path(&f.to_string_lossy()) {
                                ai::video_thumb(&f)
                            } else {
                                None
                            };
                            self.ai_add_result(f, thumb, "Dosya".into());
                        }
                    }
                }
                if ui
                    .add(secondary_button(&format!(
                        "{} AI klasörünü aç",
                        ic::FOLDER_OPEN
                    )))
                    .clicked()
                {
                    let d = self.ai_out_dir();
                    let _ = std::fs::create_dir_all(&d);
                    open_path(&d);
                }
            });
            let _ = ctx;
        });
    }

    fn ai_results(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        card(ui, |ui| {
            h2(ui, &format!("{} 4. Sonuçlar ve içe aktarma", ic::LAYERS));
            if self.ai.results.is_empty() {
                muted(ui, "Üretilen görsel ve videolar burada listelenir.");
                return;
            }
            // küçük resimleri yükle
            for (i, r) in self.ai.results.iter_mut().enumerate() {
                if r.tex.is_none() && !r.tex_tried {
                    r.tex_tried = true;
                    let src = if r.video {
                        r.thumb.clone()
                    } else {
                        Some(r.path.clone())
                    };
                    if let Some(src) = src {
                        r.tex = load_tex(ctx, &src, format!("ai_res_{i}_{}", src.display()));
                    }
                }
            }
            let mut action: Option<(usize, Option<ImportHow>)> = None;
            let mut remove: Option<usize> = None;
            for (i, r) in self.ai.results.iter().enumerate() {
                ui.separator();
                ui.horizontal(|ui| {
                    let box_size = egui::vec2(170.0, 110.0);
                    if let Some(t) = &r.tex {
                        let ts = t.size_vec2();
                        let sc = (box_size.x / ts.x).min(box_size.y / ts.y);
                        ui.add(egui::Image::new((t.id(), ts * sc)));
                    } else {
                        let (rect, _) = ui.allocate_exact_size(box_size, egui::Sense::hover());
                        ui.painter().rect_filled(rect, 6.0, theme::card2());
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            if r.video { ic::CLAPPER } else { ic::IMAGE },
                            egui::FontId::proportional(30.0),
                            theme::txt2(),
                        );
                    }
                    ui.vertical(|ui| {
                        let name = r.path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                        ui.label(RichText::new(name).strong().color(theme::txt()));
                        let short: String = r.prompt.chars().take(110).collect();
                        muted(ui, format!("{} · {}", r.provider, if short.is_empty() { "—".into() } else { short }));
                        ui.horizontal_wrapped(|ui| {
                            if ui.add(primary_button(&format!("{} Timeline'a ekle", ic::TRACKS))).clicked() {
                                action = Some((i, Some(ImportHow::Timeline)));
                            }
                            if r.video {
                                if ui
                                    .add(secondary_button(&format!("{} Üst katman", ic::LAYERS)))
                                    .on_hover_text("Oynatma çubuğunun olduğu yere üst video katmanı olarak ekler.")
                                    .clicked()
                                {
                                    action = Some((i, Some(ImportHow::Layer)));
                                }
                            } else if ui
                                .add(secondary_button(&format!("{} Görselden Video", ic::CLAPPER)))
                                .on_hover_text("Düzenleme › Görselden Video listesine ekler.")
                                .clicked()
                            {
                                action = Some((i, Some(ImportHow::Img2Vid)));
                            }
                            if ui.add(secondary_button(&format!("{} Kütüphane", ic::FOLDER))).clicked() {
                                action = Some((i, Some(ImportHow::Library)));
                            }
                            if ui.small_button(format!("{} Aç", ic::PLAY)).clicked() {
                                open_path(&r.path);
                            }
                            if ui.small_button(format!("{} Klasörde göster", ic::FOLDER_OPEN)).clicked() {
                                show_in_folder(&r.path);
                            }
                            if ui.small_button(format!("{} Prompt'u kullan", ic::REFRESH)).clicked() {
                                action = Some((i, None));
                            }
                            if ui.small_button(ic::CROSS).on_hover_text("Listeden kaldır (dosya silinmez)").clicked() {
                                remove = Some(i);
                            }
                        });
                    });
                });
            }
            if let Some((i, how)) = action {
                let path = self.ai.results[i].path.clone();
                match how {
                    Some(h) => self.ai_import(&path, h, ctx),
                    None => self.ai.prompt = self.ai.results[i].prompt.clone(),
                }
            }
            if let Some(i) = remove {
                self.ai.results.remove(i);
            }
        });
    }

    // ================================================================== araç düzenleyici
    fn ai_editor_window(&mut self, ctx: &egui::Context) {
        let Some(mut ed) = self.ai.editor.take() else {
            return;
        };
        let mut open = true;
        let mut save = false;
        let mut delete = false;
        let mut duplicate = false;
        egui::Window::new(format!("{} Yapay zeka aracı şablonu", ic::GEAR))
            .open(&mut open)
            .resizable(true)
            .default_size([620.0, 640.0])
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().id_salt("ai_ed_scroll").show(ui, |ui| {
                    let p = &mut ed.p;
                    egui::Grid::new("ai_ed_grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                        ui.label("Ad:");
                        ui.add(egui::TextEdit::singleline(&mut p.name).desired_width(380.0));
                        ui.end_row();
                        ui.label("Firma:");
                        ui.add(egui::TextEdit::singleline(&mut p.vendor).desired_width(380.0));
                        ui.end_row();
                        ui.label("Tür:");
                        ui.horizontal(|ui| {
                            for k in [AiKind::Image, AiKind::Video, AiKind::Both] {
                                ui.selectable_value(&mut p.kind, k, k.label());
                            }
                        });
                        ui.end_row();
                        ui.label("Çalışma:");
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut p.mode, AiMode::Api, "API (uygulama içinden)");
                            ui.selectable_value(&mut p.mode, AiMode::Web, "Web sitesi");
                        });
                        ui.end_row();
                        ui.label("Fiyat:");
                        ui.horizontal(|ui| {
                            for pr in Pricing::ALL {
                                ui.selectable_value(&mut p.pricing, pr, pr.label());
                            }
                        });
                        ui.end_row();
                        ui.label("Web adresi:");
                        ui.add(egui::TextEdit::singleline(&mut p.web_url).desired_width(380.0));
                        ui.end_row();
                        ui.label("Not:");
                        ui.add(egui::TextEdit::multiline(&mut p.note).desired_rows(2).desired_width(380.0));
                        ui.end_row();
                    });
                    if p.mode == AiMode::Api {
                        ui.separator();
                        ui.label(RichText::new("İstek").strong());
                        egui::Grid::new("ai_ed_grid2").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                            ui.label("Anahtar gerekli:");
                            ui.checkbox(&mut p.needs_key, "");
                            ui.end_row();
                            ui.label("Anahtar grubu:");
                            ui.add(egui::TextEdit::singleline(&mut p.key_id).hint_text("ör. openai (aynı anahtarı paylaşanlar)").desired_width(380.0));
                            ui.end_row();
                            ui.label("Ortam değişkeni:");
                            ui.add(egui::TextEdit::singleline(&mut p.env_var).hint_text("ör. OPENAI_API_KEY").desired_width(380.0));
                            ui.end_row();
                            ui.label("Anahtar sayfası:");
                            ui.add(egui::TextEdit::singleline(&mut p.key_url).desired_width(380.0));
                            ui.end_row();
                            ui.label("Varsayılan model:");
                            ui.add(egui::TextEdit::singleline(&mut p.model).desired_width(380.0));
                            ui.end_row();
                            ui.label("Model listesi:");
                            ui.add(egui::TextEdit::singleline(&mut ed.models_text).hint_text("virgülle ayırın").desired_width(380.0));
                            ui.end_row();
                            ui.label("Yöntem:");
                            ui.horizontal(|ui| {
                                for m in ["POST", "GET", "PUT"] {
                                    if ui.selectable_label(p.method.eq_ignore_ascii_case(m), m).clicked() {
                                        p.method = m.into();
                                    }
                                }
                            });
                            ui.end_row();
                            ui.label("Adres (URL):");
                            ui.add(egui::TextEdit::singleline(&mut p.url).code_editor().desired_width(380.0));
                            ui.end_row();
                            ui.label("Başlıklar:");
                            ui.add(egui::TextEdit::multiline(&mut ed.headers_text).code_editor().desired_rows(3).hint_text("Ad: değer (her satıra bir tane)").desired_width(380.0));
                            ui.end_row();
                            ui.label("Gövde türü:");
                            ui.horizontal(|ui| {
                                ui.selectable_value(&mut p.body_type, BodyType::Json, "JSON");
                                ui.selectable_value(&mut p.body_type, BodyType::Multipart, "Form (multipart)");
                                ui.selectable_value(&mut p.body_type, BodyType::None, "Yok");
                            });
                            ui.end_row();
                            ui.label("Gövde:");
                            ui.add(egui::TextEdit::multiline(&mut p.body).code_editor().desired_rows(4).desired_width(380.0));
                            ui.end_row();
                        });
                        ui.separator();
                        ui.label(RichText::new("Yanıt ve sonuç").strong());
                        egui::Grid::new("ai_ed_grid3").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                            ui.label("Sonuç yolu:");
                            ui.add(egui::TextEdit::singleline(&mut p.result_path).hint_text("boş = otomatik bul (ör. data.0.url)").desired_width(380.0));
                            ui.end_row();
                            ui.label("İş kimliği yolu:");
                            ui.add(egui::TextEdit::singleline(&mut p.job_id_path).hint_text("eşzamansız işler için (ör. id)").desired_width(380.0));
                            ui.end_row();
                            ui.label("Yoklama adresi yolu:");
                            ui.add(egui::TextEdit::singleline(&mut p.poll_url_path).hint_text("yanıtta hazır adres (ör. urls.get)").desired_width(380.0));
                            ui.end_row();
                            ui.label("Yoklama adresi:");
                            ui.add(egui::TextEdit::singleline(&mut p.poll_url).code_editor().hint_text("https://…/{id} veya {poll}").desired_width(380.0));
                            ui.end_row();
                            ui.label("Durum yolu:");
                            ui.add(egui::TextEdit::singleline(&mut p.status_path).hint_text("ör. status").desired_width(380.0));
                            ui.end_row();
                            ui.label("Tamamlandı değerleri:");
                            ui.add(egui::TextEdit::singleline(&mut p.done_values).desired_width(380.0));
                            ui.end_row();
                            ui.label("Hata değerleri:");
                            ui.add(egui::TextEdit::singleline(&mut p.fail_values).desired_width(380.0));
                            ui.end_row();
                            ui.label("Sonuç adresi yolu:");
                            ui.add(egui::TextEdit::singleline(&mut p.result_url_path).hint_text("iş bitince alınacak adres (ör. response_url)").desired_width(380.0));
                            ui.end_row();
                            ui.label("Sonuç adresi:");
                            ui.add(egui::TextEdit::singleline(&mut p.result_url).code_editor().desired_width(380.0));
                            ui.end_row();
                            ui.label("İndirmede kimlik:");
                            ui.checkbox(&mut p.download_auth, "Dosya indirilirken başlıkları da gönder");
                            ui.end_row();
                            ui.label("Zaman aşımı:");
                            ui.add(egui::DragValue::new(&mut p.timeout_min).range(1..=120).suffix(" dk"));
                            ui.end_row();
                        });
                        ui.add_space(4.0);
                        muted(
                            ui,
                            "Değişkenler: {prompt} {negative} {model} {width} {height} {size} {wxh_colon} \
                             {aspect} {aspect_x} {orient} {duration} {seed} {key} {id} {poll} {$json.yolu}",
                        );
                    }
                    ui.separator();
                    ui.collapsing("JSON olarak paylaş / yükle", |ui| {
                        ui.horizontal(|ui| {
                            if ui.small_button("Şablonu panoya kopyala").clicked() {
                                let txt = serde_json::to_string_pretty(&ed.collect()).unwrap_or_default();
                                ui.ctx().copy_text(txt);
                                ed.msg = "Panoya kopyalandı.".into();
                            }
                            if ui.small_button("Aşağıdaki JSON'u yükle").clicked() {
                                match serde_json::from_str::<Provider>(&ed.json_text) {
                                    Ok(mut np) => {
                                        np.id = ed.p.id.clone();
                                        ed = ProviderEditor::new(np, ed.is_new);
                                        ed.msg = "JSON yüklendi; kaydetmeyi unutmayın.".into();
                                    }
                                    Err(e) => ed.msg = format!("JSON okunamadı: {e}"),
                                }
                            }
                        });
                        ui.add(egui::TextEdit::multiline(&mut ed.json_text).code_editor().desired_rows(5).desired_width(f32::INFINITY));
                    });
                    if !ed.msg.is_empty() {
                        ui.label(RichText::new(&ed.msg).color(theme::accent()));
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.add(primary_button(&format!("{} Kaydet", ic::SAVE))).clicked() {
                            save = true;
                        }
                        if !ed.is_new && ui.add(secondary_button(&format!("{} Kopyasını oluştur", ic::PLUS))).clicked() {
                            duplicate = true;
                        }
                        let builtin = ai::builtin_providers().iter().any(|b| b.id == ed.p.id);
                        if !ed.is_new {
                            let label = if builtin { format!("{} Varsayılana döndür", ic::RESET) } else { format!("{} Sil", ic::TRASH) };
                            if ui.add(danger_button(&label)).clicked() {
                                delete = true;
                            }
                        }
                    });
                });
            });
        if save {
            let mut p = ed.collect();
            if p.name.trim().is_empty() {
                p.name = "Adsız araç".into();
            }
            let id = p.id.clone();
            self.settings.ai.upsert(p);
            if ed.p.kind.matches(self.settings.ai.kind) {
                self.ai_set_selected(id);
            }
            let _ = self.settings.save();
            self.info("Yapay zeka aracı kaydedildi.");
            return;
        }
        if delete {
            let id = ed.p.id.clone();
            self.settings.ai.remove(&id);
            let _ = self.settings.save();
            return;
        }
        if duplicate {
            let mut p = ed.collect();
            p.id = format!("custom_{}", util::stamp());
            p.name = format!("{} (kopya)", p.name);
            p.builtin = false;
            self.ai.editor = Some(ProviderEditor::new(p, true));
            return;
        }
        if open {
            self.ai.editor = Some(ed);
        }
    }

    fn ai_export_providers(&mut self) {
        let mut list: Vec<Provider> = self.settings.ai.custom.clone();
        list.extend(self.settings.ai.overrides.iter().cloned());
        if list.is_empty() {
            self.info("Dışa aktarılacak özel veya düzenlenmiş araç yok.");
            return;
        }
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("JSON", &["json"])
            .set_file_name("yapay_zeka_araclari.json")
            .save_file()
        {
            let txt = serde_json::to_string_pretty(&list).unwrap_or_default();
            match std::fs::write(&path, txt) {
                Ok(_) => self.info(format!("{} araç dışa aktarıldı.", list.len())),
                Err(e) => self.error(format!("Kaydedilemedi: {e}")),
            }
        }
    }

    fn ai_import_providers(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("JSON", &["json"])
            .pick_file()
        else {
            return;
        };
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                self.error(format!("Dosya okunamadı: {e}"));
                return;
            }
        };
        let list: Vec<Provider> = match serde_json::from_str::<Vec<Provider>>(&text) {
            Ok(l) => l,
            Err(_) => match serde_json::from_str::<Provider>(&text) {
                Ok(p) => vec![p],
                Err(e) => {
                    self.error(format!("Geçerli bir araç şablonu değil: {e}"));
                    return;
                }
            },
        };
        let n = list.len();
        for mut p in list {
            if p.id.trim().is_empty() {
                p.id = format!("custom_{}_{}", util::stamp(), p.name.len());
            }
            self.settings.ai.upsert(p);
        }
        let _ = self.settings.save();
        self.info(format!("{n} araç içe aktarıldı."));
    }
}
