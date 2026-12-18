//! Doku üretimi için 3B gürültü: değer gürültüsü, fBm, sırt gürültüsü ve
//! hücresel (Worley) krater alanı. Küre üzerindeki noktada örneklenir, böylece
//! eşdikdörtgen dokuda dikiş ve kutup bozulması olmaz.

use crate::math::V3;

#[inline]
fn hash3(x: i32, y: i32, z: i32, seed: u32) -> u32 {
    let mut h = seed ^ 0x9E37_79B9;
    h ^= (x as u32).wrapping_mul(0x85EB_CA6B);
    h = h.rotate_left(13).wrapping_mul(0xC2B2_AE35);
    h ^= (y as u32).wrapping_mul(0x27D4_EB2F);
    h = h.rotate_left(15).wrapping_mul(0x1656_67B1);
    h ^= (z as u32).wrapping_mul(0x9E37_79B1);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7FEB_352D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846C_A68B);
    h ^ (h >> 16)
}

#[inline]
fn unit(h: u32) -> f64 {
    (h >> 8) as f64 / (1u32 << 24) as f64
}

#[inline]
fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Değer gürültüsü, [0, 1).
pub fn value(p: V3, seed: u32) -> f64 {
    let (xi, yi, zi) = (p.x.floor(), p.y.floor(), p.z.floor());
    let (fx, fy, fz) = (fade(p.x - xi), fade(p.y - yi), fade(p.z - zi));
    let (x, y, z) = (xi as i32, yi as i32, zi as i32);
    let c = |dx: i32, dy: i32, dz: i32| unit(hash3(x + dx, y + dy, z + dz, seed));
    let l = |a: f64, b: f64, t: f64| a + (b - a) * t;
    let x00 = l(c(0, 0, 0), c(1, 0, 0), fx);
    let x10 = l(c(0, 1, 0), c(1, 1, 0), fx);
    let x01 = l(c(0, 0, 1), c(1, 0, 1), fx);
    let x11 = l(c(0, 1, 1), c(1, 1, 1), fx);
    l(l(x00, x10, fy), l(x01, x11, fy), fz)
}

/// Kesirli Brown hareketi: `oct` katman, [0, 1].
pub fn fbm(p: V3, oct: u32, seed: u32) -> f64 {
    let (mut sum, mut amp, mut norm, mut q) = (0.0, 1.0, 0.0, p);
    for i in 0..oct {
        sum += value(q, seed.wrapping_add(i * 1013)) * amp;
        norm += amp;
        amp *= 0.5;
        q = q * 2.03;
    }
    sum / norm
}

/// Sırt gürültüsü (ince çizgiler: Europa'nın çatlakları), [0, 1].
pub fn ridged(p: V3, oct: u32, seed: u32) -> f64 {
    let (mut sum, mut amp, mut norm, mut q) = (0.0, 1.0, 0.0, p);
    for i in 0..oct {
        let n = 1.0 - (value(q, seed.wrapping_add(i * 7919)) * 2.0 - 1.0).abs();
        sum += n * n * amp;
        norm += amp;
        amp *= 0.55;
        q = q * 2.1;
    }
    sum / norm
}

/// Krater alanı: hücresel gürültüyle rastgele kraterler. Dönüş: (yükseklik
/// etkisi −1…+1: çukur negatif, kenar pozitif; ışın parlaklığı 0…1).
pub fn craters(p: V3, freq: f64, density: f64, seed: u32) -> (f64, f64) {
    let q = p * freq;
    let (xi, yi, zi) = (q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32);
    let mut h = 0.0;
    let mut ray: f64 = 0.0;
    for dz in -1..=1 {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (cx, cy, cz) = (xi + dx, yi + dy, zi + dz);
                let hh = hash3(cx, cy, cz, seed);
                if unit(hh) > density {
                    continue;
                }
                let jx = unit(hash3(cx, cy, cz, seed ^ 0xA5A5)) * 0.8 + 0.1;
                let jy = unit(hash3(cx, cy, cz, seed ^ 0x5A5A)) * 0.8 + 0.1;
                let jz = unit(hash3(cx, cy, cz, seed ^ 0x3C3C)) * 0.8 + 0.1;
                let r = 0.12 + unit(hash3(cx, cy, cz, seed ^ 0xC3C3)).powi(3) * 0.38;
                let d = ((q.x - (cx as f64 + jx)).powi(2) + (q.y - (cy as f64 + jy)).powi(2) + (q.z - (cz as f64 + jz)).powi(2)).sqrt() / r;
                if d < 1.0 {
                    // Çanak: ortası çukur, kenara doğru yükselir
                    h += -0.9 * (1.0 - d * d) + 0.25 * d.powi(6);
                } else if d < 1.45 {
                    // Dış kenar sırtı
                    let k = (d - 1.0) / 0.45;
                    h += 0.35 * (1.0 - k) * (1.0 - k);
                }
                // Genç kraterlerin parlak ışınları (az sayıda)
                if unit(hh ^ 0x7777) < 0.06 && d < 4.0 {
                    let ang = (q.y - cy as f64 - jy).atan2(q.x - cx as f64 - jx);
                    let streak = (ang * 9.0 + unit(hh) * 6.0).sin().abs().powf(8.0);
                    ray = ray.max(streak * (1.0 - d / 4.0).max(0.0));
                }
            }
        }
    }
    (h.clamp(-1.0, 1.0), ray)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::v3;

    #[test]
    fn gurultu_araliginda() {
        for i in 0..500 {
            let p = v3(i as f64 * 0.37, i as f64 * 0.11 - 3.0, (i as f64).sin() * 5.0);
            let v = fbm(p, 5, 3);
            assert!((0.0..=1.0).contains(&v));
            let r = ridged(p, 4, 9);
            assert!((0.0..=1.0).contains(&r));
        }
    }
}
