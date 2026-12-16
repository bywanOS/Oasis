#!/usr/bin/env python3
"""Simulasi PIL geometri draw_seek_style (src/app/draw.rs) buat ITEM B batch 4.

BUKAN screenshot Wine (Wine tidak terinstall di VM ini) dan BUKAN data
lagu nyata: peaks "progresif" dihitung RMS NYATA dari PCM sintetis
(campuran sine stereo, 48 kHz) — 40 bucket pertama ter-decode (25%),
sisanya 0. Rumus gambar = rumus draw.rs yang sama persis:
- gaya 1/2: 72 batang, peak<=0 -> tinggi 2px, hgt = 3 + peak*(H-4)
- gaya 3: 4 pita, steps 90, peak fallback 0.04, amp = peak*H*0.42,
  y = cy + sin(t*22 + phase + li*1.7) * amp, phase = pos*1.6
- gaya 0 (Garis): kapsul 4px, sisa alpha 0.20, progress penuh + thumb
- fallback BARU (ITEM B): peaks kosong -> gaya 0, bukan batang 2px.
Warna theme 0 dari pal() mod.rs. Rasio 0:32/4:49 = laporan Mr Wan.
"""
import math
import os

import numpy as np
from PIL import Image, ImageDraw, ImageFont

OUT = os.path.expanduser("~/workspace/music-player-bywan/docs/batch56-fix4")
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
BG = (1, 9, 12)
PANEL = (4, 20, 27)
TURQ = (62, 214, 197)
SAND = (242, 192, 120)
INK = (244, 239, 230)
DIM = (144, 181, 193)
LAYERS = [
    (0.30, 0.45, 0.95, 0.35),
    (0.55, 0.35, 0.85, 0.45),
    (0.10, 0.75, 0.70, 0.60),
    (0.24, 0.90, 0.84, 0.85),
]
DUR = 289.0  # 4:49 Keane
POS = 32.0  # 0:32
RATIO = POS / DUR
RATE = 48000


def peaks_progresif():
    """RMS 160 bucket dari PCM sintetis; cuma 40 bucket pertama terisi."""
    per = int(DUR * RATE / 160)  # frame per bucket
    peaks = np.zeros(160, dtype=np.float64)
    # 72.25 detik pertama (40 bucket): sine 220 + 331 Hz, amplitudo
    # ikut envelope lambat supaya bentuknya tidak rata.
    n = 40 * per
    t = np.arange(n) / RATE
    env = 0.55 + 0.30 * np.sin(2 * math.pi * t / 37.0) + 0.15 * np.sin(2 * math.pi * t / 13.0 + 1.0)
    sig = env * (0.7 * np.sin(2 * math.pi * 220 * t) + 0.5 * np.sin(2 * math.pi * 331 * t))
    stereo = np.stack([sig, sig * 0.5], axis=1).reshape(-1)  # interleaved
    sq = stereo.astype(np.float64) ** 2
    for b in range(40):
        chunk = sq[b * per * 2:(b + 1) * per * 2]
        peaks[b] = math.sqrt(chunk.mean())
    mx = peaks.max()
    return (peaks / mx).tolist() if mx > 0 else peaks.tolist()


def f(size, bold=False):
    p = FONT.replace("DejaVuSans.ttf", "DejaVuSans-Bold.ttf") if bold else FONT
    return ImageFont.truetype(p, size)


def rgba(base, color, alpha):
    layer = Image.new("RGBA", base.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    return layer, d


def draw_style1(d, ovl, x0, x1, cy, h, peaks, ratio, old_dotted=False):
    n = 72
    bw = (x1 - x0) / n
    for i in range(n):
        peak = peaks[i * len(peaks) // n] if peaks else 0.0
        if old_dotted:
            hgt = 2.0
        else:
            hgt = 2.0 if peak <= 0.0 else 3.0 + peak * (h - 4.0)
        x = x0 + i * bw
        done = (i + 0.5) / n <= ratio
        a = 255 if done else int(0.28 * 255)
        ovl.rectangle([x + 0.5, cy - hgt / 2, x + bw - 0.5, cy + hgt / 2],
                      fill=TURQ + (a,))
    # thumb (draw.rs selalu gambar thumb di akhir)
    px = x0 + (x1 - x0) * ratio
    ovl.ellipse([px - 7, cy - 7, px + 7, cy + 7], fill=TURQ + (255,))
    ovl.ellipse([px - 3.5, cy - 3.5, px + 3.5, cy + 3.5], fill=SAND + (255,))


def draw_style0(d, ovl, x0, x1, cy, h, ratio):
    half = 2.0
    ovl.rounded_rectangle([x0, cy - half, x1, cy + half], radius=2,
                          fill=TURQ + (int(0.20 * 255),))
    px = x0 + (x1 - x0) * ratio
    if px > x0:
        ovl.rounded_rectangle([x0, cy - half, px, cy + half], radius=2,
                              fill=TURQ + (255,))
    ovl.ellipse([px - 7, cy - 7, px + 7, cy + 7], fill=TURQ + (255,))
    ovl.ellipse([px - 3.5, cy - 3.5, px + 3.5, cy + 3.5], fill=SAND + (255,))


def draw_style3(d, ovl, x0, x1, cy, h, peaks, ratio):
    wdt = x1 - x0
    phase = POS * 1.6
    steps = 90
    for li, (r, g, b, a) in enumerate(LAYERS):
        pts = []
        for i in range(steps + 1):
            t = i / steps
            if peaks:
                peak = peaks[int(t * len(peaks)) % len(peaks)]
            else:
                peak = 0.04
            amp = peak * h * 0.42
            y = cy + math.sin(t * 22.0 + phase + li * 1.7) * amp
            pts.append((x0 + t * wdt, y))
        col = (int(r * 255), int(g * 255), int(b * 255))
        ovl.line(pts, fill=col + (int(a * 0.30 * 255),), width=3)
        done_n = sum(1 for i in range(steps + 1) if i / steps <= ratio)
        if done_n >= 2:
            ovl.line(pts[:done_n], fill=col + (int(a * 255),), width=3)
    px = x0 + wdt * ratio
    ovl.ellipse([px - 7, cy - 7, px + 7, cy + 7], fill=TURQ + (255,))
    ovl.ellipse([px - 3.5, cy - 3.5, px + 3.5, cy + 3.5], fill=SAND + (255,))


def panel(img, title, rows):
    """rows: list (label, draw_fn). Satu gambar 1200 x (80 + 110*len)."""
    W = 1200
    H = 84 + 118 * len(rows)
    img = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(img)
    ovl = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    od = ImageDraw.Draw(ovl)
    d.text((24, 18), title, font=f(20, True), fill=INK)
    y = 64
    for label, fn in rows:
        d.text((24, y + 8), label, font=f(15), fill=DIM)
        d.rounded_rectangle([200, y, 1176, y + 72], radius=8, fill=PANEL)
        fn(od, 220, 1156, y + 36, 48)
        y += 118
    out = Image.alpha_composite(img.convert("RGBA"), ovl).convert("RGB")
    return out


def main():
    os.makedirs(OUT, exist_ok=True)
    empty = []
    prog = peaks_progresif()
    filled = sum(1 for p in prog if p > 0)
    print(f"peaks progresif: {filled}/160 bucket terisi, max={max(prog):.3f}")

    # A: peaks kosong — SEBELUM (batang 2px) vs SESUDAH (Garis solid).
    img_a = panel(
        None,
        "SIMULASI — peaks kosong (streaming baru mulai, belum ada data PCM)",
        [
            ("SEBELUM gaya 1", lambda o, x0, x1, cy, h: draw_style1(
                None, o, x0, x1, cy, h, empty, RATIO, old_dotted=True)),
            ("SESUDAH gaya 1", lambda o, x0, x1, cy, h: draw_style0(
                None, o, x0, x1, cy, h, RATIO)),
            ("SESUDAH gaya 3", lambda o, x0, x1, cy, h: draw_style0(
                None, o, x0, x1, cy, h, RATIO)),
        ],
    )
    p_a = os.path.join(OUT, "wine-fix4-peaks-sim-fallback.png")
    # Strip zoom 3x (potongan 240px awal tiap baris) supaya beda
    # garis titik-titik lama vs kapsul solid baru kelihatan jelas.
    zoom = Image.new("RGB", (1200, 84 + 3 * 232), BG)
    dz = ImageDraw.Draw(zoom)
    dz.text((24, 18), "Zoom 3x — potongan awal tiap baris di atas", font=f(18, True), fill=INK)
    zy = 64
    for k, label in enumerate(["SEBELUM gaya 1", "SESUDAH gaya 1", "SESUDAH gaya 3"]):
        y0 = 64 + k * 118
        crop = img_a.crop((220, y0, 460, y0 + 72)).resize((720, 216), Image.NEAREST)
        dz.text((24, zy + 100), label, font=f(15), fill=DIM)
        zoom.paste(crop, (200, zy))
        zy += 232
    combo = Image.new("RGB", (1200, img_a.height + zoom.height), BG)
    combo.paste(img_a, (0, 0))
    combo.paste(zoom, (0, img_a.height))
    combo.save(p_a)
    print("saved", p_a, combo.size)

    # B: peaks progresif 25% — waveform kiri, datar redup kanan.
    img_b = panel(
        None,
        "SIMULASI — peaks progresif (PCM sintetis, 40/160 bucket ter-decode, 0:32/4:49)",
        [
            ("gaya 1 Gelombang", lambda o, x0, x1, cy, h: draw_style1(
                None, o, x0, x1, cy, h, prog, RATIO)),
            ("gaya 3 mengalir", lambda o, x0, x1, cy, h: draw_style3(
                None, o, x0, x1, cy, h, prog, RATIO)),
        ],
    )
    p_b = os.path.join(OUT, "wine-fix4-peaks-sim-progressive.png")
    img_b.save(p_b)
    print("saved", p_b, img_b.size)


if __name__ == "__main__":
    main()
