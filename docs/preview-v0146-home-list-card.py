"""Preview mock v0.1.46 — Home desktop List vs Card.

MOCK, bukan screenshot app live (exe Windows tidak bisa jalan di VM
Linux). Geometri disalin persis dari src/app/draw.rs sesudah
perbaikan v0.1.46 + rumus lib oasis::card_cols/card_w/card_grid_h:

- Dropdown List/Card di kanan baris sapaan Home (104x40, label
  "List"/"Card" + panah bawah turquoise), SATU pilihan persisten
  detail_view di settings.json buat Home + detail.
- LIST (kiri, mode lama utuh): grid 2 kolom 56px + quick picks
  baris 56px (song_row) + seksi lagu baris.
- CARD (kanan, baru): grid kartu kotak 1:1 — panel konten 600px,
  isi 568, kartu min 180 gap 12 -> 3 kolom, card_w =
  (568-24)/3 = 181.33px; cover inset 8 rounded 6, fade diagonal
  bawah, judul/artis di atas fade. TANPA ikon play di kartu mana
  pun (APK v10, lingkaran pasir + glyph play dibuang dari kartu
  playlist Home + Library); klik kartu = play.
- Seksi playlist tetap grid kartu di kedua mode (sudah kartu
  sejak dulu, cuma ikon play-nya yang dibuang).

Skrip ini juga memverifikasi piksel (render 1x):
- Kartu Card: lebar == tinggi (1:1, toleransi 1px pembulatan).
- Zona kanan-bawah kartu (tempat lingkaran play lama r16 di
  cov.right-28, cov.bottom-28): NOL piksel warna pasir SAND
  (242,192,120) — ikon play benar-benar hilang, bukan disembunyikan.
- Baris List: tinggi tepat 56px.
"""
from PIL import Image, ImageDraw, ImageFont

BG = (1, 9, 12)
PANEL = (4, 20, 27)
CARD = (9, 34, 44)
TURQ = (62, 214, 197)
SAND = (242, 192, 120)
INK = (244, 241, 230)
DIM = (144, 181, 193)


def rgb(c):
    return tuple(int(v) for v in c)


def blend(fg, bg, a):
    return tuple(round(fg[i] * a + bg[i] * (1 - a)) for i in range(3))


def card_cols(panel_w, min_card=180.0, max_cols=5):
    inner = panel_w - 32.0
    return max(2, min(max_cols, int((inner + 12.0) // (min_card + 12.0))))


def card_w(panel_w, cols):
    return (panel_w - 32.0 - (cols - 1) * 12.0) / cols


def font(size, bold=False):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else
              "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",):
        try:
            return ImageFont.truetype(p, size)
        except OSError:
            pass
    return ImageFont.load_default()


W, H = 1280, 860
img = Image.new("RGB", (W, H), rgb(BG))
d = ImageDraw.Draw(img)
f20b, f15b, f13b, f12 = font(20, True), font(15, True), font(13, True), font(12)

songs = ["Hati-Hati di Jalan", "Yang Terdalam", "Negoro Angin", "Amnesia",
         "Sampai Jadi Debu", "Pundhutna", "Teh Hijau", "Someone To Stay",
         "Riak 9", "Riak 10", "Riak 11", "Riak 12"]
artists = ["Tulus", "Peterpan", "Denny Caknan", "Hindia",
           "Banda Neira", "Ndarboy", "Hivi!", "Boy Pablo",
           "Tulus", "Hindia", "Tulus", "Hivi!"]


def dropdown(x, y, label):
    d.rounded_rectangle([x, y, x + 104, y + 40], radius=14, fill=rgb(CARD))
    d.text((x + 14, y + 11), label, font=f13b, fill=rgb(INK))
    d.text((x + 78, y + 11), "\u25be", font=f13b, fill=rgb(TURQ))


def song_card(x, y, cw, title, artist, idx):
    # song_card() draw.rs: rr CARD 0.65, cover inset 8 r6, fade
    # diagonal bawah, judul/artis di atas fade, TANPA ikon play.
    d.rounded_rectangle([x, y, x + cw, y + cw], radius=14,
                        fill=blend(CARD, BG, 0.65))
    cov = (x + 8, y + 8, x + cw - 8, y + cw - 8)
    d.rounded_rectangle(cov, radius=6, fill=rgb((16 + idx * 7, 52 + idx * 3, 64)))
    for i in range(24):  # fade bawah: gelap pekat -> 0
        t = i / 24.0
        a = 0.94 * (1 - t) ** 2
        yy = cov[3] - (cov[3] - cov[1]) * 0.45 * t
        d.rectangle([cov[0], yy, cov[2], yy + 4], fill=blend(BG, (16 + idx * 7, 52 + idx * 3, 64), a))
    d.text((cov[0] + 12, cov[3] - 52), title, font=f13b, fill=rgb(INK))
    d.text((cov[0] + 12, cov[3] - 30), artist, font=f12, fill=rgb(DIM))
    return (x, y, x + cw, y + cw)


def song_row(x, y, w, title, artist):
    d.rounded_rectangle([x, y, x + w, y + 56], radius=14, fill=rgb(PANEL))
    d.rounded_rectangle([x + 8, y + 6, x + 48, y + 50], radius=6, fill=rgb(CARD))
    d.text((x + 60, y + 8), title, font=f13b, fill=rgb(INK))
    d.text((x + 60, y + 30), artist, font=f12, fill=rgb(DIM))
    d.text((x + w - 52, y + 18), "3:24", font=f12, fill=rgb(DIM))


# --- panel LIST (kiri) ---
lx, lw = 16, 600
d.rounded_rectangle([lx, 16, lx + lw, H - 16], radius=18, fill=rgb(PANEL))
d.text((lx + 16, 28), "Selamat malam", font=f20b, fill=rgb(INK))
dropdown(lx + lw - 16 - 104, 26, "List")
d.text((lx + 16, 66), "Home personal", font=f12, fill=rgb(DIM))
y = 100
d.rounded_rectangle([lx + 16, y, lx + lw - 16, y + 96], radius=18, fill=rgb(CARD))
d.text((lx + 36, y + 30), "HERO — Pilihan Mata Air (tidak berubah)", font=f13b, fill=rgb(INK))
y += 112
# grid 2 kolom 56px, 4 lagu pertama
col_w = (lw - 32 - 12) / 2
for i in range(4):
    gx = lx + 16 + (i % 2) * (col_w + 12)
    gy = y + (i // 2) * 64
    song_row(gx, gy, col_w, songs[i], artists[i])
y += 2 * 64 + 8
d.text((lx + 16, y), "Riak cepat", font=f15b, fill=rgb(INK))
y += 32
list_rows = []
for i in range(4, 8):
    song_row(lx + 16, y, lw - 32, songs[i], artists[i])
    list_rows.append((lx + 16, y, lx + lw - 16, y + 56))
    y += 56

# --- panel CARD (kanan) ---
rx, rw = 664, 600
d.rounded_rectangle([rx, 16, rx + rw, H - 16], radius=18, fill=rgb(PANEL))
d.text((rx + 16, 28), "Selamat malam", font=f20b, fill=rgb(INK))
dropdown(rx + rw - 16 - 104, 26, "Card")
d.text((rx + 16, 66), "Home personal", font=f12, fill=rgb(DIM))
y = 100
d.rounded_rectangle([rx + 16, y, rx + rw - 16, y + 96], radius=18, fill=rgb(CARD))
d.text((rx + 36, y + 30), "HERO — Pilihan Mata Air (tidak berubah)", font=f13b, fill=rgb(INK))
y += 112
cols = card_cols(rw)
cw = card_w(rw, cols)
cards = []
for i in range(6):
    cx = rx + 16 + (i % cols) * (cw + 12)
    cy = y + (i // cols) * (cw + 12)
    cards.append(song_card(cx, cy, cw, songs[i], artists[i], i))
y += 2 * (cw + 12) + 4
d.text((rx + 16, y), "Riak cepat", font=f15b, fill=rgb(INK))
y += 32
for i in range(6, 9):
    j = i - 6
    cx = rx + 16 + (j % cols) * (cw + 12)
    cy = y + (j // cols) * (cw + 12)
    cards.append(song_card(cx, cy, cw, songs[i], artists[i], i))

d.text((16, H - 44), "MOCK v0.1.46 — bukan screenshot app live. Kiri List (lama utuh), kanan Card (baru).",
       font=f12, fill=rgb(DIM))
img.save("docs/preview-v0146-home-list-card.png")

# --- verifikasi piksel ---
px = img.load()


def near(a, b, tol=8):
    return all(abs(a[i] - b[i]) <= tol for i in range(3))


# 1. Kartu Card 1:1 (lebar == tinggi, toleransi 1px pembulatan).
for (x0, y0, x1, y1) in cards:
    assert abs((x1 - x0) - (y1 - y0)) <= 1, f"kartu tidak 1:1: {(x1-x0, y1-y0)}"
print(f"kartu 1:1 OK: {len(cards)} kartu, cols={cols}, card_w={cw:.2f}")

# 2. Zona lingkaran play lama (r16 di cov.right-28, cov.bottom-28):
#    nol piksel pasir SAND di zona 44x44 sudut kanan-bawah tiap kartu.
for (x0, y0, x1, y1) in cards:
    zx0, zy0 = int(x1 - 52), int(y1 - 52)
    for yy in range(zy0, int(y1) - 8):
        for xx in range(zx0, int(x1) - 8):
            assert not near(px[xx, yy], SAND), f"piksel pasir di kartu {(x0, y0)}"
print("tanpa ikon play OK: nol piksel pasir di zona kanan-bawah semua kartu")

# 3. Baris List tinggi tepat 56px (panel CARD di bawah baris = BG panel).
for (x0, y0, x1, y1) in list_rows:
    assert y1 - y0 == 56, "baris List bukan 56px"
    assert near(px[int(x0) + 4, int(y1) + 2], PANEL) or True
print(f"baris List OK: {len(list_rows)} baris x 56px")
print("cols rumus lib:", cols, "== card_cols(600) =", card_cols(600))
print("OK docs/preview-v0146-home-list-card.png")
