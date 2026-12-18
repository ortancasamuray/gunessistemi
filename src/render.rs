//! 3B çizim (CPU): arka plan (Samanyolu + yıldızlar), yörüngeler, Güneş
//! ışıması ve ışın izlemeyle küreler.
//!
//! Küreler ekrandaki sınır kutularında piksel piksel çizilir: her pikselin ışını
//! küreyle kesiştirilir, kesişim noktasının cisim üzerindeki enlem/boylamından
//! doku okunur, Güneş yönüne göre aydınlatılır. Satırlar rayon ile paralel
//! işlenir. Geometri f64'tür: gerçek ölçekte Dünya'nın yarıçapı sahnenin
//! milyonda biri kadardır.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use rayon::prelude::*;
use tiny_skia::{BlendMode, GradientStop, Paint, PathBuilder, Pixmap, Point, RadialGradient, SpreadMode, Transform};

use crate::astro::eq_to_ecl;
use crate::bodies::{Kind, Look, BODIES, SUN};
use crate::structure::Style;
use crate::galaxy;
use crate::gfx::{self, Align, Fonts};
use crate::math::{smoothstep, v3, V3};
use crate::objects::{self, Obj};
use crate::stars::LY;
use crate::noise::fbm;
use crate::scene::{Scene, View};
use crate::texture::{self, RingTable, Texture, RING_IN, RING_OUT};

/// Bir dokunun küçültülmüş kopyaları (uzaktaki küreler kıpırdamasın diye).
pub struct Mips {
    pub levels: Vec<Texture>,
    pub average: u32,
}

impl Mips {
    pub fn new(t: Texture) -> Mips {
        let average = t.average();
        let mut levels = vec![t];
        while levels.last().is_some_and(|t| t.w > 64) {
            let s = levels.last().unwrap();
            let (w, h) = (s.w / 2, s.h / 2);
            let mut px = vec![0u32; w * h];
            for j in 0..h {
                for i in 0..w {
                    let mut acc = [0u32; 3];
                    for (dj, di) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                        let c = s.px[(j * 2 + dj) * s.w + i * 2 + di];
                        acc[0] += (c >> 16) & 255;
                        acc[1] += (c >> 8) & 255;
                        acc[2] += c & 255;
                    }
                    px[j * w + i] = ((acc[0] / 4) << 16) | ((acc[1] / 4) << 8) | (acc[2] / 4);
                }
            }
            levels.push(Texture { w, h, px });
        }
        Mips { levels, average }
    }

    /// Ekranda `r_px` yarıçaplı küre için yeterli en küçük düzey.
    pub fn pick(&self, r_px: f64) -> &Texture {
        let need = (r_px * std::f64::consts::TAU * 1.2) as usize;
        let mut best = &self.levels[0];
        for l in &self.levels {
            if l.w >= need {
                best = l;
            }
        }
        best
    }
}

/// Arka planda üretilen dokular.
pub struct Assets {
    pub looks: Mutex<HashMap<Look, Arc<Mips>>>,
    pub clouds: Mutex<Option<Arc<Mips>>>,
    pub ring: RingTable,
    pub milky: Texture,
    pub stars: Vec<Star>,
    /// Yukarıdan galaksi haritası (en son üretilir)
    pub galaxy: Mutex<Option<Arc<Texture>>>,
}

/// Üretilecek doku sayısı (yükleniyor göstergesi için)
pub const ASSET_COUNT: usize = LOOK_ORDER.len() + 1;

pub struct Star {
    dir: V3,
    rgb: [f32; 3],
    bright: f32,
}

/// Dokuları öncelik sırasıyla üretir (önce yakın planda görülenler).
pub const LOOK_ORDER: [Look; 24] = [
    Look::Sun,
    Look::Earth,
    Look::Moon,
    Look::Jupiter,
    Look::Saturn,
    Look::Mars,
    Look::Venus,
    Look::Mercury,
    Look::Uranus,
    Look::Neptune,
    Look::Pluto,
    Look::Io,
    Look::Europa,
    Look::Ganymede,
    Look::Callisto,
    Look::Titan,
    Look::Enceladus,
    Look::IcyGrey,
    Look::Triton,
    Look::Charon,
    Look::Potato,
    Look::ExoGas,
    Look::ExoLava,
    Look::ExoIce,
];

impl Assets {
    pub fn new() -> Assets {
        Assets {
            looks: Mutex::new(HashMap::new()),
            clouds: Mutex::new(None),
            ring: texture::ring_table(),
            milky: crate::nasa::load("gokyuzu.jpg").unwrap_or_else(milky_way),
            stars: stars(),
            galaxy: Mutex::new(None),
        }
    }

    /// Tüm dokuları üretir (arka plan iş parçacığında çağrılır).
    pub fn generate_all(&self) {
        for look in LOOK_ORDER {
            let m = Arc::new(Mips::new(texture::make(look)));
            self.looks.lock().unwrap().insert(look, m);
            if look == Look::Earth {
                *self.clouds.lock().unwrap() = Some(Arc::new(Mips::new(texture::clouds())));
            }
        }
        *self.galaxy.lock().unwrap() = Some(Arc::new(crate::nasa::load("galaksi.jpg").unwrap_or_else(galaxy::make_texture)));
    }

    pub fn ready_count(&self) -> usize {
        self.looks.lock().unwrap().len() + self.galaxy.lock().unwrap().is_some() as usize
    }

    fn get(&self, look: Look) -> Option<Arc<Mips>> {
        self.looks.lock().unwrap().get(&look).cloned()
    }
}


/// Samanyolu parlaklık haritası (ekliptik boylam × enlem, 512 × 256).
fn milky_way() -> Texture {
    let pole = eq_to_ecl(192.859_48, 27.128_25);
    let center = eq_to_ecl(266.405, -28.936);
    let (w, h) = (512, 256);
    let mut px = vec![0u32; w * h];
    px.par_chunks_mut(w).enumerate().for_each(|(j, row)| {
        let lat = std::f64::consts::FRAC_PI_2 - (j as f64 + 0.5) / h as f64 * std::f64::consts::PI;
        for (i, o) in row.iter_mut().enumerate() {
            let lon = (i as f64 + 0.5) / w as f64 * std::f64::consts::TAU - std::f64::consts::PI;
            let d = V3::from_lonlat(lon, lat);
            let b = d.dot(pole).asin();
            let toward = d.dot(center).clamp(-1.0, 1.0).acos();
            let band = (-(b / 0.2).powi(2)).exp();
            let core = 1.0 + 1.8 * (-(toward / 0.6).powi(2)).exp();
            let cloud = fbm(d * 5.0, 5, 3);
            let dust = crate::math::smoothstep(0.55, 0.75, fbm(d * 9.0, 4, 8)) * (-(b / 0.06).powi(2)).exp();
            let v = (band * core * (0.35 + 0.9 * cloud) * (1.0 - 0.35 * dust)).clamp(0.0, 2.5);
            let k = v * 24.0;
            *o = texture::pack([k * 0.92, k * 0.95, k * 1.12]);
        }
    });
    Texture { w, h, px }
}

/// Yale Parlak Yıldız Kataloğu (NASA HEASARC): çıplak gözle görülebilen
/// 9.096 yıldız, gerçek yerlerinde, parlaklıkları ve renkleriyle.
static BSC: &[u8] = include_bytes!("../assets/dokular/yildizlar.bin");

fn stars() -> Vec<Star> {
    let mut out = Vec::with_capacity(BSC.len() / 16);
    for c in BSC.chunks_exact(16) {
        let f = |k: usize| f32::from_le_bytes([c[k], c[k + 1], c[k + 2], c[k + 3]]) as f64;
        let (ra, dec, mag, bv) = (f(0), f(4), f(8), f(12));
        // Kadir: 5 kadir fark 100 kat parlaklık; algı yaklaşık karekök
        let bright = (10f64.powf(-0.4 * (mag - 0.6)).powf(0.5)).clamp(0.05, 1.8) as f32;
        // B−V renginden sıcaklık (Ballesteros 2012), beyaza doğru yumuşatılmış
        let bv = bv.clamp(-0.4, 2.0);
        let t = 4600.0 * (1.0 / (0.92 * bv + 1.7) + 1.0 / (0.92 * bv + 0.62));
        let c = crate::stars::temp_rgb(t);
        let rgb = [c[0] * 0.55 + 115.0, c[1] * 0.55 + 115.0, c[2] * 0.55 + 115.0];
        out.push(Star { dir: eq_to_ecl(ra, dec), rgb, bright });
    }
    out
}

/// Rastgele (sabit tohumlu) yıldız alanı; Samanyolu düzleminde daha sık.
#[allow(dead_code)]
fn random_stars() -> Vec<Star> {
    let pole = eq_to_ecl(192.859_48, 27.128_25);
    let mut s: u64 = 0x5EED_1234_ABCD;
    let mut rnd = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut out = Vec::new();
    while out.len() < 7000 {
        let z = rnd() * 2.0 - 1.0;
        let t = rnd() * std::f64::consts::TAU;
        let r = (1.0 - z * z).sqrt();
        let dir = v3(r * t.cos(), r * t.sin(), z);
        let b = dir.dot(pole).abs();
        if rnd() > 0.45 + 0.55 * (-(b / 0.25).powi(2)).exp() + 0.25 {
            continue;
        }
        let m = rnd();
        let bright = (0.12 + 0.88 * m.powi(6)) as f32;
        let temp = rnd();
        let rgb = if temp < 0.15 {
            [170.0, 195.0, 255.0]
        } else if temp < 0.6 {
            [235.0, 240.0, 255.0]
        } else if temp < 0.85 {
            [255.0, 240.0, 210.0]
        } else {
            [255.0, 205.0, 160.0]
        };
        out.push(Star { dir, rgb, bright });
    }
    out
}

/// Arka plan önbelleği: kamera yönü değişmedikçe yeniden çizilmez.
#[derive(Default)]
pub struct Background {
    key: Option<([f64; 9], u32, u32, u64, u32)>,
    data: Vec<u8>,
}

impl Background {
    fn draw(&mut self, pm: &mut Pixmap, view: &View, assets: &Assets, sky: f32) {
        let (w, h) = (pm.width(), pm.height());
        let sky = (sky * 64.0).round() / 64.0;
        let key = (
            [view.fwd.x, view.fwd.y, view.fwd.z, view.right.x, view.right.y, view.right.z, view.up.x, view.up.y, view.up.z],
            w,
            h,
            view.focal.to_bits(),
            sky.to_bits(),
        );
        if self.key != Some(key) {
            self.key = Some(key);
            self.data.resize((w * h * 4) as usize, 0);
            render_background(&mut self.data, w as usize, h as usize, view, assets, sky);
        }
        pm.data_mut().copy_from_slice(&self.data);
    }
}

#[inline]
fn fast_atan2(y: f64, x: f64) -> f64 {
    // En çok ~0,0001 rad hata
    let ax = x.abs();
    let ay = y.abs();
    let mx = ax.max(ay);
    if mx == 0.0 {
        return 0.0;
    }
    let a = ax.min(ay) / mx;
    let s = a * a;
    let mut r = ((-0.046_496_474_9 * s + 0.159_314_22) * s - 0.327_622_764) * s * a + a;
    if ay > ax {
        r = std::f64::consts::FRAC_PI_2 - r;
    }
    if x < 0.0 {
        r = std::f64::consts::PI - r;
    }
    if y < 0.0 {
        -r
    } else {
        r
    }
}

fn render_background(data: &mut [u8], w: usize, h: usize, view: &View, assets: &Assets, sky: f32) {
    let (fwd, right, up, focal) = (view.fwd, view.right, view.up, view.focal);
    let milky = &assets.milky;
    // Samanyolu yumuşak bir görüntü: 4 pikselde bir hesapla, arasını doğrusal doldur
    const G: usize = 4;
    let (gw, gh) = (w / G + 2, h / G + 2);
    let mut grid = vec![[0f32; 3]; gw * gh];
    grid.par_chunks_mut(gw).enumerate().for_each(|(gy, grow)| {
        let sy = (h as f64 * 0.5 - (gy * G) as f64) / focal;
        for (gx, g) in grow.iter_mut().enumerate() {
            let sx = ((gx * G) as f64 - w as f64 * 0.5) / focal;
            let d = (fwd + right * sx + up * sy).norm();
            let lon = fast_atan2(d.y, d.x);
            let lat = fast_atan2(d.z, (d.x * d.x + d.y * d.y).sqrt());
            let c = milky.sample((lon / std::f64::consts::TAU + 0.5) as f32, (0.5 - lat / std::f64::consts::PI) as f32);
            *g = [c[0] * sky, c[1] * sky, c[2] * sky];
        }
    });
    data.par_chunks_mut(w * 4).enumerate().for_each(|(y, row)| {
        let (gy, ty) = (y / G, (y % G) as f32 / G as f32);
        for x in 0..w {
            let (gx, tx) = (x / G, (x % G) as f32 / G as f32);
            let at = |i: usize, j: usize| grid[j * gw + i];
            let (a, b, c, d) = (at(gx, gy), at(gx + 1, gy), at(gx, gy + 1), at(gx + 1, gy + 1));
            let o = x * 4;
            for (k, ch) in [2usize, 1, 0].into_iter().enumerate() {
                let top = a[ch] + (b[ch] - a[ch]) * tx;
                let bot = c[ch] + (d[ch] - c[ch]) * tx;
                let v = top + (bot - top) * ty;
                row[o + k] = (v + if ch == 2 { 3.0 } else { 2.0 }) as u8;
            }
            row[o + 3] = 255;
        }
    });
    // Yıldızlar
    let scale = (h as f64 / 1080.0).max(0.6);
    for s in &assets.stars {
        let z = s.dir.dot(fwd);
        if z <= 0.0 {
            continue;
        }
        let x = w as f64 * 0.5 + s.dir.dot(right) / z * focal;
        let y = h as f64 * 0.5 - s.dir.dot(up) / z * focal;
        if x < 0.0 || y < 0.0 || x >= w as f64 - 1.0 || y >= h as f64 - 1.0 {
            continue;
        }
        let b = s.bright * sky;
        if b < 0.01 {
            continue;
        }
        let (xi, yi) = (x as usize, y as usize);
        let (fx, fy) = ((x - xi as f64) as f32, (y - yi as f64) as f32);
        // İki doğrusal dağıtım: alt piksel konumu; parlaklar biraz büyük
        let spread = if b > 0.6 && scale > 0.9 { 1.4 } else { 1.0 };
        // En parlak yıldızlar küçük bir ışıma halkasıyla
        if b > 1.0 {
            let r = ((b - 1.0) * 2.4 * scale as f32).max(1.0);
            let ri = r.ceil() as isize + 1;
            for dy in -ri..=ri {
                for dx in -ri..=ri {
                    let d = ((dx * dx + dy * dy) as f32).sqrt() / r;
                    if d >= 1.0 {
                        continue;
                    }
                    let (px, py) = (xi as isize + dx, yi as isize + dy);
                    if px >= 0 && py >= 0 && (px as usize) < w && (py as usize) < h {
                        gfx::blend_px(data, py as usize * w + px as usize, s.rgb, (1.0 - d).powi(2) * 0.55 * sky);
                    }
                }
            }
        }
        let b = b.min(1.0);
        for (dx, dy, k) in [(0, 0, (1.0 - fx) * (1.0 - fy)), (1, 0, fx * (1.0 - fy)), (0, 1, (1.0 - fx) * fy), (1, 1, fx * fy)] {
            let i = (yi + dy) * w + xi + dx;
            gfx::blend_px(data, i, s.rgb, (b * k * spread).min(1.0));
        }
    }
}

/// Ekrandaki bir gök cismi (seçme ve ad yazısı için).
#[derive(Clone, Copy, Debug)]
pub struct OnScreen {
    pub i: usize,
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub depth: f64,
    /// Küre olarak çizildi (arkasındakileri örter)
    pub solid: bool,
}

#[derive(Clone, Copy)]
pub struct Options {
    pub orbits: bool,
    pub labels: bool,
    pub selected: Option<usize>,
    pub focus: usize,
    /// Arayüz ölçeği (1920 × 1080'e göre)
    pub ui: f32,
    /// Dünya bulutlarının kayması (doku genişliği oranı)
    pub cloud_drift: f32,
    /// Adların yazılabileceği alanın alt sınırı (alt çubuğun üstü, piksel)
    pub label_bottom: f32,
    /// Bilgi kartı açıksa adların yazılamayacağı sağ bölgenin başlangıcı
    pub label_right: f32,
    /// Sol denetimlerin (yakınlaştırma, ölçek) bittiği yer
    pub label_left: f32,
    /// Küreleri yarım çözünürlükte çiz (yavaş makinede hareket sırasında)
    pub coarse: bool,
    /// Kameranın hedefe uzaklığı (sahne birimi)
    pub cam_dist: f64,
    /// Sarmal görünüm açıksa Güneş'in galaksideki hareketi
    pub helix: Option<Helix>,
    /// İç yapısı (kesik dilimle) gösterilen cisim
    pub cutaway: Option<usize>,
    /// Canlı dokular için geçen süre (saniye)
    pub anim: f64,
}

/// Sarmal görünüm ayarları.
#[derive(Clone, Copy, Debug)]
pub struct Helix {
    /// Güneş'in galaksideki hareket yönü (birim vektör)
    pub dir: V3,
    /// Sahne birimi/gün
    pub speed: f64,
    /// Gösterilen geçmiş (gün)
    pub span: f64,
}

pub struct Renderer {
    bg: Background,
}

impl Renderer {
    pub fn new() -> Renderer {
        Renderer { bg: Background::default() }
    }

    /// Sahneyi çizer; ekrandaki (seçilebilir) nesneleri döndürür.
    pub fn draw(&mut self, pm: &mut Pixmap, scene: &Scene, view: &View, assets: &Assets, fonts: &mut Fonts, opt: &Options) -> Vec<OnScreen> {
        // Güneş'ten çok uzaklaşınca gökyüzü (içeriden görülen Samanyolu) söner,
        // galaksi dışarıdan görünür
        let far = view.eye.len();
        let sky = 1.0 - smoothstep(2_000.0 * LY, 25_000.0 * LY, far);
        self.bg.draw(pm, view, assets, sky as f32);
        let gal = galaxy::frame();
        let gal_alpha = smoothstep(2_500.0 * LY, 35_000.0 * LY, far) as f32;
        if gal_alpha > 0.01 {
            if let Some(t) = assets.galaxy.lock().unwrap().clone() {
                let (w, h) = (pm.width() as usize, pm.height() as usize);
                galaxy::draw(pm.data_mut(), w, h, view, &gal, &t, gal_alpha, opt.coarse);
            }
        }

        let gi = objects::galaxy();
        let mut on: Vec<OnScreen> = Vec::new();
        for i in 0..objects::total() {
            if i == gi {
                continue;
            }
            let st = &scene.bodies[i];
            if let Some((x, y, depth)) = view.project(st.pos) {
                let r = view.pixel_radius(st.pos, st.radius);
                on.push(OnScreen { i, x, y, r, depth, solid: false });
            }
        }
        // Bağlı olduğu nesneden ekrandaki ayrılması (piksel, arayüz ölçeğinde):
        // uydular gezegene, gezegenler Güneş'e, yıldızlar Güneş'e yaklaşınca gizlenir
        let sep = |i: usize| -> f64 {
            let Some(p) = objects::group_parent(i) else { return f64::INFINITY };
            if opt.selected == Some(i) || opt.focus == i {
                return f64::INFINITY;
            }
            let d = (scene.bodies[p].pos - view.eye).len().max(1e-12);
            (scene.bodies[i].pos - scene.bodies[p].pos).len() / d * view.focal / opt.ui as f64
        };
        let visible = |o: &OnScreen| match objects::obj(o.i) {
            Obj::Body(b) if b == SUN => true,
            Obj::Body(b) if BODIES[b].kind == Kind::Moon => sep(o.i) > 14.0 || o.r > 2.0,
            Obj::Body(_) => sep(o.i) > 4.0 || o.r > 2.0,
            Obj::Star(_) => sep(o.i) > 6.0 && (opt.cam_dist < 6_000.0 * LY || opt.selected == Some(o.i)),
            Obj::Exo(..) => sep(o.i) > 14.0 || o.r > 2.0,
            Obj::Galaxy => false,
        };
        let target = view.eye + view.fwd * opt.cam_dist;

        if let Some(h) = opt.helix {
            // Uydu izleri yalnız odaktaki gezegenin (ya da uydunun) çevresinde
            let near = |b: usize| {
                let p = BODIES[b].parent;
                p == Some(opt.focus) || b == opt.focus || p.is_some() && p == BODIES[opt.focus].parent
            };
            draw_helix(pm, scene, view, opt, fonts, &h, &|i| match objects::obj(i) {
                Obj::Body(b) if BODIES[b].kind == Kind::Moon => near(b) && sep(i) > 45.0,
                Obj::Body(_) => sep(i) > 3.0,
                _ => false,
            });
        }
        if opt.orbits && opt.helix.is_none() {
            self.draw_orbits(pm, scene, view, opt, &|i| match objects::obj(i) {
                Obj::Body(b) if BODIES[b].kind == Kind::Moon => sep(i) > 45.0,
                Obj::Exo(..) => sep(i) > 45.0,
                _ => sep(i) > 3.0,
            });
        }
        if opt.orbits {
            draw_distance_rings(pm, scene, view, opt, fonts, &on, &|i| sep(i) > 6.0);
        }
        // Yakından görülen yıldızların ışıması
        for o in on.iter().filter(|o| objects::is_star_like(o.i) && o.r >= 2.0) {
            sun_glow(pm, o.x as f32, o.y as f32, o.r as f32, opt.ui, objects::appear(o.i).star_rgb);
        }
        // Nesneler: arkadan öne
        let mut order: Vec<OnScreen> = on.iter().copied().filter(|o| visible(o)).collect();
        order.sort_by(|a, b| b.depth.total_cmp(&a.depth));
        // Güneş Sistemi içindeyken yıldızlar gökyüzünde küçük görünür
        let sprite_k = if opt.cam_dist < 0.4 * LY { 0.6 } else { 1.0 };
        for o in order.iter_mut() {
            if objects::is_star_like(o.i) && o.r < 2.0 {
                // Kameradan çok uzaktakiler gökyüzündeki küçük yıldızlar gibi
                let far_k = if (scene.bodies[o.i].pos - view.eye).len() > opt.cam_dist * 200.0 { 0.5 } else { 1.0 };
                let sun_k = if o.i == SUN && opt.cam_dist > 0.4 * LY { 1.3 } else { 1.0 };
                let size = ((4.0 + 1.6 * objects::luminosity(o.i).log10()).clamp(2.5, 13.0) * sprite_k * far_k * sun_k) as f32 * opt.ui;
                let c = objects::appear(o.i).star_rgb.unwrap_or([255.0, 232.0, 190.0]);
                star_sprite(pm, o.x as f32, o.y as f32, size, c);
                o.r = o.r.max(size as f64);
                continue;
            }
            if o.r < 1.1 {
                let c = match objects::obj(o.i) {
                    Obj::Body(b) => assets.get(BODIES[b].look).map(|m| m.average).unwrap_or(BODIES[b].color),
                    _ => objects::color(o.i),
                };
                gfx::fill_circle(pm, o.x as f32, o.y as f32, (1.6 * opt.ui).max(1.2), c, 0.9);
                continue;
            }
            draw_sphere(pm, view, scene, o, assets, opt);
            o.solid = true;
        }
        if let Some(ci) = opt.cutaway {
            if let Some(o) = order.iter().find(|o| o.i == ci && o.solid) {
                draw_cutaway_labels(pm, fonts, scene, view, opt, o);
            }
        }
        // Galaksi ölçeğinde Güneş'in yeri halkayla belirtilir
        if opt.cam_dist > 1_500.0 * LY {
            if let Some(o) = order.iter().find(|o| o.i == SUN) {
                gfx::stroke_circle(pm, o.x as f32, o.y as f32, 11.0 * opt.ui, 0xffd75e, 0.95, 2.2 * opt.ui);
            }
        }
        // Samanyolu merkezi: galaksi görünürken seçilebilir
        if gal_alpha > 0.5 {
            if let Some((x, y, depth)) = view.project(scene.bodies[gi].pos) {
                order.push(OnScreen { i: gi, x, y, r: 26.0 * opt.ui as f64, depth, solid: false });
            }
        }
        if opt.labels {
            // Daha yakın bir kürenin arkasında kalan nesnenin adı yazılmaz
            let hidden = |o: &OnScreen| order.iter().any(|f| f.solid && f.i != o.i && f.depth < o.depth && (f.x - o.x).hypot(f.y - o.y) < f.r);
            let named: Vec<OnScreen> = order
                .iter()
                .copied()
                .filter(|o| {
                    let ok = match objects::obj(o.i) {
                        Obj::Body(b) if b == SUN => true,
                        Obj::Body(b) if BODIES[b].kind == Kind::Moon => sep(o.i) > 34.0,
                        Obj::Body(_) => sep(o.i) > 20.0,
                        Obj::Star(_) => {
                            opt.selected == Some(o.i)
                                || opt.focus == o.i
                                || (sep(o.i) > 20.0 && opt.cam_dist > 0.4 * LY && (scene.bodies[o.i].pos - target).len() < opt.cam_dist * 2.5)
                        }
                        Obj::Exo(..) => sep(o.i) > 34.0,
                        Obj::Galaxy => true,
                    };
                    ok && !hidden(o)
                })
                .collect();
            draw_labels(pm, fonts, &named, opt);
            // Kol adları yalnız galaksiye yukarıdan/aşağıdan bakarken (yandan üst üste biner)
            let face = view.fwd.dot(gal.n).abs() as f32;
            if gal_alpha > 0.5 && face > 0.45 {
                let sun_at = order.iter().find(|o| o.i == SUN).map(|o| (o.x, o.y));
                for (name, p) in galaxy::arm_labels(&gal) {
                    if let Some((x, y, _)) = view.project(p) {
                        let px = 19.0 * opt.ui;
                        // "Güneş (buradasınız)" yazısının üstüne binmesin
                        let near_sun = sun_at.is_some_and(|(sx, sy)| (x - sx).abs() < 330.0 * opt.ui as f64 && (y - sy).abs() < 40.0 * opt.ui as f64);
                        if near_sun {
                            continue;
                        }
                        if y < opt.label_bottom as f64 - px as f64 && (x as f32) < opt.label_right {
                            fonts.draw_shadow(pm, name, x as f32, y as f32, px, 0xb8c8e8, 0.8 * gal_alpha * smoothstep(0.45, 0.65, face as f64) as f32, Align::Center, false);
                        }
                    }
                }
            }
        }
        order
    }

    fn draw_orbits(&self, pm: &mut Pixmap, scene: &Scene, view: &View, opt: &Options, show: &dyn Fn(usize) -> bool) {
        let ui = opt.ui;
        for i in 0..objects::total() {
            let (pts, color, secondary) = match objects::obj(i) {
                Obj::Body(b) => {
                    let d = &BODIES[b];
                    let pts = match d.kind {
                        Kind::Planet | Kind::Dwarf if show(i) => scene.planet_orbit(b, 360),
                        Kind::Moon if show(i) => scene.moon_orbit(b, 160),
                        _ => None,
                    };
                    (pts, d.orbit_color, d.kind == Kind::Moon)
                }
                Obj::Exo(..) if show(i) => (scene.exo_orbit(i, 160), 0x9fb4d8, false),
                _ => (None, 0, false),
            };
            let Some(pts) = pts else { continue };
            let sel = opt.selected == Some(i);
            let (alpha, width) = if sel { (0.85, 2.2 * ui) } else if secondary { (0.3, 1.1 * ui) } else { (0.42, 1.4 * ui) };
            let segs = project_polyline(view, &pts, true);
            gfx::stroke_polyline(pm, &segs, color, alpha, width.max(1.0));
        }
    }
}

/// Sarmal görünüm: Güneş galakside ilerlerken gezegenlerin (ve yakından
/// bakılan uyduların) geride bıraktığı sarmal izler. İzin ucu silikleşir.
fn draw_helix(pm: &mut Pixmap, scene: &Scene, view: &View, opt: &Options, fonts: &mut Fonts, h: &Helix, show: &dyn Fn(usize) -> bool) {
    let ui = opt.ui;
    const PARTS: usize = 10;
    let fade = |pts: &[V3], color: u32, alpha: f32, width: f32, pm: &mut Pixmap| {
        let n = pts.len();
        if n < 2 {
            return;
        }
        for k in 0..PARTS {
            let (a, b) = (k * (n - 1) / PARTS, ((k + 1) * (n - 1) / PARTS + 1).min(n));
            if b - a < 2 {
                continue;
            }
            let t = k as f32 / PARTS as f32;
            let segs = project_polyline(view, &pts[a..b], false);
            gfx::stroke_polyline(pm, &segs, color, alpha * (1.0 - t * 0.85), width);
        }
    };
    // Uzay tozu: galaksiye göre duran noktalar Güneş'in yanından geriye akar,
    // ilerleme gözle görülür. Güneş çevresinde kenarı 2,4·uzaklık olan bir
    // küpün içinde, hareket yönünde kayan konumları küp boyunca sarılır.
    {
        let sun = scene.bodies[SUN].pos;
        let side = opt.cam_dist * 2.4;
        let shift = h.speed * (scene.jd - crate::astro::J2000);
        let up = if h.dir.z.abs() < 0.9 { V3::Z } else { v3(1.0, 0.0, 0.0) };
        let e1 = h.dir.cross(up).norm();
        let e2 = h.dir.cross(e1);
        let hash = |k: u32, m: u32| {
            let mut x = k.wrapping_mul(0x9E37_79B9) ^ m.wrapping_mul(0x85EB_CA6B);
            x ^= x >> 15;
            x = x.wrapping_mul(0x2C1B_3C6D);
            x ^= x >> 12;
            (x & 0xFFFF) as f64 / 65_535.0
        };
        let r = (1.6 * ui).max(1.0);
        for k in 0..260u32 {
            let a = (hash(k, 1) - 0.5) * side;
            let b = (hash(k, 2) - 0.5) * side;
            let c = ((hash(k, 3) * side - shift).rem_euclid(side)) - side * 0.5;
            let p = sun + e1 * a + e2 * b + h.dir * c;
            let Some((x, y, _)) = view.project(p) else { continue };
            // Küpün kenarlarında belirip kaybolsun
            let edge = 1.0 - (c.abs() / (side * 0.5)).powi(4);
            gfx::fill_circle(pm, x as f32, y as f32, r, 0xc8d4f0, (0.45 * edge) as f32);
        }
    }
    // Güneş'in izi: düz çizgi
    let sun = scene.bodies[SUN].pos;
    let tail = sun - h.dir * (h.speed * h.span);
    fade(&[sun, sun.lerp(tail, 0.5), tail], 0xffd27a, 0.75, (2.4 * ui).max(1.0), pm);
    for b in 0..BODIES.len() {
        let kind = BODIES[b].kind;
        if !matches!(kind, Kind::Planet | Kind::Dwarf | Kind::Moon) || !show(b) {
            continue;
        }
        let max_turns = if kind == Kind::Moon { 40.0 } else { 125.0 };
        let Some(pts) = scene.helix_trail(b, h.span, h.speed, h.dir, max_turns) else { continue };
        let sel = opt.selected == Some(b);
        let (alpha, width) = if sel { (0.95, 2.4 * ui) } else if kind == Kind::Moon { (0.8, 1.5 * ui) } else { (0.7, 1.7 * ui) };
        fade(&pts, BODIES[b].orbit_color, alpha, width.max(1.0), pm);
    }
    // Hareket yönü oku
    let len = opt.cam_dist * 0.22;
    let head = sun + h.dir * (len + scene.bodies[SUN].radius);
    let base = sun + h.dir * scene.bodies[SUN].radius;
    if let (Some(p0), Some(p1)) = (view.project(base), view.project(head)) {
        let (dx, dy) = ((p1.0 - p0.0) as f32, (p1.1 - p0.1) as f32);
        let l = (dx * dx + dy * dy).sqrt();
        if l > 20.0 * ui {
            let (ux, uy) = (dx / l, dy / l);
            let (hx, hy) = (p1.0 as f32, p1.1 as f32);
            let w = (2.4 * ui).max(1.0);
            gfx::stroke_polyline(pm, &[vec![(p0.0 as f32, p0.1 as f32), (hx, hy)]], 0xffd27a, 0.9, w);
            let a = 14.0 * ui;
            gfx::stroke_polyline(
                pm,
                &[vec![(hx - ux * a - uy * a * 0.6, hy - uy * a + ux * a * 0.6), (hx, hy), (hx - ux * a + uy * a * 0.6, hy - uy * a - ux * a * 0.6)]],
                0xffd27a,
                0.9,
                w,
            );
            let px = 17.0 * ui;
            let label = "Kuğu yönüne ≈ 245 km/s";
            let tw = fonts.measure(label, px, true);
            let (cx, cy) = (hx + ux * (18.0 * ui + tw * 0.5), hy + uy * (18.0 * ui + px * 0.6) - px * 0.5);
            fonts.draw_shadow(pm, label, cx, cy, px, 0xffe2b0, 0.9, Align::Center, true);
        }
    }
}

/// Yakın yıldızlar ölçeğinde Güneş merkezli uzaklık halkaları (ekliptik
/// düzleminde) ve yıldızlardan bu düzleme inen çizgiler: derinliği algılatır.
fn draw_distance_rings(pm: &mut Pixmap, scene: &Scene, view: &View, opt: &Options, fonts: &mut Fonts, on: &[OnScreen], show_star: &dyn Fn(usize) -> bool) {
    let a = (smoothstep(0.15 * LY, 0.8 * LY, opt.cam_dist) * (1.0 - smoothstep(900.0 * LY, 3_000.0 * LY, opt.cam_dist))) as f32;
    if a < 0.02 {
        return;
    }
    let sun = scene.bodies[SUN].pos;
    let toward = {
        let d = view.eye - sun;
        let d = v3(d.x, d.y, 0.0);
        if d.len() < 1e-9 { v3(1.0, 0.0, 0.0) } else { d.norm() }
    };
    for r_ly in [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0] {
        let r = r_ly * LY;
        if r < opt.cam_dist * 0.05 || r > opt.cam_dist * 1.4 {
            continue;
        }
        let pts: Vec<V3> = (0..=120)
            .map(|k| {
                let t = k as f64 / 120.0 * std::f64::consts::TAU;
                sun + v3(t.cos(), t.sin(), 0.0) * r
            })
            .collect();
        let segs = project_polyline(view, &pts, true);
        gfx::stroke_polyline(pm, &segs, 0x7a9ad8, 0.3 * a, (1.2 * opt.ui).max(1.0));
        if let Some((x, y, _)) = view.project(sun + toward * r) {
            let px = 16.0 * opt.ui;
            if y + (px as f64) < opt.label_bottom as f64 && (x as f32) < opt.label_right {
                fonts.draw_shadow(pm, &objects::fmt_ly(r_ly), x as f32, y as f32 + 4.0 * opt.ui, px, 0x9fb8e8, 0.85 * a, Align::Center, false);
            }
        }
    }
    // Yıldızlardan ekliptik düzlemine inen çizgiler
    for o in on.iter().filter(|o| matches!(objects::obj(o.i), Obj::Star(_)) && show_star(o.i)) {
        let p = scene.bodies[o.i].pos;
        let foot = v3(p.x, p.y, sun.z);
        let segs = project_polyline(view, &[p, foot], false);
        gfx::stroke_polyline(pm, &segs, objects::color(o.i), 0.28 * a, (1.0 * opt.ui).max(1.0));
    }
}

/// 3B çoklu çizgiyi yakın düzlemde kırparak ekrana izdüşürür.
fn project_polyline(view: &View, pts: &[V3], closed: bool) -> Vec<Vec<(f32, f32)>> {
    let near = 1e-7;
    let cam: Vec<V3> = pts.iter().map(|p| view.to_cam(*p)).collect();
    let proj = |c: V3| ((view.w * 0.5 + c.x / c.z * view.focal) as f32, (view.h * 0.5 - c.y / c.z * view.focal) as f32);
    let mut segs: Vec<Vec<(f32, f32)>> = Vec::new();
    let mut cur: Vec<(f32, f32)> = Vec::new();
    let n = cam.len();
    let count = if closed { n } else { n - 1 };
    let lim = 1e5f32;
    for k in 0..count {
        let (a, b) = (cam[k], cam[(k + 1) % n]);
        if a.z <= near && b.z <= near {
            if cur.len() > 1 {
                segs.push(std::mem::take(&mut cur));
            }
            cur.clear();
            continue;
        }
        let (a2, b2) = if a.z <= near {
            let t = (near - a.z) / (b.z - a.z);
            (a.lerp(b, t), b)
        } else if b.z <= near {
            let t = (near - a.z) / (b.z - a.z);
            (a, a.lerp(b, t))
        } else {
            (a, b)
        };
        let (pa, pb) = (proj(a2), proj(b2));
        let ok = |p: (f32, f32)| p.0.abs() < lim && p.1.abs() < lim;
        if !ok(pa) || !ok(pb) {
            if cur.len() > 1 {
                segs.push(std::mem::take(&mut cur));
            }
            cur.clear();
            continue;
        }
        if cur.is_empty() {
            cur.push(pa);
        } else if a.z <= near {
            if cur.len() > 1 {
                segs.push(std::mem::take(&mut cur));
            }
            cur = vec![pa];
        }
        cur.push(pb);
        if b.z <= near {
            segs.push(std::mem::take(&mut cur));
        }
    }
    if cur.len() > 1 {
        segs.push(cur);
    }
    segs
}

fn sun_glow(pm: &mut Pixmap, x: f32, y: f32, r: f32, ui: f32, star: Option<[f32; 3]>) {
    let rad = (r * 5.5).max(40.0 * ui).min(4000.0);
    let (c0, c1, c2) = match star {
        None => (0xfff1c0, 0xffd27a, 0xff9a3c),
        Some(c) => {
            let q = |k: f32, m: f32| ((((c[0] * k + 255.0 * m).min(255.0)) as u32) << 16) | ((((c[1] * k + 255.0 * m).min(255.0)) as u32) << 8) | ((c[2] * k + 255.0 * m).min(255.0)) as u32;
            (q(0.6, 0.4), q(1.0, 0.0), q(0.85, 0.0))
        }
    };
    let stops = vec![
        GradientStop::new(0.0, gfx::col(c0, 0.9)),
        GradientStop::new((r / rad).clamp(0.01, 0.9), gfx::col(c1, 0.55)),
        GradientStop::new(((r / rad) * 1.8).clamp(0.02, 0.95), gfx::col(c2, 0.18)),
        GradientStop::new(1.0, gfx::col(c2, 0.0)),
    ];
    let Some(shader) = RadialGradient::new(Point::from_xy(x, y), Point::from_xy(x, y), rad, stops, SpreadMode::Pad, Transform::identity()) else {
        return;
    };
    let paint = Paint { shader, anti_alias: true, blend_mode: BlendMode::Screen, ..Paint::default() };
    if let Some(p) = PathBuilder::from_circle(x, y, rad) {
        pm.fill_path(&p, &paint, tiny_skia::FillRule::Winding, Transform::identity(), None);
    }
}

/// Uzaktaki yıldız: parlak çekirdek ve renkli ışıma.
fn star_sprite(pm: &mut Pixmap, x: f32, y: f32, size: f32, c: [f32; 3]) {
    let rad = size * 2.6;
    let core = ((c[0] * 0.35 + 166.0) as u32) << 16 | ((c[1] * 0.35 + 166.0) as u32) << 8 | (c[2] * 0.35 + 166.0) as u32;
    let col = (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32;
    let stops = vec![
        GradientStop::new(0.0, gfx::col(core, 1.0)),
        GradientStop::new(0.18, gfx::col(core, 0.95)),
        GradientStop::new(0.38, gfx::col(col, 0.45)),
        GradientStop::new(1.0, gfx::col(col, 0.0)),
    ];
    let Some(shader) = RadialGradient::new(Point::from_xy(x, y), Point::from_xy(x, y), rad, stops, SpreadMode::Pad, Transform::identity()) else {
        return;
    };
    let paint = Paint { shader, anti_alias: true, blend_mode: BlendMode::Screen, ..Paint::default() };
    if let Some(p) = PathBuilder::from_circle(x, y, rad) {
        pm.fill_path(&p, &paint, tiny_skia::FillRule::Winding, Transform::identity(), None);
    }
}

fn draw_labels(pm: &mut Pixmap, fonts: &mut Fonts, order: &[OnScreen], opt: &Options) {
    let ui = opt.ui;
    let (w, h) = (pm.width() as f32, pm.height() as f32);
    // Öncelik: seçili, Güneş/gezegenler, uydular; büyük görünen önce
    let mut list: Vec<&OnScreen> = order.iter().collect();
    list.sort_by(|a, b| {
        let pri = |o: &OnScreen| {
            if opt.selected == Some(o.i) || o.i == SUN {
                0
            } else if objects::secondary(o.i) {
                2
            } else {
                1
            }
        };
        pri(a).cmp(&pri(b)).then(b.r.total_cmp(&a.r))
    });
    let mut taken: Vec<(f32, f32, f32, f32)> = Vec::new();
    for o in list {
        let name = if o.i == SUN && opt.cam_dist > 1_500.0 * LY { "Güneş (buradasınız)" } else { objects::name(o.i) };
        let moon = objects::secondary(o.i);
        let star = matches!(objects::obj(o.i), Obj::Star(_) | Obj::Galaxy);
        let px = if moon { 19.0 } else if star { 21.0 } else { 23.0 } * ui;
        let tw = fonts.measure(name, px, true);
        if o.r as f32 > h * 0.3 {
            continue; // ekranı dolduran cismin adı yazılmaz
        }
        // Küçük cisimlerde adın sağında (olmazsa solunda, altında), büyüklerde altında
        let big = o.r as f32 > 40.0 * ui;
        let rr = (o.r as f32).max(3.0);
        let below = (o.x as f32 - tw / 2.0, o.y as f32 + rr + 8.0 * ui);
        let spots = if big {
            vec![below]
        } else {
            vec![(o.x as f32 + rr + 9.0 * ui, o.y as f32 - px * 0.55), (o.x as f32 - rr - 9.0 * ui - tw, o.y as f32 - px * 0.55), below]
        };
        let fits = |x: f32, y: f32| {
            let rect = (x - 4.0, y - 2.0, tw + 8.0, px + 4.0);
            let inside = rect.0 >= opt.label_left && rect.1 >= 0.0 && rect.0 + rect.2 <= w.min(opt.label_right) && rect.1 + rect.3 <= opt.label_bottom.min(h);
            let free = !taken.iter().any(|t| rect.0 < t.0 + t.2 && t.0 < rect.0 + rect.2 && rect.1 < t.1 + t.3 && t.1 < rect.1 + rect.3);
            (inside, free, rect)
        };
        let sel_now = opt.selected == Some(o.i);
        let Some((x, y, rect)) = spots.iter().find_map(|&(x, y)| {
            let (inside, free, rect) = fits(x, y);
            (inside && (free || sel_now)).then_some((x, y, rect))
        }) else {
            continue;
        };
        taken.push(rect);
        let sel = opt.selected == Some(o.i);
        let c = if sel { 0xffd75e } else if moon { 0xc8d2e0 } else if star { 0xffeed8 } else { 0xf0f4fa };
        fonts.draw_shadow(pm, name, x, y, px, c, if moon { 0.85 } else { 0.95 }, Align::Left, !moon || sel);
    }
}

#[inline]
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Kesik görünümün dünya eksenleri: `a` kutup (kameranın bulunduğu yarıya
/// doğru), `b` kameraya doğru yatay yön, `c = a × b`. Kesilen bölge
/// `p·a > 0` ve `b` çevresinde ±45° dilimdir.
struct Cut;

type CutAxes = (V3, V3, V3);

impl Cut {
    fn axes(scene: &Scene, view: &View, i: usize) -> CutAxes {
        let st = &scene.bodies[i];
        let v = (view.eye - st.pos).norm();
        let pole = st.frame.z;
        let a = if pole.dot(v) >= 0.0 { pole } else { -pole };
        let b = v - a * a.dot(v);
        let b = if b.len() < 1e-6 { st.frame.x } else { b.norm() };
        (a, b, a.cross(b))
    }

    #[allow(clippy::new_ret_no_self)]
    fn new(scene: &Scene, view: &View, i: usize) -> Option<(CutAxes, Vec<f64>, Vec<[f32; 3]>, Vec<Style>)> {
        let Obj::Body(b) = objects::obj(i) else { return None };
        let s = crate::structure::of(b)?;
        let styles = s.layers.iter().map(|l| crate::structure::style(BODIES[b].name, l.name)).collect();
        let cols = s
            .layers
            .iter()
            .map(|l| {
                let c = texture::rgb(l.color);
                [c[0] as f32, c[1] as f32, c[2] as f32]
            })
            .collect();
        Some((Cut::axes(scene, view, i), crate::structure::shown_radii(s), cols, styles))
    }
}

/// Kesik görünüm, kamera eksenlerinde.
struct CutCam {
    a: [f64; 3],
    n1: [f64; 3],
    n2: [f64; 3],
    radii: Vec<f64>,
    cols: Vec<[f32; 3]>,
    styles: Vec<Style>,
    /// Cismin kendi eksenleri (kamera ekseninde): doku cisimle birlikte döner
    frame: [[f64; 3]; 3],
    t: f64,
}

impl CutCam {
    /// Küreye `p` noktasında giren ışın kesilen dilimin içindeyse `Some`:
    /// dilimin bir yüzüne çarparsa katman rengi ve uzaklığı, dilimden çıkıp
    /// kürenin arkasından geçerse `None` (arka plan görünür).
    #[allow(clippy::too_many_arguments)]
    fn hit(&self, p: [f64; 3], d: [f64; 3], c: [f64; 3], a: f64, bb: f64, disc: f64, r: f64, fp: f64) -> Option<Option<([f32; 3], f64)>> {
        let planes = [self.a, self.n1, self.n2];
        if planes.iter().any(|n| dot3(p, *n) <= 0.0) {
            return None;
        }
        // Dilimden çıkış: ışının yarı uzaydan ayrıldığı ilk düzlem
        let (mut te, mut face) = (f64::INFINITY, 0);
        for (k, n) in planes.iter().enumerate() {
            let dn = dot3(d, *n);
            if dn < 0.0 {
                let tn = dot3(c, *n) / dn;
                if tn < te {
                    te = tn;
                    face = k;
                }
            }
        }
        let t1 = (bb + disc.sqrt()) / a;
        if te >= t1 {
            return Some(None);
        }
        let q = [d[0] * te - c[0], d[1] * te - c[1], d[2] * te - c[2]];
        let rf = dot3(q, q).sqrt() / r;
        let k = self.radii.iter().position(|&x| rf <= x).unwrap_or(self.radii.len() - 1);
        let inner = if k == 0 { 0.0 } else { self.radii[k - 1] };
        let frac = ((rf - inner) / (self.radii[k] - inner).max(1e-9)).clamp(0.0, 1.0) as f32;
        let px = fp * (te / (bb / a).max(1e-300)).max(0.2);
        // Cisme bağlı yerel konum (birim küre içinde)
        let f = &self.frame;
        let lp = v3(dot3(q, f[0]) / r, dot3(q, f[1]) / r, dot3(q, f[2]) / r);
        let next = self.cols.get(k + 1).copied().unwrap_or(self.cols[k]);
        let (col, glow) = layer_color(self.styles[k], self.cols[k], next, lp, rf, frac as f64, self.t);
        // Yüz aydınlatması (düzlemlere göre) ve dilimin iç köşelerinde gölge
        let mut light = [1.0f32, 0.9, 0.8][face];
        let planes = [self.a, self.n1, self.n2];
        let mut corner = f64::INFINITY;
        for (j, n) in planes.iter().enumerate() {
            if j != face {
                corner = corner.min(dot3(q, *n).abs() / dot3(*n, *n).sqrt() / r);
            }
        }
        light *= 0.72 + 0.28 * smoothstep(0.0, 0.12, corner) as f32;
        let light = light + (1.0 - light) * glow;
        // Katman sınırları: ince, yumuşak koyu çizgi
        let edge = |x: f64| ((rf - x).abs() * r / px).min(1.6) as f32 / 1.6;
        let mut line = 1.0f32;
        if k > 0 {
            line = line.min(0.6 + 0.4 * edge(inner));
        }
        if k + 1 < self.radii.len() {
            line = line.min(0.6 + 0.4 * edge(self.radii[k]));
        }
        let shade = light * line;
        Some(Some(([(col[0] * shade).min(255.0), (col[1] * shade).min(255.0), (col[2] * shade).min(255.0)], te)))
    }
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn mul3(a: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

/// Kesik yüzde bir katmanın canlı rengi: `p` cisme bağlı konum (|p| = rf),
/// `frac` katman içinde içten dışa 0–1, `t` saniye. Dönüş: (renk, ışıma
/// 0–1: kendi ışığıyla parlayan sıcak katmanlarda yüz gölgesi azalır).
///
/// Akışlar gürültü uzayını zamanla kaydırarak yapılır: `dir·A + X·(rf·B −
/// t·S)` biçimindeki örnekleme, desenlerin zamanla dışa doğru yükselmesini
/// sağlar (taşınım, manto akımları).
fn layer_color(style: Style, base: [f32; 3], outer: [f32; 3], p: V3, rf: f64, frac: f64, t: f64) -> ([f32; 3], f32) {
    use crate::noise::{fbm, ridged, value};
    let dir = if rf > 1e-6 { p * (1.0 / rf) } else { v3(0.0, 0.0, 1.0) };
    let rise = |ang: f64, rad: f64, speed: f64, oct: u32, seed: u32| fbm(dir * ang + v3(rf * rad - t * speed, 0.0, 0.0), oct, seed) as f32;
    let swirl = |freq: f64, speed: f64, seed: u32| {
        let w = fbm(p * (freq * 0.6) + v3(0.0, t * speed, 0.0), 2, seed);
        fbm(p * freq + v3(w * 2.5, -w * 1.8, t * speed * 0.7), 4, seed + 7) as f32
    };
    let white = [255.0f32, 250.0, 235.0];
    let hot = [255.0f32, 214.0, 120.0];
    match style {
        Style::SunCore => {
            let n = swirl(6.0, 0.25, 11);
            let c = mix3(base, white, (0.55 * (1.0 - frac) as f32 + 0.25 * n).min(1.0));
            (mul3(c, 1.05 + 0.25 * n), 1.0)
        }
        Style::Radiative => {
            // İçe doğru ısınan, ince ışınsal parıltılı katman
            let streak = fbm(dir * 26.0 + v3(rf * 1.5 - t * 0.05, 0.0, 0.0), 2, 21) as f32;
            let n = fbm(p * 7.0 + v3(0.0, 0.0, t * 0.08), 3, 23) as f32;
            let c = mix3(base, hot, (0.45 * (1.0 - frac) as f32).min(1.0));
            (mul3(c, 0.9 + 0.18 * n + 0.14 * streak), 0.95)
        }
        Style::Convective => {
            // Kaynayan hücreler: sıcak gaz parlak sütunlar hâlinde dışa yükselir,
            // soğuyan gaz hücre kenarlarında (biraz koyu) çöker
            let warp = fbm(p * 3.0 + v3(0.0, t * 0.05, 0.0), 2, 33);
            let n = fbm(dir * 7.0 + v3(rf * 6.0 - t * 0.3 + warp * 1.2, warp * 0.8, 0.0), 3, 31) as f32;
            let hotness = smoothstep(0.3, 0.75, n as f64) as f32;
            let c = mix3(mul3(mix3(base, [200.0, 70.0, 20.0], 0.3), 0.9), mix3(base, hot, 0.6), hotness);
            (mul3(c, 0.95 + 0.15 * (1.0 - frac as f32)), 0.95)
        }
        Style::Photosphere => {
            let g = 1.0 - (fbm(dir * 60.0 + v3(t * 0.4, 0.0, 0.0), 2, 41) as f32 * 2.0 - 1.0).abs();
            (mul3(mix3(base, white, 0.25), 0.85 + 0.3 * g), 0.9)
        }
        Style::SolidCore => {
            let crystal = value(p * 40.0, 51) as f32;
            let n = fbm(p * 9.0 + v3(0.0, 0.0, t * 0.03), 3, 53) as f32;
            let c = mix3(base, white, 0.35 + 0.3 * (1.0 - frac as f32));
            (mul3(c, 0.92 + 0.12 * crystal + 0.12 * n), 1.0)
        }
        Style::LiquidMetal => {
            // Dönen sıvı demir: girdaplı, parlak akıntı çizgileri
            let n = swirl(5.0, 0.18, 61);
            let flow = ridged(p * 4.0 + v3(t * 0.12, n as f64 * 1.5, 0.0), 2, 63) as f32;
            let c = mix3(mul3(base, 0.72), mix3(base, hot, 0.7), (0.55 * n + 0.6 * flow * flow).min(1.0));
            (mul3(c, 1.0 + 0.15 * (1.0 - frac as f32)), 0.85)
        }
        Style::Magma => {
            let n = swirl(7.0, 0.1, 71);
            let crust = smoothstep(0.55, 0.7, fbm(p * 14.0 + v3(t * 0.04, 0.0, 0.0), 3, 73)) as f32;
            let c = mix3(mix3(base, hot, 0.45 * n), mul3(base, 0.45), crust * 0.7);
            (c, 0.7)
        }
        Style::Mantle => {
            // Manto akımları: yavaşça yükselen sıcak sütunlar, araları daha soğuk
            let plume = rise(6.0, 3.5, 0.06, 4, 81);
            let up = smoothstep(0.52, 0.72, plume as f64) as f32;
            let grain = fbm(p * 30.0, 2, 83) as f32;
            let deep = (1.0 - frac as f32) * 0.25;
            let c = mix3(mul3(base, 0.78 + 0.2 * grain), mix3(base, hot, 0.4), (up * 0.6 + deep).min(1.0));
            (c, 0.35 + 0.3 * up)
        }
        Style::Crust => {
            let n = fbm(p * 55.0, 3, 91) as f32;
            let layers = (rf * 260.0 + fbm(p * 8.0, 2, 93) * 3.0).sin() as f32 * 0.5 + 0.5;
            (mul3(base, 0.68 + 0.38 * n + 0.08 * layers), 0.0)
        }
        Style::RockCore => {
            let n = fbm(p * 16.0, 4, 101) as f32;
            let c = mix3(base, hot, 0.35 * (1.0 - frac as f32));
            (mul3(c, 0.78 + 0.35 * n), 0.55)
        }
        Style::Fuzzy => {
            // Seyreltik çekirdek: kayaç–buz parçacıkları dıştaki hidrojene karışır
            let n = swirl(6.0, 0.05, 111);
            let blend = smoothstep(0.25, 1.0, frac + (n as f64 - 0.5) * 0.5) as f32;
            let c = mix3(mix3(base, hot, 0.25 * (1.0 - frac as f32)), outer, blend * 0.8);
            (mul3(c, 0.85 + 0.3 * n), 0.5)
        }
        Style::MetallicH => {
            // Elektrik ileten sıvı: koyu metalik zeminde yavaşça dönen, mavi
            // ışıltılı akıntılar (manyetik alanı üreten dinamo)
            let n = swirl(3.5, 0.1, 121);
            let flow = fbm(p * 4.5 + v3(n as f64 * 2.2, t * 0.12, -n as f64 * 1.4), 3, 123) as f32;
            let glow = smoothstep(0.5, 0.8, flow as f64) as f32;
            let c = mix3(mul3(base, 0.62 + 0.3 * n), [150.0, 190.0, 255.0], glow * 0.55);
            (mul3(c, 1.0 + 0.1 * (1.0 - frac as f32)), 0.35 + 0.35 * glow)
        }
        Style::Gas => {
            let n = swirl(3.5, 0.06, 131);
            let bands = ((p.z * 9.0 + n as f64 * 2.0).sin() * 0.5 + 0.5) as f32;
            (mul3(base, 0.8 + 0.15 * n + 0.12 * bands), 0.15)
        }
        Style::Clouds => {
            let n = fbm(v3(p.x * 3.0 + t * 0.08, p.y * 3.0, p.z * 22.0), 4, 141) as f32;
            let bands = ((p.z * 26.0 + n as f64 * 3.0).sin() * 0.5 + 0.5) as f32;
            (mul3(base, 0.78 + 0.2 * bands + 0.1 * n), 0.0)
        }
        Style::IceFluid => {
            let n = swirl(4.5, 0.08, 151);
            let streak = ridged(p * 6.0 + v3(t * 0.06, 0.0, n as f64), 2, 153) as f32;
            let c = mix3(mul3(base, 0.75 + 0.3 * n), [200.0, 245.0, 255.0], streak * streak * 0.35);
            (c, 0.25)
        }
        Style::Ice => {
            let crack = ridged(p * 12.0, 3, 161) as f32;
            let n = fbm(p * 30.0, 2, 163) as f32;
            (mul3(mix3(base, [150.0, 175.0, 210.0], smoothstep(0.8, 0.95, crack as f64) as f32 * 0.5), 0.85 + 0.2 * n), 0.0)
        }
        Style::Ocean => {
            let n = swirl(8.0, 0.1, 171);
            (mul3(base, 0.75 + 0.4 * n), 0.2)
        }
    }
}

/// İç yapı katmanlarının adları: kesik dilimin bir duvarından sola çekilen
/// çizgilerle.
fn draw_cutaway_labels(pm: &mut Pixmap, fonts: &mut Fonts, scene: &Scene, view: &View, opt: &Options, o: &OnScreen) {
    let Obj::Body(body) = objects::obj(o.i) else { return };
    let Some(s) = crate::structure::of(body) else { return };
    let radii = crate::structure::shown_radii(s);
    let st = &scene.bodies[o.i];
    let (a, b, c) = Cut::axes(scene, view, o.i);
    let (e1, e2) = ((b - c) * std::f64::consts::FRAC_1_SQRT_2, (b + c) * std::f64::consts::FRAC_1_SQRT_2);
    let elev = 0.6f64;
    let anchor = |e: V3, m: f64| st.pos + (e * elev.cos() + a * elev.sin()) * (m * st.radius);
    // Ekranda daha solda kalan duvar
    let left_x = |e: V3| view.project(anchor(e, 0.9)).map_or(f64::INFINITY, |p| p.0);
    let e = if left_x(e1) <= left_x(e2) { e1 } else { e2 };
    let ui = opt.ui;
    let px = 19.0 * ui;
    let mut items: Vec<(f32, f32, usize)> = Vec::new();
    for k in 0..radii.len() {
        let inner = if k == 0 { 0.0 } else { radii[k - 1] };
        let m = if k == 0 { radii[0] * 0.45 } else { (inner + radii[k]) * 0.5 };
        if let Some((x, y, _)) = view.project(anchor(e, m)) {
            items.push((x as f32, y as f32, k));
        }
    }
    if items.is_empty() {
        return;
    }
    let right = (o.x - o.r * 1.04) as f32 - 26.0 * ui;
    let widest = s.layers.iter().map(|l| fonts.measure(l.name, px, true)).fold(0.0f32, f32::max);
    let right = right.max(opt.label_left + widest + 10.0 * ui);
    // Yazılar dikeyde çakışmasın: içten dışa sırayla, en az 34 piksel aralık
    let gap = 34.0 * ui;
    let mut ys: Vec<f32> = items.iter().map(|it| it.1).collect();
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|&p, &q| ys[p].total_cmp(&ys[q]));
    for w in 1..order.len() {
        let (prev, cur) = (order[w - 1], order[w]);
        if ys[cur] < ys[prev] + gap {
            ys[cur] = ys[prev] + gap;
        }
    }
    for (n, &(x, y, k)) in items.iter().enumerate() {
        let ty = ys[n];
        let col = s.layers[k].color;
        gfx::stroke_polyline(pm, &[vec![(right + 8.0 * ui, ty), (right + 22.0 * ui, ty), (x, y)]], 0xffffff, 0.85, (1.6 * ui).max(1.0));
        gfx::fill_circle(pm, x, y, 4.5 * ui, 0xffffff, 0.95);
        gfx::fill_circle(pm, x, y, 2.8 * ui, col, 1.0);
        let tw = fonts.measure(s.layers[k].name, px, true);
        fonts.draw_shadow(pm, s.layers[k].name, right - tw, ty - px * 0.62, px, 0xffffff, 0.97, Align::Left, true);
    }
}

fn draw_sphere(pm: &mut Pixmap, view: &View, scene: &Scene, o: &OnScreen, assets: &Assets, opt: &Options) {
    let i = o.i;
    let ap = objects::appear(i);
    let st = &scene.bodies[i];
    let (w, h) = (pm.width() as usize, pm.height() as usize);
    let is_sun = ap.emissive;
    let star_rgb = ap.star_rgb;
    let tint = ap.tint;
    let tinted = tint != [1.0; 3];
    let rings = ap.rings;
    // Sınır kutusu (halkalı cisimde halkanın dış kenarına kadar)
    let ext = if rings { RING_OUT as f64 * 1.02 } else { 1.0 };
    // Perspektifte küre ekranın kenarına doğru elipsleşir: sınırları teğet
    // düzlemlerden kesin hesapla
    let c = view.to_cam(st.pos);
    let rb = st.radius * ext * 1.01;
    let (hw, hh) = (w as f64 * 0.5, h as f64 * 0.5);
    let focal = view.focal;
    let (x0, x1, y0, y1) = if c.z <= rb * 1.0001 {
        (0, w, 0, h)
    } else {
        let span = |p: f64| {
            let den = c.z * c.z - rb * rb;
            let q = rb * (p * p + den).sqrt();
            ((p * c.z - q) / den, (p * c.z + q) / den)
        };
        let (tx0, tx1) = span(c.x);
        let (ty0, ty1) = span(c.y);
        let clamp = |v: f64, m: usize| v.clamp(0.0, m as f64) as usize;
        (
            clamp((hw + focal * tx0).floor() - 1.0, w),
            clamp((hw + focal * tx1).ceil() + 1.0, w),
            clamp((hh - focal * ty1).floor() - 1.0, h),
            clamp((hh - focal * ty0).ceil() + 1.0, h),
        )
    };
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    // Kameraya göre değerler
    let c = [c.x, c.y, c.z];
    let cc = dot3(c, c);
    let r = st.radius;
    let r2 = r * r;
    let basis = |v: V3| [v.dot(view.right), v.dot(view.up), v.dot(view.fwd)];
    let fx = basis(st.frame.x);
    let fy = basis(st.frame.y);
    let fz = basis(st.frame.z);
    let l = basis((scene.bodies[ap.light].pos - st.pos).norm());

    let mips = assets.get(ap.look);
    let tex = mips.as_ref().map(|m| m.pick(o.r));
    let flat = texture::rgb(ap.color);
    let flat = [flat[0] as f32, flat[1] as f32, flat[2] as f32];
    let clouds_m = if ap.clouds { assets.clouds.lock().unwrap().clone() } else { None };
    let clouds = clouds_m.as_ref().map(|m| m.pick(o.r));
    let drift = opt.cloud_drift;
    let atmo = ap.atmosphere.map(|(c, k)| {
        let c = texture::rgb(c);
        ([c[0] as f32, c[1] as f32, c[2] as f32], k)
    });
    let gas = matches!(ap.look, Look::Jupiter | Look::Saturn | Look::Uranus | Look::Neptune | Look::Venus | Look::Titan);
    let ring = &assets.ring;
    let nr = fz; // halka düzleminin normali: Satürn'ün kutbu
    let l_nr = dot3(l, nr);

    // İç yapı: kameraya bakan sekizde bir dilim kesilir, katmanlar görünür
    let cut = (opt.cutaway == Some(i)).then(|| Cut::new(scene, view, i)).flatten().map(|(axes, radii, cols, styles)| {
        let (ca, cb, cc) = (basis(axes.0), basis(axes.1), basis(axes.2));
        CutCam {
            a: ca,
            n1: [cb[0] + cc[0], cb[1] + cc[1], cb[2] + cc[2]],
            n2: [cb[0] - cc[0], cb[1] - cc[1], cb[2] - cc[2]],
            radii,
            cols,
            styles,
            frame: [fx, fy, fz],
            t: opt.anim,
        }
    });

    let row_bytes = w * 4;
    let data = pm.data_mut();
    // Kaba kip: hareket sırasında 2 × 2 blokta bir örnek
    let step = if opt.coarse { 2 } else { 1 };
    let (x0, y0) = (x0 / step * step, y0 / step * step);
    let half = 0.5 * step as f64;
    data[y0 * row_bytes..y1 * row_bytes].par_chunks_mut(row_bytes * step).enumerate().for_each(|(ry, rows)| {
        let (row, below) = rows.split_at_mut(row_bytes.min(rows.len()));
        let y = y0 + ry * step;
        let sy = (hh - y as f64 - half) / focal;
        for x in (x0..x1).step_by(step) {
            let sx = (x as f64 + half - hw) / focal;
            let a = 1.0 + sx * sx + sy * sy;
            let bb = sx * c[0] + sy * c[1] + c[2];
            if bb <= 0.0 {
                continue;
            }
            let h2 = (cc - bb * bb / a).max(0.0);
            let hd = h2.sqrt();
            let fp = (bb / a.sqrt()) / focal * step as f64; // bir pikselin bu uzaklıktaki genişliği
            let cover = ((r - hd) / fp + 0.5).clamp(0.0, 1.0);
            let o4 = x * 4;
            let bg = [row[o4 + 2] as f32, row[o4 + 1] as f32, row[o4] as f32];

            let mut sphere: Option<([f32; 3], f64)> = None;
            if cover > 0.0 {
                let disc = (a * (r2 - h2)).max(0.0);
                let t = (bb - disc.sqrt()) / a;
                let p = [sx * t - c[0], sy * t - c[1], t - c[2]];
                let wedge = cut.as_ref().and_then(|cu| cu.hit(p, [sx, sy, 1.0], c, a, bb, disc, r, fp));
                if let Some(hit) = wedge {
                    sphere = hit;
                } else {
                    let inv = 1.0 / dot3(p, p).sqrt().max(1e-300);
                    let n = [p[0] * inv, p[1] * inv, p[2] * inv];
                    let lx = dot3(n, fx);
                    let ly = dot3(n, fy);
                    let lz = dot3(n, fz);
                    let lon = fast_atan2(ly, lx);
                    let lat = fast_atan2(lz, (lx * lx + ly * ly).sqrt());
                    let u = (lon / std::f64::consts::TAU + 0.5) as f32;
                    let v = (0.5 - lat / std::f64::consts::PI) as f32;
                    let mut col = match tex {
                        Some(t) => t.sample(u, v),
                        None => flat,
                    };
                    if let Some(sc) = star_rgb {
                        // Başka yıldız: Güneş dokusunun desenini yıldızın rengine boya
                        let lum = ((col[0] + col[1] + col[2]) / 600.0).min(1.3);
                        col = [sc[0] * lum, sc[1] * lum, sc[2] * lum];
                    } else if tinted {
                        col = [(col[0] * tint[0]).min(255.0), (col[1] * tint[1]).min(255.0), (col[2] * tint[2]).min(255.0)];
                    }
                    if let Some(cl) = clouds {
                        let ca = cl.sample(u + drift, v)[0] / 255.0 * 0.92;
                        col = [col[0] + (250.0 - col[0]) * ca, col[1] + (252.0 - col[1]) * ca, col[2] + (255.0 - col[2]) * ca];
                    }
                    let mu = (-(n[0] * sx + n[1] * sy + n[2]) / a.sqrt()).clamp(0.0, 1.0) as f32;
                    if is_sun {
                        let limb = 0.45 + 0.55 * mu.sqrt();
                        col = [(col[0] * limb * 1.08).min(255.0), (col[1] * limb * 1.05).min(255.0), (col[2] * limb).min(255.0)];
                    } else {
                        let lam = dot3(n, l);
                        let mut diffuse = if gas { ((lam + 0.06) / 1.06).clamp(0.0, 1.0) } else { lam.max(0.0) } as f32;
                        if gas {
                            diffuse *= 0.72 + 0.28 * mu;
                        }
                        // Halkanın gezegene düşen gölgesi
                        if rings && l_nr.abs() > 1e-6 {
                            let s = -dot3(n, nr) * r / l_nr;
                            if s > 0.0 {
                                let q = [n[0] * r + l[0] * s, n[1] * r + l[1] * s, n[2] * r + l[2] * s];
                                let rr = (dot3(q, q).sqrt() / r) as f32;
                                if (RING_IN..RING_OUT).contains(&rr) {
                                    let k = ((rr - RING_IN) / (RING_OUT - RING_IN) * ring.alpha.len() as f32) as usize;
                                    diffuse *= 1.0 - 0.85 * ring.alpha[k.min(ring.alpha.len() - 1)];
                                }
                            }
                        }
                        let light = 0.03 + 0.97 * diffuse;
                        col = [col[0] * light, col[1] * light, col[2] * light];
                        if let Some((ac, k)) = atmo {
                            let rim = (1.0 - mu).powi(3) * k;
                            let lit = ((lam * 1.6 + 0.35) as f32).clamp(0.0, 1.0);
                            col = [
                                (col[0] + ac[0] * rim * lit).min(255.0),
                                (col[1] + ac[1] * rim * lit).min(255.0),
                                (col[2] + ac[2] * rim * lit).min(255.0),
                            ];
                        }
                    }
                    sphere = Some((col, t));
                }
            }

            // Satürn halkası
            let mut out = match sphere {
                Some((col, _)) => {
                    let k = cover as f32;
                    [bg[0] + (col[0] - bg[0]) * k, bg[1] + (col[1] - bg[1]) * k, bg[2] + (col[2] - bg[2]) * k]
                }
                None => bg,
            };
            if rings {
                let den = sx * nr[0] + sy * nr[1] + nr[2];
                if den.abs() > 1e-12 {
                    let tr = dot3(c, nr) / den;
                    if tr > 0.0 {
                        let q = [sx * tr - c[0], sy * tr - c[1], tr - c[2]];
                        let rr = (dot3(q, q).sqrt() / r) as f32;
                        if (RING_IN..RING_OUT).contains(&rr) && sphere.is_none_or(|(_, ts)| tr < ts || cover < 1.0) {
                            let k = ((rr - RING_IN) / (RING_OUT - RING_IN) * ring.alpha.len() as f32) as usize;
                            let k = k.min(ring.alpha.len() - 1);
                            let mut alpha = ring.alpha[k];
                            let rc = ring.color[k];
                            // Aydınlık yüz mü görülüyor?
                            let view_side = -den; // kameranın bulunduğu taraf
                            let lit_side = (view_side > 0.0) == (l_nr > 0.0);
                            let mut bright = if lit_side { 1.0 } else { 0.4 };
                            // Gezegenin halkaya düşen gölgesi
                            let wl = dot3(q, l);
                            if wl < 0.0 && dot3(q, q) - wl * wl < r2 {
                                bright *= 0.12;
                            }
                            let behind = sphere.is_some_and(|(_, ts)| tr > ts);
                            if behind {
                                alpha *= 1.0 - cover as f32; // gezegenin arkasında: yalnız kenar pikselinde
                            }
                            let lit = 0.15 + 0.85 * (l_nr.abs() as f32).sqrt().max(0.25);
                            let rc = [rc[0] * bright * lit, rc[1] * bright * lit, rc[2] * bright * lit];
                            out = [out[0] + (rc[0] - out[0]) * alpha, out[1] + (rc[1] - out[1]) * alpha, out[2] + (rc[2] - out[2]) * alpha];
                        }
                    }
                }
            }
            if sphere.is_some() || rings {
                let px = [out[2] as u8, out[1] as u8, out[0] as u8, 255];
                let n = if step == 2 && x + 1 < x1 { 8 } else { 4 };
                for k in (0..n).step_by(4) {
                    row[o4 + k..o4 + k + 4].copy_from_slice(&px);
                    if !below.is_empty() {
                        below[o4 + k..o4 + k + 4].copy_from_slice(&px);
                    }
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hizli_atan2_dogru() {
        for k in 0..2000 {
            let a = k as f64 * 0.0137 - 13.0;
            let (y, x) = (a.sin() * (1.0 + k as f64 * 0.01), a.cos() * (2.0 - k as f64 * 0.0005));
            assert!((fast_atan2(y, x) - y.atan2(x)).abs() < 2e-4);
        }
    }
}
