#!/usr/bin/env python3
"""Regenerasi ikon Oasis (Mr Wan 17:51 WIB: rounded beneran,
background lebih gelap, rapih di semua ukuran).

Sumber: assets/logo-wave.png — gelombang resonansi turquoise +
titik pasir transparan, diekstrak dari logo final pilihan
Mr Wan (1600px) dengan matte warna, komponen noise dibuang.
Hasil:
- assets/oasis.ico       16..256, bg biru-teal sangat gelap
                         (#07232E -> #01090C, palet batch 10),
                         sudut rounded 25%, padding rata.
                         Ukuran <=32 cincin diselang-seling
                         (setengah) biar tidak mush.
- assets/oasis-tray.ico  gelombang transparan saja.
- assets/logo-oasis.png  ikon 512 (wadah rounded gelap).
- assets/logo-oasis-transparent.png gelombang 512 kotak.
- docs/icon-preview-batch13.png matriks ukuran + mock radius.
"""
from PIL import Image, ImageDraw, ImageFont
import numpy as np
from scipy import ndimage
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WAVE = Image.open(ROOT / "assets/logo-wave.png").convert("RGBA")


def simplified(wave: Image.Image, step: int = 2, thicken: int = 13) -> Image.Image:
    """Cincin selang-seling dari luar + titik pasir, ditebalkan."""
    a = np.array(wave)
    lab, n = ndimage.label(a[:, :, 3] > 76)
    sizes = ndimage.sum(a[:, :, 3] > 76, lab, range(1, n + 1))
    order = sorted(range(n), key=lambda i: -sizes[i])  # luar -> dalam, titik terakhir
    keep = set(order[::step]) | {order[-1]}
    mask = np.isin(lab, [i + 1 for i in keep])
    # alpha lembut di tepi cincin yang dibuang ikut hilang:
    # dilasi mask 6px buat menampung antialias cincin terpilih
    mask = ndimage.binary_dilation(mask, iterations=6)
    a[:, :, 3] = np.where(mask, a[:, :, 3], 0)
    a[:, :, 3] = ndimage.maximum_filter(a[:, :, 3], size=thicken)
    return Image.fromarray(a)


# Mr Wan 2026-12-11: garis lingkar direnggangin, jumlah dikurangi.
# Logo utama sekarang cincin selang-seling (13 -> 7 cincin) + titik
# pasir tetap; ukuran kecil disederhanakan sekali lagi dari yang baru.
WAVE = simplified(WAVE, 2, thicken=9)
WAVE_SMALL = simplified(WAVE, 2)
WAVE_TINY = simplified(WAVE, 3)


def fit(wave: Image.Image, box: int) -> Image.Image:
    s = box / max(wave.size)
    return wave.resize((round(wave.width * s), round(wave.height * s)),
                       Image.LANCZOS)


def icon(size: int) -> Image.Image:
    ss = 4  # supersample
    c = size * ss
    img = Image.new("RGBA", (c, c), (0, 0, 0, 0))
    # gradasi vertikal biru-teal sangat gelap
    top, bot = (7, 35, 46), (1, 9, 12)
    grad = np.zeros((c, c, 4), dtype=np.uint8)
    t = np.linspace(0, 1, c)[:, None]
    for i in range(3):
        grad[:, :, i] = (top[i] + (bot[i] - top[i]) * t).astype(np.uint8)
    grad[:, :, 3] = 255
    mask = Image.new("L", (c, c), 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, c - 1, c - 1],
                                           radius=c // 4, fill=255)
    img.paste(Image.fromarray(grad), (0, 0), mask)
    d = ImageDraw.Draw(img)
    d.rounded_rectangle([ss, ss, c - 1 - ss, c - 1 - ss], radius=c // 4,
                        outline=(62, 214, 197, 46), width=2 * ss)
    wave = WAVE_TINY if size <= 32 else WAVE_SMALL if size <= 48 else WAVE
    w = fit(wave, round(c * (0.84 if size <= 48 else 0.70)))
    img.alpha_composite(w, ((c - w.width) // 2, (c - w.height) // 2))
    return img.resize((size, size), Image.LANCZOS)


def tray(size: int) -> Image.Image:
    c = size * 4
    img = Image.new("RGBA", (c, c), (0, 0, 0, 0))
    w = fit(WAVE_TINY if size <= 32 else WAVE, round(c * 0.92))
    img.alpha_composite(w, ((c - w.width) // 2, (c - w.height) // 2))
    return img.resize((size, size), Image.LANCZOS)


def save_ico(path: Path, maker, sizes):
    imgs = [maker(s) for s in sizes]
    imgs[-1].save(path, format="ICO",
                  sizes=[(s, s) for s in sizes],
                  append_images=imgs[:-1])
    print(path.name, sizes)


def main():
    save_ico(ROOT / "assets/oasis.ico", icon, [16, 24, 32, 48, 64, 128, 256])
    save_ico(ROOT / "assets/oasis-tray.ico", tray, [16, 24, 32, 48])
    icon(512).save(ROOT / "assets/logo-oasis.png")
    sq = Image.new("RGBA", (512, 512), (0, 0, 0, 0))
    w = fit(WAVE, 512)
    sq.alpha_composite(w, ((512 - w.width) // 2, (512 - w.height) // 2))
    sq.save(ROOT / "assets/logo-oasis-transparent.png")

    # Matriks preview: ukuran asli di latar gelap+terang, label,
    # plus mock radius UI baru (panel 28 / kartu 20 / kecil 12).
    W, H = 1180, 760
    pv = Image.new("RGB", (W, H), (1, 9, 12))
    d = ImageDraw.Draw(pv)
    try:
        f = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 20)
        fs = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 16)
    except OSError:
        f = fs = ImageFont.load_default()
    d.text((32, 24), "Ikon Oasis batch 13 — rounded 25%, bg biru-teal sangat gelap",
           font=f, fill=(230, 245, 242))
    x = 32
    for s in [256, 128, 64, 48, 32, 24, 16]:
        pv.paste(icon(s), (x, 70), icon(s))
        d.text((x, 70 + 262), f"{s}px", font=fs, fill=(150, 180, 175))
        x += s + 28
    d.rectangle([32, 368, W - 32, 368 + 150], fill=(240, 244, 244))
    x = 48
    for s in [128, 64, 32, 16]:
        pv.paste(icon(s), (x, 380), icon(s)); x += s + 24
    d.text((x + 8, 430), "di latar terang (Windows Search)", font=fs, fill=(30, 50, 55))
    # mock radius
    d.text((32, 545), "Radius UI baru satu skala: panel/hero/player 28 · kartu/baris 20 · kecil 12",
           font=f, fill=(230, 245, 242))
    d.rounded_rectangle([32, 590, 560, 730], radius=28, fill=(4, 20, 27),
                        outline=(62, 214, 197), width=1)
    d.rounded_rectangle([56, 614, 330, 706], radius=20, fill=(9, 34, 44))
    d.rounded_rectangle([346, 614, 536, 706], radius=20, fill=(9, 34, 44))
    d.text((76, 648), "kartu 20", font=fs, fill=(200, 225, 220))
    d.rounded_rectangle([584, 590, W - 32, 662], radius=28, fill=(4, 20, 27),
                        outline=(62, 214, 197), width=1)
    d.text((612, 614), "player bar 28", font=fs, fill=(200, 225, 220))
    d.rounded_rectangle([584, 678, 760, 730], radius=12, fill=(9, 34, 44))
    d.text((604, 694), "kecil 12", font=fs, fill=(200, 225, 220))
    pv.save(ROOT / "docs/icon-preview-batch13.png")
    print("preview docs/icon-preview-batch13.png")


if __name__ == "__main__":
    main()
