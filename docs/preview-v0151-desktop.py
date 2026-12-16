#!/usr/bin/env python3
"""Preview mock 0.1.51 (MOCK, bukan screenshot live).
Matriks sebelum/sesudah, angka dari kode + tes unit:
A. Next in queue: SEBELUM (crop ASLI railhide50.png, live 0.1.50)
   pill "Open queue" menimpa teks "Next in queue"; SESUDAH label
   dipangkas sampai pill.left-8 (kode draw.rs, label rect right =
   oq.left-8) — tidak ada tumpang di lebar panel berapa pun.
B. Judul NP: SEBELUM (crop ASLI railhide50.png) "Negor…" —
   124px dicadangkan buat 3 ikon di baris judul; SESUDAH panel
   <300px ikon pindah ke baris artis, judul selebar panel penuh.
C. Panel kanan layar pertama: SEBELUM cover 287 + Queue 20 baris
   terbuka (content ~1875px) mendorong Credits/About jauh ke bawah;
   SESUDAH Queue CIUT default (header 44px saja) — layar pertama
   kembali cover+judul+Next+header Queue, Credits mengintip.
D. Kartu lagu Home: SEBELUM grid vertikal diam (klik = play,
   drag malah nge-play); SESUDAH strip horizontal drag/swipe
   kayak APK — peel + parallax + snap 300ms + pill 48x96.
   (Grid pertama, Quick picks, tiap seksi; List tetap baris.)
Dipertahankan dari 0.1.50: divider Your Library, gear+Login di
titlebar kanan atas, cover responsif ikut lebar panel.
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
RED = (230, 80, 80)

W, H = 1600, 1280
im = Image.new("RGB", (W, H), BG)
d = ImageDraw.Draw(im, "RGBA")
try:
    f15 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 22)
    f13 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 18)
    f12 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 16)
    f11 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 14)
    f10 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 12)
except Exception:
    f15 = f13 = f12 = f11 = f10 = ImageFont.load_default()

d.text((40, 12), "Oasis 0.1.51 — perbaikan regresi 0.1.50: sebelum vs sesudah  (MOCK, bukan screenshot live)",
       font=f15, fill=INK)
d.text((40, 42), "Panel A+B pakai crop ASLI screenshot live 0.1.50 (railhide50.png). Panel C+D skema dari geometri kode.",
       font=f11, fill=DIM)


def panel(x, y, w, h, title):
    d.rounded_rectangle([x, y, x + w, y + h], radius=14, fill=PANEL)
    d.text((x + 16, y + 10), title, font=f13, fill=INK)


def pill(x, y, w, h, label):
    d.rounded_rectangle([x, y, x + w, y + h], radius=8, fill=(13, 43, 39))
    d.text((x + 12, y + 6), label, font=f12, fill=TURQ)


# ---- A. Next in queue (y=80, h=300) ----
panel(40, 80, 760, 300, "A. Next in queue — SEBELUM (live 0.1.50) vs SESUDAH")
d.text((56, 120), "SEBELUM — crop asli railhide50.png:", font=f11, fill=DIM)
before_a = Image.open("docs/batch50/crop-rail-next.png")
before_a = before_a.resize((355, 105), Image.LANCZOS)
im.paste(before_a, (56, 146))
d.text((56, 296), "Pill menimpa teks: 'Next in queu[e]' ketutup.", font=f11, fill=RED)
d.text((440, 120), "SESUDAH — label berhenti sebelum pill:", font=f11, fill=DIM)
d.rounded_rectangle([440, 146, 784, 246], radius=14, fill=CARD)
d.text((456, 158), "Next in queue", font=f13, fill=INK)
pill(640, 158, 128, 30, "Open queue")
d.text((456, 192), "Teh Hijau", font=f13, fill=INK)
d.text((456, 216), "Tulus", font=f12, fill=DIM)
d.text((440, 296), "Label rect right = pill.left - 8. Nol tumpang.", font=f11, fill=TURQ)
# anchor: after-panel label text must end before pill starts (x<640)
# (dicek piksel: area (620..640, 165..185) = CARD bg, bukan teks/pill)

# ---- B. Judul NP (y=400, h=300) ----
panel(40, 400, 760, 300, "B. Judul Now Playing panel sempit — SEBELUM vs SESUDAH")
d.text((56, 440), "SEBELUM — crop asli railhide50.png:", font=f11, fill=DIM)
before_b = Image.open("docs/batch50/crop-rail-title.png")
before_b = before_b.resize((355, 75), Image.LANCZOS)
im.paste(before_b, (56, 466))
d.text((56, 586), "'Negoro Angin' kepotong jadi 'Negor…'", font=f11, fill=RED)
d.text((440, 440), "SESUDAH — ikon pindah ke baris artis:", font=f11, fill=DIM)
d.rounded_rectangle([440, 466, 784, 556], radius=14, fill=CARD)
d.text((456, 478), "Negoro Angin", font=f13, fill=INK)
d.text((456, 508), "Denny Caknan", font=f12, fill=DIM)
for cx in (700, 736, 772):
    d.ellipse([cx - 11, 513, cx + 11, 535], outline=TURQ, width=2)
d.text((440, 586), "Panel <300px: judul selebar penuh, ikon di baris artis.", font=f11, fill=TURQ)

# ---- C. Panel kanan (y=80, h=620) kanan ----
panel(840, 80, 720, 620, "C. Panel kanan, layar pertama — SEBELUM vs SESUDAH")
# sebelum: kolom kiri
d.text((856, 120), "SEBELUM (0.1.50)", font=f11, fill=RED)
d.rounded_rectangle([856, 146, 1170, 300], radius=12, fill=CARD)
d.rectangle([872, 162, 1154, 284], fill=(120, 40, 40))
d.text((880, 230), "cover 287px", font=f11, fill=INK)
d.text((856, 310), "Negoro Angin", font=f13, fill=INK)
d.text((856, 336), "Next in queue", font=f12, fill=DIM)
d.text((856, 362), "Queue · 20 lagu — TERBUKA", font=f12, fill=DIM)
for i in range(5):
    yy = 388 + i * 26
    d.rounded_rectangle([856, yy, 1170, yy + 22], radius=6, fill=CARD)
    d.text((868, yy + 3), "♪  lagu antrean…", font=f11, fill=DIM)
d.text((856, 528), "…15 baris lagi di bawah…", font=f11, fill=DIM)
d.text((856, 556), "Credits + About: jauh di bawah, harus scroll", font=f11, fill=RED)
d.text((856, 584), "panjang isi ≈ 1875px di viewport ≈ 650px", font=f11, fill=DIM)
# sesudah: kolom kanan
d.text((1200, 120), "SESUDAH (0.1.51)", font=f11, fill=TURQ)
d.rounded_rectangle([1200, 146, 1514, 300], radius=12, fill=CARD)
d.rectangle([1216, 162, 1498, 284], fill=(120, 40, 40))
d.text((1224, 230), "cover 287px", font=f11, fill=INK)
d.text((1200, 310), "Negoro Angin", font=f13, fill=INK)
d.text((1200, 336), "Next in queue", font=f12, fill=DIM)
d.rounded_rectangle([1200, 362, 1514, 398], radius=8, fill=CARD)
d.text((1212, 372), "Queue · 20 lagu  ▸  (ciut default)", font=f12, fill=INK)
d.rounded_rectangle([1200, 408, 1514, 500], radius=8, fill=CARD)
d.text((1212, 420), "Credits", font=f13, fill=INK)
d.text((1212, 446), "Judul  Negoro Angin", font=f11, fill=DIM)
d.text((1212, 466), "Artis  Denny Caknan", font=f11, fill=DIM)
d.text((1200, 516), "Credits mengintip di layar pertama;", font=f11, fill=TURQ)
d.text((1200, 540), "About satu putaran wheel. Isi ≈ 835px.", font=f11, fill=TURQ)
d.text((1200, 584), "Cover tetap responsif (287 di panel 319).", font=f11, fill=DIM)

# ---- D. Kartu Home (y=720, h=520) ----
panel(40, 720, 1520, 520, "D. Kartu lagu Home — SEBELUM grid diam vs SESUDAH strip slide kayak APK")
d.text((56, 760), "SEBELUM (0.1.46–0.1.50): grid 3 kolom, diam. Drag kartu = klik = play, lagu restart.", font=f11, fill=RED)
for i in range(3):
    xx = 56 + i * 170
    d.rounded_rectangle([xx, 786, xx + 150, 936], radius=14, fill=CARD)
    d.rectangle([xx + 8, 794, xx + 142, 906], fill=(40, 90, 70))
    d.text((xx + 12, 912), ["Negoro Angin", "Teh Hijau", "Dunia Yang Nanti"][i], font=f12, fill=INK)
d.text((56, 956), "0.1.50 men-strip-kan cuma playlist di bawah lipatan — kartu lagu yang dilihat tetap grid.", font=f11, fill=DIM)
d.text((56, 986), "SESUDAH (0.1.51): SATU baris strip — drag ikut jari, snap 300ms, peel + parallax, pill 48×96.", font=f11, fill=TURQ)
for i in range(3):
    xx = 56 + i * 170
    d.rounded_rectangle([xx, 1024, xx + 150, 1174], radius=14, fill=CARD)
    d.rectangle([xx + 8, 1032, xx + 142, 1144], fill=(40, 90, 70))
    d.text((xx + 12, 1150), ["Negoro Angin", "Teh Hijau", "Dunia Yang Nanti"][i], font=f12, fill=INK)
# kartu ke-4 mengintip dari celah (peel)
d.rounded_rectangle([566, 1024, 620, 1174], radius=14, fill=CARD)
d.rectangle([574, 1032, 612, 1144], fill=(40, 90, 70))
# pill slide kanan
d.rounded_rectangle([520, 1051, 568, 1147], radius=24, fill=(10, 30, 36))
d.polygon([(536, 1075), (556, 1099), (536, 1123)], fill=TURQ)
d.text((640, 1080), "‹ drag ›  •  klik |dx|<6 tetap play  •  List tetap baris", font=f12, fill=INK)

im.save("docs/preview-v0151-desktop.png")

# ---- cek piksel mock sendiri ----
px = im.load()


def near(p, target, tol=2):
    return all(abs(a - b) <= tol for a, b in zip(p, target))


checks = []
# A sesudah: celah antara label dan pill (x 630..638, y 165..180) = CARD bg, bukan pill TURQ-dim
checks.append(("A celah label-pill", px[634, 172] == CARD))
# A sesudah: pill ada (x 700, y 173) = TURQ-dim (13,43,39) ± antialiasing
checks.append(("A pill ada", near(px[700, 173], (13, 43, 39))))
# B sesudah: judul penuh — teks di x 560 y 490 bukan bg (ada piksel terang)
row_b = [px[x, 490] for x in range(456, 580)]
checks.append(("B judul penuh", any(sum(p) > 300 for p in row_b)))
# C sesudah: header Queue ciut ada (CARD) di (1350, 394) — di bawah garis teks
checks.append(("C queue ciut", px[1350, 394] == CARD))
# C sesudah: Credits mengintip (CARD) di (1350, 450)
checks.append(("C credits", px[1350, 450] == CARD))
# D sesudah: pill slide ada (x 528, y 1062) = gelap (10,30,36), di luar chevron
checks.append(("D pill slide", px[528, 1062] == (10, 30, 36)))
for name, ok in checks:
    print(("PASS " if ok else "FAIL ") + name)
assert all(ok for _, ok in checks), "cek piksel mock gagal"
print("preview-v0151-desktop.png OK", im.size)
