//! Pencere / web sayfası seçici: açık pencereleri önizlemeleriyle listeler, tarayıcı
//! pencerelerini işaretler ve sekme + adres çubuğunu kırpma ayarı sunar.
//! Geliştirici: Emrullah ALKAÇ
use super::*;
use crate::window_capture::{self, WinInfo};
use std::collections::HashMap;

/// Önizleme genişliği (piksel).
const THUMB_W: u32 = 360;

pub struct WinPicker {
    pub rx: Option<mpsc::Receiver<Vec<WinInfo>>>,
    pub items: Vec<WinInfo>,
    pub textures: HashMap<u32, egui::TextureHandle>,
    pub selected: Option<u32>,
    pub filter: String,
    pub only_browsers: bool,
    pub crop_top: u32,
}

impl WinPicker {
    fn new(selected: Option<u32>, crop_top: u32) -> Self {
        let mut p = Self {
            rx: None,
            items: Vec::new(),
            textures: HashMap::new(),
            selected,
            filter: String::new(),
            only_browsers: false,
            crop_top,
        };
        p.refresh();
        p
    }

    /// Pencere listesini arka planda yeniler (önizleme yakalamak zaman alabilir).
    fn refresh(&mut self) {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(window_capture::list_windows(THUMB_W));
        });
        self.rx = Some(rx);
    }

    fn loading(&self) -> bool {
        self.rx.is_some()
    }
}

/// Monitör ölçeğine göre tarayıcı üst çubuğu yüksekliği tahmini (piksel).
fn browser_bar_px(with_bookmarks: bool) -> u32 {
    let scale = xcap::Monitor::all()
        .ok()
        .and_then(|ms| {
            ms.iter()
                .find(|m| m.is_primary().unwrap_or(false))
                .or_else(|| ms.first())
                .and_then(|m| m.scale_factor().ok())
        })
        .unwrap_or(1.0)
        .clamp(1.0, 3.0);
    // Chrome/Edge (100%): sekme şeridi + adres çubuğu ≈ 85 px, yer imleri çubuğu ≈ 30 px.
    let base = if with_bookmarks { 115.0 } else { 85.0 };
    (base * scale).round() as u32
}

impl App {
    pub fn open_window_picker(&mut self) {
        let sel = self.settings.recorder.window.as_ref().map(|w| w.id);
        self.win_picker = Some(WinPicker::new(sel, self.settings.recorder.window_crop_top));
    }

    /// Kaydedilecek ekran dikdörtgeni: seçili pencere (kırpma dahil) ya da bölge.
    /// Pencere konumu taşınmaya karşı ~0,4 sn'de bir yenilenir.
    pub fn capture_rect(&mut self) -> Option<(i32, i32, u32, u32)> {
        let r = &self.settings.recorder;
        if let Some(t) = r.window.clone() {
            let crop = r.window_crop_top;
            let fresh = matches!(self.win_rect_cache, Some((at, _)) if at.elapsed() < Duration::from_millis(400));
            if !fresh {
                let rect = window_capture::find_window(&t)
                    .and_then(|w| window_capture::window_rect(&w));
                self.win_rect_cache = Some((Instant::now(), rect));
            }
            return self
                .win_rect_cache
                .and_then(|(_, r)| r)
                .map(|(x, y, w, h)| (x, y + crop as i32, w, h.saturating_sub(crop).max(16)));
        }
        r.region.filter(|x| x.valid()).map(|x| x.tuple())
    }

    pub fn window_picker_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut p) = self.win_picker.take() else {
            return;
        };
        // arka plandan gelen liste
        if let Some(rx) = p.rx.as_ref() {
            if let Ok(items) = rx.try_recv() {
                p.textures.clear();
                for it in &items {
                    if let Some(img) = it.thumb.as_ref() {
                        p.textures
                            .insert(it.id, tex_from_rgba(ctx, img, format!("win_thumb_{}", it.id)));
                    }
                }
                if p.selected.map(|s| !items.iter().any(|i| i.id == s)).unwrap_or(false) {
                    p.selected = None;
                }
                p.items = items;
                p.rx = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(60));
            }
        }

        let mut open = true;
        let mut choose: Option<WinInfo> = None;
        let mut cancel = false;

        // Ekrana uyarlanmış boyut: pencere hiçbir çözünürlükte/ölçekte ekrandan taşmaz.
        let screen = ctx.screen_rect();
        let win_w = (screen.width() - 32.0).clamp(320.0, 940.0);
        // başlık çubuğu + kenar boşlukları için ~48 px ayrılır
        let win_h = (screen.height() - 48.0 - 40.0).clamp(260.0, 640.0);
        let narrow = win_w < 720.0;

        egui::Window::new(
            RichText::new("\u{F003C}  Pencere / Web Sayfası Seç")
                .size(16.0)
                .strong(),
        )
        .id(egui::Id::new("window_picker"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .fixed_size([win_w, win_h])
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.set_min_size(egui::vec2(win_w, win_h));
            ui.set_max_width(win_w); // içerik hiçbir zaman pencereyi genişletemez
            if !narrow {
                muted(
                    ui,
                    "Kaydetmek istediğiniz pencereyi seçin. Web sayfası için sayfanın açık olduğu \
                     tarayıcı penceresini seçin. Pencere taşınsa veya başka pencerelerin altında \
                     kalsa bile kayıt sürer.",
                );
                ui.add_space(2.0);
            }
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("\u{F003F}").color(theme::txt2()));
                ui.add(
                    egui::TextEdit::singleline(&mut p.filter)
                        .hint_text("Başlık veya uygulama ara...")
                        .desired_width((win_w * 0.35).clamp(140.0, 280.0)),
                );
                ui.checkbox(&mut p.only_browsers, "Yalnızca tarayıcılar");
                if ui
                    .add_enabled(!p.loading(), secondary_button("\u{F006A}  Yenile"))
                    .clicked()
                {
                    p.refresh();
                }
                if p.loading() {
                    ui.spinner();
                }
            });
            ui.separator();

            let filter = p.filter.to_lowercase();
            let visible: Vec<WinInfo> = p
                .items
                .iter()
                .filter(|i| !p.only_browsers || i.browser)
                .filter(|i| {
                    filter.is_empty()
                        || i.title.to_lowercase().contains(&filter)
                        || i.app.to_lowercase().contains(&filter)
                })
                .cloned()
                .collect();

            // Gövde yüksekliği: alttaki düğme şeridi (~46 px) her zaman görünür kalır.
            const FOOTER_H: f32 = 46.0;
            let used_top = ui.cursor().top() - ui.min_rect().top();
            let body_h = (win_h - used_top - FOOTER_H).max(120.0);

            if narrow {
                // Dar ekran: liste üstte, önizleme altta (ikisi de kendi içinde kayar).
                let list_h = (body_h * 0.5).max(80.0);
                list_ui(ui, &mut p, &visible, &mut choose, list_h);
                ui.separator();
                egui::ScrollArea::vertical()
                    .id_salt("win_preview")
                    .max_height((body_h - list_h - 10.0).max(60.0))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(ui.available_width());
                            preview_ui(ui, &mut p, 140.0);
                        });
                    });
            } else {
                let list_w = (win_w * 0.46).clamp(260.0, 420.0);
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(list_w, body_h),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_width(list_w);
                            list_ui(ui, &mut p, &visible, &mut choose, body_h);
                        },
                    );
                    ui.separator();
                    let img_h = (body_h - 170.0).clamp(90.0, 260.0);
                    // Sağ sütun: sabit genişlikte, DİKEY düzen. (Yatay satırın içinde
                    // kalırsa öğeler yan yana dizilip düğmeler harf harf kırılıyordu.)
                    let right_w = ui.available_width().max(160.0);
                    ui.allocate_ui_with_layout(
                        egui::vec2(right_w, body_h),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_width(right_w);
                            egui::ScrollArea::vertical()
                                .id_salt("win_preview")
                                .max_height(body_h)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.set_width(ui.available_width());
                                        preview_ui(ui, &mut p, img_h);
                                    });
                                });
                        },
                    );
                });
            }

            ui.separator();
            ui.horizontal(|ui| {
                let sel_item = p.selected.and_then(|s| p.items.iter().find(|i| i.id == s)).cloned();
                let can = sel_item.as_ref().map(|i| !i.minimized).unwrap_or(false);
                if ui
                    .add_enabled(can, primary_button("\u{F0062}  Bu Pencereyi Kaydet"))
                    .clicked()
                {
                    choose = sel_item;
                }
                if ui.add(secondary_button("Vazgeç")).clicked() {
                    cancel = true;
                }
            });
        });

        if let Some(it) = choose {
            self.settings.recorder.window = Some(it.target());
            self.settings.recorder.window_crop_top = p.crop_top;
            self.settings.recorder.region = None; // pencere modu bölge modunun yerine geçer
            self.win_rect_cache = None;
            self.settings.save().ok();
            return; // seçici kapanır
        }
        if open && !cancel {
            self.win_picker = Some(p);
        }
    }
}

/// Pencere listesi (kendi içinde kaydırılır).
fn list_ui(
    ui: &mut egui::Ui,
    p: &mut WinPicker,
    visible: &[WinInfo],
    choose: &mut Option<WinInfo>,
    height: f32,
) {
    egui::ScrollArea::vertical()
        .id_salt("win_list")
        .max_height(height)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if visible.is_empty() && !p.loading() {
                muted(ui, "Uygun pencere bulunamadı.");
            }
            // başlık uzunluğu kullanılabilir genişliğe göre kısaltılır
            let max_chars = ((ui.available_width() - 60.0) / 7.2).clamp(16.0, 70.0) as usize;
            for it in visible {
                let sel = p.selected == Some(it.id);
                let icon = if it.browser { "\u{F0047}" } else { "\u{F0037}" };
                let mut title: String = it.title.chars().take(max_chars).collect();
                if it.title.chars().count() > max_chars {
                    title.push('…');
                }
                let sub = format!(
                    "{}  ·  {}×{}{}{}",
                    it.app.trim_end_matches(".exe"),
                    it.w,
                    it.h,
                    if it.browser { "  ·  Web" } else { "" },
                    if it.minimized { "  ·  simge durumunda" } else { "" },
                );
                let fill = if sel {
                    theme::accent().gamma_multiply(0.25)
                } else {
                    theme::card2()
                };
                let resp = egui::Frame::new()
                    .fill(fill)
                    .corner_radius(6)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let col = if it.browser { theme::accent() } else { theme::txt2() };
                            ui.label(RichText::new(icon).size(18.0).color(col));
                            ui.vertical(|ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(title).size(12.5).strong().color(theme::txt()),
                                    )
                                    .truncate(),
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(sub).size(10.5).color(theme::txt2()),
                                    )
                                    .truncate(),
                                );
                            });
                        });
                    })
                    .response
                    .interact(egui::Sense::click())
                    .on_hover_text(it.title.clone());
                if resp.clicked() {
                    p.selected = Some(it.id);
                }
                if resp.double_clicked() && !it.minimized {
                    *choose = Some(it.clone());
                }
                ui.add_space(3.0);
            }
        });
}

/// Seçili pencerenin önizlemesi ve üstten kırpma ayarı.
fn preview_ui(ui: &mut egui::Ui, p: &mut WinPicker, max_img_h: f32) {
    let Some(it) = p
        .selected
        .and_then(|s| p.items.iter().find(|i| i.id == s))
        .cloned()
    else {
        muted(ui, "Önizleme için listeden bir pencere seçin.");
        return;
    };
    ui.label(RichText::new("Önizleme").size(13.0).strong().color(theme::txt()));
    if let Some(tex) = p.textures.get(&it.id) {
        let ts = tex.size_vec2();
        let maxw = (ui.available_width() - 8.0).clamp(80.0, 460.0);
        let k = (maxw / ts.x).min(max_img_h / ts.y);
        let size = ts * k;
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        ui.painter().image(
            tex.id(),
            rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        if p.crop_top > 0 && it.h > 0 {
            let frac = (p.crop_top as f32 / it.h as f32).clamp(0.0, 0.9);
            let cut = rect.top() + rect.height() * frac;
            ui.painter().rect_filled(
                egui::Rect::from_min_max(rect.min, egui::pos2(rect.right(), cut)),
                0.0,
                Color32::from_black_alpha(170),
            );
            ui.painter().line_segment(
                [egui::pos2(rect.left(), cut), egui::pos2(rect.right(), cut)],
                egui::Stroke::new(2.0_f32, theme::accent()),
            );
        }
        ui.painter().rect_stroke(
            rect,
            2.0,
            egui::Stroke::new(1.0_f32, theme::txt2()),
            egui::StrokeKind::Outside,
        );
    } else if it.minimized {
        ui.label(
            RichText::new("\u{F0061} Pencere simge durumunda. Kayıttan önce geri yükleyin.")
                .color(theme::yellow()),
        );
    } else {
        muted(ui, "Önizleme alınamadı (kayıt yine de denenecek).");
    }
    ui.add_space(6.0);
    ui.label(
        RichText::new("\u{F008F} Üstten kırp (sekme ve adres çubuğunu gizle)")
            .size(12.0)
            .strong()
            .color(theme::txt2()),
    );
    let max_crop = (it.h / 2).max(50);
    ui.add(egui::Slider::new(&mut p.crop_top, 0..=max_crop).suffix(" px"));
    ui.horizontal_wrapped(|ui| {
        if ui.add(secondary_button("Kırpma yok")).clicked() {
            p.crop_top = 0;
        }
        if ui.add(secondary_button("Sekme + adres")).clicked() {
            p.crop_top = browser_bar_px(false).min(max_crop);
        }
        if ui.add(secondary_button("+ Yer imleri")).clicked() {
            p.crop_top = browser_bar_px(true).min(max_crop);
        }
    });
    if it.browser {
        muted(
            ui,
            "İpucu: Yalnızca sayfa içeriği için \"Sekme + adres\" seçin; ince ayarı \
             kaydırıcıyla yapın.",
        );
    }
}
