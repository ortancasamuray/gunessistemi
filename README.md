# Güneş Sistemi

Dokunmatik etkileşimli tahtalar için yazılmış, üç boyutlu ve etkileşimli bir
Güneş Sistemi modeli. Güneş'i, sekiz gezegeni, Plüton'u ve on iki büyük uyduyu
gerçek konumlarında gösterir; zamanı ileri geri oynatarak yörüngelerdeki
hareketi izlemeyi sağlar. Uzaklaştıkça Güneş'e yakın bilinen yıldızlar ve
gezegenleri, en sonunda da Samanyolu galaksisi dışarıdan görülür.

![Genel görünüm](docs/01-genel.png)

| | |
|---|---|
| ![Dünya](docs/02-dunya.png) | ![Satürn](docs/04-saturn.png) |
| ![Ay](docs/07-ay.png) | ![Yakın yıldızlar](docs/14-yakin-yildizlar.png) |
| ![Mars](docs/08-mars.png) | ![TRAPPIST-1](docs/17-trappist-1.png) |
| ![Samanyolu](docs/19-samanyolu.png) | |

## Özellikler

- **Gerçek konumlar:** Gezegenler JPL'nin Kepler yörünge öğeleriyle (Standish),
  Ay Meeus'un yöntemiyle hesaplanır. Dönme eksenleri ve kendi çevresinde dönüş
  IAU değerlerine göredir; Dünya'da gece ile gündüz, Ay'da evreler doğru görünür.
- **Zaman denetimi:** Durdur/oynat, gerçek zaman, saniyede 1 saatten
  saniyede 1 yıla kadar ileri ve geri. "Şimdi" düğmesi bugüne döner.
  1700–2300 yılları arası desteklenir.
- **İki ölçek:** Görsel ölçekte her şey birlikte görünür. "Gerçek ölçek"
  uzaklıkları ve büyüklükleri gerçek oranlarına getirir; geçiş yumuşaktır.
- **Üç ölçek:** Soldaki "Güneş Sistemi", "Yakın Yıldızlar" ve "Samanyolu"
  düğmeleriyle ya da yalnızca uzaklaşarak 260.000 ışık yılına kadar
  çıkılabilir. Ekran genişliği ışık yılı olarak yazılır.
- **Yakın yıldızlar:** Proxima Kentauri'den Deneb'e 42 yıldız gökteki gerçek
  yönlerinde ve uzaklıklarında, renkleri sıcaklıklarına göre. Uzaklık halkaları
  ve ekliptik düzlemine inen çizgiler derinliği gösterir.
- **Ötegezegenler:** TRAPPIST-1'in yedi gezegeni, Proxima b, 51 Pegasi b gibi
  bilinen gezegenler yıldızlarının çevresinde döner. Bilgi kartında kütle,
  yörünge, tahmini sıcaklık, keşif yılı ve yöntemi yazar. Yüzeyler
  temsilîdir.
- **Samanyolu:** Çubuklu sarmal galaksimiz, kollarının adları ve Güneş'in
  yeriyle (yaklaşık 26.000 ışık yılı). Yapı bilinen ölçülere göre çizilmiş
  bir temsildir.
- **Sarmal görünüm:** "Sarmal" düğmesi, Güneş Samanyolu'nda ilerlerken
  gezegenlerin (yakından bakınca uyduların da) uzayda çizdiği sarmal izleri
  gösterir. Güneş'in hızı gerçek değerlerdir: galaksinin dönüşü 232,8 km/s ile
  Güneş'in kendi hareketinin (Schönrich, Binney ve Dehnen 2010) toplamı
  ≈ 245 km/s, yönü Kuğu takımyıldızı. Görsel ölçekte sarmal görünsün diye hız
  yavaşlatılır; "Gerçek ölçek" açıkken gerçek oran (≈ 52 AB/yıl) kullanılır.
  Hareket yönü yörünge düzlemine ≈ 60° eğik olduğundan gezegenler Güneş'in
  arkasından sürüklenmez; internetteki "girdap" (vortex) canlandırmalarının
  aksine Güneş'in çevresinde dolanmayı sürdürür.
- **İç yapı:** Güneş'in, gezegenlerin, Ay'ın ve Plüton'un bilgi kartındaki
  "İç yapı" düğmesi (`I`) cismin kameraya bakan bir dilimini keser: çekirdek,
  manto, kabuk (gaz devlerinde metalik hidrojen, buz devlerinde buzlu manto;
  Güneş'te ışınım ve taşınım bölgeleri) renkli katmanlar ve adlarıyla görünür.
  Kartta her katmanın derinliği ve kısa açıklaması yazar. Değerler NASA,
  InSight, Juno, Cassini, GRAIL ve New Horizons sonuçlarına dayanır; çok ince
  katmanlar (örneğin Dünya'nın kabuğu) görünsün diye kalınlaştırılır.
- **Bilgi kartları:** Her gök cismi için Türkçe bilgiler, çap, kütle, yıl ve gün
  uzunluğu, sıcaklık ve o anki uzaklıklar. Uydulara ve ana gezegene tek
  dokunuşla geçilir.
- **NASA görüntüleri:** Dünya (Blue Marble), Ay (LRO), Merkür (MESSENGER),
  Mars (Viking), Jüpiter (Cassini), Galileo uyduları (Galileo ve Voyager),
  Enseladus (Cassini), Triton (Voyager 2), Plüton ve Kharon (New Horizons)
  gerçek uzay aracı haritalarıyla gösterilir. Gökyüzündeki Samanyolu NASA'nın
  Deep Star Maps haritasından, 9.096 yıldız gerçek yerleri ve renkleriyle Yale
  Parlak Yıldız Kataloğu'ndan, galaksinin dışarıdan görünüşü NASA/JPL-Caltech
  çiziminden gelir. Kaynakların tam listesi
  [assets/dokular/KAYNAKLAR.md](assets/dokular/KAYNAKLAR.md) dosyasındadır.
  Gerçek harita bulunmayan gök cisimleri (Güneş, Venüs, Satürn, Uranüs,
  Neptün, Titan, ötegezegenler) program içinde çizilir; bilgi kartında her
  yüzeyin kaynağı yazar. İnternet ya da ekran kartı gerekmez; çizim
  işlemcide çok çekirdekli yapılır.
- **Dokunmatik kullanım:** Tek parmakla döndürme, iki parmakla yakınlaştırma,
  çift dokunuşla yaklaşma. Düğmeler büyüktür ve alt kenardadır.

## Kullanım

| Hareket | Dokunma / fare | Klavye |
|---|---|---|
| Döndür | Tek parmakla sürükle | — |
| Yakınlaştır | İki parmak, tekerlek, + / − düğmeleri | `+` `−` |
| Gök cismi seç | Cisme ya da alt çubuktaki adına dokun | `0`–`9` |
| Daha yakına git | Çift dokun | — |
| Oynat / durdur | ▶ düğmesi | Boşluk |
| Yavaşlat / hızlandır | ◀◀ ▶▶ düğmeleri | `←` `→` |
| Şimdiki zaman | Şimdi | `Ş` / `H` |
| Genel görünüm | Genel görünüm | Home |
| Yörüngeler / adlar / gerçek ölçek / sarmal | Alt çubuktaki seçenekler | `Y` `A` `G` `S` |
| İç yapı (katmanlar) | Bilgi kartındaki "İç yapı" | `I` |
| Tam ekran | — | F11 |
| Kartı kapat / çık | × / Çıkış | Esc |

Ortam değişkenleri:

- `GUNESSISTEMI_PENCERE=1` uygulamayı tam ekran yerine pencerede açar.
- `GUNESSISTEMI_OLCUM=1` kare sürelerini yazar.
- `gunessistemi --onizleme DİZİN` pencere açmadan örnek görünümleri PNG
  olarak kaydeder.

## Derleme

```sh
cargo build --release
cargo test --release
cargo deb            # Debian paketi (cargo-deb gerekir)
```

Bağımlılıklar: winit, softbuffer, tiny-skia, fontdue, rayon, chrono, jpeg-decoder.
Çalışırken `fonts-dejavu-core` gerekir.

## Lisans

GPL-3.0-or-later. Ayrıntılar için [LICENSE](LICENSE) dosyasına bakın.
`assets/dunya.bin` Natural Earth (kamu malı) kıyı çizgilerinden türetilmiştir.
`assets/dokular/` içindeki görüntüler programın lisansına girmez: NASA ve USGS
görüntüleri kamu malıdır, NASA/JPL-Caltech çizimi JPL'nin kullanım koşullarına
tabidir (kaynak belirtilerek eğitim amaçlı kullanım serbest). Ayrıntılar
[KAYNAKLAR.md](assets/dokular/KAYNAKLAR.md) dosyasındadır. Dokular kurulu
değilse program kendi çizdiği dokuları kullanır.

## Dokuları yeniden üretme

`assets/dokular/` içindeki dosyalar NASA kaynaklarından şu betikle üretilir
(kaynaklar yaklaşık 1,6 GB indirilir):

```
python3 tools/nasa_dokular.py ~/nasa-kaynak assets/dokular
```

Betik numpy, Pillow, tifffile ve ImageMagick ister.
