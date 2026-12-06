//! "PDF Anlatım" sekmesi: PDF aç, sayfa değiştir, yakınlaştır/uzaklaştır, üzerine çiz,
//! lazer işaretçi / spot ışığı / beyaz tahta ile ders anlat, çizimli PDF olarak kaydet.
//! Anlatımı kaydetmek için Kayıt sekmesinden ekran kaydını başlatmanız yeterlidir.
use super::*;
use crate::icons::ic;
use crate::pdf::{self, Ann, PageInfo, PageJob, PdfDoc};
use super::egui::{pos2, vec2, Align2, FontId, Key, Pos2, Rect, Sense, Shape, Stroke};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};

const BOARD: usize = usize::MAX;
const BOARD_SIZE: (f32, f32) = (1280.0, 720.0);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PTool {
    Hand,
    Pen,
    Highlighter,
    Line,
    Arrow,
    Rect,
    Ellipse,
    Text,
    Eraser,
    Laser,
    Spot,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ZoomMode {
    FitWidth,
    FitPage,
    Custom,
}

#[derive(Default)]
pub struct PageAnn {
    pub items: Vec<Ann>,
    hist: Vec<Vec<Ann>>,
    redo: Vec<Vec<Ann>>,
}

pub struct PdfState {
    doc: Option<PdfDoc>,
    page: usize,
    zoom_mode: ZoomMode,
    zoom: f32,
    tool: PTool,
    color: [u8; 3],
    thick: f32,
    anns: HashMap<usize, PageAnn>,
    tex: HashMap<usize, (u32, egui::TextureHandle)>,
    thumbs: HashMap<usize, egui::TextureHandle>,
    pending: HashSet<(usize, u8)>,
    cur: Option<Ann>,
    drag_start: Option<(f32, f32)>,
    erase_snapshot: bool,
    text_edit: Option<((f32, f32), String, bool)>,
    board: bool,
    board_bg: [u8; 3],
    show_thumbs: bool,
    focus: bool,
    trail: Vec<(Pos2, Instant)>,
    spot_r: f32,
    timer_start: Option<Instant>,
    timer_acc: Duration,
    last_flip: Option<Instant>,
    status: String,
    error: String,
    export_rx: Option<mpsc::Receiver<Result<PathBuf, String>>>,
    export_prog: Option<(Arc<AtomicUsize>, usize)>,
    /// PDF kapatılırken çizimler varsa onay bekleniyor.
    close_confirm: bool,
}

impl Default for PdfState {
    fn default() -> Self {
        Self {
            doc: None,
            page: 0,
            zoom_mode: ZoomMode::FitWidth,
            zoom: 1.0,
            tool: PTool::Hand,
            color: [255, 68, 68],
            thick: 3.0,
            anns: HashMap::new(),
            tex: HashMap::new(),
            thumbs: HashMap::new(),
            pending: HashSet::new(),
            cur: None,
            drag_start: None,
            erase_snapshot: false,
            text_edit: None,
            board: false,
            board_bg: [255, 255, 255],
            show_thumbs: true,
            focus: false,
            trail: Vec::new(),
            spot_r: 120.0,
            timer_start: None,
            timer_acc: Duration::ZERO,
            last_flip: None,
            status: String::new(),
            error: String::new(),
            export_rx: None,
            export_prog: None,
            close_confirm: false,
        }
    }
}

use std::path::PathBuf;

// ------------------------------------------------------------------ yardımcılar
fn key_of(st: &PdfState) -> usize {
    if st.board {
        BOARD
    } else {
        st.page
    }
}

fn dims(st: &PdfState) -> Option<PageInfo> {
    if st.board {
        return Some(PageInfo {
            w: BOARD_SIZE.0,
            h: BOARD_SIZE.1,
        });
    }
    st.doc.as_ref().and_then(|d| d.pages.get(st.page)).copied()
}

fn page_count(st: &PdfState) -> usize {
    st.doc.as_ref().map(|d| d.pages.len()).unwrap_or(0)
}

fn c32(c: [u8; 3], a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], a)
}

fn sp(o: Pos2, z: f32, p: (f32, f32)) -> Pos2 {
    pos2(o.x + p.0 * z, o.y + p.1 * z)
}

fn snapshot(st: &mut PdfState) {
    let k = key_of(st);
    let pa = st.anns.entry(k).or_default();
    pa.hist.push(pa.items.clone());
    if pa.hist.len() > 100 {
        pa.hist.remove(0);
    }
    pa.redo.clear();
}

fn undo(st: &mut PdfState) {
    let k = key_of(st);
    if let Some(pa) = st.anns.get_mut(&k) {
        if let Some(prev) = pa.hist.pop() {
            let cur = std::mem::replace(&mut pa.items, prev);
            pa.redo.push(cur);
        }
    }
}

fn redo(st: &mut PdfState) {
    let k = key_of(st);
    if let Some(pa) = st.anns.get_mut(&k) {
        if let Some(next) = pa.redo.pop() {
            let cur = std::mem::replace(&mut pa.items, next);
            pa.hist.push(cur);
        }
    }
}

fn clear_page(st: &mut PdfState) {
    snapshot(st);
    let k = key_of(st);
    if let Some(pa) = st.anns.get_mut(&k) {
        pa.items.clear();
    }
}

fn change_page(st: &mut PdfState, new: usize) {
    let n = page_count(st);
    if n == 0 || st.board {
        return;
    }
    let new = new.min(n - 1);
    if new != st.page {
        st.page = new;
        st.cur = None;
        st.drag_start = None;
        st.text_edit = None;
        st.last_flip = Some(Instant::now());
    }
}

fn set_zoom(st: &mut PdfState, z: f32) {
    st.zoom_mode = ZoomMode::Custom;
    st.zoom = z.clamp(0.25, 6.0);
}

fn open_pdf(st: &mut PdfState, path: &std::path::Path) {
    match PdfDoc::open(path) {
        Ok(d) => {
            st.doc = Some(d);
            st.page = 0;
            st.anns.retain(|k, _| *k == BOARD);
            st.tex.clear();
            st.thumbs.clear();
            st.pending.clear();
            st.cur = None;
            st.text_edit = None;
            st.board = false;
            st.zoom_mode = ZoomMode::FitWidth;
            st.error.clear();
            st.status = format!(
                "{} açıldı ({} sayfa)",
                path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
                page_count(st)
            );
        }
        Err(e) => st.error = e,
    }
}

/// Açık PDF'i kapatır; PDF üzerindeki çizimler atılır (beyaz tahta çizimleri korunur).
fn close_pdf(st: &mut PdfState) {
    let name = st
        .doc
        .as_ref()
        .map(|d| d.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default())
        .unwrap_or_default();
    st.doc = None;
    st.page = 0;
    st.anns.retain(|k, _| *k == BOARD);
    st.tex.clear();
    st.thumbs.clear();
    st.pending.clear();
    st.cur = None;
    st.drag_start = None;
    st.text_edit = None;
    st.trail.clear();
    st.close_confirm = false;
    st.zoom_mode = ZoomMode::FitWidth;
    st.error.clear();
    st.status = format!("{name} kapatıldı. Yeni bir PDF açabilirsiniz.");
}

fn pick_pdf(st: &mut PdfState) {
    if let Some(p) = rfd::FileDialog::new()
        .set_title("PDF Aç")
        .add_filter("PDF", &["pdf"])
        .pick_file()
    {
        open_pdf(st, &p);
    }
}

fn tool_btn(ui: &mut egui::Ui, icon: &str, tip: &str, selected: bool) -> bool {
    let fg = if selected { Color32::WHITE } else { theme::txt() };
    let fill = if selected { theme::accent() } else { theme::card2() };
    ui.add(
        egui::Button::new(RichText::new(icon).size(18.0).color(fg))
            .fill(fill)
            .corner_radius(7)
            .min_size(vec2(34.0, 30.0)),
    )
    .on_hover_text(tip)
    .clicked()
}

fn small_btn(ui: &mut egui::Ui, icon: &str, tip: &str, enabled: bool) -> bool {
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(icon).size(16.0).color(theme::txt()))
            .fill(theme::card2())
            .corner_radius(7)
            .min_size(vec2(30.0, 28.0)),
    )
    .on_hover_text(tip)
    .clicked()
}

fn fmt_time(d: Duration) -> String {
    let s = d.as_secs();
    format!("{:02}:{:02}", s / 60, s % 60)
}

// ------------------------------------------------------------------ çizim (ekran)
fn stroke_path(p: &egui::Painter, pts: &[(f32, f32)], color: Color32, w: f32, o: Pos2, z: f32) {
    if pts.is_empty() {
        return;
    }
    if pts.len() == 1 {
        p.circle_filled(sp(o, z, pts[0]), w / 2.0, color);
        return;
    }
    let v: Vec<Pos2> = pts.iter().map(|q| sp(o, z, *q)).collect();
    p.add(Shape::line(v, Stroke::new(w, color)));
    p.circle_filled(sp(o, z, pts[0]), w / 2.0, color);
    p.circle_filled(sp(o, z, pts[pts.len() - 1]), w / 2.0, color);
}

fn paint_ann(p: &egui::Painter, a: &Ann, o: Pos2, z: f32) {
    match a {
        Ann::Pen { pts, col, w } => {
            let sm = crate::draw::smooth_path(pts);
            stroke_path(p, &sm, c32(*col, 255), w * z, o, z);
        }
        Ann::Hl { pts, col, w } => {
            let sm = crate::draw::smooth_path(pts);
            stroke_path(p, &sm, c32(*col, (pdf::HL_ALPHA * 255.0) as u8), w * z, o, z);
        }
        Ann::Line { a, b, col, w } => {
            p.line_segment([sp(o, z, *a), sp(o, z, *b)], Stroke::new(w * z, c32(*col, 255)));
        }
        Ann::Arrow { a, b, col, w } => {
            let st = Stroke::new(w * z, c32(*col, 255));
            p.line_segment([sp(o, z, *a), sp(o, z, *b)], st);
            for h in pdf::arrow_head(*a, *b, *w) {
                p.line_segment([sp(o, z, *b), sp(o, z, h)], st);
            }
        }
        Ann::Rect { a, b, col, w } => {
            let v: Vec<Pos2> = pdf::rect_corners(*a, *b).iter().map(|q| sp(o, z, *q)).collect();
            p.add(Shape::closed_line(v, Stroke::new(w * z, c32(*col, 255))));
        }
        Ann::Ellipse { a, b, col, w } => {
            let v: Vec<Pos2> = pdf::ellipse_points(*a, *b, 72).iter().map(|q| sp(o, z, *q)).collect();
            p.add(Shape::closed_line(v, Stroke::new(w * z, c32(*col, 255))));
        }
        Ann::Text { p: tp, text, col, size } => {
            p.text(
                sp(o, z, *tp),
                Align2::LEFT_TOP,
                text,
                FontId::proportional(size * z),
                c32(*col, 255),
            );
        }
    }
}

// ------------------------------------------------------------------ ana arayüz
pub fn ui(st: &mut PdfState, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let ppp = ctx.pixels_per_point();

    // ---- arka plan sonuçları
    if let Some(doc) = &st.doc {
        while let Ok(r) = doc.rx.try_recv() {
            st.pending.remove(&(r.page, r.tag));
            if r.w == 0 {
                continue;
            }
            let img = egui::ColorImage::from_rgba_unmultiplied([r.w as usize, r.h as usize], &r.rgba);
            let h = ctx.load_texture(format!("pdf_{}_{}", r.page, r.tag), img, egui::TextureOptions::LINEAR);
            if r.tag == 1 {
                st.thumbs.insert(r.page, h);
            } else {
                st.tex.insert(r.page, (r.width, h));
            }
        }
        if !st.pending.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(30));
        }
    }
    if let Some(rx) = &st.export_rx {
        if let Ok(res) = rx.try_recv() {
            match res {
                Ok(p) => st.status = format!("Kaydedildi: {}", p.display()),
                Err(e) => st.error = e,
            }
            st.export_rx = None;
            st.export_prog = None;
        } else {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    // ---- sürükle-bırak ile PDF aç
    let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
    if let Some(p) = dropped.iter().find(|p| p.extension().map(|e| e.eq_ignore_ascii_case("pdf")).unwrap_or(false)) {
        open_pdf(st, p);
    }

    // ---- PDF kapatma onayı (çizimler varsa)
    if st.close_confirm {
        let mut yes = false;
        let mut no = false;
        egui::Window::new(format!("{} PDF'i kapat", ic::CROSS))
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(&ctx, |ui| {
                ui.label("PDF üzerindeki çizimler kaybolacak. Önce \"Çizimli PDF\" veya \"PNG\" olarak kaydetmediyseniz geri alamazsınız.");
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.add(danger_button("Kapat")).clicked() {
                        yes = true;
                    }
                    if ui.add(secondary_button("Vazgeç")).clicked() {
                        no = true;
                    }
                });
            });
        if yes {
            close_pdf(st);
        }
        if no {
            st.close_confirm = false;
        }
    }

    // ---- klavye kısayolları
    if !ctx.wants_keyboard_input() {
        let (prev, next, home, end, zin, zout, zfit, ctrl_z, ctrl_y, del, esc, keys) = ctx.input(|i| {
            let m = i.modifiers;
            let plain = !m.ctrl && !m.command && !m.alt;
            let mut k: Vec<PTool> = Vec::new();
            if plain {
                for (key, t) in [
                    (Key::V, PTool::Hand),
                    (Key::P, PTool::Pen),
                    (Key::H, PTool::Highlighter),
                    (Key::L, PTool::Laser),
                    (Key::S, PTool::Spot),
                    (Key::E, PTool::Eraser),
                    (Key::T, PTool::Text),
                    (Key::R, PTool::Rect),
                    (Key::O, PTool::Ellipse),
                    (Key::A, PTool::Arrow),
                    (Key::I, PTool::Line),
                ] {
                    if i.key_pressed(key) {
                        k.push(t);
                    }
                }
            }
            (
                i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::PageUp),
                i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::PageDown) || i.key_pressed(Key::Space),
                i.key_pressed(Key::Home),
                i.key_pressed(Key::End),
                plain && (i.key_pressed(Key::Plus) || i.key_pressed(Key::Equals)),
                plain && i.key_pressed(Key::Minus),
                (m.ctrl || m.command) && i.key_pressed(Key::Num0),
                (m.ctrl || m.command) && !m.shift && i.key_pressed(Key::Z),
                ((m.ctrl || m.command) && i.key_pressed(Key::Y)) || ((m.ctrl || m.command) && m.shift && i.key_pressed(Key::Z)),
                i.key_pressed(Key::Delete),
                i.key_pressed(Key::Escape),
                k,
            )
        });
        let cur = st.page;
        if prev {
            change_page(st, cur.saturating_sub(1));
        }
        if next {
            change_page(st, cur + 1);
        }
        if home {
            change_page(st, 0);
        }
        if end {
            let n = page_count(st);
            change_page(st, n.saturating_sub(1));
        }
        if zin {
            let z = st.zoom * 1.15;
            set_zoom(st, z);
        }
        if zout {
            let z = st.zoom / 1.15;
            set_zoom(st, z);
        }
        if zfit {
            st.zoom_mode = ZoomMode::FitWidth;
        }
        if ctrl_z {
            undo(st);
        }
        if ctrl_y {
            redo(st);
        }
        if del {
            clear_page(st);
        }
        if esc {
            st.tool = PTool::Hand;
            st.focus = false;
        }
        if let Some(t) = keys.last() {
            st.tool = *t;
        }
    }

    // ---- üst araç çubuğu
    let n = page_count(st);
    egui::TopBottomPanel::top("pdf_bar")
        .frame(egui::Frame::new().fill(theme::card()).inner_margin(egui::Margin::symmetric(8, 6)))
        .show_inside(ui, |ui| {
            if !st.focus {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    if ui.add(primary_button(&format!("{}  PDF Aç", ic::FOLDER_OPEN))).clicked() {
                        pick_pdf(st);
                    }
                    if st.doc.is_some() {
                        let busy = st.export_rx.is_some();
                        if ui
                            .add_enabled(!busy, secondary_button(&format!("{}  PDF'i Kapat", ic::CROSS)))
                            .on_hover_text("Açık PDF'i kapatır; ardından başka bir PDF açabilirsiniz.")
                            .clicked()
                        {
                            if st.anns.keys().any(|k| *k != BOARD) {
                                st.close_confirm = true;
                            } else {
                                close_pdf(st);
                            }
                        }
                    }
                    if tool_btn(ui, ic::BOARD, "Beyaz tahta (PDF yerine boş sayfa)", st.board) {
                        st.board = !st.board;
                        st.cur = None;
                        st.text_edit = None;
                    }
                    if st.board {
                        for (c, tip) in [([255, 255, 255], "Beyaz"), ([20, 24, 30], "Siyah"), ([34, 85, 60], "Yeşil tahta")] {
                            let (r, resp) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::click());
                            ui.painter().rect_filled(r, 4, c32(c, 255));
                            if st.board_bg == c {
                                ui.painter().rect_stroke(r, 4, Stroke::new(2.0_f32, theme::accent()), egui::StrokeKind::Outside);
                            }
                            if resp.on_hover_text(tip).clicked() {
                                st.board_bg = c;
                            }
                        }
                    }
                    ui.separator();
                    let nav_on = n > 0 && !st.board;
                    if small_btn(ui, ic::ARROW_LEFT, "Önceki sayfa (←)", nav_on && st.page > 0) {
                        let p = st.page;
                        change_page(st, p.saturating_sub(1));
                    }
                    let mut disp = st.page + 1;
                    ui.add_enabled_ui(nav_on, |ui| {
                        if ui.add(egui::DragValue::new(&mut disp).range(1..=n.max(1)).speed(0.2)).changed() {
                            change_page(st, disp.saturating_sub(1));
                        }
                    });
                    ui.label(RichText::new(format!("/ {n}")).size(12.0).color(theme::txt2()));
                    if small_btn(ui, ic::ARROW_RIGHT, "Sonraki sayfa (→ / Boşluk)", nav_on && st.page + 1 < n) {
                        let p = st.page;
                        change_page(st, p + 1);
                    }
                    ui.separator();
                    if small_btn(ui, ic::MINUS, "Uzaklaştır (-)", true) {
                        let z = st.zoom / 1.15;
                        set_zoom(st, z);
                    }
                    ui.label(RichText::new(format!("{:.0}%", st.zoom * 100.0)).size(12.0).color(theme::txt()));
                    if small_btn(ui, ic::PLUS, "Yakınlaştır (+ / Ctrl+tekerlek)", true) {
                        let z = st.zoom * 1.15;
                        set_zoom(st, z);
                    }
                    if tool_btn(ui, ic::FIT_W, "Genişliğe sığdır (Ctrl+0)", st.zoom_mode == ZoomMode::FitWidth) {
                        st.zoom_mode = ZoomMode::FitWidth;
                    }
                    if tool_btn(ui, ic::FIT_PAGE, "Sayfaya sığdır (tekerlek sayfa değiştirir)", st.zoom_mode == ZoomMode::FitPage) {
                        st.zoom_mode = ZoomMode::FitPage;
                    }
                    ui.separator();
                    if tool_btn(ui, ic::GRID, "Küçük resimler", st.show_thumbs) {
                        st.show_thumbs = !st.show_thumbs;
                    }
                    if tool_btn(ui, ic::PRESENT, "Odak modu: yalnızca araçlar (Esc ile çık)", false) {
                        st.focus = true;
                        st.show_thumbs = false;
                    }
                    ui.separator();
                    // zamanlayıcı
                    let el = st.timer_acc + st.timer_start.map(|t| t.elapsed()).unwrap_or_default();
                    ui.label(RichText::new(format!("{} {}", ic::TIMER, fmt_time(el))).size(13.0).color(theme::txt()));
                    let running = st.timer_start.is_some();
                    if small_btn(ui, if running { ic::PAUSE } else { ic::PLAY }, "Ders süresi sayacı", true) {
                        if let Some(t) = st.timer_start.take() {
                            st.timer_acc += t.elapsed();
                        } else {
                            st.timer_start = Some(Instant::now());
                        }
                    }
                    if small_btn(ui, ic::RESET, "Sayacı sıfırla", true) {
                        st.timer_start = None;
                        st.timer_acc = Duration::ZERO;
                    }
                    if running {
                        ctx.request_repaint_after(Duration::from_millis(500));
                    }
                });
                ui.add_space(2.0);
            }
            // araçlar
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (t, icon, tip) in [
                    (PTool::Hand, ic::HAND, "Kaydır (V)"),
                    (PTool::Pen, ic::PENCIL, "Kalem (P)"),
                    (PTool::Highlighter, ic::HIGHLIGHTER, "Vurgulayıcı (H)"),
                    (PTool::Line, ic::DIAG, "Çizgi (I)"),
                    (PTool::Arrow, ic::ARROW_RIGHT, "Ok (A)"),
                    (PTool::Rect, ic::RECT_O, "Dikdörtgen (R)"),
                    (PTool::Ellipse, ic::CIRCLE_O, "Elips / daire (O)"),
                    (PTool::Text, ic::TEXT, "Metin (T)"),
                    (PTool::Eraser, ic::ERASER, "Silgi (E)"),
                    (PTool::Laser, ic::LASER, "Lazer işaretçi (L)"),
                    (PTool::Spot, ic::SPOTLIGHT, "Spot ışığı (S)"),
                ] {
                    if tool_btn(ui, icon, tip, st.tool == t) {
                        st.tool = t;
                    }
                }
                ui.separator();
                let mut rgb = st.color;
                if theme::color_strip(ui, &mut rgb) {
                    st.color = rgb;
                }
                ui.add_sized([90.0, 20.0], egui::Slider::new(&mut st.thick, 1.0..=24.0).show_value(false))
                    .on_hover_text(format!("Kalınlık: {:.0}", st.thick));
                ui.separator();
                let k = key_of(st);
                let (can_undo, can_redo) = st
                    .anns
                    .get(&k)
                    .map(|p| (!p.hist.is_empty(), !p.redo.is_empty()))
                    .unwrap_or((false, false));
                if small_btn(ui, ic::UNDO, "Geri al (Ctrl+Z)", can_undo) {
                    undo(st);
                }
                if small_btn(ui, ic::REDO, "Yinele (Ctrl+Y)", can_redo) {
                    redo(st);
                }
                if small_btn(ui, ic::TRASH, "Sayfadaki çizimleri temizle (Del)", true) {
                    clear_page(st);
                }
                if !st.focus {
                    ui.separator();
                    let busy = st.export_rx.is_some();
                    if ui
                        .add_enabled(!busy, secondary_button(&format!("{}  Çizimli PDF", ic::SAVE)))
                        .on_hover_text("Tüm sayfaları çizimleriyle birlikte yeni bir PDF olarak kaydet")
                        .clicked()
                    {
                        start_export(st, true, false);
                    }
                    if ui
                        .add_enabled(!busy, secondary_button(&format!("{}  PNG", ic::IMAGE)))
                        .on_hover_text("Geçerli sayfayı çizimleriyle PNG olarak kaydet")
                        .clicked()
                    {
                        start_export(st, false, true);
                    }
                }
            });
            if st.focus {
                ui.add_space(2.0);
                muted(ui, "Odak modu — Esc ile çıkın. ←/→ sayfa, +/- yakınlaştırma.");
            }
            if let Some((p, total)) = &st.export_prog {
                ui.add(egui::ProgressBar::new(p.load(Ordering::SeqCst) as f32 / (*total).max(1) as f32).text("Kaydediliyor…"));
            }
            if !st.error.is_empty() {
                ui.label(RichText::new(&st.error).size(12.0).color(theme::red()));
            } else if !st.status.is_empty() {
                muted(ui, st.status.clone());
            }
        });

    // ---- küçük resim paneli
    if st.show_thumbs && !st.focus && n > 0 && !st.board {
        egui::SidePanel::left("pdf_thumbs")
            .exact_width(150.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(theme::card()).inner_margin(egui::Margin::symmetric(6, 6)))
            .show_inside(ui, |ui| {
                let row_h = 150.0;
                egui::ScrollArea::vertical()
                    .id_salt("pdf_thumb_scroll")
                    .auto_shrink([false, false])
                    .show_rows(ui, row_h, n, |ui, range| {
                        for i in range {
                            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), row_h - 6.0), Sense::click());
                            let sel = i == st.page;
                            ui.painter().rect_filled(rect, 6, if sel { theme::accent().gamma_multiply(0.35) } else { theme::card2() });
                            let inner = rect.shrink2(vec2(8.0, 6.0));
                            let img_area = Rect::from_min_size(inner.min, vec2(inner.width(), inner.height() - 16.0));
                            if let Some(t) = st.thumbs.get(&i) {
                                let ts = t.size_vec2();
                                let k = (img_area.width() / ts.x).min(img_area.height() / ts.y);
                                let r = Rect::from_center_size(img_area.center(), ts * k);
                                ui.painter().image(t.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                            } else if let Some(doc) = &st.doc {
                                if !st.pending.contains(&(i, 1)) {
                                    doc.request(i, 180, 1);
                                    st.pending.insert((i, 1));
                                }
                            }
                            if st.anns.get(&i).map(|p| !p.items.is_empty()).unwrap_or(false) {
                                ui.painter().circle_filled(rect.right_top() + vec2(-10.0, 10.0), 4.0, theme::accent());
                            }
                            ui.painter().text(
                                pos2(rect.center().x, rect.bottom() - 9.0),
                                Align2::CENTER_CENTER,
                                format!("{}", i + 1),
                                FontId::proportional(12.0),
                                theme::txt(),
                            );
                            if resp.clicked() {
                                change_page(st, i);
                            }
                        }
                    });
            });
    }

    // ---- sayfa alanı
    let Some(info) = dims(st) else {
        ui.add_space(40.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(ic::PDF).size(64.0).color(theme::txt2()));
            h2(ui, "Bir PDF açın");
            muted(ui, "PDF dosyasını pencereye sürükleyip bırakabilir veya \"PDF Aç\" düğmesini kullanabilirsiniz.");
            muted(ui, "PDF olmadan çizim yapmak için beyaz tahtayı seçin.");
            ui.add_space(8.0);
            if ui.add(primary_button(&format!("{}  PDF Aç", ic::FOLDER_OPEN))).clicked() {
                pick_pdf(st);
            }
        });
        return;
    };
    let avail = ui.available_size();
    match st.zoom_mode {
        ZoomMode::FitWidth => st.zoom = ((avail.x - 34.0) / info.w).clamp(0.2, 6.0),
        ZoomMode::FitPage => st.zoom = ((avail.x - 34.0) / info.w).min((avail.y - 24.0) / info.h).clamp(0.2, 6.0),
        ZoomMode::Custom => {}
    }
    let z = st.zoom;
    let disp = vec2(info.w * z, info.h * z);
    let key = key_of(st);

    // doku isteği (kalite için ppp ile çarpılır, 128 px basamaklı)
    if !st.board {
        let want = ((((disp.x * ppp).ceil() as u32) + 127) / 128 * 128).clamp(256, 4096);
        let page = st.page;
        let have = st.tex.get(&page).map(|t| t.0).unwrap_or(0);
        let mut requests: Vec<(usize, u32)> = Vec::new();
        if have < want && !st.pending.contains(&(page, 0)) {
            requests.push((page, want));
        } else if st.pending.is_empty() && page + 1 < n && !st.tex.contains_key(&(page + 1)) {
            requests.push((page + 1, want));
        }
        if let Some(doc) = &st.doc {
            for (pg, w) in requests {
                doc.request(pg, w, 0);
                st.pending.insert((pg, 0));
            }
        }
        if st.tex.len() > 6 {
            let keep = st.page;
            st.tex.retain(|k, _| k.abs_diff(keep) <= 1);
        }
    }

    let tool = st.tool;
    let scroll_out = egui::ScrollArea::both()
        .id_salt(("pdf_scroll", key))
        .auto_shrink([false, false])
        .drag_to_scroll(false)
        .show(ui, |ui| {
            let outer = vec2(disp.x.max(avail.x - 14.0) + 0.0, disp.y + 24.0);
            let (area, _) = ui.allocate_exact_size(outer, Sense::hover());
            let page_rect = Rect::from_min_size(pos2(area.center().x - disp.x / 2.0, area.min.y + 12.0), disp);
            let resp = ui.interact(page_rect, ui.id().with("pdf_page_area"), Sense::click_and_drag());
            let painter = ui.painter().clone();

            // sayfa + gölge
            painter.rect_filled(page_rect.translate(vec2(3.0, 4.0)), 2, Color32::from_black_alpha(70));
            if st.board {
                painter.rect_filled(page_rect, 2, c32(st.board_bg, 255));
            } else {
                painter.rect_filled(page_rect, 2, Color32::WHITE);
                if let Some((_, t)) = st.tex.get(&st.page) {
                    painter.image(t.id(), page_rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                } else {
                    painter.text(page_rect.center(), Align2::CENTER_CENTER, "Sayfa yükleniyor…", FontId::proportional(16.0), Color32::GRAY);
                }
            }
            let origin = page_rect.min;
            let to_page = |p: Pos2| ((p.x - origin.x) / z, (p.y - origin.y) / z);
            let clip = painter.with_clip_rect(page_rect.intersect(ui.clip_rect()));

            // kayıtlı çizimler
            if let Some(pa) = st.anns.get(&key) {
                for a in &pa.items {
                    paint_ann(&clip, a, origin, z);
                }
            }
            if let Some(a) = &st.cur {
                paint_ann(&clip, a, origin, z);
            }

            // imleç
            if resp.hovered() {
                ui.ctx().set_cursor_icon(match tool {
                    PTool::Hand => {
                        if resp.dragged() {
                            egui::CursorIcon::Grabbing
                        } else {
                            egui::CursorIcon::Grab
                        }
                    }
                    PTool::Text => egui::CursorIcon::Text,
                    PTool::Laser | PTool::Spot => egui::CursorIcon::None,
                    _ => egui::CursorIcon::Crosshair,
                });
            }

            // ---- etkileşim
            let pos = resp.interact_pointer_pos().or(resp.hover_pos());
            match tool {
                PTool::Hand => {
                    if resp.dragged() {
                        ui.scroll_with_delta(resp.drag_delta());
                    }
                }
                PTool::Pen | PTool::Highlighter => {
                    let w = if tool == PTool::Highlighter { st.thick * 4.0 } else { st.thick };
                    if resp.drag_started() {
                        if let Some(p) = pos {
                            let q = to_page(p);
                            st.cur = Some(if tool == PTool::Pen {
                                Ann::Pen { pts: vec![q], col: st.color, w }
                            } else {
                                Ann::Hl { pts: vec![q], col: st.color, w }
                            });
                        }
                    } else if resp.dragged() {
                        if let (Some(p), Some(Ann::Pen { pts, .. } | Ann::Hl { pts, .. })) = (pos, st.cur.as_mut()) {
                            let q = to_page(p);
                            if pts.last().map(|l| (l.0 - q.0).hypot(l.1 - q.1) > 0.6 / z.max(0.5)).unwrap_or(true) {
                                pts.push(q);
                            }
                        }
                    }
                    if resp.drag_stopped() {
                        if let Some(a) = st.cur.take() {
                            snapshot(st);
                            st.anns.entry(key).or_default().items.push(a);
                        }
                    }
                }
                PTool::Line | PTool::Arrow | PTool::Rect | PTool::Ellipse => {
                    if resp.drag_started() {
                        st.drag_start = pos.map(to_page);
                    }
                    if resp.dragged() {
                        if let (Some(a), Some(p)) = (st.drag_start, pos) {
                            let (b, col, w) = (to_page(p), st.color, st.thick);
                            st.cur = Some(match tool {
                                PTool::Line => Ann::Line { a, b, col, w },
                                PTool::Arrow => Ann::Arrow { a, b, col, w },
                                PTool::Rect => Ann::Rect { a, b, col, w },
                                _ => Ann::Ellipse { a, b, col, w },
                            });
                        }
                    }
                    if resp.drag_stopped() {
                        st.drag_start = None;
                        if let Some(a) = st.cur.take() {
                            snapshot(st);
                            st.anns.entry(key).or_default().items.push(a);
                        }
                    }
                }
                PTool::Text => {
                    if resp.clicked() {
                        if let Some(p) = pos {
                            st.text_edit = Some((to_page(p), String::new(), true));
                        }
                    }
                }
                PTool::Eraser => {
                    if resp.drag_started() || resp.clicked() {
                        st.erase_snapshot = false;
                    }
                    if resp.dragged() || resp.clicked() {
                        if let Some(p) = pos {
                            let q = to_page(p);
                            let tol = (7.0 / z).max(3.0);
                            let hit = st.anns.get(&key).map(|pa| pa.items.iter().any(|a| a.hit(q, tol))).unwrap_or(false);
                            if hit {
                                if !st.erase_snapshot {
                                    snapshot(st);
                                    st.erase_snapshot = true;
                                }
                                if let Some(pa) = st.anns.get_mut(&key) {
                                    pa.items.retain(|a| !a.hit(q, tol));
                                }
                            }
                        }
                    }
                    if let Some(p) = resp.hover_pos() {
                        clip.circle_stroke(p, 7.0, Stroke::new(1.5_f32, Color32::from_gray(140)));
                    }
                }
                PTool::Laser => {
                    if let Some(p) = resp.hover_pos().or(resp.interact_pointer_pos()) {
                        let now = Instant::now();
                        st.trail.push((p, now));
                    }
                }
                PTool::Spot => {
                    let sd = ui.input(|i| i.smooth_scroll_delta.y);
                    if resp.hovered() && sd != 0.0 {
                        st.spot_r = (st.spot_r + sd * 0.3).clamp(40.0, 400.0);
                    }
                }
            }

            // lazer izi + nokta
            let now = Instant::now();
            st.trail.retain(|(_, t)| now.duration_since(*t).as_secs_f32() < 0.6);
            if tool == PTool::Laser {
                let red = Color32::from_rgb(255, 40, 40);
                for w in st.trail.windows(2) {
                    let age = now.duration_since(w[1].1).as_secs_f32() / 0.6;
                    let a = ((1.0 - age).clamp(0.0, 1.0) * 160.0) as u8;
                    painter.line_segment([w[0].0, w[1].0], Stroke::new(5.0_f32, Color32::from_rgba_unmultiplied(255, 40, 40, a)));
                }
                if let Some(p) = resp.hover_pos() {
                    painter.circle_filled(p, 16.0, Color32::from_rgba_unmultiplied(255, 40, 40, 60));
                    painter.circle_filled(p, 8.0, Color32::from_rgba_unmultiplied(255, 40, 40, 140));
                    painter.circle_filled(p, 4.5, red);
                    painter.circle_filled(p, 1.8, Color32::WHITE);
                }
                if resp.hovered() || !st.trail.is_empty() {
                    ui.ctx().request_repaint();
                }
            } else {
                st.trail.clear();
            }
            // spot ışığı: imleç çevresi dışını karartır (kalın halka ile)
            if tool == PTool::Spot {
                if let Some(p) = resp.hover_pos() {
                    let area = ui.clip_rect();
                    painter
                        .with_clip_rect(area)
                        .add(spotlight_mesh(p, st.spot_r, area, 175));
                    painter.circle_stroke(p, st.spot_r, Stroke::new(1.5_f32, Color32::from_white_alpha(110)));
                    ui.ctx().request_repaint();
                }
            }

            // sayfa değiştirme: sayfaya sığdır modunda tekerlek
            if st.zoom_mode == ZoomMode::FitPage && !st.board && tool != PTool::Spot && resp.hovered() {
                let sd = ui.input(|i| i.raw_scroll_delta.y);
                let ok = st.last_flip.map(|t| t.elapsed() > Duration::from_millis(260)).unwrap_or(true);
                if sd.abs() > 1.0 && ok {
                    let p = st.page;
                    if sd < 0.0 {
                        change_page(st, p + 1);
                    } else {
                        change_page(st, p.saturating_sub(1));
                    }
                }
            }
            // Ctrl+tekerlek / sıkıştırma ile yakınlaştırma
            if resp.hovered() {
                let zd = ui.input(|i| i.zoom_delta());
                if (zd - 1.0).abs() > 0.001 {
                    set_zoom(st, z * zd);
                }
            }
            (page_rect, origin)
        });
    let (page_rect, origin) = scroll_out.inner;

    // ---- metin kutusu
    let mut commit: Option<((f32, f32), String)> = None;
    let mut cancel = false;
    if let Some((tp, buf, first)) = st.text_edit.as_mut() {
        let screen = sp(origin, z, *tp);
        egui::Area::new(egui::Id::new("pdf_text_area"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen)
            .show(&ctx, |ui| {
                theme::card_frame().show(ui, |ui| {
                    let r = ui.add(egui::TextEdit::singleline(buf).desired_width(240.0).hint_text("Metin yazıp Enter'a basın"));
                    if *first {
                        r.request_focus();
                        *first = false;
                    }
                    if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        commit = Some((*tp, buf.clone()));
                    } else if ui.input(|i| i.key_pressed(Key::Escape)) {
                        cancel = true;
                    }
                });
            });
    }
    if let Some((p, text)) = commit {
        st.text_edit = None;
        if !text.trim().is_empty() {
            snapshot(st);
            let k = key_of(st);
            let size = 14.0 + st.thick * 2.0;
            st.anns.entry(k).or_default().items.push(Ann::Text { p, text, col: st.color, size });
        }
    }
    if cancel {
        st.text_edit = None;
    }
    let _ = page_rect;
}

// ------------------------------------------------------------------ dışa aktarma
fn start_export(st: &mut PdfState, as_pdf: bool, current_only: bool) {
    let mut jobs: Vec<PageJob> = Vec::new();
    if st.board || st.doc.is_none() {
        jobs.push(PageJob {
            idx: None,
            w: BOARD_SIZE.0,
            h: BOARD_SIZE.1,
            anns: st.anns.get(&BOARD).map(|p| p.items.clone()).unwrap_or_default(),
            bg: st.board_bg,
        });
    } else if let Some(doc) = &st.doc {
        let range: Vec<usize> = if current_only { vec![st.page] } else { (0..doc.pages.len()).collect() };
        for i in range {
            let pi = doc.pages[i];
            jobs.push(PageJob {
                idx: Some(i),
                w: pi.w,
                h: pi.h,
                anns: st.anns.get(&i).map(|p| p.items.clone()).unwrap_or_default(),
                bg: [255, 255, 255],
            });
        }
    }
    if jobs.is_empty() {
        return;
    }
    let stem = st
        .doc
        .as_ref()
        .and_then(|d| d.path.file_stem().map(|s| s.to_string_lossy().to_string()))
        .unwrap_or_else(|| "tahta".into());
    let (ext, label) = if as_pdf { ("pdf", "PDF") } else { ("png", "PNG") };
    let Some(out) = rfd::FileDialog::new()
        .set_title("Çizimli dosyayı kaydet")
        .set_file_name(format!("{stem}_notlu.{ext}"))
        .add_filter(label, &[ext])
        .save_file()
    else {
        return;
    };
    let tx = match &st.doc {
        Some(d) if jobs[0].idx.is_some() => d.sender(),
        _ => mpsc::channel().0,
    };
    let prog = Arc::new(AtomicUsize::new(0));
    let total = jobs.len();
    let (rtx, rrx) = mpsc::channel();
    let prog2 = prog.clone();
    let out2 = out.clone();
    std::thread::spawn(move || {
        let r = pdf::export(tx, jobs, out2.clone(), as_pdf, prog2).map(|_| out2);
        let _ = rtx.send(r);
    });
    st.export_rx = Some(rrx);
    st.export_prog = Some((prog, total));
    st.error.clear();
    st.status.clear();
}


/// Spot ışığı karartması: imleç çevresindeki daire açık kalır, dışı karartılır.
/// Eskiden 4000 px kalınlıkta bir çember çizgisi kullanılıyordu; egui bu kalınlıkta
/// çizgiyi doğru üretemediği için karartma görünmüyor, yalnızca beyaz halka kalıyordu.
/// Burada karartma doğrudan üçgen ağı (mesh) olarak çizilir; kenarda yumuşak geçiş vardır.
fn spotlight_mesh(c: Pos2, r: f32, area: egui::Rect, alpha: u8) -> egui::Shape {
    use egui::epaint::{Mesh, Vertex, WHITE_UV};
    const N: usize = 96;
    let feather = (r * 0.12).clamp(6.0, 22.0);
    // dış halka tüm görünür alanı kesinlikle kaplasın
    let far = {
        let d = |q: Pos2| (q - c).length();
        d(area.left_top())
            .max(d(area.right_top()))
            .max(d(area.left_bottom()))
            .max(d(area.right_bottom()))
            + 10.0
    }
    .max(r + feather + 10.0);
    let clear = Color32::TRANSPARENT;
    let dark = Color32::from_black_alpha(alpha);
    let mut mesh = Mesh::default();
    // 3 halka: iç (saydam, r) → geçiş sonu (koyu, r+feather) → dış (koyu, far)
    let rings = [(r, clear), (r + feather, dark), (far, dark)];
    for i in 0..N {
        let a = i as f32 / N as f32 * std::f32::consts::TAU;
        let dir = egui::vec2(a.cos(), a.sin());
        for (rad, col) in rings {
            mesh.vertices.push(Vertex { pos: c + dir * rad, uv: WHITE_UV, color: col });
        }
    }
    let ring_n = rings.len() as u32;
    for i in 0..N as u32 {
        let j = (i + 1) % N as u32;
        for k in 0..ring_n - 1 {
            let a0 = i * ring_n + k;
            let a1 = i * ring_n + k + 1;
            let b0 = j * ring_n + k;
            let b1 = j * ring_n + k + 1;
            mesh.add_triangle(a0, a1, b1);
            mesh.add_triangle(a0, b1, b0);
        }
    }
    egui::Shape::mesh(mesh)
}
