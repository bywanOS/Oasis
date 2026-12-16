#!/usr/bin/env python3
"""Preview mock 0.1.49 (MOCK, bukan screenshot live).
Matriks sebelum/sesudah, angka dari kode + tes unit (bukan karangan):
A. Player bar w=1080: SEBELUM seek paten cx+-260 (280..800) menabrak
   teks artis (sampai 290) + kotak hati (dari 791); SESUDAH lane
   306..775, teks dipangkas ke 246, label waktu 254..298.
B. Sidebar h=666 lebar: SEBELUM Playlist 438..482 ditimpa
   Pengaturan 424..468 (tumpang 44px incl. gap); SESUDAH compact
   (search+header sembunyi, pitch 46) Playlist 338..382, gap 42px
   ke Pengaturan 424..468.
C. Mini player: SEBELUM seek visual 112..136 menimpa kontrol
   (mulai 126); SESUDAH seek 108..120, visual 102..126, gap 4px.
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

W, H = 1600, 1180
im = Image.new("RGB", (W, H), BG)
d = ImageDraw.Draw(im, "RGBA")
try:
    f15 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 24)
    f13 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 19)
    f12 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 17)
    f11 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 15)
except Exception:
    f15 = f13 = f12 = f11 = ImageFont.load_default()

d.text((40, 12), "Oasis 0.1.49 — seek + layout: sebelum vs sesudah  (MOCK, bukan screenshot live)",
       font=f15, fill=INK)


def seek_capsule(dr, x0, x1, cy, ratio=0.42):
    """Garis solid: satu kapsul 4px sisa 0.20 + progress penuh + thumb."""
    dr.rounded_rectangle([x0, cy - 2, x1, cy + 2], radius=2,
                         fill=TURQ_DIM)
    px = x0 + (x1 - x0) * ratio
    if px > x0:
        dr.rounded_rectangle([x0, cy - 2, px, cy + 2], radius=2, fill=TURQ)
    dr.ellipse([px - 7, cy - 7, px + 7, cy + 7], fill=TURQ)
    dr.ellipse([px - 3.5, cy - 3.5, px + 3.5, cy + 3.5], fill=SAND)
    return px


def player_bar(px0, py0, pw, w_real, before):
    """Satu player bar mock, skala pw/w_real. y bar = py0..py0+84*s."""
    s = pw / w_real
    d.rounded_rectangle([px0, py0, px0 + pw, py0 + 84 * s], radius=18, fill=PANEL)
    y = py0
    # cover 24..76, y+16..68
    d.rounded_rectangle([px0 + 24 * s, y + 16 * s, px0 + 76 * s, y + 68 * s],
                        radius=8, fill=(120, 90, 140))
    # kontrol tengah: play di cx, y+8..56
    cx = px0 + (w_real / 2) * s
    d.ellipse([cx - 22 * s, y + 10 * s, cx + 22 * s, y + 54 * s], fill=TURQ)
    # teks judul/artis
    if before:
        text_r = 290.0
    else:
        text_r = 246.0
    d.rectangle([px0 + 90 * s, y + 24 * s, px0 + text_r * s, y + 38 * s], fill=(170, 180, 178))
    d.rectangle([px0 + 90 * s, y + 46 * s, px0 + text_r * s, y + 58 * s], fill=(110, 125, 123))
    # grup kanan: hati di w-269 (kotak 40), lirik, titik-tiga, volume slider
    hx = px0 + (w_real - 269) * s
    d.ellipse([hx - 10 * s, y + 32 * s, hx + 10 * s, y + 52 * s], outline=INK, width=2)
    d.rectangle([px0 + (w_real - 120) * s, y + 40 * s, px0 + (w_real - 24) * s, y + 44 * s],
                fill=TURQ_DIM)
    # seek
    if before:
        sl, sr = 280.0, 800.0
    else:
        sl, sr = 306.0, 775.0
    cy = y + 68 * s
    seek_capsule(d, px0 + sl * s, px0 + sr * s, cy)
    # label waktu kiri/kanan
    d.rectangle([px0 + (sl - 52) * s, y + 58 * s, px0 + (sl - 8) * s, y + 74 * s],
                fill=(110, 125, 123))
    d.rectangle([px0 + (sr + 8) * s, y + 58 * s, px0 + (sr + 52) * s, y + 74 * s],
                fill=(110, 125, 123))
    return s, y


# ---------- Row A: player bar w=1080 ----------
ay0 = 60
for col, before in enumerate((True, False)):
    x0 = 40 + col * 790
    d.rounded_rectangle([x0, ay0, x0 + 770, ay0 + 300], radius=18, fill=PANEL)
    title = "SEBELUM — seek paten cx±260" if before else "SESUDAH — lane dari grup samping"
    d.text((x0 + 16, ay0 + 14), title, font=f13,
           fill=RED if before else GREEN)
    d.text((x0 + 16, ay0 + 44),
           "w=1080: seek 280..800 menabrak teks (290) + hati (791)" if before else
           "w=1080: seek 306..775, teks 246, label 254..298, hati 791 — bersih",
           font=f12, fill=DIM)
    s, y = player_bar(x0 + 16, ay0 + 110, 738, 1080.0, before)
    if before:
        # tandai bentrok: kapsul lewat di bawah ekor teks artis
        d.rectangle([x0 + 16 + 280 * s, y + 54 * s, x0 + 16 + 292 * s, y + 82 * s],
                    outline=RED, width=3)
        d.text((x0 + 16 + 300 * s, y + 88 * s), "kapsul menimpa ekor teks",
               font=f11, fill=RED)
        d.rectangle([x0 + 16 + 788 * s, y + 54 * s, x0 + 16 + 803 * s, y + 82 * s],
                    outline=RED, width=3)
        d.text((x0 + 16 + 300 * s, y + 112 * s), "ujung masuk zona hati",
               font=f11, fill=RED)
    else:
        d.text((x0 + 16, ay0 + 262), "gap kiri 8px (teks 246 | label 254) — gap kanan 16px (seek 775 | hati 791)",
               font=f11, fill=GREEN)

# ---------- Row B: sidebar h=666 ----------
by0 = 380
for col, before in enumerate((True, False)):
    x0 = 40 + col * 790
    d.rounded_rectangle([x0, by0, x0 + 770, by0 + 400], radius=18, fill=PANEL)
    title = "SEBELUM — sidebar h=666" if before else "SESUDAH — sidebar h=666 compact"
    d.text((x0 + 16, by0 + 14), title, font=f13, fill=RED if before else GREEN)
    d.text((x0 + 16, by0 + 44),
           "Playlist 438..482 ditimpa Pengaturan 424..468" if before else
           "search+header sembunyi, pitch 46: Playlist 338..382, gap 42 ke Pengaturan",
           font=f12, fill=DIM)
    # rail 176 lebar, skala vertikal 0.5 (ch=626 -> 313)
    rx, ry, sc = x0 + 16, by0 + 84, 0.5
    d.rounded_rectangle([rx, ry, rx + 176, ry + 313], radius=14, fill=CARD)
    rows = []  # (label, y0, y1, warna)
    if before:
        pitch = 50.0
        y = 16.0
        for lab in ("Home", "Browse", "Library", "History"):
            rows.append((lab, y, y + 44, PANEL)); y += pitch
        rows.append(("Search", y, y + 36, CARD)); y += 44
        rows.append(("Your Library", y, y + 24, CARD)); y += 28
        for lab in ("Liked", "Downloads", "Lokal"):
            rows.append((lab, y, y + 44, PANEL)); y += pitch
        pl_y = y
    else:
        pitch = 46.0
        y = 16.0
        for lab in ("Home", "Browse", "Library", "History"):
            rows.append((lab, y, y + 44, PANEL)); y += pitch
        for lab in ("Liked", "Downloads", "Lokal"):
            rows.append((lab, y, y + 44, PANEL)); y += pitch
        pl_y = y
    for lab, y0, y1, col in rows:
        if lab == "Your Library":
            # Header label saja (28px di app, font 12) — bukan baris.
            d.text((rx + 16, ry + y0 * sc), lab, font=f11, fill=DIM)
            continue
        d.rounded_rectangle([rx + 8, ry + y0 * sc, rx + 168, ry + y1 * sc],
                            radius=8, fill=col)
        d.text((rx + 20, ry + y0 * sc + 4), lab, font=f11, fill=INK)
    # Playlist + grup bawah
    d.rounded_rectangle([rx + 8, ry + pl_y * sc, rx + 168, ry + (pl_y + 44) * sc],
                        radius=8, fill=TURQ_DIM)
    d.text((rx + 20, ry + pl_y * sc + 4), "+ Playlist", font=f11, fill=TURQ)
    gt = 424.0
    d.rounded_rectangle([rx + 8, ry + gt * sc, rx + 168, ry + (gt + 44) * sc],
                        radius=8, fill=(30, 60, 66))
    d.text((rx + 20, ry + gt * sc + 4), "Pengaturan", font=f11, fill=INK)
    d.rounded_rectangle([rx + 8, ry + (gt + 50) * sc, rx + 168, ry + (gt + 94) * sc],
                        radius=8, fill=CARD)
    d.text((rx + 20, ry + (gt + 50) * sc + 4), "Login", font=f11, fill=TURQ)
    if before:
        d.rectangle([rx + 8, ry + gt * sc, rx + 168, ry + (pl_y + 44) * sc],
                    outline=RED, width=3)
        d.text((rx + 200, ry + gt * sc), "tumpang 44px:", font=f11, fill=RED)
        d.text((rx + 200, ry + gt * sc + 20), "Pengaturan > Playlist",
               font=f11, fill=RED)
    else:
        d.text((rx + 200, ry + (pl_y + 22) * sc),
               "gap 42px bersih\nPlaylist 338..382\nPengaturan 424..468\nLogin 474..518",
               font=f12, fill=GREEN)
    d.text((rx + 200, ry + 270), "Recents + status antrean kini\ndianggarkan penuh (group_top),\nbukan panel_bottom-182 mentah.",
           font=f11, fill=DIM)

# ---------- Row C: mini + backdrop ----------
cy0 = 800
# mini sebelum
x0 = 40
d.rounded_rectangle([x0, cy0, x0 + 770, cy0 + 330], radius=18, fill=PANEL)
d.text((x0 + 16, cy0 + 14), "SEBELUM — mini player: seek menimpa kontrol", font=f13, fill=RED)
d.text((x0 + 16, cy0 + 44), "seek visual 112..136 vs kotak kontrol mulai 126 (tumpang 10px)",
       font=f12, fill=DIM)
mx, my = x0 + 16, cy0 + 90
d.rounded_rectangle([mx, my, mx + 460, my + 168], radius=14, fill=CARD)
d.rounded_rectangle([mx + 16, my + 16, mx + 104, my + 104], radius=12, fill=(120, 90, 140))
# Pita visual seek ±6 (batang Gelombang / pita mengalir mencapai
# tepi rect expanded, bukan cuma kapsul 4px) — ini yang menimpa.
d.rectangle([mx + 16, my + 118, mx + 444, my + 130], fill=TURQ_DIM)
seek_capsule(d, mx + 16, mx + 444, my + 124)
for cx in (mx + 174, mx + 230, mx + 286):
    d.ellipse([cx - 18, my + 126, cx + 18, my + 162], outline=INK, width=2)
d.rectangle([mx + 212, my + 112, mx + 248, my + 136], outline=RED, width=3)
d.text((mx + 16, my + 178), "klik bawah seek = kepencet Play/Prev/Next", font=f11, fill=RED)
# mini sesudah
x0 = 830
d.rounded_rectangle([x0, cy0, x0 + 770, cy0 + 330], radius=18, fill=PANEL)
d.text((x0 + 16, cy0 + 14), "SESUDAH — mini + backdrop panel melayang", font=f13, fill=GREEN)
d.text((x0 + 16, cy0 + 44), "seek 108..120 (visual 102..126), kontrol 126..162 — gap 4px",
       font=f12, fill=DIM)
mx, my = x0 + 16, cy0 + 90
d.rounded_rectangle([mx, my, mx + 460, my + 168], radius=14, fill=CARD)
d.rounded_rectangle([mx + 16, my + 16, mx + 104, my + 104], radius=12, fill=(120, 90, 140))
# Pita visual seek ±6: sesudah naik, 102..126 — berhenti pas di
# atas kontrol (126), tidak masuk zona kontrol.
d.rectangle([mx + 16, my + 108, mx + 444, my + 120], fill=TURQ_DIM)
seek_capsule(d, mx + 16, mx + 444, my + 114)
for cx in (mx + 174, mx + 230, mx + 286):
    d.ellipse([cx - 18, my + 126, cx + 18, my + 162], outline=INK, width=2)
d.text((mx + 16, my + 178), "seek + kontrol tidak bersentuhan", font=f11, fill=GREEN)
d.text((x0 + 500, cy0 + 110),
       "Backdrop panel melayang\n(antrean/menu) kini berhenti\ndi tepi atas player bar —\nseek + play tetap hidup\nselagi panel terbuka.",
       font=f12, fill=GREEN)

im.save("docs/preview-v0149-seek-layout.png")

# ---------- Cek piksel mock ----------
px = im.load()
checks = []
# A sesudah: kapsul TURQ di zona progress (20% lane), bukan di
# tengah lane (42% progress -> tengah sudah zona sisa redup).
s = 738 / 1080.0
ax = 40 + 790 + 16
ay = ay0 + 110
cy = int(ay + 68 * s)
progx = int(ax + (306 + (775 - 306) * 0.20) * s)
checks.append(("A sesudah kapsul turquoise di zona progress", px[progx, cy][:3] == TURQ))
# A sesudah: celah antara teks (246) dan label (254) = panel, bukan kapsul
gapx = int(ax + 250 * s)
checks.append(("A sesudah celah teks|label bersih", px[gapx, cy][:3] == PANEL))
# A sebelum: kapsul menimpa zona teks artis (x 285, cy)
bx = 40 + 16
checks.append(("A sebelum kapsul di atas teks artis", px[int(bx + 285 * s), cy][:3] == TURQ))
# B sesudah: celah Playlist..Pengaturan bersih (tengah gap, x rail)
rx = 40 + 790 + 16
ry = by0 + 84
gap_y = int(ry + (382 + 424) / 2 * 0.5)
checks.append(("B sesudah gap Playlist|Pengaturan bersih",
               px[rx + 90, gap_y][:3] in (CARD, PANEL)))
# B sebelum: zona tumpang = warna Pengaturan (30,60,66), bukan Playlist
# (sampel kanan, lepas dari glyph teks "Pengaturan").
bx2 = 40 + 16
ov_y = int(ry + 450 * 0.5)
checks.append(("B sebelum Pengaturan menimpa Playlist",
               px[bx2 + 144, ov_y][:3] == (30, 60, 66)))
# C sesudah: celah seek..kontrol bersih (mini kanan, y my+123)
mx2, my2 = 830 + 16, cy0 + 90
checks.append(("C sesudah gap seek|kontrol bersih",
               px[mx2 + 230, my2 + 123][:3] == CARD))
# C sebelum: pita visual seek (±6) masuk zona kontrol (y my+128 >= 126)
mx1, my1 = 40 + 16, cy0 + 90
checks.append(("C sebelum pita visual seek masuk zona kontrol",
               px[mx1 + 230, my1 + 128][:3] == TURQ_DIM))
for name, ok in checks:
    print(("PASS " if ok else "FAIL ") + name)
assert all(ok for _, ok in checks), "cek piksel mock gagal"
print(f"mock tersimpan docs/preview-v0149-seek-layout.png ({W}x{H}), {len(checks)} cek piksel lolos")
