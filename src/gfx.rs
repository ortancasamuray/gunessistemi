//! 2B çizim: tiny-skia tuvali üzerinde yazı (fontdue), yuvarlak köşeli kutu,
//! daire, çizgi ve simgeler.
//!
//! Tuval baytları **BGRA** sırasındadır (tiny-skia'nın "kırmızı" kanalına mavi
//! yazılır): böylece bir piksel küçük-sonlu `0xAARRGGBB` sayısına denk düşer ve
//! pencere arabelleğine düz kopyalanır. `col()` bu takası yapar.

use std::collections::HashMap;

use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform};

pub fn col(c: u32, a: f32) -> Color {
    Color::from_rgba8(c as u8, (c >> 8) as u8, (c >> 16) as u8, (a.clamp(0.0, 1.0) * 255.0) as u8)
}

pub fn paint(c: u32, a: f32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(col(c, a));
    p.anti_alias = true;
    p
}

pub fn rrect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<tiny_skia::Path> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.quad_to(x + w, y, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.quad_to(x + w, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.quad_to(x, y + h, x, y + h - r);
    pb.line_to(x, y + r);
    pb.quad_to(x, y, x + r, y);
    pb.close();
    pb.finish()
}

pub fn fill_rrect(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, c: u32, a: f32) {
    if let Some(p) = rrect_path(x, y, w, h, r) {
        pm.fill_path(&p, &paint(c, a), FillRule::Winding, Transform::identity(), None);
    }
}

pub fn stroke_rrect(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, c: u32, a: f32, width: f32) {
    if let Some(p) = rrect_path(x, y, w, h, r) {
        let s = Stroke { width, ..Stroke::default() };
        pm.stroke_path(&p, &paint(c, a), &s, Transform::identity(), None);
    }
}

pub fn fill_rect(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
    if let Some(r) = Rect::from_xywh(x, y, w, h) {
        pm.fill_rect(r, &paint(c, a), Transform::identity(), None);
    }
}

pub fn fill_circle(pm: &mut Pixmap, x: f32, y: f32, r: f32, c: u32, a: f32) {
    if let Some(p) = PathBuilder::from_circle(x, y, r.max(0.1)) {
        pm.fill_path(&p, &paint(c, a), FillRule::Winding, Transform::identity(), None);
    }
}

pub fn stroke_circle(pm: &mut Pixmap, x: f32, y: f32, r: f32, c: u32, a: f32, width: f32) {
    if let Some(p) = PathBuilder::from_circle(x, y, r.max(0.1)) {
        let s = Stroke { width, ..Stroke::default() };
        pm.stroke_path(&p, &paint(c, a), &s, Transform::identity(), None);
    }
}

pub fn fill_poly(pm: &mut Pixmap, pts: &[(f32, f32)], c: u32, a: f32) {
    let mut pb = PathBuilder::new();
    for (k, (x, y)) in pts.iter().enumerate() {
        if k == 0 {
            pb.move_to(*x, *y);
        } else {
            pb.line_to(*x, *y);
        }
    }
    pb.close();
    if let Some(p) = pb.finish() {
        pm.fill_path(&p, &paint(c, a), FillRule::Winding, Transform::identity(), None);
    }
}

/// Bir pikseli rengiyle karıştırır (BGRA bayt düzeni).
#[inline]
pub fn blend_px(data: &mut [u8], i: usize, c: [f32; 3], a: f32) {
    let o = i * 4;
    let ia = 1.0 - a;
    data[o] = (data[o] as f32 * ia + c[2] * a) as u8;
    data[o + 1] = (data[o + 1] as f32 * ia + c[1] * a) as u8;
    data[o + 2] = (data[o + 2] as f32 * ia + c[0] * a) as u8;
    data[o + 3] = 255;
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
}

const BOLD: &[&str] = &[
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
    "/usr/share/fonts/opentype/noto/NotoSans-Bold.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
];
const REGULAR: &[&str] = &[
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/opentype/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
];

fn load_font(paths: &[&str]) -> Option<fontdue::Font> {
    paths.iter().find_map(|p| std::fs::read(p).ok().and_then(|b| fontdue::Font::from_bytes(b, fontdue::FontSettings::default()).ok()))
}

type Glyph = (fontdue::Metrics, Vec<u8>);

pub struct Fonts {
    bold: fontdue::Font,
    regular: fontdue::Font,
    cache: HashMap<(char, u32, bool), Glyph>,
}

impl Fonts {
    pub fn load() -> Result<Fonts, String> {
        let bold = load_font(BOLD).ok_or("Yazı tipi bulunamadı (fonts-dejavu-core paketi kurulu olmalı)")?;
        let regular = load_font(REGULAR).unwrap_or_else(|| bold.clone());
        Ok(Fonts { bold, regular, cache: HashMap::new() })
    }

    fn glyph(&mut self, c: char, px: u32, bold: bool) -> &Glyph {
        if self.cache.len() > 8000 {
            self.cache.clear();
        }
        let font = if bold { &self.bold } else { &self.regular };
        self.cache.entry((c, px, bold)).or_insert_with(|| font.rasterize(c, px as f32))
    }

    pub fn measure(&mut self, text: &str, px: f32, bold: bool) -> f32 {
        let pxi = px.round().max(1.0) as u32;
        text.chars().map(|c| self.glyph(c, pxi, bold).0.advance_width).sum()
    }

    /// Yazıyı çizer; `y` yazının üst kenarı. Dönüş: genişlik.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, pm: &mut Pixmap, text: &str, x: f32, y: f32, px: f32, c: u32, a: f32, align: Align, bold: bool) -> f32 {
        let pxi = px.round().max(1.0) as u32;
        let width = self.measure(text, px, bold);
        let mut pen = match align {
            Align::Left => x,
            Align::Center => x - width / 2.0,
        };
        let baseline = y + px * 0.93;
        let (pw, ph) = (pm.width() as i32, pm.height() as i32);
        let rgb = [((c >> 16) & 255) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32];
        let data = pm.data_mut();
        for ch in text.chars() {
            let (m, bitmap) = self.glyph(ch, pxi, bold).clone();
            let gx = (pen + m.xmin as f32).round() as i32;
            let gy = (baseline - m.height as f32 - m.ymin as f32).round() as i32;
            for row in 0..m.height as i32 {
                let yy = gy + row;
                if yy < 0 || yy >= ph {
                    continue;
                }
                for colm in 0..m.width as i32 {
                    let xx = gx + colm;
                    if xx < 0 || xx >= pw {
                        continue;
                    }
                    let cov = bitmap[(row * m.width as i32 + colm) as usize];
                    if cov == 0 {
                        continue;
                    }
                    blend_px(data, (yy * pw + xx) as usize, rgb, cov as f32 / 255.0 * a);
                }
            }
            pen += m.advance_width;
        }
        width
    }

    /// Gölgeli yazı (gök cismi adları gibi karmaşık zemin üzerinde okunur).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_shadow(&mut self, pm: &mut Pixmap, text: &str, x: f32, y: f32, px: f32, c: u32, a: f32, align: Align, bold: bool) -> f32 {
        let o = (px / 14.0).max(1.0);
        self.draw(pm, text, x + o, y + o, px, 0x000000, a * 0.85, align, bold);
        self.draw(pm, text, x, y, px, c, a, align, bold)
    }

    /// Sözcük kaydırma: `max_w` genişliğe sığan satırlar.
    pub fn wrap(&mut self, text: &str, px: f32, max_w: f32, bold: bool) -> Vec<String> {
        let mut lines = Vec::new();
        let mut cur = String::new();
        for word in text.split_whitespace() {
            let cand = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
            if self.measure(&cand, px, bold) > max_w && !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
                cur = word.to_string();
            } else {
                cur = cand;
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
        lines
    }
}

/// Bir çoklu çizgiyi çizer.
pub fn stroke_polyline(pm: &mut Pixmap, segs: &[Vec<(f32, f32)>], c: u32, a: f32, width: f32) {
    let mut pb = PathBuilder::new();
    let mut any = false;
    for seg in segs {
        if seg.len() < 2 {
            continue;
        }
        pb.move_to(seg[0].0, seg[0].1);
        for p in &seg[1..] {
            pb.line_to(p.0, p.1);
        }
        any = true;
    }
    if !any {
        return;
    }
    if let Some(p) = pb.finish() {
        let s = Stroke { width, ..Stroke::default() };
        pm.stroke_path(&p, &paint(c, a), &s, Transform::identity(), None);
    }
}
