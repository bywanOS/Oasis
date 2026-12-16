#!/usr/bin/env python3
"""Mock preview 0.1.53: ◧◨ balik, back/forward panah tipis, Login hilang dari titlebar.
MOCK — digambar PIL dari geometri kode (oasis::half_square_fill_rect /
thin_arrow_points), BUKAN screenshot app. Cek piksel di akhir skrip."""
from PIL import Image, ImageDraw, ImageFont

W, H = 1600, 1280
BG = (1, 9, 12)
PANEL = (9, 34, 44)
CARD = (16, 48, 60)
TURQ = (62, 214, 197)
INK = (240, 244, 243)
DIM = (140, 160, 158)
WHITE = (255, 255, 255)

img = Image.new("RGB", (W, H), BG)
d = ImageDraw.Draw(img)
try:
    f_title = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 26)
    f_lab = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 22)
    f_small = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 18)
except OSError:
    f_title = f_lab = f_small = ImageFont.load_default()


def half_square(cx, cy, size, left_filled, col):
    h = size / 2
    if left_filled:
        d.rectangle([cx - h, cy - h, cx, cy + h], fill=col)
    else:
        d.rectangle([cx, cy - h, cx + h, cy + h], fill=col)
    d.rectangle([cx - h, cy - h, cx + h, cy + h], outline=col, width=2)


def chevron(cx, cy, size, left, col):
    a, hh = size * 0.5, size * 0.7
    s = 1 if left else -1
    d.line([(cx + a * s, cy - hh), (cx - a * s, cy), (cx + a * s, cy + hh)], fill=col, width=3)


def thin_arrow(cx, cy, size, left, col):
    h, hl, hh = size / 2, size * 0.35, size * 0.28
    if left:
        tip = (cx - h, cy)
        d.line([tip, (cx + h, cy)], fill=col, width=2)
        d.line([(cx - h + hl, cy - hh), tip, (cx - h + hl, cy + hh)], fill=col, width=2)
    else:
        tip = (cx + h, cy)
        d.line([(cx - h, cy), tip], fill=col, width=2)
        d.line([(cx + h - hl, cy - hh), tip, (cx + h - hl, cy + hh)], fill=col, width=2)


def panel(x, y, w, h, title):
    d.rounded_rectangle([x, y, x + w, y + h], radius=18, fill=PANEL)
    d.text((x + 20, y + 14), title, font=f_title, fill=INK)


# Panel A: toggle sidebar (kiri: sebelum chevron, kanan: sesudah half-square)
panel(20, 20, 770, 300, "A. Toggle sidebar")
d.text((50, 90), "SEBELUM: chevron (alpha 0,55)", font=f_lab, fill=DIM)
chevron(150, 190, 28, True, (62, 214, 197))
d.text((420, 90), "SESUDAH: kiri-terisi (0,55)", font=f_lab, fill=TURQ)
half_square(520, 190, 28, True, TURQ)
d.text((50, 260), "terbuka = kiri-terisi  |  ciut/sembunyi = kanan-terisi", font=f_small, fill=DIM)

# Panel B: slide pill
panel(810, 20, 770, 300, "B. Pill slide — SEBELUM vs SESUDAH")
d.text((840, 90), "SEBELUM: chevron di pill 40x80", font=f_lab, fill=DIM)
d.rounded_rectangle([860, 140, 900, 220], radius=20, fill=(5, 13, 18))
chevron(880, 180, 24, True, WHITE)
d.text((1210, 90), "SESUDAH: kiri-terisi", font=f_lab, fill=TURQ)
d.rounded_rectangle([1230, 140, 1270, 220], radius=20, fill=(5, 13, 18))
half_square(1250, 180, 20, True, WHITE)
d.text((840, 260), "pill kiri = kiri-terisi  |  pill kanan = kanan-terisi", font=f_small, fill=DIM)

# Panel C: back/forward
panel(20, 340, 770, 300, "C. Back/forward — SEBELUM vs SESUDAH")
d.text((50, 410), "SEBELUM: chevron ‹ › stroke 3,0", font=f_lab, fill=DIM)
chevron(150, 500, 28, True, INK)
chevron(230, 500, 28, False, INK)
d.text((420, 410), "SESUDAH: panah tipis, stroke 2,0", font=f_lab, fill=TURQ)
thin_arrow(520, 500, 28, True, INK)
thin_arrow(600, 500, 28, False, INK)
d.text((50, 570), "persis screenshot 02:32 WIB Mr Wan", font=f_small, fill=DIM)

# Panel D: titlebar kanan — Login hilang (dua baris)
panel(810, 340, 770, 300, "D. Titlebar kanan — Login DIHAPUS")
d.text((840, 410), "SEBELUM: [gear][login][Min][Max][Close]", font=f_lab, fill=DIM)
for i, lab in enumerate(["G", "L", "-", "[]", "x"]):
    x0 = 840 + i * 110
    d.rounded_rectangle([x0, 450, x0 + 80, 510], radius=10, fill=CARD)
    d.text((x0 + 30, 465), lab, font=f_lab, fill=INK)
d.text((840, 525), "login ada di tengah — dihapus", font=f_small, fill=DIM)
d.text((840, 555), "SESUDAH: [gear][Min][Max][Close]", font=f_lab, fill=TURQ)
for i, lab in enumerate(["G", "-", "[]", "x"]):
    x0 = 840 + i * 110
    d.rounded_rectangle([x0, 585, x0 + 80, 625], radius=10, fill=CARD)
    d.text((x0 + 30, 595), lab, font=f_lab, fill=INK)

# Panel E bawah: NP hide/show + edge handle
panel(20, 660, 1560, 300, "E. Panel Now Playing + edge handle — SESUDAH 0.1.53")
d.text((50, 730), "Tombol hide NP:", font=f_lab, fill=INK)
d.text((50, 765), "panel di kanan = kanan-terisi", font=f_small, fill=DIM)
half_square(90, 860, 24, False, DIM)
d.text((560, 730), "Tab show NP:", font=f_lab, fill=INK)
d.text((560, 765), "panel sembunyi = kiri-terisi", font=f_small, fill=DIM)
half_square(600, 860, 24, True, TURQ)
d.text((1070, 730), "Edge handle tepi kiri:", font=f_lab, fill=INK)
d.text((1070, 765), "sidebar sembunyi = kanan-terisi", font=f_small, fill=DIM)
half_square(1110, 860, 24, False, TURQ)
d.text((50, 915), "Alpha toggle tetap 0,55 (samar tapi kelihatan) — bukan balik kontras penuh.", font=f_small, fill=DIM)

d.text((20, 1000), "MOCK — digambar PIL dari geometri kode, BUKAN screenshot app. Verifikasi live butuh install di laptop.", font=f_small, fill=DIM)
d.text((20, 1030), "0.1.53: half-square balik (04:14 WIB) + panah tipis (04:15 WIB) + Login cuma di Settings (04:15 WIB).", font=f_small, fill=DIM)

out = "docs/batch53/preview-v0153-toggle.png"
img.save(out)

# --- cek piksel ---
px = img.load()
checks = [
    ("A sesudah ◧ isi kiri TURQ", px[520 - 7, 190] == TURQ),
    ("A sesudah ◧ kanan kosong (bg panel)", px[520 + 7, 190] == PANEL),
    ("B sesudah ◧ isi kiri putih", px[1250 - 5, 180] == WHITE),
    ("C sesudah ← shaft INK", px[520 - 7, 500] == INK or px[520, 500] == INK),
    ("C sesudah → ujung kanan INK", px[600 + 13, 500] == INK),
    ("E hide kanan-terisi isi kanan DIM", px[90 + 6, 860] == DIM),
]
fails = [n for n, ok in checks if not ok]
print("CEK:", "PASS %d/%d" % (len(checks) - len(fails), len(checks)))
for n, ok in checks:
    print(("  OK  " if ok else "  FAIL"), n)
print("saved", out)
raise SystemExit(1 if fails else 0)
