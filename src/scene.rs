//! Sahne: gök cisimlerinin seçilen andaki konumu, boyutu ve yönelimi; görsel
//! ve gerçek ölçek; kamera ve izdüşüm.
//!
//! **Gerçek ölçek**: 1 AB = 10 birim, yarıçaplar gerçek. Gezegenler bu ölçekte
//! piksel bile tutmaz; bu yüzden açılışta **görsel ölçek** kullanılır:
//! uzaklıklar `10·d^0,45` ile sıkıştırılır (Merkür 6,5, Dünya 10, Neptün 46
//! birim), yarıçaplar `0,35·(R/R⊕)^0,5` ile büyütülür, uydular gezegenlerinin
//! dışına taşınır. İki ölçek arasında konumlar doğrusal, yarıçaplar geometrik
//! olarak karıştırılır (`blend` 0 görsel, 1 gerçek).

use crate::astro::{self, circular_orbit, moon_geocentric, AU_KM, EARTH_MOON_MASS_RATIO, PLANET_ELEMENTS};
use crate::bodies::{Kind, Orbit, Spin, BODIES, EARTH, SUN};
use crate::math::{v3, Frame, V3};
use crate::objects::{self, NB};
use crate::stars::{LY, STARS};

pub const REAL_UNITS_PER_AU: f64 = 10.0;
const EARTH_R_KM: f64 = 6_371.0;

/// Görsel ölçekte Güneş merkezli uzaklık eşlemesi (AB → birim).
pub fn vis_dist(au: f64) -> f64 {
    10.0 * au.max(0.0).powf(0.45)
}

pub fn vis_point(p_au: V3) -> V3 {
    let d = p_au.len();
    if d < 1e-12 {
        return V3::ZERO;
    }
    p_au * (vis_dist(d) / d)
}

pub fn vis_radius(i: usize) -> f64 {
    let b = &BODIES[i];
    if i == SUN {
        return 2.2;
    }
    (0.35 * (b.radius_km / EARTH_R_KM).sqrt()).max(0.03)
}

pub fn real_radius(i: usize) -> f64 {
    BODIES[i].radius_km / AU_KM * REAL_UNITS_PER_AU
}

/// Görsel ölçekte uydunun gezegen merkezine uzaklığı.
pub fn vis_moon_dist(i: usize, a_km: f64) -> f64 {
    let p = BODIES[i].parent.unwrap_or(SUN);
    let rp = vis_radius(p);
    let ratio = a_km / BODIES[p].radius_km;
    let base = if BODIES[p].rings { 2.55 } else { 1.6 };
    rp * (base + 0.3 * ratio.powf(0.6))
}

#[derive(Clone, Copy, Debug)]
pub struct BodyState {
    /// Sahne konumu (birim)
    pub pos: V3,
    pub radius: f64,
    pub frame: Frame,
    /// Güneş merkezli gerçek konum (AB)
    pub real_au: V3,
}

pub struct Scene {
    pub jd: f64,
    pub blend: f64,
    pub bodies: Vec<BodyState>,
}

fn moon_orbit_params(i: usize) -> Option<(f64, f64, f64, f64)> {
    match BODIES[i].orbit {
        Orbit::Circular { a_km, period, phase, incl } => Some((a_km, period, phase, incl)),
        _ => None,
    }
}

/// Gerçek konumlar (AB) ve eksen takımları.
fn real_positions(jd: f64) -> (Vec<V3>, Vec<Frame>) {
    let n = BODIES.len();
    let mut pos = vec![V3::ZERO; n];
    let mut frames = vec![Frame::IDENTITY; n];
    let moon_geo = moon_geocentric(jd);
    // Gezegenler ve Güneş
    for i in 0..n {
        if let Orbit::Planet(k) = BODIES[i].orbit {
            pos[i] = PLANET_ELEMENTS[k].position(jd);
            if i == EARTH {
                pos[i] = pos[i] - moon_geo * EARTH_MOON_MASS_RATIO;
            }
        }
        if let Spin::Iau(r) = BODIES[i].spin {
            frames[i] = r.frame(jd);
        }
    }
    // Uydular
    for i in 0..n {
        let Some(p) = BODIES[i].parent else { continue };
        if BODIES[i].kind != Kind::Moon {
            continue;
        }
        match BODIES[i].orbit {
            Orbit::EarthMoon => pos[i] = pos[p] + moon_geo,
            Orbit::Circular { a_km, period, phase, incl } => {
                let off = circular_orbit(&frames[p], a_km / AU_KM, period, phase, incl, jd);
                pos[i] = pos[p] + off;
            }
            _ => {}
        }
        if let Spin::Locked = BODIES[i].spin {
            // Kilitli dönüş: x ekseni (boylam 0) ana gezegene bakar
            let z = frames[p].z;
            let to_parent = pos[p] - pos[i];
            let x = (to_parent - z * to_parent.dot(z)).norm();
            frames[i] = Frame { x, y: z.cross(x), z };
        }
    }
    (pos, frames)
}

impl Scene {
    pub fn compute(jd: f64, blend: f64) -> Scene {
        let (real, frames) = real_positions(jd);
        let n = BODIES.len();
        let mut vis = vec![V3::ZERO; n];
        for i in 0..n {
            match BODIES[i].orbit {
                Orbit::Center => {}
                Orbit::Planet(k) => {
                    // Dünya için Dünya–Ay ağırlık merkezi (görselde Ay'ın sallantısı gösterilmez)
                    let p = if i == EARTH { PLANET_ELEMENTS[k].position(jd) } else { real[i] };
                    vis[i] = vis_point(p);
                }
                _ => {}
            }
        }
        let mut bodies = Vec::with_capacity(objects::total());
        for i in 0..n {
            let (pos, radius) = if BODIES[i].kind == Kind::Moon {
                let p = BODIES[i].parent.unwrap_or(SUN);
                let off_real = real[i] - real[p];
                let a_km = moon_orbit_params(i).map(|o| o.0).unwrap_or(off_real.len() * AU_KM);
                let off_vis = off_real.norm() * vis_moon_dist(i, a_km);
                let pv = vis[p] + off_vis;
                let pr = real[i] * REAL_UNITS_PER_AU;
                (pv.lerp(pr, blend), geo_lerp(vis_radius(i), real_radius(i), blend))
            } else {
                (vis[i].lerp(real[i] * REAL_UNITS_PER_AU, blend), geo_lerp(vis_radius(i), real_radius(i), blend))
            };
            bodies.push(BodyState { pos, radius, frame: frames[i], real_au: real[i] });
        }
        // Yıldızlar: gerçek konumlarında (her iki ölçekte de)
        for s in STARS.iter() {
            let pos = s.position();
            let radius = geo_lerp(star_vis_radius(s.radius), star_real_radius(s.radius), blend);
            bodies.push(BodyState { pos, radius, frame: Frame::IDENTITY, real_au: pos / REAL_UNITS_PER_AU });
        }
        // Ötegezegenler: yıldızlarının çevresinde dairesel yörüngede
        for (k, s) in STARS.iter().enumerate() {
            let star = bodies[NB + k];
            for (j, e) in s.planets.iter().enumerate() {
                let (u, w) = exo_plane(k);
                let ang = j as f64 * 2.4 + k as f64 * 0.7 + (jd - astro::J2000) / e.period_d * std::f64::consts::TAU;
                let dir = u * ang.cos() + w * ang.sin();
                let r_orbit = exo_orbit_radius(k, j, blend);
                let pos = star.pos + dir * r_orbit;
                let r_e = e.radius_est();
                let vis_r = (0.22 * r_e.powf(0.4)).clamp(0.16, 0.45);
                let real_r = r_e * EARTH_R_KM / AU_KM * REAL_UNITS_PER_AU;
                bodies.push(BodyState { pos, radius: geo_lerp(vis_r, real_r, blend), frame: Frame::IDENTITY, real_au: pos / REAL_UNITS_PER_AU });
            }
        }
        // Samanyolu merkezi
        let gal = crate::galaxy::frame();
        bodies.push(BodyState { pos: gal.center, radius: 2_500.0 * LY, frame: Frame::IDENTITY, real_au: gal.center / REAL_UNITS_PER_AU });
        Scene { jd, blend, bodies }
    }

    /// Ötegezegen yörüngesi (yıldızının çevresinde daire), `n` nokta.
    pub fn exo_orbit(&self, i: usize, n: usize) -> Option<Vec<V3>> {
        let objects::Obj::Exo(k, j) = objects::obj(i) else { return None };
        let center = self.bodies[NB + k].pos;
        let (u, w) = exo_plane(k);
        let r = exo_orbit_radius(k, j, self.blend);
        Some(
            (0..=n)
                .map(|m| {
                    let a = m as f64 / n as f64 * std::f64::consts::TAU;
                    center + (u * a.cos() + w * a.sin()) * r
                })
                .collect(),
        )
    }

    /// Gezegen yörüngesi (sahne birimiyle), `n` nokta.
    pub fn planet_orbit(&self, i: usize, n: usize) -> Option<Vec<V3>> {
        let el = crate::bodies::elements(i)?;
        Some(
            el.orbit_points(self.jd, n)
                .into_iter()
                .map(|p| vis_point(p).lerp(p * REAL_UNITS_PER_AU, self.blend))
                .collect(),
        )
    }

    /// Uydu yörüngesi (sahne birimiyle): ana gezegenin şimdiki konumu çevresinde.
    pub fn moon_orbit(&self, i: usize, n: usize) -> Option<Vec<V3>> {
        let p = BODIES[i].parent?;
        let center = self.bodies[p].pos;
        let me = self.bodies[i];
        let off_real = me.real_au - self.bodies[p].real_au;
        let r_real = off_real.len();
        let (normal, a_km) = match BODIES[i].orbit {
            Orbit::Circular { a_km, incl, .. } => {
                let f = self.bodies[p].frame;
                let (si, ci) = (incl.to_radians().sin(), incl.to_radians().cos());
                // circular_orbit'in eğik düzleminin normali
                (f.y * (-si) + f.z * ci, a_km)
            }
            Orbit::EarthMoon => {
                let next = moon_geocentric(self.jd + 0.05);
                (off_real.cross(next).norm(), r_real * AU_KM)
            }
            _ => return None,
        };
        let radius = vis_moon_dist(i, a_km) + (r_real * REAL_UNITS_PER_AU - vis_moon_dist(i, a_km)) * self.blend;
        let u = off_real.norm();
        let w = normal.cross(u).norm();
        Some(
            (0..=n)
                .map(|k| {
                    let a = k as f64 / n as f64 * std::f64::consts::TAU;
                    center + (u * a.cos() + w * a.sin()) * radius
                })
                .collect(),
        )
    }
}

// ------------------------------------------------------------ sarmal görünüm

/// Güneş'in Samanyolu merkezine göre hızı (km/s, ekliptik eksenlerinde):
/// galaksinin dairesel dönüşü 232,8 km/s (l = 90° yönünde) ile Güneş'in
/// yerel durgun çerçeveye göre kendi hareketinin toplamı (Schönrich, Binney
/// ve Dehnen 2010: U 11,1 · V 12,24 · W 7,25 km/s). Büyüklüğü ≈ 245 km/s,
/// yönü Kuğu takımyıldızı, ekliptik düzleminden ≈ 60,6° yukarıda.
pub fn sun_galactic_velocity() -> V3 {
    let g = crate::galaxy::frame();
    let c = g.center.norm();
    let l90 = g.n.cross(c);
    c * 11.1 + l90 * (232.8 + 12.24) + g.n * 7.25
}

/// Görsel ölçekte Güneş'in sarmal görünümdeki hızı (birim/gün): Dünya'nın
/// bir yılda çizdiği sarmal adımı yörünge yarıçapının 1,5 katı olsun diye
/// yavaşlatılmıştır. Gerçek ölçekte gerçek hız kullanılır (≈ 52 AB/yıl).
const HELIX_VIS_PER_DAY: f64 = 15.0 / 365.25;

/// Sarmal görünümde Güneş'in hızı (sahne birimi/gün).
pub fn helix_speed(blend: f64) -> f64 {
    let real = sun_galactic_velocity().len() * 86_400.0 / AU_KM * REAL_UNITS_PER_AU;
    geo_lerp(HELIX_VIS_PER_DAY, real, blend)
}

/// Gezegen ya da uydunun `jd` anındaki Güneş merkezli sahne konumu
/// (`Scene::compute` ile aynı eşleme; Dünya için Dünya–Ay ağırlık merkezi).
fn body_point(i: usize, jd: f64, blend: f64) -> Option<V3> {
    match BODIES[i].orbit {
        Orbit::Planet(k) => {
            let p = PLANET_ELEMENTS[k].position(jd);
            Some(vis_point(p).lerp(p * REAL_UNITS_PER_AU, blend))
        }
        Orbit::EarthMoon | Orbit::Circular { .. } => {
            let p = BODIES[i].parent?;
            let base = body_point(p, jd, blend)?;
            let (off, a_km) = match BODIES[i].orbit {
                Orbit::Circular { a_km, period, phase, incl } => {
                    let f = match BODIES[p].spin {
                        Spin::Iau(r) => r.frame(jd),
                        _ => Frame::IDENTITY,
                    };
                    (circular_orbit(&f, a_km / AU_KM, period, phase, incl, jd), a_km)
                }
                _ => {
                    let m = moon_geocentric(jd);
                    (m, m.len() * AU_KM)
                }
            };
            Some(base + (off.norm() * vis_moon_dist(i, a_km)).lerp(off * REAL_UNITS_PER_AU, blend))
        }
        Orbit::Center => None,
    }
}

/// Cismin yörünge dönemi (gün): sarmalı yeterli sıklıkta örneklemek için.
fn period_days(i: usize) -> Option<f64> {
    match BODIES[i].orbit {
        Orbit::Planet(k) => Some(PLANET_ELEMENTS[k].period_days().abs()),
        Orbit::Circular { period, .. } => Some(period.abs()),
        Orbit::EarthMoon => Some(27.32),
        Orbit::Center => None,
    }
}

impl Scene {
    /// Sarmal görünüm: Güneş galakside `dir` yönünde `speed` (birim/gün)
    /// hızla ilerlerken cismin son `span` günde çizdiği iz; ilk nokta
    /// şimdiki konum. Bir tur 48 noktayla örneklenir; iz `max_turns`
    /// turdan sıksa (sarmal birbirine karışır) `None`.
    pub fn helix_trail(&self, i: usize, span: f64, speed: f64, dir: V3, max_turns: f64) -> Option<Vec<V3>> {
        let turns = span / period_days(i)?;
        if turns > max_turns {
            return None;
        }
        let n = (turns * 48.0).ceil().max(32.0);
        let n = n as usize;
        Some(
            (0..=n)
                .filter_map(|k| {
                    let back = span * k as f64 / n as f64;
                    body_point(i, self.jd - back, self.blend).map(|p| p - dir * (speed * back))
                })
                .collect(),
        )
    }
}

/// Yıldızın görsel ölçekteki yarıçapı (Güneş 2,2 birim ile aynı ölçü).
pub fn star_vis_radius(r_sun: f64) -> f64 {
    2.2 * r_sun.sqrt()
}

pub fn star_real_radius(r_sun: f64) -> f64 {
    r_sun * 696_000.0 / AU_KM * REAL_UNITS_PER_AU
}

/// Ötegezegenin yörünge yarıçapı: görselde sırayla eşit aralıklı (gerçek
/// oranlar kartta yazar), gerçek ölçekte AB × 10.
pub fn exo_orbit_radius(k: usize, j: usize, blend: f64) -> f64 {
    let s = &STARS[k];
    let vis = star_vis_radius(s.radius) * 1.6 + 0.95 * (j + 1) as f64;
    let real = s.planets[j].a_au * REAL_UNITS_PER_AU;
    vis + (real - vis) * blend
}

/// Yıldızın gezegen düzlemi (gerçek eğimler çoğunlukla bilinmiyor; sabit,
/// yıldıza göre değişen bir eğim).
fn exo_plane(k: usize) -> (V3, V3) {
    let a = 0.25 + 0.2 * (k % 3) as f64;
    let b = k as f64 * 1.7;
    let n = v3(a.sin() * b.cos(), a.sin() * b.sin(), a.cos());
    let u = n.cross(V3::Z);
    let u = if u.len() < 1e-6 { v3(1.0, 0.0, 0.0) } else { u.norm() };
    (u, n.cross(u))
}

fn geo_lerp(a: f64, b: f64, t: f64) -> f64 {
    (a.ln() + (b.ln() - a.ln()) * t).exp()
}

// ------------------------------------------------------------------ kamera

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub target: V3,
    /// Hedef çevresinde yatay açı (radyan)
    pub yaw: f64,
    /// Ekliptik düzleminden yükseklik açısı (radyan)
    pub pitch: f64,
    pub dist: f64,
    /// Dikey görüş açısı (radyan)
    pub fov: f64,
}

impl Camera {
    pub fn eye(&self) -> V3 {
        let (sp, cp) = self.pitch.sin_cos();
        let (sy, cy) = self.yaw.sin_cos();
        self.target + v3(cp * cy, cp * sy, sp) * self.dist
    }
}

/// Bir karenin görüş geometrisi: kameraya göre konum hesabı ve izdüşüm.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub eye: V3,
    pub fwd: V3,
    pub right: V3,
    pub up: V3,
    /// Odak uzaklığı (piksel)
    pub focal: f64,
    pub w: f64,
    pub h: f64,
}

impl View {
    pub fn new(cam: &Camera, w: u32, h: u32) -> View {
        let eye = cam.eye();
        let fwd = (cam.target - eye).norm();
        let mut right = fwd.cross(V3::Z);
        if right.len() < 1e-9 {
            right = v3(1.0, 0.0, 0.0);
        }
        let right = right.norm();
        let up = right.cross(fwd);
        let focal = h as f64 * 0.5 / (cam.fov * 0.5).tan();
        View { eye, fwd, right, up, focal, w: w as f64, h: h as f64 }
    }

    /// Dünya konumu → (ekran x, ekran y, derinlik). Kameranın arkasındaysa None.
    pub fn project(&self, p: V3) -> Option<(f64, f64, f64)> {
        let r = p - self.eye;
        let z = r.dot(self.fwd);
        if z <= 1e-9 {
            return None;
        }
        Some((self.w * 0.5 + r.dot(self.right) / z * self.focal, self.h * 0.5 - r.dot(self.up) / z * self.focal, z))
    }

    /// Kameraya göre (sağ, yukarı, ileri) bileşenleri.
    pub fn to_cam(&self, p: V3) -> V3 {
        let r = p - self.eye;
        v3(r.dot(self.right), r.dot(self.up), r.dot(self.fwd))
    }

    /// Küre ekranda kaç piksel yarıçaplı görünür (yaklaşık).
    pub fn pixel_radius(&self, center: V3, radius: f64) -> f64 {
        let d = (center - self.eye).len();
        if d <= radius {
            return 1e9;
        }
        radius / (d * d - radius * radius).sqrt() * self.focal
    }
}

/// Cisimler arasındaki gerçek uzaklık (km).
pub fn distance_km(a: &BodyState, b: &BodyState) -> f64 {
    (a.real_au - b.real_au).len() * astro::AU_KM
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gorsel_olcekte_uydular_gezegen_disinda() {
        let s = Scene::compute(astro::J2000 + 9000.0, 0.0);
        for (i, b) in BODIES.iter().enumerate() {
            if let Some(p) = b.parent {
                if b.kind == Kind::Moon {
                    let d = (s.bodies[i].pos - s.bodies[p].pos).len();
                    let min = s.bodies[p].radius * if BODIES[p].rings { 2.4 } else { 1.0 } + s.bodies[i].radius;
                    assert!(d > min, "{} gezegeninin içinde ({d} ≤ {min})", b.name);
                }
            }
        }
        // Gezegenler Güneş'in dışında ve sıralı
        let mut last = s.bodies[SUN].radius;
        for i in 1..=9 {
            let d = s.bodies[i].pos.len();
            assert!(d > last, "{}", BODIES[i].name);
            last = d;
        }
    }

    #[test]
    fn gercek_olcekte_ay_uzakligi() {
        let s = Scene::compute(astro::J2000, 1.0);
        let km = (s.bodies[crate::bodies::MOON].pos - s.bodies[EARTH].pos).len() / REAL_UNITS_PER_AU * AU_KM;
        assert!((km - 384_400.0).abs() < 30_000.0, "{km}");
        let r = s.bodies[EARTH].radius / REAL_UNITS_PER_AU * AU_KM;
        assert!((r - 6371.0).abs() < 1.0);
    }

    #[test]
    fn izdusum_merkez() {
        let cam = Camera { target: V3::ZERO, yaw: 0.3, pitch: 0.4, dist: 50.0, fov: 0.8 };
        let v = View::new(&cam, 1920, 1080);
        let (x, y, z) = v.project(V3::ZERO).unwrap();
        assert!((x - 960.0).abs() < 1e-6 && (y - 540.0).abs() < 1e-6 && (z - 50.0).abs() < 1e-9);
    }
}

