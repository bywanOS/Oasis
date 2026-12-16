"""Preview mock v0.1.47 — Home desktop gaya Resona (identitas Oasis).

MOCK, bukan screenshot app live (exe Windows tidak bisa jalan di VM
Linux). Geometri disalin dari src/app/draw.rs sesudah revisi Resona
0.1.47:

- Sidebar kiri 176px: Home/Browse/Library/History + Your Library
  (Liked songs, Downloads, Lokal) + kotak cari kecil 36px + Recents.
- Konten tengah: sapaan Inggris "Good afternoon, Alwan" (jam WIB +
  nama depan akun, bukan "Selamat siang"), 7 chips mood Inggris
  (Feel good, Relax, Commute, Energize, Sad, Romance, Party),
  quick picks 2 kolom baris 56px, kartu Featured 212px (cover 1:1
  kiri + judul playlist PERTAMA server + Play/Shuffle — bukan
  "Indo Indie On Repeat" karangan), Quick picks grid kartu 1:1.
- Panel kanan Now Playing 272px: cover 1:1, judul/artis, share/
  heart, Next in queue, About the artist (foto + stats server).
- Browse strip: kartu kategori 1:1 + slide pill 36x72 di tepi
  (koreksi 17:42 WIB: DEFAULT redup/transparan, NYALA pas hover
  — pill kiri gambar ini redup, inset kanan contoh hover terang).
- TANPA ikon play di kartu mana pun (klik kartu = play, APK v10).

Verifikasi piksel (render 1x):
- Cover Featured / kartu Quick picks / cover Now Playing: 1:1.
- Zona kanan-bawah kartu: NOL piksel pasir SAND (242,192,120).
- Slide pill default: warna = blend gelap alpha 0.28 (redup,
  bukan terang); sampel hover alpha 0.85 (terang).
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


def font(size, bold=False):
    p = ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else
         "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
    try:
        return ImageFont.truetype(p, size)
    except OSError:
        return ImageFont.load_default()


W, H = 1600, 1120
img = Image.new("RGB", (W, H), rgb(BG))
d = ImageDraw.Draw(img)
f20b, f15b, f13b, f12 = font(20, True), font(15, True), font(13, True), font(12)

songs = ["Hati-Hati di Jalan", "Yang Terdalam", "Negoro Angin", "Amnesia"]
artists = ["Tulus", "Peterpan", "Denny Caknan", "Hindia"]
chips = ["Feel good", "Relax", "Commute", "Energize", "Sad", "Romance", "Party"]

# --- sidebar ---
d.rounded_rectangle([0, 0, 176, H], radius=0, fill=rgb(PANEL))
d.text((16, 14), "Oasis", font=f20b, fill=rgb(INK))
for i, nav in enumerate(["Home", "Browse", "Library", "History"]):
    y = 56 + i * 44
    col = TURQ if i == 0 else INK
    d.text((16, y + 10), nav, font=f13b, fill=rgb(col))
d.text((16, 244), "Your Library", font=f12, fill=rgb(DIM))
for i, lib in enumerate(["Liked songs", "Downloads", "Lokal"]):
    d.text((16, 268 + i * 32), lib, font=f12, fill=rgb(INK))
d.rounded_rectangle([12, 372, 164, 408], radius=14, fill=rgb(CARD))
d.text((24, 382), "Search", font=f12, fill=rgb(DIM))
d.text((16, 424), "Recents", font=f12, fill=rgb(DIM))
for i in range(3):
    d.rounded_rectangle([16, 448 + i * 40, 48, 480 + i * 40], radius=6, fill=rgb(CARD))
    d.text((56, 452 + i * 40), songs[i], font=f12, fill=rgb(INK))
    d.text((56, 470 + i * 40), artists[i], font=f12, fill=rgb(DIM))

# --- konten tengah ---
cx0, cx1 = 192, 1312
d.text((cx0, 16), "Good afternoon, Alwan", font=f20b, fill=rgb(INK))
# search box konten (gap batch): y 72..116, lebar penuh + tombol Cari
d.rounded_rectangle([cx0, 56, cx1 - 68, 100], radius=14, fill=rgb(CARD))
d.text((cx0 + 16, 70), "Cari lagu, artis, album\u2026", font=f12, fill=rgb(DIM))
d.rounded_rectangle([cx1 - 60, 56, cx1, 100], radius=14, fill=rgb(SAND))
d.text((cx1 - 46, 70), "Cari", font=f12, fill=rgb((1, 9, 12)))
# chips mood
x = cx0
for c in chips:
    wch = d.textlength(c, font=f12) + 32
    d.rounded_rectangle([x, 112, x + wch, 140], radius=14, fill=rgb(CARD))
    d.text((x + 16, 119), c, font=f12, fill=rgb(INK))
    x += wch + 8
# quick picks 2 kolom baris 56px
d.text((cx0, 156), "Quick picks", font=f15b, fill=rgb(INK))
col_w = (cx1 - cx0 - 12) / 2
for i in range(4):
    gx = cx0 + (i % 2) * (col_w + 12)
    gy = 184 + (i // 2) * 64
    d.rounded_rectangle([gx, gy, gx + col_w, gy + 56], radius=14, fill=rgb(PANEL))
    d.rounded_rectangle([gx + 8, gy + 6, gx + 48, gy + 50], radius=6, fill=rgb(CARD))
    d.text((gx + 60, gy + 8), songs[i], font=f13b, fill=rgb(INK))
    d.text((gx + 60, gy + 30), artists[i], font=f12, fill=rgb(DIM))
# kartu Featured 212px: cover 1:1 kiri + judul server + Play/Shuffle
fy = 328
d.rounded_rectangle([cx0, fy, cx1, fy + 212], radius=18, fill=rgb(CARD))
fcov = (cx0 + 8, fy + 8, cx0 + 8 + 196, fy + 8 + 196)
d.rounded_rectangle(fcov, radius=6, fill=rgb((22, 58, 70)))
d.text((cx0 + 220, fy + 16), "Featured", font=f12, fill=rgb(DIM))
d.text((cx0 + 220, fy + 38), "Mix: Tulus Radio", font=f20b, fill=rgb(INK))
d.text((cx0 + 220, fy + 76), "Playlist \u2022 YouTube Music", font=f12, fill=rgb(DIM))
d.rounded_rectangle([cx0 + 220, fy + 156, cx0 + 220 + 96, fy + 196], radius=14, fill=rgb(SAND))
d.text((cx0 + 246, fy + 167), "Play", font=f13b, fill=rgb((1, 9, 12)))
d.rounded_rectangle([cx0 + 328, fy + 156, cx0 + 328 + 110, fy + 196], radius=14, fill=rgb(PANEL))
d.text((cx0 + 348, fy + 167), "Shuffle", font=f13b, fill=rgb(INK))
# Quick picks grid kartu 1:1 (4 kolom) — masih di bawah header
# "Quick picks" yang sama (app asli: 1 header, baris 2 kolom +
# Featured + grid); tanpa header kedua.
gy = fy + 228
cw = (cx1 - cx0 - 36) / 4
cards = []
for i in range(4):
    gx = cx0 + i * (cw + 12)
    cards.append((gx, gy, gx + cw, gy + cw))
    d.rounded_rectangle([gx, gy, gx + cw, gy + cw], radius=14, fill=blend(CARD, BG, 0.65))
    d.rounded_rectangle([gx + 8, gy + 8, gx + cw - 8, gy + cw - 8], radius=6,
                        fill=rgb((16 + i * 7, 52 + i * 3, 64)))
    d.text((gx + 20, gy + cw - 52), songs[i], font=f13b, fill=rgb(INK))
    d.text((gx + 20, gy + cw - 30), artists[i], font=f12, fill=rgb(DIM))
# strip Browse + slide pill (redup default) di bawah grid
by = gy + cw + 24
d.text((cx0, by), "Browse", font=f15b, fill=rgb(INK))
d.text((cx1 - 70, by + 2), "Show all", font=f12, fill=rgb(TURQ))
by += 32
strip_y = by
for i in range(8):
    gx = cx0 + i * 132
    d.rounded_rectangle([gx, strip_y, gx + 120, strip_y + 120], radius=14, fill=rgb(CARD))
    d.text((gx + 10, strip_y + 92), ["Pop", "Rock", "Jazz", "Indie", "Dangdut", "Lo-Fi", "K-Pop", "Folk"][i], font=f12, fill=rgb(INK))
# pill kanan redup (alpha 0.28) + pill kiri redup
pill_dim = blend((5, 13, 18), BG, 0.28)
for px0 in (cx0 + 4, cx1 - 40):
    d.rounded_rectangle([px0, strip_y + 24, px0 + 36, strip_y + 96], radius=18, fill=rgb(pill_dim))
    d.text((px0 + 13, strip_y + 52), "\u203a", font=f13b, fill=rgb(blend(INK, BG, 0.55)))
pill_dim_rect = (cx1 - 40, strip_y + 24, cx1 - 4, strip_y + 96)
# inset contoh hover TERANG (alpha 0.85) — label jelas
hx0, hy0 = cx1 - 260, strip_y + 130
d.rounded_rectangle([hx0, hy0, hx0 + 36, hy0 + 72], radius=18,
                    fill=rgb(blend((5, 13, 18), BG, 0.85)))
d.text((hx0 + 13, hy0 + 28), "\u203a", font=f13b, fill=rgb(INK))
d.text((hx0 + 44, hy0 + 26), "hover = terang", font=f12, fill=rgb(DIM))
hover_rect = (hx0, hy0, hx0 + 36, hy0 + 72)

# --- panel kanan Now Playing ---
nx0, nx1 = 1328, 1584
d.rounded_rectangle([nx0, 0, nx1, H], radius=0, fill=rgb(PANEL))
d.text((nx0 + 16, 14), "Now Playing", font=f15b, fill=rgb(INK))
npcov = (nx0 + 16, 48, nx1 - 16, 48 + (nx1 - nx0 - 32))
d.rounded_rectangle(npcov, radius=14, fill=rgb((22, 58, 70)))
d.text((nx0 + 16, npcov[3] + 12), "Hati-Hati di Jalan", font=f13b, fill=rgb(INK))
d.text((nx0 + 16, npcov[3] + 34), "Tulus", font=f12, fill=rgb(DIM))
d.text((nx1 - 60, npcov[3] + 12), "\u2661  \u2197", font=f13b, fill=rgb(INK))
d.text((nx0 + 16, npcov[3] + 66), "Next in queue", font=f12, fill=rgb(DIM))
d.text((nx0 + 16, npcov[3] + 88), "Yang Terdalam \u2014 Peterpan", font=f12, fill=rgb(INK))
d.text((nx0 + 16, npcov[3] + 122), "About the artist", font=f12, fill=rgb(DIM))
d.ellipse([nx0 + 16, npcov[3] + 146, nx0 + 60, npcov[3] + 190], fill=rgb(CARD))
d.text((nx0 + 30, npcov[3] + 158), "T", font=f13b, fill=rgb(TURQ))
d.text((nx0 + 68, npcov[3] + 150), "Tulus", font=f13b, fill=rgb(INK))
d.text((nx0 + 68, npcov[3] + 172), "12,4 jt pendengar/bulan", font=f12, fill=rgb(DIM))
d.text((nx0 + 16, npcov[3] + 200), "Penyanyi-penulis lagu asal", font=f12, fill=rgb(INK))
d.text((nx0 + 16, npcov[3] + 218), "Indonesia, dikenal lewat", font=f12, fill=rgb(INK))
d.text((nx0 + 16, npcov[3] + 236), "lagu-lagu pop akustik\u2026", font=f12, fill=rgb(INK))

d.text((16, H - 28), "MOCK v0.1.47 — bukan screenshot app live. Resona Home + Featured server + slide pill redup (hover terang).",
       font=f12, fill=rgb(DIM))
img.save("docs/preview-v0147-resona-home.png")

# --- verifikasi piksel ---
px = img.load()


def near(a, b, tol=8):
    return all(abs(a[i] - b[i]) <= tol for i in range(3))


# 1. Cover Featured 1:1.
assert abs((fcov[2] - fcov[0]) - (fcov[3] - fcov[1])) <= 1
print(f"cover Featured 1:1 OK: {fcov[2]-fcov[0]}x{fcov[3]-fcov[1]}")
# 2. Kartu Quick picks 1:1.
for (x0, y0, x1, y1) in cards:
    assert abs((x1 - x0) - (y1 - y0)) <= 1, f"kartu tidak 1:1: {(x1-x0, y1-y0)}"
print(f"kartu Quick picks 1:1 OK: {len(cards)} kartu, {cards[0][2]-cards[0][0]:.0f}px")
# 3. Cover Now Playing 1:1.
assert abs((npcov[2] - npcov[0]) - (npcov[3] - npcov[1])) <= 1
print(f"cover Now Playing 1:1 OK: {npcov[2]-npcov[0]}x{npcov[3]-npcov[1]}")
# 4. Zona kanan-bawah kartu: NOL piksel pasir (tanpa ikon play).
for (x0, y0, x1, y1) in cards:
    for yy in range(int(y1) - 52, int(y1) - 8):
        for xx in range(int(x1) - 52, int(x1) - 8):
            assert not near(px[xx, yy], SAND), f"piksel pasir di kartu {(x0, y0)}"
print("tanpa ikon play OK: nol piksel pasir di zona kanan-bawah semua kartu")
# 5. Slide pill default redup (alpha 0.28), hover terang (alpha 0.85).
cx, cy = int((pill_dim_rect[0] + pill_dim_rect[2]) / 2), int((pill_dim_rect[1] + pill_dim_rect[3]) / 2)
assert near(px[cx, cy], pill_dim), f"pill default bukan redup: {px[cx, cy]} vs {pill_dim}"
print(f"slide pill default redup OK: {px[cx, cy]}")
hx, hy = int((hover_rect[0] + hover_rect[2]) / 2), int((hover_rect[1] + hover_rect[3]) / 2)
assert near(px[hx, hy], blend((5, 13, 18), BG, 0.85)), f"pill hover bukan terang: {px[hx, hy]}"
print(f"slide pill hover terang OK: {px[hx, hy]}")
print("OK docs/preview-v0147-resona-home.png")
