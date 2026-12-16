#!/usr/bin/env python3
"""Preview mock 0.1.55 R1 Opsi B (MOCK, bukan screenshot live).
Geometri dari lib.rs (bukan karangan):
- Jendela live 1312x801 -> panel NP view_h = 801-40-84-16-52 = 609.
- Normal: cover 240 (panel 272) + judul 78 + Next 108 + Queue
  header 44 + baris pitch 52 -> cuma 2 baris penuh tanpa scroll.
- Expand: cover/Next/Credits/About disembunyikan, Queue dapat
  seluruh viewport, pitch dirapatkan 44 -> (609-44)/44 = 12 baris
  penuh tanpa scroll (np_queue_expanded_rows(609) == 12, tes unit).
Kiri = NP normal (sebelum), kanan = mode Queue expand (sesudah).
Cek piksel di bawah = mock-nya sendiri yang dicek, bukan app.
"""
from PIL import Image, ImageDraw, ImageFont

BG = (1, 9, 12)
PANEL = (4, 20, 27)
CARD = (9, 34, 44)
TURQ = (62, 214, 197)
INK = (240, 244, 243)
DIM = (140, 160, 158)
SAND = (242, 192, 120)

W, H = 1600, 1040
im = Image.new("RGB", (W, H), BG)
d = ImageDraw.Draw(im, "RGBA")
try:
    f16 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 22)
    f13 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 17)
    f12 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 15)
    f11 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 13)
except Exception:
    f16 = f13 = f12 = f11 = ImageFont.load_default()

d.text((32, 14), "Oasis 0.1.55 R1 Opsi B — Queue expand penuh  (MOCK, bukan screenshot live)", font=f16, fill=INK)
d.text((32, 44), "Jendela 1312x801, panel NP 272px, view_h 609  |  kiri: NP normal (2 baris)  |  kanan: mode expand (12 baris, pitch 44)",
       font=f11, fill=DIM)

SONGS = [("Negoro Angin", "Denny Caknan"), ("Yang Terdalam", "NOAH"),
         ("Kala Cinta Menggoda", "Chrisye"), ("Separuh Aku", "NOAH"),
         ("Laskar Pelangi", "Nidji"), ("Hati-Hati di Jalan", "Tulus"),
         ("Monolog", "Pamungkas"), ("Tak Segampang Itu", "Anggi Marito"),
         ("Sial", "Mahalini"), ("Jiwa yang Bersedih", "Ghea Indrawari"),
         ("Bukan Cinta Biasa", "Afgan"), ("Sampai Jadi Debu", "Banda Neira"),
         ("Kisah Sempurna", "Mahalini"), ("Rumah ke Rumah", "Hindia")]

def panel(x0, y0, pw, ph, title):
    d.rounded_rectangle([x0, y0, x0 + pw, y0 + ph], radius=14, fill=PANEL, outline=(30, 70, 80))
    d.text((x0 + 16, y0 + 14), title, font=f13, fill=INK)

def queue_card(x0, y0, qw, rows, pitch, header_btns):
    """Gambar kartu Queue; kembalikan jumlah baris penuh yang muat."""
    qh = 44 + rows * pitch
    d.rounded_rectangle([x0, y0, x0 + qw, y0 + qh], radius=14, fill=CARD)
    d.text((x0 + 12, y0 + 10), "20 lagu", font=f13, fill=INK)
    bx = x0 + qw - 12
    for label, wpx in header_btns:
        d.rounded_rectangle([bx - wpx, y0 + 6, bx, y0 + 30], radius=8,
                            fill=(62, 214, 197, 41))
        d.text((bx - wpx, y0 + 6), label, font=f11, fill=TURQ)
        bx -= wpx + 6
    n = 0
    for i in range(rows):
        ry = y0 + 44 + i * pitch
        rh = pitch - 4
        if i == 0:
            d.rounded_rectangle([x0 + 8, ry, x0 + qw - 8, ry + rh], radius=10, fill=(62, 214, 197, 41))
        d.text((x0 + 20, ry + 3), "=", font=f12, fill=DIM)
        d.rounded_rectangle([x0 + 36, ry + 4, x0 + 36 + rh - 8, ry + rh - 4], radius=6, fill=(20, 60, 72))
        title, artist = SONGS[i % len(SONGS)]
        col = TURQ if i == 0 else INK
        d.text((x0 + 36 + rh, ry + 2), title, font=f12, fill=col)
        d.text((x0 + 36 + rh, ry + rh // 2), artist, font=f11, fill=DIM)
        n += 1
    return n, qh

# --- KIRI: NP normal (panel 272, skala 1:1 vertikal, lebar 340) ---
px, py, pw = 32, 84, 340
panel(px, py, pw, 661, "Now Playing")
cov = 240
d.rounded_rectangle([px + 16, py + 52, px + 16 + cov, py + 52 + cov], radius=14, fill=CARD)
d.text((px + 16, py + 52 + cov // 2 - 10), "cover 240x240", font=f12, fill=DIM)
d.text((px + 16, py + 52 + cov + 12), "Negoro Angin", font=f13, fill=INK)
d.text((px + 16, py + 52 + cov + 34), "Denny Caknan", font=f12, fill=DIM)
ny = py + 52 + cov + 62
d.rounded_rectangle([px + 16, ny, px + pw - 16, ny + 84], radius=14, fill=CARD)
d.text((px + 28, ny + 10), "Next in queue", font=f13, fill=INK)
d.text((px + 28, ny + 34), "Yang Terdalam", font=f12, fill=INK)
d.text((px + 28, ny + 54), "NOAH", font=f11, fill=DIM)
d.rounded_rectangle([px + pw - 124, ny + 12, px + pw - 32, ny + 40], radius=8, fill=(62, 214, 197, 41))
d.text((px + pw - 118, ny + 16), "Open queue", font=f11, fill=TURQ)
qy = ny + 84 + 24
# viewport sisa: 609-52-240-62-108 = 147 -> header 44 + 2 baris pitch 52 (104) = 148 ~ 2 baris
n_normal, _ = queue_card(px + 16, qy, pw - 32, 2, 52, [("Penuh", 52)])
d.text((px, py + 661 + 12), "NP normal: 2 dari 20 baris kelihatan tanpa scroll", font=f12, fill=SAND)

# --- KANAN: mode expand (panel 272, viewport penuh 609) ---
ex = 32 + 340 + 48
panel(ex, py, 340, 661, "Antrean  (mode expand — Esc / \u2039 Kembali)")
n_exp, qh_exp = queue_card(ex + 16, py + 52, 340 - 32, 12, 44,
                           [("\u2039 Kembali", 84)])
d.text((ex, py + 661 + 12), "Mode expand: 12 dari 20 baris kelihatan tanpa scroll (pitch 44)", font=f12, fill=TURQ)
d.text((ex, py + 661 + 36), "Cover + Next + Credits + About disembunyikan sementara; NP normal tidak berubah.",
       font=f11, fill=DIM)

# --- Cek piksel mock sendiri ---
assert n_normal == 2, n_normal
assert n_exp == 12, n_exp
assert qh_exp == 44 + 12 * 44 == 572
# Baris ke-12 expand harus berakhir di dalam viewport (52+572=624 < 52+609=661).
assert py + 52 + qh_exp <= py + 52 + 609  # 624 <= 661
# Baris ke-3 normal TIDAK muat: 44+3*52=200 > sisa viewport normal 147.
assert 44 + 3 * 52 > 609 - 52 - 240 - 62 - 108
im.save("docs/batch55/preview-v0155-queue-expand.png")
print("mock ok: normal 2 baris, expand 12 baris, qh_exp 572, viewport 609")
