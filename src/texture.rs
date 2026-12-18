//! Gök cismi dokuları: program içinde üretilen eşdikdörtgen (boylam × enlem)
//! görüntüler. Görüntü dosyası taşınmaz; yalnız Dünya'nın kıta sınırları
//! Natural Earth verisinden (kamu malı) okunur.
//!
//! Doku düzeni: sütun 0 boylam −180°, son sütun +180° (doğu pozitif); satır 0
//! kuzey kutbu. Renkler 0x00RRGGBB.

use rayon::prelude::*;

use crate::bodies::Look;
use crate::math::{smoothstep, v3, V3};
use crate::noise::{craters, fbm, ridged, value};

pub struct Texture {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u32>,
}

#[inline]
fn unpack(c: u32) -> [f32; 3] {
    [((c >> 16) & 255) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32]
}

#[inline]
pub fn pack(c: [f64; 3]) -> u32 {
    let q = |v: f64| (v.clamp(0.0, 255.0) + 0.5) as u32;
    (q(c[0]) << 16) | (q(c[1]) << 8) | q(c[2])
}

pub fn rgb(c: u32) -> [f64; 3] {
    [((c >> 16) & 255) as f64, ((c >> 8) & 255) as f64, (c & 255) as f64]
}

pub fn mix(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    let t = t.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

impl Texture {
    /// Çift doğrusal örnekleme; u boylam [0,1) (sarılır), v enlem [0,1] (0 kuzey).
    #[inline]
    pub fn sample(&self, u: f32, v: f32) -> [f32; 3] {
        let x = u * self.w as f32 - 0.5;
        let y = (v * self.h as f32 - 0.5).clamp(0.0, self.h as f32 - 1.001);
        let x0 = x.floor();
        let y0 = y.floor();
        let (fx, fy) = (x - x0, y - y0);
        let w = self.w as i32;
        let xi0 = (x0 as i32).rem_euclid(w) as usize;
        let xi1 = (xi0 + 1) % self.w;
        let yi0 = y0 as usize;
        let yi1 = (yi0 + 1).min(self.h - 1);
        let a = unpack(self.px[yi0 * self.w + xi0]);
        let b = unpack(self.px[yi0 * self.w + xi1]);
        let c = unpack(self.px[yi1 * self.w + xi0]);
        let d = unpack(self.px[yi1 * self.w + xi1]);
        let mut o = [0.0f32; 3];
        for i in 0..3 {
            let top = a[i] + (b[i] - a[i]) * fx;
            let bot = c[i] + (d[i] - c[i]) * fx;
            o[i] = top + (bot - top) * fy;
        }
        o
    }

    /// Ortalama renk (uzaktan nokta olarak çizerken).
    pub fn average(&self) -> u32 {
        let mut s = [0.0f64; 3];
        let step = (self.px.len() / 4096).max(1);
        let mut n = 0.0;
        for c in self.px.iter().step_by(step) {
            let v = rgb(*c);
            for i in 0..3 {
                s[i] += v[i];
            }
            n += 1.0;
        }
        pack(scale(s, 1.0 / n))
    }

    /// Her piksel için küre noktası, boylam ve enlemle (radyan) doku üretir.
    fn generate(w: usize, h: usize, f: impl Fn(V3, f64, f64) -> [f64; 3] + Sync) -> Texture {
        let mut px = vec![0u32; w * h];
        px.par_chunks_mut(w).enumerate().for_each(|(j, row)| {
            let lat = std::f64::consts::FRAC_PI_2 - (j as f64 + 0.5) / h as f64 * std::f64::consts::PI;
            for (i, out) in row.iter_mut().enumerate() {
                let lon = (i as f64 + 0.5) / w as f64 * std::f64::consts::TAU - std::f64::consts::PI;
                *out = pack(f(V3::from_lonlat(lon, lat), lon, lat));
            }
        });
        Texture { w, h, px }
    }
}

const D: f64 = std::f64::consts::PI / 180.0;

/// Küre üzerinde (enlem, boylam; °) merkezli, `r` derece yarıçaplı yumuşak leke.
fn blob(p: V3, lat: f64, lon: f64, r: f64) -> f64 {
    let c = V3::from_lonlat(lon * D, lat * D);
    let ang = p.dot(c).clamp(-1.0, 1.0).acos() / D;
    1.0 - smoothstep(r * 0.55, r, ang)
}

/// Kayalık cisim: taban rengi, iki renk arası gürültü, kraterler.
fn rocky(p: V3, a: u32, b: u32, seed: u32, crater_freq: f64, crater_k: f64) -> [f64; 3] {
    let n = fbm(p * 3.0, 6, seed);
    let mut c = mix(rgb(a), rgb(b), smoothstep(0.3, 0.75, n));
    let fine = fbm(p * 24.0, 3, seed + 5);
    c = scale(c, 0.88 + 0.24 * fine);
    if crater_k > 0.0 {
        let (h1, ray1) = craters(p, crater_freq, 0.55, seed + 11);
        let (h2, _) = craters(p, crater_freq * 3.1, 0.65, seed + 23);
        let (h3, _) = craters(p, crater_freq * 9.0, 0.7, seed + 37);
        let hgt = h1 * 0.6 + h2 * 0.3 + h3 * 0.2;
        c = scale(c, 1.0 + crater_k * hgt * 0.35);
        c = mix(c, [235.0, 235.0, 230.0], ray1 * 0.35 * crater_k);
    }
    c
}

/// Ay: gerçek konumlarında başlıca denizler (koyu lav ovaları) ve kraterler.
fn moon(p: V3) -> [f64; 3] {
    // (enlem, boylam, yarıçap °)
    const MARIA: [(f64, f64, f64); 13] = [
        (32.8, -15.6, 17.0),  // Imbrium
        (28.0, 17.5, 9.5),    // Serenitatis
        (8.5, 31.4, 11.0),    // Tranquillitatis
        (17.0, 59.1, 7.0),    // Crisium
        (-7.8, 51.3, 8.0),    // Fecunditatis
        (-15.2, 35.5, 5.0),   // Nectaris
        (-21.3, -16.6, 9.5),  // Nubium
        (-24.4, -38.6, 6.0),  // Humorum
        (18.4, -57.4, 20.0),  // Procellarum
        (-1.0, -40.0, 14.0),  // Procellarum güneyi
        (56.0, 1.4, 6.5),     // Frigoris
        (-4.0, -16.0, 6.0),   // Cognitum / Insularum
        (25.0, 7.0, 6.0),     // Vaporum / Serenitatis batısı
    ];
    let warp = (fbm(p * 5.0, 4, 77) - 0.5) * 0.35;
    let mut mare: f64 = 0.0;
    for (la, lo, r) in MARIA {
        mare = mare.max(blob(p, la, lo, r * (1.0 + warp)));
    }
    let highland = rocky(p, 0x8f8c86, 0xb6b2aa, 41, 9.0, 1.0);
    let maria_col = scale(mix(rgb(0x4a4a4c), rgb(0x5e5c58), fbm(p * 8.0, 3, 5)), 1.0);
    let (h, ray) = craters(p, 14.0, 0.5, 99);
    let maria_col = scale(maria_col, 1.0 + h * 0.12);
    let c = mix(highland, maria_col, mare * 0.92);
    // Tycho benzeri parlak ışınlı genç krater
    let tycho = blob(p, -43.3, -11.2, 4.0);
    mix(mix(c, [230.0, 228.0, 222.0], tycho * 0.6), [210.0, 208.0, 200.0], ray * 0.15)
}

fn earth(p: V3, lon: f64, lat: f64, land: f64, ice: f64) -> [f64; 3] {
    let la = lat / D;
    let lo = lon / D;
    let alat = la.abs();
    let n = fbm(p * 4.0, 6, 3);
    let fine = fbm(p * 30.0, 3, 8);
    // Okyanus: kıyıda hafif açık, açıkta koyu
    let ocean = mix(rgb(0x0a2350), rgb(0x16407a), fbm(p * 6.0, 4, 12) * 0.6 + land * 0.4);
    // Antarktika: Natural Earth dünya verisinde yok; kıyı çizgisini gürültüyle üret
    let antarctic = 1.0 - smoothstep(-0.8, 0.8, la + 70.0 + (fbm(p * 3.0, 4, 31) - 0.5) * 9.0 - 3.0 * (lo * D).sin());
    let land = land.max(antarctic);
    if land < 0.5 {
        // Kutup deniz buzu
        let sea_ice = smoothstep(77.0, 84.0, la + (n - 0.5) * 8.0);
        return mix(ocean, [228.0, 236.0, 242.0], sea_ice);
    }
    // Kara örtüsü: enleme ve nem gürültüsüne göre
    let moist = fbm(p * 2.5 + v3(5.0, 1.0, 2.0), 5, 21);
    let desert_band = smoothstep(10.0, 18.0, alat) * (1.0 - smoothstep(30.0, 38.0, alat));
    let mut desert = desert_band * smoothstep(0.35, 0.6, 1.0 - moist);
    // Büyük çöller: Sahra–Arabistan, Avustralya içi, Gobi, Atacama
    desert = desert
        .max(blob(p, 23.0, 12.0, 20.0) * 0.95)
        .max(blob(p, 22.0, 45.0, 11.0) * 0.95)
        .max(blob(p, -25.0, 132.0, 12.0) * 0.8)
        .max(blob(p, 43.0, 105.0, 9.0) * 0.7)
        .max(blob(p, 40.0, 60.0, 8.0) * 0.6)
        .max(blob(p, -24.0, -69.0, 4.0) * 0.7)
        .max(blob(p, 33.0, -112.0, 6.0) * 0.5);
    let tropical = 1.0 - smoothstep(12.0, 25.0, alat);
    let boreal = smoothstep(48.0, 56.0, alat) * (1.0 - smoothstep(64.0, 70.0, alat));
    let tundra = smoothstep(62.0, 70.0, alat);
    let mut c = mix(rgb(0x4d6b33), rgb(0x6e7a45), moist);
    c = mix(c, rgb(0x24502a), tropical * (0.6 + 0.4 * moist));
    c = mix(c, rgb(0x2c4a30), boreal * 0.8);
    c = mix(c, rgb(0x8b8770), tundra);
    c = mix(c, mix(rgb(0xcfae74), rgb(0xe0c48e), fine), desert);
    // Dağlık doku
    c = scale(c, 0.85 + 0.3 * fbm(p * 16.0, 4, 44));
    // Buz örtüsü: Grönland, Antarktika, yüksek enlemler
    let ice = ice.max(antarctic).max(smoothstep(74.0, 80.0, alat + (n - 0.5) * 6.0));
    mix(c, [236.0, 241.0, 246.0], ice)
}

/// Dünya bulutları (gri düzey, 0 açık gök).
pub fn earth_clouds(w: usize, h: usize) -> Texture {
    Texture::generate(w, h, |p, _lon, lat| {
        let la = lat / D;
        // Rüzgâr: bulutları boylam boyunca uzat
        let q = v3(p.x * 1.0, p.y * 1.0, p.z * 2.6);
        let warp = v3(fbm(q * 2.0, 3, 1), fbm(q * 2.0, 3, 2), fbm(q * 2.0, 3, 3)) * 1.6;
        let n = fbm(q * 3.0 + warp, 6, 7);
        // Ekvator yağmur kuşağı ve orta enlem fırtınaları daha bulutlu, çöl kuşakları açık
        let band = 0.55 + 0.25 * (-((la / 8.0).powi(2))).exp() + 0.2 * (-(((la.abs() - 55.0) / 12.0).powi(2))).exp()
            - 0.25 * (-(((la.abs() - 24.0) / 7.0).powi(2))).exp();
        let a = smoothstep(0.52, 0.78, n * band + 0.12);
        [a * 255.0, a * 255.0, a * 255.0]
    })
}

/// Gaz devi kuşakları: enleme göre renk dizisi, gürültüyle bükülmüş.
fn bands(p: V3, lat: f64, palette: &[u32], freq: f64, turb: f64, seed: u32) -> [f64; 3] {
    let warp = (fbm(v3(p.x * 3.0, p.y * 3.0, p.z * 12.0), 5, seed) - 0.5) * turb;
    let t = ((lat.sin() + warp * 0.12) * freq * 0.5 + 0.5).rem_euclid(1.0) * palette.len() as f64;
    let i = t.floor() as usize % palette.len();
    let j = (i + 1) % palette.len();
    let f = smoothstep(0.0, 1.0, t.fract());
    let c = mix(rgb(palette[i]), rgb(palette[j]), f);
    let streak = fbm(v3(p.x * 14.0, p.y * 14.0, p.z * 70.0), 3, seed + 3);
    scale(c, 0.9 + 0.2 * streak)
}

fn jupiter(p: V3, lon: f64, lat: f64) -> [f64; 3] {
    let la = lat / D;
    // Bölgeler (açık) ve kuşaklar (koyu) gerçek enlemlerine yakın
    let belts: [(f64, f64, u32); 9] = [
        (75.0, 90.0, 0x8b7d6e),
        (60.0, 75.0, 0xa89880),
        (35.0, 60.0, 0xc9b89b),
        (24.0, 35.0, 0xa0765a),
        (7.0, 24.0, 0xe9dcc2),
        (-7.0, 7.0, 0xd8c19c),
        (-20.0, -7.0, 0xb07f58),
        (-35.0, -20.0, 0xe5d6bb),
        (-90.0, -35.0, 0xb3a389),
    ];
    let warp = (fbm(v3(p.x * 4.0, p.y * 4.0, p.z * 16.0), 5, 5) - 0.5) * 7.0;
    let lw = la + warp;
    let mut c = rgb(0xd0bfa0);
    for (lo_, hi, col) in belts {
        let w = smoothstep(lo_ - 2.5, lo_ + 2.5, lw) * (1.0 - smoothstep(hi - 2.5, hi + 2.5, lw));
        c = mix(c, rgb(col), w);
    }
    // Kuşak içi ince akıntılar: yatayda uzun, dikeyde sık
    let fine = fbm(v3(p.x * 6.0, p.y * 6.0, p.z * 60.0) + v3(0.0, 0.0, warp * 0.05), 4, 9);
    let eddy = fbm(v3(p.x * 14.0, p.y * 14.0, p.z * 40.0), 3, 21);
    c = scale(c, 0.9 + 0.14 * fine + 0.06 * eddy);
    // Büyük Kırmızı Leke (22° G); kenarında açık halka
    let lo = lon / D;
    let dx = ((lo - 40.0 + 540.0) % 360.0 - 180.0) / 13.0;
    let dy = (la + 22.0) / 6.5;
    let r = (dx * dx + dy * dy).sqrt();
    let swirl = fbm(v3(dx, dy, 0.0) * 2.0, 3, 17);
    c = mix(c, rgb(0xf1e6d2), smoothstep(1.35, 1.0, r) * (1.0 - smoothstep(0.85, 1.0, r)) * 0.6);
    c = mix(c, mix(rgb(0xb5553a), rgb(0xd47a50), swirl), 1.0 - smoothstep(0.75, 1.0, r));
    // Beyaz ovaller
    for k in 0..6 {
        let ol = -33.0 + 0.0 * k as f64;
        let oo = 100.0 + k as f64 * 47.0;
        let dx = ((lo - oo + 540.0) % 360.0 - 180.0) / 3.2;
        let dy = (la - ol) / 2.2;
        c = mix(c, rgb(0xf4ede0), 1.0 - smoothstep(0.6, 1.0, (dx * dx + dy * dy).sqrt()));
    }
    c
}

fn sun(p: V3) -> [f64; 3] {
    let g = fbm(p * 60.0, 3, 1);
    let big = fbm(p * 7.0, 4, 2);
    let mut c = mix(rgb(0xff9b2e), rgb(0xffe08a), 0.35 + 0.45 * g + 0.2 * big);
    // Birkaç güneş lekesi (etkin kuşaklar ±10–30°)
    let lat = p.z.asin() / D;
    // Güneş lekeleri: az, küçük; gölge (penumbra) ile çekirdek (umbra)
    let v = value(p * 16.0, 7);
    let belt = smoothstep(8.0, 14.0, lat.abs()) * (1.0 - smoothstep(26.0, 32.0, lat.abs()));
    c = mix(c, rgb(0xb0631e), smoothstep(0.88, 0.92, v) * belt * 0.55);
    c = mix(c, rgb(0x5a3210), smoothstep(0.935, 0.955, v) * belt * 0.75);
    c
}

fn ring_band(r: f64) -> ([f64; 3], f64) {
    // r: Satürn yarıçapı biriminde (ekvator yarıçapı 60 268 km)
    let n = value(v3(r * 180.0, 0.5, 0.5), 3) * 0.5 + value(v3(r * 900.0, 0.5, 0.5), 4) * 0.5;
    let (col, a) = if r < 1.24 {
        (0x6a5f55, 0.04)
    } else if r < 1.527 {
        (0x8a7c6c, 0.18 + 0.1 * n) // C halkası
    } else if r < 1.95 {
        (0xd8c7a6, 0.75 + 0.2 * n) // B halkası
    } else if r < 2.025 {
        (0x5a5048, 0.06) // Cassini aralığı
    } else if r < 2.27 {
        if (r - 2.214).abs() < 0.006 {
            (0x5a5048, 0.05) // Encke aralığı
        } else {
            (0xc9b896, 0.5 + 0.2 * n) // A halkası
        }
    } else if (r - 2.326).abs() < 0.006 {
        (0xbfb39a, 0.35) // F halkası
    } else {
        (0, 0.0)
    };
    (rgb(col), a)
}

/// Satürn halkası: 512 basamaklı yarıçap tablosu (renk, örtme); r 1,2…2,35.
pub struct RingTable {
    pub color: Vec<[f32; 3]>,
    pub alpha: Vec<f32>,
}

pub const RING_IN: f32 = 1.2;
pub const RING_OUT: f32 = 2.35;

pub fn ring_table() -> RingTable {
    let n = 1024;
    let mut color = Vec::with_capacity(n);
    let mut alpha = Vec::with_capacity(n);
    for i in 0..n {
        let r = RING_IN as f64 + (i as f64 + 0.5) / n as f64 * (RING_OUT - RING_IN) as f64;
        let (c, a) = ring_band(r);
        color.push([c[0] as f32, c[1] as f32, c[2] as f32]);
        alpha.push(a as f32);
    }
    RingTable { color, alpha }
}

/// Natural Earth kara maskesi ("HRT1" biçimi, bkz. tahta/tools/harita).
/// Dönüş: (kara, buz) maskeleri, `w × h` satır düzeninde 0/1.
pub fn earth_masks(bytes: &[u8], w: usize, h: usize) -> (Vec<u8>, Vec<u8>) {
    let mut land = vec![0u8; w * h];
    let mut ice = vec![0u8; w * h];
    let Some(features) = parse_hrt(bytes) else { return (land, ice) };
    for (name, rings) in features {
        let is_ice = name.contains("Grönland") || name.contains("Greenland");
        // Her öğe için çift-tek kuralıyla tarama doldurma
        let mut cover = vec![0u8; w * h];
        for j in 0..h {
            let lat = 90.0 - (j as f64 + 0.5) / h as f64 * 180.0;
            let mut xs: Vec<f64> = Vec::new();
            for ring in &rings {
                let n = ring.len();
                for k in 0..n {
                    let (a, b) = (ring[k], ring[(k + 1) % n]);
                    if (a.1 > lat) != (b.1 > lat) {
                        let t = (lat - a.1) / (b.1 - a.1);
                        xs.push(a.0 + t * (b.0 - a.0));
                    }
                }
            }
            if xs.len() < 2 {
                continue;
            }
            xs.sort_by(|a, b| a.total_cmp(b));
            for pair in xs.chunks_exact(2) {
                let i0 = (((pair[0] + 180.0) / 360.0 * w as f64) - 0.5).ceil().max(0.0) as usize;
                let i1 = ((((pair[1] + 180.0) / 360.0 * w as f64) - 0.5).floor() as i64).min(w as i64 - 1);
                if i1 < i0 as i64 {
                    continue;
                }
                for i in i0..=i1 as usize {
                    cover[j * w + i] ^= 1;
                }
            }
        }
        for (k, c) in cover.iter().enumerate() {
            if *c != 0 {
                land[k] = 1;
                if is_ice {
                    ice[k] = 1;
                }
            }
        }
    }
    (land, ice)
}

type Ring = Vec<(f64, f64)>;

fn parse_hrt(bytes: &[u8]) -> Option<Vec<(String, Vec<Ring>)>> {
    let mut i = 0usize;
    let mut take = |n: usize| -> Option<&[u8]> {
        let s = bytes.get(i..i + n)?;
        i += n;
        Some(s)
    };
    if take(4)? != b"HRT1" {
        return None;
    }
    let f = |b: &[u8]| f32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64;
    let lon0 = f(take(4)?);
    let lat0 = f(take(4)?);
    let step = f(take(4)?);
    let u16_of = |b: &[u8]| u16::from_le_bytes([b[0], b[1]]) as usize;
    let count = u16_of(take(2)?);
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let len = take(1)?[0] as usize;
        let name = String::from_utf8(take(len)?.to_vec()).ok()?;
        let _group = take(1)?;
        let _code = take(1)?;
        let rings_n = u16_of(take(2)?);
        let mut rings = Vec::with_capacity(rings_n);
        for _ in 0..rings_n {
            let n = u16_of(take(2)?);
            let mut ring = Vec::with_capacity(n);
            for _ in 0..n {
                let b = take(4)?;
                ring.push((lon0 + u16_of(&b[0..2]) as f64 * step, lat0 + u16_of(&b[2..4]) as f64 * step));
            }
            rings.push(ring);
        }
        out.push((name, rings));
    }
    Some(out)
}

/// Bir maskeyi kutu bulanıklığıyla yumuşatır (kıyı çizgisi kenar yumuşatma).
fn soften(mask: &[u8], w: usize, h: usize) -> Vec<f32> {
    let mut out = vec![0f32; w * h];
    out.par_chunks_mut(w).enumerate().for_each(|(j, row)| {
        for (i, o) in row.iter_mut().enumerate() {
            let mut s = 0u32;
            for dj in -1i32..=1 {
                let jj = (j as i32 + dj).clamp(0, h as i32 - 1) as usize;
                for di in -1i32..=1 {
                    let ii = (i as i32 + di).rem_euclid(w as i32) as usize;
                    s += mask[jj * w + ii] as u32;
                }
            }
            *o = s as f32 / 9.0;
        }
    });
    out
}

pub static DUNYA_BIN: &[u8] = include_bytes!("../assets/dunya.bin");

/// NASA görüntüsünden hazırlanmış harita dosyası (yoksa `None`).
fn nasa_file(look: Look) -> Option<&'static str> {
    Some(match look {
        Look::Earth => "dunya.jpg",
        Look::Moon => "ay.jpg",
        Look::Mercury => "merkur.jpg",
        Look::Mars => "mars.jpg",
        Look::Jupiter => "jupiter.jpg",
        Look::Io => "io.jpg",
        Look::Europa => "europa.jpg",
        Look::Ganymede => "ganimed.jpg",
        Look::Callisto => "kallisto.jpg",
        Look::Enceladus => "enseladus.jpg",
        Look::Triton => "triton.jpg",
        Look::Pluto => "pluton.jpg",
        Look::Charon => "kharon.jpg",
        _ => return None,
    })
}

/// Bilgi kartında yazılan yüzey görüntüsü kaynağı.
pub fn source(look: Look) -> &'static str {
    let Some(file) = nasa_file(look) else {
        return match look {
            Look::Sun => "temsilî (Güneş'in yüzeyi sürekli değişir)",
            Look::Venus | Look::Titan => "temsilî (kalın bulut örtüsü yüzeyi gizler)",
            Look::Saturn | Look::Uranus | Look::Neptune => "temsilî (bütün gezegeni kapsayan gerçek renkli harita yok)",
            _ => "temsilî (ayrıntılı harita yok)",
        };
    };
    if !crate::nasa::available(file) {
        return "temsilî";
    }
    match look {
        Look::Earth => "NASA Blue Marble (Terra/MODIS uydusu)",
        Look::Moon => "NASA Ay Keşif Aracı (LRO)",
        Look::Mercury => "NASA MESSENGER (renkleri yumuşatılmış)",
        Look::Mars => "NASA Viking (USGS)",
        Look::Jupiter => "NASA Cassini (2000)",
        Look::Io | Look::Europa | Look::Ganymede | Look::Callisto => "NASA Galileo ve Voyager (USGS)",
        Look::Enceladus => "NASA Cassini",
        Look::Triton => "NASA Voyager 2 (görülmeyen bölgeler doldurulmuş)",
        Look::Pluto | Look::Charon => "NASA New Horizons (görülmeyen güney doldurulmuş)",
        _ => "NASA",
    }
}

/// Bir görünüm türünün dokusu: NASA haritası varsa o, yoksa üretilen.
pub fn make(look: Look) -> Texture {
    match look {
        Look::ExoGas => procedural(Look::Jupiter),
        Look::ExoLava => procedural(Look::Io),
        Look::ExoIce => procedural(Look::Callisto),
        _ => nasa_file(look).and_then(crate::nasa::load).unwrap_or_else(|| procedural(look)),
    }
}

/// Dünya'nın bulutları: NASA Blue Marble bulut haritası ya da üretilen.
pub fn clouds() -> Texture {
    crate::nasa::load("bulut.jpg").unwrap_or_else(|| earth_clouds(1024, 512))
}

/// Program içinde üretilen doku.
fn procedural(look: Look) -> Texture {
    match look {
        Look::ExoGas | Look::ExoLava | Look::ExoIce => unreachable!(),
        Look::Sun => Texture::generate(512, 256, |p, _, _| sun(p)),
        Look::Earth => {
            let (w, h) = (4096, 2048);
            let (land, ice) = earth_masks(DUNYA_BIN, w, h);
            let land = soften(&land, w, h);
            let ice = soften(&ice, w, h);
            Texture::generate(w, h, |p, lon, lat| {
                let i = (((lon / std::f64::consts::TAU + 0.5) * w as f64) as usize).min(w - 1);
                let j = (((0.5 - lat / std::f64::consts::PI) * h as f64) as usize).min(h - 1);
                earth(p, lon, lat, land[j * w + i] as f64, ice[j * w + i] as f64)
            })
        }
        Look::Moon => Texture::generate(1024, 512, |p, _, _| moon(p)),
        Look::Mercury => Texture::generate(1024, 512, |p, _, _| rocky(p, 0x6f675f, 0xa39a8e, 7, 7.0, 1.2)),
        Look::Venus => Texture::generate(1024, 512, |p, _, lat| {
            let q = v3(p.x, p.y, p.z * 3.0);
            let warp = v3(fbm(q * 2.0, 3, 4), fbm(q * 2.0, 3, 5), 0.0) * 1.5;
            let n = fbm(q * 2.5 + warp + v3(0.0, 0.0, (lat.abs() / D) * 0.02), 6, 6);
            mix(rgb(0xc99a55), rgb(0xf3dfae), smoothstep(0.25, 0.8, n))
        }),
        Look::Mars => Texture::generate(1024, 512, |p, _, lat| {
            let la = lat / D;
            let mut c = rocky(p, 0x8a3c1e, 0xc8743f, 13, 6.0, 0.5);
            let dark = smoothstep(0.55, 0.7, fbm(p * 2.2, 5, 15)) * (1.0 - smoothstep(35.0, 60.0, la.abs()));
            c = mix(c, rgb(0x5a3020), dark * 0.65);
            // Syrtis Major (koyu), Hellas havzası (açık)
            c = mix(c, rgb(0x4e2c1e), blob(p, 9.0, 70.0, 11.0) * 0.7);
            c = mix(c, rgb(0xd4a070), blob(p, -42.0, 70.0, 13.0) * 0.6);
            // Kutup başlıkları
            let cap_n = smoothstep(78.0, 82.0, la + (fbm(p * 6.0, 3, 9) - 0.5) * 6.0);
            let cap_s = smoothstep(80.0, 84.0, -la + (fbm(p * 6.0, 3, 10) - 0.5) * 6.0);
            mix(c, rgb(0xf2eee8), cap_n.max(cap_s))
        }),
        Look::Jupiter => Texture::generate(2048, 1024, jupiter),
        Look::Saturn => Texture::generate(1024, 512, |p, _, lat| {
            bands(p, lat, &[0xe3cf9e, 0xd3b680, 0xeadbb2, 0xc9a96e, 0xe0c895, 0xbfa070, 0xdccb9c], 4.0, 1.5, 8)
        }),
        Look::Uranus => Texture::generate(512, 256, |p, _, lat| {
            let b = bands(p, lat, &[0x9fd8de, 0xa9dfe4, 0x93cdd6, 0xb2e4e8], 2.0, 0.6, 9);
            mix(b, rgb(0xa6dde3), 0.6)
        }),
        Look::Neptune => Texture::generate(512, 256, |p, lon, lat| {
            let mut c = bands(p, lat, &[0x3f63d6, 0x4d72e0, 0x3357c4, 0x5a80e8], 3.0, 1.2, 10);
            // Büyük Karanlık Leke ve beyaz bulutlar
            let lo = lon / D;
            let la = lat / D;
            let dx = ((lo - 60.0 + 540.0) % 360.0 - 180.0) / 12.0;
            let dy = (la + 22.0) / 6.0;
            c = mix(c, rgb(0x1c2e78), 1.0 - smoothstep(0.7, 1.0, (dx * dx + dy * dy).sqrt()));
            let cl = smoothstep(0.72, 0.82, fbm(v3(p.x * 6.0, p.y * 6.0, p.z * 30.0), 4, 12));
            mix(c, rgb(0xe8eefc), cl * 0.8)
        }),
        Look::Pluto => Texture::generate(512, 256, |p, _, _| {
            let mut c = rocky(p, 0x8c6a4e, 0xd2b893, 17, 5.0, 0.4);
            // Tombaugh Bölgesi ("yürek"): batı lobu Sputnik Planitia
            let heart = blob(p, 25.0, 175.0, 17.0).max(blob(p, -5.0, 160.0, 15.0)).max(blob(p, 5.0, 205.0 - 360.0, 20.0));
            c = mix(c, rgb(0xf3ebe0), heart * 0.9);
            // Cthulhu Makula: ekvator boyunca koyu kızıl kuşak
            let dark = blob(p, -10.0, 100.0, 30.0).max(blob(p, -5.0, 40.0, 25.0));
            mix(c, rgb(0x4a2c1f), dark * 0.75)
        }),
        Look::Io => Texture::generate(512, 256, |p, _, _| {
            let mut c = mix(rgb(0xd9c25a), rgb(0xf0e6a0), fbm(p * 3.0, 5, 21));
            c = mix(c, rgb(0xc8783a), smoothstep(0.6, 0.75, fbm(p * 5.0, 4, 22)) * 0.7);
            let (h, _) = craters(p, 7.0, 0.35, 23);
            mix(c, rgb(0x2a1a10), smoothstep(-0.3, -0.7, h))
        }),
        Look::Europa => Texture::generate(512, 256, |p, _, _| {
            let base = mix(rgb(0xcfc3ae), rgb(0xeee7dc), fbm(p * 4.0, 4, 31));
            let lines = smoothstep(0.82, 0.95, ridged(p * 5.0, 5, 32));
            mix(base, rgb(0x8a5a3a), lines * 0.8)
        }),
        Look::Ganymede => Texture::generate(512, 256, |p, _, _| {
            let dark = smoothstep(0.45, 0.6, fbm(p * 2.5, 5, 41));
            let c = rocky(p, 0x8e8478, 0xb7ad9f, 43, 8.0, 0.8);
            mix(c, rgb(0x5d544a), dark * 0.7)
        }),
        Look::Callisto => Texture::generate(512, 256, |p, _, _| rocky(p, 0x3f3830, 0x6e6458, 51, 12.0, 1.4)),
        Look::Titan => Texture::generate(512, 256, |p, _, lat| {
            bands(p, lat, &[0xd89a3c, 0xe0a948, 0xcf9035, 0xdba344], 2.0, 0.5, 61)
        }),
        Look::Enceladus => Texture::generate(256, 128, |p, lon, lat| {
            let mut c = rocky(p, 0xdfe6ea, 0xffffff, 71, 9.0, 0.4);
            // Güney kutbunda "kaplan çizgileri"
            let stripes = ((lon * 2.0 + (lat / D + 80.0) * 0.6).sin() * 0.5 + 0.5).powf(12.0) * smoothstep(-62.0, -72.0, lat / D);
            c = mix(c, rgb(0x6fb3d9), stripes * 0.8);
            c
        }),
        Look::IcyGrey => Texture::generate(256, 128, |p, _, _| rocky(p, 0x7f786f, 0xb0a99e, 81, 8.0, 1.0)),
        Look::Triton => Texture::generate(256, 128, |p, _, lat| {
            let c = mix(rgb(0xc7a89a), rgb(0xeadbd0), fbm(p * 4.0, 5, 91));
            let streak = smoothstep(0.6, 0.8, fbm(v3(p.x * 8.0, p.y * 8.0, p.z * 2.0), 4, 92)) * smoothstep(0.0, -30.0, lat / D);
            mix(c, rgb(0x6e5248), streak * 0.6)
        }),
        Look::Charon => Texture::generate(256, 128, |p, _, lat| {
            let c = rocky(p, 0x7d7873, 0xaaa49c, 101, 8.0, 0.8);
            // Mordor Makulası: kuzey kutbunda kızıl başlık
            mix(c, rgb(0x6a3f2c), smoothstep(55.0, 70.0, lat / D) * 0.8)
        }),
        Look::Potato => Texture::generate(256, 128, |p, _, _| rocky(p, 0x4f463e, 0x7a6e62, 111, 10.0, 1.3)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dunya_maskesi_kitalari_bulur() {
        let (w, h) = (360, 180);
        let (land, ice) = earth_masks(DUNYA_BIN, w, h);
        let at = |lat: f64, lon: f64| {
            let i = ((lon + 180.0) / 360.0 * w as f64) as usize;
            let j = ((90.0 - lat) / 180.0 * h as f64) as usize;
            land[j * w + i]
        };
        assert_eq!(at(39.9, 32.8), 1, "Ankara karada");
        assert_eq!(at(0.0, 20.0), 1, "Kongo karada");
        assert_eq!(at(-15.0, -55.0), 1, "Brezilya karada");
        assert_eq!(at(0.0, -30.0), 0, "Atlas Okyanusu deniz");
        assert_eq!(at(0.0, -150.0), 0, "Büyük Okyanus deniz");
        assert_eq!(at(35.0, 18.0), 0, "Akdeniz deniz");
        let i = ((-42.0 + 180.0) / 360.0 * w as f64) as usize;
        let j = ((90.0 - 72.0) / 180.0 * h as f64) as usize;
        assert_eq!(ice[j * w + i], 1, "Grönland buzla kaplı");
        let total: usize = land.iter().map(|v| *v as usize).sum();
        let frac = total as f64 / (w * h) as f64;
        assert!((0.2..0.45).contains(&frac), "kara oranı {frac}");
    }

    #[test]
    fn halka_tablosu_cassini_araligi() {
        let t = ring_table();
        let at = |r: f32| t.alpha[(((r - RING_IN) / (RING_OUT - RING_IN)) * t.alpha.len() as f32) as usize];
        assert!(at(1.8) > 0.6, "B halkası yoğun");
        assert!(at(1.99) < 0.1, "Cassini aralığı boş");
        assert!(at(2.1) > 0.4, "A halkası");
    }
}
