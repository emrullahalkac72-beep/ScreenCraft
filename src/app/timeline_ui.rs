//! Timeline video editörü: önizleme, araç çubuğu, çok katmanlı zaman çizelgesi,
//! özellik panelleri ve dışa aktarma akışı.
mod dialogs;

use super::*;
use crate::timeline::{
    self, Asset, AssetKind, Selection, TextOverlay, TimelineDrag, Transition, TRANSITIONS,
};
use std::sync::mpsc;

pub const ROW_CLIP_Y: f32 = 30.0;
pub const ROW_CLIP_H: f32 = 54.0;
pub const ROW_AUDIO_Y: f32 = 92.0;
pub const ROW_AUDIO_H: f32 = 24.0;
pub const ROW_TEXT_Y: f32 = 124.0;
pub const ROW_TEXT_H: f32 = 22.0;
pub const ROW_TEXT_STEP: f32 = 26.0;
pub const ROW_ASSET_H: f32 = 22.0;
pub const ROW_ASSET_STEP: f32 = 26.0;
pub const ROW_LAYER_H: f32 = 22.0;
pub const ROW_LAYER_STEP: f32 = 26.0;

// Katman gruplarının açık/kapalı durumu (kapalıyken grup tek satır olarak görünür).
static TEXT_OPEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static ASSET_OPEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static LAYER_OPEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

fn text_open() -> bool {
    TEXT_OPEN.load(std::sync::atomic::Ordering::Relaxed)
}
fn asset_open() -> bool {
    ASSET_OPEN.load(std::sync::atomic::Ordering::Relaxed)
}
fn layers_open() -> bool {
    LAYER_OPEN.load(std::sync::atomic::Ordering::Relaxed)
}
fn text_shown() -> usize {
    if text_open() {
        timeline::TEXT_ROWS
    } else {
        1
    }
}
fn asset_shown() -> usize {
    if asset_open() {
        timeline::ASSET_ROWS
    } else {
        1
    }
}
fn layer_shown() -> usize {
    if layers_open() {
        timeline::LAYER_COUNT
    } else {
        1
    }
}
/// Şekil/görsel satırlarının başlangıç y'si (metin grubunun altı).
fn asset_y0() -> f32 {
    ROW_TEXT_Y + text_shown() as f32 * ROW_TEXT_STEP + 4.0
}
/// Üst video katmanı satırlarının (V2..V4) başlangıç y'si.
fn layer_y0() -> f32 {
    asset_y0() + asset_shown() as f32 * ROW_ASSET_STEP + 4.0
}
fn tl_height() -> f32 {
    layer_y0() + layer_shown() as f32 * ROW_LAYER_STEP + 4.0
}
/// Video katmanının (1..=LAYER_COUNT) ekranda çizileceği satır sırası (0'dan).
fn layer_disp(tr: usize) -> usize {
    if layers_open() {
        tr.clamp(1, timeline::LAYER_COUNT) - 1
    } else {
        0
    }
}

impl App {
    pub fn ui_timeline(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        self.poll_timeline_jobs(ctx);
        self.tl_play_tick(ctx);

        // Proje kısayolları: Ctrl+S (Shift: farklı kaydet), Ctrl+O
        let (save_key, save_as, open_key) = ctx.input(|i| {
            (
                i.modifiers.command && i.key_pressed(egui::Key::S),
                i.modifiers.shift,
                i.modifiers.command && i.key_pressed(egui::Key::O),
            )
        });
        if save_key {
            self.tl_save_project(save_as);
        } else if open_key {
            self.tl_open_project(ctx);
        }

        // Geri al / yinele / sil (bir yazı alanı düzenlenirken alanın kendi geri alması çalışır)
        if !ctx.wants_keyboard_input() {
            let (undo_key, redo_key, del_key) = ctx.input(|i| {
                (
                    i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::Z),
                    i.modifiers.command
                        && (i.key_pressed(egui::Key::Y)
                            || (i.modifiers.shift && i.key_pressed(egui::Key::Z))),
                    !i.modifiers.command && i.key_pressed(egui::Key::Delete),
                )
            });
            if undo_key {
                self.tl_undo(ctx);
            } else if redo_key {
                self.tl_redo(ctx);
            } else if del_key && self.timeline.selected != Selection::None {
                self.tl_delete_selected();
            }
        }

        // Pencereye bırakılan dosyalar medya kütüphanesine eklenir
        let dropped: Vec<String> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.as_ref().map(|p| p.to_string_lossy().to_string()))
                .collect()
        });
        if !dropped.is_empty() {
            self.tl_library_add_paths(dropped);
        }

        h1(ui, "\u{F002E}  Timeline Video Editör");
        ui.add_space(2.0);

        let total_w = ui.available_width();
        let total_h = ui.available_height();
        let gap = ui.spacing().item_spacing.x;
        let bar = ui.spacing().scroll.allocated_width();
        // Sağ paneli ekrana göre daralt; sol + sağ + boşluk + kaydırma çubukları
        // toplamı kullanılabilir genişliği asla aşmasın.
        let right_w = (total_w * 0.30).clamp(250.0, 340.0);
        let reserved = gap * 3.0 + 4.0 + bar * 2.0 + 6.0;
        let left_w = (total_w - right_w - reserved).max(260.0);
        let left_inner = (left_w - bar).max(240.0);
        let right_inner = (right_w - bar).max(220.0);

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(left_w, total_h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_max_width(left_w);
                    egui::ScrollArea::vertical()
                        .id_salt("tl_left_scroll")
                        .max_width(left_w)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(left_inner);
                            self.tl_left(ui, ctx);
                        });
                },
            );
            ui.separator();
            ui.allocate_ui_with_layout(
                egui::vec2(right_w, total_h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_max_width(right_w);
                    egui::ScrollArea::vertical()
                        .id_salt("tl_props_scroll")
                        .max_width(right_w)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(right_inner);
                            self.tl_props(ui, ctx);
                        });
                },
            );
        });
    }

    // ------------------------------------------------------------ sol taraf
    fn tl_left(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        self.tl_preview(ui, ctx);
        self.tl_toolbar(ui, ctx);
        self.tl_timeline_canvas(ui, ctx);
        ui.add_space(2.0);
        let st = self.tl_status_text();
        if !st.is_empty() {
            let col = if st.starts_with('\u{F0062}') {
                theme::accent()
            } else if st.starts_with('\u{F0064}') || st.starts_with('\u{F0061}') {
                theme::red()
            } else {
                theme::yellow()
            };
            ui.label(RichText::new(st).size(11.5).color(col));
        }
        self.show_job_status(ui);
    }

    // ------------------------------------------------------------ önizleme
    fn tl_preview(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let dur = self.timeline.duration().max(1.0);
        let playhead = self.timeline.playhead.clamp(0.0, dur);
        let active = self.timeline.clip_at(playhead).cloned();

        // Efektli kare önizlemesini arka planda hazırla.
        if let Some(c) = &active {
            let rel = ((playhead - c.timeline_start) * c.speed.max(0.01) as f64)
                .clamp(0.0, (c.trim_end - c.trim_start - 0.05).max(0.0));
            let tkey = (rel * 4.0).round() as i64;
            let key = (c.uid, tkey);
            if self.timeline.preview_key != Some(key)
                && !self.tl_preview_busy
                && self.tl_preview_rx.is_none()
            {
                let path = c.path.clone();
                let t = (c.trim_start + rel).min((c.duration - 0.05).max(0.0));
                let eff = c.effects.clone();
                let use_proxy = self.settings.proxy.enabled;
                let proxy_h = self.settings.proxy.height;
                let out = util::unique_temp("jpg");
                let (tx, rx) = mpsc::channel();
                self.tl_preview_rx = Some(rx);
                self.tl_preview_busy = true;
                self.timeline.preview_key = Some(key);
                std::thread::spawn(move || {
                    let res =
                        timeline::make_preview_proxy(&path, t, &eff, &out, use_proxy, proxy_h)
                            .map(|_| out);
                    let _ = tx.send((key.0, key.1, res));
                });
            }
        }

        // Metin ve şekiller önizlemeye doğrudan çizilir.
        let texts: Vec<TextOverlay> = self
            .timeline
            .texts
            .iter()
            .filter(|o| o.start_time <= playhead && playhead <= o.end_time)
            .cloned()
            .collect();
        let assets: Vec<Asset> = self
            .timeline
            .assets
            .iter()
            .filter(|a| a.start_time <= playhead && playhead <= a.end_time)
            .cloned()
            .collect();

        // Görsel önbelleği: aynı anda görünen her görsel katmanı yüklenir.
        for a in assets.iter().filter(|a| a.kind == AssetKind::Image) {
            if !self.tl_asset_tex.contains_key(&a.path) {
                if let Some(tex) = load_tex(ctx, Path::new(&a.path), format!("tlasset{}", a.uid)) {
                    self.tl_asset_tex.insert(a.path.clone(), tex);
                }
            }
        }
        let asset_tex = self.tl_asset_tex.clone();
        let preview_tex = self.timeline.preview_tex.clone();
        let sel_state = self.timeline.selected;

        // Üst video katmanları: oynatma kafasındaki karelerini arka planda hazırla.
        #[allow(clippy::type_complexity)]
        let mut layer_draw: Vec<(
            Uid,
            f32,
            f32,
            f32,
            f32,
            Option<egui::TextureHandle>,
            crate::motion::Motion,
            f64,
            f64,
        )> = Vec::new();
        {
            let mut act: Vec<timeline::Clip> = self
                .timeline
                .layers
                .iter()
                .filter(|c| playhead >= c.timeline_start && playhead <= c.timeline_end())
                .cloned()
                .collect();
            act.sort_by_key(|c| c.track);
            for c in act {
                let rel = ((playhead - c.timeline_start) * c.speed.max(0.01) as f64)
                    .clamp(0.0, (c.trim_end - c.trim_start - 0.05).max(0.0));
                let tkey = (rel * 4.0).round() as i64;
                let ehash = layer_hash(&c);
                let fresh = self
                    .tl_layer_tex
                    .get(&c.uid)
                    .map(|(k, h, _)| *k == tkey && *h == ehash)
                    .unwrap_or(false);
                if !fresh
                    && !self.tl_layer_busy.contains(&c.uid)
                    && !self.tl_layer_fail.contains(&(c.uid, tkey, ehash))
                    && self.tl_layer_busy.len() < 4
                {
                    self.tl_layer_busy.insert(c.uid);
                    let tx = self.tl_layer_tx.clone();
                    let path = c.path.clone();
                    let t = (c.trim_start + rel).min((c.duration - 0.05).max(0.0));
                    let eff = c.effects.clone();
                    let use_proxy = self.settings.proxy.enabled;
                    let proxy_h = self.settings.proxy.height;
                    let uid = c.uid;
                    let out = util::temp_dir().join(format!(
                        "aptoza_ly_{}_{}_{}_{}.jpg",
                        std::process::id(),
                        uid,
                        tkey,
                        ehash
                    ));
                    std::thread::spawn(move || {
                        let res =
                            timeline::make_preview_proxy(&path, t, &eff, &out, use_proxy, proxy_h)
                                .map(|_| out);
                        let _ = tx.send((uid, tkey, ehash, res));
                    });
                }
                let tex = self.tl_layer_tex.get(&c.uid).map(|(_, _, t)| t.clone());
                layer_draw.push((
                    c.uid,
                    c.ov_x,
                    c.ov_y,
                    c.ov_w,
                    c.ov_opacity,
                    tex,
                    c.motion,
                    (playhead - c.timeline_start).max(0.0),
                    c.clip_duration(),
                ));
            }
        }

        theme::card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            let w = ui.available_width().max(200.0);
            // önizleme boyutu: 0 küçük, 1 orta, 2 büyük (pencere yüksekliğine göre)
            let size_id = egui::Id::new("tl_preview_size");
            let size_mode: u8 = ui.data(|d| d.get_temp(size_id)).unwrap_or(1);
            let frac = match size_mode {
                0 => 0.30,
                2 => 0.62,
                _ => 0.46,
            };
            let screen_h = ctx.screen_rect().height();
            let h = (w * 9.0 / 16.0).min(screen_h * frac).max(180.0);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
            let p = ui.painter_at(rect);
            p.rect_filled(rect, 8.0, Color32::from_rgb(4, 6, 9));

            if active.is_none() {
                p.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "\u{F001F}  Video Önizleme\nTimeline'a video ekleyip oynatın",
                    egui::FontId::proportional(14.0),
                    theme::txt2(),
                );
            } else if let Some(tex) = &preview_tex {
                let s = tex.size_vec2();
                let sc = (rect.width() / s.x).min(rect.height() / s.y);
                let img = egui::Rect::from_center_size(rect.center(), s * sc);
                p.image(
                    tex.id(),
                    img,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
                // Dışa aktarmayla aynı sıra: metin/şekiller ana videoya işlenir, üst video
                // katmanları (V2–V4) bunların ÜSTÜNE bindirilir.
                draw_preview_layers(&p, img, &texts, &assets, &asset_tex, playhead);
                // üst video katmanları (konum / boyut / opaklık)
                let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                let (iw, ih) = (img.width().max(1.0), img.height().max(1.0));
                let mut layer_rects: Vec<(Uid, egui::Rect)> = Vec::new();
                for (luid, lx, ly, lw, lo, ltex, motion, time, total) in &layer_draw {
                    let w = lw * iw;
                    let aspect = ltex
                        .as_ref()
                        .map(|t| t.size_vec2().y / t.size_vec2().x.max(1.0))
                        .unwrap_or(9.0 / 16.0);
                    let c = egui::pos2(img.left() + lx * iw, img.top() + ly * ih);
                    let r = egui::Rect::from_center_size(c, egui::vec2(w, w * aspect));
                    match ltex {
                        Some(t) if motion.active() => {
                            Xf::new(motion, Some(*time), *total, img, r.center())
                                .image(&p, t.id(), r, *lo);
                        }
                        Some(t) => {
                            p.image(
                                t.id(),
                                r,
                                uv,
                                Color32::from_white_alpha((lo.clamp(0.0, 1.0) * 255.0) as u8),
                            );
                        }
                        None => {
                            p.rect_filled(r, 2.0, Color32::from_white_alpha(24));
                        }
                    }
                    layer_rects.push((*luid, r));
                }
                // seçili katman: sürükleyerek taşı, sağ alt kareden boyutlandır
                if let Selection::Layer(su) = sel_state {
                    if let Some((_, r)) = layer_rects.iter().find(|(u, _)| *u == su) {
                        let r = *r;
                        p.rect_stroke(
                            r,
                            0.0,
                            egui::Stroke::new(2.0_f32, theme::accent()),
                            egui::StrokeKind::Inside,
                        );
                        let hr =
                            egui::Rect::from_center_size(r.right_bottom(), egui::vec2(16.0, 16.0));
                        p.rect_filled(hr, 3.0, theme::accent());
                        let body =
                            ui.interact(r, ui.id().with(("ly_body", su)), egui::Sense::drag());
                        let handle =
                            ui.interact(hr, ui.id().with(("ly_handle", su)), egui::Sense::drag());
                        let ratio = r.height() / r.width().max(1.0);
                        if handle.dragged() {
                            let dw = handle.drag_delta().x / iw;
                            if let Some(l) = self.timeline.layers.iter_mut().find(|l| l.uid == su) {
                                let new_w = (l.ov_w + dw).clamp(0.05, 3.0);
                                let real = new_w - l.ov_w;
                                l.ov_w = new_w;
                                // sol üst köşe sabit kalsın
                                l.ov_x += real / 2.0;
                                l.ov_y += real * ratio * iw / ih / 2.0;
                            }
                        } else if body.dragged() {
                            let d = body.drag_delta();
                            if let Some(l) = self.timeline.layers.iter_mut().find(|l| l.uid == su) {
                                l.ov_x = (l.ov_x + d.x / iw).clamp(-0.5, 1.5);
                                l.ov_y = (l.ov_y + d.y / ih).clamp(-0.5, 1.5);
                            }
                        }
                    }
                }
                // Önizlemede tıklayarak seç; seçili metin/şekli fareyle taşı (şekilde köşeden boyutlandır)
                {
                    let sx = img.width() / timeline::REF_W as f32;
                    let sy = img.height() / timeline::REF_H as f32;
                    let pick = ui.interact(img, ui.id().with("pv_pick"), egui::Sense::click());
                    if pick.clicked() {
                        if let Some(pt) = pick.interact_pointer_pos() {
                            let mut hit: Option<(Selection, usize)> = None;
                            for t in texts.iter().rev() {
                                if text_box(&p, img, t).expand(4.0).contains(pt) {
                                    hit = Some((Selection::Text(t.uid), 1));
                                    break;
                                }
                            }
                            if hit.is_none() {
                                for a in assets.iter().rev() {
                                    if asset_rect(img, a).expand(4.0).contains(pt) {
                                        hit = Some((Selection::Asset(a.uid), 4));
                                        break;
                                    }
                                }
                            }
                            if hit.is_none() {
                                for (u, r) in layer_rects.iter().rev() {
                                    if r.contains(pt) {
                                        hit = Some((Selection::Layer(*u), 0));
                                        break;
                                    }
                                }
                            }
                            if let Some((sel, tab)) = hit {
                                self.timeline.selected = sel;
                                self.tl_tab = tab;
                            }
                        }
                    }
                    match sel_state {
                        Selection::Text(su) => {
                            if let Some(t) = texts.iter().find(|t| t.uid == su) {
                                let r = text_box(&p, img, t);
                                p.rect_stroke(
                                    r.expand(2.0),
                                    0.0,
                                    egui::Stroke::new(1.5_f32, theme::accent()),
                                    egui::StrokeKind::Outside,
                                );
                                let body = ui
                                    .interact(r.expand(4.0), ui.id().with(("tx_body", su)), egui::Sense::drag())
                                    .on_hover_cursor(egui::CursorIcon::Move);
                                if body.dragged() {
                                    let d = body.drag_delta();
                                    if let Some(o) = self.timeline.texts.iter_mut().find(|o| o.uid == su) {
                                        o.x = (o.x + (d.x / sx).round() as i32).clamp(0, timeline::REF_W as i32);
                                        o.y = (o.y + (d.y / sy).round() as i32).clamp(0, timeline::REF_H as i32);
                                    }
                                }
                            }
                        }
                        Selection::Asset(su) => {
                            if let Some(a) = assets.iter().find(|a| a.uid == su) {
                                let r = asset_rect(img, a);
                                p.rect_stroke(
                                    r.expand(2.0),
                                    0.0,
                                    egui::Stroke::new(1.5_f32, theme::accent()),
                                    egui::StrokeKind::Outside,
                                );
                                let hr = egui::Rect::from_center_size(r.right_bottom(), egui::vec2(14.0, 14.0));
                                p.rect_filled(hr, 3.0, theme::accent());
                                let body = ui
                                    .interact(r.expand(4.0), ui.id().with(("as_body", su)), egui::Sense::drag())
                                    .on_hover_cursor(egui::CursorIcon::Move);
                                let handle = ui
                                    .interact(hr, ui.id().with(("as_handle", su)), egui::Sense::drag())
                                    .on_hover_cursor(egui::CursorIcon::ResizeNwSe);
                                let is_line = a.kind == AssetKind::Line;
                                if handle.dragged() {
                                    let d = handle.drag_delta();
                                    if let Some(o) = self.timeline.assets.iter_mut().find(|o| o.uid == su) {
                                        o.w_px = (o.w_px + (d.x / sx).round() as i32).clamp(1, timeline::REF_W as i32);
                                        if !is_line {
                                            o.h_px = (o.h_px + (d.y / sy).round() as i32).clamp(1, timeline::REF_H as i32);
                                        }
                                    }
                                } else if body.dragged() {
                                    let d = body.drag_delta();
                                    if let Some(o) = self.timeline.assets.iter_mut().find(|o| o.uid == su) {
                                        o.x_px = (o.x_px + (d.x / sx).round() as i32).clamp(0, timeline::REF_W as i32);
                                        o.y_px = (o.y_px + (d.y / sy).round() as i32).clamp(0, timeline::REF_H as i32);
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            } else {
                p.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "\u{F0067}  Önizleme hazırlanıyor...",
                    egui::FontId::proportional(14.0),
                    theme::txt2(),
                );
                ui.ctx().request_repaint_after(Duration::from_millis(120));
            }

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let play_txt = if self.timeline.playing {
                    "\u{F0002}  Duraklat"
                } else {
                    "\u{F0003}  Oynat"
                };
                if ui.add(primary_button(play_txt)).clicked() {
                    self.tl_toggle_play(ctx);
                }
                if ui.add(secondary_button("\u{F0004}")).clicked() {
                    self.tl_stop_play();
                }
                if ui.add(secondary_button("\u{F0005}")).clicked() {
                    self.tl_seek(0.0);
                }
                ui.label(
                    RichText::new(format!("{} / {}", util::mmss(playhead), util::mmss(dur)))
                        .monospace()
                        .size(12.0)
                        .color(theme::txt2()),
                );
                ui.separator();
                for (m, label, tip) in [
                    (0u8, "\u{F003D}", "Küçük önizleme"),
                    (1u8, "\u{F003E}", "Orta önizleme"),
                    (2u8, "\u{F003C}", "Büyük önizleme"),
                ] {
                    let cur: u8 = ui
                        .data(|d| d.get_temp(egui::Id::new("tl_preview_size")))
                        .unwrap_or(1);
                    if ui
                        .selectable_label(cur == m, RichText::new(label).size(15.0))
                        .on_hover_text(tip)
                        .clicked()
                    {
                        ui.data_mut(|d| d.insert_temp(egui::Id::new("tl_preview_size"), m));
                    }
                }
                ui.separator();
                let mut audio_on = self.tl_audio_on;
                if ui.checkbox(&mut audio_on, "\u{F000A} Ses").changed() {
                    self.tl_audio_on = audio_on;
                    if !audio_on {
                        self.stop_preview_audio();
                        self.tl_playing_clip = None;
                    }
                }
            });

            let mut pos = playhead;
            let slider = ui.add(
                egui::Slider::new(&mut pos, 0.0..=dur)
                    .show_value(false)
                    .trailing_fill(true),
            );
            if slider.changed() {
                self.tl_seek(pos);
            }

            if let Some(c) = &active {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "\u{F001F} {}   \u{F0069} {:.1}s   {}×",
                            util::shorten(&c.name, 26),
                            c.clip_duration(),
                            c.speed
                        ))
                        .size(11.0)
                        .color(theme::txt2()),
                    );
                    if c.mute {
                        ui.label(RichText::new("\u{F000C}").size(11.0).color(theme::red()));
                    }
                    if self.settings.proxy.enabled
                        && self.proxy.state(&c.path, self.settings.proxy.height)
                            == crate::proxy::ProxyState::Ready
                    {
                        ui.label(
                            RichText::new(format!("\u{F0015} PROXY {}p", self.settings.proxy.height))
                                .size(11.0)
                                .strong()
                                .color(theme::green()),
                        );
                    }
                });
            }
        });
    }

    /// Proxy işleri: ayarlar/klip listesi değişince otomatik kuyruğa alır; bir iş bitince
    /// önizlemeleri yeniler; üretim sürerken arayüzü canlı tutar.
    fn tl_proxy_tick(&mut self, ctx: &egui::Context) {
        use std::hash::{Hash, Hasher};
        let cfg = self.settings.proxy.clone();
        let mut h = std::collections::hash_map::DefaultHasher::new();
        cfg.enabled.hash(&mut h);
        cfg.auto.hash(&mut h);
        cfg.height.hash(&mut h);
        for c in self
            .timeline
            .clips
            .iter()
            .chain(self.timeline.layers.iter())
        {
            c.path.hash(&mut h);
        }
        let sig = h.finish();
        if sig != self.tl_proxy_sig {
            self.tl_proxy_sig = sig;
            // ayar/klip değişti: önizleme kaynağı değişmiş olabilir
            self.timeline.preview_key = None;
            self.timeline.effects_key = None;
            if cfg.enabled && cfg.auto {
                let mut seen = std::collections::HashSet::new();
                for c in self
                    .timeline
                    .clips
                    .iter()
                    .chain(self.timeline.layers.iter())
                {
                    if seen.insert(c.path.clone()) {
                        self.proxy.enqueue(&c.path, cfg.height);
                    }
                }
            }
        }
        let gen = self.proxy.generation();
        if gen != self.tl_proxy_gen {
            self.tl_proxy_gen = gen;
            self.timeline.preview_key = None;
            self.timeline.effects_key = None;
            ctx.request_repaint();
        }
        if self.proxy.is_busy() {
            ctx.request_repaint_after(Duration::from_millis(400));
        }
    }

    // ------------------------------------------------------------ araç çubuğu
    fn tl_toolbar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        theme::dark_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add(tool_btn("\u{F0019} Proje Aç", Color32::from_rgb(0x2f, 0x81, 0xf7)))
                    .on_hover_text("Kaydedilmiş timeline projesini aç (Ctrl+O)")
                    .clicked()
                {
                    self.tl_open_project(ctx);
                }
                if ui
                    .add(tool_btn(
                        "\u{F001A} Proje Kaydet",
                        Color32::from_rgb(0x23, 0x86, 0x36),
                    ))
                    .on_hover_text(
                        "Timeline'ı proje olarak kaydet (Ctrl+S, Shift ile farklı kaydet)",
                    )
                    .clicked()
                {
                    self.tl_save_project(false);
                }
                ui.separator();
                if ui
                    .add(tool_btn("\u{F0020} Video Ekle", theme::accent2()))
                    .clicked()
                {
                    self.tl_import_videos(ctx);
                }
                if ui.add(tool_btn("\u{F0021} Ses Ekle", theme::green())).clicked() {
                    self.tl_import_audio();
                }
                if ui
                    .add(tool_btn(
                        "\u{F0022} Metin Ekle",
                        Color32::from_rgb(0xff, 0x95, 0x00),
                    ))
                    .clicked()
                {
                    self.tl_new_text();
                }
                if ui
                    .add(tool_btn("\u{F0026} Geçiş", Color32::from_rgb(0x7c, 0x3a, 0xed)))
                    .clicked()
                {
                    self.open_transition_for_selected();
                }
                if ui.add(tool_btn("\u{F0027} Böl", theme::yellow())).clicked() {
                    self.tl_split();
                }
                if ui
                    .add(tool_btn(
                        "\u{F0028} Sesi Ayır",
                        Color32::from_rgb(0xff, 0x00, 0x5d),
                    ))
                    .clicked()
                {
                    self.tl_extract_audio();
                }
                if ui
                    .add(tool_btn("\u{F000C} Sesi Sil", Color32::from_rgb(0x38, 0x62, 0x93)))
                    .clicked()
                {
                    self.tl_toggle_mute();
                }
                if ui.add(tool_btn("\u{F001E} Sil", theme::red())).clicked() {
                    self.tl_delete_selected();
                }
                if ui
                    .add(tool_btn(
                        "\u{F001C} Dışa Aktar",
                        Color32::from_rgb(0xd2, 0x99, 0x22),
                    ))
                    .clicked()
                {
                    self.tl_open_export();
                }
                if ui
                    .add(tool_btn(
                        "\u{F0025} Şekil/Görsel",
                        Color32::from_rgb(0x0d, 0x6e, 0xfd),
                    ))
                    .clicked()
                {
                    self.tl_new_asset();
                }
                if ui
                    .add(tool_btn("\u{F002F} Üst Katman", Color32::from_rgb(0x0d, 0x94, 0x88)))
                    .on_hover_text(
                        "Ana videonun üstüne ikinci/üçüncü video katmanı ekle (boyut ve konum ayarlanabilir)",
                    )
                    .clicked()
                {
                    self.tl_add_layer();
                }
                {
                    let (queued, cur) = self.proxy.activity();
                    let label = match (&cur, self.settings.proxy.enabled) {
                        (Some((_, p)), _) => format!("\u{F0030} Proxy %{}", (p * 100.0) as u32),
                        (None, true) if queued > 0 => format!("\u{F0030} Proxy ({queued})"),
                        (None, true) => "\u{F0030} Proxy \u{F0062}".to_string(),
                        (None, false) => "\u{F0030} Proxy".to_string(),
                    };
                    if ui
                        .add(tool_btn(&label, Color32::from_rgb(0x0e, 0x8a, 0x7d)))
                        .on_hover_text(
                            "Proxy video: önizlemeyi hızlandırır. Dışa aktarma her zaman orijinal kaliteyle yapılır.",
                        )
                        .clicked()
                    {
                        self.tl_proxy_open = !self.tl_proxy_open;
                    }
                }
                if ui
                    .add(tool_btn("Kütüphane", Color32::from_rgb(0x8b, 0x5c, 0xf6)))
                    .on_hover_text("Medya kütüphanesini aç (içe aktarılan videolar, sesler, görseller)")
                    .clicked()
                {
                    self.tl_tab = 5;
                }
            });
        });
    }

    pub fn tl_status_text(&self) -> String {
        self.timeline
            .status
            .lock()
            .map(|s| s.clone())
            .unwrap_or_default()
    }

    pub fn tl_set_status(&self, text: impl Into<String>) {
        if let Ok(mut s) = self.timeline.status.lock() {
            *s = text.into();
        }
    }

    // ------------------------------------------------------------ oynatma
    pub fn tl_toggle_play(&mut self, ctx: &egui::Context) {
        if self.timeline.playing {
            self.timeline.playing = false;
            self.timeline.last_tick = None;
            self.stop_preview_audio();
            self.tl_playing_clip = None;
            return;
        }
        if self.timeline.clips.is_empty() {
            self.info("Önce timeline'a bir video ekleyin.");
            return;
        }
        let max = self.timeline.duration();
        if self.timeline.playhead >= max - 0.05 {
            self.timeline.playhead = 0.0;
        }
        self.timeline.playing = true;
        self.timeline.last_tick = Some(Instant::now());
        self.tl_playing_clip = None;
        self.stop_preview_audio();
        ctx.request_repaint();
    }

    pub fn tl_stop_play(&mut self) {
        self.timeline.playing = false;
        self.timeline.last_tick = None;
        self.timeline.playhead = 0.0;
        self.stop_preview_audio();
        self.tl_playing_clip = None;
    }

    pub fn tl_seek(&mut self, pos: f64) {
        let dur = self.timeline.duration();
        self.timeline.playhead = pos.clamp(0.0, dur);
        self.timeline.last_tick = Some(Instant::now());
        self.stop_preview_audio();
        self.tl_playing_clip = None;
    }

    fn tl_play_tick(&mut self, ctx: &egui::Context) {
        if !self.timeline.playing {
            return;
        }
        let now = Instant::now();
        if let Some(last) = self.timeline.last_tick {
            let dt = now.duration_since(last).as_secs_f64().min(0.25);
            self.timeline.playhead += dt;
        }
        self.timeline.last_tick = Some(now);

        let max = self
            .timeline
            .clips
            .iter()
            .map(|c| c.timeline_end())
            .fold(0.0, f64::max);
        if max <= 0.0 || self.timeline.playhead >= max {
            self.timeline.playhead = max.max(0.0);
            self.timeline.playing = false;
            self.timeline.last_tick = None;
            self.stop_preview_audio();
            self.tl_playing_clip = None;
            ctx.request_repaint();
            return;
        }

        let active = self.timeline.clip_at(self.timeline.playhead).cloned();
        match active {
            Some(c) if !c.mute && self.tl_audio_on => {
                if self.tl_playing_clip != Some(c.uid) {
                    let rel =
                        ((self.timeline.playhead - c.timeline_start) * c.speed as f64).max(0.0);
                    self.start_preview_audio(&c, rel);
                    self.tl_playing_clip = Some(c.uid);
                }
            }
            _ => {
                if self.tl_playing_clip.is_some() {
                    self.stop_preview_audio();
                    self.tl_playing_clip = None;
                }
            }
        }
        ctx.request_repaint_after(Duration::from_millis(33));
    }

    // ------------------------------------------------------------ arka plan işleri
    pub fn poll_timeline_jobs(&mut self, ctx: &egui::Context) {
        self.tl_proxy_tick(ctx);
        while let Ok((uid, tkey, ehash, res)) = self.tl_layer_rx.try_recv() {
            self.tl_layer_busy.remove(&uid);
            match res {
                Ok(path) => {
                    if let Some(tex) = load_tex(ctx, &path, format!("tllayer_{uid}_{tkey}")) {
                        self.tl_layer_tex.insert(uid, (tkey, ehash, tex));
                    }
                    let _ = std::fs::remove_file(path);
                }
                Err(_) => {
                    if self.tl_layer_fail.len() > 400 {
                        self.tl_layer_fail.clear();
                    }
                    self.tl_layer_fail.insert((uid, tkey, ehash));
                }
            }
            ctx.request_repaint();
        }
        if !self.tl_layer_busy.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(60));
        }
        if self.tl_layer_tex.len() > self.timeline.layers.len() {
            let alive: std::collections::HashSet<Uid> =
                self.timeline.layers.iter().map(|c| c.uid).collect();
            self.tl_layer_tex.retain(|u, _| alive.contains(u));
        }
        if let Some(rx) = self.tl_preview_rx.take() {
            match rx.try_recv() {
                Ok((_uid, _tkey, res)) => {
                    self.tl_preview_busy = false;
                    if let Ok(path) = res {
                        let name = format!("tlprev_{}", util::stamp());
                        if let Some(tex) = load_tex(ctx, &path, name) {
                            self.timeline.preview_tex = Some(tex);
                        }
                        let _ = std::fs::remove_file(path);
                    }
                    ctx.request_repaint();
                }
                Err(mpsc::TryRecvError::Empty) => {
                    self.tl_preview_rx = Some(rx);
                    ctx.request_repaint_after(Duration::from_millis(100));
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.tl_preview_busy = false;
                }
            }
        }

        if let Some(rx) = self.tl_fx_rx.take() {
            match rx.try_recv() {
                Ok((hash, res, hist)) => {
                    self.tl_fx_busy = false;
                    let current = self.timeline.effects_key.map(|(_, h)| h);
                    if current == Some(hash) {
                        if hist.is_some() {
                            self.tl_hist = hist;
                        }
                        if let Ok(path) = res {
                            let name = format!("tlfx_{}", util::stamp());
                            if let Some(tex) = load_tex(ctx, &path, name) {
                                self.timeline.effects_tex = Some(tex);
                            }
                            let _ = std::fs::remove_file(path);
                        }
                    }
                    ctx.request_repaint();
                }
                Err(mpsc::TryRecvError::Empty) => {
                    self.tl_fx_rx = Some(rx);
                    ctx.request_repaint_after(Duration::from_millis(120));
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.tl_fx_busy = false;
                }
            }
        }
    }

    // ------------------------------------------------------------ proje kaydet / aç
    /// Timeline'ı (klipler, kırpmalar, geçişler, efektler, metin, şekil, ses...) .aptproj olarak kaydeder.
    pub fn tl_save_project(&mut self, save_as: bool) {
        let path = match (&self.timeline.project_path, save_as) {
            (Some(p), false) => p.clone(),
            _ => {
                let default_name = self
                    .timeline
                    .project_path
                    .as_deref()
                    .map(|p| util::basename(p))
                    .unwrap_or_else(|| {
                        format!(
                            "timeline_{}.{}",
                            chrono::Local::now().format("%Y%m%d_%H%M%S"),
                            crate::timeline::PROJECT_EXT
                        )
                    });
                let Some(f) = rfd::FileDialog::new()
                    .set_title("Timeline Projesini Kaydet")
                    .set_directory(&self.settings.recorder.output_dir)
                    .set_file_name(default_name)
                    .add_filter("ScreenCraft Projesi", &[crate::timeline::PROJECT_EXT])
                    .save_file()
                else {
                    return;
                };
                let mut p = f.to_string_lossy().to_string();
                if !p
                    .to_lowercase()
                    .ends_with(&format!(".{}", crate::timeline::PROJECT_EXT))
                {
                    p.push('.');
                    p.push_str(crate::timeline::PROJECT_EXT);
                }
                p
            }
        };
        match self.timeline.save_project(&path) {
            Ok(()) => self.tl_set_status(format!("\u{F0062} Proje kaydedildi: {}", util::basename(&path))),
            Err(e) => self.error(format!("Proje kaydedilemedi:\n{e}")),
        }
    }

    /// Kaydedilmiş projeyi açar; kaydedilmemiş değişiklik varsa önce sorar.
    pub fn tl_open_project(&mut self, ctx: &egui::Context) {
        if self.timeline.is_dirty() {
            self.tl_pending = Some(TlPending::OpenProject);
            return;
        }
        self.tl_open_project_force(ctx);
    }

    /// Dosya seçtirip projeyi açar; tüm timeline durumu geri yüklenir.
    pub fn tl_open_project_force(&mut self, ctx: &egui::Context) {
        let Some(f) = rfd::FileDialog::new()
            .set_title("Timeline Projesi Aç")
            .set_directory(&self.settings.recorder.output_dir)
            .add_filter("ScreenCraft Projesi", &[crate::timeline::PROJECT_EXT])
            .pick_file()
        else {
            return;
        };
        let path = f.to_string_lossy().to_string();
        match self.timeline.load_project(&path) {
            Ok(missing) => {
                self.timeline.regenerate_thumbs(ctx);
                if missing.is_empty() {
                    self.tl_set_status(format!("\u{F0062} Proje açıldı: {}", util::basename(&path)));
                } else {
                    let list = missing
                        .iter()
                        .take(8)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("\n");
                    self.tl_set_status(format!(
                        "\u{F0061} Proje açıldı, {} dosya bulunamadı.",
                        missing.len()
                    ));
                    self.error(format!(
                        "Proje açıldı ancak aşağıdaki dosyalar bulunamadı (taşınmış veya silinmiş olabilir):\n{list}"
                    ));
                }
                ctx.request_repaint();
            }
            Err(e) => self.error(format!("Proje açılamadı:\n{e}")),
        }
    }

    // ------------------------------------------------------------ otomatik kayıt / uyarılar
    /// Kapatma isteğini denetler ve kaydedilmemiş timeline'ı periyodik olarak otomatik kaydeder.
    pub fn tl_housekeeping(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.tl_allow_close {
            if self.timeline.is_dirty() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.tl_pending = Some(TlPending::Close);
            } else if !self.recover_prompt {
                self.timeline.remove_autosave();
            }
        }
        // Geri al geçmişi: fare bırakılınca / yazı alanından çıkılınca değişiklikleri tek adım olarak işle
        let busy = ctx.input(|i| i.pointer.any_down())
            || self.tl_drag.is_some()
            || ctx.wants_keyboard_input();
        if !busy {
            let due = self
                .timeline
                .history
                .last_check
                .map(|t| t.elapsed() >= Duration::from_millis(120))
                .unwrap_or(true);
            if due {
                self.timeline.history.last_check = Some(Instant::now());
                self.timeline.history_commit();
            } else {
                ctx.request_repaint_after(Duration::from_millis(150));
            }
        }
        if self.recover_prompt {
            return;
        }
        let due = self
            .tl_last_autosave
            .map(|t| t.elapsed() >= Duration::from_secs(30))
            .unwrap_or(true);
        if due {
            self.tl_last_autosave = Some(Instant::now());
            if self.timeline.is_dirty() {
                let _ = self.timeline.autosave();
            } else if self.timeline.autosaved_snapshot.is_empty() {
                // temiz durumda eski kurtarma dosyası kalmasın
                if util::autosave_path().exists() {
                    self.timeline.remove_autosave();
                }
            } else {
                self.timeline.remove_autosave();
            }
        }
        ctx.request_repaint_after(Duration::from_secs(30));
    }

    /// Kurtarma ve "kaydedilmemiş değişiklikler" pencereleri.
    pub fn tl_unsaved_dialogs(&mut self, ctx: &egui::Context) {
        if self.recover_prompt {
            let mut act = 0;
            egui::Window::new("\u{F006F} Kurtarılan Timeline")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(
                        "Önceki oturumdan kaydedilmemiş bir timeline otomatik kaydı bulundu.\nGeri yüklemek ister misiniz?",
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.add(primary_button("\u{F006D}  Geri Yükle")).clicked() {
                            act = 1;
                        }
                        if ui.add(danger_button("\u{F001E}  Sil")).clicked() {
                            act = 2;
                        }
                    });
                });
            match act {
                1 => {
                    let path = util::autosave_path().to_string_lossy().to_string();
                    match self.timeline.load_project(&path) {
                        Ok(missing) => {
                            // kullanıcı projesine bağla; içerik kaydedilmemiş sayılır
                            self.timeline.project_path = self.timeline.recovered_source.take();
                            self.timeline.saved_snapshot.clear();
                            self.timeline.regenerate_thumbs(ctx);
                            self.nav = Nav::Timeline;
                            if missing.is_empty() {
                                self.tl_set_status("\u{F0062} Otomatik kayıt geri yüklendi.");
                            } else {
                                self.error(format!(
                                    "Geri yüklendi ancak {} dosya bulunamadı.",
                                    missing.len()
                                ));
                            }
                        }
                        Err(e) => self.error(format!("Otomatik kayıt okunamadı:\n{e}")),
                    }
                    self.recover_prompt = false;
                }
                2 => {
                    self.timeline.remove_autosave();
                    self.recover_prompt = false;
                }
                _ => {}
            }
            return;
        }

        let Some(pending) = self.tl_pending else {
            return;
        };
        let (title, text, save_label, discard_label) = match pending {
            TlPending::OpenProject => (
                "Kaydedilmemiş Değişiklikler",
                "Timeline'da kaydedilmemiş değişiklikler var.\nBaşka bir proje açmadan önce kaydetmek ister misiniz?",
                "\u{F001A}  Kaydet ve Aç",
                "Kaydetmeden Aç",
            ),
            TlPending::NewProject => (
                "Kaydedilmemiş Değişiklikler",
                "Timeline'da kaydedilmemiş değişiklikler var.\nYeni proje açmadan önce kaydetmek ister misiniz?",
                "\u{F001A}  Kaydet ve Yeni Aç",
                "Kaydetmeden Yeni Aç",
            ),
            TlPending::Close => (
                "Kaydedilmemiş Değişiklikler",
                "Timeline'da kaydedilmemiş değişiklikler var.\nÇıkmadan önce kaydetmek ister misiniz?",
                "\u{F001A}  Kaydet ve Çık",
                "Kaydetmeden Çık",
            ),
        };
        let mut act = 0;
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(text);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.add(primary_button(save_label)).clicked() {
                        act = 1;
                    }
                    if ui.add(danger_button(discard_label)).clicked() {
                        act = 2;
                    }
                    if ui.add(secondary_button("İptal")).clicked() {
                        act = 3;
                    }
                });
            });
        match act {
            1 => {
                self.tl_save_project(false);
                if !self.timeline.is_dirty() {
                    self.tl_pending = None;
                    self.tl_finish_pending(pending, ctx);
                }
            }
            2 => {
                self.tl_pending = None;
                self.tl_finish_pending(pending, ctx);
            }
            3 => self.tl_pending = None,
            _ => {}
        }
    }

    fn tl_finish_pending(&mut self, pending: TlPending, ctx: &egui::Context) {
        match pending {
            TlPending::OpenProject => self.tl_open_project_force(ctx),
            TlPending::NewProject => self.tl_new_project_force(ctx),
            TlPending::Close => {
                self.timeline.remove_autosave();
                self.tl_allow_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    // ------------------------------------------------------------ içe aktarma / eylemler
    pub fn tl_import_videos(&mut self, ctx: &egui::Context) {
        let files = rfd::FileDialog::new()
            .set_title("Video Seç")
            .add_filter(
                "Video Dosyaları",
                &["mp4", "avi", "mkv", "mov", "webm", "flv", "m4v", "wmv"],
            )
            .pick_files()
            .unwrap_or_default();
        if files.is_empty() {
            return;
        }
        let mut added = 0usize;
        for f in files {
            let path = f.to_string_lossy().to_string();
            if util::duration(&path) <= 0.05 {
                self.error(format!("Süre okunamadı:\n{path}"));
                continue;
            }
            let _ = self.timeline.add_to_library(&path);
            self.timeline.add_clip(path);
            added += 1;
        }
        if added > 0 {
            self.timeline.regenerate_thumbs(ctx);
            self.tl_set_status(format!("\u{F0062} {added} video timeline'a eklendi."));
        }
    }

    pub fn tl_import_audio(&mut self) {
        if let Some(f) = rfd::FileDialog::new()
            .set_title("Ses Dosyası Seç")
            .add_filter(
                "Ses Dosyaları",
                &["mp3", "wav", "aac", "ogg", "flac", "m4a", "opus", "wma"],
            )
            .pick_file()
        {
            let path = f.to_string_lossy().to_string();
            let d = util::duration(&path);
            if d <= 0.05 {
                self.error("Ses dosyasının süresi okunamadı.");
                return;
            }
            let start = self
                .timeline
                .audios
                .iter()
                .map(|a| a.start_time + a.clip_duration())
                .fold(0.0, f64::max);
            let _ = self.timeline.add_to_library(&path);
            let uid = self.timeline.add_audio(path);
            if let Some(a) = self.timeline.audios.iter_mut().find(|a| a.uid == uid) {
                a.start_time = start;
            }
            self.tl_set_status("\u{F0062} Ses dosyası timeline'a eklendi.");
        }
    }

    pub fn tl_new_text(&mut self) {
        let mut ed = crate::timeline::TextEditorState::new();
        ed.ov.start_time = self.timeline.playhead;
        ed.ov.end_time = self.timeline.playhead + 5.0;
        self.timeline.text_editor = Some(ed);
    }

    /// Seçilen videoyu oynatma kafasından başlayarak bir üst video katmanına ekler.
    pub fn tl_add_layer(&mut self) {
        if self.timeline.clips.is_empty() {
            self.info("Önce ana hatta (en alttaki video satırı) bir video ekleyin; üst katmanlar onun üzerine biner.");
            return;
        }
        let Some(paths) = rfd::FileDialog::new()
            .set_title("Üst katman videosu seç")
            .add_filter("Video", &["mp4", "mov", "mkv", "avi", "webm", "m4v"])
            .pick_files()
        else {
            return;
        };
        let ph = self.timeline.playhead;
        let mut n = 0;
        for p in paths {
            self.timeline.add_layer(p.to_string_lossy().to_string(), ph);
            n += 1;
        }
        self.tl_tab = 0;
        self.tl_set_status(format!(
            "\u{F0062} {n} üst katman eklendi. Önizlemede sürükleyerek konumlandırın."
        ));
    }

    /// Yeni alt yazı: varsa mevcut alt yazı stilini kullanır.
    pub fn tl_new_subtitle(&mut self) {
        let mut ed = crate::timeline::TextEditorState::new_subtitle(self.timeline.playhead);
        if let Some(first) = self.timeline.texts.iter().find(|t| t.subtitle) {
            ed.ov.copy_style_from(first);
        }
        self.timeline.text_editor = Some(ed);
    }

    /// SRT / VTT dosyasından alt yazıları içe aktarır. Bir klip seçiliyse zamanlar o klibin
    /// başlangıcına göre kaydırılır.
    pub fn tl_import_srt(&mut self) {
        let Some(f) = rfd::FileDialog::new()
            .set_title("Alt Yazı Dosyası Seç")
            .add_filter("Alt yazı", &["srt", "vtt"])
            .pick_file()
        else {
            return;
        };
        let bytes = match std::fs::read(&f) {
            Ok(b) => b,
            Err(e) => {
                self.error(format!("Dosya okunamadı:\n{e}"));
                return;
            }
        };
        let entries = crate::textfx::parse_srt(&crate::textfx::decode_text(&bytes));
        if entries.is_empty() {
            self.error("Dosyada geçerli alt yazı satırı bulunamadı.");
            return;
        }
        let offset = self
            .timeline
            .selected_clip()
            .map(|c| c.timeline_start)
            .unwrap_or(0.0);
        let template = self
            .timeline
            .texts
            .iter()
            .find(|t| t.subtitle)
            .cloned()
            .unwrap_or_else(|| {
                let mut t = TextOverlay::new(0);
                t.apply_subtitle_style();
                t
            });
        let n = entries.len();
        for (st, en, text) in entries {
            let mut ov = TextOverlay::new(0);
            ov.copy_style_from(&template);
            ov.subtitle = true;
            ov.text = text;
            ov.start_time = st + offset;
            ov.end_time = en + offset;
            self.timeline.add_text(ov);
        }
        self.timeline.selected = Selection::None;
        self.tl_tab = 1;
        self.tl_set_status(format!(
            "\u{F0062} {n} alt yazı içe aktarıldı{}.",
            if offset > 0.0 {
                format!(" (seçili klibin başlangıcına göre, +{offset:.1} sn)")
            } else {
                String::new()
            }
        ));
    }

    /// Alt yazıları (subtitle işaretli metinler) SRT olarak kaydeder.
    pub fn tl_export_srt(&mut self) {
        let mut subs: Vec<&TextOverlay> =
            self.timeline.texts.iter().filter(|t| t.subtitle).collect();
        if subs.is_empty() {
            self.info(
                "Dışa aktarılacak alt yazı yok. Önce alt yazı ekleyin veya bir SRT içe aktarın.",
            );
            return;
        }
        subs.sort_by(|a, b| {
            a.start_time
                .partial_cmp(&b.start_time)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let entries: Vec<(f64, f64, String)> = subs
            .iter()
            .map(|t| (t.start_time, t.end_time, t.text.clone()))
            .collect();
        let Some(out) = rfd::FileDialog::new()
            .set_title("Alt Yazıyı SRT Olarak Kaydet")
            .set_directory(&self.settings.recorder.output_dir)
            .set_file_name("altyazi.srt")
            .add_filter("SubRip", &["srt"])
            .save_file()
        else {
            return;
        };
        match std::fs::write(&out, crate::textfx::format_srt(&entries)) {
            Ok(()) => self.tl_set_status(format!(
                "\u{F0062} {} alt yazı kaydedildi: {}",
                entries.len(),
                util::basename(&out.to_string_lossy())
            )),
            Err(e) => self.error(format!("SRT kaydedilemedi:\n{e}")),
        }
    }

    /// Seçili alt yazının stilini tüm alt yazılara uygular.
    pub fn tl_apply_subtitle_style_all(&mut self, uid: Uid) {
        let Some(src) = self.timeline.texts.iter().find(|t| t.uid == uid).cloned() else {
            return;
        };
        let mut n = 0;
        for t in self.timeline.texts.iter_mut().filter(|t| t.subtitle) {
            t.copy_style_from(&src);
            n += 1;
        }
        self.tl_set_status(format!("\u{F0062} Stil {n} alt yazıya uygulandı."));
    }

    pub fn tl_new_asset(&mut self) {
        self.timeline.asset_editor = Some(crate::timeline::AssetEditorState::new());
    }

    pub fn tl_split(&mut self) {
        match self.timeline.selected {
            Selection::Clip(_) | Selection::Audio(_) | Selection::Layer(_) => {
                self.timeline.split_selected();
                self.tl_set_status("\u{F0062} Seçili öğe oynatma kafasından bölündü.");
            }
            _ => self.info("Önce timeline'dan bir video veya ses seçin."),
        }
    }

    /// Son timeline değişikliğini geri alır.
    pub fn tl_undo(&mut self, ctx: &egui::Context) {
        if self.timeline.undo() {
            self.after_history_change(ctx);
            self.tl_set_status("\u{F006D} Geri alındı.");
        } else {
            self.tl_set_status("Geri alınacak işlem yok.");
        }
    }

    /// Geri alınan değişikliği yeniden uygular.
    pub fn tl_redo(&mut self, ctx: &egui::Context) {
        if self.timeline.redo() {
            self.after_history_change(ctx);
            self.tl_set_status("\u{F006E} Yinelendi.");
        } else {
            self.tl_set_status("Yinelenecek işlem yok.");
        }
    }

    fn after_history_change(&mut self, ctx: &egui::Context) {
        self.tl_playing_clip = None;
        self.stop_preview_audio();
        self.tl_drag = None;
        self.timeline.regenerate_thumbs(ctx);
        ctx.request_repaint();
    }

    pub fn tl_delete_selected(&mut self) {
        if self.timeline.selected == Selection::None {
            self.info("Önce timeline'dan bir öğe seçin.");
            return;
        }
        self.timeline.delete_selected();
        self.tl_playing_clip = None;
        self.stop_preview_audio();
        self.tl_set_status("\u{F001E} Seçili öğe silindi.");
    }

    pub fn tl_toggle_mute(&mut self) {
        let uid = match self.timeline.selected {
            Selection::Clip(u) | Selection::Layer(u) => u,
            _ => {
                self.info("Önce timeline'dan bir video klip seçin.");
                return;
            }
        };
        let Some(c) = self.timeline.clip_any_mut(uid) else {
            return;
        };
        c.mute = !c.mute;
        let muted = c.mute;
        self.tl_set_status(if muted {
            "\u{F000C} Klip sesi dışa aktarmada kapatıldı."
        } else {
            "\u{F000A} Klip sesi yeniden açıldı."
        });
    }

    /// Seçili videonun (ana hat veya üst katman) sesini ayırır: kırpma ve hız uygulanmış
    /// bir .m4a dosyası üretir, ses hattına videoyla aynı zamandan başlayarak ekler ve
    /// videonun kendi sesini kapatır (çift ses olmasın).
    pub fn tl_extract_audio(&mut self) {
        let uid = match self.timeline.selected {
            Selection::Clip(u) | Selection::Layer(u) => u,
            _ => {
                self.info("Önce timeline'dan bir video klip seçin.");
                return;
            }
        };
        let Some(c) = self.timeline.clip_any(uid).cloned() else {
            self.info("Önce timeline'dan bir video klip seçin.");
            return;
        };
        if !util::has_audio(&c.path) {
            self.info("Bu videoda ses akışı yok.");
            return;
        }
        let dir = self.settings.recorder.output_dir.clone();
        let _ = std::fs::create_dir_all(&dir);
        let stem = Path::new(&c.path)
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "ses".into());
        let out = Path::new(&dir)
            .join(format!("{stem}_ses_{}.m4a", util::stamp()))
            .to_string_lossy()
            .to_string();
        let mut args: Vec<String> = vec![
            "-y".into(),
            "-ss".into(),
            format!("{:.3}", c.trim_start),
            "-t".into(),
            format!("{:.3}", (c.trim_end - c.trim_start).max(0.01)),
            "-i".into(),
            c.path.clone(),
            "-vn".into(),
            "-map".into(),
            "0:a:0".into(),
        ];
        let af = timeline::atempo_chain(c.speed.max(0.01) as f64);
        if !af.is_empty() {
            args.extend(["-af".into(), af.join(",")]);
        }
        args.extend([
            "-c:a".into(),
            "aac".into(),
            "-b:a".into(),
            "192k".into(),
            out.clone(),
        ]);
        if let Err(e) = util::ffmpeg_ok(&args) {
            self.info(format!("Ses ayrılamadı:\n{e}"));
            return;
        }
        let aid = self.timeline.add_audio(out.clone());
        if let Some(a) = self.timeline.audios.iter_mut().find(|a| a.uid == aid) {
            a.start_time = c.timeline_start;
        }
        if let Some(cl) = self.timeline.clip_any_mut(uid) {
            cl.mute = true;
        }
        self.tl_tab = 2;
        self.tl_set_status(format!(
            "\u{F0062} Ses ayrıldı, ses hattına eklendi ve videonun sesi kapatıldı: {}",
            util::basename(&out)
        ));
    }

    pub fn tl_open_export(&mut self) {
        if self.timeline.clips.is_empty() {
            self.info("Timeline'a en az bir video ekleyin.");
            return;
        }
        if self.tl_export_out.trim().is_empty() {
            let dir = self
                .settings
                .recorder
                .output_dir
                .trim_end_matches(['/', '\\']);
            self.tl_export_out = format!("{dir}/timeline_{}.mp4", util::stamp());
        }
        self.tl_export_open = true;
    }

    pub fn open_transition_for_selected(&mut self) {
        let pairs = self.timeline.sorted_pairs();
        if pairs.is_empty() {
            self.info("Geçiş eklemek için timeline'da en az iki video olmalı.");
            return;
        }
        let mut pair = pairs[0];
        if let Selection::Clip(uid) = self.timeline.selected {
            if let Some(p) = pairs.iter().find(|(a, b)| *a == uid || *b == uid) {
                pair = *p;
            }
        }
        self.timeline.transition_pair = Some(pair);
        let t = self.timeline.transition(pair.0, pair.1);
        self.timeline.transition_dur = t.duration as f32;
        self.timeline.transition_sel = TRANSITIONS
            .iter()
            .position(|(_, f, _, _)| *f == t.effect)
            .unwrap_or(0);
    }
}

fn tool_btn(text: &str, fill: Color32) -> egui::Button<'static> {
    egui::Button::new(
        RichText::new(text.to_string())
            .size(12.0)
            .strong()
            .color(Color32::WHITE),
    )
    .fill(fill)
    .corner_radius(7)
    .min_size(egui::vec2(0.0, 30.0))
}

impl App {
    // ------------------------------------------------------------ zaman çizelgesi
    fn tl_timeline_canvas(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let dur = self.timeline.duration().max(10.0);
        let pps = self.timeline.px_per_sec.max(4.0);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("\u{F002E} Timeline")
                    .size(13.0)
                    .strong()
                    .color(theme::txt()),
            );
            ui.checkbox(&mut self.timeline.snap, "Mıknatıs")
                .on_hover_text("Sürüklerken klip/metin kenarlarına ve imlece yapışır");
            ui.checkbox(&mut self.timeline.ripple, "Ripple silme")
                .on_hover_text(
                    "Bir klibi silince arkadaki klipler (ve üst katmanlar) otomatik kayar",
                );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(secondary_button("\u{F0065}"))
                    .on_hover_text("Yakınlaştır")
                    .clicked()
                {
                    self.timeline.px_per_sec = (pps * 1.5).min(300.0);
                }
                if ui
                    .add(secondary_button("\u{F0066}"))
                    .on_hover_text("Uzaklaştır")
                    .clicked()
                {
                    self.timeline.px_per_sec = (pps / 1.5).max(8.0);
                }
                ui.label(RichText::new("Zoom:").size(11.0).color(theme::txt2()));
            });
        });

        let clips = self.timeline.sorted_clips();
        let audios = self.timeline.audios.clone();
        let texts = self.timeline.texts.clone();
        let assets = self.timeline.assets.clone();
        let layers = self.timeline.layers.clone();
        let transitions = self.timeline.transitions.clone();
        let thumbs: Vec<(Uid, egui::TextureHandle)> = self
            .timeline
            .thumbs
            .iter()
            .map(|(u, t)| (*u, t.clone()))
            .collect();
        let selected = self.timeline.selected;
        let playhead = self.timeline.playhead;
        let snap_guide = self.timeline.snap_guide;

        theme::card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("Katmanlar:").size(11.0).color(theme::txt2()));
                for (flag, name, n, tip) in [
                    (&TEXT_OPEN, "Metin", timeline::TEXT_ROWS, "Metin satırlarını (T1–T4) aşağı doğru aç / kapat"),
                    (&ASSET_OPEN, "Şekil", timeline::ASSET_ROWS, "Şekil/görsel satırlarını (S1–S4) aşağı doğru aç / kapat"),
                    (&LAYER_OPEN, "Video", timeline::LAYER_COUNT, "Üst video katmanlarını (V2–V4) aşağı doğru aç / kapat"),
                ] {
                    let open = flag.load(std::sync::atomic::Ordering::Relaxed);
                    let arrow = if open { "v" } else { ">" };
                    if ui
                        .selectable_label(open, format!("{arrow} {name} ({n})"))
                        .on_hover_text(tip)
                        .clicked()
                    {
                        flag.store(!open, std::sync::atomic::Ordering::Relaxed);
                    }
                }
            });
            egui::ScrollArea::horizontal()
                .id_salt("tl_canvas_scroll")
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    let total_w = (dur as f32 * pps + 160.0).max(ui.available_width());
                    let (rect, resp) = ui.allocate_exact_size(
                        egui::vec2(total_w, tl_height()),
                        egui::Sense::click_and_drag(),
                    );
                    let p = ui.painter_at(rect);
                    p.rect_filled(rect, 3.0, Color32::from_rgb(0x0d, 0x11, 0x17));

                    let row_bg = |p: &egui::Painter, y: f32, h: f32, c: Color32| {
                        p.rect_filled(
                            egui::Rect::from_min_size(
                                egui::pos2(rect.left(), rect.top() + y),
                                egui::vec2(rect.width(), h),
                            ),
                            0.0,
                            c,
                        );
                    };
                    row_bg(&p, 0.0, 22.0, Color32::from_rgb(0x1c, 0x21, 0x28));
                    row_bg(
                        &p,
                        ROW_CLIP_Y,
                        ROW_CLIP_H,
                        Color32::from_rgb(0x0d, 0x11, 0x17),
                    );
                    row_bg(
                        &p,
                        ROW_AUDIO_Y,
                        ROW_AUDIO_H,
                        Color32::from_rgb(0x0a, 0x1a, 0x15),
                    );
                    for r in 0..text_shown() {
                        let y = text_row_y(r);
                        row_bg(&p, y, ROW_TEXT_H, Color32::from_rgb(0x1a, 0x15, 0x0a));
                        p.text(
                            egui::pos2(rect.left() + 3.0, rect.top() + y + 5.0),
                            egui::Align2::LEFT_TOP,
                            format!("T{}", r + 1),
                            egui::FontId::proportional(9.0),
                            Color32::from_white_alpha(70),
                        );
                    }
                    for r in 0..asset_shown() {
                        let y = asset_row_y(r);
                        row_bg(&p, y, ROW_ASSET_H, Color32::from_rgb(0x0a, 0x0a, 0x1a));
                        p.text(
                            egui::pos2(rect.left() + 3.0, rect.top() + y + 5.0),
                            egui::Align2::LEFT_TOP,
                            format!("S{}", r + 1),
                            egui::FontId::proportional(9.0),
                            Color32::from_white_alpha(70),
                        );
                    }
                    for tr in 0..layer_shown() {
                        let y = layer_y0() + tr as f32 * ROW_LAYER_STEP;
                        row_bg(&p, y, ROW_LAYER_H, Color32::from_rgb(0x0b, 0x17, 0x17));
                        p.text(
                            egui::pos2(rect.left() + 3.0, rect.top() + y + 5.0),
                            egui::Align2::LEFT_TOP,
                            format!("V{}", tr + 2),
                            egui::FontId::proportional(9.0),
                            Color32::from_white_alpha(70),
                        );
                    }

                    for y in [
                        ROW_CLIP_Y,
                        ROW_AUDIO_Y,
                        ROW_TEXT_Y,
                        asset_y0() - 2.0,
                        layer_y0() - 2.0,
                    ] {
                        p.line_segment(
                            [
                                egui::pos2(rect.left(), rect.top() + y),
                                egui::pos2(rect.right(), rect.top() + y),
                            ],
                            egui::Stroke::new(1.0_f32, theme::border()),
                        );
                    }

                    // Cetvel
                    let step = [0.5f64, 1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0, 120.0, 300.0]
                        .iter()
                        .copied()
                        .find(|s| *s as f32 * pps >= 58.0)
                        .unwrap_or(600.0);
                    let mut s = 0.0f64;
                    while s <= dur + step {
                        let x = rect.left() + s as f32 * pps;
                        p.line_segment(
                            [
                                egui::pos2(x, rect.top() + 15.0),
                                egui::pos2(x, rect.top() + 22.0),
                            ],
                            egui::Stroke::new(1.0_f32, theme::border()),
                        );
                        p.text(
                            egui::pos2(x + 2.0, rect.top() + 2.0),
                            egui::Align2::LEFT_TOP,
                            util::mmss(s),
                            egui::FontId::proportional(9.0),
                            theme::txt2(),
                        );
                        s += step;
                    }

                    // Video klipleri
                    let palette = [
                        theme::accent2(),
                        theme::purple(),
                        Color32::from_rgb(0x2d, 0x6a, 0x4f),
                        Color32::from_rgb(0x6a, 0x2d, 0x4f),
                        Color32::from_rgb(0x4f, 0x6a, 0x2d),
                        Color32::from_rgb(0x6a, 0x4f, 0x2d),
                    ];
                    for (i, c) in clips.iter().enumerate() {
                        let x0 = rect.left() + c.timeline_start as f32 * pps;
                        let x1 = rect.left() + c.timeline_end() as f32 * pps;
                        let r = egui::Rect::from_min_size(
                            egui::pos2(x0, rect.top() + ROW_CLIP_Y),
                            egui::vec2((x1 - x0).max(2.0), ROW_CLIP_H),
                        );
                        let is_sel = selected == Selection::Clip(c.uid);
                        p.rect_filled(r, 3.0, palette[i % palette.len()]);
                        p.rect_stroke(
                            r,
                            3.0,
                            egui::Stroke::new(
                                if is_sel { 2.0 } else { 1.0_f32 },
                                if is_sel {
                                    Color32::WHITE
                                } else {
                                    theme::border()
                                },
                            ),
                            egui::StrokeKind::Inside,
                        );
                        let mut tx = x0 + 5.0;
                        if let Some((_, tex)) = thumbs.iter().find(|(u, _)| *u == c.uid) {
                            let tw = 36.0f32.min((x1 - x0 - 10.0).max(0.0));
                            if tw > 6.0 {
                                let tr = egui::Rect::from_min_size(
                                    egui::pos2(x0 + 4.0, rect.top() + ROW_CLIP_Y + 9.0),
                                    egui::vec2(tw, tw * 0.75),
                                );
                                p.image(
                                    tex.id(),
                                    tr,
                                    egui::Rect::from_min_max(
                                        egui::pos2(0.0, 0.0),
                                        egui::pos2(1.0, 1.0),
                                    ),
                                    Color32::WHITE,
                                );
                                tx = x0 + 4.0 + tw + 4.0;
                            }
                        }
                        let mut label = util::shorten(&c.name, 18);
                        if c.mute {
                            label = format!("\u{F000C} {label}");
                        }
                        p.text(
                            egui::pos2(tx, rect.top() + ROW_CLIP_Y + 3.0),
                            egui::Align2::LEFT_TOP,
                            label,
                            egui::FontId::proportional(9.5),
                            Color32::WHITE,
                        );
                        p.text(
                            egui::pos2(tx, rect.top() + ROW_CLIP_Y + 18.0),
                            egui::Align2::LEFT_TOP,
                            format!(
                                "{}{}",
                                util::mmss(c.clip_duration()),
                                if (c.speed - 1.0).abs() > 0.001 {
                                    format!("   {}×", c.speed)
                                } else {
                                    String::new()
                                }
                            ),
                            egui::FontId::proportional(9.0),
                            Color32::from_rgb(0xc8, 0xd0, 0xda),
                        );
                        if c.scale_w > 0 && c.scale_h > 0 {
                            p.text(
                                egui::pos2(tx, rect.top() + ROW_CLIP_Y + 32.0),
                                egui::Align2::LEFT_TOP,
                                format!("\u{F0081} {}×{}", c.scale_w, c.scale_h),
                                egui::FontId::proportional(8.0),
                                Color32::from_rgb(0xc8, 0xd0, 0xda),
                            );
                        }
                        let hc = if is_sel {
                            Color32::WHITE
                        } else {
                            Color32::from_rgb(0x88, 0x88, 0x88)
                        };
                        p.rect_filled(
                            egui::Rect::from_min_size(
                                egui::pos2(x0, rect.top() + ROW_CLIP_Y),
                                egui::vec2(6.0, ROW_CLIP_H),
                            ),
                            0.0,
                            hc,
                        );
                        p.rect_filled(
                            egui::Rect::from_min_size(
                                egui::pos2((x1 - 6.0).max(x0), rect.top() + ROW_CLIP_Y),
                                egui::vec2(6.0, ROW_CLIP_H),
                            ),
                            0.0,
                            hc,
                        );
                    }

                    // Geçiş işaretleri
                    for w in clips.windows(2) {
                        let a = &w[0];
                        let b = &w[1];
                        let jx = rect.left() + a.timeline_end() as f32 * pps;
                        let t = transitions
                            .get(&(a.uid, b.uid))
                            .cloned()
                            .unwrap_or_else(Transition::cut);
                        let mid = rect.top() + ROW_CLIP_Y + ROW_CLIP_H * 0.5;
                        if t.is_cut() {
                            let mut yy = rect.top() + ROW_CLIP_Y + 4.0;
                            while yy < rect.top() + ROW_CLIP_Y + ROW_CLIP_H - 4.0 {
                                p.line_segment(
                                    [
                                        egui::pos2(jx, yy),
                                        egui::pos2(
                                            jx,
                                            (yy + 4.0)
                                                .min(rect.top() + ROW_CLIP_Y + ROW_CLIP_H - 4.0),
                                        ),
                                    ],
                                    egui::Stroke::new(1.5_f32, Color32::from_white_alpha(160)),
                                );
                                yy += 8.0;
                            }
                        } else {
                            let r = 9.0;
                            let pts = vec![
                                egui::pos2(jx, mid - r),
                                egui::pos2(jx + r, mid),
                                egui::pos2(jx, mid + r),
                                egui::pos2(jx - r, mid),
                            ];
                            p.add(egui::Shape::convex_polygon(
                                pts,
                                Color32::from_rgb(0xf5, 0x9e, 0x0b),
                                egui::Stroke::new(1.0_f32, Color32::WHITE),
                            ));
                            p.text(
                                egui::pos2(jx, mid - 2.0),
                                egui::Align2::CENTER_CENTER,
                                "",
                                egui::FontId::proportional(8.0),
                                Color32::BLACK,
                            );
                            p.text(
                                egui::pos2(jx, rect.top() + ROW_CLIP_Y + ROW_CLIP_H + 1.0),
                                egui::Align2::CENTER_TOP,
                                format!("{:.1}s", t.duration),
                                egui::FontId::proportional(8.0),
                                Color32::from_rgb(0xf5, 0x9e, 0x0b),
                            );
                        }
                    }

                    // Ses katmanları
                    for a in &audios {
                        let x0 = rect.left() + a.start_time as f32 * pps;
                        let x1 = x0 + a.clip_duration() as f32 * pps;
                        let r = egui::Rect::from_min_size(
                            egui::pos2(x0, rect.top() + ROW_AUDIO_Y),
                            egui::vec2((x1 - x0).max(2.0), ROW_AUDIO_H),
                        );
                        let is_sel = selected == Selection::Audio(a.uid);
                        p.rect_filled(r, 2.0, Color32::from_rgb(0x2d, 0x6a, 0x4f));
                        p.rect_stroke(
                            r,
                            2.0,
                            egui::Stroke::new(
                                if is_sel { 2.0 } else { 1.0_f32 },
                                if is_sel {
                                    Color32::WHITE
                                } else {
                                    theme::border()
                                },
                            ),
                            egui::StrokeKind::Inside,
                        );
                        p.text(
                            egui::pos2(x0 + 4.0, rect.top() + ROW_AUDIO_Y + 4.0),
                            egui::Align2::LEFT_TOP,
                            format!(
                                "\u{F0021} {}  {:.1}→{:.1}s",
                                util::shorten(&a.name, 18),
                                a.trim_start,
                                a.trim_end
                            ),
                            egui::FontId::proportional(8.5),
                            Color32::WHITE,
                        );
                        let hc = if is_sel {
                            Color32::WHITE
                        } else {
                            Color32::from_rgb(0x55, 0x55, 0x55)
                        };
                        p.rect_filled(
                            egui::Rect::from_min_size(
                                egui::pos2(x0, rect.top() + ROW_AUDIO_Y),
                                egui::vec2(5.0, ROW_AUDIO_H),
                            ),
                            0.0,
                            hc,
                        );
                        p.rect_filled(
                            egui::Rect::from_min_size(
                                egui::pos2((x1 - 5.0).max(x0), rect.top() + ROW_AUDIO_Y),
                                egui::vec2(5.0, ROW_AUDIO_H),
                            ),
                            0.0,
                            hc,
                        );
                    }

                    // Metin katmanları
                    for t in &texts {
                        let ty = text_row_y(t.row);
                        let x0 = rect.left() + t.start_time as f32 * pps;
                        let x1 = rect.left() + t.end_time as f32 * pps;
                        let r = egui::Rect::from_min_size(
                            egui::pos2(x0, rect.top() + ty),
                            egui::vec2((x1 - x0).max(2.0), ROW_TEXT_H),
                        );
                        let is_sel = selected == Selection::Text(t.uid);
                        p.rect_filled(
                            r,
                            2.0,
                            if is_sel {
                                Color32::from_rgb(0xf5, 0x9e, 0x0b)
                            } else {
                                Color32::from_rgb(0x92, 0x40, 0x0e)
                            },
                        );
                        p.rect_stroke(
                            r,
                            2.0,
                            egui::Stroke::new(
                                if is_sel { 2.0 } else { 1.0_f32 },
                                if is_sel {
                                    Color32::from_rgb(0xfb, 0xbf, 0x24)
                                } else {
                                    Color32::from_rgb(0x78, 0x35, 0x0f)
                                },
                            ),
                            egui::StrokeKind::Inside,
                        );
                        p.text(
                            egui::pos2(x0 + 4.0, rect.top() + ty + 3.0),
                            egui::Align2::LEFT_TOP,
                            format!(
                                "{}  {}",
                                if t.subtitle { "Alt" } else { "T" },
                                util::shorten(&t.text.replace('\n', " "), 14)
                            ),
                            egui::FontId::proportional(8.5),
                            Color32::from_rgb(0xfe, 0xf3, 0xc7),
                        );
                        let hc = if is_sel {
                            Color32::from_rgb(0xfb, 0xbf, 0x24)
                        } else {
                            Color32::from_rgb(0x78, 0x35, 0x0f)
                        };
                        p.rect_filled(
                            egui::Rect::from_min_size(
                                egui::pos2(x0, rect.top() + ty),
                                egui::vec2(4.0, ROW_TEXT_H),
                            ),
                            0.0,
                            hc,
                        );
                        p.rect_filled(
                            egui::Rect::from_min_size(
                                egui::pos2((x1 - 4.0).max(x0), rect.top() + ty),
                                egui::vec2(4.0, ROW_TEXT_H),
                            ),
                            0.0,
                            hc,
                        );
                    }

                    // Şekil / görsel katmanları
                    for a in &assets {
                        let ay = asset_row_y(a.row);
                        let x0 = rect.left() + a.start_time as f32 * pps;
                        let x1 = rect.left() + a.end_time as f32 * pps;
                        let r = egui::Rect::from_min_size(
                            egui::pos2(x0, rect.top() + ay),
                            egui::vec2((x1 - x0).max(2.0), ROW_ASSET_H),
                        );
                        let is_sel = selected == Selection::Asset(a.uid);
                        let base = match a.kind {
                            AssetKind::Rect => Color32::from_rgb(0x1d, 0x4e, 0xd8),
                            AssetKind::Circle => Color32::from_rgb(0x6d, 0x28, 0xd9),
                            AssetKind::Line => Color32::from_rgb(0x0e, 0x74, 0x90),
                            AssetKind::Image => Color32::from_rgb(0x06, 0x5f, 0x46),
                        };
                        p.rect_filled(
                            r,
                            2.0,
                            if is_sel {
                                Color32::from_rgb(0x3b, 0x82, 0xf6)
                            } else {
                                base
                            },
                        );
                        p.rect_stroke(
                            r,
                            2.0,
                            egui::Stroke::new(
                                if is_sel { 2.0 } else { 1.0_f32 },
                                if is_sel {
                                    Color32::from_rgb(0x93, 0xc5, 0xfd)
                                } else {
                                    Color32::from_rgb(0x1e, 0x3a, 0x8a)
                                },
                            ),
                            egui::StrokeKind::Inside,
                        );
                        p.text(
                            egui::pos2(x0 + 4.0, rect.top() + ay + 3.0),
                            egui::Align2::LEFT_TOP,
                            util::shorten(&a.name(), 18),
                            egui::FontId::proportional(8.5),
                            Color32::from_rgb(0xdb, 0xea, 0xfe),
                        );
                        let hc = if is_sel {
                            Color32::from_rgb(0x93, 0xc5, 0xfd)
                        } else {
                            Color32::from_rgb(0x1e, 0x3a, 0x8a)
                        };
                        p.rect_filled(
                            egui::Rect::from_min_size(
                                egui::pos2(x0, rect.top() + ay),
                                egui::vec2(4.0, ROW_ASSET_H),
                            ),
                            0.0,
                            hc,
                        );
                        p.rect_filled(
                            egui::Rect::from_min_size(
                                egui::pos2((x1 - 4.0).max(x0), rect.top() + ay),
                                egui::vec2(4.0, ROW_ASSET_H),
                            ),
                            0.0,
                            hc,
                        );
                    }

                    // Üst video katmanları (V2..V4)
                    for c in &layers {
                        let tr = c.track.clamp(1, timeline::LAYER_COUNT);
                        let row_y = layer_y0() + layer_disp(c.track) as f32 * ROW_LAYER_STEP;
                        let x0 = rect.left() + c.timeline_start as f32 * pps;
                        let x1 = rect.left() + c.timeline_end() as f32 * pps;
                        let r = egui::Rect::from_min_size(
                            egui::pos2(x0, rect.top() + row_y),
                            egui::vec2((x1 - x0).max(2.0), ROW_LAYER_H),
                        );
                        let is_sel = selected == Selection::Layer(c.uid);
                        let base = match tr {
                            1 => Color32::from_rgb(0x0f, 0x76, 0x6e),
                            2 => Color32::from_rgb(0x7e, 0x22, 0xce),
                            _ => Color32::from_rgb(0xb4, 0x53, 0x09),
                        };
                        p.rect_filled(
                            r,
                            2.0,
                            if is_sel {
                                Color32::from_rgb(0x2d, 0xd4, 0xbf)
                            } else {
                                base
                            },
                        );
                        p.rect_stroke(
                            r,
                            2.0,
                            egui::Stroke::new(
                                if is_sel { 2.0 } else { 1.0_f32 },
                                if is_sel {
                                    Color32::WHITE
                                } else {
                                    Color32::from_white_alpha(70)
                                },
                            ),
                            egui::StrokeKind::Inside,
                        );
                        p.text(
                            egui::pos2(x0 + 6.0, rect.top() + row_y + 5.0),
                            egui::Align2::LEFT_TOP,
                            util::shorten(&c.name, 22),
                            egui::FontId::proportional(9.0),
                            Color32::WHITE,
                        );
                    }

                    // Mıknatıs kılavuzu
                    if let Some(g) = snap_guide {
                        let gx = rect.left() + g as f32 * pps;
                        p.line_segment(
                            [egui::pos2(gx, rect.top()), egui::pos2(gx, rect.bottom())],
                            egui::Stroke::new(1.5_f32, Color32::from_rgb(0xfb, 0xbf, 0x24)),
                        );
                    }

                    // Playhead
                    let px = rect.left() + playhead as f32 * pps;
                    p.line_segment(
                        [egui::pos2(px, rect.top()), egui::pos2(px, rect.bottom())],
                        egui::Stroke::new(2.0_f32, theme::red()),
                    );
                    p.add(egui::Shape::convex_polygon(
                        vec![
                            egui::pos2(px - 7.0, rect.top()),
                            egui::pos2(px + 7.0, rect.top()),
                            egui::pos2(px, rect.top() + 10.0),
                        ],
                        theme::red(),
                        egui::Stroke::NONE,
                    ));

                    let mut dbl = false;
                    if resp.double_clicked() {
                        if let Some(pos) = resp.interact_pointer_pos() {
                            let x = pos.x - rect.left();
                            let mut hit_pair = None;
                            for w in clips.windows(2) {
                                let jx = w[0].timeline_end() as f32 * pps;
                                if (x - jx).abs() <= 14.0 {
                                    hit_pair = Some((w[0].uid, w[1].uid));
                                    break;
                                }
                            }
                            if let Some(pair) = hit_pair {
                                self.timeline.transition_pair = Some(pair);
                                let tr = self.timeline.transition(pair.0, pair.1);
                                self.timeline.transition_dur = tr.duration as f32;
                                self.timeline.transition_sel = TRANSITIONS
                                    .iter()
                                    .position(|(_, f, _, _)| *f == tr.effect)
                                    .unwrap_or(0);
                                dbl = true;
                            }
                        }
                    }

                    if resp.drag_started() {
                        if let Some(pos) = resp.interact_pointer_pos() {
                            self.tl_drag_begin(pos, rect);
                        }
                    }
                    if resp.dragged() {
                        if let Some(pos) = resp.interact_pointer_pos() {
                            self.tl_drag_update(pos, rect);
                        }
                    }
                    if resp.drag_stopped() {
                        if self.tl_overlap_warn {
                            self.tl_set_status(
                                "\u{F0061} Klip üst üste binemez! En yakın geçerli konuma yapıştırıldı.",
                            );
                            self.tl_overlap_warn = false;
                        }
                        self.tl_drag = None;
                        self.timeline.snap_guide = None;
                        self.timeline.regenerate_thumbs(ctx);
                    }
                    if resp.clicked() && !dbl {
                        if let Some(pos) = resp.interact_pointer_pos() {
                            self.tl_canvas_click(pos, rect);
                        }
                    }
                });
        });
    }

    fn tl_drag_begin(&mut self, pos: egui::Pos2, rect: egui::Rect) {
        let x = pos.x - rect.left();
        let y = pos.y - rect.top();
        let pps = self.timeline.px_per_sec.max(4.0);
        let t = (x / pps).max(0.0) as f64;

        if y >= ROW_CLIP_Y && y <= ROW_CLIP_Y + ROW_CLIP_H {
            let hit = self.timeline.clips.iter().rev().find(|c| {
                let x0 = c.timeline_start as f32 * pps;
                let x1 = c.timeline_end() as f32 * pps;
                x0 - 2.0 <= x && x <= x1 + 2.0
            });
            if let Some(c) = hit {
                let x0 = c.timeline_start as f32 * pps;
                let x1 = c.timeline_end() as f32 * pps;
                let mode = if x <= x0 + 7.0 {
                    timeline::DragMode::TrimL
                } else if x >= x1 - 7.0 {
                    timeline::DragMode::TrimR
                } else {
                    timeline::DragMode::Move
                };
                let (uid, offset) = (c.uid, x - x0);
                self.timeline.selected = Selection::Clip(uid);
                self.tl_drag = Some(TimelineDrag {
                    kind: 0,
                    uid,
                    mode,
                    offset,
                });
                return;
            }
        } else if y >= ROW_AUDIO_Y && y <= ROW_AUDIO_Y + ROW_AUDIO_H {
            let hit = self.timeline.audios.iter().rev().find(|a| {
                let x0 = a.start_time as f32 * pps;
                let x1 = x0 + a.clip_duration() as f32 * pps;
                x0 - 2.0 <= x && x <= x1 + 2.0
            });
            if let Some(a) = hit {
                let x0 = a.start_time as f32 * pps;
                let x1 = x0 + a.clip_duration() as f32 * pps;
                let mode = if x <= x0 + 6.0 {
                    timeline::DragMode::TrimL
                } else if x >= x1 - 6.0 {
                    timeline::DragMode::TrimR
                } else {
                    timeline::DragMode::Move
                };
                let (uid, offset) = (a.uid, x - x0);
                self.timeline.selected = Selection::Audio(uid);
                self.tl_drag = Some(TimelineDrag {
                    kind: 1,
                    uid,
                    mode,
                    offset,
                });
                return;
            }
        } else if let Some(row) = text_row_at(y) {
            let hit = self.timeline.texts.iter().rev().find(|o| {
                let x0 = o.start_time as f32 * pps;
                let x1 = o.end_time as f32 * pps;
                (o.row == row || !text_open()) && x0 - 2.0 <= x && x <= x1 + 2.0
            });
            if let Some(o) = hit {
                let x0 = o.start_time as f32 * pps;
                let x1 = o.end_time as f32 * pps;
                let mode = if x <= x0 + 5.0 {
                    timeline::DragMode::TrimL
                } else if x >= x1 - 5.0 {
                    timeline::DragMode::TrimR
                } else {
                    timeline::DragMode::Move
                };
                let (uid, offset) = (o.uid, x - x0);
                self.timeline.selected = Selection::Text(uid);
                self.tl_drag = Some(TimelineDrag {
                    kind: 2,
                    uid,
                    mode,
                    offset,
                });
                return;
            }
        } else if let Some(row) = asset_row_at(y) {
            let hit = self.timeline.assets.iter().rev().find(|a| {
                let x0 = a.start_time as f32 * pps;
                let x1 = a.end_time as f32 * pps;
                (a.row == row || !asset_open()) && x0 - 2.0 <= x && x <= x1 + 2.0
            });
            if let Some(a) = hit {
                let x0 = a.start_time as f32 * pps;
                let x1 = a.end_time as f32 * pps;
                let mode = if x <= x0 + 5.0 {
                    timeline::DragMode::TrimL
                } else if x >= x1 - 5.0 {
                    timeline::DragMode::TrimR
                } else {
                    timeline::DragMode::Move
                };
                let (uid, offset) = (a.uid, x - x0);
                self.timeline.selected = Selection::Asset(uid);
                self.tl_drag = Some(TimelineDrag {
                    kind: 3,
                    uid,
                    mode,
                    offset,
                });
                return;
            }
        } else if let Some(tr) = layer_row_at(y) {
            let hit = self.timeline.layers.iter().rev().find(|c| {
                let x0 = c.timeline_start as f32 * pps;
                let x1 = c.timeline_end() as f32 * pps;
                (c.track == tr || !layers_open()) && x0 - 2.0 <= x && x <= x1 + 2.0
            });
            if let Some(c) = hit {
                let x0 = c.timeline_start as f32 * pps;
                let x1 = c.timeline_end() as f32 * pps;
                let mode = if x <= x0 + 7.0 {
                    timeline::DragMode::TrimL
                } else if x >= x1 - 7.0 {
                    timeline::DragMode::TrimR
                } else {
                    timeline::DragMode::Move
                };
                let (uid, offset) = (c.uid, x - x0);
                self.timeline.selected = Selection::Layer(uid);
                self.tl_tab = 0;
                self.tl_drag = Some(TimelineDrag {
                    kind: 4,
                    uid,
                    mode,
                    offset,
                });
                return;
            }
        }
        self.tl_seek(t);
    }

    fn tl_drag_update(&mut self, pos: egui::Pos2, rect: egui::Rect) {
        let Some(drag) = self.tl_drag else { return };
        let pps = self.timeline.px_per_sec.max(4.0);
        let x = (pos.x - rect.left()).max(0.0);
        let t = (x / pps) as f64;
        let mut warn = false;

        // Mıknatıs: kenarlar / imleç / 0 hedeflerine yapış (10 px eşik)
        let thr = 10.0 / pps as f64;
        let targets: Vec<f64> = if self.timeline.snap {
            self.timeline.snap_targets(drag.kind, drag.uid)
        } else {
            Vec::new()
        };
        let nearest = |v: f64| -> Option<(f64, f64)> {
            targets
                .iter()
                .map(|&g| (g, g - v))
                .filter(|(_, d)| d.abs() <= thr)
                .min_by(|a, b| {
                    a.1.abs()
                        .partial_cmp(&b.1.abs())
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
        };
        let mut guide: Option<f64> = None;
        // kenar sürükleme (kırpma): tek kenar
        let te = match nearest(t) {
            Some((g, _)) => {
                guide = Some(g);
                g
            }
            None => t,
        };
        // taşıma: başlangıç veya bitiş kenarı yapışır
        let snap_move = |prop: f64, dur: f64| -> (f64, Option<f64>) {
            match (nearest(prop), nearest(prop + dur)) {
                (Some((g1, d1)), Some((g2, d2))) => {
                    if d1.abs() <= d2.abs() {
                        (prop + d1, Some(g1))
                    } else {
                        (prop + d2, Some(g2))
                    }
                }
                (Some((g, d)), None) => (prop + d, Some(g)),
                (None, Some((g, d))) => (prop + d, Some(g)),
                _ => (prop, None),
            }
        };
        let is_move = drag.mode == timeline::DragMode::Move;
        if is_move {
            guide = None;
        }

        match drag.kind {
            0 => {
                let others: Vec<(Uid, f64, f64)> = self
                    .timeline
                    .clips
                    .iter()
                    .filter(|c| c.uid != drag.uid)
                    .map(|c| (c.uid, c.timeline_start, c.timeline_end()))
                    .collect();
                if let Some(c) = self.timeline.clips.iter_mut().find(|c| c.uid == drag.uid) {
                    match drag.mode {
                        timeline::DragMode::Move => {
                            let dur = c.clip_duration();
                            let prop = (t - drag.offset as f64 / pps as f64).max(0.0);
                            let (prop, g) = snap_move(prop, dur);
                            guide = g;
                            let (s, w) = resolve_placement(&others, prop, dur, pps);
                            c.timeline_start = s;
                            warn = w;
                        }
                        timeline::DragMode::TrimL => {
                            trim_left(c, te, &others);
                        }
                        timeline::DragMode::TrimR => {
                            trim_right(c, te, &others);
                        }
                    }
                }
            }
            1 => {
                let others: Vec<(Uid, f64, f64)> = self
                    .timeline
                    .audios
                    .iter()
                    .filter(|a| a.uid != drag.uid)
                    .map(|a| (a.uid, a.start_time, a.start_time + a.clip_duration()))
                    .collect();
                if let Some(a) = self.timeline.audios.iter_mut().find(|a| a.uid == drag.uid) {
                    match drag.mode {
                        timeline::DragMode::Move => {
                            let dur = a.clip_duration();
                            let prop = (t - drag.offset as f64 / pps as f64).max(0.0);
                            let (prop, g) = snap_move(prop, dur);
                            guide = g;
                            let (s, w) = resolve_placement(&others, prop, dur, pps);
                            a.start_time = s;
                            warn = w;
                        }
                        timeline::DragMode::TrimL => {
                            // kaynak başlangıcından geriye uzatılamaz
                            let end = a.start_time + a.clip_duration();
                            let min = (a.start_time - a.trim_start).max(0.0);
                            let nt = te.max(min).min(end - 0.1).max(0.0);
                            let diff = nt - a.start_time;
                            a.start_time = nt;
                            a.trim_start =
                                (a.trim_start + diff).clamp(0.0, (a.trim_end - 0.1).max(0.0));
                        }
                        timeline::DragMode::TrimR => {
                            let ne = te.max(a.start_time + 0.1);
                            let diff = ne - (a.start_time + a.clip_duration());
                            a.trim_end = (a.trim_end + diff)
                                .clamp(a.trim_start + 0.1, a.duration.max(a.trim_start + 0.1));
                        }
                    }
                }
            }
            2 => {
                if let Some(o) = self.timeline.texts.iter_mut().find(|o| o.uid == drag.uid) {
                    match drag.mode {
                        timeline::DragMode::Move => {
                            let dur = o.end_time - o.start_time;
                            let (st, g) =
                                snap_move((t - drag.offset as f64 / pps as f64).max(0.0), dur);
                            guide = g;
                            o.start_time = st;
                            o.end_time = o.start_time + dur;
                            if text_open() {
                                if let Some(r) = text_row_at(pos.y - rect.top()) {
                                    o.row = r;
                                }
                            }
                        }
                        timeline::DragMode::TrimL => {
                            o.start_time = te.min(o.end_time - 0.1).max(0.0);
                        }
                        timeline::DragMode::TrimR => {
                            o.end_time = te.max(o.start_time + 0.1);
                        }
                    }
                }
            }
            4 => {
                let cur_track = self
                    .timeline
                    .layers
                    .iter()
                    .find(|c| c.uid == drag.uid)
                    .map(|c| c.track)
                    .unwrap_or(1);
                // taşırken fare hangi katman satırındaysa klip oraya geçer
                let tr = if is_move && layers_open() {
                    layer_row_at(pos.y - rect.top()).unwrap_or(cur_track)
                } else {
                    cur_track
                };
                let others: Vec<(Uid, f64, f64)> = self
                    .timeline
                    .layers
                    .iter()
                    .filter(|c| c.uid != drag.uid && c.track == tr)
                    .map(|c| (c.uid, c.timeline_start, c.timeline_end()))
                    .collect();
                if let Some(c) = self.timeline.layers.iter_mut().find(|c| c.uid == drag.uid) {
                    match drag.mode {
                        timeline::DragMode::Move => {
                            let dur = c.clip_duration();
                            let prop = (t - drag.offset as f64 / pps as f64).max(0.0);
                            let (prop, g) = snap_move(prop, dur);
                            guide = g;
                            let (s, w) = resolve_placement(&others, prop, dur, pps);
                            c.timeline_start = s;
                            c.track = tr;
                            warn = w;
                        }
                        timeline::DragMode::TrimL => {
                            trim_left(c, te, &others);
                        }
                        timeline::DragMode::TrimR => {
                            trim_right(c, te, &others);
                        }
                    }
                }
            }
            _ => {
                if let Some(a) = self.timeline.assets.iter_mut().find(|a| a.uid == drag.uid) {
                    match drag.mode {
                        timeline::DragMode::Move => {
                            let dur = a.end_time - a.start_time;
                            let (st, g) =
                                snap_move((t - drag.offset as f64 / pps as f64).max(0.0), dur);
                            guide = g;
                            a.start_time = st;
                            a.end_time = a.start_time + dur;
                            if asset_open() {
                                if let Some(r) = asset_row_at(pos.y - rect.top()) {
                                    a.row = r;
                                }
                            }
                        }
                        timeline::DragMode::TrimL => {
                            a.start_time = te.min(a.end_time - 0.1).max(0.0);
                        }
                        timeline::DragMode::TrimR => {
                            a.end_time = te.max(a.start_time + 0.1);
                        }
                    }
                }
            }
        }
        self.timeline.snap_guide = guide;
        if warn {
            self.tl_overlap_warn = true;
        }
    }

    fn tl_canvas_click(&mut self, pos: egui::Pos2, rect: egui::Rect) {
        let x = (pos.x - rect.left()).max(0.0);
        let y = pos.y - rect.top();
        let pps = self.timeline.px_per_sec.max(4.0);
        let t = (x / pps) as f64;

        if y < 22.0 {
            self.tl_seek(t);
            return;
        }
        if y >= ROW_CLIP_Y && y <= ROW_CLIP_Y + ROW_CLIP_H {
            if let Some(c) = self.timeline.clips.iter().rev().find(|c| {
                let x0 = c.timeline_start as f32 * pps;
                let x1 = c.timeline_end() as f32 * pps;
                x0 <= x && x <= x1
            }) {
                self.timeline.selected = Selection::Clip(c.uid);
                self.tl_tab = 0;
                return;
            }
        } else if y >= ROW_AUDIO_Y && y <= ROW_AUDIO_Y + ROW_AUDIO_H {
            if let Some(a) = self.timeline.audios.iter().rev().find(|a| {
                let x0 = a.start_time as f32 * pps;
                let x1 = x0 + a.clip_duration() as f32 * pps;
                x0 <= x && x <= x1
            }) {
                self.timeline.selected = Selection::Audio(a.uid);
                self.tl_tab = 2;
                return;
            }
        } else if let Some(row) = text_row_at(y) {
            if let Some(o) = self.timeline.texts.iter().rev().find(|o| {
                let x0 = o.start_time as f32 * pps;
                let x1 = o.end_time as f32 * pps;
                (o.row == row || !text_open()) && x0 <= x && x <= x1
            }) {
                self.timeline.selected = Selection::Text(o.uid);
                self.tl_tab = 1;
                return;
            }
        } else if let Some(row) = asset_row_at(y) {
            if let Some(a) = self.timeline.assets.iter().rev().find(|a| {
                let x0 = a.start_time as f32 * pps;
                let x1 = a.end_time as f32 * pps;
                (a.row == row || !asset_open()) && x0 <= x && x <= x1
            }) {
                self.timeline.selected = Selection::Asset(a.uid);
                self.tl_tab = 4;
                return;
            }
        } else if let Some(tr) = layer_row_at(y) {
            if let Some(c) = self.timeline.layers.iter().rev().find(|c| {
                let x0 = c.timeline_start as f32 * pps;
                let x1 = c.timeline_end() as f32 * pps;
                (c.track == tr || !layers_open()) && x0 <= x && x <= x1
            }) {
                self.timeline.selected = Selection::Layer(c.uid);
                self.tl_tab = 0;
                return;
            }
        }
        self.timeline.selected = Selection::None;
        self.tl_seek(t);
    }
}

impl App {
    // ------------------------------------------------------------ özellik paneli
    fn tl_props(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.label(
            RichText::new("\u{F005E}  Özellikler")
                .size(15.0)
                .strong()
                .color(theme::txt()),
        );
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            let tabs = [
                "\u{F001F} Klip",
                "\u{F0022} Metin",
                "\u{F0021} Ses",
                "\u{F0026} Geçiş",
                "\u{F0025} Şekiller",
                "Kütüphane",
            ];
            for (i, t) in tabs.iter().enumerate() {
                if ui
                    .selectable_label(self.tl_tab == i, RichText::new(*t).size(11.5).strong())
                    .clicked()
                {
                    self.tl_tab = i;
                }
            }
        });
        ui.separator();

        match self.tl_tab {
            0 => self.tl_props_clip(ui),
            1 => self.tl_props_text(ui),
            2 => self.tl_props_audio(ui),
            3 => self.tl_props_transition(ui),
            5 => self.tl_props_library(ui, ctx),
            _ => self.tl_props_asset(ui),
        }

        ui.add_space(6.0);
        ui.separator();
        ui.label(
            RichText::new(format!(
                "\u{F0069} Süre: {}   •   \u{F001F} {} klip   •   \u{F0021} {} ses   •   \u{F0022} {} metin   •   \u{F0025} {} şekil",
                util::mmss(self.timeline.duration()),
                self.timeline.clips.len(),
                self.timeline.audios.len(),
                self.timeline.texts.len(),
                self.timeline.assets.len()
            ))
            .size(10.5)
            .color(theme::txt2()),
        );
        self.show_job_status(ui);
    }

    /// Üst video katmanı özellikleri: katman, konum, boyut, opaklık, kırpma, hız, efektler.
    fn tl_props_layer(&mut self, ui: &mut egui::Ui, uid: Uid) {
        let mut open_fx: Option<u8> = None;
        let mut do_split = false;
        let mut do_delete = false;
        {
            let Some(c) = self.timeline.layers.iter_mut().find(|c| c.uid == uid) else {
                self.timeline.selected = Selection::None;
                return;
            };
            ui.label(
                RichText::new(format!("\u{F001F} {}", util::shorten(&c.name, 26)))
                    .size(13.0)
                    .strong(),
            );
            muted(
                ui,
                format!(
                    "Üst katman V{} • Timeline: {:.2} – {:.2} sn",
                    c.track + 1,
                    c.timeline_start,
                    c.timeline_end()
                ),
            );
            let duration = c.duration;
            card(ui, |ui| {
                ui.label(
                    RichText::new("\u{F0081} Konum ve Boyut")
                        .size(12.0)
                        .strong()
                        .color(theme::accent()),
                );
                ui.horizontal(|ui| {
                    ui.label("Katman:");
                    for tr in 1..=timeline::LAYER_COUNT {
                        ui.selectable_value(&mut c.track, tr, format!("V{}", tr + 1));
                    }
                });
                let mut xp = c.ov_x * 100.0;
                let mut yp = c.ov_y * 100.0;
                let mut wp = c.ov_w * 100.0;
                let mut op = c.ov_opacity * 100.0;
                if ui
                    .add(
                        egui::Slider::new(&mut xp, -50.0..=150.0)
                            .text("Yatay konum (%)")
                            .fixed_decimals(0),
                    )
                    .changed()
                {
                    c.ov_x = xp / 100.0;
                }
                if ui
                    .add(
                        egui::Slider::new(&mut yp, -50.0..=150.0)
                            .text("Dikey konum (%)")
                            .fixed_decimals(0),
                    )
                    .changed()
                {
                    c.ov_y = yp / 100.0;
                }
                if ui
                    .add(
                        egui::Slider::new(&mut wp, 5.0..=200.0)
                            .text("Boyut (genişlik %)")
                            .fixed_decimals(0),
                    )
                    .changed()
                {
                    c.ov_w = wp / 100.0;
                }
                if ui
                    .add(
                        egui::Slider::new(&mut op, 0.0..=100.0)
                            .text("Opaklık (%)")
                            .fixed_decimals(0),
                    )
                    .changed()
                {
                    c.ov_opacity = op / 100.0;
                }
                let m = 0.03_f32;
                let hw = (c.ov_w / 2.0).min(0.5);
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add(secondary_button("\u{F007C}"))
                        .on_hover_text("Sol üst")
                        .clicked()
                    {
                        c.ov_x = hw + m;
                        c.ov_y = hw + m;
                    }
                    if ui
                        .add(secondary_button("\u{F007D}"))
                        .on_hover_text("Sağ üst")
                        .clicked()
                    {
                        c.ov_x = 1.0 - hw - m;
                        c.ov_y = hw + m;
                    }
                    if ui
                        .add(secondary_button("\u{F0080}"))
                        .on_hover_text("Ortala")
                        .clicked()
                    {
                        c.ov_x = 0.5;
                        c.ov_y = 0.5;
                    }
                    if ui
                        .add(secondary_button("\u{F007E}"))
                        .on_hover_text("Sol alt")
                        .clicked()
                    {
                        c.ov_x = hw + m;
                        c.ov_y = 1.0 - hw - m;
                    }
                    if ui
                        .add(secondary_button("\u{F007F}"))
                        .on_hover_text("Sağ alt")
                        .clicked()
                    {
                        c.ov_x = 1.0 - hw - m;
                        c.ov_y = 1.0 - hw - m;
                    }
                    if ui.add(secondary_button("\u{F003C} Tam ekran")).clicked() {
                        c.ov_x = 0.5;
                        c.ov_y = 0.5;
                        c.ov_w = 1.0;
                    }
                });
                muted(
                    ui,
                    "\u{F0055} Önizlemede katmanı sürükleyerek taşıyın, sağ alt köşedeki kareden boyutlandırın.",
                );
            });
            card(ui, |ui| {
                ui.label(
                    RichText::new("\u{F0042} Döndürme ve Animasyon")
                        .size(12.0)
                        .strong()
                        .color(theme::accent()),
                );
                motion_controls(ui, "mo_layer", &mut c.motion);
            });
            card(ui, |ui| {
                ui.label(
                    RichText::new("\u{F0029} Zaman, Kırpma ve Hız")
                        .size(12.0)
                        .strong()
                        .color(theme::accent()),
                );
                ui.horizontal(|ui| {
                    ui.label("Timeline başlangıcı (sn):");
                    ui.add(
                        egui::DragValue::new(&mut c.timeline_start)
                            .range(0.0..=36000.0)
                            .speed(0.05)
                            .fixed_decimals(2),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("Kırp başlangıç:");
                    ui.add(
                        egui::DragValue::new(&mut c.trim_start)
                            .range(0.0..=duration)
                            .speed(0.01)
                            .fixed_decimals(2),
                    );
                    ui.label("bitiş:");
                    ui.add(
                        egui::DragValue::new(&mut c.trim_end)
                            .range(0.0..=duration)
                            .speed(0.01)
                            .fixed_decimals(2),
                    );
                });
                ui.add(
                    egui::Slider::new(&mut c.speed, 0.25..=4.0)
                        .text("Hız")
                        .fixed_decimals(2),
                );
                let m = c.mute;
                if ui
                    .add(if m {
                        danger_button("\u{F000A} Sesi Aç")
                    } else {
                        secondary_button("\u{F000C} Sesi Sil")
                    })
                    .clicked()
                {
                    c.mute = !c.mute;
                }
            });
            c.trim_start = c.trim_start.min(duration - 0.1).max(0.0);
            if c.trim_end <= c.trim_start + 0.05 {
                c.trim_end = (c.trim_start + 0.1).min(duration.max(c.trim_start + 0.1));
            }
            if c.speed < 0.25 {
                c.speed = 0.25;
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.add(secondary_button("\u{F0043} Efekt & Filtre")).clicked() {
                    open_fx = Some(0);
                }
                if ui.add(secondary_button("\u{F004B} Renk")).clicked() {
                    open_fx = Some(1);
                }
            });
            ui.horizontal(|ui| {
                if ui.add(secondary_button("\u{F0027} Böl")).clicked() {
                    do_split = true;
                }
                if ui.add(danger_button("\u{F001E} Sil")).clicked() {
                    do_delete = true;
                }
            });
            muted(ui, "Üst katman sesi yalnızca dışa aktarmada karışır.");
        }
        if let Some(mode) = open_fx {
            self.timeline.effects_open = true;
            self.timeline.effects_uid = Some(uid);
            self.timeline.effects_tex = None;
            self.timeline.effects_key = None;
            self.tl_fx_mode = mode;
            self.tl_fx_dirty = Some(Instant::now());
        }
        if do_split {
            self.timeline.split_selected();
        }
        if do_delete {
            self.timeline.delete_selected();
        }
    }

    fn tl_props_clip(&mut self, ui: &mut egui::Ui) {
        if let Selection::Layer(u) = self.timeline.selected {
            self.tl_props_layer(ui, u);
            return;
        }
        let uid = match self.timeline.selected {
            Selection::Clip(u) => Some(u),
            _ => None,
        };
        let Some(uid) = uid else {
            muted(
                ui,
                "Bir video klip seçmek için zaman çizelgesinde klibe tıklayın.",
            );
            if ui.add(primary_button("\u{F0020} Video Ekle")).clicked() {
                self.tl_import_videos(ui.ctx());
            }
            return;
        };
        let Some(c) = self.timeline.clips.iter_mut().find(|c| c.uid == uid) else {
            self.timeline.selected = Selection::None;
            return;
        };

        ui.label(
            RichText::new(format!("\u{F001F} {}", util::shorten(&c.name, 28)))
                .size(13.0)
                .strong(),
        );
        muted(
            ui,
            format!(
                "Kaynak süresi: {:.2} sn   •   Timeline: {:.2} – {:.2}",
                c.duration,
                c.timeline_start,
                c.timeline_end()
            ),
        );

        let duration = c.duration;
        let clip_dur = c.clip_duration();
        let old_end = c.timeline_end();
        let mut changed = false;
        card(ui, |ui| {
            ui.label(
                RichText::new("\u{F0029} Video Kırpma")
                    .size(12.0)
                    .strong()
                    .color(theme::accent()),
            );
            ui.horizontal(|ui| {
                ui.label("Başlangıç (sn):");
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut c.trim_start)
                            .range(0.0..=duration)
                            .speed(0.01)
                            .fixed_decimals(2),
                    )
                    .changed();
                ui.label("Bitiş (sn):");
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut c.trim_end)
                            .range(0.0..=duration)
                            .speed(0.01)
                            .fixed_decimals(2),
                    )
                    .changed();
            });
            if c.trim_end <= c.trim_start {
                ui.label(
                    RichText::new("\u{F0061} Bitiş, başlangıçtan büyük olmalı.")
                        .size(11.0)
                        .color(theme::red()),
                );
            }
            muted(ui, format!("Klibin timeline süresi: {clip_dur:.2} sn"));
            ui.add_space(4.0);

            ui.label(
                RichText::new("\u{F0015} Hız")
                    .size(12.0)
                    .strong()
                    .color(theme::accent()),
            );
            changed |= ui
                .add(
                    egui::Slider::new(&mut c.speed, 0.25..=4.0)
                        .fixed_decimals(2)
                        .suffix("×"),
                )
                .changed();
            ui.horizontal(|ui| {
                for s in [0.5f32, 1.0, 1.5, 2.0] {
                    if ui.add(secondary_button(&format!("{s}×"))).clicked() {
                        c.speed = s;
                        changed = true;
                    }
                }
            });
            ui.add_space(4.0);

            ui.label(
                RichText::new("\u{F0081} Boyut / Ölçek")
                    .size(12.0)
                    .strong()
                    .color(theme::accent()),
            );
            ui.horizontal(|ui| {
                ui.label("Genişlik:");
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut c.scale_w)
                            .range(0..=7680)
                            .speed(1.0),
                    )
                    .changed();
                ui.label("Yükseklik:");
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut c.scale_h)
                            .range(0..=4320)
                            .speed(1.0),
                    )
                    .changed();
            });
            ui.horizontal(|ui| {
                if ui.add(secondary_button("1080p")).clicked() {
                    c.scale_w = 1920;
                    c.scale_h = 1080;
                    changed = true;
                }
                if ui.add(secondary_button("720p")).clicked() {
                    c.scale_w = 1280;
                    c.scale_h = 720;
                    changed = true;
                }
                if ui.add(secondary_button("480p")).clicked() {
                    c.scale_w = 854;
                    c.scale_h = 480;
                    changed = true;
                }
                if ui.add(secondary_button("Orijinal")).clicked() {
                    c.scale_w = 0;
                    c.scale_h = 0;
                    changed = true;
                }
            });
            muted(ui, "(0 = Orijinal boyutu koru)");

            let muted_clip = c.mute;
            if ui
                .add(if muted_clip {
                    danger_button("\u{F000A} Sesi Aç")
                } else {
                    secondary_button("\u{F000C} Sesi Sil")
                })
                .clicked()
            {
                c.mute = !c.mute;
                changed = true;
            }
        });
        if changed {
            if let Some(cc) = self.timeline.clips.iter_mut().find(|x| x.uid == uid) {
                cc.trim_start = cc.trim_start.min(cc.duration - 0.1).max(0.0);
                if cc.trim_end <= cc.trim_start + 0.05 {
                    cc.trim_end = (cc.trim_start + 0.1).min(cc.duration.max(cc.trim_start + 0.1));
                }
                if cc.speed < 0.25 {
                    cc.speed = 0.25;
                }
            }
            self.timeline.settle_after_resize(uid, old_end);
            self.tl_seek(self.timeline.playhead);
        }

        ui.add_space(6.0);
        if ui
            .add(
                primary_button("\u{F0043}  Efekt & Filtre Aç")
                    .min_size(egui::vec2(ui.available_width(), 34.0)),
            )
            .clicked()
        {
            self.timeline.effects_open = true;
            self.timeline.effects_uid = Some(uid);
            self.timeline.effects_tex = None;
            self.timeline.effects_key = None;
            self.tl_fx_mode = 0;
            self.tl_fx_dirty = Some(Instant::now());
        }
        if ui
            .add(
                secondary_button("\u{F004B}  Renk Düzenleme")
                    .min_size(egui::vec2(ui.available_width(), 30.0)),
            )
            .on_hover_text("Sıcaklık, gölge/vurgu, RGB, renk dengesi, eğri, LUT ve histogram")
            .clicked()
        {
            self.timeline.effects_open = true;
            self.timeline.effects_uid = Some(uid);
            self.timeline.effects_tex = None;
            self.timeline.effects_key = None;
            self.tl_fx_mode = 1;
            self.tl_fx_dirty = Some(Instant::now());
        }
        ui.horizontal(|ui| {
            if ui.add(secondary_button("\u{F0027} Böl")).clicked() {
                self.timeline.split_selected();
            }
            if ui.add(secondary_button("\u{F0028} Sesi Ayır")).clicked() {
                self.tl_extract_audio();
            }
            if ui.add(danger_button("\u{F001E} Sil")).clicked() {
                self.timeline.delete_selected();
                self.tl_playing_clip = None;
                self.stop_preview_audio();
            }
        });

        let mut run_auto = false;
            ui.add_space(6.0);
            ui.label(RichText::new("\u{F0026} Otomatik böl + geçiş").size(12.0).strong());
            ui.add(
                egui::Slider::new(&mut self.tl_auto_len, 2.0..=120.0)
                    .text("Parça (sn)")
                    .fixed_decimals(0),
            );
            ui.add(
                egui::Slider::new(&mut self.tl_auto_tdur, 0.2..=2.0)
                    .text("Geçiş (sn)")
                    .fixed_decimals(1),
            );
            ui.checkbox(&mut self.tl_auto_random, "Rastgele efekt (kapalıysa Fade)");
            if ui
                .add(primary_button("\u{F0027} Böl ve geçişleri ekle"))
                .clicked()
            {
                run_auto = true;
            }
            if !self.tl_auto_msg.is_empty() {
                muted(ui, self.tl_auto_msg.clone());
            }

        if run_auto {
            let n = self.timeline.auto_split_with_transitions(
                self.tl_auto_len as f64,
                self.tl_auto_tdur as f64,
                self.tl_auto_random,
                "fade",
            );
            self.tl_auto_msg = if n == 0 {
                "Klip seçilen parça süresinden kısa; bölünemedi.".to_string()
            } else {
                format!("{n} parçaya bölündü, {} geçiş eklendi.", n - 1)
            };
        }

        if let Some(c) = self.timeline.clips.iter().find(|c| c.uid == uid) {
            let mut active = Vec::new();
            if c.effects.brightness != 0.0 {
                active.push("parlaklık");
            }
            if c.effects.contrast != 1.0 {
                active.push("kontrast");
            }
            if c.effects.saturation != 1.0 {
                active.push("doygunluk");
            }
            if c.effects.has_color_grade() {
                active.push("renk düzenleme");
            }
            if c.effects.blur > 0.0 {
                active.push("blur");
            }
            if c.effects.bw {
                active.push("S/B");
            }
            if c.effects.sepia {
                active.push("sepya");
            }
            if c.effects.mirror {
                active.push("ayna");
            }
            if c.effects.rotate {
                active.push("döndür");
            }
            if c.effects.vignette {
                active.push("vignette");
            }
            if active.is_empty() {
                muted(ui, "Aktif efekt yok.");
            } else {
                muted(ui, format!("Aktif: {}", active.join(", ")));
            }
        }
    }

    fn tl_props_text(&mut self, ui: &mut egui::Ui) {
        if ui
            .add(
                primary_button("\u{F0065}  Yeni Metin Ekle")
                    .min_size(egui::vec2(ui.available_width(), 32.0)),
            )
            .clicked()
        {
            self.tl_new_text();
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(secondary_button("\u{F0024} Alt Yazı Ekle"))
                .on_hover_text("Altta ortalı, kenarlıklı alt yazı ekler")
                .clicked()
            {
                self.tl_new_subtitle();
            }
            if ui
                .add(secondary_button("\u{F001D} SRT Aç"))
                .on_hover_text("SRT/VTT dosyasından alt yazıları içe aktar (klip seçiliyse onun başlangıcına göre)")
                .clicked()
            {
                self.tl_import_srt();
            }
            if ui
                .add(secondary_button("\u{F001C} SRT Kaydet"))
                .on_hover_text("Alt yazıları SRT olarak kaydet")
                .clicked()
            {
                self.tl_export_srt();
            }
        });
        ui.add_space(4.0);

        let list: Vec<(Uid, String, f64, f64, i32, i32, bool)> = self
            .timeline
            .texts
            .iter()
            .map(|o| {
                (
                    o.uid,
                    o.text.replace('\n', " "),
                    o.start_time,
                    o.end_time,
                    o.x,
                    o.y,
                    o.subtitle,
                )
            })
            .collect();
        if list.is_empty() {
            muted(ui, "Henüz metin katmanı eklenmedi.");
        }
        for (uid, text, s, e, x, y, is_sub) in list {
            let sel = self.timeline.selected == Selection::Text(uid);
            theme::dark_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} {}",
                                if is_sub { "\u{F0024}" } else { "\u{F0022}" },
                                util::shorten(&text, 20)
                            ))
                            .size(11.5)
                            .color(if sel {
                                theme::accent()
                            } else {
                                theme::txt()
                            }),
                        );
                        muted(ui, format!("{s:.1}→{e:.1}s   [{x},{y}]"));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(secondary_button("\u{F001E}")).clicked() {
                            self.timeline.texts.retain(|o| o.uid != uid);
                            if self.timeline.selected == Selection::Text(uid) {
                                self.timeline.selected = Selection::None;
                            }
                        }
                        if ui.add(secondary_button("\u{F002A}")).clicked() {
                            if let Some(o) = self.timeline.texts.iter().find(|o| o.uid == uid) {
                                self.timeline.text_editor =
                                    Some(crate::timeline::TextEditorState::from_overlay(o));
                            }
                        }
                        if ui.add(secondary_button("\u{F002C}")).clicked() {
                            self.timeline.selected = Selection::Text(uid);
                            self.tl_tab = 1;
                        }
                    });
                });
            });
        }

        if let Selection::Text(uid) = self.timeline.selected {
            if let Some(o) = self.timeline.texts.iter_mut().find(|o| o.uid == uid) {
                ui.add_space(6.0);
                ui.label(
                    RichText::new("\u{F0022} Seçili Metin")
                        .size(12.0)
                        .strong()
                        .color(theme::accent()),
                );
                let is_sub = o.subtitle;
                card(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut o.text)
                            .desired_rows(2)
                            .desired_width(f32::INFINITY),
                    );
                    dialogs::group(ui, "\u{F0023}  Yazı", true, None, |ui| {
                        ui.add(egui::Slider::new(&mut o.size, 12..=220).text("Yazı boyutu"));
                        ui.horizontal(|ui| {
                            egui::ComboBox::from_id_salt("sel_txt_font")
                                .selected_text(o.font.clone())
                                .width(110.0)
                                .show_ui(ui, |ui| {
                                    for f in util::FONT_FAMILIES {
                                        ui.selectable_value(&mut o.font, f.to_string(), f);
                                    }
                                });
                            ui.checkbox(&mut o.bold, "K");
                            ui.checkbox(&mut o.italic, "İ");
                        });
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut o.align, crate::textfx::ALIGN_LEFT, "\u{F0076}");
                            ui.selectable_value(&mut o.align, crate::textfx::ALIGN_CENTER, "\u{F0077}");
                            ui.selectable_value(&mut o.align, crate::textfx::ALIGN_RIGHT, "\u{F0078}");
                            ui.label("Renk:");
                            hex_color_button(ui, &mut o.color);
                        });
                    });
                    dialogs::group(ui, "\u{F0032}  Kenarlık, Gölge, Kutu", false, None, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Kenarlık:");
                            ui.add(egui::Slider::new(&mut o.outline_w, 0..=12));
                            if o.outline_w > 0 {
                                hex_color_button(ui, &mut o.outline_color);
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut o.shadow, "Gölge");
                            ui.checkbox(&mut o.bg_on, "Kutu");
                            if o.bg_on {
                                hex_color_button(ui, &mut o.bg_color);
                            }
                        });
                    });
                    dialogs::group(ui, "\u{F0042}  Animasyon ve Vurgulama", false, None, |ui| {
                        dialogs::text_anim_controls(ui, o);
                    });
                    dialogs::group(ui, "\u{F0042}  Döndürme ve Hareket", false, None, |ui| {
                        motion_controls(ui, "mo_text", &mut o.motion);
                    });
                    dialogs::group(ui, "\u{F002D}  Konum ve Süre", false, None, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("X:");
                            ui.add(egui::DragValue::new(&mut o.x).range(0..=1920));
                            ui.label("Y:");
                            ui.add(egui::DragValue::new(&mut o.y).range(0..=1080));
                        });
                        ui.checkbox(&mut o.fit_screen, "Ekrandan taşmasın");
                        ui.horizontal(|ui| {
                            ui.label("Başlangıç:");
                            ui.add(
                                egui::DragValue::new(&mut o.start_time)
                                    .range(0.0..=36000.0)
                                    .speed(0.05)
                                    .fixed_decimals(2),
                            );
                            ui.label("Bitiş:");
                            ui.add(
                                egui::DragValue::new(&mut o.end_time)
                                    .range(0.0..=36000.0)
                                    .speed(0.05)
                                    .fixed_decimals(2),
                            );
                        });
                    });
                });
                if is_sub
                    && ui
                        .add(secondary_button("\u{F0049}  Bu stili tüm alt yazılara uygula"))
                        .clicked()
                {
                    self.tl_apply_subtitle_style_all(uid);
                }
                if ui.add(secondary_button("\u{F002A}  Ayrıntılı Düzenle")).clicked() {
                    if let Some(ov) = self.timeline.texts.iter().find(|x| x.uid == uid) {
                        self.timeline.text_editor =
                            Some(crate::timeline::TextEditorState::from_overlay(ov));
                    }
                }
            }
        }
    }

    fn tl_props_audio(&mut self, ui: &mut egui::Ui) {
        if ui
            .add(primary_button("\u{F0065}  Ses Ekle").min_size(egui::vec2(ui.available_width(), 32.0)))
            .clicked()
        {
            self.tl_import_audio();
        }
        ui.add_space(4.0);

        let list: Vec<(Uid, String, f64, f64)> = self
            .timeline
            .audios
            .iter()
            .map(|a| (a.uid, a.name.clone(), a.start_time, a.clip_duration()))
            .collect();
        if list.is_empty() {
            muted(ui, "Henüz ses parçası eklenmedi.");
        }
        for (uid, name, start, dur) in list {
            let sel = self.timeline.selected == Selection::Audio(uid);
            theme::dark_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(format!("\u{F0021} {}", util::shorten(&name, 20)))
                                .size(11.5)
                                .color(if sel { theme::accent() } else { theme::txt() }),
                        );
                        muted(ui, format!("@{start:.1}s  •  {dur:.1}s"));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(secondary_button("\u{F001E}")).clicked() {
                            self.timeline.audios.retain(|a| a.uid != uid);
                            if self.timeline.selected == Selection::Audio(uid) {
                                self.timeline.selected = Selection::None;
                            }
                        }
                        if ui.add(secondary_button("\u{F002D}")).clicked() {
                            self.timeline.selected = Selection::Audio(uid);
                            self.tl_tab = 2;
                        }
                    });
                });
            });
        }

        if let Selection::Audio(uid) = self.timeline.selected {
            let mut audio_play = false;
            let mut audio_stop = false;
            let mut audio_snapshot: Option<crate::timeline::AudioTrack> = None;
            if let Some(a) = self.timeline.audios.iter_mut().find(|a| a.uid == uid) {
                ui.add_space(6.0);
                ui.label(
                    RichText::new("\u{F004B} Ses Özellikleri")
                        .size(12.0)
                        .strong()
                        .color(theme::accent()),
                );
                let duration = a.duration;
                card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Başlangıç (sn):");
                        ui.add(
                            egui::DragValue::new(&mut a.start_time)
                                .range(0.0..=36000.0)
                                .speed(0.05)
                                .fixed_decimals(2),
                        );
                        if ui.add(secondary_button("\u{F0003} Kafaya")).clicked() {
                            a.start_time = self.timeline.playhead;
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("Kırpma başlangıcı:");
                        ui.add(
                            egui::DragValue::new(&mut a.trim_start)
                                .range(0.0..=duration)
                                .speed(0.01)
                                .fixed_decimals(2),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Kırpma bitişi:");
                        ui.add(
                            egui::DragValue::new(&mut a.trim_end)
                                .range(0.0..=duration)
                                .speed(0.01)
                                .fixed_decimals(2),
                        );
                    });
                    ui.add(
                        egui::Slider::new(&mut a.volume, 0.0..=4.0)
                            .text("Ses seviyesi")
                            .custom_formatter(|v, _| format!("%{:.0}", v * 100.0))
                            .custom_parser(|s| {
                                s.trim()
                                    .trim_start_matches('%')
                                    .trim_end_matches('%')
                                    .trim()
                                    .parse::<f64>()
                                    .ok()
                                    .map(|v| v / 100.0)
                            }),
                    );
                    ui.horizontal(|ui| {
                        if ui.add(secondary_button("\u{F000B} −10%")).clicked() {
                            a.volume = (a.volume - 0.1).max(0.0);
                        }
                        if ui.add(secondary_button("\u{F000A} +10%")).clicked() {
                            a.volume = (a.volume + 0.1).min(4.0);
                        }
                        if ui.add(secondary_button("%100")).clicked() {
                            a.volume = 1.0;
                        }
                        if ui.add(secondary_button("\u{F000C} Sessiz")).clicked() {
                            a.volume = 0.0;
                        }
                    });
                    muted(ui, format!("Ses süresi: {:.2} sn", a.clip_duration()));
                    ui.add_space(4.0);
                    egui::CollapsingHeader::new(
                        RichText::new("\u{F004A} Ses Efektleri")
                            .size(12.0)
                            .strong()
                            .color(theme::accent()),
                    )
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.checkbox(&mut a.fx.noise, "\u{F0011} Gürültü temizleme (Denoise)");
                        if a.fx.noise {
                            ui.add(
                                egui::Slider::new(&mut a.fx.noise_db, -60.0..=-20.0)
                                    .text("Temizleme gücü (dB)")
                                    .fixed_decimals(0),
                            )
                            .on_hover_text("Değer yükseldikçe (−20) daha güçlü temizler; fazlası sesi bozabilir.");
                        }
                        ui.checkbox(&mut a.fx.loudnorm, "\u{F0010} Ses seviyesini dengele (Normalize)");
                        ui.checkbox(&mut a.fx.compressor, "\u{F0014} Kompresör (ses dinamiğini dengele)");
                        ui.checkbox(&mut a.fx.silence, "\u{F000F} Sessiz bölümleri sil");
                        ui.checkbox(&mut a.fx.vocal_remove, "\u{F0009} Vokal azalt (karaoke)");
                        ui.checkbox(&mut a.fx.echo, "\u{F0013} Yankı (Echo)");
                        ui.checkbox(&mut a.fx.reverse, "\u{F0006} Tersine çevir");
                        ui.add(
                            egui::Slider::new(&mut a.fx.bass, -15.0..=15.0)
                                .text("Bas (dB)")
                                .fixed_decimals(0),
                        );
                        ui.add(
                            egui::Slider::new(&mut a.fx.treble, -15.0..=15.0)
                                .text("Tiz (dB)")
                                .fixed_decimals(0),
                        );
                        ui.add(
                            egui::Slider::new(&mut a.fx.highpass, 0.0..=1000.0)
                                .text("Alçak frekans kes (Hz)")
                                .fixed_decimals(0),
                        )
                        .on_hover_text("Uğultu ve rüzgâr gibi düşük frekanslı gürültüyü keser.");
                        ui.add(
                            egui::Slider::new(&mut a.fx.lowpass, 2000.0..=20000.0)
                                .text("Yüksek frekans kes (Hz)")
                                .fixed_decimals(0),
                        );
                        ui.add(
                            egui::Slider::new(&mut a.fx.pitch, 0.5..=2.0)
                                .text("Ses tonu (Pitch)")
                                .fixed_decimals(2),
                        );
                        ui.add(
                            egui::Slider::new(&mut a.fx.panning, -1.0..=1.0)
                                .text("Denge (Sol↔Sağ)")
                                .fixed_decimals(2),
                        );
                        ui.add(
                            egui::Slider::new(&mut a.fx.fade_in, 0.0..=10.0)
                                .text("Fade In (sn)")
                                .fixed_decimals(1),
                        );
                        ui.add(
                            egui::Slider::new(&mut a.fx.fade_out, 0.0..=10.0)
                                .text("Fade Out (sn)")
                                .fixed_decimals(1),
                        );
                        ui.horizontal(|ui| {
                            if ui.add(secondary_button("\u{F0003} Efektli dinle")).clicked() {
                                audio_play = true;
                            }
                            if ui.add(secondary_button("\u{F0004} Durdur")).clicked() {
                                audio_stop = true;
                            }
                            if ui.add(secondary_button("\u{F006F} Efektleri sıfırla")).clicked() {
                                a.fx = crate::media::AudioEffectsParams::default();
                            }
                        });
                    });
                    audio_snapshot = Some(a.clone());
                });
            }
            if audio_stop {
                self.stop_preview_audio();
            }
            if audio_play {
                if let Some(a) = audio_snapshot.as_ref() {
                    self.start_preview_audio_track(a);
                }
            }
            ui.horizontal(|ui| {
                if ui.add(secondary_button("\u{F0027} Böl")).clicked() {
                    self.timeline.split_selected();
                }
                if ui.add(danger_button("\u{F001E} Sil")).clicked() {
                    self.timeline.delete_selected();
                }
            });
        }
    }

    fn tl_props_transition(&mut self, ui: &mut egui::Ui) {
        muted(
            ui,
            "Seçili klipten sonraki klibe veya iki klip sınırına çift tıklayın.",
        );
        if ui
            .add(
                primary_button("\u{F0026}  Geçiş Efekti Seç")
                    .min_size(egui::vec2(ui.available_width(), 34.0)),
            )
            .clicked()
        {
            self.open_transition_for_selected();
        }
        ui.add_space(4.0);

        let pairs = self.timeline.sorted_pairs();
        if pairs.is_empty() {
            muted(
                ui,
                "Henüz geçiş eklenmedi. Timeline'a en az 2 video ekleyin.",
            );
            return;
        }
        let clips = self.timeline.sorted_clips();
        for (a, b) in pairs {
            let na = clips
                .iter()
                .find(|c| c.uid == a)
                .map(|c| util::shorten(&c.name, 12))
                .unwrap_or_default();
            let nb = clips
                .iter()
                .find(|c| c.uid == b)
                .map(|c| util::shorten(&c.name, 12))
                .unwrap_or_default();
            let t = self.timeline.transition(a, b);
            theme::dark_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        muted(ui, format!("{na}  →  {nb}"));
                        ui.label(
                            RichText::new(format!("{}  {:.1}s", t.display(), t.duration))
                                .size(11.5)
                                .strong()
                                .color(if t.is_cut() {
                                    theme::txt2()
                                } else {
                                    Color32::from_rgb(0xf5, 0x9e, 0x0b)
                                }),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(secondary_button("\u{F002A}")).clicked() {
                            self.timeline.transition_pair = Some((a, b));
                            self.timeline.transition_dur = t.duration as f32;
                            self.timeline.transition_sel = TRANSITIONS
                                .iter()
                                .position(|(_, f, _, _)| *f == t.effect)
                                .unwrap_or(0);
                        }
                        if ui
                            .add(secondary_button("\u{F0029}"))
                            .on_hover_text("Cut yap")
                            .clicked()
                        {
                            self.timeline.set_transition(a, b, Transition::cut());
                        }
                    });
                });
            });
        }
    }

    fn tl_props_asset(&mut self, ui: &mut egui::Ui) {
        if ui
            .add(
                primary_button("\u{F0065}  Yeni Şekil / Görsel Ekle")
                    .min_size(egui::vec2(ui.available_width(), 32.0)),
            )
            .clicked()
        {
            self.tl_new_asset();
        }
        ui.add_space(4.0);

        let list: Vec<(Uid, String, f64, f64)> = self
            .timeline
            .assets
            .iter()
            .map(|a| (a.uid, a.name(), a.start_time, a.end_time))
            .collect();
        if list.is_empty() {
            muted(ui, "Henüz şekil eklenmedi.");
        }
        for (uid, name, s, e) in list {
            let sel = self.timeline.selected == Selection::Asset(uid);
            theme::dark_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(util::shorten(&name, 22))
                                .size(11.5)
                                .color(if sel { theme::accent() } else { theme::txt() }),
                        );
                        muted(ui, format!("{s:.1}s - {e:.1}s"));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(secondary_button("\u{F001E}")).clicked() {
                            self.timeline.assets.retain(|a| a.uid != uid);
                            if self.timeline.selected == Selection::Asset(uid) {
                                self.timeline.selected = Selection::None;
                            }
                        }
                        if ui.add(secondary_button("\u{F002A}")).clicked() {
                            if let Some(a) = self.timeline.assets.iter().find(|a| a.uid == uid) {
                                self.timeline.asset_editor =
                                    Some(crate::timeline::AssetEditorState::from_asset(a));
                            }
                        }
                    });
                });
            });
        }

        if let Selection::Asset(uid) = self.timeline.selected {
            if let Some(a) = self.timeline.assets.iter_mut().find(|a| a.uid == uid) {
                ui.add_space(6.0);
                ui.label(
                    RichText::new("\u{F0025} Seçili Şekil")
                        .size(12.0)
                        .strong()
                        .color(theme::accent()),
                );
                card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("X:");
                        ui.add(egui::DragValue::new(&mut a.x_px).range(0..=1920));
                        ui.label("Y:");
                        ui.add(egui::DragValue::new(&mut a.y_px).range(0..=1080));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Genişlik:");
                        ui.add(egui::DragValue::new(&mut a.w_px).range(1..=1920));
                        ui.label("Yükseklik:");
                        ui.add(egui::DragValue::new(&mut a.h_px).range(1..=1080));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Başlangıç:");
                        ui.add(
                            egui::DragValue::new(&mut a.start_time)
                                .range(0.0..=36000.0)
                                .speed(0.05)
                                .fixed_decimals(2),
                        );
                        ui.label("Bitiş:");
                        ui.add(
                            egui::DragValue::new(&mut a.end_time)
                                .range(0.0..=36000.0)
                                .speed(0.05)
                                .fixed_decimals(2),
                        );
                    });
                    if a.kind != AssetKind::Image {
                        let mut col = preview_color(&a.color);
                        if ui.color_edit_button_srgba(&mut col).changed() {
                            a.color = util::rgb_hex(col.r(), col.g(), col.b());
                        }
                        ui.add(egui::Slider::new(&mut a.thickness, 1..=40).text("Kalınlık"));
                    } else {
                        ui.add(egui::Slider::new(&mut a.opacity, 0.0..=1.0).text("Opaklık"));
                    }
                });
                card(ui, |ui| {
                    ui.label(
                        RichText::new("\u{F0042} Döndürme ve Animasyon")
                            .size(12.0)
                            .strong()
                            .color(theme::accent()),
                    );
                    motion_controls(ui, "mo_asset", &mut a.motion);
                });
                if ui.add(secondary_button("\u{F002A}  Ayrıntılı Düzenle")).clicked() {
                    if let Some(asset) = self.timeline.assets.iter().find(|x| x.uid == uid) {
                        self.timeline.asset_editor =
                            Some(crate::timeline::AssetEditorState::from_asset(asset));
                    }
                }
            }
        }
    }
}

fn text_row_y(row: usize) -> f32 {
    ROW_TEXT_Y + (if text_open() { row.min(timeline::TEXT_ROWS - 1) } else { 0 }) as f32 * ROW_TEXT_STEP
}

fn asset_row_y(row: usize) -> f32 {
    asset_y0() + (if asset_open() { row.min(timeline::ASSET_ROWS - 1) } else { 0 }) as f32 * ROW_ASSET_STEP
}

/// y koordinatından metin satırını (0..TEXT_ROWS) bulur.
fn text_row_at(y: f32) -> Option<usize> {
    if y < ROW_TEXT_Y {
        return None;
    }
    let k = ((y - ROW_TEXT_Y) / ROW_TEXT_STEP) as usize;
    if k >= text_shown() || (y - ROW_TEXT_Y) - k as f32 * ROW_TEXT_STEP > ROW_TEXT_H {
        return None;
    }
    Some(k)
}

/// y koordinatından şekil/görsel satırını (0..ASSET_ROWS) bulur.
fn asset_row_at(y: f32) -> Option<usize> {
    if y < asset_y0() {
        return None;
    }
    let k = ((y - asset_y0()) / ROW_ASSET_STEP) as usize;
    if k >= asset_shown() || (y - asset_y0()) - k as f32 * ROW_ASSET_STEP > ROW_ASSET_H {
        return None;
    }
    Some(k)
}

/// Zaman çizelgesi içindeki y koordinatından üst video katmanını (1..=LAYER_COUNT) bulur.
fn layer_row_at(y: f32) -> Option<usize> {
    if y < layer_y0() {
        return None;
    }
    let k = ((y - layer_y0()) / ROW_LAYER_STEP) as usize;
    if k >= layer_shown() {
        return None;
    }
    if (y - layer_y0()) - k as f32 * ROW_LAYER_STEP <= ROW_LAYER_H {
        Some(k + 1)
    } else {
        None
    }
}

/// Üst katman önizleme karesinin değişip değişmediğini anlamak için efekt/kaynak özeti.
fn layer_hash(c: &timeline::Clip) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    c.path.hash(&mut h);
    format!("{:?}", c.effects).hash(&mut h);
    h.finish()
}

/// Sol kenardan kırpma: kaynak başına ve soldaki komşuya kadar; sağ kenar yerinde kalır.
fn trim_left(c: &mut timeline::Clip, want: f64, others: &[(Uid, f64, f64)]) {
    let speed = (c.speed as f64).max(0.01);
    let end = c.timeline_end();
    let neighbour = others
        .iter()
        .filter(|(_, _, e)| *e <= c.timeline_start + 1e-3)
        .map(|(_, _, e)| *e)
        .fold(0.0, f64::max);
    let min = (c.timeline_start - c.trim_start / speed).max(neighbour);
    let nt = want.max(min).min(end - 0.1).max(0.0);
    c.trim_start =
        (c.trim_start + (nt - c.timeline_start) * speed).clamp(0.0, (c.trim_end - 0.1).max(0.0));
    c.timeline_start = nt;
}

/// Sağ kenardan kırpma: kaynak sonuna ve sağdaki komşuya kadar.
fn trim_right(c: &mut timeline::Clip, want: f64, others: &[(Uid, f64, f64)]) {
    let speed = (c.speed as f64).max(0.01);
    let neighbour = others
        .iter()
        .filter(|(_, s, _)| *s >= c.timeline_end() - 1e-3)
        .map(|(_, s, _)| *s)
        .fold(f64::INFINITY, f64::min);
    let ne = want.min(neighbour).max(c.timeline_start + 0.1);
    c.trim_end = (c.trim_end + (ne - c.timeline_end()) * speed)
        .clamp(c.trim_start + 0.1, c.duration.max(c.trim_start + 0.1));
}

fn resolve_placement(others: &[(Uid, f64, f64)], start: f64, dur: f64, pps: f32) -> (f64, bool) {
    let snap = 12.0 / pps.max(1.0) as f64;
    let mut new_start = start.max(0.0);
    let mut new_end = new_start + dur;

    let mut candidates: Vec<f64> = Vec::new();
    for (_, o_s, o_e) in others {
        if (new_start - o_e).abs() <= snap {
            candidates.push(*o_e);
        }
        if (new_end - o_s).abs() <= snap {
            candidates.push(o_s - dur);
        }
    }
    candidates.sort_by(|a, b| {
        (a - new_start)
            .abs()
            .partial_cmp(&(b - new_start).abs())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    for cand in candidates {
        let cand = cand.max(0.0);
        let cand_end = cand + dur;
        let overlaps = others
            .iter()
            .any(|(_, o_s, o_e)| cand < *o_e && cand_end > *o_s);
        if !overlaps {
            new_start = cand;
            new_end = cand_end;
            break;
        }
    }

    let mut warn = false;
    for (_, o_s, o_e) in others {
        if new_start < *o_e && new_end > *o_s {
            if (new_start - o_e).abs() <= (o_s - new_end).abs() {
                new_start = *o_e;
            } else {
                new_start = o_s - dur;
            }
            new_start = new_start.max(0.0);
            new_end = new_start + dur;
            if new_start < *o_e && new_end > *o_s {
                warn = true;
            }
            break;
        }
    }
    (new_start.max(0.0), warn)
}

fn preview_color(hex: &str) -> Color32 {
    let (r, g, b) = util::hex_rgb(hex);
    Color32::from_rgb(r, g, b)
}

fn tint(hex: &str, alpha: f32) -> Color32 {
    let (r, g, b) = util::hex_rgb(hex);
    Color32::from_rgba_unmultiplied(r, g, b, (alpha.clamp(0.0, 1.0) * 255.0) as u8)
}

fn hex_color_button(ui: &mut egui::Ui, hex: &mut String) {
    let mut col = preview_color(hex);
    if ui.color_edit_button_srgba(&mut col).changed() {
        *hex = util::rgb_hex(col.r(), col.g(), col.b());
    }
}

/// Bir metin / alt yazı katmanını önizleme karesine çizer. Yerleşim (satır kırma, ekrana
/// sığdırma) dışa aktarmayla aynı `textfx::layout` ile hesaplanır.
/// `time`: metnin başlangıcından beri geçen süre (animasyon/vurgu için); None ise animasyonsuz tam görünüm.
/// Önizlemede bir metnin kapladığı dikdörtgen.
/// Döndürme ve giriş / çıkış animasyonu ayarları.
fn motion_controls(ui: &mut egui::Ui, id: &str, m: &mut crate::motion::Motion) {
    use crate::motion as mo;
    ui.add(
        egui::Slider::new(&mut m.rotation, -180.0..=180.0)
            .text("Açı (°)")
            .fixed_decimals(0),
    );
    ui.horizontal(|ui| {
        for deg in [0.0_f32, 90.0, 180.0, -90.0] {
            if ui.small_button(format!("{deg}°")).clicked() {
                m.rotation = deg;
            }
        }
    });
    ui.add(
        egui::Slider::new(&mut m.spin, -360.0..=360.0)
            .text("Sürekli dönme (°/sn)")
            .fixed_decimals(0),
    );
    for (label, suffix, names, kind, dur) in [
        ("Giriş:", "in", &mo::IN_NAMES, &mut m.anim_in, &mut m.in_dur),
        ("Çıkış:", "out", &mo::OUT_NAMES, &mut m.anim_out, &mut m.out_dur),
    ] {
        ui.horizontal(|ui| {
            ui.label(label);
            egui::ComboBox::from_id_salt((id, suffix))
                .selected_text(names.get(*kind as usize).copied().unwrap_or("Yok"))
                .width(140.0)
                .show_ui(ui, |ui| {
                    for (i, name) in names.iter().enumerate() {
                        ui.selectable_value(kind, i as u8, *name);
                    }
                });
        });
        if *kind != mo::NONE {
            ui.add(egui::Slider::new(dur, 0.1..=3.0).text("Süre (sn)"));
        }
    }
    if m.active() && ui.small_button("Sıfırla").clicked() {
        *m = Default::default();
    }
}

/// Önizlemede bir öğenin merkezi etrafında döndürme, ölçekleme ve kaydırma.
#[derive(Clone, Copy)]
struct Xf {
    center: egui::Pos2,
    state: crate::motion::State,
}

impl Xf {
    /// `time`: öğenin başlangıcından beri geçen süre; None ise yalnızca sabit açı uygulanır.
    fn new(
        m: &crate::motion::Motion,
        time: Option<f64>,
        total: f64,
        img: egui::Rect,
        center: egui::Pos2,
    ) -> Self {
        let state = match time {
            Some(t) => m.state(t, total, img.width(), img.height()),
            None => crate::motion::State {
                alpha: 1.0,
                dx: 0.0,
                dy: 0.0,
                scale: 1.0,
                angle: m.rotation.to_radians(),
            },
        };
        Self { center, state }
    }

    fn pt(&self, p: egui::Pos2) -> egui::Pos2 {
        let v = (p - self.center) * self.state.scale;
        self.center
            + egui::emath::Rot2::from_angle(self.state.angle) * v
            + egui::vec2(self.state.dx, self.state.dy)
    }

    fn corners(&self, r: egui::Rect) -> Vec<egui::Pos2> {
        [
            r.left_top(),
            r.right_top(),
            r.right_bottom(),
            r.left_bottom(),
        ]
        .into_iter()
        .map(|p| self.pt(p))
        .collect()
    }

    /// Dokulu dörtgen (döndürülmüş görsel / video karesi).
    fn image(&self, p: &egui::Painter, tex: egui::TextureId, r: egui::Rect, opacity: f32) {
        let a = (opacity * self.state.alpha).clamp(0.0, 1.0);
        let color = Color32::from_white_alpha((a * 255.0) as u8);
        let uvs = [
            egui::pos2(0.0, 0.0),
            egui::pos2(1.0, 0.0),
            egui::pos2(1.0, 1.0),
            egui::pos2(0.0, 1.0),
        ];
        let mut mesh = egui::Mesh::with_texture(tex);
        for (pos, uv) in self.corners(r).into_iter().zip(uvs) {
            mesh.vertices.push(egui::epaint::Vertex { pos, uv, color });
        }
        mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
        p.add(egui::Shape::mesh(mesh));
    }
}

fn text_box(p: &egui::Painter, img: egui::Rect, t: &TextOverlay) -> egui::Rect {
    let mono = matches!(t.font.as_str(), "Consolas" | "Courier New");
    let family = if mono {
        egui::FontFamily::Monospace
    } else {
        egui::FontFamily::Proportional
    };
    let measure = |s: &str, px: f32| -> f32 {
        p.layout_no_wrap(
            s.to_string(),
            egui::FontId::new(px.max(1.0), family.clone()),
            Color32::WHITE,
        )
        .size()
        .x
    };
    let lay = crate::textfx::layout(&t.params(), img.width(), img.height(), &measure);
    egui::Rect::from_min_size(
        img.min + egui::vec2(lay.box_x, lay.box_y),
        egui::vec2(lay.box_w.max(8.0), lay.box_h.max(8.0)),
    )
}

/// Önizlemede bir şekil/görselin dikdörtgeni (çizgide tıklanabilir kalınlık eklenir).
fn asset_rect(img: egui::Rect, a: &Asset) -> egui::Rect {
    let sx = img.width() / timeline::REF_W as f32;
    let sy = img.height() / timeline::REF_H as f32;
    let x = img.left() + a.x_px as f32 * sx;
    let y = img.top() + a.y_px as f32 * sy;
    let w = (a.w_px as f32 * sx).max(4.0);
    if a.kind == AssetKind::Line {
        egui::Rect::from_min_size(egui::pos2(x, y - 4.0), egui::vec2(w, 10.0))
    } else {
        egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(w, (a.h_px as f32 * sy).max(4.0)))
    }
}

fn draw_text_overlay(p: &egui::Painter, img: egui::Rect, t: &TextOverlay, time: Option<f64>) {
    use crate::textfx as tx;
    let mono = matches!(t.font.as_str(), "Consolas" | "Courier New");
    let family = if mono {
        egui::FontFamily::Monospace
    } else {
        egui::FontFamily::Proportional
    };
    let measure = |s: &str, px: f32| -> f32 {
        p.layout_no_wrap(
            s.to_string(),
            egui::FontId::new(px.max(1.0), family.clone()),
            Color32::WHITE,
        )
        .size()
        .x
    };
    let lay = tx::layout(&t.params(), img.width(), img.height(), &measure);
    let k = img.height() / timeline::REF_H as f32;
    let total = (t.end_time - t.start_time).max(0.1);
    let anim = t.anim();
    let (aa, dx, dy) = match time {
        Some(tm) => tx::anim_state(&anim, tm, total, img.width(), img.height()),
        None => (1.0, 0.0, 0.0),
    };
    let shift = egui::vec2(dx, dy);
    let moving = t.motion.active();
    let box_center = img.min
        + egui::vec2(lay.box_x + lay.box_w / 2.0, lay.box_y + lay.box_h / 2.0)
        + shift;
    let xf = Xf::new(&t.motion, time, total, img, box_center);
    let op = t.opacity.clamp(0.0, 1.0) * aa * if moving { xf.state.alpha } else { 1.0 };
    if t.bg_on {
        let r = egui::Rect::from_min_size(
            img.min + egui::vec2(lay.box_x, lay.box_y) + shift,
            egui::vec2(lay.box_w, lay.box_h),
        );
        let color = tint(&t.bg_color, t.bg_opacity * op);
        if moving {
            p.add(egui::Shape::convex_polygon(
                xf.corners(r),
                color,
                egui::Stroke::NONE,
            ));
        } else {
            p.rect_filled(r, 0.0, color);
        }
    }
    let font = egui::FontId::new(lay.px.max(1.0), family.clone());
    // büyüme animasyonunda yazı boyutu yarım puanlık adımlarla ölçeklenir
    let scaled_font = egui::FontId::new(
        ((lay.px * xf.state.scale) * 2.0).round().max(2.0) / 2.0,
        family.clone(),
    );
    let ow = t.outline_w as f32 * k;
    let mut texts: Vec<String> = lay.lines.iter().map(|l| l.text.clone()).collect();
    if let (Some(tm), true) = (time, t.anim_in == tx::ANIM_TYPE) {
        let dur = (t.anim_dur as f64).clamp(0.1, 5.0).min(total * 0.8);
        let n: usize = texts.iter().map(|l| l.chars().count()).sum();
        texts = tx::typed_lines(&texts, tx::typed_chars(n, tm, dur));
    }
    let draw_run = |pos: egui::Pos2, text: &str, col: &str, with_fx: bool| {
        if text.trim().is_empty() {
            return;
        }
        let draw = |off: egui::Vec2, c: Color32| {
            if moving {
                let galley = p.layout_no_wrap(text.to_string(), scaled_font.clone(), c);
                p.add(
                    egui::epaint::TextShape::new(xf.pt(pos + off), galley, c)
                        .with_angle(xf.state.angle),
                );
            } else {
                p.text(pos + off, egui::Align2::LEFT_TOP, text, font.clone(), c);
            }
        };
        if with_fx && t.shadow {
            let d = (lay.px * 0.05).max(1.0);
            draw(egui::vec2(d, d), tint(&t.shadow_color, 0.7 * op));
        }
        if with_fx && ow > 0.0 {
            let oc = tint(&t.outline_color, op);
            for (ox, oy) in [
                (-1.0, 0.0),
                (1.0, 0.0),
                (0.0, -1.0),
                (0.0, 1.0),
                (-0.7, -0.7),
                (0.7, -0.7),
                (-0.7, 0.7),
                (0.7, 0.7),
            ] {
                draw(egui::vec2(ox * ow, oy * ow), oc);
            }
        }
        let main = tint(col, op);
        draw(egui::Vec2::ZERO, main);
        if t.bold {
            draw(egui::vec2((lay.px * 0.03).max(0.5), 0.0), main);
        }
    };
    for (line, text) in lay.lines.iter().zip(texts.iter()) {
        draw_run(
            img.min + egui::vec2(line.x, line.y) + shift,
            text,
            &t.color,
            true,
        );
    }
    // kelime kelime vurgulama (yazılma animasyonuyla birlikte kullanılmaz)
    if let (Some(tm), true) = (time, t.highlight_mode > 0 && t.anim_in != tx::ANIM_TYPE) {
        let lines: Vec<String> = lay.lines.iter().map(|l| l.text.clone()).collect();
        for sp in tx::word_spans(&lines, total) {
            let on = if t.highlight_mode == 1 {
                tm >= sp.t0
            } else {
                tm >= sp.t0 && tm < sp.t1
            };
            if !on {
                continue;
            }
            let line = &lay.lines[sp.line];
            let x = line.x + measure(&sp.prefix, lay.px);
            draw_run(
                img.min + egui::vec2(x, line.y) + shift,
                &sp.word,
                &t.highlight_color,
                false,
            );
        }
    }
}

fn draw_preview_layers(
    p: &egui::Painter,
    img: egui::Rect,
    texts: &[TextOverlay],
    assets: &[Asset],
    asset_tex: &std::collections::HashMap<String, egui::TextureHandle>,
    playhead: f64,
) {
    let sx = img.width() / timeline::REF_W as f32;
    let sy = img.height() / timeline::REF_H as f32;
    // Dışa aktarmayla aynı z-sırası: alt satırlar (büyük row) önce, T1/S1 en üstte.
    let mut tv: Vec<&TextOverlay> = texts.iter().collect();
    tv.sort_by_key(|t| std::cmp::Reverse(t.row));
    let mut av: Vec<&Asset> = assets.iter().collect();
    av.sort_by_key(|a| std::cmp::Reverse(a.row));
    for a in av {
        let x = img.left() + a.x_px as f32 * sx;
        let y = img.top() + a.y_px as f32 * sy;
        let w = (a.w_px as f32 * sx).max(1.0);
        let h = (a.h_px as f32 * sy).max(1.0);
        let color = preview_color(&a.color);
        let thick = (a.thickness as f32 * sy).max(1.0);
        let stroke = egui::Stroke::new(thick, color);
        if a.motion.active() {
            let height = if a.kind == AssetKind::Line { thick } else { h };
            let r = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(w, height));
            let xf = Xf::new(
                &a.motion,
                Some((playhead - a.start_time).max(0.0)),
                (a.end_time - a.start_time).max(0.1),
                img,
                r.center(),
            );
            let faded = color.gamma_multiply(xf.state.alpha);
            let line = egui::Stroke::new((thick * xf.state.scale).max(1.0), faded);
            match a.kind {
                AssetKind::Rect => {
                    p.add(egui::Shape::closed_line(
                        xf.corners(r.shrink(thick * 0.5)),
                        line,
                    ));
                }
                AssetKind::Circle => {
                    let rx = (w * 0.5 - thick * 0.5).max(0.5);
                    let ry = (h * 0.5 - thick * 0.5).max(0.5);
                    let points = (0..64)
                        .map(|i| {
                            let ang = i as f32 / 64.0 * std::f32::consts::TAU;
                            xf.pt(r.center() + egui::vec2(rx * ang.cos(), ry * ang.sin()))
                        })
                        .collect();
                    p.add(egui::Shape::closed_line(points, line));
                }
                AssetKind::Line => {
                    p.add(egui::Shape::convex_polygon(
                        xf.corners(r),
                        faded,
                        egui::Stroke::NONE,
                    ));
                }
                AssetKind::Image => {
                    if let Some(tex) = asset_tex.get(&a.path) {
                        xf.image(p, tex.id(), r, a.opacity);
                    }
                }
            }
            continue;
        }
        match a.kind {
            AssetKind::Rect => {
                p.rect_stroke(
                    egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(w, h)),
                    0.0,
                    stroke,
                    egui::StrokeKind::Inside,
                );
            }
            AssetKind::Circle => {
                // dışa aktarmadaki gibi elips, kalınlık içe doğru
                let c = egui::pos2(x + w * 0.5, y + h * 0.5);
                let rx = (w * 0.5 - thick * 0.5).max(0.5);
                let ry = (h * 0.5 - thick * 0.5).max(0.5);
                let points = (0..=64)
                    .map(|i| {
                        let ang = i as f32 / 64.0 * std::f32::consts::TAU;
                        c + egui::vec2(rx * ang.cos(), ry * ang.sin())
                    })
                    .collect();
                p.add(egui::Shape::line(points, stroke));
            }
            AssetKind::Line => {
                p.rect_filled(
                    egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(w, thick)),
                    0.0,
                    color,
                );
            }
            AssetKind::Image => {
                if let Some(tex) = asset_tex.get(&a.path) {
                    p.image(
                        tex.id(),
                        egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(w, h)),
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        Color32::from_white_alpha((a.opacity.clamp(0.0, 1.0) * 255.0) as u8),
                    );
                }
            }
        }
    }
    // metinler en üstte (dışa aktarmadaki sıra: önce şekil/görsel, sonra metin)
    for t in tv {
        draw_text_overlay(p, img, t, Some((playhead - t.start_time).max(0.0)));
    }
}

// ---------------------------------------------------------------- ana araç şeridi
/// İkon düğmesi: sabit boyutlu, ipucu metinli.
/// Simgeler yazı tipine bağlı değildir; vektör olarak çizilir (kare görünme sorunu olmaz).
fn icon_btn(ui: &mut egui::Ui, icon: &str, tip: &str, enabled: bool) -> bool {
    let (r, g, b) = icon_color(tip);
    let (rect, resp) = ui.allocate_exact_size(
        egui::vec2(36.0, 32.0),
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    let mut fill = Color32::from_rgb(r, g, b);
    if enabled && resp.hovered() {
        fill = fill.gamma_multiply(1.25);
    }
    let mut fg = Color32::WHITE;
    if !enabled {
        fill = fill.gamma_multiply(0.45);
        fg = Color32::from_white_alpha(110);
    }
    let p = ui.painter();
    p.rect_filled(rect, 7.0, fill);
    if enabled && resp.hovered() {
        p.rect_stroke(
            rect,
            7.0,
            egui::Stroke::new(1.5_f32, Color32::from_white_alpha(170)),
            egui::StrokeKind::Inside,
        );
    }
    draw_vec_icon(p, rect.center(), icon, fg, fill);
    resp.on_hover_text(tip).clicked() && enabled
}

/// Simgeyi Aptoza ikon yazı tipiyle (assets/aptoza_icons.ttf) merkeze çizer.
fn draw_vec_icon(p: &egui::Painter, c: egui::Pos2, icon: &str, fg: Color32, _bg: Color32) {
    p.text(
        c,
        egui::Align2::CENTER_CENTER,
        icon,
        egui::FontId::proportional(21.0),
        fg,
    );
}

/// Geri al / yinele düğmesi: yazı tipine bağlı olmayan, çizilmiş kıvrık ok simgesi.
fn undo_redo_btn(ui: &mut egui::Ui, redo: bool, tip: &str, enabled: bool) -> bool {
    let (r, g, b) = icon_color(tip);
    let size = egui::vec2(34.0, 30.0);
    let (rect, resp) = ui.allocate_exact_size(
        size,
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    let mut fill = Color32::from_rgb(r, g, b);
    if enabled && resp.hovered() {
        fill = fill.gamma_multiply(1.25);
    }
    let fg = if enabled {
        Color32::WHITE
    } else {
        Color32::from_white_alpha(90)
    };
    if !enabled {
        fill = fill.gamma_multiply(0.45);
    }
    let p = ui.painter();
    p.rect_filled(rect, 7.0, fill);
    let m: f32 = if redo { -1.0 } else { 1.0 };
    let c = rect.center() + egui::vec2(0.0, 1.0);
    let rad = 7.5_f32;
    let pt = |a: f32| egui::pos2(c.x + m * rad * a.cos(), c.y + rad * a.sin());
    // yay: sağ-alttan başlayıp üstten geçerek sola iner (geri al); yinele aynasıdır
    let a0 = (-20.0_f32).to_radians();
    let a1 = (-205.0_f32).to_radians();
    let n = 20;
    let pts: Vec<egui::Pos2> = (0..=n)
        .map(|i| pt(a0 + (a1 - a0) * i as f32 / n as f32))
        .collect();
    p.add(egui::Shape::line(pts, egui::Stroke::new(2.2_f32, fg)));
    // ok başı
    let tip_p = pt(a1);
    let dir = egui::vec2(m * a1.sin(), -a1.cos()).normalized();
    let perp = egui::vec2(-dir.y, dir.x);
    let base = tip_p - dir * 1.0;
    p.add(egui::Shape::convex_polygon(
        vec![tip_p + dir * 5.0, base + perp * 4.0, base - perp * 4.0],
        fg,
        egui::Stroke::NONE,
    ));
    resp.on_hover_text(tip).clicked() && enabled
}

/// İpucu metnine göre işleve uygun düğme rengi.
fn icon_color(tip: &str) -> (u8, u8, u8) {
    const TABLE: [(&str, (u8, u8, u8)); 27] = [
        ("Yeni proje", (0x1f, 0x4e, 0x8c)),
        ("Proje aç", (0x2f, 0x81, 0xf7)),
        ("Projeyi kaydet", (0x23, 0x86, 0x36)),
        ("Farklı kaydet", (0x0e, 0x8a, 0x7d)),
        ("Geri al", (0x6e, 0x76, 0x81)),
        ("Yinele", (0x6e, 0x76, 0x81)),
        ("Kaydı başlat", (0xe5, 0x28, 0x2d)),
        ("Duraklat", (0xe0, 0x8a, 0x00)),
        ("Kaydı durdur", (0x7c, 0x3a, 0xed)),
        ("Mikrofon", (0x2e, 0xa0, 0x43)),
        ("çizim modu", (0xff, 0x7a, 0x00)),
        ("Video ekle", (0x58, 0x65, 0xf2)),
        ("Ses ekle", (0x2e, 0xa0, 0x43)),
        ("Metin ekle", (0xff, 0x95, 0x00)),
        ("Alt yazı", (0x00, 0x9c, 0xb8)),
        ("Şekil", (0x0d, 0x6e, 0xfd)),
        ("Geçiş", (0x7c, 0x3a, 0xed)),
        ("böl", (0xc9, 0x9a, 0x06)),
        ("Sesi ayır", (0xd6, 0x33, 0x84)),
        ("sesini kapat", (0x38, 0x62, 0x93)),
        ("Seçileni sil", (0xd1, 0x24, 0x2f)),
        ("yakınlaştır", (0x4b, 0x55, 0x63)),
        ("uzaklaştır", (0x4b, 0x55, 0x63)),
        ("dışa aktar", (0xd2, 0x99, 0x22)),
        ("tema", (0x4b, 0x55, 0x63)),
        ("Koyu", (0x4b, 0x55, 0x63)),
        ("", (0x4b, 0x55, 0x63)),
    ];
    let low = tip.to_lowercase();
    for (k, c) in TABLE.iter() {
        if !k.is_empty() && low.contains(&k.to_lowercase()) {
            return *c;
        }
    }
    TABLE[TABLE.len() - 1].1
}

impl App {
    /// Kayıt başlayınca ana pencereyi ekran dışına/küçültülmüş duruma alır, bitince geri getirir.
    /// (İşletim sistemi "simge durumu" yerine küçültme kullanılır: simge durumundaki pencere
    /// güncellenmediği için çizim/araç paneli donardı.)
    pub fn update_main_collapse(&mut self, ctx: &egui::Context) {
        let recording = self.engine.is_active() || self.recording_stopping;
        if recording && self.main_hidden.is_none() && !self.main_user_shown {
            let (pos, size) = ctx.input(|i| {
                let v = i.viewport();
                (v.outer_rect.map(|r| r.min), v.inner_rect.map(|r| r.size()))
            });
            let pos = pos.unwrap_or(egui::pos2(80.0, 60.0));
            let size = size.unwrap_or(egui::vec2(1180.0, 760.0));
            self.main_hidden = Some((pos, size));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1.0, 1.0)));
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(
                -32000.0, -32000.0,
            )));
            ctx.request_repaint();
        } else if !recording {
            self.main_user_shown = false;
            if let Some((pos, size)) = self.main_hidden.take() {
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                ctx.request_repaint();
            }
        }
    }

    /// Yeni (boş) timeline projesi; kaydedilmemiş değişiklik varsa önce sorar.
    pub fn tl_new_project(&mut self, ctx: &egui::Context) {
        if self.timeline.is_dirty() {
            self.tl_pending = Some(TlPending::NewProject);
            return;
        }
        self.tl_new_project_force(ctx);
    }

    pub fn tl_new_project_force(&mut self, ctx: &egui::Context) {
        self.timeline.remove_autosave();
        self.timeline = timeline::TimelineState::default();
        self.timeline.history_reset();
        self.timeline.mark_saved();
        self.tl_playing_clip = None;
        self.tl_drag = None;
        self.stop_preview_audio();
        self.tl_set_status("\u{F0062} Yeni proje.");
        ctx.request_repaint();
    }

    /// Tüm pencerenin üstündeki ikonlu araç şeridi.
    pub fn main_toolbar(&mut self, ctx: &egui::Context) {
        let active = self.engine.is_active();
        let busy = active || self.recording_stopping;
        egui::TopBottomPanel::top("main_toolbar")
            .frame(
                egui::Frame::new()
                    .fill(theme::card())
                    .inner_margin(egui::Margin::symmetric(8, 4)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(3.0, 3.0);
                    // --- proje
                    if icon_btn(ui, "\u{F0017}", "Yeni proje", true) {
                        self.nav = Nav::Timeline;
                        self.tl_new_project(ctx);
                    }
                    if icon_btn(ui, "\u{F0019}", "Proje aç (Ctrl+O)", true) {
                        self.nav = Nav::Timeline;
                        self.tl_open_project(ctx);
                    }
                    if icon_btn(ui, "\u{F001A}", "Projeyi kaydet (Ctrl+S)", true) {
                        self.tl_save_project(false);
                    }
                    if icon_btn(ui, "\u{F001B}", "Farklı kaydet (Ctrl+Shift+S)", true) {
                        self.tl_save_project(true);
                    }
                    ui.separator();
                    if undo_redo_btn(ui, false, "Geri al (Ctrl+Z)", self.timeline.can_undo()) {
                        self.tl_undo(ctx);
                    }
                    if undo_redo_btn(ui, true, "Yinele (Ctrl+Y)", self.timeline.can_redo()) {
                        self.tl_redo(ctx);
                    }
                    ui.separator();

                    // --- kayıt
                    if icon_btn(ui, "\u{F0000}", "Kaydı başlat", !busy) {
                        self.start_recording();
                    }
                    let pause_icon = if self.engine.is_paused() {
                        "\u{F0003}"
                    } else {
                        "\u{F0002}"
                    };
                    if icon_btn(ui, pause_icon, "Duraklat / devam et", active) {
                        self.pause_resume();
                    }
                    if icon_btn(ui, "\u{F0004}", "Kaydı durdur", active && !self.recording_stopping) {
                        self.stop_recording();
                    }
                    let mic = if self.engine.is_muted() {
                        "\u{F0008}"
                    } else {
                        "\u{F0007}"
                    };
                    if icon_btn(
                        ui,
                        mic,
                        "Mikrofonu aç / kapat",
                        active && self.settings.recorder.audio_on,
                    ) {
                        self.engine.toggle_mute();
                    }
                    let draw_tip = if self.draw_mode {
                        "Çizim modunu kapat"
                    } else {
                        "Ekranda çizim modunu aç"
                    };
                    if icon_btn(ui, "\u{F002B}", draw_tip, true) {
                        self.toggle_draw(ctx);
                    }

                    // --- timeline araçları (yalnızca Timeline sekmesinde)
                    if self.nav == Nav::Timeline {
                        ui.separator();
                        if icon_btn(ui, "\u{F001F}", "Video ekle", true) {
                            self.tl_import_videos(ctx);
                        }
                        if icon_btn(ui, "\u{F0021}", "Ses ekle", true) {
                            self.tl_import_audio();
                        }
                        if icon_btn(ui, "\u{F0022}", "Metin ekle", true) {
                            self.tl_new_text();
                        }
                        if icon_btn(ui, "\u{F0024}", "Alt yazı ekle", true) {
                            self.tl_new_subtitle();
                        }
                        if icon_btn(ui, "\u{F0025}", "Şekil / görsel ekle", true) {
                            self.tl_new_asset();
                        }
                        if icon_btn(ui, "\u{F0035}", "Geçiş ekle", true) {
                            self.open_transition_for_selected();
                        }
                        ui.separator();
                        if icon_btn(ui, "\u{F0027}", "Oynatma imlecinde böl", true) {
                            self.tl_split();
                        }
                        if icon_btn(ui, "\u{F000D}", "Sesi ayır", true) {
                            self.tl_extract_audio();
                        }
                        if icon_btn(ui, "\u{F000C}", "Klibin sesini kapat / aç", true) {
                            self.tl_toggle_mute();
                        }
                        if icon_btn(ui, "\u{F001E}", "Seçileni sil (Delete)", true) {
                            self.tl_delete_selected();
                        }
                        if icon_btn(ui, "\u{F001C}", "Videoyu dışa aktar", true) {
                            self.tl_open_export();
                        }
                    }
                    ui.separator();
                    let dir_tip = format!(
                        "Kayıt yolu: {}\n(tıklayarak değiştir)",
                        self.settings.recorder.output_dir
                    );
                    if icon_btn(ui, "\u{F002D}", &dir_tip, true) {
                        self.pick_output_dir();
                    }
                    if icon_btn(ui, "\u{F0018}", "Kayıt klasörünü aç", true) {
                        self.open_output_dir();
                    }
                    ui.separator();
                    let dark = self.settings.dark;
                    if icon_btn(ui, if dark { "\u{F0050}" } else { "\u{F0051}" }, "Koyu / açık tema", true) {
                        self.settings.dark = !dark;
                    }
                    if busy {
                        ui.label(
                            RichText::new(format!("\u{F0000} {}", self.engine.shared.elapsed_str()))
                                .strong()
                                .color(theme::red()),
                        );
                    }
                });
            });
    }
}

// ---------------------------------------------------------------- medya kütüphanesi
const LIB_VIDEO_EXT: &[&str] = &["mp4", "avi", "mkv", "mov", "webm", "flv", "m4v", "wmv"];
const LIB_AUDIO_EXT: &[&str] = &["mp3", "wav", "aac", "ogg", "flac", "m4a", "opus", "wma"];
const LIB_IMAGE_EXT: &[&str] = &["png", "jpg", "jpeg", "bmp", "webp", "tif", "tiff"];

enum LibAction {
    Use(usize),
    Remove(usize),
}

impl App {
    /// Dosya seçtirip medya kütüphanesine ekler.
    pub fn tl_library_import(&mut self) {
        let mut all: Vec<&str> = Vec::new();
        all.extend_from_slice(LIB_VIDEO_EXT);
        all.extend_from_slice(LIB_AUDIO_EXT);
        all.extend_from_slice(LIB_IMAGE_EXT);
        let files = rfd::FileDialog::new()
            .set_title("Medya Kütüphanesine Ekle")
            .add_filter("Tüm medya", &all)
            .add_filter("Video", LIB_VIDEO_EXT)
            .add_filter("Ses", LIB_AUDIO_EXT)
            .add_filter("Görsel", LIB_IMAGE_EXT)
            .pick_files()
            .unwrap_or_default();
        if files.is_empty() {
            return;
        }
        let paths = files
            .iter()
            .map(|f| f.to_string_lossy().to_string())
            .collect();
        self.tl_library_add_paths(paths);
    }

    pub fn tl_library_add_paths(&mut self, paths: Vec<String>) {
        let (mut added, mut dup) = (0usize, 0usize);
        let mut errors: Vec<String> = Vec::new();
        for p in paths {
            match self.timeline.add_to_library(&p) {
                Ok(true) => added += 1,
                Ok(false) => dup += 1,
                Err(e) => errors.push(e),
            }
        }
        if added > 0 || dup > 0 {
            self.tl_tab = 5;
        }
        if added > 0 {
            self.tl_set_status(format!("\u{F0062} {added} dosya medya kütüphanesine eklendi."));
        } else if dup > 0 && errors.is_empty() {
            self.tl_set_status("Seçilen dosyalar zaten kütüphanede.");
        }
        if !errors.is_empty() {
            errors.truncate(5);
            self.error(errors.join("\n\n"));
        }
    }

    /// Kütüphane öğesini timeline'a ekler (video/ses sona; görsel şekil penceresiyle).
    pub fn tl_library_use(&mut self, idx: usize, ctx: &egui::Context) {
        let Some(item) = self.timeline.library.get(idx).cloned() else {
            return;
        };
        if !std::path::Path::new(&item.path).exists() {
            self.error(format!("Dosya bulunamadı:\n{}", item.path));
            return;
        }
        match item.kind {
            timeline::MediaKind::Video => {
                self.timeline.add_clip(item.path);
                self.timeline.regenerate_thumbs(ctx);
                self.tl_set_status(format!("\u{F0062} {} timeline'a eklendi.", item.name));
            }
            timeline::MediaKind::Audio => {
                let start = self
                    .timeline
                    .audios
                    .iter()
                    .map(|a| a.start_time + a.clip_duration())
                    .fold(0.0, f64::max);
                let uid = self.timeline.add_audio(item.path);
                if let Some(a) = self.timeline.audios.iter_mut().find(|a| a.uid == uid) {
                    a.start_time = start;
                }
                self.tl_set_status(format!("\u{F0062} {} timeline'a eklendi.", item.name));
            }
            timeline::MediaKind::Image => {
                let mut ed = timeline::AssetEditorState::new();
                ed.kind = AssetKind::Image;
                if let Ok((iw, ih)) = image::image_dimensions(&item.path) {
                    let (iw, ih) = (iw.max(1) as f32, ih.max(1) as f32);
                    let sc = (960.0 / iw).min(540.0 / ih).min(1.0);
                    ed.w = (iw * sc).round() as i32;
                    ed.h = (ih * sc).round() as i32;
                    ed.x = (timeline::REF_W as i32 - ed.w) / 2;
                    ed.y = (timeline::REF_H as i32 - ed.h) / 2;
                }
                ed.path = item.path;
                ed.start = self.timeline.playhead as f32;
                ed.end = ed.start + 5.0;
                self.timeline.asset_editor = Some(ed);
            }
        }
    }

    /// Kütüphane öğesinin timeline'da kaç yerde kullanıldığı.
    fn tl_library_usage(&self, path: &str) -> usize {
        self.timeline
            .clips
            .iter()
            .filter(|c| c.path == path)
            .count()
            + self
                .timeline
                .audios
                .iter()
                .filter(|a| a.path == path)
                .count()
            + self
                .timeline
                .assets
                .iter()
                .filter(|a| a.path == path)
                .count()
    }

    fn tl_props_library(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if ui
            .add(
                primary_button("\u{F0065}  Medya İçe Aktar")
                    .min_size(egui::vec2(ui.available_width(), 32.0)),
            )
            .clicked()
        {
            self.tl_library_import();
        }
        muted(
            ui,
            "Video, ses ve görselleri buraya ekleyin; \"Ekle\" ile timeline'a alın. Dosyaları pencereye sürükleyip bırakabilirsiniz. Kütüphane projeyle birlikte kaydedilir.",
        );
        ui.add_space(4.0);

        ui.horizontal_wrapped(|ui| {
            for (i, t) in ["Tümü", "Video", "Ses", "Görsel"].iter().enumerate() {
                if ui
                    .selectable_label(self.timeline.lib_filter == i, RichText::new(*t).size(11.5))
                    .clicked()
                {
                    self.timeline.lib_filter = i;
                }
            }
        });
        ui.add(
            egui::TextEdit::singleline(&mut self.timeline.lib_search)
                .hint_text("Ara...")
                .desired_width(ui.available_width()),
        );
        ui.add_space(4.0);

        self.timeline.ensure_lib_thumbs(ctx, 2);

        let filter = self.timeline.lib_filter;
        let query = self.timeline.lib_search.trim().to_lowercase();
        let mut action: Option<LibAction> = None;
        let mut shown = 0usize;

        for (idx, item) in self.timeline.library.iter().enumerate() {
            let kind_ok = match filter {
                1 => item.kind == timeline::MediaKind::Video,
                2 => item.kind == timeline::MediaKind::Audio,
                3 => item.kind == timeline::MediaKind::Image,
                _ => true,
            };
            if !kind_ok || (!query.is_empty() && !item.name.to_lowercase().contains(&query)) {
                continue;
            }
            shown += 1;
            let exists = std::path::Path::new(&item.path).exists();
            let usage = self.tl_library_usage(&item.path);
            let tex = self
                .timeline
                .lib_thumbs
                .get(&item.path)
                .and_then(|t| t.clone());
            let kind_col = match item.kind {
                timeline::MediaKind::Video => Color32::from_rgb(0x58, 0x65, 0xf2),
                timeline::MediaKind::Audio => Color32::from_rgb(0x2e, 0xa0, 0x43),
                timeline::MediaKind::Image => Color32::from_rgb(0xff, 0x95, 0x00),
            };

            theme::dark_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (rect, resp) =
                        ui.allocate_exact_size(egui::vec2(78.0, 48.0), egui::Sense::click());
                    let p = ui.painter();
                    p.rect_filled(rect, 4.0, kind_col.gamma_multiply(0.35));
                    if let Some(tex) = &tex {
                        let s = tex.size_vec2();
                        let sc = (rect.width() / s.x).min(rect.height() / s.y);
                        let img = egui::Rect::from_center_size(rect.center(), s * sc);
                        p.image(
                            tex.id(),
                            img,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    } else {
                        p.text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            item.kind.label().to_uppercase(),
                            egui::FontId::proportional(12.0),
                            Color32::WHITE,
                        );
                    }
                    p.rect_stroke(
                        rect,
                        4.0,
                        egui::Stroke::new(1.0_f32, kind_col),
                        egui::StrokeKind::Inside,
                    );
                    let resp =
                        resp.on_hover_text(format!("{}\n(Çift tıkla: timeline'a ekle)", item.path));
                    if resp.double_clicked() {
                        action = Some(LibAction::Use(idx));
                    }

                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(util::shorten(&item.name, 24))
                                .size(12.0)
                                .strong()
                                .color(theme::txt()),
                        );
                        let meta = if item.kind == timeline::MediaKind::Image {
                            item.kind.label().to_string()
                        } else {
                            format!("{}  •  {}", item.kind.label(), util::mmss(item.duration))
                        };
                        ui.label(RichText::new(meta).size(10.5).color(kind_col));
                        if !exists {
                            ui.label(
                                RichText::new("\u{F0061} Dosya bulunamadı")
                                    .size(10.5)
                                    .color(theme::red()),
                            );
                        } else if usage > 0 {
                            ui.label(
                                RichText::new(format!("Timeline'da {usage} yerde"))
                                    .size(10.5)
                                    .color(theme::txt2()),
                            );
                        }
                        ui.horizontal(|ui| {
                            if ui
                                .add_enabled(exists, secondary_button("\u{F0065} Ekle"))
                                .clicked()
                            {
                                action = Some(LibAction::Use(idx));
                            }
                            if ui
                                .add(secondary_button("Kaldır"))
                                .on_hover_text("Kütüphaneden kaldır (dosya silinmez)")
                                .clicked()
                            {
                                action = Some(LibAction::Remove(idx));
                            }
                        });
                    });
                });
            });
            ui.add_space(3.0);
        }

        if self.timeline.library.is_empty() {
            ui.add_space(6.0);
            muted(ui, "Kütüphane boş.");
        } else if shown == 0 {
            muted(ui, "Eşleşen medya yok.");
        }

        match action {
            Some(LibAction::Use(i)) => self.tl_library_use(i, ctx),
            Some(LibAction::Remove(i)) => {
                if i < self.timeline.library.len() {
                    let it = self.timeline.library.remove(i);
                    self.timeline.lib_thumbs.remove(&it.path);
                    self.tl_set_status(format!("\u{F0062} {} kütüphaneden kaldırıldı.", it.name));
                }
            }
            None => {}
        }
    }
}
