//! Hakkında kartı: ekranın ortasında açılır. Adresler yalnız yazıdır: uygulama
//! tam ekrandır ve Öğrenci Modu'nda da çalışır, tarayıcı açılmaz.

use std::sync::OnceLock;

use tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};

use crate::gfx::{self, Align, Fonts};

const AD: &str = "Güneş Sistemi";
const SIMGE: &[u8] = include_bytes!("../assets/hakkinda-simge.png");

/// Paket sürümü: `0.1.0-5` (Cargo.toml'daki deb revizyonuyla).
fn surum() -> String {
    let rev = include_str!("../Cargo.toml").lines().find_map(|s| s.strip_prefix("revision = \"")?.strip_suffix('"'));
    match rev {
        Some(r) => format!("Sürüm {}-{r}", env!("CARGO_PKG_VERSION")),
        None => format!("Sürüm {}", env!("CARGO_PKG_VERSION")),
    }
}

/// Cargo.toml'daki açıklamanın addan sonraki kısmı, ilk harfi büyük.
fn tanim() -> String {
    let t = env!("CARGO_PKG_DESCRIPTION");
    let t = t.split_once(": ").map_or(t, |p| p.1);
    let mut c = t.chars();
    match c.next() {
        Some('i') => format!("İ{}.", c.as_str()),
        Some(b) => format!("{}{}.", b.to_uppercase(), c.as_str()),
        None => String::new(),
    }
}

fn simge() -> Option<&'static Pixmap> {
    static S: OnceLock<Option<Pixmap>> = OnceLock::new();
    S.get_or_init(|| Pixmap::decode_png(SIMGE).ok()).as_ref()
}

const LISANS: &str = "Özgür yazılımdır: GNU GPL 3.0 ya da sonraki sürümleri";

/// Adreslerin baştaki `https://` olmadan yazılışı.
const ADRESLER: [&str; 2] = [env!("CARGO_PKG_REPOSITORY"), "https://www.anadolupanteri.org.tr"];

/// Kartı çizer; "Kapat" düğmesinin yerini (x, y, en, boy) döndürür.
pub fn ciz(pm: &mut Pixmap, fonts: &mut Fonts, s: f32) -> (f32, f32, f32, f32) {
    let (w, h) = (pm.width() as f32, pm.height() as f32);
    let (kw, kh) = (900.0 * s, 490.0 * s);
    let (x, y) = ((w - kw) / 2.0, (h - kh) / 2.0);
    gfx::fill_rect(pm, 0.0, 0.0, w, h, 0x000000, 0.65);
    gfx::fill_rrect(pm, x, y, kw, kh, 22.0 * s, 0x111a2e, 1.0);
    gfx::stroke_rrect(pm, x, y, kw, kh, 22.0 * s, 0x6fa0ff, 0.6, 1.5 * s);
    if let Some(p) = simge() {
        let k = 160.0 * s / p.width() as f32;
        let boya = PixmapPaint { quality: FilterQuality::Bilinear, ..Default::default() };
        pm.draw_pixmap(0, 0, p.as_ref(), &boya, Transform::from_row(k, 0.0, 0.0, k, x + 40.0 * s, y + 44.0 * s), None);
    }
    let tx = x + 240.0 * s;
    let en = kw - 280.0 * s;
    fonts.draw(pm, AD, tx, y + 36.0 * s, 46.0 * s, 0xeef2f8, 1.0, Align::Left, true);
    fonts.draw(pm, &surum(), tx, y + 96.0 * s, 24.0 * s, 0x8fc0ff, 1.0, Align::Left, true);
    let mut ty = y + 142.0 * s;
    for l in fonts.wrap(&tanim(), 24.0 * s, en, false) {
        fonts.draw(pm, &l, tx, ty, 24.0 * s, 0xeef2f8, 1.0, Align::Left, false);
        ty += 33.0 * s;
    }
    ty += 14.0 * s;
    for t in [LISANS, ADRESLER[0], ADRESLER[1], "Görüntüler: NASA, NASA/JPL-Caltech ve USGS"] {
        for l in fonts.wrap(t.trim_start_matches("https://"), 20.0 * s, en, false) {
            fonts.draw(pm, &l, tx, ty, 20.0 * s, 0x9fb0cc, 1.0, Align::Left, false);
            ty += 29.0 * s;
        }
    }
    let (dw, dh) = (240.0 * s, 76.0 * s);
    let (dx, dy) = ((w - dw) / 2.0, y + kh - dh - 30.0 * s);
    gfx::fill_rrect(pm, dx, dy, dw, dh, 14.0 * s, 0x2d5aa8, 1.0);
    fonts.draw(pm, "Kapat", w / 2.0, dy + (dh - 26.0 * s) / 2.0, 26.0 * s, 0xeef2f8, 1.0, Align::Center, true);
    (dx, dy, dw, dh)
}
