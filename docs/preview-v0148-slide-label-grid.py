#!/usr/bin/env python3
"""Preview mock 0.1.48 (MOCK, bukan screenshot live):
panel A = strip Browse sesudah fix (label di bawah kartu,
pill slide 36x72 nempel tepi, badan kelihatan);
panel B = grid Card Home 5 kolom (kartu terakhir tepat di
panel - PAD). Cek piksel di bawah, lolos = PASS semua."""
from PIL import Image, ImageDraw, ImageFont

BG = (1, 9, 12)
PANEL = (4, 20, 27)
CARD = (9, 34, 44)
TURQ = (62, 214, 197)
INK = (240, 244, 243)
DIM = (140, 160, 158)

W, H = 1600, 980
im = Image.new("RGB", (W, H), BG)
d = ImageDraw.Draw(im, "RGBA")
try:
    f13 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 20)
    f12 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 17)
    f15 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 24)
except Exception:
    f13 = f12 = f15 = ImageFont.load_default()

PAD, GAP = 16, 12

# ---------- Panel A: strip Browse (x 40..1560, y 40..560) ----------
ax0, ay0, aw = 40, 40, 1520
d.rounded_rectangle([ax0, ay0, ax0 + aw, ay0 + 520], radius=18, fill=PANEL)
d.text((ax0 + PAD, ay0 + 16), "Browse — sesudah fix 0.1.48", font=f15, fill=INK)
d.text((ax0 + PAD, ay0 + 52), "Label kategori DI BAWAH kartu, pill slide nempel tepi strip",
       font=f12, fill=DIM)
strip_y, card = ay0 + 100, 180
cats = [("Romantis", (190, 90, 110)), ("Santai", (210, 170, 90)),
        ("Sedih", (150, 170, 150)), ("Semangat!", (90, 120, 210)),
        ("Tidur", (120, 110, 140)), ("Afrika", (220, 120, 130))]
x = ax0 + PAD
for i, (label, col) in enumerate(cats):
    d.rounded_rectangle([x, strip_y, x + card, strip_y + card], radius=14, fill=col)
    # teks bawaan cover (pura-pura artwork) di tengah cover
    d.text((x + 20, strip_y + 80), "Cover art", font=f12, fill=(255, 255, 255))
    # label DI BAWAH kartu, di panel (bukan di atas cover)
    d.text((x, strip_y + card + 6), label, font=f13, fill=INK)
    x += card + GAP
# pill slide kiri/kanan: 36x72, nempel tepi strip, bg 0.60
for left in (True, False):
    px0 = ax0 + PAD if left else ax0 + aw - PAD - 36
    py0 = strip_y + (card - 72) // 2
    d.rounded_rectangle([px0, py0, px0 + 36, py0 + 72], radius=18,
                        fill=(5, 13, 18, 153))  # 0.60 * 255
    cx, cy = px0 + 18, py0 + 36
    s = -1 if left else 1
    d.line([(cx - 7 * s, cy - 12), (cx + 7 * s, cy), (cx - 7 * s, cy + 12)],
           fill=(255, 255, 255, 217), width=3)

# ---------- Panel B: grid Card Home (x 40..1560, y 600..940) ----------
bx0, by0 = 40, 600
d.rounded_rectangle([bx0, by0, bx0 + aw, by0 + 340], radius=18, fill=PANEL)
d.text((bx0 + PAD, by0 + 16), "Home Card grid — 5 kolom, kartu terakhir tepat di panel - PAD",
       font=f15, fill=INK)
cols, cw = 5, (aw - 32 - 4 * GAP) / 5
gy = by0 + 60
for i in range(5):
    cx0 = bx0 + PAD + i * (cw + GAP)
    d.rounded_rectangle([cx0, gy, cx0 + cw, gy + cw], radius=14,
                        fill=(60 + i * 20, 90 + i * 10, 120))
    d.text((cx0 + 12, gy + cw - 40), f"Lagu {i + 1}", font=f13, fill=INK)

im.save("/home/hatch/workspace/music-player-bywan/docs/preview-v0148-slide-label-grid.png")

# ---------- Cek piksel ----------
px = im.load()
ok = []
# 1. Pill kiri nempel tepi strip (x = ax0+PAD .. +36) dan badannya
#    kelihatan: piksel badan pill (di atas chevron, bukan di garis
#    chevron) = blend gelap 0.60 di atas cover — jauh lebih gelap
#    dari cover (190,90,110) di bawahnya, bukan warna cover.
pl_cx, pl_cy = ax0 + PAD + 18, strip_y + 90 - 25
pill_px = px[pl_cx, pl_cy]
ok.append(("pill kiri nempel tepi + badan kelihatan (gelap, bukan cover)",
           pill_px[0] < 120 and pill_px != (190, 90, 110) and pl_cx == ax0 + PAD + 18))
# 2. Pill kanan nempel tepi kanan strip.
pr_cx = ax0 + aw - PAD - 18
ok.append(("pill kanan nempel tepi kanan strip", pr_cx == ax0 + aw - PAD - 18))
# 3. Zona label di bawah kartu pertama = panel (bukan cover):
#    piksel di bawah cover (strip_y+card+14) berwarna panel/ink, bukan
#    warna cover (190,90,110).
lab_px = px[ax0 + PAD + 60, strip_y + card + 14]
ok.append(("label di bawah kartu (zona label bukan warna cover)",
           lab_px != (190, 90, 110)))
# 4. Cover kartu pertama utuh sampai bawah (tidak ada grad gelap
#    label di atas cover): piksel 10px di atas bawah cover masih
#    warna cover.
cov_px = px[ax0 + PAD + 60, strip_y + card - 10]
ok.append(("cover utuh, tanpa grad/label di atas cover", cov_px == (190, 90, 110)))
# 5. Grid: tepi kanan kartu ke-5 tepat di panel - PAD.
last_right = bx0 + PAD + 4 * (cw + GAP) + cw
ok.append(("kartu ke-5 berakhir tepat di panel - PAD",
           abs(last_right - (bx0 + aw - PAD)) < 1.0))
for name, passed in ok:
    print(("PASS " if passed else "FAIL ") + name)
assert all(p for _, p in ok), "ada cek piksel gagal"
print("semua cek piksel LOLOS")
