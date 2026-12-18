//! Gök cisimleri kataloğu: Güneş, gezegenler, Plüton ve başlıca uydular;
//! yarıçap, yörünge, dönüş ve Türkçe bilgi kartı.
//!
//! Sayısal bilgiler NASA gezegen bilgi sayfalarından (yuvarlanmış) alınmıştır.

use crate::astro::{Rotation, PLANET_ELEMENTS};

/// Doku türü (bkz. `texture::make`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Look {
    Sun,
    Mercury,
    Venus,
    Earth,
    Moon,
    Mars,
    Jupiter,
    Saturn,
    Uranus,
    Neptune,
    Pluto,
    Io,
    Europa,
    Ganymede,
    Callisto,
    Titan,
    Enceladus,
    IcyGrey,
    Triton,
    Charon,
    Potato,
    /// Ötegezegenler için yalnız program içinde üretilen dokular (gerçek
    /// Jüpiter/İo/Kallisto görüntüsü başka bir gezegene giydirilmesin)
    ExoGas,
    ExoLava,
    ExoIce,
}

#[derive(Clone, Copy, Debug)]
pub enum Orbit {
    /// Güneş: merkezde durur
    Center,
    /// Gezegen: `astro::PLANET_ELEMENTS` sırası
    Planet(usize),
    /// Dünya'nın Ay'ı: `astro::moon_geocentric`
    EarthMoon,
    /// Dairesel uydu yörüngesi: yarı büyük eksen (km), dönem (gün; negatif ters
    /// yönde), başlangıç evresi (°), ana gezegenin ekvatoruna eğiklik (°)
    Circular { a_km: f64, period: f64, phase: f64, incl: f64 },
}

#[derive(Clone, Copy, Debug)]
pub enum Spin {
    Iau(Rotation),
    /// Kütle çekimiyle kilitli: hep aynı yüzü ana gezegene döner
    Locked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Star,
    Planet,
    Dwarf,
    Moon,
}

pub struct Body {
    pub name: &'static str,
    pub kind: Kind,
    /// Bilgi kartındaki tür satırı
    pub kind_text: &'static str,
    pub parent: Option<usize>,
    pub radius_km: f64,
    pub orbit: Orbit,
    pub spin: Spin,
    pub look: Look,
    /// Doku hazır olmadan / nokta olarak çizilirken kullanılan renk
    pub color: u32,
    /// Yörünge çizgisi rengi
    pub orbit_color: u32,
    /// Kalın atmosfer kenar parlaması (renk, güç)
    pub atmosphere: Option<(u32, f32)>,
    pub rings: bool,
    pub facts: &'static [(&'static str, &'static str)],
    pub about: &'static str,
}

pub const SUN: usize = 0;
pub const EARTH: usize = 3;
pub const MOON: usize = 10;
pub const SATURN: usize = 6;

/// Alt çubuktaki düğmeler: Güneş, gezegenler, Plüton
pub const MAIN_BODIES: [usize; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

const fn iau(ra: f64, dec: f64, w0: f64, wd: f64) -> Spin {
    Spin::Iau(Rotation::new(ra, dec, w0, wd))
}

pub static BODIES: [Body; 22] = [
    Body {
        name: "Güneş",
        kind: Kind::Star,
        kind_text: "Yıldız (G2V sarı cüce)",
        parent: None,
        radius_km: 696_000.0,
        orbit: Orbit::Center,
        spin: iau(286.13, 63.87, 84.176, 14.1844),
        look: Look::Sun,
        color: 0xffd36b,
        orbit_color: 0xffd36b,
        atmosphere: None,
        rings: false,
        facts: &[
            ("Çap", "1.392.700 km (Dünya'nın 109 katı)"),
            ("Kütle", "333.000 Dünya kütlesi"),
            ("Yüzey sıcaklığı", "yaklaşık 5.500 °C"),
            ("Çekirdek sıcaklığı", "yaklaşık 15 milyon °C"),
            ("Kendi çevresinde dönüş", "ekvatorda yaklaşık 25 gün"),
            ("Yaş", "yaklaşık 4,6 milyar yıl"),
        ],
        about: "Güneş Sistemi'nin merkezindeki yıldız; sistemin toplam kütlesinin %99,8'i ondadır. Çekirdeğinde hidrojen çekirdekleri birleşerek helyuma dönüşür. Açığa çıkan enerji ışık olarak Dünya'ya yaklaşık 8 dakika 20 saniyede ulaşır.",
    },
    Body {
        name: "Merkür",
        kind: Kind::Planet,
        kind_text: "Karasal gezegen",
        parent: Some(SUN),
        radius_km: 2_439.7,
        orbit: Orbit::Planet(0),
        spin: iau(281.0103, 61.4155, 329.5988, 6.1385108),
        look: Look::Mercury,
        color: 0x8f877d,
        orbit_color: 0xa8a29a,
        atmosphere: None,
        rings: false,
        facts: &[
            ("Çap", "4.879 km"),
            ("Kütle", "0,055 Dünya kütlesi"),
            ("Güneş'e ortalama uzaklık", "57,9 milyon km (0,39 AB)"),
            ("Bir yılı", "88 gün"),
            ("Kendi çevresinde dönüş", "58,6 gün"),
            ("Uydu sayısı", "yok"),
            ("Sıcaklık", "−173 °C ile 427 °C arası"),
        ],
        about: "Güneş'e en yakın ve en küçük gezegen. Atmosferi yok denecek kadar ince olduğundan gündüz kavrulur, gece donar. Yüzeyi Ay'ınki gibi kraterlerle kaplıdır.",
    },
    Body {
        name: "Venüs",
        kind: Kind::Planet,
        kind_text: "Karasal gezegen",
        parent: Some(SUN),
        radius_km: 6_051.8,
        orbit: Orbit::Planet(1),
        spin: iau(272.76, 67.16, 160.20, -1.4813688),
        look: Look::Venus,
        color: 0xe6c88a,
        orbit_color: 0xe6c88a,
        atmosphere: Some((0xffe3a8, 0.5)),
        rings: false,
        facts: &[
            ("Çap", "12.104 km"),
            ("Kütle", "0,815 Dünya kütlesi"),
            ("Güneş'e ortalama uzaklık", "108,2 milyon km (0,72 AB)"),
            ("Bir yılı", "224,7 gün"),
            ("Kendi çevresinde dönüş", "243 gün (ters yönde)"),
            ("Uydu sayısı", "yok"),
            ("Ortalama sıcaklık", "464 °C"),
        ],
        about: "Boyut ve kütlece Dünya'ya en çok benzeyen gezegen; ama kalın karbondioksit atmosferi güçlü bir sera etkisi yaratır ve onu Güneş Sistemi'nin en sıcak gezegeni yapar. Gökyüzünde Ay'dan sonra en parlak gök cismidir (Çoban Yıldızı).",
    },
    Body {
        name: "Dünya",
        kind: Kind::Planet,
        kind_text: "Karasal gezegen",
        parent: Some(SUN),
        radius_km: 6_371.0,
        orbit: Orbit::Planet(2),
        spin: iau(0.0, 90.0, 190.147, 360.9856235),
        look: Look::Earth,
        color: 0x3a6fb0,
        orbit_color: 0x5b9cf0,
        atmosphere: Some((0x7fb2ff, 0.9)),
        rings: false,
        facts: &[
            ("Çap", "12.742 km"),
            ("Kütle", "5,97 × 10²⁴ kg"),
            ("Güneş'e ortalama uzaklık", "149,6 milyon km (1 AB)"),
            ("Bir yılı", "365,26 gün"),
            ("Kendi çevresinde dönüş", "23 sa 56 dk"),
            ("Eksen eğikliği", "23,4° (mevsimlerin nedeni)"),
            ("Uydu sayısı", "1 (Ay)"),
            ("Ortalama sıcaklık", "15 °C"),
        ],
        about: "Üzerinde yaşam bilinen tek gezegen. Yüzeyinin yaklaşık %71'i sularla kaplıdır. Ekseni eğik olduğu için yıl boyunca Güneş ışınlarının geliş açısı değişir; mevsimler böyle oluşur.",
    },
    Body {
        name: "Mars",
        kind: Kind::Planet,
        kind_text: "Karasal gezegen",
        parent: Some(SUN),
        radius_km: 3_389.5,
        orbit: Orbit::Planet(3),
        spin: iau(317.269, 54.432, 176.049, 350.891983),
        look: Look::Mars,
        color: 0xc1643a,
        orbit_color: 0xe07a4a,
        atmosphere: Some((0xe8b090, 0.25)),
        rings: false,
        facts: &[
            ("Çap", "6.779 km"),
            ("Kütle", "0,107 Dünya kütlesi"),
            ("Güneş'e ortalama uzaklık", "227,9 milyon km (1,52 AB)"),
            ("Bir yılı", "687 gün"),
            ("Kendi çevresinde dönüş", "24 sa 37 dk"),
            ("Uydu sayısı", "2 (Fobos, Deimos)"),
            ("Ortalama sıcaklık", "−63 °C"),
        ],
        about: "Toprağındaki demir oksit (pas) yüzünden kızıl görünen gezegen. Güneş Sistemi'nin en yüksek yanardağı Olympus Mons (yaklaşık 22 km) buradadır. Kutuplarında su buzu ve donmuş karbondioksitten başlıklar vardır.",
    },
    Body {
        name: "Jüpiter",
        kind: Kind::Planet,
        kind_text: "Gaz devi",
        parent: Some(SUN),
        radius_km: 69_911.0,
        orbit: Orbit::Planet(4),
        spin: iau(268.057, 64.495, 284.95, 870.536),
        look: Look::Jupiter,
        color: 0xc9a982,
        orbit_color: 0xd9b48a,
        atmosphere: None,
        rings: false,
        facts: &[
            ("Çap", "139.820 km (Dünya'nın 11 katı)"),
            ("Kütle", "317,8 Dünya kütlesi"),
            ("Güneş'e ortalama uzaklık", "778,5 milyon km (5,2 AB)"),
            ("Bir yılı", "11,86 yıl"),
            ("Kendi çevresinde dönüş", "9 sa 56 dk"),
            ("Uydu sayısı", "95'ten fazla"),
            ("Bulut tepesi sıcaklığı", "−110 °C"),
        ],
        about: "Güneş Sistemi'nin en büyük gezegeni; kütlesi diğer gezegenlerin toplamının iki katından fazladır. Büyük Kırmızı Leke, yüzyıllardır süren ve Dünya'dan büyük bir fırtınadır. En büyük dört uydusunu 1610'da Galileo keşfetti.",
    },
    Body {
        name: "Satürn",
        kind: Kind::Planet,
        kind_text: "Gaz devi",
        parent: Some(SUN),
        radius_km: 58_232.0,
        orbit: Orbit::Planet(5),
        spin: iau(40.589, 83.537, 38.90, 810.7939024),
        look: Look::Saturn,
        color: 0xdcc596,
        orbit_color: 0xe8d29a,
        atmosphere: None,
        rings: true,
        facts: &[
            ("Çap", "116.460 km"),
            ("Kütle", "95,2 Dünya kütlesi"),
            ("Güneş'e ortalama uzaklık", "1,43 milyar km (9,5 AB)"),
            ("Bir yılı", "29,4 yıl"),
            ("Kendi çevresinde dönüş", "10 sa 34 dk"),
            ("Uydu sayısı", "274"),
            ("Bulut tepesi sıcaklığı", "−140 °C"),
        ],
        about: "Buz ve kaya parçalarından oluşan görkemli halkalarıyla tanınır; halkalar 280.000 km genişliğinde ama çoğu yerde yalnızca birkaç on metre kalınlığındadır. Ortalama yoğunluğu sudan azdır.",
    },
    Body {
        name: "Uranüs",
        kind: Kind::Planet,
        kind_text: "Buz devi",
        parent: Some(SUN),
        radius_km: 25_362.0,
        orbit: Orbit::Planet(6),
        spin: iau(257.311, -15.175, 203.81, -501.1600928),
        look: Look::Uranus,
        color: 0xa3dbe1,
        orbit_color: 0x9fe0e8,
        atmosphere: Some((0xc8f4f8, 0.3)),
        rings: false,
        facts: &[
            ("Çap", "50.724 km"),
            ("Kütle", "14,5 Dünya kütlesi"),
            ("Güneş'e ortalama uzaklık", "2,87 milyar km (19,2 AB)"),
            ("Bir yılı", "84 yıl"),
            ("Kendi çevresinde dönüş", "17 sa 14 dk (ters yönde)"),
            ("Eksen eğikliği", "98°"),
            ("Uydu sayısı", "29"),
            ("Bulut tepesi sıcaklığı", "−195 °C"),
        ],
        about: "Ekseni neredeyse yörünge düzlemine yatık olduğu için yan yatmış gibi dolanır; kutupları 42 yıl gündüz, 42 yıl gece yaşar. Atmosferindeki metan ona mavi-yeşil rengini verir. 1781'de William Herschel teleskopla keşfetti.",
    },
    Body {
        name: "Neptün",
        kind: Kind::Planet,
        kind_text: "Buz devi",
        parent: Some(SUN),
        radius_km: 24_622.0,
        orbit: Orbit::Planet(7),
        spin: iau(299.36, 43.46, 249.978, 541.1397757),
        look: Look::Neptune,
        color: 0x4369d8,
        orbit_color: 0x6688ee,
        atmosphere: Some((0x9fb8ff, 0.3)),
        rings: false,
        facts: &[
            ("Çap", "49.244 km"),
            ("Kütle", "17,1 Dünya kütlesi"),
            ("Güneş'e ortalama uzaklık", "4,5 milyar km (30,1 AB)"),
            ("Bir yılı", "164,8 yıl"),
            ("Kendi çevresinde dönüş", "16 sa 6 dk"),
            ("Uydu sayısı", "16"),
            ("Bulut tepesi sıcaklığı", "−200 °C"),
        ],
        about: "Güneş'e en uzak gezegen. Çıplak gözle görülmez; varlığı Uranüs'ün yörüngesindeki sapmalardan hesaplandı ve 1846'da bulundu. Güneş Sistemi'nin en hızlı rüzgârları (saatte 2.000 km'yi aşan) burada eser.",
    },
    Body {
        name: "Plüton",
        kind: Kind::Dwarf,
        kind_text: "Cüce gezegen",
        parent: Some(SUN),
        radius_km: 1_188.3,
        orbit: Orbit::Planet(8),
        spin: iau(132.993, -6.163, 302.695, 56.3625225),
        look: Look::Pluto,
        color: 0xc4a684,
        orbit_color: 0xb89c80,
        atmosphere: None,
        rings: false,
        facts: &[
            ("Çap", "2.377 km"),
            ("Kütle", "0,0022 Dünya kütlesi"),
            ("Güneş'e ortalama uzaklık", "5,9 milyar km (39,5 AB)"),
            ("Bir yılı", "248 yıl"),
            ("Kendi çevresinde dönüş", "6,4 gün (ters yönde)"),
            ("Uydu sayısı", "5 (en büyüğü Kharon)"),
            ("Ortalama sıcaklık", "−230 °C"),
        ],
        about: "1930'da keşfedildi, 2006'da cüce gezegen sınıfına alındı. Kuiper Kuşağı'nın en büyük cisimlerinden biridir. New Horizons aracı 2015'te yanından geçerken yüreğe benzeyen buzul ovasını (Tombaugh Bölgesi) görüntüledi.",
    },
    // ---------------------------------------------------------------- uydular
    Body {
        name: "Ay",
        kind: Kind::Moon,
        kind_text: "Dünya'nın doğal uydusu",
        parent: Some(EARTH),
        radius_km: 1_737.4,
        orbit: Orbit::EarthMoon,
        spin: iau(269.9949, 66.5392, 38.3213, 13.17635815),
        look: Look::Moon,
        color: 0x9a9690,
        orbit_color: 0xb8b4ae,
        atmosphere: None,
        rings: false,
        facts: &[
            ("Çap", "3.474 km"),
            ("Kütle", "0,0123 Dünya kütlesi"),
            ("Dünya'ya ortalama uzaklık", "384.400 km"),
            ("Dolanma süresi", "27,3 gün"),
            ("Evrelerin döngüsü", "29,5 gün"),
            ("Kendi çevresinde dönüş", "27,3 gün (Dünya'ya hep aynı yüzü döner)"),
        ],
        about: "Dünya'nın tek doğal uydusu. Dolanma ve dönme süreleri eşit olduğu için Dünya'dan hep aynı yüzü görülür. Koyu lekeler (denizler) eski lav ovalarıdır. 1969–1972 arasında 12 astronot yüzeyinde yürüdü.",
    },
    Body {
        name: "Fobos",
        kind: Kind::Moon,
        kind_text: "Mars'ın uydusu",
        parent: Some(4),
        radius_km: 11.1,
        orbit: Orbit::Circular { a_km: 9_376.0, period: 0.31891, phase: 30.0, incl: 1.1 },
        spin: Spin::Locked,
        look: Look::Potato,
        color: 0x6b5f55,
        orbit_color: 0x9a8a7a,
        atmosphere: None,
        rings: false,
        facts: &[("Boyut", "yaklaşık 27 × 22 × 18 km"), ("Mars'a uzaklık", "9.376 km"), ("Dolanma süresi", "7 sa 39 dk")],
        about: "Mars'ın iki küçük uydusundan büyüğü. Mars'a o kadar yakındır ki gezegenin bir gününden kısa sürede dolanır. Yavaşça yaklaşmaktadır; on milyonlarca yıl içinde parçalanacağı düşünülüyor.",
    },
    Body {
        name: "Deimos",
        kind: Kind::Moon,
        kind_text: "Mars'ın uydusu",
        parent: Some(4),
        radius_km: 6.2,
        orbit: Orbit::Circular { a_km: 23_463.0, period: 1.26244, phase: 200.0, incl: 1.8 },
        spin: Spin::Locked,
        look: Look::Potato,
        color: 0x7a6e62,
        orbit_color: 0x9a8a7a,
        atmosphere: None,
        rings: false,
        facts: &[("Boyut", "yaklaşık 15 × 12 × 11 km"), ("Mars'a uzaklık", "23.463 km"), ("Dolanma süresi", "30 sa 18 dk")],
        about: "Mars'ın küçük ve uzak uydusu. Fobos gibi düzensiz biçimlidir; yakalanmış bir asteroit olabileceği düşünülüyor.",
    },
    Body {
        name: "İo",
        kind: Kind::Moon,
        kind_text: "Jüpiter'in uydusu",
        parent: Some(5),
        radius_km: 1_821.6,
        orbit: Orbit::Circular { a_km: 421_700.0, period: 1.769138, phase: 10.0, incl: 0.04 },
        spin: Spin::Locked,
        look: Look::Io,
        color: 0xe2cf6e,
        orbit_color: 0xc8b47a,
        atmosphere: None,
        rings: false,
        facts: &[("Çap", "3.643 km"), ("Jüpiter'e uzaklık", "421.700 km"), ("Dolanma süresi", "1,77 gün")],
        about: "Güneş Sistemi'nin volkanik olarak en etkin cismi; 400'den fazla etkin yanardağı vardır. Jüpiter'in güçlü kütle çekimi iç kısmını yoğurarak ısıtır.",
    },
    Body {
        name: "Europa",
        kind: Kind::Moon,
        kind_text: "Jüpiter'in uydusu",
        parent: Some(5),
        radius_km: 1_560.8,
        orbit: Orbit::Circular { a_km: 671_034.0, period: 3.551181, phase: 100.0, incl: 0.47 },
        spin: Spin::Locked,
        look: Look::Europa,
        color: 0xdcd2c0,
        orbit_color: 0xc8b47a,
        atmosphere: None,
        rings: false,
        facts: &[("Çap", "3.122 km"), ("Jüpiter'e uzaklık", "671.000 km"), ("Dolanma süresi", "3,55 gün")],
        about: "Buzdan kabuğunun altında Dünya'daki tüm okyanuslardan daha çok sıvı su barındırdığı düşünülüyor; yaşam aranan yerlerin başındadır.",
    },
    Body {
        name: "Ganimed",
        kind: Kind::Moon,
        kind_text: "Jüpiter'in uydusu",
        parent: Some(5),
        radius_km: 2_634.1,
        orbit: Orbit::Circular { a_km: 1_070_412.0, period: 7.154553, phase: 220.0, incl: 0.2 },
        spin: Spin::Locked,
        look: Look::Ganymede,
        color: 0x9a9084,
        orbit_color: 0xc8b47a,
        atmosphere: None,
        rings: false,
        facts: &[("Çap", "5.268 km"), ("Jüpiter'e uzaklık", "1.070.400 km"), ("Dolanma süresi", "7,15 gün")],
        about: "Güneş Sistemi'nin en büyük uydusu; Merkür'den bile büyüktür. Kendi manyetik alanı olan tek uydudur.",
    },
    Body {
        name: "Kallisto",
        kind: Kind::Moon,
        kind_text: "Jüpiter'in uydusu",
        parent: Some(5),
        radius_km: 2_410.3,
        orbit: Orbit::Circular { a_km: 1_882_709.0, period: 16.689018, phase: 300.0, incl: 0.2 },
        spin: Spin::Locked,
        look: Look::Callisto,
        color: 0x5a5046,
        orbit_color: 0xc8b47a,
        atmosphere: None,
        rings: false,
        facts: &[("Çap", "4.821 km"), ("Jüpiter'e uzaklık", "1.882.700 km"), ("Dolanma süresi", "16,7 gün")],
        about: "Güneş Sistemi'nin en çok kraterli yüzeylerinden birine sahiptir; yüzeyi milyarlarca yıldır pek değişmemiştir.",
    },
    Body {
        name: "Enceladus",
        kind: Kind::Moon,
        kind_text: "Satürn'ün uydusu",
        parent: Some(SATURN),
        radius_km: 252.1,
        orbit: Orbit::Circular { a_km: 237_948.0, period: 1.370218, phase: 60.0, incl: 0.0 },
        spin: Spin::Locked,
        look: Look::Enceladus,
        color: 0xeef2f5,
        orbit_color: 0xd8c89a,
        atmosphere: None,
        rings: false,
        facts: &[("Çap", "504 km"), ("Satürn'e uzaklık", "238.000 km"), ("Dolanma süresi", "1,37 gün")],
        about: "Güney kutbundaki çatlaklardan uzaya su buharı ve buz fışkırtır; kabuğunun altında tuzlu bir okyanus vardır. Bembeyaz yüzeyi Güneş Sistemi'nin en parlaklarındandır.",
    },
    Body {
        name: "Titan",
        kind: Kind::Moon,
        kind_text: "Satürn'ün uydusu",
        parent: Some(SATURN),
        radius_km: 2_574.7,
        orbit: Orbit::Circular { a_km: 1_221_870.0, period: 15.945421, phase: 150.0, incl: 0.33 },
        spin: Spin::Locked,
        look: Look::Titan,
        color: 0xd9a03f,
        orbit_color: 0xd8c89a,
        atmosphere: Some((0xf0c070, 0.6)),
        rings: false,
        facts: &[("Çap", "5.150 km"), ("Satürn'e uzaklık", "1.221.900 km"), ("Dolanma süresi", "15,9 gün")],
        about: "Kalın bir atmosferi olan tek uydu. Yüzeyinde sıvı metan ve etandan göller ve nehirler bulunur. Huygens aracı 2005'te yüzeyine indi.",
    },
    Body {
        name: "Titania",
        kind: Kind::Moon,
        kind_text: "Uranüs'ün uydusu",
        parent: Some(7),
        radius_km: 788.4,
        orbit: Orbit::Circular { a_km: 435_910.0, period: 8.705872, phase: 40.0, incl: 0.08 },
        spin: Spin::Locked,
        look: Look::IcyGrey,
        color: 0x9c958c,
        orbit_color: 0x9fd0d8,
        atmosphere: None,
        rings: false,
        facts: &[("Çap", "1.578 km"), ("Uranüs'e uzaklık", "435.900 km"), ("Dolanma süresi", "8,7 gün")],
        about: "Uranüs'ün en büyük uydusu; yüzeyinde büyük kanyonlar ve fay çizgileri vardır.",
    },
    Body {
        name: "Triton",
        kind: Kind::Moon,
        kind_text: "Neptün'ün uydusu",
        parent: Some(8),
        radius_km: 1_353.4,
        orbit: Orbit::Circular { a_km: 354_759.0, period: -5.876854, phase: 250.0, incl: 23.0 },
        spin: Spin::Locked,
        look: Look::Triton,
        color: 0xd2b8a8,
        orbit_color: 0x8aa0e8,
        atmosphere: None,
        rings: false,
        facts: &[("Çap", "2.707 km"), ("Neptün'e uzaklık", "354.800 km"), ("Dolanma süresi", "5,9 gün (ters yönde)")],
        about: "Neptün'ün en büyük uydusu ve gezegeninin dönüşüne ters yönde dolanan tek büyük uydu; büyük olasılıkla Kuiper Kuşağı'ndan yakalanmıştır. Azot gayzerleri vardır.",
    },
    Body {
        name: "Kharon",
        kind: Kind::Moon,
        kind_text: "Plüton'un uydusu",
        parent: Some(9),
        radius_km: 606.0,
        orbit: Orbit::Circular { a_km: 19_591.0, period: 6.387221, phase: 0.0, incl: 0.0 },
        spin: Spin::Locked,
        look: Look::Charon,
        color: 0x8e8882,
        orbit_color: 0xb89c80,
        atmosphere: None,
        rings: false,
        facts: &[("Çap", "1.212 km"), ("Plüton'a uzaklık", "19.591 km"), ("Dolanma süresi", "6,4 gün")],
        about: "Plüton'un en büyük uydusu; Plüton'un yarısı kadar büyüktür. İkisi de birbirine hep aynı yüzünü döner.",
    },
];

/// Bir cismin uydularının sırası.
pub fn moons_of(i: usize) -> Vec<usize> {
    (0..BODIES.len()).filter(|&k| BODIES[k].kind == Kind::Moon && BODIES[k].parent == Some(i)).collect()
}

/// Gezegenin yörünge öğeleri (Güneş ve uydular için yok).
pub fn elements(i: usize) -> Option<&'static crate::astro::Elements> {
    match BODIES[i].orbit {
        Orbit::Planet(k) => Some(&PLANET_ELEMENTS[k]),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uydular_ana_gezegene_bagli() {
        assert_eq!(moons_of(EARTH), vec![MOON]);
        assert_eq!(moons_of(5).len(), 4);
        for b in BODIES.iter() {
            if b.kind == Kind::Moon {
                assert!(b.parent.is_some_and(|p| BODIES[p].kind != Kind::Moon), "{}", b.name);
            }
        }
    }
}
