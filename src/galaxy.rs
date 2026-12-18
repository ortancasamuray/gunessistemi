//! Samanyolu galaksisi: galaktik çerçeve, sarmal kolların harita dokusu ve
//! uzaktan görünümün çizimi.
//!
//! Yukarıdan görünüş NASA/JPL-Caltech'in (R. Hurt) çizimidir
//! (`assets/dokular/galaksi.jpg`); bulunamazsa aşağıdaki yapıdan üretilir.
//! Galaksimizin dışarıdan çekilmiş bir fotoğrafı yoktur: çubuklu sarmal, merkez–Güneş uzaklığı
//! 26.000 ışık yılı, kollar 13° eğimli logaritmik sarmal. Güneş, Yay–Karina
//! ile Perseus kolları arasındaki küçük Orion Kolu'ndadır. Galaktik düzlemin
//! yönü gerçek galaktik kuzey kutbu ve merkez yönünden hesaplanır.

use std::f64::consts::{FRAC_PI_2, PI};

use rayon::prelude::*;

use crate::astro::eq_to_ecl;
use crate::math::{smoothstep, v3, V3};
use crate::noise::{fbm, value};
use crate::scene::View;
use crate::stars::LY;
use crate::texture::{pack, Texture};

/// Güneş'in galaksi merkezine uzaklığı (ışık yılı)
pub const R0_LY: f64 = 26_000.0;
/// Harita dokusunun kapsadığı yarıçap (ışık yılı)
const MAP_R: f64 = 60_000.0;
/// Sarmal kolların sıklığı: 1 / tan(13°)
const K: f64 = 4.33;
/// Yay–Karina kolunun Güneş–merkez doğrultusunu kestiği yarıçap
const R_ARM: f64 = 21_500.0;
/// Çubuğun yönü (Güneş–merkez doğrultusundan, radyan)
const BAR_ANGLE: f64 = -27.0 * PI / 180.0;

#[derive(Clone, Copy, Debug)]
pub struct GalFrame {
    /// Galaksi merkezi (sahne birimi)
    pub center: V3,
    /// Galaktik kuzey kutbu
    pub n: V3,
    /// Merkezden Güneş'e doğru
    pub gx: V3,
    pub gy: V3,
}

pub fn frame() -> GalFrame {
    let n = eq_to_ecl(192.859_48, 27.128_25);
    let c = eq_to_ecl(266.405, -28.936);
    let c = (c - n * c.dot(n)).norm();
    let gx = -c;
    let gy = n.cross(gx);
    GalFrame { center: c * (R0_LY * LY), n, gx, gy }
}

impl GalFrame {
    /// Galaktik düzlemdeki (ışık yılı) noktanın sahne konumu.
    pub fn world(&self, x: f64, y: f64) -> V3 {
        self.center + self.gx * (x * LY) + self.gy * (y * LY)
    }
}

/// Sarmal kol koordinatı: tam sayı değerlerde kol ortası. Kol numarası mod 4:
/// 0 Yay–Karina, 1 Perseus, 2 Norma–Dış Kol, 3 Kalkan–Erboğa.
fn arm_s(r: f64, phi: f64) -> f64 {
    (K * (r / R_ARM).ln() - phi) / FRAC_PI_2
}

/// Düzlemdeki bir noktanın rengi (doğrusal, ~0–2).
fn density(x: f64, y: f64) -> [f64; 3] {
    let r = (x * x + y * y).sqrt().max(1.0);
    let phi = y.atan2(x);
    let p = v3(x / 2600.0, y / 2600.0, 0.0);

    // Kollar (iki büyük, iki küçük)
    let s = arm_s(r, phi);
    let n = s.round();
    let d = s - n;
    let id = (n as i64).rem_euclid(4);
    let major = id == 1 || id == 3;
    let width_ly = if major { 1900.0 } else { 1300.0 };
    let ws = width_ly * K / (r * FRAC_PI_2);
    let reach = smoothstep(8_500.0, 14_000.0, r) * (1.0 - smoothstep(40_000.0, 56_000.0, r));
    let clump = 0.45 + 1.0 * fbm(p, 4, 41);
    let arm = (-(d / ws).powi(2)).exp() * if major { 1.0 } else { 0.62 } * reach * clump;
    // Kolların iç kenarında koyu toz şeridi
    let dust = (-((d + 0.95 * ws) / (0.4 * ws)).powi(2)).exp() * reach * (0.4 + 0.6 * fbm(p * 2.0, 3, 43));
    // Orion Kolu (Güneş'in bulunduğu kısa kol)
    let spur = (-((s - 0.52) / (ws * 0.75)).powi(2)).exp() * (-((phi + 0.05) / 0.32).powi(2)).exp() * 0.55 * clump;
    // Genç yıldız kümeleri ve parlayan gaz (pembe benekler)
    let hii = smoothstep(0.86, 0.97, value(v3(x / 450.0, y / 450.0, 0.0), 47)) * (arm + spur).min(1.0) * 0.6;

    // Eski yıldızlar: disk, çubuk, şişkinlik
    let disk = (-r / 11_000.0).exp() * (1.0 - smoothstep(45_000.0, 60_000.0, r)) * (0.8 + 0.4 * fbm(p * 0.7, 3, 45));
    let (cb, sb) = (BAR_ANGLE.cos(), BAR_ANGLE.sin());
    let bx = x * cb + y * sb;
    let by = -x * sb + y * cb;
    let bar = (-((bx / 13_000.0).powi(2) + (by / 4_300.0).powi(2)) * 1.6).exp();
    let bulge = (-(r / 4_200.0).powi(2)).exp();

    let old = [1.0, 0.85, 0.64];
    let young = [0.62, 0.76, 1.0];
    let pink = [1.0, 0.42, 0.62];
    let k_old = disk * 0.75 + bar * 1.3 + bulge * 2.2;
    let k_young = arm * 0.95 + spur;
    let shade = 1.0 - (dust * 0.75).min(0.85);
    let mut c = [0.0; 3];
    for i in 0..3 {
        c[i] = (old[i] * k_old + young[i] * k_young + pink[i] * hii * 0.8) * shade;
    }
    c
}

/// Yukarıdan bakışla galaksi haritası (1024 × 1024, merkez ortada).
pub fn make_texture() -> Texture {
    let n = 1024;
    let mut px = vec![0u32; n * n];
    px.par_chunks_mut(n).enumerate().for_each(|(j, row)| {
        let y = (1.0 - (j as f64 + 0.5) / n as f64 * 2.0) * MAP_R;
        for (i, o) in row.iter_mut().enumerate() {
            let x = ((i as f64 + 0.5) / n as f64 * 2.0 - 1.0) * MAP_R;
            let c = density(x, y);
            // Yumuşak doygunluk: parlak merkez beyaza kaçmasın
            let t = |v: f64| 255.0 * v / (1.0 + v) * 1.35;
            *o = pack([t(c[0]), t(c[1]), t(c[2])]);
        }
    });
    Texture { w: n, h: n, px }
}

/// Galaksiyi arka planın üstüne ekler (`alpha` 0–1 görünürlük).
pub fn draw(data: &mut [u8], w: usize, h: usize, view: &View, gal: &GalFrame, tex: &Texture, alpha: f32, coarse: bool) {
    // Hareket sırasında daha seyrek örnekle
    let step: usize = if coarse { 6 } else { 3 };
    let (gw, gh) = (w / step + 2, h / step + 2);
    let e = view.eye - gal.center;
    let (en, ex, ey) = (e.dot(gal.n), e.dot(gal.gx) / LY, e.dot(gal.gy) / LY);
    let stretch = 2.4; // şişkinlik basık bir elipsoit
    let e3 = v3(ex, ey, en / LY * stretch);
    let mut grid = vec![[0f32; 3]; gw * gh];
    grid.par_chunks_mut(gw).enumerate().for_each(|(gy_, grow)| {
        let sy = (h as f64 * 0.5 - (gy_ * step) as f64) / view.focal;
        for (gx_, g) in grow.iter_mut().enumerate() {
            let sx = ((gx_ * step) as f64 - w as f64 * 0.5) / view.focal;
            let d = (view.fwd + view.right * sx + view.up * sy).norm();
            let dn = d.dot(gal.n);
            let mut c = [0f32; 3];
            // Disk: ışının galaktik düzlemi kestiği nokta
            if dn.abs() > 1e-9 {
                let t = -en / dn;
                if t > 0.0 {
                    let x = ex + d.dot(gal.gx) * t / LY;
                    let y = ey + d.dot(gal.gy) * t / LY;
                    if x.abs() < MAP_R && y.abs() < MAP_R {
                        let s = tex.sample((0.5 + x / MAP_R * 0.5) as f32, (0.5 - y / MAP_R * 0.5) as f32);
                        // Eğik bakışta disk daha kalın görünür
                        let slab = (1.0 / dn.abs()).min(3.0).powf(0.6) as f32;
                        c = [s[0] * slab, s[1] * slab, s[2] * slab];
                    }
                }
            }
            // Şişkinlik ve hale: ışının merkeze en çok yaklaştığı yer
            let d3 = v3(d.dot(gal.gx), d.dot(gal.gy), dn * stretch);
            let tc = (-e3.dot(d3) / d3.dot(d3)).max(0.0);
            let q = (e3 + d3 * tc).len();
            let glow = (70.0 * (-(q / 3_800.0).powi(2)).exp() + 8.0 * (-(q / 26_000.0).powi(2)).exp()) as f32;
            *g = [c[0] + glow, c[1] + glow * 0.86, c[2] + glow * 0.66];
        }
    });
    data.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        let (gy_, ty) = (y / step, (y % step) as f32 / step as f32);
        let (r0, r1) = (&grid[gy_ * gw..(gy_ + 1) * gw], &grid[(gy_ + 1) * gw..(gy_ + 2) * gw]);
        for x in 0..w {
            let (gx_, tx) = (x / step, (x % step) as f32 / step as f32);
            let (a, b, c, d) = (r0[gx_], r0[gx_ + 1], r1[gx_], r1[gx_ + 1]);
            // Karanlık bölgede (galaksinin dışı) hiçbir şey yapma
            if a[0] + b[0] + c[0] + d[0] < 0.5 && a[2] + b[2] + c[2] + d[2] < 0.5 {
                continue;
            }
            let o = x * 4;
            for (k, ch) in [2usize, 1, 0].into_iter().enumerate() {
                let top = a[ch] + (b[ch] - a[ch]) * tx;
                let bot = c[ch] + (d[ch] - c[ch]) * tx;
                let v = ((top + (bot - top) * ty) * alpha / 255.0).min(1.0);
                let bg = row[o + k] as f32 / 255.0;
                row[o + k] = ((1.0 - (1.0 - bg) * (1.0 - v)) * 255.0) as u8;
            }
        }
    });
}

/// Kol adlarının yazılacağı noktalar (sahne konumu). Yerler NASA/JPL-Caltech
/// (R. Hurt) çiziminin etiketli sürümünden ölçülmüştür; x merkezden Güneş'e,
/// y galaktik boylam 270° yönünde (ışık yılı).
pub fn arm_labels(gal: &GalFrame) -> Vec<(&'static str, V3)> {
    vec![
        ("Perseus Kolu", gal.world(29_900.0, -12_500.0)),
        ("Yay–Karina Kolu", gal.world(-6_400.0, -11_100.0)),
        ("Kalkan–Erboğa Kolu", gal.world(-18_800.0, 19_400.0)),
        ("Gönye Kolu", gal.world(-3_000.0, 20_600.0)),
        ("Dış Kol", gal.world(30_900.0, -29_300.0)),
        ("Orion Kolu", gal.world(31_000.0, 6_000.0)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gunes_orion_kolunda_ve_merkez_dogru_yonde() {
        let g = frame();
        // Güneş (orijin) düzlemde ve merkezden 26.000 ışık yılı uzakta
        let e = -g.center;
        assert!((e.dot(g.gx) / LY - R0_LY).abs() < 1.0);
        assert!((e.dot(g.n) / LY).abs() < 1.0);
        // Güneş, Yay–Karina (0) ile Perseus (1) kolları arasında
        let s = arm_s(R0_LY, 0.0);
        assert!(s > 0.3 && s < 0.7, "{s}");
        // Merkez Yay takımyıldızı yönünde: ekliptiğin hemen güneyinde
        let dir = g.center.norm();
        assert!(dir.z.asin().to_degrees() < -4.0 && dir.z.asin().to_degrees() > -7.0, "{}", dir.z.asin().to_degrees());
    }
}
