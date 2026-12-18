//! Güneş, gezegenler, Ay ve Plüton'un iç yapısı: katmanlar, kalınlıkları ve
//! kısa açıklamaları. Değerler NASA gezegen bilgi sayfaları ile InSight
//! (Mars), Juno (Jüpiter), Cassini (Satürn), GRAIL ve Apollo sismometreleri
//! (Ay), New Horizons (Plüton) sonuçlarına dayanır; buz devlerinin ve gaz
//! devlerinin çekirdekleri için bugün de kesinleşmemiş modellerin ortalama
//! değerleri kullanılmıştır.

use crate::bodies::BODIES;

pub struct Layer {
    pub name: &'static str,
    /// Katmanın dış sınırı (yarıçap oranı, 0–1)
    pub r: f64,
    pub color: u32,
    /// Merkezden ya da yüzeyden uzaklık bilgisi
    pub depth: &'static str,
    pub about: &'static str,
}

pub struct Structure {
    pub layers: &'static [Layer],
    /// Katmanların ötesine dair not (atmosfer, korona…)
    pub note: &'static str,
}

const fn l(name: &'static str, r: f64, color: u32, depth: &'static str, about: &'static str) -> Layer {
    Layer { name, r, color, depth, about }
}

static SUN: Structure = Structure {
    layers: &[
        l("Çekirdek", 0.25, 0xfff4c2, "0–175.000 km", "Sıcaklık 15 milyon °C. Hidrojen çekirdekleri kaynaşarak helyuma dönüşür; Güneş'in enerjisi burada üretilir."),
        l("Işınım bölgesi", 0.70, 0xffc14a, "175.000–490.000 km", "Enerji ışık olarak yayılır; yoğun madde nedeniyle bir ışık taneciğinin bu bölgeyi geçmesi yüz binlerce yıl sürer."),
        l("Taşınım bölgesi", 0.985, 0xff8a26, "490.000–686.000 km", "Sıcak gaz kaynayan su gibi yükselir, soğuyunca çöker; enerji yüzeye bu akımlarla taşınır."),
        l("Fotosfer", 1.0, 0xffd96e, "yüzey, ~500 km", "Gördüğümüz parlak yüzey, ~5.500 °C. Güneş lekeleri ve tanecikli görünüm buradadır."),
    ],
    note: "Fotosferin üstünde kromosfer ve milyonlarca derece sıcaklıktaki korona bulunur; korona yalnız tam Güneş tutulmasında çıplak gözle görülür.",
};

static MERCURY: Structure = Structure {
    layers: &[
        l("Katı iç çekirdek", 0.41, 0xe8e2d6, "0–~1.000 km", "Demir ve nikelden oluştuğu düşünülür."),
        l("Sıvı dış çekirdek", 0.83, 0xd9a35a, "~1.000–2.020 km", "Gezegenin yarıçapının %83'ü çekirdektir; oranca Güneş Sistemi'nin en büyük çekirdeği. Zayıf manyetik alanı burada oluşur."),
        l("Manto", 0.985, 0xb3593a, "~400 km kalınlık", "Silikat kayaçlar."),
        l("Kabuk", 1.0, 0x8c8478, "~35 km", "Kraterlerle kaplı, soğumayla büzülmüş kayaç yüzey."),
    ],
    note: "Atmosferi yok denecek kadar incedir (ekzosfer).",
};

static VENUS: Structure = Structure {
    layers: &[
        l("Çekirdek", 0.50, 0xe2b060, "0–~3.000 km", "Demir–nikel; Dünya'nınkine benzer ama manyetik alan üretmez."),
        l("Manto", 0.99, 0xb85c3c, "~2.950 km kalınlık", "Sıcak silikat kayaç; volkanizmayı besler."),
        l("Kabuk", 1.0, 0x9a7a52, "~30–50 km", "Volkanik bazalt ovalar; yüzey 465 °C."),
    ],
    note: "Kalın karbondioksit atmosferi (yüzeyde Dünya'nın 92 katı basınç) ve sülfürik asit bulutları sera etkisiyle gezegeni Güneş Sistemi'nin en sıcak yüzeyi yapar.",
};

static EARTH: Structure = Structure {
    layers: &[
        l("İç çekirdek", 0.19, 0xfff0b0, "5.150–6.371 km derinlik", "Katı demir–nikel, ~5.400 °C (Güneş'in yüzeyi kadar sıcak); muazzam basınç onu katı tutar."),
        l("Dış çekirdek", 0.546, 0xf0a040, "2.890–5.150 km", "Sıvı demir–nikel. Akımları Dünya'nın manyetik alanını üretir."),
        l("Alt manto", 0.895, 0xd0603a, "660–2.890 km", "Sıcak, yüksek basınç altında katı ama çok yavaş akabilen kayaç."),
        l("Üst manto", 0.995, 0xa8442e, "~35–660 km", "Üst kısmı (astenosfer) yumuşaktır; levhalar bunun üzerinde kayar."),
        l("Kabuk", 1.0, 0x8a7a62, "5–70 km", "Okyanus altında 5–10 km, kıtalarda 30–70 km. Üzerinde yaşadığımız ince katman."),
    ],
    note: "Kabuk, Dünya'nın yarıçapının yalnız %0,5'i kadardır: bir elmanın kabuğundan da incedir.",
};

static MOON: Structure = Structure {
    layers: &[
        l("İç çekirdek", 0.14, 0xf2e2b0, "0–240 km", "Katı demir."),
        l("Dış çekirdek", 0.19, 0xd9a050, "240–330 km", "Sıvı demir; Apollo sismometreleri ve GRAIL ile bulundu."),
        l("Kısmen erimiş katman", 0.28, 0xc07040, "330–480 km", "Mantonun en alttaki, kısmen erimiş bölümü."),
        l("Manto", 0.974, 0x8a6a5a, "~1.250 km kalınlık", "Silikat kayaç; Ay depremleri burada oluşur."),
        l("Kabuk", 1.0, 0xa8a49c, "~35–45 km", "Açık renkli yaylalar ve koyu bazalt denizleri."),
    ],
    note: "Atmosferi yoktur. Ay'ın iç yapısı Dünya'nınkine benzer ama çekirdeği oranca çok küçüktür.",
};

static MARS: Structure = Structure {
    layers: &[
        l("Çekirdek", 0.54, 0xe0a050, "0–~1.830 km", "Sıvı demir, kükürt ve hafif elementler (InSight ölçümü). Manyetik alan üretmez."),
        l("Manto", 0.985, 0xb0503a, "~1.560 km kalınlık", "Silikat kayaç; dev volkanları (Olympus Mons) beslemiştir."),
        l("Kabuk", 1.0, 0xc2703e, "~25–70 km", "Demir oksitli (paslı) kayaç; kutuplarda su ve karbondioksit buzu."),
    ],
    note: "İnce karbondioksit atmosferi Dünya'nınkinin %1'inden azdır.",
};

static JUPITER: Structure = Structure {
    layers: &[
        l("Seyreltik çekirdek", 0.30, 0xd8c08a, "0–~21.000 km", "Kayaç ve buzun hidrojenle karıştığı bulanık bir çekirdek (Juno ölçümü)."),
        l("Metalik sıvı hidrojen", 0.80, 0x8a96b8, "~21.000–56.000 km", "Basınç hidrojeni metal gibi elektrik ileten sıvıya çevirir; güçlü manyetik alan burada oluşur."),
        l("Sıvı moleküler hidrojen", 0.985, 0xc8a27a, "~56.000–69.000 km", "Hidrojen ve helyum; derinleştikçe gazdan sıvıya kesintisiz geçer, katı yüzey yoktur."),
        l("Bulut katmanı", 1.0, 0xe8d2b0, "üst ~50 km", "Amonyak, amonyum hidrosülfür ve su bulutları; kuşaklar ve Büyük Kırmızı Leke."),
    ],
    note: "Jüpiter'in katı bir yüzeyi yoktur: üzerine inilebilecek bir zemin bulunmaz.",
};

static SATURN: Structure = Structure {
    layers: &[
        l("Seyreltik çekirdek", 0.30, 0xd8c08a, "0–~17.000 km", "Kayaç ve buz; halkalardaki dalgalardan çıkarıldığına göre bulanık ve geniştir."),
        l("Metalik sıvı hidrojen", 0.55, 0x8a96b8, "~17.000–32.000 km", "Elektrik ileten sıvı hidrojen; manyetik alanı üretir."),
        l("Sıvı moleküler hidrojen", 0.985, 0xd8c090, "~32.000–57.000 km", "Hidrojen ve helyum; helyum damlaları derinlere \"yağar\"."),
        l("Bulut katmanı", 1.0, 0xf0e0b8, "üst ~100 km", "Amonyak bulutları; kuzey kutbunda altıgen biçimli rüzgâr akımı."),
    ],
    note: "Ortalama yoğunluğu sudan azdır: yeterince büyük bir havuzda yüzerdi.",
};

static URANUS: Structure = Structure {
    layers: &[
        l("Kayaç çekirdek", 0.20, 0xb89a70, "0–~5.000 km", "Kayaç ve demir; Dünya kütlesinin yarısı kadar."),
        l("Buzlu manto", 0.75, 0x4aa8c0, "~5.000–19.000 km", "Su, amonyak ve metandan oluşan sıcak, yoğun akışkan (\"buz\" diye anılır)."),
        l("Hidrojen–helyum zarfı", 1.0, 0x9fe0e8, "~19.000–25.400 km", "Metan, kırmızı ışığı soğurarak gezegene mavi-yeşil rengini verir."),
    ],
    note: "Uranüs ve Neptün'e \"buz devi\" denir: kütlelerinin çoğu bu buzlu manto katmanındadır.",
};

static NEPTUNE: Structure = Structure {
    layers: &[
        l("Kayaç çekirdek", 0.25, 0xb89a70, "0–~6.000 km", "Kayaç ve demir; Dünya kütlesi kadar."),
        l("Buzlu manto", 0.85, 0x3060c0, "~6.000–21.000 km", "Su, amonyak ve metan; derinlerde elmas yağmuru olabileceği düşünülür."),
        l("Hidrojen–helyum zarfı", 1.0, 0x6a9ef0, "~21.000–24.600 km", "Güneş Sistemi'nin en hızlı rüzgârları (2.000 km/sa)."),
    ],
    note: "İç ısısı Güneş'ten aldığının iki katından fazla enerji yayar.",
};

static PLUTO: Structure = Structure {
    layers: &[
        l("Kayaç çekirdek", 0.72, 0x9a7a5c, "0–~850 km", "Silikat kayaç."),
        l("Yeraltı okyanusu (olası)", 0.80, 0x3a78b8, "~850–950 km", "New Horizons verileri buzun altında sıvı su okyanusu olabileceğini gösteriyor."),
        l("Buz kabuk", 1.0, 0xe8dcc8, "~240 km", "Su buzu; üstünde azot, metan ve karbon monoksit buzları (kalp biçimli Sputnik Ovası)."),
    ],
    note: "İnce azot atmosferi Güneş'ten uzaklaştıkça donup yüzeye yağar.",
};

/// Katmanın çizim biçemi: kesik yüzdeki canlı doku buna göre üretilir.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    /// Güneş'in çekirdeği: akkor, kaynaşma
    SunCore,
    /// Işınım bölgesi: içeriden parlayan, ışınsal ince akış
    Radiative,
    /// Taşınım bölgesi: kaynayan, dışa yükselen hücreler
    Convective,
    /// Fotosfer: tanecikli parlak yüzey
    Photosphere,
    /// Katı iç çekirdek: beyaz-sıcak, kristalli
    SolidCore,
    /// Sıvı metal (dış çekirdek): dönen akımlar
    LiquidMetal,
    /// Kısmen erimiş kayaç
    Magma,
    /// Manto: yükselen sıcak, çöken soğuk akımlar
    Mantle,
    /// Kabuk: taneli kayaç
    Crust,
    /// Kayaç çekirdek (buz ve gaz devlerinde)
    RockCore,
    /// Seyreltik çekirdek: dıştaki katmana bulanık geçiş
    Fuzzy,
    /// Metalik sıvı hidrojen: elektrik ileten, ışıltılı akış
    MetallicH,
    /// Sıvı moleküler hidrojen / zarf: yumuşak girdaplar
    Gas,
    /// Bulut katmanı: kuşaklar
    Clouds,
    /// Buzlu manto (sıcak, yoğun su–amonyak–metan akışkanı)
    IceFluid,
    /// Buz kabuk: çatlaklı
    Ice,
    /// Yeraltı okyanusu
    Ocean,
}

/// Katmanın adından biçemi.
pub fn style(body: &str, layer: &str) -> Style {
    use Style::*;
    match (body, layer) {
        ("Güneş", "Çekirdek") => SunCore,
        (_, "Işınım bölgesi") => Radiative,
        (_, "Taşınım bölgesi") => Convective,
        (_, "Fotosfer") => Photosphere,
        (_, "İç çekirdek" | "Katı iç çekirdek") => SolidCore,
        (_, "Dış çekirdek" | "Sıvı dış çekirdek" | "Çekirdek") => LiquidMetal,
        (_, "Kısmen erimiş katman") => Magma,
        (_, "Manto" | "Alt manto" | "Üst manto") => Mantle,
        (_, "Kabuk") => Crust,
        (_, "Kayaç çekirdek") => RockCore,
        (_, "Seyreltik çekirdek") => Fuzzy,
        (_, "Metalik sıvı hidrojen") => MetallicH,
        (_, "Bulut katmanı") => Clouds,
        (_, "Buzlu manto") => IceFluid,
        (_, "Buz kabuk") => Ice,
        (_, l) if l.starts_with("Yeraltı okyanusu") => Ocean,
        _ => Gas,
    }
}

/// Cismin iç yapısı (bilinenler için).
pub fn of(body: usize) -> Option<&'static Structure> {
    Some(match BODIES[body].name {
        "Güneş" => &SUN,
        "Merkür" => &MERCURY,
        "Venüs" => &VENUS,
        "Dünya" => &EARTH,
        "Ay" => &MOON,
        "Mars" => &MARS,
        "Jüpiter" => &JUPITER,
        "Satürn" => &SATURN,
        "Uranüs" => &URANUS,
        "Neptün" => &NEPTUNE,
        "Plüton" => &PLUTO,
        _ => return None,
    })
}

/// En ince katmanın görünecek en küçük kalınlığı (yarıçap oranı).
pub const MIN_SHOWN: f64 = 0.035;

/// Çizimde kullanılan dış sınırlar: ince katmanlar görünsün diye en az
/// `MIN_SHOWN` kalınlığa getirilir (içtekiler buna göre küçülür).
pub fn shown_radii(s: &Structure) -> Vec<f64> {
    let n = s.layers.len();
    let mut r: Vec<f64> = s.layers.iter().map(|l| l.r).collect();
    for k in (0..n.saturating_sub(1)).rev() {
        r[k] = r[k].min(r[k + 1] - MIN_SHOWN);
    }
    r
}

/// Gösterimde kalınlaştırılmış katman var mı?
pub fn exaggerated(s: &Structure) -> bool {
    shown_radii(s).iter().zip(s.layers).any(|(a, l)| (a - l.r).abs() > 1e-9)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn katmanlar_sirali() {
        for b in 0..BODIES.len() {
            let Some(s) = of(b) else { continue };
            let r = shown_radii(s);
            assert!((r.last().unwrap() - 1.0).abs() < 1e-12, "{}", BODIES[b].name);
            for w in r.windows(2) {
                assert!(w[1] - w[0] >= MIN_SHOWN - 1e-9 && w[0] > 0.0, "{}", BODIES[b].name);
            }
        }
        assert!(of(crate::bodies::EARTH).is_some());
        // Her katmanın bilinçli bir biçemi olsun (yalnız zarflar Gas)
        for b in 0..BODIES.len() {
            let Some(s) = of(b) else { continue };
            for l in s.layers {
                let st = style(BODIES[b].name, l.name);
                assert!(st != Style::Gas || l.name.contains("hidrojen") || l.name.contains("zarf"), "{}: {}", BODIES[b].name, l.name);
            }
        }
        assert!(exaggerated(of(crate::bodies::EARTH).unwrap()));
    }
}
