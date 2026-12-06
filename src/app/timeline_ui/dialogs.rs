//! Timeline pencereleri: geçiş seçici, metin/şekil editörü, klip efektleri,
//! dışa aktarma ayarları.
use super::*;
use crate::app::color_panel::{self, color_panel_ui};
use crate::app::edit::edit_effects_ui;
use crate::timeline::{Asset, AssetKind, ClipEffects, TextOverlay, Transition, TRANSITIONS};

impl App {
    pub fn timeline_dialogs(&mut self, ctx: &egui::Context) {
        self.transition_dialog(ctx);
        self.text_overlay_dialog(ctx);
        self.asset_dialog(ctx);
        self.clip_effects_window(ctx);
        self.proxy_window(ctx);
        self.export_dialog(ctx);
    }

    // ------------------------------------------------------------ geçiş seçici
    fn transition_dialog(&mut self, ctx: &egui::Context) {
        let Some((a, b)) = self.timeline.transition_pair else {
            return;
        };
        let name_a = self
            .timeline
            .clips
            .iter()
            .find(|c| c.uid == a)
            .map(|c| util::shorten(&c.name, 24))
            .unwrap_or_else(|| "—".into());
        let name_b = self
            .timeline
            .clips
            .iter()
            .find(|c| c.uid == b)
            .map(|c| util::shorten(&c.name, 24))
            .unwrap_or_else(|| "—".into());

        let mut open = true;
        let mut close = false;
        let mut sel = self.timeline.transition_sel.min(TRANSITIONS.len() - 1);
        let mut dur = self.timeline.transition_dur.clamp(0.1, 2.0);
        let mut apply = false;
        let mut reset = false;

        egui::Window::new("\u{F0026} Geçiş Efekti Seç")
            .collapsible(false)
            .resizable(true)
            .default_width(530.0)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(format!("{name_a}  →  {name_b}"))
                        .size(13.0)
                        .strong()
                        .color(theme::txt()),
                );
                ui.separator();
                egui::ScrollArea::vertical()
                    .id_salt("trans_list")
                    .max_height(430.0)
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("Bir geçiş seçin")
                                .size(11.0)
                                .color(theme::txt2()),
                        );
                        let palette = [
                            Color32::from_rgb(37, 99, 235),
                            Color32::from_rgb(14, 165, 233),
                            Color32::from_rgb(8, 145, 178),
                            Color32::from_rgb(13, 148, 136),
                            Color32::from_rgb(22, 163, 74),
                            Color32::from_rgb(101, 163, 13),
                            Color32::from_rgb(202, 138, 4),
                            Color32::from_rgb(234, 88, 12),
                            Color32::from_rgb(220, 38, 38),
                            Color32::from_rgb(225, 29, 72),
                            Color32::from_rgb(219, 39, 119),
                            Color32::from_rgb(192, 38, 211),
                            Color32::from_rgb(147, 51, 234),
                            Color32::from_rgb(124, 58, 237),
                            Color32::from_rgb(79, 70, 229),
                            Color32::from_rgb(67, 56, 202),
                        ];
                        let columns = 3;
                        for row_start in (0..TRANSITIONS.len()).step_by(columns) {
                            ui.horizontal_top(|ui| {
                                for i in row_start..(row_start + columns).min(TRANSITIONS.len()) {
                                    let (name, _fx, desc, em) = TRANSITIONS[i];
                                    let selected = sel == i;
                                    let accent = palette[i % palette.len()];
                                    let fill = if selected {
                                        accent.gamma_multiply(0.34)
                                    } else {
                                        accent.gamma_multiply(0.12)
                                    };
                                    egui::Frame::new()
                                        .fill(fill)
                                        .stroke(egui::Stroke::new(
                                            if selected { 2.0_f32 } else { 1.0 },
                                            if selected {
                                                accent
                                            } else {
                                                accent.gamma_multiply(0.65)
                                            },
                                        ))
                                        .corner_radius(egui::CornerRadius::same(9))
                                        .inner_margin(egui::Margin::symmetric(5, 7))
                                        .show(ui, |ui| {
                                            ui.set_min_width(145.0);
                                            ui.set_max_width(180.0);
                                            ui.set_min_height(74.0);
                                            ui.vertical_centered(|ui| {
                                                let icon = ui.add_sized(
                                                    egui::vec2(ui.available_width(), 31.0),
                                                    egui::Button::new(RichText::new(em).size(25.0))
                                                        .fill(Color32::TRANSPARENT)
                                                        .stroke(egui::Stroke::NONE),
                                                );
                                                let title = ui.add_sized(
                                                    egui::vec2(ui.available_width(), 20.0),
                                                    egui::SelectableLabel::new(
                                                        selected,
                                                        RichText::new(name)
                                                            .size(12.5)
                                                            .strong()
                                                            .color(if selected {
                                                                accent
                                                            } else {
                                                                theme::txt()
                                                            }),
                                                    ),
                                                );
                                                ui.label(
                                                    RichText::new(desc)
                                                        .size(9.0)
                                                        .color(theme::txt2()),
                                                );
                                                if icon.clicked() || title.clicked() {
                                                    sel = i;
                                                }
                                            });
                                        });
                                }
                            });
                            ui.add_space(5.0);
                        }
                    });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(RichText::new("\u{F0069} Geçiş Süresi:").size(12.0).strong());
                    ui.add(
                        egui::Slider::new(&mut dur, 0.1..=2.0)
                            .fixed_decimals(1)
                            .suffix(" sn"),
                    );
                });
                ui.horizontal_wrapped(|ui| {
                    for (label, v) in [
                        ("Hızlı 0.3s", 0.3f32),
                        ("Normal 0.5s", 0.5),
                        ("Yavaş 1.0s", 1.0),
                        ("Sinematik 1.5s", 1.5),
                    ] {
                        if ui.add(secondary_button(label)).clicked() {
                            dur = v;
                        }
                    }
                });
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.add(primary_button("\u{F0062} Uygula")).clicked() {
                        apply = true;
                    }
                    if ui.add(secondary_button("\u{F0029} Sıfırla (Cut)")).clicked() {
                        reset = true;
                    }
                    if ui.add(danger_button("\u{F0064} İptal")).clicked() {
                        close = true;
                    }
                });
            });

        if close {
            open = false;
        }
        self.timeline.transition_sel = sel;
        self.timeline.transition_dur = dur;

        if apply {
            let effect = TRANSITIONS[sel].1.to_string();
            self.timeline.set_transition(
                a,
                b,
                Transition {
                    effect,
                    duration: (dur as f64 * 10.0).round() / 10.0,
                },
            );
            self.timeline.transition_pair = None;
            self.tl_set_status("\u{F0062} Geçiş efekti uygulandı.");
        } else if reset {
            self.timeline.set_transition(a, b, Transition::cut());
            self.timeline.transition_pair = None;
        } else if !open {
            self.timeline.transition_pair = None;
        }
    }

    // ------------------------------------------------------------ metin editörü
    fn text_overlay_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut ed) = self.timeline.text_editor.take() else {
            return;
        };
        let mut open = true;
        let mut close = false;
        let mut apply = false;
        let title = match (ed.editing.is_some(), ed.ov.subtitle) {
            (true, true) => "\u{F002A} Alt Yazıyı Düzenle",
            (true, false) => "\u{F002A} Metin Katmanını Düzenle",
            (false, true) => "\u{F0024} Alt Yazı Ekle",
            (false, false) => "\u{F0022} Metin Katmanı Ekle",
        };

        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .default_width(440.0)
            .open(&mut open)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(560.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        let ov = &mut ed.ov;
                        ui.label("Metin (birden çok satır yazabilirsiniz):");
                        ui.add(
                            egui::TextEdit::multiline(&mut ov.text)
                                .desired_rows(3)
                                .desired_width(f32::INFINITY),
                        );

                        // canlı küçük önizleme
                        let w = ui.available_width().min(400.0);
                        let (rect, _) = ui.allocate_exact_size(
                            egui::vec2(w, w * 9.0 / 16.0),
                            egui::Sense::hover(),
                        );
                        let painter = ui.painter_at(rect);
                        painter.rect_filled(rect, 4.0, Color32::from_rgb(52, 70, 92));
                        let looping = ov.anim().animated() || ov.highlight_mode > 0;
                        let tm = if looping {
                            let total = (ov.end_time - ov.start_time).max(0.1);
                            ui.ctx().request_repaint();
                            Some(ui.ctx().input(|i| i.time) % (total + 0.8))
                        } else {
                            None
                        };
                        draw_text_overlay(&painter, rect, ov, tm);
                        painter.rect_stroke(
                            rect,
                            4.0,
                            egui::Stroke::new(1.0_f32, theme::border()),
                            egui::StrokeKind::Inside,
                        );
                        ui.add_space(2.0);

                        let mut force: Option<bool> = None;
                        ui.horizontal(|ui| {
                            if ui.small_button("\u{F0074} Tümünü aç").clicked() {
                                force = Some(true);
                            }
                            if ui.small_button("\u{F0075} Tümünü kapat").clicked() {
                                force = Some(false);
                            }
                        });

                        group(ui, "\u{F0049}  Hazır Stiller", false, force, |ui| {
                            ui.horizontal(|ui| {
                                if ui.small_button("Normal").clicked() {
                                    let keep = (ov.text.clone(), ov.start_time, ov.end_time);
                                    *ov = TextOverlay::new(0);
                                    ov.text = keep.0;
                                    ov.start_time = keep.1;
                                    ov.end_time = keep.2;
                                }
                                if ui.small_button("\u{F0024} Alt yazı").clicked() {
                                    ov.apply_subtitle_style();
                                }
                                if ui.small_button("\u{F0056} Başlık").clicked() {
                                    ov.apply_title_style();
                                }
                            });
                        });

                        group(ui, "\u{F0023}  Yazı Tipi ve Renk", true, force, |ui| {
                            ui.horizontal(|ui| {
                                ui.label("Yazı tipi:");
                                egui::ComboBox::from_id_salt("txt_font")
                                    .selected_text(ov.font.clone())
                                    .show_ui(ui, |ui| {
                                        for f in util::FONT_FAMILIES {
                                            ui.selectable_value(&mut ov.font, f.to_string(), f);
                                        }
                                    });
                                ui.checkbox(&mut ov.bold, "Kalın");
                                ui.checkbox(&mut ov.italic, "İtalik");
                            });
                            ui.horizontal(|ui| {
                                ui.label("Boyut:");
                                ui.add(egui::Slider::new(&mut ov.size, 12..=220));
                            });
                            ui.horizontal(|ui| {
                                ui.label("Hizalama:");
                                ui.selectable_value(
                                    &mut ov.align,
                                    crate::textfx::ALIGN_LEFT,
                                    "\u{F0076} Sol",
                                );
                                ui.selectable_value(
                                    &mut ov.align,
                                    crate::textfx::ALIGN_CENTER,
                                    "\u{F0077} Orta",
                                );
                                ui.selectable_value(
                                    &mut ov.align,
                                    crate::textfx::ALIGN_RIGHT,
                                    "\u{F0078} Sağ",
                                );
                            });
                            ui.horizontal(|ui| {
                                ui.label("Yazı rengi:");
                                hex_color_button(ui, &mut ov.color);
                                for c in [
                                    "#ffffff", "#ffff00", "#ff5555", "#55ff55", "#55aaff",
                                    "#ff8800",
                                ] {
                                    if ui
                                        .add(egui::Button::new("  ").fill(preview_color(c)))
                                        .clicked()
                                    {
                                        ov.color = c.into();
                                    }
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.label("Opaklık:");
                                ui.add(
                                    egui::Slider::new(&mut ov.opacity, 0.1..=1.0)
                                        .fixed_decimals(2),
                                );
                            });
                        });

                        group(ui, "\u{F0032}  Kenarlık ve Gölge", false, force, |ui| {
                            ui.horizontal(|ui| {
                                ui.label("Kenarlık:");
                                ui.add(egui::Slider::new(&mut ov.outline_w, 0..=12).text("px"));
                                if ov.outline_w > 0 {
                                    hex_color_button(ui, &mut ov.outline_color);
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut ov.shadow, "Gölge");
                                if ov.shadow {
                                    hex_color_button(ui, &mut ov.shadow_color);
                                }
                            });
                        });

                        group(ui, "\u{F0032}  Arka Plan Kutusu", false, force, |ui| {
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut ov.bg_on, "Arka plan kutusu");
                                if ov.bg_on {
                                    hex_color_button(ui, &mut ov.bg_color);
                                }
                            });
                            if ov.bg_on {
                                ui.horizontal(|ui| {
                                    ui.label("Kutu opaklığı:");
                                    ui.add(
                                        egui::Slider::new(&mut ov.bg_opacity, 0.05..=1.0)
                                            .fixed_decimals(2),
                                    );
                                });
                            }
                        });

                        group(ui, "\u{F0042}  Animasyon ve Vurgulama", false, force, |ui| {
                            text_anim_controls(ui, ov);
                        });

                        group(ui, "\u{F002D}  Konum ve Taşma", false, force, |ui| {
                            ui.horizontal(|ui| {
                                ui.label("Konum:");
                                if ui.small_button("\u{F0079} Üst").clicked() {
                                    ov.align = crate::textfx::ALIGN_CENTER;
                                    ov.x = 960;
                                    ov.y = 60;
                                    ov.anchor_bottom = false;
                                }
                                if ui.small_button("\u{F007A} Orta").clicked() {
                                    ov.align = crate::textfx::ALIGN_CENTER;
                                    ov.x = 960;
                                    ov.y = 540 - (ov.size as i32 * 6 / 10);
                                    ov.anchor_bottom = false;
                                }
                                if ui.small_button("\u{F007B} Alt").clicked() {
                                    ov.align = crate::textfx::ALIGN_CENTER;
                                    ov.x = 960;
                                    ov.y = 1020;
                                    ov.anchor_bottom = true;
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.label("X:");
                                ui.add(egui::DragValue::new(&mut ov.x).range(0..=1920));
                                ui.label("Y:");
                                ui.add(egui::DragValue::new(&mut ov.y).range(0..=1080));
                                ui.checkbox(&mut ov.anchor_bottom, "Y = alt kenar");
                            });
                            ui.checkbox(
                                &mut ov.fit_screen,
                                "Ekran dışına taşmasın (uzun metni satırlara böl, gerekirse küçült)",
                            );
                        });

                        group(ui, "\u{F0069}  Süre ve Tür", true, force, |ui| {
                            ui.horizontal(|ui| {
                                ui.label("Başlangıç (sn):");
                                ui.add(
                                    egui::DragValue::new(&mut ov.start_time)
                                        .range(0.0..=36000.0)
                                        .speed(0.05)
                                        .fixed_decimals(2),
                                );
                                ui.label("Bitiş (sn):");
                                ui.add(
                                    egui::DragValue::new(&mut ov.end_time)
                                        .range(0.0..=36000.0)
                                        .speed(0.05)
                                        .fixed_decimals(2),
                                );
                            });
                            ui.checkbox(
                                &mut ov.subtitle,
                                "Bu bir alt yazıdır (SRT dışa aktarmaya dahil)",
                            );
                            if ov.end_time <= ov.start_time {
                                ui.label(
                                    RichText::new("\u{F0061} Bitiş zamanı başlangıçtan büyük olmalı.")
                                        .size(11.0)
                                        .color(theme::red()),
                                );
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if ui
                                .add(primary_button(if ed.editing.is_some() {
                                    "\u{F001A} Değişiklikleri Kaydet"
                                } else {
                                    "\u{F0062}  Ekle"
                                }))
                                .clicked()
                                && ed.ov.end_time > ed.ov.start_time
                                && !ed.ov.text.trim().is_empty()
                            {
                                apply = true;
                            }
                            if ui.add(secondary_button("İptal")).clicked() {
                                close = true;
                            }
                        });
                    });
            });

        if close {
            open = false;
        }
        if apply {
            let mut ov = ed.ov.clone();
            ov.uid = ed.editing.unwrap_or(0);
            ov.x = ov.x.clamp(0, timeline::REF_W as i32);
            ov.y = ov.y.clamp(0, timeline::REF_H as i32);
            ov.size = ov.size.clamp(8, 300);
            ov.start_time = ov.start_time.max(0.0);
            ov.end_time = ov.end_time.max(ov.start_time + 0.1);
            self.timeline.save_text(ov);
            self.tl_set_status("\u{F0062} Metin katmanı kaydedildi.");
            open = false;
        }
        if !open {
            self.timeline.text_editor = None;
        } else {
            self.timeline.text_editor = Some(ed);
        }
    }

    // ------------------------------------------------------------ şekil / görsel editörü
    fn asset_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut ed) = self.timeline.asset_editor.take() else {
            return;
        };
        let mut open = true;
        let mut apply = false;
        let title = if ed.editing.is_some() {
            "\u{F002A} Varlık Düzenle"
        } else {
            "\u{F0025} Varlık Ekle"
        };

        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .default_width(560.0)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Tür:").size(12.0).color(theme::txt2()));
                    ui.selectable_value(&mut ed.kind, AssetKind::Rect, "\u{F0032} Dikdörtgen");
                    ui.selectable_value(&mut ed.kind, AssetKind::Circle, "\u{F0033} Daire");
                    ui.selectable_value(&mut ed.kind, AssetKind::Line, "\u{F0034} Çizgi");
                    ui.selectable_value(&mut ed.kind, AssetKind::Image, "\u{F0031} Görsel");
                });

                if ed.kind == AssetKind::Image {
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut ed.path)
                                .hint_text("Görsel yolu...")
                                .desired_width(ui.available_width() - 110.0),
                        );
                        if ui.add(secondary_button("\u{F0019} Görsel Seç")).clicked() {
                            if let Some(p) = rfd::FileDialog::new()
                                .set_title("Görsel Seç")
                                .add_filter("Görseller", &["png", "jpg", "jpeg", "bmp", "webp"])
                                .pick_file()
                            {
                                ed.path = p.to_string_lossy().to_string();
                            }
                        }
                    });
                }

                ui.separator();
                ui.label(
                    RichText::new(format!(
                        "Referans çözünürlük: {}×{} piksel",
                        timeline::REF_W,
                        timeline::REF_H
                    ))
                    .size(10.5)
                    .color(theme::txt2()),
                );
                egui::Grid::new("asset_grid")
                    .num_columns(4)
                    .spacing([8.0, 6.0])
                    .show(ui, |ui| {
                        ui.label("X (sol):");
                        ui.add(
                            egui::DragValue::new(&mut ed.x)
                                .range(0..=timeline::REF_W as i32)
                                .speed(2.0),
                        );
                        ui.label("Y (üst):");
                        ui.add(
                            egui::DragValue::new(&mut ed.y)
                                .range(0..=timeline::REF_H as i32)
                                .speed(2.0),
                        );
                        ui.end_row();
                        ui.label("Genişlik:");
                        ui.add(
                            egui::DragValue::new(&mut ed.w)
                                .range(1..=timeline::REF_W as i32)
                                .speed(2.0),
                        );
                        ui.label("Yükseklik:");
                        ui.add(
                            egui::DragValue::new(&mut ed.h)
                                .range(1..=timeline::REF_H as i32)
                                .speed(2.0),
                        );
                        ui.end_row();
                    });

                ui.horizontal(|ui| {
                    ui.label("Başlangıç:");
                    ui.add(
                        egui::DragValue::new(&mut ed.start)
                            .range(0.0..=36000.0)
                            .speed(0.05)
                            .fixed_decimals(2),
                    );
                    ui.label("sn    Bitiş:");
                    ui.add(
                        egui::DragValue::new(&mut ed.end)
                            .range(0.0..=36000.0)
                            .speed(0.05)
                            .fixed_decimals(2),
                    );
                    ui.label("sn");
                });

                ui.horizontal(|ui| {
                    if ed.kind != AssetKind::Image {
                        ui.label("Renk:");
                        let mut col = preview_color(&ed.color);
                        if ui.color_edit_button_srgba(&mut col).changed() {
                            ed.color = util::rgb_hex(col.r(), col.g(), col.b());
                        }
                        ui.label("Kalınlık:");
                        ui.add(egui::DragValue::new(&mut ed.thickness).range(1..=40));
                        ui.label("px");
                    } else {
                        ui.label("Opaklık:");
                        ui.add(egui::Slider::new(&mut ed.opacity, 0.0..=1.0).fixed_decimals(2));
                    }
                });

                // Mini önizleme
                ui.separator();
                ui.label(
                    RichText::new("Önizleme  (1:5)")
                        .size(11.0)
                        .color(theme::txt2()),
                );
                let pw = ui.available_width().min(384.0);
                let ph = pw * 9.0 / 16.0;
                let (rect, _) = ui.allocate_exact_size(egui::vec2(pw, ph), egui::Sense::hover());
                let p = ui.painter_at(rect);
                p.rect_filled(rect, 4.0, Color32::from_rgb(0x1a, 0x1a, 0x2e));
                for i in 1..3 {
                    p.line_segment(
                        [
                            egui::pos2(rect.left() + pw * i as f32 / 3.0, rect.top()),
                            egui::pos2(rect.left() + pw * i as f32 / 3.0, rect.bottom()),
                        ],
                        egui::Stroke::new(1.0_f32, Color32::from_rgb(0x22, 0x22, 0x33)),
                    );
                    p.line_segment(
                        [
                            egui::pos2(rect.left(), rect.top() + ph * i as f32 / 3.0),
                            egui::pos2(rect.right(), rect.top() + ph * i as f32 / 3.0),
                        ],
                        egui::Stroke::new(1.0_f32, Color32::from_rgb(0x22, 0x22, 0x33)),
                    );
                }
                let sx = pw / timeline::REF_W as f32;
                let sy = ph / timeline::REF_H as f32;
                let x = rect.left() + ed.x.max(0) as f32 * sx;
                let y = rect.top() + ed.y.max(0) as f32 * sy;
                let w = (ed.w.max(1) as f32 * sx).max(2.0);
                let h = (ed.h.max(1) as f32 * sy).max(2.0);
                let col = preview_color(&ed.color);
                match ed.kind {
                    AssetKind::Rect => {
                        p.rect_stroke(
                            egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(w, h)),
                            0.0,
                            egui::Stroke::new(1.5_f32, col),
                            egui::StrokeKind::Inside,
                        );
                    }
                    AssetKind::Circle => {
                        p.circle_stroke(
                            egui::pos2(x + w * 0.5, y + h * 0.5),
                            w.min(h) * 0.5,
                            egui::Stroke::new(1.5_f32, col),
                        );
                    }
                    AssetKind::Line => {
                        p.line_segment(
                            [egui::pos2(x, y), egui::pos2(x + w, y + 2.0)],
                            egui::Stroke::new((ed.thickness as f32).max(1.0), col),
                        );
                    }
                    AssetKind::Image => {
                        p.rect_stroke(
                            egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(w, h)),
                            0.0,
                            egui::Stroke::new(1.0_f32, col),
                            egui::StrokeKind::Inside,
                        );
                        p.text(
                            egui::pos2(x + w * 0.5, y + h * 0.5),
                            egui::Align2::CENTER_CENTER,
                            "IMG",
                            egui::FontId::proportional((h * 0.25).clamp(8.0, 22.0)),
                            col,
                        );
                    }
                }

                if ed.end <= ed.start {
                    ui.label(
                        RichText::new("\u{F0061} Bitiş > Başlangıç olmalı.")
                            .size(11.0)
                            .color(theme::red()),
                    );
                }
                if ed.kind == AssetKind::Image && ed.path.trim().is_empty() {
                    ui.label(
                        RichText::new("\u{F0061} Görsel seçilmedi.")
                            .size(11.0)
                            .color(theme::red()),
                    );
                }
                if !ed.error.is_empty() {
                    ui.label(RichText::new(&ed.error).size(11.0).color(theme::red()));
                }
                ui.add_space(4.0);
                if ui
                    .add(primary_button(if ed.editing.is_some() {
                        "\u{F001A}  Güncelle"
                    } else {
                        "\u{F001A}  Timeline'a Ekle"
                    }))
                    .clicked()
                {
                    if ed.end > ed.start
                        && !(ed.kind == AssetKind::Image && ed.path.trim().is_empty())
                    {
                        apply = true;
                    } else if ed.end <= ed.start {
                        ed.error = "Bitiş zamanı başlangıçtan büyük olmalı.".into();
                    } else {
                        ed.error = "Lütfen bir görsel dosyası seçin.".into();
                    }
                }
            });

        if apply {
            let asset = Asset {
                uid: ed.editing.unwrap_or(0),
                kind: ed.kind,
                path: ed.path.clone(),
                x_px: ed.x.clamp(0, timeline::REF_W as i32),
                y_px: ed.y.clamp(0, timeline::REF_H as i32),
                w_px: ed.w.clamp(1, timeline::REF_W as i32),
                h_px: ed.h.clamp(1, timeline::REF_H as i32),
                start_time: ed.start.max(0.0) as f64,
                end_time: ed.end.max(ed.start + 0.1) as f64,
                color: ed.color.clone(),
                thickness: ed.thickness.max(1),
                opacity: ed.opacity.clamp(0.0, 1.0),
                row: 0,
                motion: Default::default(),
            };
            self.timeline.save_asset(asset);
            self.tl_set_status("\u{F0062} Şekil / görsel kaydedildi.");
            self.tl_asset_tex.clear();
            open = false;
        }
        if !open {
            self.timeline.asset_editor = None;
        } else {
            self.timeline.asset_editor = Some(ed);
        }
    }

    // ------------------------------------------------------------ klip efekt penceresi
    fn clip_effects_window(&mut self, ctx: &egui::Context) {
        if !self.timeline.effects_open {
            return;
        }
        let Some(uid) = self.timeline.effects_uid else {
            self.timeline.effects_open = false;
            return;
        };
        let Some(clip) = self.timeline.clip_any(uid) else {
            self.timeline.effects_open = false;
            self.timeline.effects_uid = None;
            return;
        };
        let mut eff = clip.effects.clone();
        let path = clip.path.clone();
        let mid = clip.trim_start + clip.clip_duration() * 0.5;
        let mut open = true;
        let mut changed = false;
        let mut mode = self.tl_fx_mode;
        let mut compare = self.tl_fx_compare;
        let hist = self.tl_hist.clone();

        egui::Window::new(if mode == 1 {
            "\u{F004B} Renk Düzenleme"
        } else {
            "\u{F0043} Efekt ve Filtre Ayarları"
        })
        .id(egui::Id::new("clip_effects_window"))
        .collapsible(false)
        .resizable(true)
        .default_width(860.0)
        .default_height(580.0)
        .open(&mut open)
        .show(ctx, |ui| {
            ui.columns(2, |cols| {
                cols[0].horizontal(|ui| {
                    ui.selectable_value(&mut mode, 0u8, "\u{F0043} Efekt & Filtre");
                    ui.selectable_value(&mut mode, 1u8, "\u{F004B} Renk Düzenleme");
                });
                cols[0].separator();
                egui::ScrollArea::vertical()
                    .id_salt("clip_effects_scroll")
                    .max_height(490.0)
                    .show(&mut cols[0], |ui| {
                        if mode == 1 {
                            changed = color_panel_ui(ui, &mut eff, hist.as_ref());
                        } else {
                            changed = edit_effects_ui(ui, &mut eff);
                        }
                        ui.add_space(6.0);
                        if ui.add(secondary_button("\u{F006A} Önizlemeyi Yenile")).clicked() {
                            self.timeline.effects_key = None;
                            self.tl_fx_dirty = Some(Instant::now() - Duration::from_secs(1));
                        }
                    });
                cols[1].vertical_centered(|ui| {
                    ui.label(
                        RichText::new("\u{F0031} Canlı Önizleme")
                            .size(13.0)
                            .strong()
                            .color(theme::txt()),
                    );
                    ui.checkbox(&mut compare, "\u{F002C} Orijinali göster (önce / sonra)");
                    ui.add_space(4.0);
                    if let Some(tex) = self.timeline.effects_tex.clone() {
                        let avail = ui.available_size();
                        let s = tex.size_vec2();
                        let sc = (avail.x / s.x).min((avail.y - 10.0) / s.y).max(0.05);
                        let size = s * sc;
                        let (rect, _) = ui.allocate_exact_size(
                            egui::vec2(avail.x, size.y.max(40.0)),
                            egui::Sense::hover(),
                        );
                        let img = egui::Rect::from_center_size(
                            egui::pos2(rect.center().x, rect.top() + size.y * 0.5),
                            size,
                        );
                        ui.painter().image(
                            tex.id(),
                            img,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    } else {
                        ui.label(RichText::new("\u{F0067} Önizleme hazırlanıyor...").color(theme::txt2()));
                        ui.allocate_space(egui::vec2(ui.available_width(), 160.0));
                    }
                });
            });
        });

        if mode != self.tl_fx_mode {
            self.tl_fx_mode = mode;
        }
        if compare != self.tl_fx_compare {
            self.tl_fx_compare = compare;
            // önizleme anahtarı (hash) değişeceği için yeniden üretilir
            self.tl_fx_dirty = Some(Instant::now() - Duration::from_secs(1));
        }
        if changed {
            if let Some(c) = self.timeline.clip_any_mut(uid) {
                c.effects = eff.clone();
            }
            self.tl_fx_dirty = Some(Instant::now());
        }
        if !open {
            self.timeline.effects_open = false;
            self.timeline.effects_uid = None;
            self.timeline.effects_tex = None;
            self.timeline.effects_key = None;
            self.tl_fx_dirty = None;
            self.tl_fx_compare = false;
            return;
        }

        // Karşılaştırma açıkken efektsiz (orijinal) kare gösterilir.
        let eff_prev = if self.tl_fx_compare {
            ClipEffects::default()
        } else {
            eff.clone()
        };
        let hash = effects_hash(&eff_prev);
        let current = self.timeline.effects_key.map(|(_, h)| h);
        let ready = self
            .tl_fx_dirty
            .map(|t| t.elapsed() > Duration::from_millis(420))
            .unwrap_or(false);
        if current != Some(hash) && ready && !self.tl_fx_busy && self.tl_fx_rx.is_none() {
            let out = util::unique_temp("jpg");
            let (tx, rx) = mpsc::channel();
            self.tl_fx_rx = Some(rx);
            self.tl_fx_busy = true;
            self.timeline.effects_key = Some((uid, hash));
            let use_proxy = self.settings.proxy.enabled;
            let proxy_h = self.settings.proxy.height;
            std::thread::spawn(move || {
                let res =
                    timeline::make_preview_proxy(&path, mid, &eff_prev, &out, use_proxy, proxy_h)
                        .map(|_| out);
                // histogram (renk panelinde gösterilir) arka planda hesaplanır
                let hist = res
                    .as_ref()
                    .ok()
                    .and_then(|p| color_panel::hist_from_file(p));
                let _ = tx.send((hash, res, hist));
            });
        } else if !ready {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
    }

    // ------------------------------------------------------------ proxy penceresi
    fn proxy_window(&mut self, ctx: &egui::Context) {
        if !self.tl_proxy_open {
            return;
        }
        let mut open = true;
        let mut cfg = self.settings.proxy.clone();
        let mut enqueue_all = false;
        let mut cancel = false;
        let mut clear = false;
        let clips: Vec<(String, String)> = {
            let mut seen = std::collections::HashSet::new();
            self.timeline
                .clips
                .iter()
                .chain(self.timeline.layers.iter())
                .filter(|c| seen.insert(c.path.clone()))
                .map(|c| (c.name.clone(), c.path.clone()))
                .collect()
        };
        let (queued, current) = self.proxy.activity();
        let (cache_bytes, cache_files) = crate::proxy::cache_stats();

        egui::Window::new("\u{F0030} Proxy Video")
            .id(egui::Id::new("proxy_window"))
            .collapsible(false)
            .resizable(true)
            .default_width(460.0)
            .open(&mut open)
            .show(ctx, |ui| {
                muted(
                    ui,
                    "Proxy, ağır (4K / yüksek bit hızlı) videoların küçük ve hızlı kopyasıdır. \
                     Önizleme ve sarma hızlanır; dışa aktarma HER ZAMAN orijinal dosyalarla, \
                     tam kalitede yapılır.",
                );
                ui.add_space(4.0);
                ui.checkbox(&mut cfg.enabled, "\u{F0015} Önizlemede proxy kullan");
                ui.horizontal(|ui| {
                    ui.label("Proxy çözünürlüğü:");
                    let cur = crate::proxy::HEIGHTS
                        .iter()
                        .find(|h| h.0 == cfg.height)
                        .map(|h| h.1)
                        .unwrap_or("540p (dengeli)");
                    egui::ComboBox::from_id_salt("proxy_height")
                        .selected_text(cur)
                        .show_ui(ui, |ui| {
                            for (h, name) in crate::proxy::HEIGHTS {
                                ui.selectable_value(&mut cfg.height, h, name);
                            }
                        });
                });
                ui.checkbox(
                    &mut cfg.auto,
                    "Timeline'a eklenen klipler için otomatik üret",
                );
                ui.separator();

                ui.horizontal(|ui| {
                    if ui.add(primary_button("\u{F0003} Tümü İçin Oluştur")).clicked() {
                        enqueue_all = true;
                    }
                    if ui
                        .add_enabled(queued > 0 || current.is_some(), danger_button("\u{F0004} İptal"))
                        .clicked()
                    {
                        cancel = true;
                    }
                });
                if let Some((src, p)) = &current {
                    ui.add_space(4.0);
                    ui.add(
                        egui::ProgressBar::new(*p)
                            .text(format!(
                                "{}  %{}   (+{} kuyrukta)",
                                util::shorten(&util::basename(src), 28),
                                (p * 100.0) as u32,
                                queued
                            ))
                            .animate(true),
                    );
                }
                ui.add_space(6.0);
                if clips.is_empty() {
                    muted(ui, "Timeline'da klip yok.");
                }
                egui::ScrollArea::vertical()
                    .id_salt("proxy_clip_list")
                    .max_height(220.0)
                    .show(ui, |ui| {
                        for (name, path) in &clips {
                            let st = self.proxy.state(path, cfg.height);
                            let (txt, col) = match &st {
                                crate::proxy::ProxyState::Ready => {
                                    ("\u{F0062} hazır".to_string(), theme::green())
                                }
                                crate::proxy::ProxyState::Working(p) => {
                                    (format!("\u{F0067} %{}", (p * 100.0) as u32), theme::accent())
                                }
                                crate::proxy::ProxyState::Queued => {
                                    ("… sırada".to_string(), theme::txt2())
                                }
                                crate::proxy::ProxyState::NotNeeded => {
                                    ("gerekmiyor (zaten küçük)".to_string(), theme::txt2())
                                }
                                crate::proxy::ProxyState::Failed(e) => {
                                    (format!("\u{F0064} {}", util::shorten(e, 40)), theme::red())
                                }
                                crate::proxy::ProxyState::Missing => {
                                    ("— yok".to_string(), theme::txt2())
                                }
                            };
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(util::shorten(name, 34))
                                        .size(12.0)
                                        .color(theme::txt()),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(RichText::new(txt).size(12.0).color(col));
                                    },
                                );
                            });
                        }
                    });
                ui.separator();
                ui.horizontal(|ui| {
                    muted(
                        ui,
                        format!(
                            "Önbellek: {} dosya • {:.1} MB",
                            cache_files,
                            cache_bytes as f64 / 1_048_576.0
                        ),
                    );
                    if ui.add(secondary_button("\u{F001E} Önbelleği Temizle")).clicked() {
                        clear = true;
                    }
                });
            });

        if cfg.enabled != self.settings.proxy.enabled
            || cfg.height != self.settings.proxy.height
            || cfg.auto != self.settings.proxy.auto
        {
            self.settings.proxy = cfg.clone();
            self.settings.save().ok();
        }
        if enqueue_all {
            for (_, path) in &clips {
                self.proxy.enqueue(path, cfg.height);
            }
        }
        if cancel {
            self.proxy.cancel_all();
        }
        if clear {
            self.proxy.cancel_all();
            let n = crate::proxy::clear_cache();
            self.tl_set_status(format!("\u{F001E} Proxy önbelleği temizlendi ({n} dosya)"));
            self.timeline.preview_key = None;
            self.timeline.effects_key = None;
        }
        if !open {
            self.tl_proxy_open = false;
        }
        if self.proxy.is_busy() {
            ctx.request_repaint_after(Duration::from_millis(300));
        }
    }

    // ------------------------------------------------------------ dışa aktarma
    fn export_dialog(&mut self, ctx: &egui::Context) {
        if !self.tl_export_open {
            return;
        }
        if self.timeline.clips.is_empty() {
            self.tl_export_open = false;
            self.info("Timeline'a en az bir video ekleyin.");
            return;
        }
        let mut open = true;
        let mut close = false;
        let mut start = false;
        let mut browse = false;
        let resolutions = [
            ("Orijinal (kaynak boyutu)", "Orijinal"),
            ("3840 × 2160  (4K UHD)", "3840x2160"),
            ("1920 × 1080  (Full HD)", "1920x1080"),
            ("1280 × 720   (HD)", "1280x720"),
            ("854 × 480    (SD)", "854x480"),
            ("640 × 360    (360p)", "640x360"),
        ];

        egui::Window::new("\u{F004A} Dışa Aktarma Ayarları")
            .collapsible(false)
            .resizable(false)
            .default_width(420.0)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("Çözünürlük Seç")
                        .size(14.0)
                        .strong()
                        .color(theme::txt()),
                );
                for (label, val) in resolutions {
                    ui.radio_value(&mut self.timeline.export_res, val.to_string(), label);
                }
                ui.separator();
                ui.label(
                    RichText::new("Çıktı dosyası:")
                        .size(11.5)
                        .color(theme::txt2()),
                );
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.tl_export_out)
                            .desired_width(ui.available_width() - 50.0),
                    );
                    if ui.add(secondary_button("\u{F0019}")).clicked() {
                        browse = true;
                    }
                });
                if let Some(c) = self.timeline.clips.first() {
                    let (w, h) = util::dimensions(&c.path);
                    muted(ui, format!("İlk klip kaynağı: {w}×{h}"));
                }
                muted(
                    ui,
                    format!(
                        "{} klip • {} ses • toplam {}",
                        self.timeline.clips.len(),
                        self.timeline.audios.len(),
                        util::mmss(self.timeline.duration())
                    ),
                );
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.add(primary_button("\u{F0062}  Dışa Aktar")).clicked() {
                        start = true;
                    }
                    if ui.add(danger_button("\u{F0064}  İptal")).clicked() {
                        close = true;
                    }
                });
            });

        if close {
            open = false;
        }
        if browse {
            if let Some(p) = rfd::FileDialog::new()
                .set_title("Videoyu Kaydet")
                .set_directory(&self.settings.recorder.output_dir)
                .set_file_name(format!("timeline_{}.mp4", util::stamp()))
                .add_filter("MP4", &["mp4"])
                .add_filter("MKV", &["mkv"])
                .save_file()
            {
                self.tl_export_out = p.to_string_lossy().to_string();
            }
        }

        if start {
            let mut out = self.tl_export_out.trim().to_string();
            if out.is_empty() {
                out = format!(
                    "{}/timeline_{}.mp4",
                    self.settings
                        .recorder
                        .output_dir
                        .trim_end_matches(['/', '\\']),
                    util::stamp()
                );
            }
            if !out.to_lowercase().ends_with(".mp4") && !out.to_lowercase().ends_with(".mkv") {
                out.push_str(".mp4");
            }
            if let Some(parent) = Path::new(&out).parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let inp = self
                .timeline
                .export_input(self.timeline.export_res.clone(), out.clone());
            self.timeline.exporting = true;
            self.tl_set_status("\u{F0067} Dışa aktarılıyor...");
            let status = self.timeline.status.clone();
            std::thread::spawn(move || {
                timeline::export(inp, status);
            });
            self.tl_export_open = false;
            self.tl_set_status("\u{F0067} Dışa aktarma başlatıldı...");
        } else if !open {
            self.tl_export_open = false;
        }
    }
}

/// Açılır-kapanır ayar grubu; `force` ile hepsi birden açılıp kapatılabilir.
pub(super) fn group(
    ui: &mut egui::Ui,
    title: &str,
    default_open: bool,
    force: Option<bool>,
    add: impl FnOnce(&mut egui::Ui),
) {
    let mut h = egui::CollapsingHeader::new(RichText::new(title).strong().color(theme::accent()))
        .id_salt(("txt_group", title))
        .default_open(default_open);
    if let Some(f) = force {
        h = h.open(Some(f));
    }
    h.show(ui, add);
}

fn effects_hash(eff: &ClipEffects) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    format!("{eff:?}").hash(&mut h);
    h.finish()
}

/// Metin animasyonu ve kelime vurgulama ayarları (diyalog ve denetçide ortak).
pub(super) fn text_anim_controls(ui: &mut egui::Ui, ov: &mut TextOverlay) {
    use crate::textfx as tx;
    let in_names = ["Yok", "Belirme (solma)", "Kayma", "Yazılıyormuş gibi"];
    let out_names = ["Yok", "Solarak çık"];
    let dir_names = ["Alttan", "Üstten", "Soldan", "Sağdan"];
    let hl_names = [
        "Yok",
        "Birikimli (okunanlar kalır)",
        "Yalnızca okunan kelime",
    ];
    ui.label("Animasyon:");
    ui.horizontal(|ui| {
        ui.label("Giriş:");
        egui::ComboBox::from_id_salt(("anim_in", ov.uid))
            .selected_text(in_names[(ov.anim_in as usize).min(3)])
            .show_ui(ui, |ui| {
                for (i, n) in in_names.iter().enumerate() {
                    ui.selectable_value(&mut ov.anim_in, i as u8, *n);
                }
            });
        ui.label("Çıkış:");
        egui::ComboBox::from_id_salt(("anim_out", ov.uid))
            .selected_text(out_names[(ov.anim_out as usize).min(1)])
            .show_ui(ui, |ui| {
                for (i, n) in out_names.iter().enumerate() {
                    ui.selectable_value(&mut ov.anim_out, i as u8, *n);
                }
            });
    });
    if ov.anim_in != tx::ANIM_NONE || ov.anim_out != tx::OUT_NONE {
        ui.horizontal(|ui| {
            ui.label("Süre (sn):");
            ui.add(egui::Slider::new(&mut ov.anim_dur, 0.1..=3.0).fixed_decimals(1));
            if ov.anim_in == tx::ANIM_SLIDE {
                egui::ComboBox::from_id_salt(("anim_dir", ov.uid))
                    .selected_text(dir_names[(ov.anim_dir as usize).min(3)])
                    .show_ui(ui, |ui| {
                        for (i, n) in dir_names.iter().enumerate() {
                            ui.selectable_value(&mut ov.anim_dir, i as u8, *n);
                        }
                    });
            }
        });
    }
    ui.horizontal(|ui| {
        ui.label("Kelime vurgulama:");
        egui::ComboBox::from_id_salt(("hl_mode", ov.uid))
            .selected_text(hl_names[(ov.highlight_mode as usize).min(2)])
            .show_ui(ui, |ui| {
                for (i, n) in hl_names.iter().enumerate() {
                    ui.selectable_value(&mut ov.highlight_mode, i as u8, *n);
                }
            });
        if ov.highlight_mode > 0 {
            hex_color_button(ui, &mut ov.highlight_color);
        }
    });
    if ov.highlight_mode > 0 && ov.anim_in == tx::ANIM_TYPE {
        ui.small("Not: Yazılma animasyonu seçiliyken kelime vurgulama uygulanmaz.");
    }
}
