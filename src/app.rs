//! Uygulama durumu: zaman, kamera, seçim, ölçek geçişi ve dokunma hareketleri.
//! Pencereden bağımsızdır (önizleme kipinde de kullanılır).

use std::collections::HashMap;
use std::time::Instant;

use crate::astro::{jd_from_unix, J2000};
use crate::bodies::{Kind, BODIES, SATURN, SUN};
use crate::objects::{self, Obj};
use crate::stars::LY;
use crate::math::{v3, smoothstep, V3};
use crate::render::OnScreen;
use crate::scene::{Camera, Scene};
use crate::ui::{Action, Button};

/// Zaman hızları (gün / gerçek saniye) ve adları.
pub const SPEEDS: [(f64, &str); 11] = [
    (-365.25, "−1 yıl/sn"),
    (-30.0, "−1 ay/sn"),
    (-7.0, "−1 hafta/sn"),
    (-1.0, "−1 gün/sn"),
    (-1.0 / 24.0, "−1 saat/sn"),
    (1.0 / 86_400.0, "gerçek zaman"),
    (1.0 / 24.0, "1 saat/sn"),
    (1.0, "1 gün/sn"),
    (7.0, "1 hafta/sn"),
    (30.0, "1 ay/sn"),
    (365.25, "1 yıl/sn"),
];
pub const REALTIME: usize = 5;

/// Gösterilebilen tarih aralığı (yörünge öğeleri 1800–2050 için en doğrudur).
pub const JD_MIN: f64 = J2000 - 300.0 * 365.25;
pub const JD_MAX: f64 = J2000 + 300.0 * 365.25;

const SCALE_SECS: f64 = 2.0;
const FLY_SECS: f64 = 1.6;
const TAP_SLOP: f64 = 14.0;

/// Odaklanınca kameranın Güneş yönünden sapma açısı (radyan)
const SIDE_ANGLE: f64 = 0.65;

/// Görünüm ölçekleri: Güneş Sistemi, yakın yıldızlar, Samanyolu
pub const SCOPE_NEAR_STARS: f64 = 32.0 * LY;
pub const SCOPE_GALAXY: f64 = 125_000.0 * LY;
/// En uzak kamera uzaklığı
const MAX_DIST: f64 = 260_000.0 * LY;

struct Fly {
    secs: f64,
    from_target: V3,
    from_dist: f64,
    to_dist: f64,
    /// Kameranın varışta duracağı açılar (Güneş'in aydınlattığı yüze bakar)
    from_angles: (f64, f64),
    to_angles: Option<(f64, f64)>,
    t: f64,
}

#[derive(Clone, Copy)]
struct Touch {
    x: f64,
    y: f64,
}

pub struct Sim {
    /// Küreler yarım çözünürlükte çizilsin mi (yavaş makinede kamera hareketi)
    pub coarse: bool,
    pub jd: f64,
    pub playing: bool,
    pub speed: usize,
    pub real_scale: bool,
    /// Ölçek geçişi ilerlemesi: 0 görsel, 1 gerçek (yumuşatılmadan)
    scale_t: f64,
    pub cam: Camera,
    pub focus: usize,
    pub selected: Option<usize>,
    fly: Option<Fly>,
    pub show_orbits: bool,
    /// Sarmal görünüm: Güneş'in galaksideki hareketiyle gezegenlerin izleri
    pub helix: bool,
    /// Seçili cismin iç yapısı (kesik görünüm ve katman açıklamaları)
    pub structure: bool,
    pub show_labels: bool,
    pub quit: bool,
    /// Hakkında kartı açık
    pub about: bool,
    pub scene: Scene,
    /// Son karede ekranda görünen cisimler (seçme için)
    pub on_screen: Vec<OnScreen>,
    pub buttons: Vec<Button>,
    pub ui: f64,
    touches: HashMap<u64, Touch>,
    pressed: Option<(u64, Action)>,
    tap: Option<(u64, f64, f64, Instant)>,
    last_tap: Option<(usize, Instant)>,
    pinch: Option<(f64, f64)>,
    spin: (f64, f64),
    last_move: Instant,
    pub started: Instant,
    pub cloud_drift: f64,
    /// Bir şey değişti, yeniden çizilmeli
    pub dirty: bool,
}

pub fn now_jd() -> f64 {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
    jd_from_unix(secs)
}

pub const OVERVIEW_DIST: f64 = 105.0;

impl Sim {
    pub fn new(jd: f64) -> Sim {
        let scene = Scene::compute(jd, 0.0);
        Sim {
            jd,
            playing: true,
            speed: REALTIME,
            real_scale: false,
            scale_t: 0.0,
            cam: Camera { target: V3::ZERO, yaw: -1.9, pitch: 0.52, dist: OVERVIEW_DIST, fov: 50f64.to_radians() },
            focus: SUN,
            selected: None,
            fly: None,
            show_orbits: true,
            helix: false,
            structure: false,
            show_labels: true,
            quit: false,
            about: false,
            scene,
            on_screen: Vec::new(),
            buttons: Vec::new(),
            ui: 1.0,
            touches: HashMap::new(),
            pressed: None,
            tap: None,
            last_tap: None,
            pinch: None,
            spin: (0.0, 0.0),
            last_move: Instant::now(),
            started: Instant::now(),
            cloud_drift: 0.0,
            dirty: true,
            coarse: false,
        }
    }

    pub fn blend(&self) -> f64 {
        smoothstep(0.0, 1.0, self.scale_t)
    }

    /// Şu an hareket var mı (her kare çizilmeli mi)?
    /// Kamera ya da ölçek değişiyor mu (zamanın akması sayılmaz)
    pub fn camera_moving(&self) -> bool {
        self.fly.is_some()
            || (self.scale_t > 0.0 && self.scale_t < 1.0)
            || self.spin.0.abs() + self.spin.1.abs() > 1e-4
            || !self.touches.is_empty()
    }

    pub fn animating(&self) -> bool {
        self.fly.is_some()
            || (self.scale_t > 0.0 && self.scale_t < 1.0)
            || self.spin.0.abs() + self.spin.1.abs() > 1e-4
            || !self.touches.is_empty()
            || (self.playing && self.speed != REALTIME)
            || self.cutaway().is_some()
    }

    fn extent(&self, blend: f64) -> f64 {
        // Neptün yörüngesinin büyüklüğü
        46.0 + (300.0 - 46.0) * blend
    }

    fn radius_of(&self, i: usize) -> f64 {
        self.scene.bodies[i].radius
    }

    fn min_dist(&self) -> f64 {
        if self.focus == objects::galaxy() {
            return 1_500.0 * LY;
        }
        self.radius_of(self.focus) * 1.25
    }

    fn max_dist(&self) -> f64 {
        MAX_DIST
    }

    /// Şu anki görünüm ölçeği: 0 Güneş Sistemi, 1 yıldızlar, 2 galaksi
    pub fn scope(&self) -> usize {
        let away = matches!(objects::obj(self.focus), Obj::Star(_) | Obj::Exo(..));
        if self.cam.dist >= 3_000.0 * LY || self.focus == objects::galaxy() {
            2
        } else if self.cam.dist >= 0.4 * LY || away {
            1
        } else {
            0
        }
    }

    /// Kameranın baktığı nokta: çok uzaklaşınca galaksinin merkezine kayar
    fn aim(&self, focus_pos: V3, dist: f64) -> V3 {
        let t = smoothstep(6_000.0 * LY, 70_000.0 * LY, dist);
        if t <= 0.0 {
            return focus_pos;
        }
        focus_pos.lerp(self.scene.bodies[objects::galaxy()].pos, t)
    }

    /// Bir cisme yaklaşırken varılacak uzaklık.
    fn view_dist(&self, i: usize) -> f64 {
        let r = self.radius_of(i);
        match objects::obj(i) {
            Obj::Galaxy => return SCOPE_GALAXY,
            Obj::Star(k) => {
                let n = crate::stars::STARS[k].planets.len();
                let outer = if n > 0 { crate::scene::exo_orbit_radius(k, n - 1, self.blend()) } else { 0.0 };
                return (r * 7.0).max(outer * 2.6);
            }
            _ => {}
        }
        if i == SATURN {
            r * 9.0
        } else if i == SUN {
            r * 7.0
        } else {
            r * 5.0
        }
    }

    pub fn update(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        if self.playing {
            self.jd = (self.jd + SPEEDS[self.speed].0 * dt).clamp(JD_MIN, JD_MAX);
            if self.jd <= JD_MIN || self.jd >= JD_MAX {
                self.playing = false;
            }
        }
        // Bulutlar Dünya'ya göre yavaşça kayar (gün başına doku genişliğinin ~%2'si)
        self.cloud_drift = ((self.jd - J2000) * 0.02).rem_euclid(1.0);

        // Ölçek geçişi; odaktaki cisim aynı büyüklükte kalsın diye uzaklık ölçeklenir
        let old_blend = self.blend();
        let target = if self.real_scale { 1.0 } else { 0.0 };
        if self.scale_t != target {
            let step = dt / SCALE_SECS;
            self.scale_t = if target > self.scale_t { (self.scale_t + step).min(1.0) } else { (self.scale_t - step).max(0.0) };
        }
        let blend = self.blend();
        let old_r = self.radius_of(self.focus);
        let old_overview = self.focus == SUN && self.cam.dist > old_r * 12.0;
        // Yıldızlar ve galaksi ölçeğinde uzaklık değişmez
        let far = self.cam.dist > self.extent(old_blend) * 20.0 || !matches!(objects::obj(self.focus), Obj::Body(_));
        self.scene = Scene::compute(self.jd, blend);
        if (blend - old_blend).abs() > 0.0 && !far {
            let k = if old_overview { self.extent(blend) / self.extent(old_blend) } else { self.radius_of(self.focus) / old_r };
            self.cam.dist *= k;
            if let Some(f) = &mut self.fly {
                f.from_dist *= k;
                f.to_dist *= k;
            }
        }

        // Kamera: odak cismini izle; uçuş sürüyorsa ara konum
        let focus_pos = self.scene.bodies[self.focus].pos;
        if let Some(f) = &mut self.fly {
            f.t = (f.t + dt / f.secs).min(1.0);
            let e = smoothstep(0.0, 1.0, f.t);
            let dist = (f.from_dist.ln() + (f.to_dist.ln() - f.from_dist.ln()) * e).exp();
            // Büyük ölçek değişiminde konum, uzaklık küçülürken ya da büyürken
            // geç değişsin (önce uzaklaş, sonra kay)
            let te = if f.to_dist < f.from_dist { smoothstep(0.0, 0.7, f.t) } else { smoothstep(0.3, 1.0, f.t) };
            let te = if (f.to_dist / f.from_dist).ln().abs() > 6.0 { te } else { e };
            let to = {
                let t = smoothstep(6_000.0 * LY, 70_000.0 * LY, dist);
                focus_pos.lerp(self.scene.bodies[objects::galaxy()].pos, t)
            };
            self.cam.target = f.from_target.lerp(to, te);
            self.cam.dist = dist;
            if let Some((yaw, pitch)) = f.to_angles {
                self.cam.yaw = f.from_angles.0 + (yaw - f.from_angles.0) * e;
                self.cam.pitch = f.from_angles.1 + (pitch - f.from_angles.1) * e;
            }
            if f.t >= 1.0 {
                self.fly = None;
            }
        } else {
            self.cam.target = self.aim(focus_pos, self.cam.dist);
        }
        // Parmak kalkınca süzülerek dönme
        if self.touches.is_empty() && self.spin.0.abs() + self.spin.1.abs() > 1e-5 {
            self.cam.yaw += self.spin.0 * dt;
            self.cam.pitch = (self.cam.pitch + self.spin.1 * dt).clamp(-1.5, 1.5);
            let decay = (-dt * 3.5).exp();
            self.spin = (self.spin.0 * decay, self.spin.1 * decay);
        }
        if self.fly.is_none() {
            self.cam.dist = self.cam.dist.clamp(self.min_dist(), self.max_dist());
        }
    }

    /// Uydusu olan gezegene yaklaşırken ana uydunun da ekranda (gezegenin
    /// arkasında ya da bilgi kartının altında kalmadan) görüneceği bakış:
    /// (uzaklık, yatay açı, yükseklik açısı). Uygun bakış yoksa `None`.
    fn view_with_moon(&self, b: usize, base: f64) -> Option<(f64, f64, f64)> {
        let d = &BODIES[b];
        if !matches!(d.kind, Kind::Planet | Kind::Dwarf) {
            return None;
        }
        let m = *crate::bodies::moons_of(b).first()?;
        let p = self.scene.bodies[b].pos;
        let mp = self.scene.bodies[m].pos;
        let (r, rm) = (self.radius_of(b), self.radius_of(m));
        // Uydu çok uzaktaysa gezegen ekranda nokta kadar kalır: zorlamayalım
        if (mp - p).len() > r * 12.0 {
            return None;
        }
        let sun = (self.scene.bodies[SUN].pos - p).norm();
        let half_h = (self.cam.fov * 0.5).tan();
        // Ekranın bilgi kartı ve sol düğmeler dışında kalan bölgesi (16:9 için)
        let (x_min, x_max, y_max) = (-0.55 * half_h / 0.466, 0.12 * half_h / 0.466, 0.7 * half_h);
        let mut best: Option<(f64, (f64, f64, f64))> = None;
        for k in [1.0, 1.3, 1.7, 2.2] {
            let dist = base * k;
            for pitch in [0.12, 0.25, 0.4] {
                for step in 0..72 {
                    let yaw = step as f64 / 72.0 * std::f64::consts::TAU;
                    let (sp, cp) = f64::sin_cos(pitch);
                    let (sy, cy) = f64::sin_cos(yaw);
                    let dir = v3(cp * cy, cp * sy, sp);
                    let eye = p + dir * dist;
                    let fwd = -dir;
                    let right = fwd.cross(V3::Z).norm();
                    let up = right.cross(fwd);
                    let rel = mp - eye;
                    let z = rel.dot(fwd);
                    if z <= rm * 2.0 {
                        continue;
                    }
                    let (tx, ty) = (rel.dot(right) / z, rel.dot(up) / z);
                    if tx < x_min || tx > x_max || ty.abs() > y_max {
                        continue;
                    }
                    if tx.hypot(ty) < (r / dist + rm / z) * 1.3 {
                        continue;
                    }
                    // Aydınlık yüz biraz yandan görünsün; yakın bakış yeğlenir
                    let light = dir.dot(sun).clamp(-1.0, 1.0).acos();
                    let score = -(light - SIDE_ANGLE).abs() - (k - 1.0) * 0.6;
                    if best.is_none_or(|(s, _)| score > s) {
                        best = Some((score, (dist, yaw, pitch)));
                    }
                }
            }
        }
        best.map(|(_, v)| v)
    }

    /// Sarmal görünüm ayarları: iz, kamera uzaklığının 0,3 katı uzunlukta (ekranın alt yarısına sığar).
    pub fn helix_opt(&self) -> Option<crate::render::Helix> {
        if !self.helix {
            return None;
        }
        let speed = crate::scene::helix_speed(self.blend());
        let span = (self.cam.dist * 0.3 / speed).clamp(1.0, 400.0 * 365.25);
        Some(crate::render::Helix { dir: crate::scene::sun_galactic_velocity().norm(), speed, span })
    }

    pub fn fly_to(&mut self, i: usize, dist: Option<f64>) {
        let to = dist.unwrap_or_else(|| self.view_dist(i));
        let moon_view = match (dist, objects::obj(i)) {
            (None, Obj::Body(b)) => self.view_with_moon(b, to),
            _ => None,
        };
        let to = moon_view.map_or(to, |v| v.0);
        // Gezegen ve uydularda aydınlık yüzü (biraz yandan, evre görünsün diye) göster
        let light = match objects::obj(i) {
            Obj::Body(b) if b != SUN => Some(SUN),
            Obj::Exo(k, _) => Some(objects::star(k)),
            _ => None,
        };
        let galaxy_view = (i == objects::galaxy()).then(|| galaxy_angles());
        let to_angles = galaxy_view.or(moon_view.map(|v| (v.1, v.2))).or_else(|| light.map(|l| {
            let s = self.scene.bodies[l].pos - self.scene.bodies[i].pos;
            let want = s.y.atan2(s.x) + SIDE_ANGLE;
            let mut d = (want - self.cam.yaw).rem_euclid(std::f64::consts::TAU);
            if d > std::f64::consts::PI {
                d -= std::f64::consts::TAU;
            }
            (self.cam.yaw + d, self.cam.pitch.clamp(0.12, 0.45))
        }));
        // Galaksi açıları da en kısa yoldan
        let to_angles = to_angles.map(|(y, p)| {
            let mut d = (y - self.cam.yaw).rem_euclid(std::f64::consts::TAU);
            if d > std::f64::consts::PI {
                d -= std::f64::consts::TAU;
            }
            (self.cam.yaw + d, p)
        });
        let ratio = (to / self.cam.dist).ln().abs();
        self.fly = Some(Fly {
            secs: (FLY_SECS + ratio * 0.09).min(4.5),
            from_target: self.cam.target,
            from_dist: self.cam.dist,
            to_dist: to,
            from_angles: (self.cam.yaw, self.cam.pitch),
            to_angles,
            t: 0.0,
        });
        self.focus = i;
        self.spin = (0.0, 0.0);
        self.dirty = true;
    }

    /// İç yapısı gösterilecek cisim: iç yapı açık ve seçili cismin katman
    /// bilgisi varsa.
    pub fn cutaway(&self) -> Option<usize> {
        let i = self.selected?;
        match objects::obj(i) {
            Obj::Body(b) if self.structure && crate::structure::of(b).is_some() => Some(i),
            _ => None,
        }
    }

    /// Kesik görünüm için yaklaş: cisim ekranın yaklaşık üçte birini kaplasın,
    /// biraz yukarıdan bakılsın (kesik dilimin tabanı görünsün).
    fn structure_view(&mut self, i: usize) {
        let d = self.radius_of(i) * 4.2;
        self.fly_to(i, Some(d));
        // Cismin ekvatorundan ~28° yukarıdan bakılsın: eğik eksenli cisimlerde
        // (Dünya, Uranüs) de dilimin tabanı görünür. Aydınlık yüze yakın yön yeğlenir.
        let pole = self.scene.bodies[i].frame.z;
        let base_yaw = self.fly.as_ref().and_then(|f| f.to_angles).map_or(self.cam.yaw, |a| a.0);
        let want = 0.47f64.sin();
        let mut best = (f64::INFINITY, base_yaw, 0.42);
        for ys in -36..=36 {
            let yaw = base_yaw + ys as f64 * std::f64::consts::PI / 36.0;
            for ps in -26..=26 {
                let pitch = ps as f64 * 0.05;
                let (sp, cp) = pitch.sin_cos();
                let dir = v3(cp * yaw.cos(), cp * yaw.sin(), sp);
                let cost = (dir.dot(pole).abs() - want).abs() * 4.0 + (ys as f64 / 36.0).abs() + pitch.abs() * 0.2;
                if cost < best.0 {
                    best = (cost, yaw, pitch);
                }
            }
        }
        if let Some(f) = &mut self.fly {
            f.to_angles = Some((best.1, best.2));
        }
    }

    pub fn select(&mut self, i: usize) {
        self.selected = Some(i);
        if self.cutaway() == Some(i) {
            self.structure_view(i);
            return;
        }
        self.fly_to(i, None);
    }

    pub fn overview(&mut self) {
        let d = OVERVIEW_DIST * self.extent(self.blend()) / 46.0;
        self.selected = None;
        self.fly_to(SUN, Some(d));
        if let Some(f) = &mut self.fly {
            f.to_angles = Some((self.cam.yaw, 0.52));
        }
    }

    pub fn zoom(&mut self, k: f64) {
        if let Some(f) = self.fly.take() {
            self.cam.dist = f.to_dist;
            if let Some((y, p)) = f.to_angles {
                (self.cam.yaw, self.cam.pitch) = (y, p);
            }
        }
        self.cam.dist = (self.cam.dist * k).clamp(self.min_dist(), self.max_dist());
        self.dirty = true;
    }

    pub fn act(&mut self, a: Action) {
        self.dirty = true;
        // Hakkında kartı açıkken arkadaki düğme ve kısayollar çalışmaz.
        if self.about && !matches!(a, Action::About | Action::Exit) {
            return;
        }
        match a {
            Action::Focus(i) => self.select(i),
            Action::PlayPause => self.playing = !self.playing,
            Action::Slower => {
                self.speed = self.speed.saturating_sub(1);
                self.playing = true;
            }
            Action::Faster => {
                self.speed = (self.speed + 1).min(SPEEDS.len() - 1);
                self.playing = true;
            }
            Action::Now => {
                self.jd = now_jd();
                self.speed = REALTIME;
                self.playing = true;
            }
            Action::Orbits => self.show_orbits = !self.show_orbits,
            Action::Helix => {
                self.helix = !self.helix;
                // Sarmal hareketli görünsün: iz yaklaşık 6 saniyede bir kez akacak hızda oynat
                if self.helix {
                    if let Some(h) = self.helix_opt() {
                        let want = h.span / 6.0;
                        self.speed = (REALTIME + 1..SPEEDS.len())
                            .min_by(|&a, &b| (SPEEDS[a].0 / want).ln().abs().total_cmp(&(SPEEDS[b].0 / want).ln().abs()))
                            .unwrap_or(REALTIME + 2);
                        self.playing = true;
                    }
                }
                // Genel görünümde harekete yandan bak: sarmal ekranda yukarı doğru uzansın
                if self.helix && self.selected.is_none() && self.focus == SUN {
                    let dir = crate::scene::sun_galactic_velocity().norm();
                    let pitch: f64 = 0.2;
                    let rho = dir.x.hypot(dir.y);
                    let yaw = dir.y.atan2(dir.x) + (-pitch.tan() * dir.z / rho).clamp(-1.0, 1.0).acos();
                    let d = self.cam.dist;
                    self.fly_to(SUN, Some(d));
                    if let Some(f) = &mut self.fly {
                        f.to_angles = Some((yaw, pitch));
                    }
                }
            }
            Action::Labels => self.show_labels = !self.show_labels,
            Action::Scale => self.real_scale = !self.real_scale,
            Action::Overview => self.overview(),
            Action::Scope(0) => self.overview(),
            Action::Scope(1) => {
                self.selected = None;
                self.fly_to(SUN, Some(SCOPE_NEAR_STARS));
                if let Some(f) = &mut self.fly {
                    f.to_angles = Some((self.cam.yaw, 0.5));
                }
            }
            Action::Scope(_) => self.select(objects::galaxy()),
            Action::CloseInfo => {
                self.selected = None;
                self.structure = false;
            }
            Action::Structure => {
                self.structure = !self.structure;
                if let Some(i) = self.cutaway() {
                    self.structure_view(i);
                }
            }
            Action::ZoomIn => self.zoom(1.0 / 1.6),
            Action::ZoomOut => self.zoom(1.6),
            Action::About => self.about = !self.about,
            Action::Exit => self.quit = true,
        }
    }

    fn button_at(&self, x: f64, y: f64) -> Option<Action> {
        self.buttons.iter().rev().find(|b| !b.panel && b.contains(x, y)).map(|b| b.action)
    }

    /// Paneller (bilgi kartı, alt çubuk) üzerine düşen dokunma kamerayı oynatmaz.
    fn over_panel(&self, x: f64, y: f64) -> bool {
        self.buttons.iter().any(|b| b.panel && b.contains(x, y))
    }

    pub fn pointer_down(&mut self, id: u64, x: f64, y: f64) {
        self.dirty = true;
        if self.touches.is_empty() {
            if let Some(a) = self.button_at(x, y) {
                self.pressed = Some((id, a));
                return;
            }
            if self.over_panel(x, y) {
                return;
            }
        }
        if self.pressed.is_some() {
            return;
        }
        self.touches.insert(id, Touch { x, y });
        self.spin = (0.0, 0.0);
        match self.touches.len() {
            1 => self.tap = Some((id, x, y, Instant::now())),
            2 => {
                self.tap = None;
                if let Some(f) = self.fly.take() {
                    self.cam.dist = f.to_dist;
                    if let Some((y, p)) = f.to_angles {
                        (self.cam.yaw, self.cam.pitch) = (y, p);
                    }
                }
                self.pinch = Some((self.separation(), self.cam.dist));
            }
            _ => self.tap = None,
        }
        self.last_move = Instant::now();
    }

    fn separation(&self) -> f64 {
        let v: Vec<&Touch> = self.touches.values().take(2).collect();
        if v.len() < 2 {
            return 1.0;
        }
        ((v[0].x - v[1].x).powi(2) + (v[0].y - v[1].y).powi(2)).sqrt().max(1.0)
    }

    pub fn pointer_move(&mut self, id: u64, x: f64, y: f64) {
        let Some(old) = self.touches.get(&id).copied() else { return };
        self.dirty = true;
        self.touches.insert(id, Touch { x, y });
        if let Some((tid, tx, ty, _)) = self.tap {
            if tid == id && ((x - tx).powi(2) + (y - ty).powi(2)).sqrt() > TAP_SLOP * self.ui {
                self.tap = None;
            }
        }
        let now = Instant::now();
        let dt = (now - self.last_move).as_secs_f64().max(1e-3);
        self.last_move = now;
        if self.touches.len() == 1 {
            if self.tap.is_some() {
                return; // küçük titreşimlerde dönme
            }
            let k = 0.0055 / self.ui;
            let (dyaw, dpitch) = (-(x - old.x) * k, (y - old.y) * k);
            self.cam.yaw += dyaw;
            self.cam.pitch = (self.cam.pitch + dpitch).clamp(-1.5, 1.5);
            // Süzülme hızı: son hareketlerin yumuşatılmış ortalaması
            self.spin = (self.spin.0 * 0.5 + dyaw / dt * 0.5, self.spin.1 * 0.5 + dpitch / dt * 0.5);
        } else if let Some((sep0, dist0)) = self.pinch {
            let sep = self.separation();
            self.cam.dist = (dist0 * sep0 / sep).clamp(self.min_dist(), self.max_dist());
        }
    }

    pub fn pointer_up(&mut self, id: u64, x: f64, y: f64) {
        self.dirty = true;
        if let Some((pid, a)) = self.pressed {
            if pid == id {
                self.pressed = None;
                if self.button_at(x, y) == Some(a) {
                    self.act(a);
                }
            }
            return;
        }
        if self.touches.remove(&id).is_none() {
            return;
        }
        if self.touches.len() < 2 {
            self.pinch = None;
        }
        // Parmak durunca süzülme yok
        if self.last_move.elapsed().as_secs_f64() > 0.08 {
            self.spin = (0.0, 0.0);
        }
        if let Some((tid, _, _, t0)) = self.tap.take() {
            if tid == id && t0.elapsed().as_secs_f64() < 0.5 && self.touches.is_empty() {
                self.spin = (0.0, 0.0);
                self.tap_at(x, y);
            }
        }
    }

    pub fn pointer_cancel(&mut self, id: u64) {
        self.touches.remove(&id);
        if self.pressed.is_some_and(|p| p.0 == id) {
            self.pressed = None;
        }
        self.tap = None;
        self.pinch = None;
    }

    /// Dokunulan yerdeki gök cismi (en yakın, önde olan tercih edilir).
    pub fn pick(&self, x: f64, y: f64) -> Option<usize> {
        let tol = 30.0 * self.ui;
        let mut best: Option<(f64, f64, usize)> = None;
        for o in &self.on_screen {
            let d = ((o.x - x).powi(2) + (o.y - y).powi(2)).sqrt();
            let reach = o.r.max(tol);
            if d > reach {
                continue;
            }
            // Diskin içi kesin isabet; dışında uzaklığa göre
            let score = if d <= o.r { 0.0 } else { d - o.r };
            let better = match best {
                None => true,
                Some((s, depth, _)) => score < s - 1e-9 || (score <= s + 1e-9 && o.depth < depth),
            };
            if better {
                best = Some((score, o.depth, o.i));
            }
        }
        best.map(|b| b.2)
    }

    fn tap_at(&mut self, x: f64, y: f64) {
        let Some(i) = self.pick(x, y) else { return };
        let double = self.last_tap.is_some_and(|(j, t)| j == i && t.elapsed().as_secs_f64() < 0.45);
        if double && self.focus == i {
            // Çift dokunma: daha da yaklaş
            let d = (self.cam.dist * 0.45).max(self.min_dist() * 1.2);
            self.fly_to(i, Some(d));
            self.last_tap = None;
        } else {
            self.select(i);
            self.last_tap = Some((i, Instant::now()));
        }
    }

    /// Seçili cismin bilgi kartında gösterilecek canlı uzaklıklar.
    pub fn live_facts(&self, i: usize) -> Vec<(String, String)> {
        let mut v = Vec::new();
        let b = &BODIES[i];
        let st = &self.scene.bodies[i];
        if i != SUN && b.kind != Kind::Moon {
            v.push(("Güneş'e uzaklık (şu an)".to_string(), fmt_km(crate::scene::distance_km(st, &self.scene.bodies[SUN]))));
        }
        if b.kind == Kind::Moon {
            if let Some(p) = b.parent {
                v.push((format!("{} uzaklık (şu an)", crate::ui::to_dative(BODIES[p].name)), fmt_km(crate::scene::distance_km(st, &self.scene.bodies[p]))));
            }
        }
        if i != crate::bodies::EARTH && i != SUN && b.parent != Some(crate::bodies::EARTH) {
            v.push(("Dünya'ya uzaklık (şu an)".to_string(), fmt_km(crate::scene::distance_km(st, &self.scene.bodies[crate::bodies::EARTH]))));
        }
        v
    }
}

/// Galaksiyi kuzey kutbunun yanından, hafif eğik gösteren kamera açıları.
fn galaxy_angles() -> (f64, f64) {
    let g = crate::galaxy::frame();
    let d = (g.n * 0.82 + g.gx * 0.45 + g.gy * 0.2).norm();
    (d.y.atan2(d.x), d.z.asin().clamp(-1.45, 1.45))
}

/// Türkçe sayı biçimi: binlik ayıracı nokta, ondalık virgül.
pub fn fmt_thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (k, ch) in s.chars().enumerate() {
        if k > 0 && (s.len() - k) % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    out
}

pub fn fmt_km(km: f64) -> String {
    if km >= 1e9 {
        format!("{} milyar km", format!("{:.2}", km / 1e9).replace('.', ","))
    } else if km >= 1e6 {
        format!("{} milyon km", format!("{:.1}", km / 1e6).replace('.', ","))
    } else {
        format!("{} km", fmt_thousands(km.round() as u64))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sayi_bicimi() {
        assert_eq!(fmt_thousands(1_392_700), "1.392.700");
        assert_eq!(fmt_km(384_400.0), "384.400 km");
        assert_eq!(fmt_km(149_600_000.0), "149,6 milyon km");
        assert_eq!(fmt_km(4_500_000_000.0), "4,50 milyar km");
    }

    #[test]
    fn olcek_gecisinde_odak_boyu_korunur() {
        let mut s = Sim::new(J2000);
        s.select(crate::bodies::EARTH);
        for _ in 0..200 {
            s.update(1.0 / 60.0);
        }
        let ratio0 = s.cam.dist / s.scene.bodies[crate::bodies::EARTH].radius;
        s.act(Action::Scale);
        for _ in 0..200 {
            s.update(1.0 / 60.0);
        }
        let ratio1 = s.cam.dist / s.scene.bodies[crate::bodies::EARTH].radius;
        assert!((ratio0 - ratio1).abs() / ratio0 < 0.02, "{ratio0} {ratio1}");
        assert!(s.blend() > 0.999);
    }
}
