//! Küçük 3B vektör matematiği (f64). Sahne konumları f64 tutulur: gerçek
//! ölçekte Neptün'e bakarken Dünya'nın yarıçapı kadar ayrıntı da gerekir.

use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub const fn v3(x: f64, y: f64, z: f64) -> V3 {
    V3 { x, y, z }
}

impl V3 {
    pub const ZERO: V3 = v3(0.0, 0.0, 0.0);
    pub const Z: V3 = v3(0.0, 0.0, 1.0);

    pub fn dot(self, o: V3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: V3) -> V3 {
        v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn len(self) -> f64 {
        self.dot(self).sqrt()
    }
    pub fn norm(self) -> V3 {
        let l = self.len();
        if l > 0.0 {
            self / l
        } else {
            self
        }
    }
    pub fn lerp(self, o: V3, t: f64) -> V3 {
        self + (o - self) * t
    }
    /// Küresel koordinat: boylam (x'ten y'ye), enlem; radyan.
    pub fn from_lonlat(lon: f64, lat: f64) -> V3 {
        v3(lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin())
    }
    /// X ekseni çevresinde döndürme (ekvatoral ↔ ekliptik).
    pub fn rot_x(self, a: f64) -> V3 {
        let (s, c) = a.sin_cos();
        v3(self.x, c * self.y - s * self.z, s * self.y + c * self.z)
    }
    /// `axis` (birim) çevresinde `a` radyan döndürme (Rodrigues).
    pub fn rot_axis(self, axis: V3, a: f64) -> V3 {
        let (s, c) = a.sin_cos();
        self * c + axis.cross(self) * s + axis * (axis.dot(self) * (1.0 - c))
    }
}

impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl AddAssign for V3 {
    fn add_assign(&mut self, o: V3) {
        *self = *self + o;
    }
}
impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f64> for V3 {
    type Output = V3;
    fn mul(self, k: f64) -> V3 {
        v3(self.x * k, self.y * k, self.z * k)
    }
}
impl Div<f64> for V3 {
    type Output = V3;
    fn div(self, k: f64) -> V3 {
        v3(self.x / k, self.y / k, self.z / k)
    }
}
impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        v3(-self.x, -self.y, -self.z)
    }
}

/// Gök cisminin kendi eksen takımı (ekliptik çerçevede birim vektörler):
/// `x` başlangıç meridyeni (boylam 0), `y` 90° doğu, `z` kuzey kutbu.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub x: V3,
    pub y: V3,
    pub z: V3,
}

impl Frame {
    pub const IDENTITY: Frame = Frame { x: v3(1.0, 0.0, 0.0), y: v3(0.0, 1.0, 0.0), z: v3(0.0, 0.0, 1.0) };

    /// Dünya çerçevesindeki yönü cismin çerçevesine çevirir.
    #[cfg(test)]
    pub fn to_local(&self, v: V3) -> V3 {
        v3(v.dot(self.x), v.dot(self.y), v.dot(self.z))
    }
}

pub fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eksen_cevresinde_dondurme() {
        let v = v3(1.0, 0.0, 0.0).rot_axis(V3::Z, std::f64::consts::FRAC_PI_2);
        assert!((v - v3(0.0, 1.0, 0.0)).len() < 1e-12);
    }
}
