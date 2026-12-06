//! Metin, şekil, görsel ve üst video katmanları için döndürme + animasyon.
//! Önizleme (egui) ve dışa aktarma (ffmpeg ifadeleri) aynı formülleri kullanır.
use serde::{Deserialize, Serialize};

pub const NONE: u8 = 0;
pub const FADE: u8 = 1;
pub const FROM_LEFT: u8 = 2;
pub const FROM_RIGHT: u8 = 3;
pub const FROM_TOP: u8 = 4;
pub const FROM_BOTTOM: u8 = 5;
pub const ZOOM: u8 = 6;
pub const SPIN: u8 = 7;

pub const IN_NAMES: [&str; 8] = [
    "Yok",
    "Belirme",
    "Soldan kayarak",
    "Sağdan kayarak",
    "Üstten kayarak",
    "Alttan kayarak",
    "Büyüyerek",
    "Dönerek",
];
pub const OUT_NAMES: [&str; 8] = [
    "Yok",
    "Kaybolma",
    "Sola kayarak",
    "Sağa kayarak",
    "Yukarı kayarak",
    "Aşağı kayarak",
    "Küçülerek",
    "Dönerek",
];

/// ffmpeg tarafında zaman damgalarını pozitif tutmak için eklenen kaydırma (sn).
const BASE: f64 = 36000.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Motion {
    /// Sabit döndürme açısı (derece, saat yönü).
    pub rotation: f32,
    /// Sürekli dönme hızı (derece / saniye).
    pub spin: f32,
    pub anim_in: u8,
    pub anim_out: u8,
    pub in_dur: f32,
    pub out_dur: f32,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            rotation: 0.0,
            spin: 0.0,
            anim_in: NONE,
            anim_out: NONE,
            in_dur: 0.6,
            out_dur: 0.6,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct State {
    pub alpha: f32,
    pub dx: f32,
    pub dy: f32,
    pub scale: f32,
    /// radyan, saat yönü
    pub angle: f32,
}

fn slide(kind: u8, w: f64, h: f64) -> (f64, f64) {
    match kind {
        FROM_LEFT => (-0.15 * w, 0.0),
        FROM_RIGHT => (0.15 * w, 0.0),
        FROM_TOP => (0.0, -0.10 * h),
        FROM_BOTTOM => (0.0, 0.10 * h),
        _ => (0.0, 0.0),
    }
}

impl Motion {
    pub fn active(&self) -> bool {
        self.rotation != 0.0 || self.spin != 0.0 || self.anim_in != NONE || self.anim_out != NONE
    }

    fn durations(&self) -> (f64, f64) {
        (
            (self.in_dur as f64).max(0.05),
            (self.out_dur as f64).max(0.05),
        )
    }

    /// `t`: öğenin başlangıcından beri geçen süre, `total`: öğenin toplam süresi.
    pub fn state(&self, t: f64, total: f64, w: f32, h: f32) -> State {
        let (din, dout) = self.durations();
        let p = (t / din).clamp(0.0, 1.0);
        let q = ((total - t) / dout).clamp(0.0, 1.0);
        let mut alpha = 1.0;
        let mut dx = 0.0;
        let mut dy = 0.0;
        let mut scale = 1.0;
        let mut deg = self.rotation as f64 + self.spin as f64 * t.max(0.0);
        for (kind, k, turn) in [(self.anim_in, p, -360.0), (self.anim_out, q, 360.0)] {
            if kind == NONE {
                continue;
            }
            let rest = (1.0 - k) * (1.0 - k);
            alpha *= k;
            let (sx, sy) = slide(kind, w as f64, h as f64);
            dx += sx * rest;
            dy += sy * rest;
            if kind == ZOOM || kind == SPIN {
                scale *= 0.3 + 0.7 * (1.0 - rest);
            }
            if kind == SPIN {
                deg += turn * rest;
            }
        }
        State {
            alpha: alpha as f32,
            dx: dx as f32,
            dy: dy as f32,
            scale: scale as f32,
            angle: deg.to_radians() as f32,
        }
    }

    /// Giriş / çıkış için ilerlemenin "kalan kare" ifadeleri. `tv`: yerel zaman ifadesi.
    fn progress(&self, tv: &str, total: f64) -> [(u8, String, f64); 2] {
        let (din, dout) = self.durations();
        [
            (
                self.anim_in,
                format!("pow(1-min(1,max(0,{tv}/{din:.3})),2)"),
                -360.0,
            ),
            (
                self.anim_out,
                format!("pow(1-min(1,max(0,({total:.3}-{tv})/{dout:.3})),2)"),
                360.0,
            ),
        ]
    }

    /// Saydam (RGBA, kare ve içeriği ortalı) bir akışa uygulanacak filtreler.
    /// `offset`: akışın t=0 anında öğenin yerel zamanı.
    pub fn sprite_filters(&self, offset: f64, total: f64) -> Vec<String> {
        let shift = BASE + offset;
        let tv = format!("(t-{BASE})");
        let (din, dout) = self.durations();
        let mut f = vec![format!("setpts=PTS+{shift:.4}/TB")];
        if self.anim_in != NONE {
            f.push(format!("fade=t=in:st={BASE}:d={din:.3}:alpha=1"));
        }
        if self.anim_out != NONE {
            f.push(format!(
                "fade=t=out:st={:.3}:d={dout:.3}:alpha=1",
                BASE + (total - dout).max(0.0)
            ));
        }
        let mut angle = vec![format!(
            "{:.4}+{:.4}*max(0,{tv})",
            self.rotation, self.spin
        )];
        let mut scale: Vec<String> = Vec::new();
        for (kind, rest, turn) in self.progress(&tv, total) {
            if kind == SPIN {
                angle.push(format!("({turn})*{rest}"));
            }
            if kind == ZOOM || kind == SPIN {
                scale.push(format!("(0.3+0.7*(1-{rest}))"));
            }
        }
        if self.rotation != 0.0
            || self.spin != 0.0
            || self.anim_in == SPIN
            || self.anim_out == SPIN
        {
            f.push(format!(
                "rotate=a='({})*PI/180':ow=iw:oh=ih:c=black@0",
                angle.join("+")
            ));
        }
        if !scale.is_empty() {
            let s = scale.join("*");
            f.push(format!(
                "scale=w='max(2,trunc(iw*{s}/2)*2)':h='max(2,trunc(ih*{s}/2)*2)':eval=frame"
            ));
        }
        f.push(format!("setpts=PTS-{shift:.4}/TB"));
        f
    }

    /// Kayma ofsetinin overlay x / y ifadelerine eklenecek terimleri.
    pub fn overlay_offsets(&self, tv: &str, total: f64, w: u32, h: u32) -> (String, String) {
        let mut x = String::new();
        let mut y = String::new();
        for (kind, rest, _) in self.progress(tv, total) {
            let (sx, sy) = slide(kind, w as f64, h as f64);
            if sx != 0.0 {
                x.push_str(&format!("{sx:+.2}*{rest}"));
            }
            if sy != 0.0 {
                y.push_str(&format!("{sy:+.2}*{rest}"));
            }
        }
        (x, y)
    }
}
