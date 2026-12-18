//! Sahnedeki tüm nesnelerin ortak dizini: Güneş Sistemi cisimleri, yakın
//! yıldızlar, ötegezegenler ve Samanyolu. Ad, renk, görünüm ve bilgi kartı
//! buradan alınır; böylece çizim ve arayüz nesnenin türünü bilmek zorunda
//! kalmaz.
//!
//! Sıra: `0..NB` cisimler (`bodies::BODIES`), `NB..NB+NS` yıldızlar
//! (`stars::STARS`), sonra ötegezegenler, en sonda Samanyolu.

use std::sync::OnceLock;

use crate::app::{fmt_thousands, Sim};
use crate::bodies::{moons_of, Kind, Look, BODIES, EARTH, SUN};
use crate::stars::{NearStar, STARS};

pub const NB: usize = 22;
pub const NS: usize = 42;
const _: () = assert!(NB == BODIES.len() && NS == STARS.len());

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Obj {
    Body(usize),
    Star(usize),
    /// (yıldız, gezegen sırası)
    Exo(usize, usize),
    Galaxy,
}

fn exo_list() -> &'static [(usize, usize)] {
    static L: OnceLock<Vec<(usize, usize)>> = OnceLock::new();
    L.get_or_init(|| STARS.iter().enumerate().flat_map(|(k, s)| (0..s.planets.len()).map(move |j| (k, j))).collect())
}

pub fn total() -> usize {
    NB + NS + exo_list().len() + 1
}

pub fn galaxy() -> usize {
    total() - 1
}

pub fn star(k: usize) -> usize {
    NB + k
}

pub fn exo(k: usize, j: usize) -> usize {
    NB + NS + exo_list().iter().position(|&e| e == (k, j)).expect("gezegen")
}

pub fn obj(i: usize) -> Obj {
    if i < NB {
        Obj::Body(i)
    } else if i < NB + NS {
        Obj::Star(i - NB)
    } else if i + 1 < total() {
        let (k, j) = exo_list()[i - NB - NS];
        Obj::Exo(k, j)
    } else {
        Obj::Galaxy
    }
}

pub fn name(i: usize) -> &'static str {
    match obj(i) {
        Obj::Body(b) => BODIES[b].name,
        Obj::Star(k) => STARS[k].name,
        Obj::Exo(k, j) => STARS[k].planets[j].name,
        Obj::Galaxy => "Samanyolu merkezi",
    }
}

pub fn color(i: usize) -> u32 {
    match obj(i) {
        Obj::Body(b) => BODIES[b].color,
        Obj::Star(k) => STARS[k].color(),
        Obj::Exo(..) => {
            let a = appear(i);
            let c = crate::texture::rgb(a.color);
            crate::texture::pack([c[0] * a.tint[0] as f64, c[1] * a.tint[1] as f64, c[2] * a.tint[2] as f64])
        }
        Obj::Galaxy => 0xffe2b0,
    }
}

/// Görünürlük için bağlı olunan nesne: gezegen → Güneş, uydu → gezegen,
/// yıldız → Güneş, ötegezegen → yıldızı. Ekranda bu nesneyle üst üste
/// binince çizilmez.
pub fn group_parent(i: usize) -> Option<usize> {
    match obj(i) {
        Obj::Body(b) => BODIES[b].parent,
        Obj::Star(_) => Some(SUN),
        Obj::Exo(k, _) => Some(star(k)),
        Obj::Galaxy => None,
    }
}

/// Adı ikinci derecede (küçük, soluk) yazılanlar: uydular ve ötegezegenler.
pub fn secondary(i: usize) -> bool {
    match obj(i) {
        Obj::Body(b) => BODIES[b].kind == Kind::Moon,
        Obj::Exo(..) => true,
        _ => false,
    }
}

pub fn is_star_like(i: usize) -> bool {
    i == SUN || matches!(obj(i), Obj::Star(_))
}

/// Işık veren yıldızın parlaklığı (Güneş = 1).
pub fn luminosity(i: usize) -> f64 {
    match obj(i) {
        Obj::Star(k) => STARS[k].lum,
        _ => 1.0,
    }
}

/// Küre olarak çizim bilgisi.
#[derive(Clone, Copy, Debug)]
pub struct Appear {
    pub look: Look,
    pub color: u32,
    pub atmosphere: Option<(u32, f32)>,
    pub rings: bool,
    /// Kendi ışığını veren yıldız
    pub emissive: bool,
    /// Yıldız rengi (Güneş dokusu bu renge boyanır); Güneş'te yok
    pub star_rgb: Option<[f32; 3]>,
    pub clouds: bool,
    /// Doku renk çarpanı (ötegezegenleri birbirinden ayırmak için)
    pub tint: [f32; 3],
    /// Aydınlatan yıldızın dizini
    pub light: usize,
}

pub fn appear(i: usize) -> Appear {
    let base = Appear {
        look: Look::Sun,
        color: 0xffffff,
        atmosphere: None,
        rings: false,
        emissive: false,
        star_rgb: None,
        clouds: false,
        tint: [1.0; 3],
        light: SUN,
    };
    match obj(i) {
        Obj::Body(b) => {
            let d = &BODIES[b];
            Appear { look: d.look, color: d.color, atmosphere: d.atmosphere, rings: d.rings, emissive: b == SUN, clouds: b == EARTH, ..base }
        }
        Obj::Star(k) => Appear { color: STARS[k].color(), emissive: true, star_rgb: Some(STARS[k].rgb()), ..base },
        Obj::Exo(k, j) => {
            let s = &STARS[k];
            let e = &s.planets[j];
            let t = e.temp_k(s);
            let r = e.radius_est();
            // Sıcaklık ve büyüklüğe göre temsilî görünüm
            let (look, atmo, tint) = if r >= 7.0 {
                if t > 700.0 {
                    (Look::ExoGas, Some((0xffb070, 0.5)), [1.15, 0.78, 0.62])
                } else if t > 160.0 {
                    (Look::ExoGas, Some((0xffe0b0, 0.4)), [1.0, 0.96, 0.9])
                } else {
                    (Look::Saturn, Some((0xf0e0c0, 0.4)), [0.95, 0.97, 1.02])
                }
            } else if r >= 2.5 {
                if t > 450.0 {
                    (Look::Neptune, Some((0xa0d0ff, 0.6)), [1.2, 0.95, 0.85])
                } else if t > 200.0 {
                    (Look::Uranus, Some((0xb0f0f0, 0.6)), [1.0, 1.0, 1.0])
                } else {
                    (Look::Neptune, Some((0x80a8ff, 0.6)), [1.0, 1.0, 1.0])
                }
            } else if t > 650.0 {
                (Look::ExoLava, None, [1.15, 0.75, 0.6])
            } else if t > 330.0 {
                (Look::Venus, Some((0xffe4b0, 0.5)), [1.0, 0.92, 0.85])
            } else if t > 200.0 {
                (Look::ExoIce, Some((0x9cc8ff, 0.45)), [0.92, 1.0, 1.12])
            } else {
                (Look::IcyGrey, None, [0.95, 1.0, 1.08])
            };
            // Kardeş gezegenler birbirinden biraz farklı renkte olsun
            let h = (j as f32 * 0.37 + k as f32 * 0.11).sin() * 0.08;
            let tint = [tint[0] * (1.0 + h), tint[1], tint[2] * (1.0 - h)];
            Appear { look, color: 0x9a9080, atmosphere: atmo, tint, light: star(k), ..base }
        }
        Obj::Galaxy => base,
    }
}

// ------------------------------------------------------------------ biçim

/// Sayı: büyüklüğüne göre ondalık; virgüllü, gereksiz sıfırsız.
pub fn fnum(x: f64) -> String {
    let a = x.abs();
    if a >= 1000.0 {
        return fmt_thousands(x.round() as u64);
    }
    let dec = if a >= 100.0 {
        0
    } else if a >= 10.0 {
        1
    } else if a >= 0.1 {
        2
    } else if a >= 0.01 {
        3
    } else {
        4
    };
    let s = format!("{x:.dec$}");
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    s.replace('.', ",")
}

pub fn fmt_ly(ly: f64) -> String {
    format!("{} ışık yılı", fnum(ly))
}

/// Uzunluk (sahne birimi, gerçek ölçek): km, AB ya da ışık yılı.
pub fn fmt_length(units: f64) -> String {
    let au = units / crate::scene::REAL_UNITS_PER_AU;
    if au < 0.02 {
        crate::app::fmt_km(au * crate::astro::AU_KM)
    } else if au < 3000.0 {
        format!("{} AB", fnum(au))
    } else {
        fmt_ly(au / crate::stars::LY_AU)
    }
}

fn fmt_days(d: f64) -> String {
    if d < 2.0 {
        format!("{} saat", fnum(d * 24.0))
    } else if d < 730.0 {
        format!("{} gün", fnum(d))
    } else {
        format!("{} yıl", fnum(d / 365.25))
    }
}

fn celsius(k: f64) -> String {
    let c = k - 273.15;
    let r = if c.abs() >= 100.0 { (c / 10.0).round() * 10.0 } else { c.round() };
    format!("yaklaşık {} °C", if r < 0.0 { format!("−{}", fnum(-r)) } else { fnum(r) })
}

// ------------------------------------------------------------------ bilgi kartı

pub struct Info {
    pub name: String,
    pub color: u32,
    pub kind: String,
    pub facts: Vec<(String, String)>,
    pub about: String,
    pub chips_title: &'static str,
    pub chips: Vec<usize>,
}

pub fn info(i: usize, sim: &Sim) -> Info {
    match obj(i) {
        Obj::Body(b) => {
            let d = &BODIES[b];
            let (chips_title, chips) = if d.kind == Kind::Moon {
                ("Ana gezegen", d.parent.into_iter().collect())
            } else {
                ("Uydular", moons_of(b))
            };
            Info {
                name: d.name.into(),
                color: d.color,
                kind: d.kind_text.into(),
                facts: d.facts.iter().map(|(a, v)| (a.to_string(), v.to_string())).chain(sim.live_facts(b)).chain(std::iter::once(("Yüzey görüntüsü".to_string(), crate::texture::source(d.look).to_string()))).collect(),
                about: d.about.into(),
                chips_title,
                chips,
            }
        }
        Obj::Star(k) => star_info(k),
        Obj::Exo(k, j) => exo_info(k, j),
        Obj::Galaxy => Info {
            name: "Samanyolu".into(),
            color: 0xffe2b0,
            kind: "Çubuklu sarmal galaksi".into(),
            facts: [
                ("Çap", "yaklaşık 100.000 ışık yılı"),
                ("Disk kalınlığı", "yaklaşık 1.000 ışık yılı"),
                ("Yıldız sayısı", "100 ile 400 milyar arası"),
                ("Yaş", "yaklaşık 13,6 milyar yıl"),
                ("Güneş'in merkeze uzaklığı", "yaklaşık 26.000 ışık yılı"),
                ("Galaktik yıl", "Güneş merkez çevresindeki bir turunu yaklaşık 230 milyon yılda tamamlar"),
                ("Merkezdeki kara delik", "Yay A*: Güneş'in yaklaşık 4 milyon katı kütle"),
            ]
            .iter()
            .map(|(a, v)| (a.to_string(), v.to_string()))
            .collect(),
            about: "Güneş Sistemi'nin içinde bulunduğu galaksi. Gece gökyüzünde gördüğümüz soluk ışık kuşağı, galaksinin diskine içeriden bakmamızdır. Galaksimizin dışarıdan çekilmiş bir fotoğrafı yoktur; buradaki görünüm NASA/JPL-Caltech'in (R. Hurt) Spitzer Uzay Teleskobu verilerine dayanan çizimidir.".into(),
            chips_title: "Konumumuz",
            chips: vec![SUN],
        },
    }
}

fn star_info(k: usize) -> Info {
    let s: &NearStar = &STARS[k];
    let confirmed = s.planets.iter().filter(|p| p.confirmed).count();
    let cands = s.planets.len() - confirmed;
    let planets = match (confirmed, cands) {
        (0, 0) => "bilinmiyor".to_string(),
        (n, 0) => n.to_string(),
        (0, c) => format!("{c} aday (doğrulanmadı)"),
        (n, c) => format!("{n} (+{c} aday)"),
    };
    let times = |x: f64| if (x - 1.0).abs() < 0.005 { "Güneş kadar".to_string() } else { format!("Güneş'in {} katı", fnum(x)) };
    let facts = vec![
        ("Tür".to_string(), s.spectral.to_string()),
        ("Takımyıldız".to_string(), s.constellation.to_string()),
        ("Uzaklık".to_string(), fmt_ly(s.dist_ly)),
        ("Işığının bize gelişi".to_string(), format!("{} yıl sürer", fnum(s.dist_ly))),
        ("Kütle".to_string(), times(s.mass)),
        ("Yarıçap".to_string(), times(s.radius)),
        ("Parlaklık".to_string(), times(s.lum)),
        ("Yüzey sıcaklığı".to_string(), celsius(s.temp_k)),
        ("Bilinen gezegen".to_string(), planets),
    ];
    Info {
        name: s.name.into(),
        color: s.color(),
        kind: "Yıldız".into(),
        facts,
        about: s.about.into(),
        chips_title: "Gezegenleri",
        chips: (0..s.planets.len()).map(|j| exo(k, j)).collect(),
    }
}

fn exo_info(k: usize, j: usize) -> Info {
    let s = &STARS[k];
    let e = &s.planets[j];
    let min = if e.method == crate::stars::Method::Rv { "en az " } else { "" };
    let mut mass = format!("Dünya'nın {min}{} katı", fnum(e.mass));
    if e.mass >= 60.0 {
        mass.push_str(&format!(" (Jüpiter'in {} katı)", fnum(e.mass / 317.8)));
    }
    let radius = if e.radius > 0.0 { format!("Dünya'nın {} katı", fnum(e.radius)) } else { "bilinmiyor".to_string() };
    let facts = vec![
        ("Kütle".to_string(), mass),
        ("Yarıçap".to_string(), radius),
        ("Yıldızına uzaklık".to_string(), format!("{} AB (Dünya–Güneş: 1 AB)", fnum(e.a_au))),
        ("Bir yılı".to_string(), fmt_days(e.period_d)),
        ("Tahmini sıcaklık".to_string(), celsius(e.temp_k(s))),
        ("Yaşanabilir bölgede".to_string(), if e.habitable { "evet" } else { "hayır" }.to_string()),
        ("Keşif".to_string(), format!("{}, {}", e.year, e.method.text())),
        ("Durumu".to_string(), if e.confirmed { "doğrulandı" } else { "aday (henüz doğrulanmadı)" }.to_string()),
        ("Bize uzaklığı".to_string(), fmt_ly(s.dist_ly)),
    ];
    let mut about = String::new();
    if !e.note.is_empty() {
        about.push_str(e.note);
        about.push(' ');
    }
    if e.habitable {
        about.push_str("Yıldızına uzaklığı, yüzeyinde sıvı su bulunabilecek kadar uygun. ");
    }
    about.push_str("Görünümü temsilîdir: ötegezegenlerin yüzeyleri henüz görüntülenemiyor.");
    Info {
        name: e.name.into(),
        color: color(exo(k, j)),
        kind: e.kind_text().into(),
        facts,
        about,
        chips_title: "Yıldızı",
        chips: vec![star(k)],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dizin_gidis_donus() {
        for i in 0..total() {
            let back = match obj(i) {
                Obj::Body(b) => b,
                Obj::Star(k) => star(k),
                Obj::Exo(k, j) => exo(k, j),
                Obj::Galaxy => galaxy(),
            };
            assert_eq!(back, i);
            assert!(!name(i).is_empty());
        }
    }

    #[test]
    fn sayilar() {
        assert_eq!(fnum(1.07), "1,07");
        assert_eq!(fnum(4.246), "4,25");
        assert_eq!(fnum(26_000.0), "26.000");
        assert_eq!(fnum(11.0), "11");
        assert_eq!(fnum(0.0486), "0,049");
    }
}
