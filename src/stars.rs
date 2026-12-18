//! Güneş'e yakın ve tanınmış yıldızlar ile bilinen gezegenleri (ötegezegenler).
//!
//! Konumlar J2000 sağ açıklık / dik açıklık ve uzaklıktan hesaplanır; özhareket
//! yok sayılır. Gezegen değerleri NASA Ötegezegen Arşivi'nden yuvarlanmıştır;
//! dikine hız yöntemiyle bulunanlarda kütle "en az" değerdir.

use crate::astro::eq_to_ecl;
use crate::math::V3;
use crate::scene::REAL_UNITS_PER_AU;

/// Bir ışık yılı (AB)
pub const LY_AU: f64 = 63_241.077;
/// Bir ışık yılı (sahne birimi)
pub const LY: f64 = LY_AU * REAL_UNITS_PER_AU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// Dikine hız: yıldızın sallantısı (kütle "en az")
    Rv,
    /// Geçiş: gezegen yıldızın önünden geçerken ışığın azalması
    Transit,
    /// Doğrudan görüntüleme
    Image,
}

impl Method {
    pub fn text(self) -> &'static str {
        match self {
            Method::Rv => "dikine hız (yıldızın sallantısı)",
            Method::Transit => "geçiş (yıldızın önünden geçme)",
            Method::Image => "doğrudan görüntüleme",
        }
    }
}

pub struct Exo {
    pub name: &'static str,
    /// Kütle (Dünya = 1)
    pub mass: f64,
    /// Yarıçap (Dünya = 1); 0 bilinmiyor demek
    pub radius: f64,
    /// Yörünge yarıçapı (AB)
    pub a_au: f64,
    /// Bir yılı (gün)
    pub period_d: f64,
    pub year: u16,
    pub method: Method,
    /// Yıldızının yaşanabilir bölgesinde (sıvı su bulunabilecek uzaklıkta)
    pub habitable: bool,
    /// Varlığı doğrulandı mı (yoksa aday)
    pub confirmed: bool,
    pub note: &'static str,
}

const fn p(name: &'static str, mass: f64, radius: f64, a_au: f64, period_d: f64, year: u16, method: Method, habitable: bool) -> Exo {
    Exo { name, mass, radius, a_au, period_d, year, method, habitable, confirmed: true, note: "" }
}

const fn cand(name: &'static str, mass: f64, a_au: f64, period_d: f64, year: u16, method: Method, habitable: bool) -> Exo {
    Exo { name, mass, radius: 0.0, a_au, period_d, year, method, habitable, confirmed: false, note: "" }
}

const fn noted(e: Exo, note: &'static str) -> Exo {
    Exo { note, ..e }
}

pub struct NearStar {
    pub name: &'static str,
    /// Sağ açıklık ve dik açıklık (J2000, derece)
    pub ra: f64,
    pub dec: f64,
    pub dist_ly: f64,
    pub spectral: &'static str,
    pub constellation: &'static str,
    /// Yüzey sıcaklığı (K)
    pub temp_k: f64,
    /// Güneş = 1
    pub mass: f64,
    pub radius: f64,
    pub lum: f64,
    pub about: &'static str,
    pub planets: &'static [Exo],
}

use Method::{Image, Rv, Transit};

pub static STARS: [NearStar; 42] = [
    NearStar {
        name: "Proxima Kentauri",
        ra: 217.429,
        dec: -62.680,
        dist_ly: 4.246,
        spectral: "M5,5 kırmızı cüce",
        constellation: "Erboğa",
        temp_k: 3042.0,
        mass: 0.122,
        radius: 0.154,
        lum: 0.0017,
        about: "Güneş'e en yakın yıldız. Alfa Kentauri A ve B ile birlikte üçlü bir sistem oluşturur. Çıplak gözle görülemeyecek kadar sönüktür ve sık sık güçlü parlamalar yapar.",
        planets: &[
            p("Proxima d", 0.26, 0.0, 0.0289, 5.12, 2022, Rv, false),
            noted(p("Proxima b", 1.07, 0.0, 0.0485, 11.19, 2016, Rv, true), "Güneş Sistemi dışındaki en yakın gezegen."),
        ],
    },
    NearStar {
        name: "Alfa Kentauri A",
        ra: 219.902,
        dec: -60.834,
        dist_ly: 4.37,
        spectral: "G2 sarı cüce (Güneş benzeri)",
        constellation: "Erboğa",
        temp_k: 5790.0,
        mass: 1.08,
        radius: 1.22,
        lum: 1.52,
        about: "Gökyüzünün en parlak üçüncü yıldızı. Çıplak gözle tek bir yıldız gibi görünen Alfa Kentauri, aslında A ve B'den oluşan bir çifttir. İkisi yaklaşık 80 yılda bir ortak bir nokta çevresinde dolanır.",
        planets: &[noted(cand("Alfa Kentauri Ab", 90.0, 1.6, 750.0, 2025, Image, true), "James Webb teleskobunun 2025'te gördüğü, Satürn kütlesinde olabilecek bir aday; doğrulanması bekleniyor.")],
    },
    NearStar {
        name: "Alfa Kentauri B",
        ra: 219.896,
        dec: -60.838,
        dist_ly: 4.37,
        spectral: "K1 turuncu cüce",
        constellation: "Erboğa",
        temp_k: 5260.0,
        mass: 0.91,
        radius: 0.86,
        lum: 0.50,
        about: "Alfa Kentauri A'nın eşi. İki yıldız arasındaki uzaklık, Güneş ile Uranüs arasındaki uzaklık kadardır (yaklaşık 23 AB).",
        planets: &[],
    },
    NearStar {
        name: "Barnard Yıldızı",
        ra: 269.452,
        dec: 4.693,
        dist_ly: 5.96,
        spectral: "M4 kırmızı cüce",
        constellation: "Yılancı",
        temp_k: 3195.0,
        mass: 0.16,
        radius: 0.19,
        lum: 0.0035,
        about: "Gökyüzünde konumu en hızlı değişen yıldız: her yıl Ay'ın görünen çapının yaklaşık yarısı kadar kayar. Yaklaşık 10 milyar yaşında, çok yaşlı bir yıldızdır. 2024–2025'te dört küçük gezegeni bulundu.",
        planets: &[
            p("Barnard d", 0.26, 0.0, 0.0188, 2.34, 2025, Rv, false),
            p("Barnard b", 0.30, 0.0, 0.0229, 3.15, 2024, Rv, false),
            p("Barnard c", 0.34, 0.0, 0.0274, 4.12, 2025, Rv, false),
            p("Barnard e", 0.19, 0.0, 0.0381, 6.74, 2025, Rv, false),
        ],
    },
    NearStar {
        name: "Wolf 359",
        ra: 164.120,
        dec: 7.015,
        dist_ly: 7.86,
        spectral: "M6 kırmızı cüce",
        constellation: "Aslan",
        temp_k: 2800.0,
        mass: 0.11,
        radius: 0.14,
        lum: 0.0011,
        about: "Bilinen en küçük ve en sönük yıldızlardan biri; Güneş'ten yaklaşık 900 kat daha az ışık yayar. Bilimkurgu öykülerinde sık geçer.",
        planets: &[],
    },
    NearStar {
        name: "Lalande 21185",
        ra: 165.835,
        dec: 35.970,
        dist_ly: 8.31,
        spectral: "M2 kırmızı cüce",
        constellation: "Büyük Ayı",
        temp_k: 3550.0,
        mass: 0.39,
        radius: 0.39,
        lum: 0.021,
        about: "Kuzey gökyüzündeki en parlak kırmızı cüce; yine de çıplak gözle görülemez, dürbünle seçilebilir.",
        planets: &[p("Lalande 21185 b", 2.7, 0.0, 0.079, 12.95, 2019, Rv, false), p("Lalande 21185 c", 14.0, 0.0, 2.94, 2946.0, 2021, Rv, false)],
    },
    NearStar {
        name: "Sirius",
        ra: 101.287,
        dec: -16.716,
        dist_ly: 8.60,
        spectral: "A1 beyaz yıldız",
        constellation: "Büyük Köpek",
        temp_k: 9940.0,
        mass: 2.06,
        radius: 1.71,
        lum: 25.4,
        about: "Gece gökyüzünün en parlak yıldızı; Türkçede Akyıldız da denir. Dünya büyüklüğünde bir beyaz cüce olan Sirius B adlı küçük bir eşi vardır.",
        planets: &[],
    },
    NearStar {
        name: "Luyten 726-8",
        ra: 24.756,
        dec: -17.950,
        dist_ly: 8.73,
        spectral: "M5,5 kırmızı cüce çifti",
        constellation: "Balina",
        temp_k: 2670.0,
        mass: 0.10,
        radius: 0.14,
        lum: 0.0009,
        about: "İki kırmızı cüceden oluşan çift. B bileşeni UV Ceti, birdenbire parlayan yıldızlar sınıfına adını vermiştir.",
        planets: &[],
    },
    NearStar {
        name: "Ross 154",
        ra: 282.455,
        dec: -23.836,
        dist_ly: 9.70,
        spectral: "M3,5 kırmızı cüce",
        constellation: "Yay",
        temp_k: 3240.0,
        mass: 0.18,
        radius: 0.20,
        lum: 0.0038,
        about: "Yay takımyıldızında, ara sıra parlama yapan genç bir kırmızı cüce.",
        planets: &[],
    },
    NearStar {
        name: "Ross 248",
        ra: 355.480,
        dec: 44.170,
        dist_ly: 10.3,
        spectral: "M6 kırmızı cüce",
        constellation: "Andromeda",
        temp_k: 2800.0,
        mass: 0.14,
        radius: 0.16,
        lum: 0.0018,
        about: "Bize doğru yaklaşıyor: yaklaşık 36.000 yıl sonra Güneş'e en yakın yıldız olacak.",
        planets: &[],
    },
    NearStar {
        name: "Epsilon Eridani",
        ra: 53.233,
        dec: -9.458,
        dist_ly: 10.5,
        spectral: "K2 turuncu cüce",
        constellation: "Irmak",
        temp_k: 5080.0,
        mass: 0.82,
        radius: 0.74,
        lum: 0.34,
        about: "Güneş'ten çok daha genç (yaklaşık 400–800 milyon yaşında), Güneş'e benzer bir yıldız. Çevresinde Kuiper Kuşağı'na benzeyen toz kuşakları vardır. Çıplak gözle görülebilir.",
        planets: &[p("Epsilon Eridani b", 200.0, 0.0, 3.5, 2700.0, 2000, Rv, false)],
    },
    NearStar {
        name: "Lacaille 9352",
        ra: 346.466,
        dec: -35.853,
        dist_ly: 10.7,
        spectral: "M0,5 kırmızı cüce",
        constellation: "Güney Balığı",
        temp_k: 3670.0,
        mass: 0.48,
        radius: 0.47,
        lum: 0.037,
        about: "Güney gökyüzünde, çıplak gözle zor seçilen bir kırmızı cüce. 2020'de çevresinde iki süper Dünya bulundu.",
        planets: &[p("Gliese 887 b", 4.2, 0.0, 0.068, 9.26, 2020, Rv, false), p("Gliese 887 c", 7.6, 0.0, 0.12, 21.8, 2020, Rv, false)],
    },
    NearStar {
        name: "Ross 128",
        ra: 176.935,
        dec: 0.804,
        dist_ly: 11.0,
        spectral: "M4 kırmızı cüce",
        constellation: "Başak",
        temp_k: 3190.0,
        mass: 0.17,
        radius: 0.20,
        lum: 0.0036,
        about: "Az parlama yapan sakin bir kırmızı cüce; bu, gezegeninde yaşam koşulları bakımından umut verir. Bize yaklaşmaktadır.",
        planets: &[p("Ross 128 b", 1.4, 0.0, 0.0496, 9.87, 2017, Rv, true)],
    },
    NearStar {
        name: "61 Kuğu",
        ra: 316.725,
        dec: 38.749,
        dist_ly: 11.4,
        spectral: "K5 turuncu cüce çifti",
        constellation: "Kuğu",
        temp_k: 4400.0,
        mass: 0.70,
        radius: 0.67,
        lum: 0.15,
        about: "Uzaklığı ölçülen ilk yıldız (Friedrich Bessel, 1838). Çıplak gözle görülebilen sönük bir çift yıldızdır.",
        planets: &[],
    },
    NearStar {
        name: "Procyon",
        ra: 114.825,
        dec: 5.225,
        dist_ly: 11.46,
        spectral: "F5 sarımsı beyaz yıldız",
        constellation: "Küçük Köpek",
        temp_k: 6530.0,
        mass: 1.50,
        radius: 2.05,
        lum: 6.9,
        about: "Küçük Köpek takımyıldızının en parlak yıldızı ve Kış Üçgeni'nin köşelerinden biri. Sirius gibi bir beyaz cüce eşi vardır.",
        planets: &[],
    },
    NearStar {
        name: "Groombridge 34",
        ra: 4.595,
        dec: 44.023,
        dist_ly: 11.6,
        spectral: "M1,5 kırmızı cüce çifti",
        constellation: "Andromeda",
        temp_k: 3600.0,
        mass: 0.38,
        radius: 0.39,
        lum: 0.022,
        about: "Andromeda takımyıldızında iki kırmızı cüceden oluşan bir çift; gezegenler parlak olan A yıldızının çevresindedir.",
        planets: &[p("Gliese 15 A b", 3.0, 0.0, 0.072, 11.44, 2014, Rv, false), p("Gliese 15 A c", 36.0, 0.0, 5.4, 7600.0, 2018, Rv, false)],
    },
    NearStar {
        name: "Epsilon Indi",
        ra: 330.840,
        dec: -56.786,
        dist_ly: 11.87,
        spectral: "K5 turuncu cüce",
        constellation: "Hintli",
        temp_k: 4650.0,
        mass: 0.76,
        radius: 0.71,
        lum: 0.22,
        about: "İki kahverengi cüce eşi olan turuncu bir cüce. 2024'te James Webb teleskobu gezegenini doğrudan görüntüledi.",
        planets: &[noted(p("Epsilon Indi Ab", 2000.0, 0.0, 28.0, 73_000.0, 2018, Image, false), "Doğrudan fotoğrafı çekilen, bilinen en soğuk gezegenlerden biri.")],
    },
    NearStar {
        name: "Tau Ceti",
        ra: 26.017,
        dec: -15.938,
        dist_ly: 11.9,
        spectral: "G8 sarı cüce",
        constellation: "Balina",
        temp_k: 5340.0,
        mass: 0.78,
        radius: 0.79,
        lum: 0.52,
        about: "Güneş'e benzeyen en yakın tek yıldızlardan biri; çıplak gözle görülebilir. Çevresinde dört aday gezegen bildirildi ama henüz doğrulanmadı.",
        planets: &[
            cand("Tau Ceti g", 1.75, 0.133, 20.0, 2017, Rv, false),
            cand("Tau Ceti h", 1.83, 0.243, 49.4, 2017, Rv, false),
            cand("Tau Ceti e", 3.9, 0.538, 162.9, 2017, Rv, true),
            cand("Tau Ceti f", 3.9, 1.33, 636.0, 2017, Rv, true),
        ],
    },
    NearStar {
        name: "Gliese 1061",
        ra: 53.999,
        dec: -44.513,
        dist_ly: 12.0,
        spectral: "M5,5 kırmızı cüce",
        constellation: "Saat",
        temp_k: 2950.0,
        mass: 0.12,
        radius: 0.16,
        lum: 0.0016,
        about: "2019'da üç gezegeni bulunan küçük bir kırmızı cüce; iki gezegeni yaşanabilir bölgededir.",
        planets: &[
            p("Gliese 1061 b", 1.4, 0.0, 0.021, 3.20, 2019, Rv, false),
            p("Gliese 1061 c", 1.75, 0.0, 0.035, 6.69, 2019, Rv, true),
            p("Gliese 1061 d", 1.68, 0.0, 0.054, 13.03, 2019, Rv, true),
        ],
    },
    NearStar {
        name: "YZ Ceti",
        ra: 18.128,
        dec: -16.998,
        dist_ly: 12.1,
        spectral: "M4,5 kırmızı cüce",
        constellation: "Balina",
        temp_k: 3150.0,
        mass: 0.13,
        radius: 0.16,
        lum: 0.0022,
        about: "Üç küçük gezegeni yıldızına çok yakın döner. 2023'te yıldızdan gelen radyo sinyallerinin gezegenin manyetik alanıyla ilgili olabileceği bildirildi.",
        planets: &[
            p("YZ Ceti b", 0.70, 0.0, 0.016, 2.02, 2017, Rv, false),
            p("YZ Ceti c", 1.14, 0.0, 0.021, 3.06, 2017, Rv, false),
            p("YZ Ceti d", 1.09, 0.0, 0.028, 4.66, 2017, Rv, false),
        ],
    },
    NearStar {
        name: "Luyten Yıldızı",
        ra: 111.852,
        dec: 5.226,
        dist_ly: 12.35,
        spectral: "M3,5 kırmızı cüce",
        constellation: "Küçük Köpek",
        temp_k: 3380.0,
        mass: 0.29,
        radius: 0.31,
        lum: 0.0088,
        about: "2017'de yaşanabilir bölgede bir süper Dünya bulundu. Aynı yıl bu yıldıza müzik içeren bir radyo mesajı gönderildi; yanıt gelecekse en erken 2042'de gelebilir.",
        planets: &[p("Luyten c", 1.2, 0.0, 0.036, 4.72, 2017, Rv, false), p("Luyten b", 2.9, 0.0, 0.091, 18.65, 2017, Rv, true)],
    },
    NearStar {
        name: "Teegarden Yıldızı",
        ra: 43.254,
        dec: 16.881,
        dist_ly: 12.5,
        spectral: "M7 kırmızı cüce",
        constellation: "Koç",
        temp_k: 2900.0,
        mass: 0.097,
        radius: 0.12,
        lum: 0.00073,
        about: "O kadar sönük ki ancak 2003'te fark edildi. Gezegeni b, kütlesi Dünya'ya en çok benzeyen ötegezegenlerden biridir.",
        planets: &[
            p("Teegarden b", 1.05, 0.0, 0.0259, 4.91, 2019, Rv, true),
            p("Teegarden c", 1.11, 0.0, 0.0455, 11.4, 2019, Rv, true),
            p("Teegarden d", 0.82, 0.0, 0.0791, 26.1, 2024, Rv, false),
        ],
    },
    NearStar {
        name: "Kapteyn Yıldızı",
        ra: 77.919,
        dec: -45.018,
        dist_ly: 12.83,
        spectral: "M1 kırmızı alt cüce",
        constellation: "Ressam",
        temp_k: 3550.0,
        mass: 0.27,
        radius: 0.29,
        lum: 0.012,
        about: "Samanyolu'nun halesinden gelen, yaklaşık 11 milyar yaşında çok yaşlı bir yıldız. Güneş'e göre saniyede yaklaşık 245 km hızla hareket eder.",
        planets: &[],
    },
    NearStar {
        name: "Wolf 1061",
        ra: 247.575,
        dec: -12.666,
        dist_ly: 14.0,
        spectral: "M3 kırmızı cüce",
        constellation: "Yılancı",
        temp_k: 3340.0,
        mass: 0.29,
        radius: 0.31,
        lum: 0.010,
        about: "Üç gezegenli bir kırmızı cüce; ortadaki gezegen c yaşanabilir bölgenin iç kenarındadır.",
        planets: &[
            p("Wolf 1061 b", 1.9, 0.0, 0.037, 4.89, 2015, Rv, false),
            p("Wolf 1061 c", 3.4, 0.0, 0.089, 17.87, 2015, Rv, true),
            p("Wolf 1061 d", 7.7, 0.0, 0.47, 217.0, 2015, Rv, false),
        ],
    },
    NearStar {
        name: "Gliese 876",
        ra: 343.320,
        dec: -14.264,
        dist_ly: 15.2,
        spectral: "M4 kırmızı cüce",
        constellation: "Kova",
        temp_k: 3350.0,
        mass: 0.37,
        radius: 0.38,
        lum: 0.013,
        about: "Bir kırmızı cüce çevresinde bulunan ilk gezegen (1998) burada. b ve c gezegenlerinin yılları 2'ye 1 oranında birbirine bağlıdır (yörünge rezonansı).",
        planets: &[
            p("Gliese 876 d", 6.8, 0.0, 0.021, 1.94, 2005, Rv, false),
            p("Gliese 876 c", 226.0, 0.0, 0.13, 30.1, 2001, Rv, false),
            noted(p("Gliese 876 b", 723.0, 0.0, 0.21, 61.1, 1998, Rv, false), "Bir kırmızı cüce çevresinde bulunan ilk gezegen."),
            p("Gliese 876 e", 14.6, 0.0, 0.33, 124.0, 2010, Rv, false),
        ],
    },
    NearStar {
        name: "Altair",
        ra: 297.696,
        dec: 8.868,
        dist_ly: 16.7,
        spectral: "A7 beyaz yıldız",
        constellation: "Kartal",
        temp_k: 7700.0,
        mass: 1.86,
        radius: 2.0,
        lum: 10.6,
        about: "Kartal takımyıldızının en parlak yıldızı ve Yaz Üçgeni'nin bir köşesi. Kendi çevresinde yaklaşık 9 saatte bir döndüğü için basık bir biçimi vardır.",
        planets: &[],
    },
    NearStar {
        name: "Gliese 581",
        ra: 229.862,
        dec: -7.722,
        dist_ly: 20.5,
        spectral: "M3 kırmızı cüce",
        constellation: "Terazi",
        temp_k: 3480.0,
        mass: 0.31,
        radius: 0.30,
        lum: 0.012,
        about: "Gezegen araştırmalarının ünlü yıldızı. Yaşanabilir bölgede olduğu sanılan iki gezegenin (g ve d) sonradan yıldızın kendi etkinliğinden kaynaklanan yanılgı olduğu anlaşıldı.",
        planets: &[
            p("Gliese 581 e", 1.7, 0.0, 0.028, 3.15, 2009, Rv, false),
            p("Gliese 581 b", 15.8, 0.0, 0.041, 5.37, 2005, Rv, false),
            p("Gliese 581 c", 5.5, 0.0, 0.073, 12.9, 2007, Rv, false),
        ],
    },
    NearStar {
        name: "Gliese 667 C",
        ra: 259.745,
        dec: -34.997,
        dist_ly: 23.6,
        spectral: "M1,5 kırmızı cüce",
        constellation: "Akrep",
        temp_k: 3350.0,
        mass: 0.33,
        radius: 0.42,
        lum: 0.014,
        about: "Üçlü bir yıldız sisteminin en küçük üyesi. Yaşanabilir bölgedeki c gezegeninin gökyüzünde iki turuncu 'güneş' daha parlar.",
        planets: &[p("Gliese 667 C b", 5.6, 0.0, 0.050, 7.2, 2009, Rv, false), p("Gliese 667 C c", 3.8, 0.0, 0.125, 28.1, 2011, Rv, true)],
    },
    NearStar {
        name: "Vega",
        ra: 279.235,
        dec: 38.784,
        dist_ly: 25.0,
        spectral: "A0 beyaz yıldız",
        constellation: "Çalgı",
        temp_k: 9600.0,
        mass: 2.1,
        radius: 2.36,
        lum: 40.0,
        about: "Çalgı takımyıldızının en parlak yıldızı ve Yaz Üçgeni'nin bir köşesi. Yaklaşık 12.000 yıl sonra Dünya'nın kutup yıldızı olacak. Uzun süre parlaklık ölçeğinin sıfır noktası olarak kullanıldı.",
        planets: &[],
    },
    NearStar {
        name: "Fomalhaut",
        ra: 344.413,
        dec: -29.622,
        dist_ly: 25.1,
        spectral: "A3 beyaz yıldız",
        constellation: "Güney Balığı",
        temp_k: 8590.0,
        mass: 1.92,
        radius: 1.84,
        lum: 16.6,
        about: "Güney Balığı'nın en parlak yıldızı; çevresinde geniş bir toz halkası vardır. Önce gezegen sanılan 'Fomalhaut b'nin dağılan bir toz bulutu olduğu anlaşıldı.",
        planets: &[],
    },
    NearStar {
        name: "Pollux",
        ra: 116.329,
        dec: 28.026,
        dist_ly: 33.8,
        spectral: "K0 turuncu dev",
        constellation: "İkizler",
        temp_k: 4590.0,
        mass: 1.9,
        radius: 8.8,
        lum: 43.0,
        about: "İkizler takımyıldızının en parlak yıldızı. Bir dev yıldızın çevresinde bulunan ilk gezegenlerden biri buradadır.",
        planets: &[p("Pollux b", 730.0, 0.0, 1.64, 589.6, 2006, Rv, false)],
    },
    NearStar {
        name: "Arktürüs",
        ra: 213.915,
        dec: 19.182,
        dist_ly: 36.7,
        spectral: "K1,5 turuncu dev",
        constellation: "Çoban",
        temp_k: 4290.0,
        mass: 1.1,
        radius: 25.4,
        lum: 170.0,
        about: "Kuzey gökyüzünün en parlak yıldızı. Güneş'in birkaç milyar yıl sonra dönüşeceği dev yıldıza benzer.",
        planets: &[],
    },
    NearStar {
        name: "TRAPPIST-1",
        ra: 346.622,
        dec: -5.041,
        dist_ly: 40.7,
        spectral: "M8 çok soğuk kırmızı cüce",
        constellation: "Kova",
        temp_k: 2566.0,
        mass: 0.090,
        radius: 0.119,
        lum: 0.00055,
        about: "Jüpiter'den biraz büyük, çok soğuk bir yıldız. Dünya büyüklüğündeki yedi gezegeninin hepsi, Merkür'ün Güneş'e uzaklığından çok daha yakında döner; üçü yaşanabilir bölgededir.",
        planets: &[
            p("TRAPPIST-1 b", 1.37, 1.12, 0.0115, 1.51, 2016, Transit, false),
            p("TRAPPIST-1 c", 1.31, 1.10, 0.0158, 2.42, 2016, Transit, false),
            p("TRAPPIST-1 d", 0.39, 0.79, 0.0223, 4.05, 2016, Transit, false),
            p("TRAPPIST-1 e", 0.69, 0.92, 0.0293, 6.10, 2017, Transit, true),
            p("TRAPPIST-1 f", 1.04, 1.05, 0.0385, 9.21, 2017, Transit, true),
            p("TRAPPIST-1 g", 1.32, 1.13, 0.0469, 12.35, 2017, Transit, true),
            p("TRAPPIST-1 h", 0.33, 0.76, 0.0619, 18.77, 2017, Transit, false),
        ],
    },
    NearStar {
        name: "55 Yengeç",
        ra: 133.149,
        dec: 28.330,
        dist_ly: 41.0,
        spectral: "G8 sarı cüce",
        constellation: "Yengeç",
        temp_k: 5200.0,
        mass: 0.91,
        radius: 0.94,
        lum: 0.58,
        about: "Beş gezegenli bir sistem. En içteki 55 Yengeç e, yüzeyi erimiş kayalardan (lav) oluşabilecek kadar sıcak bir süper Dünya'dır.",
        planets: &[
            noted(p("55 Yengeç e", 8.0, 1.88, 0.0154, 0.737, 2004, Transit, false), "Yılı 18 saatten kısa; yüzeyi lav denizleriyle kaplı olabilir."),
            p("55 Yengeç b", 264.0, 0.0, 0.115, 14.65, 1996, Rv, false),
            p("55 Yengeç c", 54.0, 0.0, 0.24, 44.4, 2004, Rv, false),
            p("55 Yengeç f", 47.0, 0.0, 0.77, 260.0, 2007, Rv, true),
            p("55 Yengeç d", 1240.0, 0.0, 5.9, 4800.0, 2002, Rv, false),
        ],
    },
    NearStar {
        name: "51 Pegasi",
        ra: 344.367,
        dec: 20.769,
        dist_ly: 50.6,
        spectral: "G2 sarı yıldız (Güneş benzeri)",
        constellation: "Kanatlı At",
        temp_k: 5790.0,
        mass: 1.1,
        radius: 1.15,
        lum: 1.36,
        about: "Güneş benzeri bir yıldızın çevresindeki ilk gezegen 1995'te burada bulundu. Keşfi yapan Michel Mayor ile Didier Queloz 2019 Nobel Fizik Ödülü'nü aldı.",
        planets: &[noted(p("51 Pegasi b", 146.0, 0.0, 0.052, 4.23, 1995, Rv, false), "Bulunan ilk 'sıcak Jüpiter': Jüpiter gibi bir dev, ama yılı yalnızca 4 gün.")],
    },
    NearStar {
        name: "Kutup Yıldızı",
        ra: 37.955,
        dec: 89.264,
        dist_ly: 433.0,
        spectral: "F7 sarı süperdev",
        constellation: "Küçük Ayı",
        temp_k: 6000.0,
        mass: 5.4,
        radius: 37.5,
        lum: 1260.0,
        about: "Dünya'nın dönme ekseni hemen hemen ona doğru olduğundan gece boyunca yerinden kıpırdamıyor gibi görünür; yön bulmada kullanılır. Aslında üçlü bir yıldız sistemidir.",
        planets: &[],
    },
    NearStar {
        name: "Betelgeuse",
        ra: 88.793,
        dec: 7.407,
        dist_ly: 550.0,
        spectral: "M1 kırmızı süperdev",
        constellation: "Avcı",
        temp_k: 3600.0,
        mass: 17.0,
        radius: 760.0,
        lum: 100_000.0,
        about: "Avcı takımyıldızının omzundaki kırmızı süperdev. Güneş'in yerine konsa Mars'ın yörüngesini aşıp Jüpiter'e yaklaşırdı. Önümüzdeki 100.000 yıl içinde süpernova olarak patlaması bekleniyor.",
        planets: &[],
    },
    NearStar {
        name: "Rigel",
        ra: 78.634,
        dec: -8.202,
        dist_ly: 860.0,
        spectral: "B8 mavi-beyaz süperdev",
        constellation: "Avcı",
        temp_k: 12_100.0,
        mass: 21.0,
        radius: 79.0,
        lum: 120_000.0,
        about: "Avcı takımyıldızının en parlak yıldızı; Güneş'ten yaklaşık 120.000 kat fazla ışık yayar.",
        planets: &[],
    },
    NearStar {
        name: "Deneb",
        ra: 310.358,
        dec: 45.280,
        dist_ly: 2600.0,
        spectral: "A2 beyaz süperdev",
        constellation: "Kuğu",
        temp_k: 8500.0,
        mass: 19.0,
        radius: 200.0,
        lum: 200_000.0,
        about: "Kuğu takımyıldızının kuyruğunda, Yaz Üçgeni'nin en uzak köşesi. Çıplak gözle görülen en uzak yıldızlardan biridir; uzaklığı kesin bilinmiyor (1.500–2.600 ışık yılı).",
        planets: &[],
    },
    NearStar {
        name: "Kepler-186",
        ra: 298.654,
        dec: 43.955,
        dist_ly: 580.0,
        spectral: "M1 kırmızı cüce",
        constellation: "Kuğu",
        temp_k: 3790.0,
        mass: 0.54,
        radius: 0.52,
        lum: 0.055,
        about: "Beş gezegenli bir kırmızı cüce. En dıştaki Kepler-186f, yaşanabilir bölgede bulunan ilk Dünya büyüklüğündeki gezegendir (2014).",
        planets: &[noted(p("Kepler-186 f", 1.5, 1.17, 0.432, 129.9, 2014, Transit, true), "Yaşanabilir bölgede bulunan ilk Dünya büyüklüğündeki gezegen; kütlesi tahminidir.")],
    },
    NearStar {
        name: "Kepler-452",
        ra: 296.004,
        dec: 44.278,
        dist_ly: 1800.0,
        spectral: "G2 sarı cüce (Güneş benzeri)",
        constellation: "Kuğu",
        temp_k: 5760.0,
        mass: 1.04,
        radius: 1.11,
        lum: 1.2,
        about: "Güneş'e çok benzeyen, ondan biraz yaşlı bir yıldız. Gezegeni 385 günde bir dolandığı için 'Dünya'nın kuzeni' diye anıldı.",
        planets: &[noted(p("Kepler-452 b", 5.0, 1.6, 1.05, 384.8, 2015, Transit, true), "Kütlesi tahminidir; varlığı sonradan bazı gökbilimcilerce sorgulandı.")],
    },
    NearStar {
        name: "Kepler-22",
        ra: 289.218,
        dec: 47.884,
        dist_ly: 640.0,
        spectral: "G5 sarı cüce",
        constellation: "Kuğu",
        temp_k: 5520.0,
        mass: 0.97,
        radius: 0.98,
        lum: 0.79,
        about: "Kepler teleskobunun yaşanabilir bölgede doğruladığı ilk gezegen (2011) bu yıldızın çevresindedir.",
        planets: &[noted(p("Kepler-22 b", 9.0, 2.1, 0.85, 289.9, 2011, Transit, true), "Kütlesi tahminidir; okyanuslarla kaplı bir dünya olabilir.")],
    },
];

impl NearStar {
    /// Güneş merkezli konum (sahne birimi, ekliptik).
    pub fn position(&self) -> V3 {
        eq_to_ecl(self.ra, self.dec) * (self.dist_ly * LY)
    }

    /// Yüzey sıcaklığından yaklaşık renk (karacisim).
    pub fn rgb(&self) -> [f32; 3] {
        temp_rgb(self.temp_k)
    }

    pub fn color(&self) -> u32 {
        let c = self.rgb();
        ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | c[2] as u32
    }
}

impl Exo {
    /// Yarıçap (Dünya = 1): bilinmiyorsa kütleden kaba tahmin
    pub fn radius_est(&self) -> f64 {
        if self.radius > 0.0 {
            self.radius
        } else if self.mass < 2.0 {
            self.mass.powf(0.28)
        } else {
            (0.95 * self.mass.powf(0.55)).min(11.2)
        }
    }

    pub fn kind_text(&self) -> &'static str {
        let r = self.radius_est();
        if r < 1.5 {
            "Kayalık gezegen (Dünya büyüklüğünde)"
        } else if r < 2.5 {
            "Süper Dünya"
        } else if r < 7.0 {
            "Neptün benzeri gezegen"
        } else {
            "Gaz devi"
        }
    }

    /// Yıldızından aldığı ışığa göre yaklaşık yüzey sıcaklığı (K), yansıtma %30
    pub fn temp_k(&self, star: &NearStar) -> f64 {
        star.temp_k * (star.radius * 0.004_65 / (2.0 * self.a_au)).sqrt() * 0.915
    }
}

/// Karacisim sıcaklığından yaklaşık RGB (Tanner Helland yaklaşımı).
pub fn temp_rgb(k: f64) -> [f32; 3] {
    let t = k / 100.0;
    let r = if t <= 66.0 { 255.0 } else { 329.7 * (t - 60.0).powf(-0.1332) };
    let g = if t <= 66.0 { 99.47 * t.ln() - 161.12 } else { 288.12 * (t - 60.0).powf(-0.0755) };
    let b = if t >= 66.0 {
        255.0
    } else if t <= 19.0 {
        0.0
    } else {
        138.52 * (t - 10.0).ln() - 305.04
    };
    [r.clamp(0.0, 255.0) as f32, g.clamp(0.0, 255.0) as f32, b.clamp(0.0, 255.0) as f32]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yildiz_yonleri() {
        // Sirius: ekliptiğin güneyinde (enlem ≈ −39,6°)
        let s = STARS.iter().find(|s| s.name == "Sirius").unwrap().position().norm();
        assert!((s.z.asin().to_degrees() + 39.6).abs() < 0.5, "{}", s.z.asin().to_degrees());
        // Kutup Yıldızı: ekliptik kutbundan ≈ 23,4° + 0,7° uzakta
        let p = STARS.iter().find(|s| s.name == "Kutup Yıldızı").unwrap().position().norm();
        assert!((p.z.acos().to_degrees() - 23.4).abs() < 1.2);
        // Alfa Kentauri A ile B arası ≈ 23 AB
        let ab = (STARS[1].position() - STARS[2].position()).len() / REAL_UNITS_PER_AU;
        assert!((10.0..40.0).contains(&ab), "{ab}");
    }

    #[test]
    fn renkler() {
        let red = temp_rgb(3000.0);
        let blue = temp_rgb(12000.0);
        assert!(red[0] > red[2] + 80.0);
        assert!(blue[2] >= blue[0]);
    }
}
