//! Renk düzenleme paneli: ışık (parlaklık/kontrast/gölge/vurgu/siyah-beyaz noktası), renk
//! (sıcaklık/tint/doygunluk/canlılık/ton), RGB kanalları, renk dengesi, eğri ön ayarları,
//! 3B LUT, hazır görünümler ve canlı histogram.
use super::*;
use crate::timeline::{ClipEffects, CURVE_PRESETS};

/// Önizleme karesinin RGB histogramı (64 aralık, 0..1'e normalleştirilmiş).
#[derive(Clone)]
pub struct Hist {
    pub bins: [[f32; 64]; 3],
}

/// Önizleme görüntüsünden histogram çıkarır (her 3 pikselde bir örnekler).
pub fn hist_from_file(path: &Path) -> Option<Hist> {
    let img = image::open(path).ok()?.to_rgb8();
    let mut raw = [[0u32; 64]; 3];
    for px in img.pixels().step_by(3) {
        for c in 0..3 {
            raw[c][(px.0[c] >> 2) as usize] += 1;
        }
    }
    // karekök ölçek: küçük tepeler de görünsün; uç aralıkların baskın çıkmasını sınırla
    let max = raw
        .iter()
        .flat_map(|ch| ch.iter())
        .map(|v| (*v as f32).sqrt())
        .fold(1.0_f32, f32::max);
    let mut bins = [[0.0f32; 64]; 3];
    for c in 0..3 {
        for i in 0..64 {
            bins[c][i] = ((raw[c][i] as f32).sqrt() / max).min(1.0);
        }
    }
    Some(Hist { bins })
}

fn draw_hist(ui: &mut egui::Ui, hist: Option<&Hist>) {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width().max(120.0), 74.0),
        egui::Sense::hover(),
    );
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 4.0, Color32::from_rgb(10, 12, 16));
    for q in 1..4 {
        let x = rect.left() + rect.width() * q as f32 / 4.0;
        p.line_segment(
            [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
            egui::Stroke::new(1.0_f32, Color32::from_white_alpha(14)),
        );
    }
    match hist {
        Some(h) => {
            let bw = rect.width() / 64.0;
            let cols = [
                Color32::from_rgba_unmultiplied(255, 70, 70, 110),
                Color32::from_rgba_unmultiplied(70, 230, 90, 110),
                Color32::from_rgba_unmultiplied(80, 130, 255, 110),
            ];
            for (c, col) in cols.iter().enumerate() {
                for i in 0..64 {
                    let v = h.bins[c][i] * (rect.height() - 4.0);
                    if v < 0.5 {
                        continue;
                    }
                    let x = rect.left() + bw * i as f32;
                    p.rect_filled(
                        egui::Rect::from_min_max(
                            egui::pos2(x, rect.bottom() - v),
                            egui::pos2(x + bw + 0.5, rect.bottom()),
                        ),
                        0.0,
                        *col,
                    );
                }
            }
        }
        None => {
            p.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "Histogram önizleme hazır olunca görünür",
                egui::FontId::proportional(11.0),
                theme::txt2(),
            );
        }
    }
}

/// Hazır renk görünümleri: (ad, ipucu)
pub const LOOKS: [(&str, &str); 8] = [
    ("\u{F006F} Sıfırla", "Tüm renk ayarlarını varsayılana döndür"),
    ("\u{F0050} Sıcak", "Sıcak, hafif canlı görünüm"),
    ("\u{F004F} Soğuk", "Mavimsi, serin görünüm"),
    ("\u{F0035} Sinematik", "Turkuaz gölgeler + turuncu vurgular"),
    ("\u{F0052} Canlı", "Doygun ve kontrastlı"),
    ("\u{F001F} Soluk Film", "Kalkık siyahlar, solgun renkler"),
    ("\u{F0053} Yüksek Kontrast", "Güçlü S-eğrisi"),
    ("\u{F0054} Siyah-Beyaz", "Kontrastlı siyah-beyaz"),
];

/// Seçilen hazır görünümü uygular (önce renk ayarlarını sıfırlar; diğer efektler korunur).
pub fn apply_look(eff: &mut ClipEffects, idx: usize) {
    eff.reset_color();
    match idx {
        1 => {
            eff.temperature = 0.35;
            eff.tint = 0.05;
            eff.vibrance = 0.2;
            eff.contrast = 1.05;
        }
        2 => {
            eff.temperature = -0.35;
            eff.contrast = 1.05;
            eff.saturation = 0.95;
        }
        3 => {
            eff.contrast = 1.12;
            eff.saturation = 1.1;
            eff.black_point = 0.03;
            eff.bal_shadows = [-0.10, 0.0, 0.12];
            eff.bal_highs = [0.10, 0.02, -0.10];
            eff.curve = 1;
        }
        4 => {
            eff.vibrance = 0.5;
            eff.saturation = 1.15;
            eff.contrast = 1.08;
            eff.curve = 1;
        }
        5 => {
            eff.black_point = 0.08;
            eff.white_point = 0.96;
            eff.saturation = 0.85;
            eff.temperature = 0.12;
            eff.bal_shadows = [0.0, 0.03, 0.05];
        }
        6 => {
            eff.contrast = 1.2;
            eff.saturation = 1.1;
            eff.shadows = -0.2;
            eff.highlights = 0.1;
            eff.curve = 2;
        }
        7 => {
            eff.saturation = 0.0;
            eff.contrast = 1.15;
            eff.curve = 1;
        }
        _ => {}
    }
}

fn sld(
    ui: &mut egui::Ui,
    v: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    label: &str,
    dec: usize,
) -> bool {
    ui.add(egui::Slider::new(v, range).text(label).fixed_decimals(dec))
        .changed()
}

fn head(title: &str) -> egui::CollapsingHeader {
    egui::CollapsingHeader::new(
        RichText::new(title)
            .size(13.0)
            .strong()
            .color(theme::accent()),
    )
    .default_open(true)
}

/// Renk düzenleme paneli. Herhangi bir ayar değiştiyse `true` döner.
pub fn color_panel_ui(ui: &mut egui::Ui, eff: &mut ClipEffects, hist: Option<&Hist>) -> bool {
    let mut changed = false;

    draw_hist(ui, hist);
    ui.add_space(4.0);

    // hazır görünümler
    ui.horizontal_wrapped(|ui| {
        for (i, (name, tip)) in LOOKS.iter().enumerate() {
            if ui.add(secondary_button(name)).on_hover_text(*tip).clicked() {
                apply_look(eff, i);
                changed = true;
            }
        }
    });
    ui.separator();

    head("\u{F0050} Işık").show(ui, |ui| {
        changed |= sld(ui, &mut eff.brightness, -1.0..=1.0, "Parlaklık", 2);
        changed |= sld(ui, &mut eff.contrast, 0.0..=2.0, "Kontrast", 2);
        changed |= sld(ui, &mut eff.gamma, 0.2..=3.0, "Gama", 2);
        changed |= sld(ui, &mut eff.shadows, -1.0..=1.0, "Gölgeler", 2);
        changed |= sld(ui, &mut eff.highlights, -1.0..=1.0, "Vurgular", 2);
        changed |= sld(ui, &mut eff.black_point, 0.0..=0.5, "Siyah noktası", 3);
        changed |= sld(ui, &mut eff.white_point, 0.5..=1.0, "Beyaz noktası", 3);
    });

    head("\u{F0049} Renk").show(ui, |ui| {
        changed |= sld(
            ui,
            &mut eff.temperature,
            -1.0..=1.0,
            "Sıcaklık (soğuk ↔ sıcak)",
            2,
        );
        changed |= sld(
            ui,
            &mut eff.tint,
            -1.0..=1.0,
            "Renk tonu (yeşil ↔ magenta)",
            2,
        );
        changed |= sld(ui, &mut eff.saturation, 0.0..=3.0, "Doygunluk", 2);
        changed |= sld(ui, &mut eff.vibrance, -1.0..=1.0, "Canlılık (vibrance)", 2);
        changed |= sld(ui, &mut eff.hue, 0.0..=360.0, "Ton (Hue)", 0);
    });

    head("\u{F004C} RGB Kanalları").show(ui, |ui| {
        changed |= sld(ui, &mut eff.r_gain, 0.5..=1.5, "Kırmızı kazancı", 2);
        changed |= sld(ui, &mut eff.g_gain, 0.5..=1.5, "Yeşil kazancı", 2);
        changed |= sld(ui, &mut eff.b_gain, 0.5..=1.5, "Mavi kazancı", 2);
    });

    egui::CollapsingHeader::new(
        RichText::new("\u{F004B} Renk Dengesi (gölge / orta ton / vurgu)")
            .size(13.0)
            .strong()
            .color(theme::accent()),
    )
    .default_open(false)
    .show(ui, |ui| {
        let zones: [(&str, &mut [f32; 3]); 3] = [
            ("Gölgeler", &mut eff.bal_shadows),
            ("Orta tonlar", &mut eff.bal_mids),
            ("Vurgular", &mut eff.bal_highs),
        ];
        for (name, v) in zones {
            ui.label(RichText::new(name).size(12.0).color(theme::txt2()));
            changed |= sld(ui, &mut v[0], -1.0..=1.0, "Kırmızı ↔ Camgöbeği", 2);
            changed |= sld(ui, &mut v[1], -1.0..=1.0, "Yeşil ↔ Macenta", 2);
            changed |= sld(ui, &mut v[2], -1.0..=1.0, "Mavi ↔ Sarı", 2);
            ui.add_space(2.0);
        }
    });

    head("\u{F004D} Eğri Ön Ayarı").show(ui, |ui| {
        let cur = CURVE_PRESETS
            .get(eff.curve)
            .map(|c| c.0)
            .unwrap_or(CURVE_PRESETS[0].0);
        egui::ComboBox::from_id_salt("color_curve_preset")
            .selected_text(cur)
            .width(220.0)
            .show_ui(ui, |ui| {
                for (i, (name, _)) in CURVE_PRESETS.iter().enumerate() {
                    changed |= ui.selectable_value(&mut eff.curve, i, *name).changed();
                }
            });
    });

    head("\u{F004E} 3B LUT (.cube / .3dl)").show(ui, |ui| {
        ui.horizontal(|ui| {
            changed |= ui
                .add(
                    egui::TextEdit::singleline(&mut eff.lut_path)
                        .hint_text("LUT dosya yolu")
                        .desired_width((ui.available_width() - 110.0).max(80.0)),
                )
                .changed();
            if ui.add(secondary_button("\u{F0019} Seç")).clicked() {
                if let Some(p) = rfd::FileDialog::new()
                    .set_title("LUT dosyası seç")
                    .add_filter("3B LUT", &["cube", "3dl", "dat", "m3d"])
                    .pick_file()
                {
                    eff.lut_path = p.to_string_lossy().to_string();
                    changed = true;
                }
            }
            if !eff.lut_path.is_empty() && ui.add(danger_button("\u{F0064}")).clicked() {
                eff.lut_path.clear();
                changed = true;
            }
        });
        muted(ui, "LUT, diğer renk ayarlarından sonra uygulanır.");
    });

    ui.separator();
    if ui
        .add(danger_button("\u{F006F} Tüm Renk Ayarlarını Sıfırla"))
        .clicked()
    {
        eff.reset_color();
        changed = true;
    }
    changed
}
