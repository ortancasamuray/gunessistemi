#!/usr/bin/env python3
"""NASA görüntülerinden Güneş Sistemi dokularını hazırlar.

Kaynakları (gerekirse indirerek) KAYNAK dizininde tutar, uygulamanın
kullandığı JPEG'leri ve yıldız kataloğunu ÇIKTI dizinine yazar:

    python3 tools/nasa_dokular.py KAYNAK assets/dokular

Gerekenler: numpy, Pillow, tifffile (+ imagecodecs), ImageMagick (EXR için).

Bütün haritalar basit silindirik izdüşümdedir ve uygulamanın kuralına
getirilir: ortada 0° boylam, doğu sağda, kuzey yukarıda. Gözlenmemiş
bölgeler (ör. Plüton'un güneyi) çevredeki verinin yumuşak uzantısıyla
doldurulur; bu bölgeler gerçek gözlem değildir.
"""

import gzip
import math
import os
import struct
import subprocess
import sys
import urllib.request

import numpy as np
from PIL import Image

Image.MAX_IMAGE_PIXELS = None

PJ = "https://assets.science.nasa.gov/content/dam/science/psd/photojournal/pia"
R3D = "https://assets.science.nasa.gov/content/dam/science/cds/3d/resources/image"
USGS = "https://planetarymaps.usgs.gov/mosaic"
SVS = "https://assets.science.nasa.gov/content/dam/science/cds/svs/a000000"

SOURCES = {
    "earth21k.jpg": "https://assets.science.nasa.gov/content/dam/science/esd/eo/images/bmng/bmng-topography-bathymetry/april/world.topo.bathy.200404.3x21600x10800.jpg",
    "clouds.jpg": "https://assets.science.nasa.gov/content/dam/science/esd/eo/content-feature/bluemarble/images/cloud_combined_2048.jpg",
    "moon.tif": f"{SVS}/a004700/a004720/lroc_color_poles_4k.tif",
    "mercury.jpg": f"{PJ}/pia17/pia17386/PIA17386.jpg",
    "mars925.tif": f"{USGS}/Mars_Viking_ClrMosaic_global_925m.tif",
    "jupiter.jpg": f"{PJ}/pia07/pia07782/PIA07782.jpg",
    "io.tif": f"{USGS}/Io_GalileoSSI-Voyager_Global_Mosaic_ClrMerge_1km.tif",
    "europa.tif": f"{USGS}/Europa_Voyager_GalileoSSI_global_mosaic_500m.tif",
    "ganymede.tif": f"{USGS}/Ganymede_Voyager_GalileoSSI_global_mosaic_1km.tif",
    "callisto.tif": f"{USGS}/Callisto_Voyager_GalileoSSI_global_mosaic_1km.tif",
    "enceladus.jpg": f"{PJ}/pia08/pia08417/PIA08417.jpg",
    "triton.jpg": f"{R3D}/neptune---triton/Neptune%20-%20Triton.jpg",
    "pluto.jpg": f"{PJ}/pia11/pia11707/PIA11707.jpg",
    "charon.jpg": f"{PJ}/pia19/pia19866/PIA19866.jpg",
    "milkyway_2020_4k.exr": f"{SVS}/a004800/a004851/milkyway_2020_4k.exr",
    "galaxy.jpg": "https://assets.science.nasa.gov/content/dam/science/psd/photojournal/pia/pia10/pia10748/PIA10748.jpg",
    "bsc.tdat.gz": "https://heasarc.gsfc.nasa.gov/FTP/heasarc/dbase/tdat_files/heasarc_bsc5p.tdat.gz",
}

SRC = sys.argv[1]
OUT = sys.argv[2]
os.makedirs(SRC, exist_ok=True)
os.makedirs(OUT, exist_ok=True)


def path(name):
    p = os.path.join(SRC, name)
    if not os.path.exists(p):
        print("indiriliyor:", SOURCES[name], flush=True)
        req = urllib.request.Request(SOURCES[name], headers={"User-Agent": "Mozilla/5.0"})
        with urllib.request.urlopen(req, timeout=900) as r, open(p + ".part", "wb") as f:
            while chunk := r.read(1 << 20):
                f.write(chunk)
        os.rename(p + ".part", p)
    return p


def load(name, w=None, h=None):
    """Görüntüyü 0–1 aralığında float32 (h, w, 3) dizisi olarak yükler;
    boyut verilirse bellek tükenmesin diye 8 bitteyken küçültür."""
    p = path(name)
    if p.endswith(".tif"):
        import tifffile

        a = tifffile.imread(p)
        if a.ndim == 3 and a.shape[0] == 3:
            a = np.moveaxis(a, 0, -1)
        if a.dtype == np.uint16:
            a = (a >> 8).astype(np.uint8)
        img = Image.fromarray(np.ascontiguousarray(a))
    else:
        img = Image.open(p)
    img = img.convert("RGB")
    if w:
        img = img.resize((w, h), Image.Resampling.BOX if img.width > w else Image.Resampling.BICUBIC)
    return np.asarray(img, dtype=np.float32) / 255.0


def resize(a, w, h):
    """Alan ortalamalı küçültme (Pillow, kanal kanal float)."""
    chans = [np.asarray(Image.fromarray(a[:, :, c]).resize((w, h), Image.Resampling.BOX if a.shape[1] > w else Image.Resampling.BICUBIC)) for c in range(3)]
    return np.stack(chans, axis=2)


def blur(a, sigma):
    """Ayrılabilir Gauss bulanıklığı; boylamda sarar."""
    r = int(sigma * 3) + 1
    k = np.exp(-0.5 * (np.arange(-r, r + 1) / sigma) ** 2)
    k /= k.sum()
    out = np.zeros_like(a)
    for i, kv in enumerate(k):
        out += kv * np.roll(a, i - r, axis=1)
    pad = np.concatenate([np.repeat(out[:1], r, axis=0), out, np.repeat(out[-1:], r, axis=0)], axis=0)
    res = np.zeros_like(out)
    for i, kv in enumerate(k):
        res += kv * pad[i : i + out.shape[0]]
    return res


def fill_gaps(a, valid):
    """Geçersiz bölgeleri piramitle doldurur: geçerli piksellerin ağırlıklı
    ortalaması kaba düzeylerde hesaplanır, ince düzeylere geri yayılır."""
    # Kenarlar karışık pikseller içerir: geçerli bölgeyi biraz daralt, yumuşat
    v = blur(valid.astype(np.float32)[:, :, None], 2.5) > 0.985
    m = blur(v.astype(np.float32), 1.5) * v
    levels = [(a * m, m)]
    while levels[-1][1].shape[0] > 2:
        c, w = levels[-1]
        h2, w2 = c.shape[0] // 2 * 2, c.shape[1] // 2 * 2
        c, w = c[:h2, :w2], w[:h2, :w2]
        c = c.reshape(h2 // 2, 2, w2 // 2, 2, 3).sum(axis=(1, 3))
        w = w.reshape(h2 // 2, 2, w2 // 2, 2, 1).sum(axis=(1, 3))
        levels.append((c, w))
    c, w = levels[-1]
    fill = np.where(w > 1e-6, c / np.maximum(w, 1e-6), (c.sum((0, 1)) / max(w.sum(), 1e-6)))
    for c, w in reversed(levels[:-1]):
        up = np.asarray(Image.fromarray(np.ascontiguousarray(fill[:, :, 0])).resize((c.shape[1], c.shape[0]), Image.Resampling.BILINEAR))
        ups = [up] + [np.asarray(Image.fromarray(np.ascontiguousarray(fill[:, :, k])).resize((c.shape[1], c.shape[0]), Image.Resampling.BILINEAR)) for k in (1, 2)]
        up = np.stack(ups, axis=2)
        own = c / np.maximum(w, 1e-6)
        k = np.clip(w, 0, 1)
        fill = own * k + up * (1 - k)
    return a * m + fill * (1 - m)


def tint(a, rgb, gamma=1.0):
    lum = a[:, :, 0] * 0.3 + a[:, :, 1] * 0.59 + a[:, :, 2] * 0.11
    lum = lum**gamma
    return np.clip(lum[:, :, None] * np.array(rgb, dtype=np.float32), 0, 1)


def stretch(a, lo=0.5, hi=99.7):
    l, h = np.percentile(a, [lo, hi])
    return np.clip((a - l) / max(h - l, 1e-6), 0, 1)


def save(a, name, w, h, quality=90):
    if a.shape[1] != w:
        a = resize(a, w, h)
    img = Image.fromarray((np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8))
    img.save(os.path.join(OUT, name), quality=quality, optimize=True, progressive=False)
    print(f"{name}: {w}x{h}", flush=True)


def roll_half(a):
    return np.roll(a, a.shape[1] // 2, axis=1)


def nodata(a, thr=0.012):
    return a.max(axis=2) > thr


def planets():
    E = (4096, 2048)
    S = (2048, 1024)
    save(load("earth21k.jpg", *E), "dunya.jpg", *E, 88)
    save(load("clouds.jpg", *S), "bulut.jpg", *S, 85)
    save(load("moon.tif", *E), "ay.jpg", *E, 88)
    # MESSENGER'ın renkleri abartılmış haritası: parlaklığı korunur, renk
    # gözün göreceği gri-kahveye çekilir
    m = load("mercury.jpg", *S)
    save(stretch(tint(m, [1.0, 0.94, 0.86], 1.1), 0.5, 99.8) * 0.85 + 0.05, "merkur.jpg", *S)
    # Viking renklendirmesinde koyu bölgeler mavimsi: hafifçe pas rengine çek
    ma = load("mars925.tif", *E)
    save(ma * 0.7 + tint(ma, [1.12, 0.72, 0.5]) * 0.3, "mars.jpg", *E, 88)
    save(load("jupiter.jpg", *E), "jupiter.jpg", *E, 88)
    io = load("io.tif", *S)
    save(fill_gaps(io, nodata(io)), "io.jpg", *S)
    e = load("europa.tif", *S)
    save(fill_gaps(tint(stretch(e), [0.95, 0.89, 0.80], 0.9), nodata(e)), "europa.jpg", *S)
    g = load("ganymede.tif", *S)
    save(fill_gaps(tint(stretch(g), [0.86, 0.80, 0.72]), nodata(g)), "ganimed.jpg", *S)
    k = load("callisto.tif", *S)
    save(fill_gaps(tint(stretch(k), [0.72, 0.64, 0.54]), nodata(k)), "kallisto.jpg", *S)
    # Cassini haritasının çerçevesi ve yazıları kesilir (batı boylamı, ortada 0°)
    en = Image.open(path("enceladus.jpg")).convert("RGB").crop((96, 95, 3706, 1901)).resize(S, Image.Resampling.BOX)
    en = np.asarray(en, dtype=np.float32) / 255.0
    save(fill_gaps(tint(en, [0.96, 0.97, 1.0]) * 0.9 + 0.08, nodata(en)), "enseladus.jpg", *S)
    t = load("triton.jpg", *S)
    save(fill_gaps(t, nodata(t, 0.04)), "triton.jpg", *S)
    # Plüton ve Kharon haritaları 0–360° D, ortada 180°
    p = roll_half(load("pluto.jpg", *S))
    save(fill_gaps(p, nodata(p, 0.03)), "pluton.jpg", *S)
    ch = roll_half(load("charon.jpg", *S))
    save(fill_gaps(tint(ch, [0.86, 0.83, 0.80]), nodata(ch, 0.03)), "kharon.jpg", *S)


OBL = math.radians(23.439281)


def sky():
    """Deep Star Maps 2020 Samanyolu (parlak yıldızlar çıkarılmış), ekliptik
    boylam × enlem haritasına çevrilir. Kaynakta sağ açıklık sola doğru artar,
    ortada 0h."""
    exr = path("milkyway_2020_4k.exr")
    pfm = exr + ".pfm"
    if not os.path.exists(pfm):
        subprocess.run(["convert", exr, "-endian", "LSB", pfm], check=True)
    with open(pfm, "rb") as f:
        assert f.readline().strip() == b"PF"
        w, h = map(int, f.readline().split())
        scale = float(f.readline())
        a = np.frombuffer(f.read(), dtype="<f4" if scale < 0 else ">f4").reshape(h, w, 3)[::-1]
    W, H = 2048, 1024
    lon = ((np.arange(W) + 0.5) / W - 0.5) * 2 * math.pi
    lat = (0.5 - (np.arange(H) + 0.5) / H) * math.pi
    lon, lat = np.meshgrid(lon, lat)
    x = np.cos(lat) * np.cos(lon)
    y = np.cos(lat) * np.sin(lon)
    z = np.sin(lat)
    # ekliptikten ekvatora
    ye = y * math.cos(OBL) - z * math.sin(OBL)
    ze = y * math.sin(OBL) + z * math.cos(OBL)
    ra = np.degrees(np.arctan2(ye, x)) % 360
    dec = np.degrees(np.arcsin(np.clip(ze, -1, 1)))
    u = ((0.5 - ra / 360) % 1.0) * w
    v = (0.5 - dec / 180) * h
    small = resize(np.ascontiguousarray(a), 2048, 1024)
    u = (u / w * 2048).astype(int) % 2048
    v = np.clip((v / h * 1024).astype(int), 0, 1023)
    out = small[v, u]
    # Ton eşleme: sönük ışık bile seçilsin, merkez beyaza kaçmasın
    out = np.maximum(out, 0)
    lum = out.mean(axis=2, keepdims=True)
    ref = np.percentile(lum, 99.5)
    out = out / ref
    out = out / (1 + out) * 1.6
    out = np.clip(out**0.75, 0, 1) * 0.42
    save(out, "gokyuzu.jpg", W, H, 92)


def galaxy():
    """R. Hurt'ün (NASA/JPL-Caltech) Samanyolu çizimi: Güneş merkezin altında
    26.000 ışık yılı, galaktik boylam 90° solda. Uygulamanın galaksi dokusu
    kuralına (u: merkezden Güneş'e, v: −y) çevrilir."""
    a = load("galaxy.jpg", 4096, 4096)
    n = a.shape[0]
    s = 121.0 * 1100 / n  # ışık yılı / piksel (etiketli sürümdeki halkalardan)
    cx, cy = n / 2, 545.0 / 1100 * n
    MAP_R = 60000.0
    N = 2048
    i = (np.arange(N) + 0.5) / N
    xs = (i * 2 - 1) * MAP_R  # u → x (merkezden Güneş'e)
    ys = (1 - i * 2) * MAP_R  # v → y
    X, Y = np.meshgrid(xs, ys)
    col = np.clip((cx + Y / s).astype(int), 0, n - 1)
    row = np.clip((cy + X / s).astype(int), 0, n - 1)
    out = blur(a, 0.8)[row, col]
    inside = (cx + Y / s >= 0) & (cx + Y / s < n) & (cy + X / s >= 0) & (cy + X / s < n)
    out = out * inside[:, :, None]
    img = Image.fromarray((np.clip(out, 0, 1) * 255 + 0.5).astype(np.uint8))
    img.save(os.path.join(OUT, "galaksi.jpg"), quality=90, optimize=True)
    print("galaksi.jpg", flush=True)


def stars():
    """Yale Parlak Yıldız Kataloğu (NASA HEASARC): sağ açıklık, dik açıklık,
    kadir, B−V; küçük endian f32 dörtlüleri."""
    rows = []
    with gzip.open(path("bsc.tdat.gz"), "rt", errors="replace") as f:
        fields = None
        data = False
        for line in f:
            if line.startswith("line[1]"):
                fields = line.split("=", 1)[1].split()
            elif line.startswith("<DATA>"):
                data = True
            elif line.startswith("<END>"):
                break
            elif data and fields:
                v = line.rstrip("\n").split("|")
                d = dict(zip(fields, v))
                try:
                    ra, dec, mag = float(d["ra"]), float(d["dec"]), float(d["vmag"])
                except ValueError:
                    continue
                try:
                    bv = float(d["bv_color"])
                except ValueError:
                    bv = 0.6
                rows.append((ra, dec, mag, bv))
    rows.sort(key=lambda r: r[2])
    with open(os.path.join(OUT, "yildizlar.bin"), "wb") as f:
        for r in rows:
            f.write(struct.pack("<4f", *r))
    print(f"yildizlar.bin: {len(rows)} yıldız", flush=True)


if __name__ == "__main__":
    which = sys.argv[3:] or ["stars", "sky", "galaxy", "planets"]
    for w in which:
        globals()[w]()
