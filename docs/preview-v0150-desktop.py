#!/usr/bin/env python3
"""Preview mock 0.1.50 (MOCK, bukan screenshot live).
Matriks sebelum/sesudah, angka dari kode + tes unit (bukan karangan):
A. Titlebar toggle: SEBELUM disc CARD + glyph setengah persegi
   TURQ alpha 1,0; SESUDAH panah ‹ TURQ alpha 0,35 (hover 0,85),
   tanpa disc + Pengaturan (gear) + Login pindah ke titlebar
   kanan atas (2 sel 46px di samping minimize).
B. Now Playing: SEBELUM isi fix, yang tidak muat hilang diam-diam
   (guard y+.. < bottom), antrean cuma popout; SESUDAH scroll
   vertikal + cover selebar panel + Queue inline (grip = + cover
   + hapus x, lagu diputar highlight) + tombol hide <; pas hide
   muncul tab > di tepi kanan.
C. Slide pill + strip: SEBELUM pill 36x72, slide kartu lompat
   instan; SESUDAH pill 48x96 (chevron +-10/+-18 stroke 3,5),
   kartu masuk peel (fade 0,45->1,0 + parallax cover).
D. Sidebar: SEBELUM tanpa divider, Pengaturan + Login di bawah;
   SESUDAH garis divider 1px di atas Your Library, bawah tinggal
   teks status.
Cek piksel di bawah = mock-nya sendiri yang dicek, bukan app.
"""
from PIL import Image, ImageDraw, ImageFont

BG = (1, 9, 12)
PANEL = (4, 20, 27)
CARD = (9, 34, 44)
TURQ = (62, 214, 197)
TURQ_DIM = (13, 43, 39)
INK = (240, 244, 243)
DIM = (140, 160, 158)
SAND = (242, 192, 120)
RED = (230, 80, 80)
GREEN = (90, 210, 140)

W, H = 1600, 1240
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

d.text((40, 12), "Oasis 0.1.50 — sidebar / Now Playing / strip: sebelum vs sesudah  (MOCK, bukan screenshot live)",
       font=f15, fill=INK)


def blend(fg, bg, a):
    return tuple(round(fg[i] * a + bg[i] * (1 - a)) for i in range(3))


def chevron(dr, cx, cy, size, left, col, width=3):
    # Sama kayak draw.rs: left -> ujung kiri (‹).
    s = 1.0 if left else -1.0
    a = size * 0.5
    h = size * 0.7
    dr.line([(cx + a * s, cy - h), (cx - a * s, cy), (cx + a * s, cy + h)],
            fill=col, width=width, joint="curve")


def textbar(dr, x, y, w, h, col):
    dr.rectangle([x, y, x + w, y + h], fill=col)


def section_title(x, y, label):
    d.text((x, y), label, font=f13, fill=INK)


# ================= A. Titlebar (kiri atas) =================
AX, AY, AW, AH = 40, 60, 760, 250
d.rounded_rectangle([AX, AY, AX + AW, AY + AH], radius=14, fill=PANEL)
section_title(AX + 16, AY + 10, "A. Toggle sidebar + titlebar kanan atas")
# sebelum: disc + setengah persegi
d.text((AX + 16, AY + 48), "SEBELUM", font=f11, fill=DIM)
d.ellipse([AX + 60, AY + 84, AX + 86, AY + 110], fill=CARD)
d.rectangle([AX + 66, AY + 90, AX + 73, AY + 104], fill=TURQ)  # setengah persegi
d.text((AX + 100, AY + 88), "disc + ◧ TURQ penuh", font=f12, fill=INK)
d.text((AX + 16, AY + 128), "Pengaturan + Login di bawah sidebar", font=f12, fill=DIM)
# sesudah: panah faint + gear + login di titlebar
d.text((AX + 380, AY + 48), "SESUDAH", font=f11, fill=TURQ)
faint = blend(TURQ, PANEL, 0.35)
chevron(d, AX + 420, AY + 97, 14, True, faint, 3)
d.text((AX + 440, AY + 88), "‹ faint 0,35", font=f12, fill=INK)
# gear + foto login di baris sendiri (biar tidak menimpa label)
d.ellipse([AX + 404, AY + 128, AX + 428, AY + 152], outline=INK, width=2)
d.ellipse([AX + 413, AY + 137, AX + 419, AY + 143], fill=INK)
d.ellipse([AX + 440, AY + 126, AX + 468, AY + 154], fill=(120, 90, 140))
d.text((AX + 480, AY + 130), "gear · foto login · Min", font=f12, fill=INK)
d.text((AX + 16, AY + 168), "Toggle: panah kayak Resona, tanpa disc, minim contrast (hover 0,85).",
       font=f11, fill=DIM)
d.text((AX + 16, AY + 190), "Pengaturan + Login: 2 sel 46px di samping minimize.",
       font=f11, fill=DIM)
FAINT_PX = (AX + 420, AY + 97 - 5)  # titik tengah lengan atas chevron ‹

# ================= B. Now Playing (kanan atas) =================
BX, BY, BW, BH = 840, 60, 720, 500
d.rounded_rectangle([BX, BY, BX + BW, BY + BH], radius=14, fill=PANEL)
section_title(BX + 16, BY + 10, "B. Panel Now Playing: scroll + Queue inline")
# sebelum: panel kecil, isi terpotong
d.text((BX + 16, BY + 48), "SEBELUM — isi fix, tidak bisa discroll", font=f11, fill=DIM)
d.rounded_rectangle([BX + 16, BY + 72, BX + 180, BY + 236], radius=10, fill=CARD)
d.rounded_rectangle([BX + 32, BY + 88, BX + 164, BY + 220], radius=8, fill=(120, 90, 140))
textbar(d, BX + 200, BY + 84, 90, 12, (170, 180, 178))
textbar(d, BX + 200, BY + 106, 70, 10, (110, 125, 123))
textbar(d, BX + 16, BY + 252, 280, 12, (170, 180, 178))
d.line([(BX + 16, BY + 280), (BX + 330, BY + 280)], fill=RED, width=2)
d.text((BX + 16, BY + 292), "isi di bawah sini hilang diam-diam", font=f11, fill=RED)
d.text((BX + 16, BY + 316), "antrean = popout melayang terpisah", font=f11, fill=DIM)
# sesudah: cover lebar + queue inline + scrollbar
d.text((BX + 380, BY + 48), "SESUDAH — scroll + Queue inline", font=f11, fill=TURQ)
NPX, NPY = BX + 380, BY + 72
d.rounded_rectangle([NPX, NPY, NPX + 320, NPY + 420], radius=10, fill=CARD)
d.text((NPX + 12, NPY + 8), "Now Playing", font=f12, fill=INK)
chevron(d, NPX + 296, NPY + 18, 12, True, DIM, 3)  # tombol hide <
d.rounded_rectangle([NPX + 12, NPY + 36, NPX + 308, NPY + 200], radius=8, fill=(120, 90, 140))
textbar(d, NPX + 12, NPY + 212, 150, 12, (170, 180, 178))
textbar(d, NPX + 12, NPY + 232, 100, 10, (110, 125, 123))
d.rounded_rectangle([NPX + 12, NPY + 252, NPX + 308, NPY + 288], radius=8, fill=(20, 50, 55))
d.text((NPX + 20, NPY + 258), "Next in queue", font=f11, fill=INK)
# queue header + 2 baris
d.text((NPX + 12, NPY + 300), "Queue · 3 lagu", font=f12, fill=INK)
d.text((NPX + 230, NPY + 300), "🗑 ▾ ×", font=f11, fill=DIM)
for i, (tc, hl) in enumerate([((62, 214, 197), True), (INK, False)]):
    ry = NPY + 324 + i * 34
    if hl:
        d.rounded_rectangle([NPX + 12, ry - 2, NPX + 308, ry + 28], radius=6, fill=(20, 60, 55))
    d.line([(NPX + 18, ry + 8), (NPX + 28, ry + 8)], fill=DIM, width=2)  # grip =
    d.line([(NPX + 18, ry + 14), (NPX + 28, ry + 14)], fill=DIM, width=2)
    d.rectangle([NPX + 34, ry, NPX + 58, ry + 24], fill=(120, 90, 140))
    textbar(d, NPX + 66, ry + 2, 120, 10, tc)
    textbar(d, NPX + 66, ry + 16, 80, 8, (110, 125, 123))
    d.text((NPX + 292, ry + 2), "×", font=f12, fill=DIM)
# scrollbar thumb
d.rounded_rectangle([NPX + 312, NPY + 120, NPX + 315, NPY + 200], radius=2, fill=TURQ)
d.text((BX + 16, BY + 360), "Cover selebar panel (skala dgn lebar panel).", font=f11, fill=DIM)
d.text((BX + 16, BY + 382), "Hide → tab › di tepi kanan buat buka lagi.", font=f11, fill=DIM)
d.text((BX + 16, BY + 404), "Queue: grip = · cover · hapus × · highlight.", font=f11, fill=DIM)
d.text((BX + 16, BY + 426), "Wheel di atas panel = scroll panel (bukan list).", font=f11, fill=DIM)
HIDE_PX = (NPX + 296, NPY + 14)  # titik tengah lengan atas chevron hide

# ================= C. Slide pill + strip (kiri bawah) =================
CX, CY, CW, CH = 40, 590, 760, 300
d.rounded_rectangle([CX, CY, CX + CW, CY + CH], radius=14, fill=PANEL)
section_title(CX + 16, CY + 10, "C. Slide pill + strip kartu (peel kayak APK)")
d.text((CX + 16, CY + 48), "SEBELUM — pill 36×72, slide lompat", font=f11, fill=DIM)
d.rounded_rectangle([CX + 30, CY + 90, CX + 66, CY + 162], radius=18, fill=(5, 13, 18))
chevron(d, CX + 48, CY + 126, 12, True, (255, 255, 255), 3)
d.rounded_rectangle([CX + 90, CY + 90, CX + 210, CY + 210], radius=10, fill=CARD)
d.rounded_rectangle([CX + 98, CY + 98, CX + 202, CY + 202], radius=8, fill=(120, 90, 140))
d.text((CX + 16, CY + 224), "Pill kecil, geser kartu = lompat instan.", font=f11, fill=DIM)
d.text((CX + 380, CY + 48), "SESUDAH — pill 48×96 + peel", font=f11, fill=TURQ)
# pill 48x96
PILL = (CX + 420, CY + 84, CX + 468, CY + 180)
d.rounded_rectangle(PILL, radius=24, fill=(5, 13, 18))
chevron(d, CX + 444, CY + 132, 20, True, (255, 255, 255), 4)
# strip: kartu masuk dari celah (fade) + kartu penuh
d.rounded_rectangle([CX + 500, CY + 84, CX + 530, CY + 204], radius=10, fill=CARD)
d.rounded_rectangle([CX + 508, CY + 92, CX + 522, CY + 196], radius=8, fill=(120, 90, 140))
d.rounded_rectangle([CX + 544, CY + 84, CX + 664, CY + 204], radius=10, fill=CARD)
d.rounded_rectangle([CX + 552, CY + 92, CX + 656, CY + 196], radius=8, fill=(110, 150, 145))
d.text((CX + 380, CY + 224), "Kartu masuk melebar dari celah + fade 0,45→1,0,", font=f11, fill=DIM)
d.text((CX + 380, CY + 244), "cover parallax ikut jari, snap 300ms.", font=f11, fill=DIM)
PILL_PX = (CX + 444, CY + 132)  # tengah pill (gelap)

# ================= D. Sidebar divider (kanan bawah) =================
DX, DY, DW, DH = 840, 590, 720, 300
d.rounded_rectangle([DX, DY, DX + DW, DY + DH], radius=14, fill=PANEL)
section_title(DX + 16, DY + 10, "D. Sidebar: divider + bawah tanpa Pengaturan/Login")
d.text((DX + 16, DY + 48), "SEBELUM", font=f11, fill=DIM)
for i, label in enumerate(["Home", "Browse", "Library", "History"]):
    d.text((DX + 24, DY + 78 + i * 26), label, font=f12, fill=DIM)
d.text((DX + 24, DY + 186), "Your Library", font=f12, fill=DIM)
d.text((DX + 24, DY + 224), "⚙ Pengaturan", font=f12, fill=INK)
d.text((DX + 24, DY + 250), "⇥ Login", font=f12, fill=TURQ)
d.text((DX + 380, DY + 48), "SESUDAH", font=f11, fill=TURQ)
for i, label in enumerate(["Home", "Browse", "Library", "History"]):
    d.text((DX + 404, DY + 78 + i * 26), label, font=f12, fill=DIM)
DIV_Y = DY + 186
d.line([(DX + 404, DIV_Y), (DX + 676, DIV_Y)], fill=blend(DIM, PANEL, 0.30), width=1)
d.text((DX + 404, DY + 196), "Your Library", font=f12, fill=DIM)
d.text((DX + 404, DY + 224), "Antrean 3", font=f11, fill=DIM)
d.text((DX + 404, DY + 244), "status di sini saja", font=f11, fill=DIM)
DIV_PX = (DX + 500, DIV_Y)

d.text((40, 1200), "MOCK — angka dari kode (lib.rs + tes unit), bukan screenshot live. Cek piksel: panah faint, pill gelap, divider, scrollbar.",
       font=f11, fill=DIM)

# ================= Cek piksel =================
def close(a, b, tol=12):
    return all(abs(a[i] - b[i]) <= tol for i in range(3))

checks = [
    ("panah toggle faint (TURQ 0,35 di PANEL)", FAINT_PX, faint),
    ("tombol hide NP (chevron DIM)", HIDE_PX, DIM),
    ("pill slide gelap (0.02,0.05,0.07)", PILL_PX, (5, 13, 18)),
    ("divider garis (DIM 0,30 di PANEL)", DIV_PX, blend(DIM, PANEL, 0.30)),
    ("scrollbar thumb TURQ", (NPX + 313, NPY + 160), TURQ),
    ("cover NP sesudah (ungu)", (NPX + 100, NPY + 100), (120, 90, 140)),
]
ok = True
for name, (px, py), want in checks:
    got = im.getpixel((px, py))[:3]
    good = close(got, want)
    ok = ok and good
    print(("PASS" if good else "FAIL"), name, "got", got, "want", want)
print("MOCK", "OK" if ok else "ADA FAIL")
im.save("docs/preview-v0150-desktop.png")
print("saved docs/preview-v0150-desktop.png", im.size)
