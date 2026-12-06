//! Metin / alt yazı yerleşimi (satır kırma, ekrana sığdırma) ve SRT okuma-yazma.
//! Yalnızca `std` kullanır; hem önizleme (egui) hem dışa aktarma (ffmpeg) aynı
//! yerleşimi paylaşır, böylece ekranda görülen ile videoya yazılan aynı olur.

pub const REF_W: f32 = 1920.0;
pub const REF_H: f32 = 1080.0;

pub const ALIGN_LEFT: u8 = 0;
pub const ALIGN_CENTER: u8 = 1;
pub const ALIGN_RIGHT: u8 = 2;

/// Yerleşim girdileri. x/y/size/outline referans (1920x1080) piksel cinsindendir.
pub struct Params<'a> {
    pub text: &'a str,
    pub size: f32,
    pub x: f32,
    pub y: f32,
    pub align: u8,
    /// true ise y, metin bloğunun ALT kenarıdır (alt yazı); false ise ÜST kenarı.
    pub anchor_bottom: bool,
    /// Ekran dışına taşmayı engelle (satır kır, gerekirse küçült, içeri kaydır).
    pub fit: bool,
    pub bg: bool,
    pub outline: f32,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub text: String,
    /// Satırın sol kenarı (hedef kare pikseli).
    pub x: f32,
    pub y: f32,
    pub w: f32,
}

#[derive(Clone, Debug)]
pub struct Layout {
    /// Gerçek yazı boyutu (piksel).
    pub px: f32,
    pub line_h: f32,
    pub lines: Vec<Line>,
    /// Arka plan kutusu (x, y, w, h); kenarlık payını içerir.
    pub box_x: f32,
    pub box_y: f32,
    pub box_w: f32,
    pub box_h: f32,
    /// Metin bloğunun içerik sol kenarı ve genişliği.
    pub left: f32,
    pub content_w: f32,
    /// Satırlara bölünme / küçültme olduysa true.
    pub adjusted: bool,
}

fn clamp_range(v: f32, lo: f32, hi: f32) -> f32 {
    // hi < lo ise (alan yetmiyorsa) alt sınırı tercih et
    let hi = hi.max(lo);
    v.max(lo).min(hi)
}

/// Kelime kelime satır kırar; tek başına sığmayan kelimeyi karakter karakter böler.
pub fn wrap(text: &str, max_w: f32, px: f32, measure: &dyn Fn(&str, f32) -> f32) -> Vec<String> {
    let norm = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut out: Vec<String> = Vec::new();
    for para in norm.split('\n') {
        if para.trim().is_empty() {
            out.push(String::new());
            continue;
        }
        if !max_w.is_finite() {
            out.push(para.trim_end().to_string());
            continue;
        }
        let mut cur = String::new();
        for word in para.split_whitespace() {
            let cand = if cur.is_empty() {
                word.to_string()
            } else {
                format!("{cur} {word}")
            };
            if measure(&cand, px) <= max_w {
                cur = cand;
                continue;
            }
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            if measure(word, px) <= max_w {
                cur = word.to_string();
            } else {
                let mut piece = String::new();
                for ch in word.chars() {
                    let mut t = piece.clone();
                    t.push(ch);
                    if measure(&t, px) > max_w && !piece.is_empty() {
                        out.push(std::mem::take(&mut piece));
                        piece.push(ch);
                    } else {
                        piece = t;
                    }
                }
                cur = piece;
            }
        }
        if !cur.is_empty() {
            out.push(cur);
        }
    }
    while out.len() > 1 && out.last().map(|l| l.is_empty()).unwrap_or(false) {
        out.pop();
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

/// Metni vw x vh boyutlu kareye yerleştirir.
pub fn layout(p: &Params, vw: f32, vh: f32, measure: &dyn Fn(&str, f32) -> f32) -> Layout {
    let vw = vw.max(16.0);
    let vh = vh.max(16.0);
    let k = vh / REF_H;
    let sx = vw / REF_W;
    let sy = vh / REF_H;
    let margin_x = if p.fit { vw * 0.02 } else { 0.0 };
    let margin_y = if p.fit { vh * 0.02 } else { 0.0 };
    let ol = (p.outline.max(0.0)) * k;

    let mut px = (p.size.max(4.0)) * k;
    let mut adjusted = false;
    let mut lines;
    let mut pad;
    let mut line_h;
    let mut guard = 0;
    loop {
        pad = if p.bg { px * 0.30 } else { 0.0 };
        line_h = px * 1.2;
        let max_w = if p.fit {
            (vw - 2.0 * margin_x - 2.0 * pad - 2.0 * ol).max(px)
        } else {
            f32::INFINITY
        };
        lines = wrap(p.text, max_w, px, measure);
        let h = lines.len() as f32 * line_h;
        let avail_h = vh - 2.0 * margin_y - 2.0 * pad - 2.0 * ol;
        if p.fit && h > avail_h && px > 8.0 && guard < 30 {
            px = (px * 0.92).max(8.0);
            adjusted = true;
            guard += 1;
            continue;
        }
        break;
    }
    // satır sayısı metindeki açık satır sayısından fazlaysa kırılma olmuştur
    if lines.len() > p.text.replace("\r\n", "\n").split('\n').count() {
        adjusted = true;
    }

    let widths: Vec<f32> = lines.iter().map(|l| measure(l, px)).collect();
    let cw = widths.iter().cloned().fold(0.0_f32, f32::max);
    let total_h = lines.len() as f32 * line_h;
    let ax = p.x * sx;
    let ay = p.y * sy;
    let bpad = pad + ol;

    let mut left = match p.align {
        ALIGN_CENTER => ax - cw / 2.0,
        ALIGN_RIGHT => ax - cw,
        _ => ax,
    };
    let mut top = if p.anchor_bottom { ay - total_h } else { ay };
    if p.fit {
        left = clamp_range(left, margin_x + bpad, vw - margin_x - bpad - cw);
        top = clamp_range(top, margin_y + bpad, vh - margin_y - bpad - total_h);
    }

    let out_lines: Vec<Line> = lines
        .iter()
        .zip(widths.iter())
        .enumerate()
        .map(|(i, (t, w))| {
            let x = match p.align {
                ALIGN_CENTER => left + (cw - w) / 2.0,
                ALIGN_RIGHT => left + cw - w,
                _ => left,
            };
            Line {
                text: t.clone(),
                x,
                y: top + i as f32 * line_h,
                w: *w,
            }
        })
        .collect();

    Layout {
        px,
        line_h,
        lines: out_lines,
        box_x: left - bpad,
        box_y: top - bpad,
        box_w: cw + 2.0 * bpad,
        box_h: total_h + 2.0 * bpad,
        left,
        content_w: cw,
        adjusted,
    }
}


// ------------------------------------------------------------------ animasyon

pub const ANIM_NONE: u8 = 0;
pub const ANIM_FADE: u8 = 1;
pub const ANIM_SLIDE: u8 = 2;
pub const ANIM_TYPE: u8 = 3;

pub const OUT_NONE: u8 = 0;
pub const OUT_FADE: u8 = 1;

pub const DIR_BOTTOM: u8 = 0;
pub const DIR_TOP: u8 = 1;
pub const DIR_LEFT: u8 = 2;
pub const DIR_RIGHT: u8 = 3;

#[derive(Clone, Copy, Debug)]
pub struct Anim {
    pub kind_in: u8,
    pub kind_out: u8,
    /// Belirme/kayma süresi; yazılma animasyonunda toplam yazılma süresi (sn).
    pub dur: f32,
    pub dir: u8,
}

impl Anim {
    pub fn in_dur(&self) -> f64 {
        (self.dur as f64).max(0.05)
    }
    pub fn out_dur(&self) -> f64 {
        if self.kind_in == ANIM_TYPE {
            0.4
        } else {
            self.in_dur()
        }
    }
    pub fn fades_in(&self) -> bool {
        self.kind_in == ANIM_FADE || self.kind_in == ANIM_SLIDE
    }
    pub fn fades_out(&self) -> bool {
        self.kind_out == OUT_FADE
    }
    /// Herhangi bir animasyon var mı (alfa, kayma, yazılma)?
    pub fn animated(&self) -> bool {
        self.kind_in != ANIM_NONE || self.kind_out != OUT_NONE
    }
}

fn clamp01(v: f64) -> f64 {
    v.max(0.0).min(1.0)
}

/// `t`: metnin başlangıcından beri geçen süre, `total`: metnin toplam süresi.
/// Dönüş: (alfa, x kayması, y kayması) – hedef kare pikseli.
pub fn anim_state(a: &Anim, t: f64, total: f64, vw: f32, vh: f32) -> (f32, f32, f32) {
    let mut alpha = 1.0;
    if a.fades_in() {
        alpha *= clamp01(t / a.in_dur());
    }
    if a.fades_out() {
        alpha *= clamp01((total - t) / a.out_dur());
    }
    let (mut dx, mut dy) = (0.0_f32, 0.0_f32);
    if a.kind_in == ANIM_SLIDE {
        let q = clamp01(t / a.in_dur());
        let f = ((1.0 - q) * (1.0 - q)) as f32;
        let dv = vh * 0.10;
        let dh = vw * 0.15;
        match a.dir {
            DIR_TOP => dy = -dv * f,
            DIR_LEFT => dx = -dh * f,
            DIR_RIGHT => dx = dh * f,
            _ => dy = dv * f,
        }
    }
    (alpha as f32, dx, dy)
}

/// ffmpeg `alpha` ifadesi (s, e: metnin klibe göre başlangıç/bitiş zamanı).
pub fn ff_alpha(a: &Anim, s: f64, e: f64) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if a.fades_in() {
        parts.push(format!(
            "min(1,max(0,(t-{s:.3})/{:.3}))",
            a.in_dur()
        ));
    }
    if a.fades_out() {
        parts.push(format!(
            "min(1,max(0,({e:.3}-t)/{:.3}))",
            a.out_dur()
        ));
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("*"))
    }
}

/// x ve y ifadelerine eklenecek kayma terimleri (ör. "+60.00*pow(...)").
pub fn ff_offsets(a: &Anim, s: f64, vw: f32, vh: f32) -> (Option<String>, Option<String>) {
    if a.kind_in != ANIM_SLIDE {
        return (None, None);
    }
    let f = format!("pow(1-min(1,max(0,(t-{s:.3})/{:.3})),2)", a.in_dur());
    let dv = vh * 0.10;
    let dh = vw * 0.15;
    match a.dir {
        DIR_TOP => (None, Some(format!("{:+.2}*{f}", -dv))),
        DIR_LEFT => (Some(format!("{:+.2}*{f}", -dh)), None),
        DIR_RIGHT => (Some(format!("{:+.2}*{f}", dh)), None),
        _ => (None, Some(format!("{:+.2}*{f}", dv))),
    }
}

/// Yazılma animasyonunda ekranda görünecek karakter sayısı.
pub fn typed_chars(total_chars: usize, t: f64, dur: f64) -> usize {
    if dur <= 0.0 {
        return total_chars;
    }
    ((clamp01(t / dur) * total_chars as f64).floor() as usize).min(total_chars)
}

fn prefix_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// Önizleme için: yazılma animasyonunda her satırın o an görünen kısmı.
pub fn typed_lines(lines: &[String], visible: usize) -> Vec<String> {
    let mut left = visible;
    lines
        .iter()
        .map(|l| {
            let n = l.chars().count();
            let take = left.min(n);
            left -= take;
            prefix_chars(l, take)
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct TypeStep {
    pub line: usize,
    pub text: String,
    /// Bu adımın görünmeye başladığı an (metin başlangıcına göre, sn).
    pub t0: f64,
    /// Sonraki adımın başladığı an; son adımda None (metin bitene kadar kalır).
    pub t1: Option<f64>,
}

/// ffmpeg için yazılma adımları: her satır, giderek uzayan önekler olarak çizilir.
pub fn typing_steps(lines: &[String], dur: f64, max_steps: usize) -> Vec<TypeStep> {
    let total: usize = lines.iter().map(|l| l.chars().count()).sum();
    if total == 0 {
        return Vec::new();
    }
    let chunk = ((total + max_steps.max(1) - 1) / max_steps.max(1)).max(1);
    let mut out: Vec<TypeStep> = Vec::new();
    let mut before = 0usize;
    for (li, l) in lines.iter().enumerate() {
        let n = l.chars().count();
        if n == 0 {
            continue;
        }
        let mut cuts: Vec<usize> = (1..=n).filter(|k| k % chunk == 0 || *k == n).collect();
        cuts.dedup();
        let first_idx = out.len();
        for k in cuts {
            let t0 = (before + k) as f64 / total as f64 * dur;
            out.push(TypeStep {
                line: li,
                text: prefix_chars(l, k),
                t0: t0 - (chunk as f64 / total as f64 * dur),
                t1: None,
            });
        }
        let last = out.len();
        for i in first_idx..last {
            let next = if i + 1 < last { Some(out[i + 1].t0) } else { None };
            out[i].t1 = next;
            if out[i].t0 < 0.0 {
                out[i].t0 = 0.0;
            }
        }
        before += n;
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct WordSpan {
    pub line: usize,
    /// Satırda kelimeden önceki metin (boşluklar dahil).
    pub prefix: String,
    pub word: String,
    /// Metin başlangıcına göre vurgu başlangıç/bitişi (sn).
    pub t0: f64,
    pub t1: f64,
}

/// Kelime kelime vurgulama zamanlaması: süre, kelime uzunluğuna orantılı dağıtılır.
pub fn word_spans(lines: &[String], total: f64) -> Vec<WordSpan> {
    let mut raw: Vec<(usize, String, String, usize)> = Vec::new();
    for (li, l) in lines.iter().enumerate() {
        let mut word = String::new();
        let mut start_byte = 0usize;
        let mut push = |word: &mut String, start: usize, li: usize, l: &str| {
            if !word.is_empty() {
                let w = std::mem::take(word);
                let n = w.chars().count() + 1;
                raw.push((li, l[..start].to_string(), w, n));
            }
        };
        for (bi, ch) in l.char_indices() {
            if ch.is_whitespace() {
                push(&mut word, start_byte, li, l);
            } else {
                if word.is_empty() {
                    start_byte = bi;
                }
                word.push(ch);
            }
        }
        push(&mut word, start_byte, li, l);
    }
    let weight: usize = raw.iter().map(|r| r.3).sum();
    if weight == 0 {
        return Vec::new();
    }
    let mut acc = 0usize;
    raw.into_iter()
        .map(|(line, prefix, word, n)| {
            let t0 = acc as f64 / weight as f64 * total;
            acc += n;
            let t1 = acc as f64 / weight as f64 * total;
            WordSpan {
                line,
                prefix,
                word,
                t0,
                t1,
            }
        })
        .collect()
}

// ------------------------------------------------------------------ SRT

/// Altyazı dosyasını metne çevirir: UTF-8 değilse Türkçe (Windows-1254) varsayar.
pub fn decode_text(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => bytes
            .iter()
            .map(|&b| match b {
                0xD0 => 'Ğ',
                0xF0 => 'ğ',
                0xDD => 'İ',
                0xFD => 'ı',
                0xDE => 'Ş',
                0xFE => 'ş',
                _ => b as char,
            })
            .collect(),
    }
}

fn parse_time(s: &str) -> Option<f64> {
    let s = s.trim().replace(',', ".");
    let parts: Vec<&str> = s.split(':').collect();
    let nums: Vec<f64> = parts
        .iter()
        .map(|p| p.trim().parse::<f64>().ok())
        .collect::<Option<Vec<_>>>()?;
    match nums.len() {
        3 => Some(nums[0] * 3600.0 + nums[1] * 60.0 + nums[2]),
        2 => Some(nums[0] * 60.0 + nums[1]),
        _ => None,
    }
}

fn strip_tags(s: &str) -> String {
    let mut out = String::new();
    let mut depth_angle = 0;
    let mut depth_brace = 0;
    for ch in s.chars() {
        match ch {
            '<' => depth_angle += 1,
            '>' if depth_angle > 0 => depth_angle -= 1,
            '{' => depth_brace += 1,
            '}' if depth_brace > 0 => depth_brace -= 1,
            _ if depth_angle == 0 && depth_brace == 0 => out.push(ch),
            _ => {}
        }
    }
    out
}

/// SRT / basit VTT içeriğini (başlangıç, bitiş, metin) listesine çevirir.
pub fn parse_srt(src: &str) -> Vec<(f64, f64, String)> {
    let s = src
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let lines: Vec<&str> = s.split('\n').collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if let Some((a, b)) = line.split_once("-->") {
            let start = parse_time(a);
            let end = b.split_whitespace().next().and_then(parse_time);
            i += 1;
            let mut text: Vec<String> = Vec::new();
            while i < lines.len() && !lines[i].trim().is_empty() {
                text.push(strip_tags(lines[i]).trim().to_string());
                i += 1;
            }
            if let (Some(st), Some(en)) = (start, end) {
                let t = text.join("\n").trim().to_string();
                if !t.is_empty() && en > st {
                    out.push((st, en, t));
                }
            }
        } else {
            i += 1;
        }
    }
    out
}

fn srt_time(t: f64) -> String {
    let ms_total = (t.max(0.0) * 1000.0).round() as u64;
    let ms = ms_total % 1000;
    let s = (ms_total / 1000) % 60;
    let m = (ms_total / 60000) % 60;
    let h = ms_total / 3_600_000;
    format!("{h:02}:{m:02}:{s:02},{ms:03}")
}

pub fn format_srt(entries: &[(f64, f64, String)]) -> String {
    let mut out = String::new();
    for (i, (s, e, t)) in entries.iter().enumerate() {
        out.push_str(&format!(
            "{}\r\n{} --> {}\r\n{}\r\n\r\n",
            i + 1,
            srt_time(*s),
            srt_time(*e),
            t.replace('\n', "\r\n")
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(s: &str, px: f32) -> f32 {
        s.chars().count() as f32 * px * 0.5
    }

    fn base<'a>(text: &'a str) -> Params<'a> {
        Params {
            text,
            size: 48.0,
            x: 960.0,
            y: 1000.0,
            align: ALIGN_CENTER,
            anchor_bottom: true,
            fit: true,
            bg: true,
            outline: 2.0,
        }
    }

    #[test]
    fn wraps_long_subtitle_inside_screen() {
        let long = "Bu çok uzun bir alt yazı satırıdır ve ekran genişliğini kesinlikle aşacak kadar uzundur, bu yüzden satırlara bölünmelidir.";
        let l = layout(&base(long), 1920.0, 1080.0, &m);
        assert!(l.lines.len() > 1);
        for ln in &l.lines {
            assert!(ln.x >= 0.0 && ln.x + ln.w <= 1920.0, "{ln:?}");
            assert!(ln.y >= 0.0 && ln.y + l.line_h <= 1080.0, "{ln:?}");
        }
        assert!(l.box_x >= 0.0 && l.box_x + l.box_w <= 1920.0);
        assert!(l.box_y >= 0.0 && l.box_y + l.box_h <= 1080.0);
        assert!(l.adjusted);
    }

    #[test]
    fn clamps_position_inside() {
        let mut p = base("Köşe");
        p.align = ALIGN_LEFT;
        p.anchor_bottom = false;
        p.x = 1900.0;
        p.y = 1070.0;
        let l = layout(&p, 1920.0, 1080.0, &m);
        let ln = &l.lines[0];
        assert!(ln.x + ln.w <= 1920.0 && ln.y + l.line_h <= 1080.0);
    }

    #[test]
    fn no_fit_keeps_position() {
        let mut p = base("Köşe");
        p.fit = false;
        p.align = ALIGN_LEFT;
        p.anchor_bottom = false;
        p.x = 1900.0;
        p.y = 1070.0;
        let l = layout(&p, 1920.0, 1080.0, &m);
        assert_eq!(l.lines[0].x, 1900.0);
        assert_eq!(l.lines[0].y, 1070.0);
    }

    #[test]
    fn scales_to_other_resolution() {
        let l = layout(&base("Merhaba"), 1280.0, 720.0, &m);
        assert!((l.px - 48.0 * 720.0 / 1080.0).abs() < 0.01);
    }

    #[test]
    fn shrinks_when_too_tall() {
        let long = "kelime ".repeat(400);
        let l = layout(&base(&long), 1920.0, 1080.0, &m);
        assert!(l.px < 48.0);
        assert!(l.box_y >= 0.0 && l.box_y + l.box_h <= 1080.0 + 0.5);
    }

    #[test]
    fn splits_giant_word() {
        let w = "a".repeat(500);
        let l = layout(&base(&w), 1920.0, 1080.0, &m);
        assert!(l.lines.len() > 1);
    }

    #[test]
    fn srt_roundtrip() {
        let src = "\u{feff}1\r\n00:00:01,000 --> 00:00:03,500\r\n<i>Merhaba</i>\r\nDünya\r\n\r\n2\r\n00:01:00,250 --> 00:01:02,000\r\n{\\an8}İkinci\r\n";
        let v = parse_srt(src);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].2, "Merhaba\nDünya");
        assert!((v[0].0 - 1.0).abs() < 1e-6 && (v[0].1 - 3.5).abs() < 1e-6);
        assert!((v[1].0 - 60.25).abs() < 1e-6);
        assert_eq!(v[1].2, "İkinci");
        let out = format_srt(&v);
        let v2 = parse_srt(&out);
        assert_eq!(v.len(), v2.len());
        assert_eq!(v[1].2, v2[1].2);
    }


    #[test]
    fn fade_and_slide_state() {
        let a = Anim { kind_in: ANIM_SLIDE, kind_out: OUT_FADE, dur: 0.5, dir: DIR_BOTTOM };
        let (al, _dx, dy) = anim_state(&a, 0.0, 3.0, 1920.0, 1080.0);
        assert!(al < 0.01 && (dy - 108.0).abs() < 0.01);
        let (al, _dx, dy) = anim_state(&a, 1.5, 3.0, 1920.0, 1080.0);
        assert!((al - 1.0).abs() < 1e-6 && dy.abs() < 1e-3);
        let (al, _, _) = anim_state(&a, 3.0, 3.0, 1920.0, 1080.0);
        assert!(al < 0.01);
        let e = ff_alpha(&a, 1.0, 4.0).unwrap();
        assert!(e.contains("(t-1.000)/0.500") && e.contains("(4.000-t)/0.500") && e.contains('*'));
        let (dx, dy) = ff_offsets(&a, 1.0, 1920.0, 1080.0);
        assert!(dx.is_none() && dy.unwrap().starts_with("+108.00*pow("));
        let l = Anim { kind_in: ANIM_SLIDE, kind_out: OUT_NONE, dur: 0.5, dir: DIR_LEFT };
        assert!(ff_offsets(&l, 0.0, 1000.0, 500.0).0.unwrap().starts_with("-150.00*"));
        assert!(ff_alpha(&Anim { kind_in: ANIM_NONE, kind_out: OUT_NONE, dur: 1.0, dir: 0 }, 0.0, 1.0).is_none());
    }

    #[test]
    fn typing_steps_cover_text() {
        let lines = vec!["abc".to_string(), "de".to_string()];
        let st = typing_steps(&lines, 1.0, 100);
        assert_eq!(st.len(), 5);
        assert_eq!(st[0].text, "a");
        assert_eq!(st[2].text, "abc");
        assert!(st[2].t1.is_none() && st[0].t1 == Some(st[1].t0));
        assert_eq!(st[3].line, 1);
        // adım sayısı sınırlanır
        let long = vec!["x".repeat(300)];
        let st = typing_steps(&long, 2.0, 60);
        assert!(st.len() <= 61 && st.last().unwrap().text.chars().count() == 300);
        assert_eq!(typed_chars(10, 0.5, 1.0), 5);
        assert_eq!(typed_lines(&lines, 4), vec!["abc".to_string(), "d".to_string()]);
    }

    #[test]
    fn karaoke_spans() {
        let lines = vec!["Merhaba güzel dünya".to_string()];
        let sp = word_spans(&lines, 3.0);
        assert_eq!(sp.len(), 3);
        assert_eq!(sp[0].prefix, "");
        assert_eq!(sp[1].prefix, "Merhaba ");
        assert_eq!(sp[2].word, "dünya");
        assert!((sp[2].t1 - 3.0).abs() < 1e-9);
        assert!(sp[0].t1 == sp[1].t0);
    }

    #[test]
    fn decodes_turkish_legacy() {
        assert_eq!(decode_text(&[0xDD, 0x73, 0xFD, 0xFE, 0xF0]), "İsışğ");
        assert_eq!(decode_text("çay".as_bytes()), "çay");
    }

    #[test]
    fn vtt_basic() {
        let v = parse_srt("WEBVTT\n\ncue1\n00:01.000 --> 00:02.500 align:start\nSelam\n");
        assert_eq!(v.len(), 1);
        assert!((v[0].1 - 2.5).abs() < 1e-6);
    }
}
