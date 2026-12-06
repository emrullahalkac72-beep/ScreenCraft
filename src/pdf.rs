//! PDF modülü arka ucu: pdfium ile sayfa çizimi (ayrı iş parçacığında), PDF üzerindeki
//! çizim/not nesneleri ve çizimli PDF/PNG dışa aktarma.
//!
//! Gereksinim: `pdfium.dll` (https://github.com/bblanchon/pdfium-binaries, win-x64) uygulamanın
//! `.exe` dosyasıyla aynı klasörde bulunmalıdır.
use crate::draw;
use pdfium_render::prelude::*;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

// ------------------------------------------------------------------ belge ve çizici
#[derive(Clone, Copy, Debug)]
pub struct PageInfo {
    /// Sayfa boyutu (PDF noktası).
    pub w: f32,
    pub h: f32,
}

pub struct Rendered {
    pub page: usize,
    /// İstenen genişlik (önbellek anahtarı); gerçek boyut `w`×`h`.
    pub width: u32,
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
    /// 0 = ana görünüm, 1 = küçük resim.
    pub tag: u8,
}

pub enum Req {
    Render {
        page: usize,
        width: u32,
        tag: u8,
        reply: Option<Sender<Rendered>>,
    },
    Quit,
}

pub struct PdfDoc {
    pub path: PathBuf,
    pub pages: Vec<PageInfo>,
    tx: Sender<Req>,
    pub rx: Receiver<Rendered>,
}

impl PdfDoc {
    pub fn open(path: &Path) -> Result<PdfDoc, String> {
        let (tx, rx_req) = channel::<Req>();
        let (res_tx, res_rx) = channel::<Rendered>();
        let (init_tx, init_rx) = channel::<Result<Vec<PageInfo>, String>>();
        let p = path.to_path_buf();
        std::thread::spawn(move || worker(p, rx_req, res_tx, init_tx));
        let pages = init_rx
            .recv()
            .map_err(|_| "PDF çalışanı başlatılamadı.".to_string())??;
        Ok(PdfDoc {
            path: path.to_path_buf(),
            pages,
            tx,
            rx: res_rx,
        })
    }

    pub fn request(&self, page: usize, width: u32, tag: u8) {
        let _ = self.tx.send(Req::Render {
            page,
            width,
            tag,
            reply: None,
        });
    }

    pub fn sender(&self) -> Sender<Req> {
        self.tx.clone()
    }
}

impl Drop for PdfDoc {
    fn drop(&mut self) {
        let _ = self.tx.send(Req::Quit);
    }
}

fn bind() -> Result<Pdfium, String> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_default();
    let bindings = Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path(&exe_dir))
        .or_else(|_| Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path("./")))
        .or_else(|_| Pdfium::bind_to_system_library())
        .map_err(|e| {
            format!(
                "PDFium yüklenemedi ({e}). Windows hata kodu 126 ise pdfium.dll dosyasının kendisi veya bağımlılıklarından biri eksik olabilir. Uygulamanın yanında pdfium.dll bulunduğunu ve Microsoft Visual C++ Redistributable x64 kurulu olduğunu kontrol edin."
            )
        })?;
    Ok(Pdfium::new(bindings))
}

fn worker(
    path: PathBuf,
    rx: Receiver<Req>,
    tx: Sender<Rendered>,
    init: Sender<Result<Vec<PageInfo>, String>>,
) {
    let pdfium = match bind() {
        Ok(p) => p,
        Err(e) => {
            let _ = init.send(Err(e));
            return;
        }
    };
    let doc = match pdfium.load_pdf_from_file(&path, None) {
        Ok(d) => d,
        Err(e) => {
            let _ = init.send(Err(format!("PDF açılamadı: {e}")));
            return;
        }
    };
    let mut infos = Vec::new();
    for page in doc.pages().iter() {
        infos.push(PageInfo {
            w: page.width().value.max(1.0),
            h: page.height().value.max(1.0),
        });
    }
    if infos.is_empty() {
        let _ = init.send(Err("PDF'te sayfa yok.".into()));
        return;
    }
    let _ = init.send(Ok(infos));
    while let Ok(req) = rx.recv() {
        match req {
            Req::Quit => break,
            Req::Render {
                page,
                width,
                tag,
                reply,
            } => {
                let r = render_page(&doc, page, width, tag).unwrap_or(Rendered {
                    page,
                    width,
                    w: 0,
                    h: 0,
                    rgba: Vec::new(),
                    tag,
                });
                match reply {
                    Some(rp) => {
                        let _ = rp.send(r);
                    }
                    None => {
                        let _ = tx.send(r);
                    }
                }
            }
        }
    }
}

fn render_page(doc: &PdfDocument<'_>, page: usize, width: u32, tag: u8) -> Option<Rendered> {
    let p = doc.pages().get(page as u16).ok()?;
    let cfg = PdfRenderConfig::new()
        .set_target_width(width.max(16) as i32)
        .render_form_data(true);
    let bmp = p.render_with_config(&cfg).ok()?;
    let img = bmp.as_image().to_rgba8();
    let (w, h) = img.dimensions();
    Some(Rendered {
        page,
        width,
        w,
        h,
        rgba: img.into_raw(),
        tag,
    })
}

// ------------------------------------------------------------------ çizim nesneleri
/// Sayfa koordinatlarında (PDF noktası) çizim nesnesi; yakınlaştırmadan bağımsızdır.
#[derive(Clone, Debug)]
pub enum Ann {
    Pen { pts: Vec<(f32, f32)>, col: [u8; 3], w: f32 },
    Hl { pts: Vec<(f32, f32)>, col: [u8; 3], w: f32 },
    Line { a: (f32, f32), b: (f32, f32), col: [u8; 3], w: f32 },
    Arrow { a: (f32, f32), b: (f32, f32), col: [u8; 3], w: f32 },
    Rect { a: (f32, f32), b: (f32, f32), col: [u8; 3], w: f32 },
    Ellipse { a: (f32, f32), b: (f32, f32), col: [u8; 3], w: f32 },
    Text { p: (f32, f32), text: String, col: [u8; 3], size: f32 },
}

pub const HL_ALPHA: f32 = 0.38;

fn seg_dist(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 <= 1e-6 {
        0.0
    } else {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0)
    };
    (p.0 - (a.0 + dx * t)).hypot(p.1 - (a.1 + dy * t))
}

pub fn rect_corners(a: (f32, f32), b: (f32, f32)) -> [(f32, f32); 4] {
    [(a.0, a.1), (b.0, a.1), (b.0, b.1), (a.0, b.1)]
}

pub fn ellipse_points(a: (f32, f32), b: (f32, f32), n: usize) -> Vec<(f32, f32)> {
    let (cx, cy) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let (rx, ry) = ((b.0 - a.0).abs() / 2.0, (b.1 - a.1).abs() / 2.0);
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32 * std::f32::consts::TAU;
            (cx + rx * t.cos(), cy + ry * t.sin())
        })
        .collect()
}

/// Ok ucu iki kanat çizgisinin uç noktaları.
pub fn arrow_head(a: (f32, f32), b: (f32, f32), w: f32) -> [(f32, f32); 2] {
    let ang = (b.1 - a.1).atan2(b.0 - a.0);
    let len = 12.0 + w * 2.5;
    [
        (b.0 - len * (ang + 0.45).cos(), b.1 - len * (ang + 0.45).sin()),
        (b.0 - len * (ang - 0.45).cos(), b.1 - len * (ang - 0.45).sin()),
    ]
}

impl Ann {
    /// Silgi için: nokta nesneye `tol` kadar yakın mı?
    pub fn hit(&self, p: (f32, f32), tol: f32) -> bool {
        match self {
            Ann::Pen { pts, w, .. } | Ann::Hl { pts, w, .. } => {
                let t = tol + w / 2.0;
                if pts.len() == 1 {
                    return (p.0 - pts[0].0).hypot(p.1 - pts[0].1) <= t;
                }
                pts.windows(2).any(|s| seg_dist(p, s[0], s[1]) <= t)
            }
            Ann::Line { a, b, w, .. } | Ann::Arrow { a, b, w, .. } => seg_dist(p, *a, *b) <= tol + w / 2.0,
            Ann::Rect { a, b, w, .. } => {
                let c = rect_corners(*a, *b);
                (0..4).any(|i| seg_dist(p, c[i], c[(i + 1) % 4]) <= tol + w / 2.0)
            }
            Ann::Ellipse { a, b, w, .. } => {
                let pts = ellipse_points(*a, *b, 48);
                pts.windows(2).any(|s| seg_dist(p, s[0], s[1]) <= tol + w / 2.0)
            }
            Ann::Text { p: tp, text, size, .. } => {
                let wd = text.chars().count() as f32 * size * 0.56;
                p.0 >= tp.0 - tol && p.0 <= tp.0 + wd + tol && p.1 >= tp.1 - tol && p.1 <= tp.1 + size * 1.25 + tol
            }
        }
    }

    /// RGBA tampona çizer; `s` sayfa noktasından piksele ölçektir.
    pub fn raster(&self, buf: &mut [u8], bw: u32, bh: u32, s: f32) {
        let sc = |p: (f32, f32)| (p.0 * s, p.1 * s);
        let path = |v: &[(f32, f32)]| -> Vec<(f32, f32)> { v.iter().map(|p| sc(*p)).collect() };
        match self {
            Ann::Pen { pts, col, w } => {
                let sm = draw::smooth_path(&path(pts));
                draw::draw_smooth_stroke(buf, bw, bh, &sm, *col, w * s, 1.0);
            }
            Ann::Hl { pts, col, w } => {
                let sm = draw::smooth_path(&path(pts));
                draw::draw_smooth_stroke(buf, bw, bh, &sm, *col, w * s, HL_ALPHA);
            }
            Ann::Line { a, b, col, w } => {
                draw::draw_smooth_stroke(buf, bw, bh, &[sc(*a), sc(*b)], *col, w * s, 1.0);
            }
            Ann::Arrow { a, b, col, w } => {
                draw::draw_smooth_stroke(buf, bw, bh, &[sc(*a), sc(*b)], *col, w * s, 1.0);
                for h in arrow_head(*a, *b, *w) {
                    draw::draw_smooth_stroke(buf, bw, bh, &[sc(*b), sc(h)], *col, w * s, 1.0);
                }
            }
            Ann::Rect { a, b, col, w } => {
                let c = rect_corners(*a, *b);
                let mut v = path(&c);
                v.push(sc(c[0]));
                draw::draw_smooth_stroke(buf, bw, bh, &v, *col, w * s, 1.0);
            }
            Ann::Ellipse { a, b, col, w } => {
                let v = path(&ellipse_points(*a, *b, 72));
                draw::draw_smooth_stroke(buf, bw, bh, &v, *col, w * s, 1.0);
            }
            Ann::Text { p, text, col, size } => {
                draw::draw_text_rgba(buf, bw, bh, text, p.0 * s, p.1 * s, size * s, *col, 1.0);
            }
        }
    }
}

// ------------------------------------------------------------------ dışa aktarma
pub struct PageJob {
    /// `Some(sayfa)` = PDF sayfası; `None` = boş zemin (beyaz tahta).
    pub idx: Option<usize>,
    pub w: f32,
    pub h: f32,
    pub anns: Vec<Ann>,
    pub bg: [u8; 3],
}

/// Sayfaları çizimleriyle birlikte işler; PDF (görüntü sayfalı) veya tek PNG olarak yazar.
pub fn export(
    tx: Sender<Req>,
    jobs: Vec<PageJob>,
    out: PathBuf,
    as_pdf: bool,
    progress: Arc<AtomicUsize>,
) -> Result<(), String> {
    let mut pages: Vec<(f32, f32, Vec<u8>, u32, u32)> = Vec::new();
    for job in jobs.iter() {
        let px_w = ((job.w * 2.0) as u32).clamp(900, 2600);
        let (w, h, mut rgba) = match job.idx {
            Some(i) => {
                let (rtx, rrx) = channel::<Rendered>();
                tx.send(Req::Render {
                    page: i,
                    width: px_w,
                    tag: 9,
                    reply: Some(rtx),
                })
                .map_err(|_| "PDF çalışanı kapandı.".to_string())?;
                let r = rrx.recv().map_err(|_| "Sayfa çizilemedi.".to_string())?;
                if r.w == 0 {
                    return Err(format!("Sayfa {} çizilemedi.", i + 1));
                }
                (r.w, r.h, r.rgba)
            }
            None => {
                let h = (px_w as f32 * job.h / job.w) as u32;
                let mut v = vec![255u8; (px_w * h * 4) as usize];
                for px in v.chunks_exact_mut(4) {
                    px[0] = job.bg[0];
                    px[1] = job.bg[1];
                    px[2] = job.bg[2];
                }
                (px_w, h, v)
            }
        };
        let s = w as f32 / job.w;
        for a in &job.anns {
            a.raster(&mut rgba, w, h, s);
        }
        progress.fetch_add(1, Ordering::SeqCst);
        if as_pdf {
            let mut rgb = Vec::with_capacity((w * h * 3) as usize);
            for px in rgba.chunks_exact(4) {
                rgb.extend_from_slice(&px[..3]);
            }
            let mut jpg = Vec::new();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 88)
                .encode(&rgb, w, h, image::ExtendedColorType::Rgb8)
                .map_err(|e| format!("JPEG: {e}"))?;
            pages.push((job.w, job.h, jpg, w, h));
        } else {
            return image::save_buffer(&out, &rgba, w, h, image::ColorType::Rgba8)
                .map_err(|e| format!("PNG kaydedilemedi: {e}"));
        }
    }
    write_image_pdf(&out, &pages).map_err(|e| format!("PDF yazılamadı: {e}"))
}

/// Her sayfası tek bir JPEG görüntüden oluşan basit PDF yazar.
fn write_image_pdf(path: &Path, pages: &[(f32, f32, Vec<u8>, u32, u32)]) -> std::io::Result<()> {
    let mut out: Vec<u8> = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offs: Vec<usize> = Vec::new();
    let n = pages.len();
    let obj = |out: &mut Vec<u8>, offs: &mut Vec<usize>, body: &[u8]| {
        offs.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", offs.len()).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    };
    obj(&mut out, &mut offs, b"<< /Type /Catalog /Pages 2 0 R >>");
    let kids: String = (0..n).map(|i| format!("{} 0 R ", 3 + 3 * i)).collect();
    obj(
        &mut out,
        &mut offs,
        format!("<< /Type /Pages /Count {n} /Kids [ {kids}] >>").as_bytes(),
    );
    for (i, (pw, ph, jpg, iw, ih)) in pages.iter().enumerate() {
        let (content, image) = (4 + 3 * i, 5 + 3 * i);
        obj(
            &mut out,
            &mut offs,
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {pw:.2} {ph:.2}] /Resources << /XObject << /Im0 {image} 0 R >> >> /Contents {content} 0 R >>"
            )
            .as_bytes(),
        );
        let cs = format!("q {pw:.2} 0 0 {ph:.2} 0 0 cm /Im0 Do Q");
        obj(
            &mut out,
            &mut offs,
            format!("<< /Length {} >>\nstream\n{}\nendstream", cs.len(), cs).as_bytes(),
        );
        let mut body = format!(
            "<< /Type /XObject /Subtype /Image /Width {iw} /Height {ih} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
            jpg.len()
        )
        .into_bytes();
        body.extend_from_slice(jpg);
        body.extend_from_slice(b"\nendstream");
        obj(&mut out, &mut offs, &body);
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", offs.len() + 1).as_bytes());
    for o in &offs {
        out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            offs.len() + 1
        )
        .as_bytes(),
    );
    std::fs::write(path, out)
}
