//! Arayüz: alt çubuk (gök cisimleri, zaman denetimi, tarih, görünüm
//! düğmeleri), bilgi kartı ve yakınlaştırma düğmeleri. Tahtada kolay erişilsin
//! diye denetimler altta; ölçüler 1920 × 1080'e göre `ui` ile büyütülür.

use chrono::{Datelike, Local, TimeZone, Timelike};
use tiny_skia::{PathBuilder, Pixmap, Stroke, Transform};

use crate::app::{Sim, SPEEDS};
use crate::astro::unix_from_jd;
use crate::bodies::{Kind, BODIES, MAIN_BODIES};
use crate::objects;
use crate::gfx::{self, Align, Fonts};

/// Alt çubuğun yüksekliği (ölçek 1’de piksel)
pub const BAR_H: f32 = 168.0;
/// Bilgi kartının genişliği ve sağ kenar boşluğu (ölçek 1’de piksel)
pub const CARD_W: f32 = 560.0;
pub const CARD_MARGIN: f32 = 20.0;
/// Sol denetim sütununun genişliği (adlar buraya yazılmaz)
pub const LEFT_W: f32 = 290.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Focus(usize),
    PlayPause,
    Slower,
    Faster,
    Now,
    Orbits,
    Helix,
    /// Bilgi kartında iç yapı (katmanlar) görünümü
    Structure,
    Labels,
    Scale,
    Overview,
    CloseInfo,
    ZoomIn,
    ZoomOut,
    /// Ölçek düğmeleri: 0 Güneş Sistemi, 1 yakın yıldızlar, 2 Samanyolu
    Scope(u8),
    /// Hakkında kartını aç/kapat
    About,
    Exit,
}

#[derive(Clone, Copy, Debug)]
pub struct Button {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub action: Action,
    /// Yalnız dokunmayı yutan zemin (düğme değil)
    pub panel: bool,
}

impl Button {
    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

const BAR: u32 = 0x0a1020;
const BTN: u32 = 0x1b2540;
const BTN_ON: u32 = 0x2d5aa8;
const TEXT: u32 = 0xeef2f8;
const DIM: u32 = 0x9fb0cc;

pub const MONTHS: [&str; 12] = ["Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim", "Kasım", "Aralık"];

/// "Jüpiter" → "Jüpiter'e" (yönelme durumu; ünlü uyumuyla).
pub fn to_dative(name: &str) -> String {
    let last_vowel = name.chars().rev().find(|c| "aeıioöuüAEIİOÖUÜ".contains(*c)).unwrap_or('e');
    let back = "aıouAIOU".contains(last_vowel);
    let ends_vowel = name.chars().last().is_some_and(|c| "aeıioöuü".contains(c));
    let suffix = match (ends_vowel, back) {
        (true, true) => "ya",
        (true, false) => "ye",
        (false, true) => "a",
        (false, false) => "e",
    };
    format!("{name}'{suffix}")
}

/// Jülyen gününden yerel tarih ve saat.
pub fn date_text(jd: f64) -> (String, String) {
    let secs = unix_from_jd(jd).floor() as i64;
    match Local.timestamp_opt(secs, 0).single() {
        Some(t) => (
            format!("{} {} {}", t.day(), MONTHS[t.month0() as usize], t.year()),
            format!("{:02}:{:02}", t.hour(), t.minute()),
        ),
        None => ("—".into(), String::new()),
    }
}

struct Ui<'a> {
    pm: &'a mut Pixmap,
    fonts: &'a mut Fonts,
    s: f32,
    buttons: Vec<Button>,
}

impl Ui<'_> {
    fn button(&mut self, x: f32, y: f32, w: f32, h: f32, action: Action, on: bool) {
        gfx::fill_rrect(self.pm, x, y, w, h, 12.0 * self.s, if on { BTN_ON } else { BTN }, 0.95);
        if on {
            gfx::stroke_rrect(self.pm, x, y, w, h, 12.0 * self.s, 0x6fa0ff, 0.9, 1.5 * self.s);
        }
        self.buttons.push(Button { x: x as f64, y: y as f64, w: w as f64, h: h as f64, action, panel: false });
    }

    fn panel(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) {
        gfx::fill_rrect(self.pm, x, y, w, h, r, BAR, 0.84);
        self.buttons.push(Button { x: x as f64, y: y as f64, w: w as f64, h: h as f64, action: Action::CloseInfo, panel: true });
    }

    fn text(&mut self, t: &str, x: f32, y: f32, px: f32, c: u32, align: Align, bold: bool) -> f32 {
        self.fonts.draw(self.pm, t, x, y, px * self.s, c, 1.0, align, bold)
    }
}

/// Arayüzü çizer; dokunma için düğme listesini döndürür.
pub fn draw(pm: &mut Pixmap, fonts: &mut Fonts, sim: &Sim, loading: Option<(usize, usize)>) -> Vec<Button> {
    let (w, h) = (pm.width() as f32, pm.height() as f32);
    let s = (w / 1920.0).min(h / 1080.0);
    let mut ui = Ui { pm, fonts, s, buttons: Vec::new() };

    // ------------------------------------------------------------ alt çubuk
    let bar_h = BAR_H * s;
    let by = h - bar_h;
    gfx::fill_rect(ui.pm, 0.0, by, w, bar_h, BAR, 0.86);
    gfx::fill_rect(ui.pm, 0.0, by, w, 1.5 * s, 0x3a4a70, 0.8);
    ui.buttons.push(Button { x: 0.0, y: by as f64, w: w as f64, h: bar_h as f64, action: Action::CloseInfo, panel: true });

    // 1. satır: gök cisimleri
    let (bw, bh, gap) = (152.0 * s, 62.0 * s, 10.0 * s);
    let total = MAIN_BODIES.len() as f32 * bw + (MAIN_BODIES.len() - 1) as f32 * gap;
    let mut x = (w - total) / 2.0;
    let y1 = by + 14.0 * s;
    let focus_main = match objects::obj(sim.focus) {
        objects::Obj::Body(b) => BODIES[b].parent.filter(|_| BODIES[b].kind == Kind::Moon).unwrap_or(b),
        _ => usize::MAX,
    };
    for &i in &MAIN_BODIES {
        let on = sim.selected.is_some() && focus_main == i;
        ui.button(x, y1, bw, bh, Action::Focus(i), on);
        let r = if i == 0 { 13.0 } else { 10.0 } * s;
        gfx::fill_circle(ui.pm, x + 26.0 * s, y1 + bh / 2.0, r, BODIES[i].color, 1.0);
        if BODIES[i].rings {
            gfx::stroke_circle(ui.pm, x + 26.0 * s, y1 + bh / 2.0, r + 4.0 * s, 0xd8c7a6, 0.7, 1.5 * s);
        }
        ui.text(BODIES[i].name, x + 46.0 * s, y1 + (bh - 23.0 * s) / 2.0, 23.0, TEXT, Align::Left, true);
        x += bw + gap;
    }

    // 2. satır
    let y2 = by + 92.0 * s;
    let bh2 = 62.0 * s;
    let margin = 24.0 * s;
    // Sol: görünüm seçenekleri
    let mut x = margin;
    for (label, action, on) in [
        ("Yörüngeler", Action::Orbits, sim.show_orbits),
        ("Adlar", Action::Labels, sim.show_labels),
        ("Gerçek ölçek", Action::Scale, sim.real_scale),
        ("Sarmal", Action::Helix, sim.helix),
    ] {
        let tw = ui.fonts.measure(label, 21.0 * s, true) + 70.0 * s;
        ui.button(x, y2, tw, bh2, action, on);
        // Onay kutusu
        let (cx, cy, cs) = (x + 18.0 * s, y2 + bh2 / 2.0 - 11.0 * s, 22.0 * s);
        gfx::stroke_rrect(ui.pm, cx, cy, cs, cs, 5.0 * s, TEXT, 0.9, 2.0 * s);
        if on {
            check_mark(ui.pm, cx, cy, cs, s);
        }
        ui.text(label, x + 52.0 * s, y2 + (bh2 - 21.0 * s) / 2.0, 21.0, TEXT, Align::Left, true);
        x += tw + 10.0 * s;
    }

    // Orta: zaman denetimi ve tarih
    let ctl = 74.0 * s;
    let date_w = 380.0 * s;
    let group = ctl * 3.0 + 16.0 * s + 18.0 * s + date_w;
    let mut x = ((w - group) / 2.0).max(x + 14.0 * s);
    for (k, action) in [Action::Slower, Action::PlayPause, Action::Faster].into_iter().enumerate() {
        ui.button(x, y2, ctl, bh2, action, k == 1 && !sim.playing);
        let (cx, cy) = (x + ctl / 2.0, y2 + bh2 / 2.0);
        match action {
            Action::Slower => {
                tri(ui.pm, cx - 1.0 * s, cy, -1.0, 13.0 * s);
                tri(ui.pm, cx + 13.0 * s, cy, -1.0, 13.0 * s);
            }
            Action::Faster => {
                tri(ui.pm, cx - 13.0 * s, cy, 1.0, 13.0 * s);
                tri(ui.pm, cx + 1.0 * s, cy, 1.0, 13.0 * s);
            }
            _ => {
                if sim.playing {
                    gfx::fill_rect(ui.pm, cx - 10.0 * s, cy - 13.0 * s, 7.0 * s, 26.0 * s, TEXT, 1.0);
                    gfx::fill_rect(ui.pm, cx + 3.0 * s, cy - 13.0 * s, 7.0 * s, 26.0 * s, TEXT, 1.0);
                } else {
                    tri(ui.pm, cx - 7.0 * s, cy, 1.0, 15.0 * s);
                }
            }
        }
        x += ctl + 8.0 * s;
    }
    x += 10.0 * s;
    gfx::fill_rrect(ui.pm, x, y2, date_w, bh2, 12.0 * s, 0x111a30, 0.95);
    let (date, time) = date_text(sim.jd);
    let speed = if sim.playing { SPEEDS[sim.speed].1.to_string() } else { "durduruldu".to_string() };
    ui.text(&format!("{date}  {time}"), x + date_w / 2.0, y2 + 7.0 * s, 25.0, TEXT, Align::Center, true);
    ui.text(&speed, x + date_w / 2.0, y2 + 37.0 * s, 18.0, if sim.playing { 0x8fc0ff } else { 0xffb060 }, Align::Center, false);

    // Sağ: şimdi, genel görünüm, çıkış
    let mut x = w - margin;
    for (label, action) in [("Çıkış", Action::Exit), ("Genel görünüm", Action::Overview), ("Şimdi", Action::Now)] {
        let tw = ui.fonts.measure(label, 21.0 * s, true) + 40.0 * s;
        x -= tw;
        ui.button(x, y2, tw, bh2, action, false);
        ui.text(label, x + tw / 2.0, y2 + (bh2 - 21.0 * s) / 2.0, 21.0, if action == Action::Exit { 0xffb4a8 } else { TEXT }, Align::Center, true);
        x -= 10.0 * s;
    }

    // ------------------------------------------------------------ yakınlaştırma
    let zs = 70.0 * s;
    let zx = margin;
    let zy = (by - 2.0 * zs - 12.0 * s) / 2.0;
    for (k, action) in [Action::ZoomIn, Action::ZoomOut].into_iter().enumerate() {
        let y = zy + k as f32 * (zs + 12.0 * s);
        ui.button(zx, y, zs, zs, action, false);
        let (cx, cy) = (zx + zs / 2.0, y + zs / 2.0);
        gfx::fill_rect(ui.pm, cx - 15.0 * s, cy - 2.5 * s, 30.0 * s, 5.0 * s, TEXT, 1.0);
        if action == Action::ZoomIn {
            gfx::fill_rect(ui.pm, cx - 2.5 * s, cy - 15.0 * s, 5.0 * s, 30.0 * s, TEXT, 1.0);
        }
    }

    // ------------------------------------------------------------ ölçek düğmeleri
    let scope = sim.scope();
    let lw = 250.0 * s;
    let mut ly = zy + 2.0 * (zs + 12.0 * s) + 18.0 * s;
    ui.text("Ölçek", zx + 4.0 * s, ly, 17.0, DIM, Align::Left, false);
    ly += 28.0 * s;
    for (k, label) in ["Güneş Sistemi", "Yakın Yıldızlar", "Samanyolu"].into_iter().enumerate() {
        ui.button(zx, ly, lw, 56.0 * s, Action::Scope(k as u8), scope == k);
        // Küçük simge: nokta, üç nokta, sarmal
        let (ix, iy) = (zx + 26.0 * s, ly + 28.0 * s);
        match k {
            0 => {
                gfx::fill_circle(ui.pm, ix, iy, 6.0 * s, 0xffd36b, 1.0);
                gfx::stroke_circle(ui.pm, ix, iy, 12.0 * s, 0x8fb4ff, 0.8, 1.5 * s);
            }
            1 => {
                for (dx, dy, r, c) in [(-7.0, 5.0, 3.5, 0xffd36b), (6.0, -6.0, 3.0, 0xff9a6a), (8.0, 8.0, 2.5, 0xbfd4ff)] {
                    gfx::fill_circle(ui.pm, ix + dx * s, iy + dy * s, r * s, c, 1.0);
                }
            }
            _ => {
                gfx::fill_circle(ui.pm, ix, iy, 4.5 * s, 0xffe2b0, 1.0);
                gfx::stroke_circle(ui.pm, ix, iy, 11.0 * s, 0xa9c4ff, 0.55, 3.0 * s);
            }
        }
        ui.text(label, zx + 50.0 * s, ly + (56.0 * s - 21.0 * s) / 2.0, 21.0, TEXT, Align::Left, true);
        ly += 64.0 * s;
    }
    ly += 14.0 * s;
    ui.button(zx, ly, lw, 56.0 * s, Action::About, false);
    ui.text("Hakkında", zx + lw / 2.0, ly + (56.0 * s - 21.0 * s) / 2.0, 21.0, TEXT, Align::Center, true);

    // ------------------------------------------------------------ başlık ve ipucu
    let title = ["Güneş Sistemi", "Yakın Yıldızlar", "Samanyolu"][scope];
    ui.text(title, margin, 20.0 * s, 30.0, TEXT, Align::Left, true);
    let width_units = 2.0 * sim.cam.dist * (sim.cam.fov * 0.5).tan() * (w / h) as f64;
    if let Some((done, all)) = loading {
        ui.text(&format!("Yüzey dokuları hazırlanıyor… ({done}/{all})"), margin, 58.0 * s, 18.0, DIM, Align::Left, false);
    } else if sim.cam.dist > 0.4 * crate::stars::LY || sim.real_scale {
        let mut t = format!("Ekran genişliği ≈ {}", objects::fmt_length(width_units));
        if scope == 0 {
            t.push_str(" · gezegenler bu ölçekte nokta kadar küçüktür");
        }
        ui.text(&t, margin, 58.0 * s, 18.0, DIM, Align::Left, false);
    }
    if sim.helix && scope == 0 {
        let y = if loading.is_some() || sim.real_scale { 84.0 } else { 58.0 };
        let t = if sim.real_scale {
            "Sarmal görünüm: Güneş galakside ≈ 245 km/s (≈ 52 AB/yıl) hızla Kuğu yönünde ilerler; gezegenler onunla birlikte sarmal çizer"
        } else {
            "Sarmal görünüm: Güneş galakside ≈ 245 km/s hızla Kuğu yönünde ilerler (görsel ölçekte yavaşlatıldı)"
        };
        ui.text(t, margin, y * s, 18.0, 0xffe2b0, Align::Left, false);
        ui.text(
            "Hareket yönü yörünge düzlemine ≈ 60° eğiktir: gezegenler Güneş'in arkasından sürüklenmez, onun çevresinde dolanmayı sürdürür",
            margin,
            (y + 26.0) * s,
            18.0,
            DIM,
            Align::Left,
            false,
        );
    }
    let hint_t = sim.started.elapsed().as_secs_f32();
    if hint_t < 12.0 && sim.selected.is_none() {
        let a = (1.0 - ((hint_t - 9.0) / 3.0).max(0.0)).clamp(0.0, 1.0);
        let t = "Sürükleyerek döndürün · İki parmakla yakınlaştırın · Bir gök cismine dokunun";
        let tw = ui.fonts.measure(t, 21.0 * s, false);
        gfx::fill_rrect(ui.pm, (w - tw) / 2.0 - 20.0 * s, by - 74.0 * s, tw + 40.0 * s, 46.0 * s, 23.0 * s, BAR, 0.75 * a);
        ui.fonts.draw(ui.pm, t, w / 2.0, by - 63.0 * s, 21.0 * s, TEXT, a, Align::Center, false);
    }

    // ------------------------------------------------------------ bilgi kartı
    if let Some(i) = sim.selected {
        info_card(&mut ui, sim, i, w, by);
    }
    if sim.about {
        // Kart açıkken yalnız "Kapat" çalışır.
        let (x, y, bw, bh) = crate::hakkinda::ciz(ui.pm, ui.fonts, s);
        let button = |x: f32, y: f32, w: f32, h: f32, panel| Button { x: x as f64, y: y as f64, w: w as f64, h: h as f64, action: Action::About, panel };
        ui.buttons = vec![button(0.0, 0.0, w, h, true), button(x, y, bw, bh, false)];
    }
    ui.buttons
}

fn info_card(ui: &mut Ui, sim: &Sim, i: usize, w: f32, by: f32) {
    let s = ui.s;
    let info = objects::info(i, sim);
    let pw = CARD_W * s;
    let px = w - pw - CARD_MARGIN * s;
    let py = 20.0 * s;
    let ph = by - 40.0 * s;
    ui.panel(px, py, pw, ph, 18.0 * s);
    let pad = 26.0 * s;
    let inner = pw - 2.0 * pad;
    let mut y = py + pad;
    // Başlık (uzun adlar küçülür)
    gfx::fill_circle(ui.pm, px + pad + 16.0 * s, y + 24.0 * s, 16.0 * s, info.color, 1.0);
    let title_w = inner - 44.0 * s;
    let mut tpx = 44.0;
    while tpx > 26.0 && ui.fonts.measure(&info.name, tpx * s, true) > title_w {
        tpx -= 2.0;
    }
    ui.text(&info.name, px + pad + 44.0 * s, y + (44.0 - tpx) * 0.5 * s, tpx, TEXT, Align::Left, true);
    y += 58.0 * s;
    ui.text(&info.kind, px + pad, y, 22.0, DIM, Align::Left, false);
    let structure = match objects::obj(i) {
        objects::Obj::Body(b) => crate::structure::of(b),
        _ => None,
    };
    let showing = structure.is_some() && sim.cutaway() == Some(i);
    // Düğmeler kartın altında: akıllı tahtada üst kenara herkesin eli yetişmez.
    let act_h = 64.0 * s;
    let act_y = py + ph - pad - act_h;
    {
        let label = "Kapat";
        let cw = ui.fonts.measure(label, 21.0 * s, true) + 84.0 * s;
        let cx = px + pw - pad - cw;
        ui.button(cx, act_y, cw, act_h, Action::CloseInfo, false);
        close_mark(ui.pm, cx + 30.0 * s, act_y + act_h / 2.0, 11.0 * s, 3.0 * s);
        ui.text(label, cx + 56.0 * s, act_y + (act_h - 21.0 * s) / 2.0, 21.0, TEXT, Align::Left, true);
        // İç yapı düğmesi (katman bilgisi olan cisimlerde)
        if structure.is_some() {
            let label = "İç yapı";
            let bw = (cx - 12.0 * s - (px + pad)).min(ui.fonts.measure(label, 21.0 * s, true) + 120.0 * s);
            let bx = px + pad;
            ui.button(bx, act_y, bw, act_h, Action::Structure, showing);
            let (kx, ky, ks) = (bx + 20.0 * s, act_y + act_h / 2.0 - 11.0 * s, 22.0 * s);
            gfx::stroke_rrect(ui.pm, kx, ky, ks, ks, 5.0 * s, TEXT, 0.9, 2.0 * s);
            if showing {
                check_mark(ui.pm, kx, ky, ks, s);
            }
            ui.text(label, bx + 56.0 * s, act_y + (act_h - 21.0 * s) / 2.0, 21.0, TEXT, Align::Left, true);
        }
    }
    let card_bottom = act_y - 14.0 * s;
    y += 40.0 * s;
    gfx::fill_rect(ui.pm, px + pad, y, inner, 1.5 * s, 0x3a4a70, 0.9);
    y += 14.0 * s;
    if let (true, Some(st)) = (showing, structure) {
        structure_list(ui, st, px + pad, y, inner, card_bottom);
        return;
    }

    // Bilgiler: sol sütun etiket, sağ sütun değer (kaydırmalı)
    let label_w = 215.0 * s;
    let val_w = inner - label_w;
    for (label, value) in &info.facts {
        let lines = ui.fonts.wrap(value, 20.0 * s, val_w, true);
        let llines = ui.fonts.wrap(label, 18.0 * s, label_w - 12.0 * s, false);
        let mut ly = y + 2.0 * s;
        for l in &llines {
            ui.text(l, px + pad, ly, 18.0, DIM, Align::Left, false);
            ly += 22.0 * s;
        }
        let mut vy = y;
        for l in &lines {
            ui.text(l, px + pad + label_w, vy, 20.0, TEXT, Align::Left, true);
            vy += 25.0 * s;
        }
        y = vy.max(ly) + 8.0 * s;
    }
    y += 6.0 * s;
    gfx::fill_rect(ui.pm, px + pad, y, inner, 1.5 * s, 0x3a4a70, 0.9);
    y += 16.0 * s;
    // Düğmeleri soldan sağa, gerekirse alt satıra dizerek yerleştir
    let mut chips: Vec<(usize, f32, usize, f32)> = Vec::new(); // (nesne, x, satır, genişlik)
    {
        let (mut cx, mut row) = (px + pad, 0);
        for &m in &info.chips {
            let tw = ui.fonts.measure(objects::name(m), 20.0 * s, true) + 52.0 * s;
            if cx + tw > px + pw - pad && cx > px + pad {
                cx = px + pad;
                row += 1;
            }
            chips.push((m, cx, row, tw));
            cx += tw + 10.0 * s;
        }
    }
    let rows = chips.last().map_or(0, |c| c.2 + 1);
    let chips_h = if rows > 0 { 46.0 * s + rows as f32 * 62.0 * s } else { 0.0 };
    let bottom = card_bottom - chips_h - 12.0 * s;
    let lines = ui.fonts.wrap(&info.about, 20.0 * s, inner, false);
    let fit = (0..lines.len()).take_while(|&k| y + k as f32 * 27.0 * s + 26.0 * s <= bottom).count();
    for (k, line) in lines.iter().take(fit).enumerate() {
        // Sığmayan açıklama üç noktayla biter
        let text = if k + 1 == fit && fit < lines.len() { format!("{}…", line.trim_end_matches(['.', ',', ';', ' '])) } else { line.clone() };
        ui.text(&text, px + pad, y, 20.0, 0xd8e0ee, Align::Left, false);
        y += 27.0 * s;
    }
    if chips_h > 0.0 {
        let top = card_bottom - chips_h;
        ui.text(info.chips_title, px + pad, top + 4.0 * s, 18.0, DIM, Align::Left, false);
        for (m, cx, row, tw) in chips {
            let cy = top + 46.0 * s + row as f32 * 62.0 * s;
            ui.button(cx, cy, tw, 52.0 * s, Action::Focus(m), false);
            gfx::fill_circle(ui.pm, cx + 20.0 * s, cy + 26.0 * s, 8.0 * s, objects::color(m), 1.0);
            ui.text(objects::name(m), cx + 36.0 * s, cy + 15.0 * s, 20.0, TEXT, Align::Left, true);
        }
    }
}

/// İç yapı katmanları: renk, ad, derinlik ve kısa açıklama (dıştan içe).
fn structure_list(ui: &mut Ui, st: &crate::structure::Structure, x: f32, mut y: f32, inner: f32, bottom: f32) {
    let s = ui.s;
    ui.text("İç yapı (dıştan içe)", x, y, 18.0, DIM, Align::Left, false);
    y += 32.0 * s;
    for l in st.layers.iter().rev() {
        let lines = ui.fonts.wrap(l.about, 18.0 * s, inner - 30.0 * s, false);
        let need = 28.0 * s + lines.len() as f32 * 23.0 * s;
        if y + need > bottom {
            break;
        }
        gfx::fill_circle(ui.pm, x + 10.0 * s, y + 11.0 * s, 9.0 * s, l.color, 1.0);
        gfx::stroke_circle(ui.pm, x + 10.0 * s, y + 11.0 * s, 9.0 * s, 0xffffff, 0.5, 1.2 * s);
        ui.text(l.name, x + 30.0 * s, y, 20.0, TEXT, Align::Left, true);
        let dw = ui.fonts.measure(l.depth, 17.0 * s, false);
        let nw = ui.fonts.measure(l.name, 20.0 * s, true);
        if nw + dw + 50.0 * s < inner {
            ui.text(l.depth, x + inner - dw, y + 2.0 * s, 17.0, DIM, Align::Left, false);
        }
        y += 28.0 * s;
        for line in &lines {
            ui.text(line, x + 30.0 * s, y, 18.0, 0xd8e0ee, Align::Left, false);
            y += 23.0 * s;
        }
        y += 10.0 * s;
    }
    let mut note = st.note.to_string();
    if crate::structure::exaggerated(st) {
        note.push_str(" Çizimde ince katmanlar görünsün diye kalınlaştırılmıştır.");
    }
    gfx::fill_rect(ui.pm, x, y, inner, 1.5 * s, 0x3a4a70, 0.9);
    y += 12.0 * s;
    for line in ui.fonts.wrap(&note, 18.0 * s, inner, false) {
        if y + 23.0 * s > bottom {
            break;
        }
        ui.text(&line, x, y, 18.0, DIM, Align::Left, false);
        y += 23.0 * s;
    }
}

fn tri(pm: &mut Pixmap, x: f32, y: f32, dir: f32, size: f32) {
    let pts = [(x, y - size), (x, y + size), (x + dir * size * 1.1, y)];
    let pts = if dir < 0.0 { [(x, y - size), (x, y + size), (x - size * 1.1, y)] } else { pts };
    gfx::fill_poly(pm, &pts, TEXT, 1.0);
}

fn check_mark(pm: &mut Pixmap, x: f32, y: f32, size: f32, s: f32) {
    let mut pb = PathBuilder::new();
    pb.move_to(x + size * 0.2, y + size * 0.52);
    pb.line_to(x + size * 0.42, y + size * 0.74);
    pb.line_to(x + size * 0.82, y + size * 0.26);
    if let Some(p) = pb.finish() {
        let st = Stroke { width: 3.2 * s, line_cap: tiny_skia::LineCap::Round, line_join: tiny_skia::LineJoin::Round, ..Stroke::default() };
        pm.stroke_path(&p, &gfx::paint(0x9fd0ff, 1.0), &st, Transform::identity(), None);
    }
}

fn close_mark(pm: &mut Pixmap, cx: f32, cy: f32, r: f32, width: f32) {
    let mut pb = PathBuilder::new();
    pb.move_to(cx - r, cy - r);
    pb.line_to(cx + r, cy + r);
    pb.move_to(cx + r, cy - r);
    pb.line_to(cx - r, cy + r);
    if let Some(p) = pb.finish() {
        let st = Stroke { width, line_cap: tiny_skia::LineCap::Round, ..Stroke::default() };
        pm.stroke_path(&p, &gfx::paint(TEXT, 1.0), &st, Transform::identity(), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yonelme_eki() {
        assert_eq!(to_dative("Jüpiter"), "Jüpiter'e");
        assert_eq!(to_dative("Mars"), "Mars'a");
        assert_eq!(to_dative("Dünya"), "Dünya'ya");
        assert_eq!(to_dative("Satürn"), "Satürn'e");
        assert_eq!(to_dative("Plüton"), "Plüton'a");
        assert_eq!(to_dative("Uranüs"), "Uranüs'e");
    }
}
