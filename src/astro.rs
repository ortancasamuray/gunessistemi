//! Gök mekaniği: zaman, gezegen yörüngeleri (Kepler), Ay'ın konumu, cisimlerin
//! eksen yönelimi ve kendi çevresinde dönüşü.
//!
//! Koordinatlar: güneş merkezli **J2000 ekliptik** çerçeve; x ilkbahar noktası,
//! z ekliptiğin kuzey kutbu; uzunluk birimi astronomik birim (AB).
//!
//! Kaynaklar (kamuya açık):
//! - Gezegenler: E. M. Standish, "Keplerian Elements for Approximate Positions
//!   of the Major Planets" (JPL), Tablo 1 (1800–2050).
//! - Ay: J. Meeus, *Astronomical Algorithms*, 47. bölümün en büyük terimleri.
//! - Kutup yönleri ve dönüş: IAU WGCCRE 2015 raporu (yalnız doğrusal terimler).

use crate::math::{v3, Frame, V3};

pub const AU_KM: f64 = 149_597_870.7;
/// J2000.0 (2000-01-01 12:00 TT) Jülyen günü.
pub const J2000: f64 = 2_451_545.0;
/// J2000 ekliptik eğikliği (radyan).
pub const OBLIQUITY: f64 = 23.439_291_11 * std::f64::consts::PI / 180.0;

/// Ekvatoral (J2000) sağ açıklık / dik açıklıktan ekliptik birim yön.
pub fn eq_to_ecl(ra_deg: f64, dec_deg: f64) -> V3 {
    V3::from_lonlat(ra_deg.to_radians(), dec_deg.to_radians()).rot_x(-OBLIQUITY)
}

const DEG: f64 = std::f64::consts::PI / 180.0;

/// Unix zamanı (sn) → Jülyen günü.
pub fn jd_from_unix(secs: f64) -> f64 {
    secs / 86_400.0 + 2_440_587.5
}

pub fn unix_from_jd(jd: f64) -> f64 {
    (jd - 2_440_587.5) * 86_400.0
}

/// Kepler yörünge öğeleri ve yüzyıllık değişimleri.
#[derive(Clone, Copy, Debug)]
pub struct Elements {
    /// a (AB), e, I (°), L ortalama boylam (°), ϖ günberi boylamı (°), Ω çıkış düğümü (°)
    pub base: [f64; 6],
    pub rate: [f64; 6],
}

/// Merkür … Neptün, Plüton (Standish Tablo 1; Dünya satırı Dünya–Ay ağırlık merkezi).
pub const PLANET_ELEMENTS: [Elements; 9] = [
    Elements {
        base: [0.38709927, 0.20563593, 7.00497902, 252.25032350, 77.45779628, 48.33076593],
        rate: [0.00000037, 0.00001906, -0.00594749, 149472.67411175, 0.16047689, -0.12534081],
    },
    Elements {
        base: [0.72333566, 0.00677672, 3.39467605, 181.97909950, 131.60246718, 76.67984255],
        rate: [0.00000390, -0.00004107, -0.00078890, 58517.81538729, 0.00268329, -0.27769418],
    },
    Elements {
        base: [1.00000261, 0.01671123, -0.00001531, 100.46457166, 102.93768193, 0.0],
        rate: [0.00000562, -0.00004392, -0.01294668, 35999.37244981, 0.32327364, 0.0],
    },
    Elements {
        base: [1.52371034, 0.09339410, 1.84969142, -4.55343205, -23.94362959, 49.55953891],
        rate: [0.00001847, 0.00007882, -0.00813131, 19140.30268499, 0.44441088, -0.29257343],
    },
    Elements {
        base: [5.20288700, 0.04838624, 1.30439695, 34.39644051, 14.72847983, 100.47390909],
        rate: [-0.00011607, -0.00013253, -0.00183714, 3034.74612775, 0.21252668, 0.20469106],
    },
    Elements {
        base: [9.53667594, 0.05386179, 2.48599187, 49.95424423, 92.59887831, 113.66242448],
        rate: [-0.00125060, -0.00050991, 0.00193609, 1222.49362201, -0.41897216, -0.28867794],
    },
    Elements {
        base: [19.18916464, 0.04725744, 0.77263783, 313.23810451, 170.95427630, 74.01692503],
        rate: [-0.00196176, -0.00004397, -0.00242939, 428.48202785, 0.40805281, 0.04240589],
    },
    Elements {
        base: [30.06992276, 0.00859048, 1.77004347, -55.12002969, 44.96476227, 131.78422574],
        rate: [0.00026291, 0.00005105, 0.00035372, 218.45945325, -0.32241464, -0.00508664],
    },
    Elements {
        base: [39.48211675, 0.24882730, 17.14001206, 238.92903833, 224.06891629, 110.30393684],
        rate: [-0.00031596, 0.00005170, 0.00004818, 145.20780515, -0.04062942, -0.01183482],
    },
];

/// Kepler denklemi E − e·sin E = M (radyan), Newton yöntemiyle.
pub fn solve_kepler(m: f64, e: f64) -> f64 {
    let mut ea = if e < 0.8 { m } else { std::f64::consts::PI };
    for _ in 0..30 {
        let d = (ea - e * ea.sin() - m) / (1.0 - e * ea.cos());
        ea -= d;
        if d.abs() < 1e-13 {
            break;
        }
    }
    ea
}

impl Elements {
    /// Verilen Jülyen gününde öğeler: (a, e, I, ω, Ω, M) — açılar radyan.
    fn at(&self, jd: f64) -> (f64, f64, f64, f64, f64, f64) {
        let t = (jd - J2000) / 36_525.0;
        let g = |i: usize| self.base[i] + self.rate[i] * t;
        let (a, e, i, l, wbar, node) = (g(0), g(1), g(2) * DEG, g(3) * DEG, g(4) * DEG, g(5) * DEG);
        let omega = wbar - node;
        let m = (l - wbar).rem_euclid(std::f64::consts::TAU);
        let m = if m > std::f64::consts::PI { m - std::f64::consts::TAU } else { m };
        (a, e, i, omega, node, m)
    }

    /// Güneş merkezli ekliptik konum (AB).
    pub fn position(&self, jd: f64) -> V3 {
        let (a, e, i, omega, node, m) = self.at(jd);
        let ea = solve_kepler(m, e);
        let xp = a * (ea.cos() - e);
        let yp = a * (1.0 - e * e).sqrt() * ea.sin();
        orbital_to_ecliptic(xp, yp, omega, node, i)
    }

    /// Yörünge elipsi üzerinde `n` nokta (çizim için; öğeler `jd` anındaki).
    pub fn orbit_points(&self, jd: f64, n: usize) -> Vec<V3> {
        let (a, e, i, omega, node, _) = self.at(jd);
        (0..n)
            .map(|k| {
                let ea = k as f64 / n as f64 * std::f64::consts::TAU;
                let xp = a * (ea.cos() - e);
                let yp = a * (1.0 - e * e).sqrt() * ea.sin();
                orbital_to_ecliptic(xp, yp, omega, node, i)
            })
            .collect()
    }

    /// Yörünge dönemi (gün).
    #[cfg(test)]
    pub fn period_days(&self) -> f64 {
        360.0 / self.rate[3] * 36_525.0
    }
}

fn orbital_to_ecliptic(xp: f64, yp: f64, omega: f64, node: f64, i: f64) -> V3 {
    let (so, co) = omega.sin_cos();
    let (sn, cn) = node.sin_cos();
    let (si, ci) = i.sin_cos();
    v3(
        (co * cn - so * sn * ci) * xp + (-so * cn - co * sn * ci) * yp,
        (co * sn + so * cn * ci) * xp + (-so * sn + co * cn * ci) * yp,
        (so * si) * xp + (co * si) * yp,
    )
}

/// Ay'ın yer merkezli ekliptik konumu (AB). Meeus 47. bölümün büyük terimleri
/// (boylamda ~0,3°, uzaklıkta ~1000 km doğruluk). Tarihin ekinoksuna göredir;
/// J2000'e presesyon düzeltmesi yapılır.
pub fn moon_geocentric(jd: f64) -> V3 {
    let t = (jd - J2000) / 36_525.0;
    let lp = (218.3164477 + 481_267.881_234_21 * t) * DEG;
    let d = (297.8501921 + 445_267.111_403_4 * t) * DEG;
    let m = (357.5291092 + 35_999.050_290_9 * t) * DEG;
    let mp = (134.9633964 + 477_198.867_505_5 * t) * DEG;
    let f = (93.2720950 + 483_202.017_523_3 * t) * DEG;
    let lon = lp
        + DEG
            * (6.288774 * mp.sin()
                + 1.274027 * (2.0 * d - mp).sin()
                + 0.658314 * (2.0 * d).sin()
                + 0.213618 * (2.0 * mp).sin()
                - 0.185116 * m.sin()
                - 0.114332 * (2.0 * f).sin()
                + 0.058793 * (2.0 * d - 2.0 * mp).sin()
                + 0.057066 * (2.0 * d - m - mp).sin()
                + 0.053322 * (2.0 * d + mp).sin()
                + 0.045758 * (2.0 * d - m).sin()
                - 0.040923 * (m - mp).sin()
                - 0.034720 * d.sin()
                - 0.030383 * (m + mp).sin());
    let lat = DEG
        * (5.128122 * f.sin()
            + 0.280602 * (mp + f).sin()
            + 0.277693 * (mp - f).sin()
            + 0.173237 * (2.0 * d - f).sin()
            + 0.055413 * (2.0 * d - mp + f).sin()
            + 0.046271 * (2.0 * d - mp - f).sin());
    let dist_km = 385_000.56
        - 20_905.355 * mp.cos()
        - 3_699.111 * (2.0 * d - mp).cos()
        - 2_955.968 * (2.0 * d).cos()
        - 569.925 * (2.0 * mp).cos();
    // Tarihin ekinoksu → J2000 (genel presesyon ~1,397°/yüzyıl, boylamda)
    let lon = lon - 1.396_971 * t * DEG;
    V3::from_lonlat(lon, lat) * (dist_km / AU_KM)
}

/// Dünya–Ay ağırlık merkezinden Dünya'ya kayma oranı (Ay kütlesi / toplam).
pub const EARTH_MOON_MASS_RATIO: f64 = 0.012_150_58;

/// IAU kutup yönü (RA, Dec; °) ve başlangıç meridyeni W = w0 + wd·gün (°).
#[derive(Clone, Copy, Debug)]
pub struct Rotation {
    pub ra: f64,
    pub dec: f64,
    pub w0: f64,
    pub wd: f64,
}

impl Rotation {
    pub const fn new(ra: f64, dec: f64, w0: f64, wd: f64) -> Self {
        Self { ra, dec, w0, wd }
    }

    /// Cismin `jd` anındaki eksen takımı (ekliptik çerçevede).
    pub fn frame(&self, jd: f64) -> Frame {
        let d = jd - J2000;
        // Ekvatoral (ICRF) çerçevede kutup ve düğüm
        let pole_eq = V3::from_lonlat(self.ra * DEG, self.dec * DEG);
        // Cisim ekvatorunun ICRF ekvatorundaki çıkış düğümü: RA α₀ + 90°
        // (Z × kutup; kutup göksel kutuptayken de tanımlı kalsın diye açıkça)
        let node_eq = v3(-(self.ra * DEG).sin(), (self.ra * DEG).cos(), 0.0);
        let w = ((self.w0 + self.wd * d) % 360.0) * DEG;
        let x_eq = node_eq.rot_axis(pole_eq, w);
        let y_eq = pole_eq.cross(x_eq);
        // Ekvatoral → ekliptik: x ekseni çevresinde −ε
        let e = |v: V3| v.rot_x(-OBLIQUITY);
        Frame { x: e(x_eq), y: e(y_eq), z: e(pole_eq) }
    }
}

/// Bir uydunun dairesel yörüngesi: ana gezegenin ekvator düzleminde (ya da
/// `incl` kadar eğik), `period` günlük dönemle. Konumlar yaklaşıktır (evre
/// gerçek değildir); Ay için [`moon_geocentric`] kullanılır.
pub fn circular_orbit(parent: &Frame, a_au: f64, period_days: f64, phase0: f64, incl: f64, jd: f64) -> V3 {
    let ang = phase0 * DEG + (jd - J2000) / period_days * std::f64::consts::TAU;
    // Eğik yörünge: ekvator düzlemini x ekseni çevresinde döndür
    let (si, ci) = (incl * DEG).sin_cos();
    let (s, c) = ang.sin_cos();
    let local = v3(c, s * ci, s * si);
    (parent.x * local.x + parent.y * local.y + parent.z * local.z) * a_au
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lon_deg(v: V3) -> f64 {
        v.y.atan2(v.x).to_degrees().rem_euclid(360.0)
    }

    #[test]
    fn dunya_2000_basinda_dogru_yerde() {
        // 2000-01-01 12:00: Güneş'in yer merkezli boylamı ~280,4° → Dünya'nınki ~100,4°
        let e = PLANET_ELEMENTS[2].position(J2000);
        assert!((lon_deg(e) - 100.4).abs() < 0.5, "{}", lon_deg(e));
        assert!((e.len() - 0.983).abs() < 0.002);
    }

    #[test]
    fn haziran_gundonumunde_kuzey_kutbu_gunese_doner() {
        // 2024-06-20 20:51 UTC
        let jd = jd_from_unix(1_718_916_660.0);
        let earth = PLANET_ELEMENTS[2].position(jd);
        let sun_dir = (-earth).norm();
        let pole = Rotation::new(0.0, 90.0, 190.147, 360.985_623_5).frame(jd).z;
        // Kutbun Güneş yönündeki bileşeni sin(23,44°)
        assert!((pole.dot(sun_dir) - OBLIQUITY.sin()).abs() < 0.01, "{}", pole.dot(sun_dir));
    }

    #[test]
    fn dunya_ogle_vakti_greenwich_gunese_bakar() {
        // 2024-03-20 12:07 UTC civarı Greenwich'te gerçek öğle (zaman denklemi ~7 dk)
        let jd = jd_from_unix(1_710_936_420.0);
        let earth = PLANET_ELEMENTS[2].position(jd);
        let f = Rotation::new(0.0, 90.0, 190.147, 360.985_623_5).frame(jd);
        let sun_local = f.to_local((-earth).norm());
        let lon = sun_local.y.atan2(sun_local.x).to_degrees();
        assert!(lon.abs() < 2.0, "Güneş'in altındaki boylam {lon}");
    }

    #[test]
    fn ay_uzakligi_ve_tutulma_ornegi() {
        // Meeus örnek 47.a: 1992-04-12 0h TT → λ 133,16°, β −3,23°, Δ 368 409,7 km
        let jd = 2_448_724.5;
        let m = moon_geocentric(jd);
        let km = m.len() * AU_KM;
        assert!((km - 368_409.7).abs() < 1_500.0, "{km}");
        let lat = (m.z / m.len()).asin().to_degrees();
        assert!((lat + 3.229).abs() < 0.2, "{lat}");
        // J2000'e çevrilmiş boylam: 133,17° − 0,11° presesyon
        assert!((lon_deg(m) - 133.06).abs() < 0.4, "{}", lon_deg(m));
    }

    #[test]
    fn yorunge_donemleri() {
        assert!((PLANET_ELEMENTS[2].period_days() - 365.25).abs() < 0.1);
        assert!((PLANET_ELEMENTS[4].period_days() / 365.25 - 11.86).abs() < 0.05);
    }
}
