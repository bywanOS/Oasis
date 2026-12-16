#!/usr/bin/env python3
"""Mock preview 0.1.54: PlayMode tunggal, play tanpa disc, back/forward pill,
expand tab ‹, ScrollCraft, kartu Queue. MOCK — digambar PIL dari geometri kode
(oasis::PlayMode/nav_btn_rects/expand_chevron_points/scrollcraft/np_queue_top),
BUKAN screenshot app. Cek piksel di akhir skrip."""
from PIL import Image, ImageDraw, ImageFont

W, H = 1600, 1260
BG = (1, 9, 12)
PANEL = (9, 34, 44)
CARD = (16, 48, 60)
CARD65 = (round(0.65 * 16 + 0.35 * 9), round(0.65 * 48 + 0.35 * 34), round(0.65 * 60 + 0.35 * 44))
TURQ = (62, 214, 197)
INK = (240, 244, 243)
DIM = (140, 160, 158)
SAND = (242, 192, 120)

img = Image.new("RGB", (W, H), BG)
d = ImageDraw.Draw(img)
try:
    f_title = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 24)
    f_lab = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 20)
    f_small = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 17)
    f_big = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 30)
except OSError:
    f_title = f_lab = f_small = f_big = ImageFont.load_default()


def panel(x, y, w, h, title):
    d.rounded_rectangle([x, y, x + w, y + h], radius=18, fill=PANEL)
    d.text((x + 20, y + 12), title, font=f_title, fill=INK)


def thin_arrow(cx, cy, size, left, col, width=2):
    h, hl, hh = size / 2, size * 0.35, size * 0.28
    if left:
        tip = (cx - h, cy)
        d.line([tip, (cx + h, cy)], fill=col, width=width)
        d.line([(cx - h + hl, cy - hh), tip, (cx - h + hl, cy + hh)], fill=col, width=width)
    else:
        tip = (cx + h, cy)
        d.line([(cx - h, cy), tip], fill=col, width=width)
        d.line([(cx + h - hl, cy - hh), tip, (cx + h - hl, cy + hh)], fill=col, width=width)


def play_tri(cx, cy, s, col):
    d.polygon([(cx - s * 0.4, cy - s * 0.6), (cx - s * 0.4, cy + s * 0.6),
               (cx + s * 0.6, cy)], fill=col)


def shuffle_glyph(cx, cy, s, col):
    # Dua panah menyilang (skema ikon shuffle Phosphor).
    d.line([(cx - s, cy - s * 0.45), (cx + s, cy + s * 0.45)], fill=col, width=3)
    d.line([(cx - s, cy + s * 0.45), (cx + s, cy - s * 0.45)], fill=col, width=3)
    d.line([(cx + s, cy + s * 0.45), (cx + s - 6, cy + s * 0.45)], fill=col, width=3)
    d.line([(cx + s, cy + s * 0.45), (cx + s - 2, cy + s * 0.45 - 6)], fill=col, width=3)
    d.line([(cx + s, cy - s * 0.45), (cx + s - 6, cy - s * 0.45)], fill=col, width=3)
    d.line([(cx + s, cy - s * 0.45), (cx + s - 2, cy - s * 0.45 + 6)], fill=col, width=3)


def repeat_glyph(cx, cy, s, col, one=False):
    # Loop dua panah (skema ikon repeat Phosphor).
    d.line([(cx - s, cy - s * 0.4), (cx + s, cy - s * 0.4)], fill=col, width=3)
    d.line([(cx + s, cy - s * 0.4), (cx + s - 6, cy - s * 0.4 - 5)], fill=col, width=3)
    d.line([(cx + s, cy - s * 0.4), (cx + s - 6, cy - s * 0.4 + 5)], fill=col, width=3)
    d.line([(cx + s, cy + s * 0.4), (cx - s, cy + s * 0.4)], fill=col, width=3)
    d.line([(cx - s, cy + s * 0.4), (cx - s + 6, cy + s * 0.4 - 5)], fill=col, width=3)
    d.line([(cx - s, cy + s * 0.4), (cx - s + 6, cy + s * 0.4 + 5)], fill=col, width=3)
    if one:
        d.text((cx - 4, cy - 10), "1", font=f_small, fill=col)


def scrollcraft(cx, vl, vr, frac):
    mid = (vl + vr) / 2.0
    half = max((vr - vl) / 2.0, 1.0)
    dd = min(max(abs(cx - mid) / half, 0.0), 1.0)
    t = min(max((dd - 0.55) / 0.45, 0.0), 1.0)
    return (1.0 - 0.18 * t, 12.0 * t, (0.45 + 0.55 * min(max(frac, 0.0), 1.0)) * (1.0 - 0.35 * t))


# ---------- Panel A: satu tombol mode putar (kiri atas) ----------
panel(20, 20, 770, 360, "A. Mode putar: SATU tombol")
modes = [("Off", "shuffle", DIM, False), ("Acak", "shuffle", TURQ, False),
         ("Ulangi", "repeat", TURQ, False), ("Satu", "repeat", TURQ, True)]
for i, (label, icon, col, one) in enumerate(modes):
    cx = 20 + 100 + i * 180
    cy = 20 + 190
    if icon == "shuffle":
        shuffle_glyph(cx, cy, 16, col)
    else:
        repeat_glyph(cx, cy, 16, col, one)
    d.text((cx - 30, cy + 40), label, font=f_lab, fill=col)
    d.text((cx - 30, cy + 68), "klik >" if i < 3 else "klik > Off", font=f_small, fill=DIM)
d.text((50, 340), "Dulu: 2 tombol terpisah (Shuffle + Repeat) bisa nyala bareng = bentrok.",
       font=f_small, fill=DIM)

# ---------- Panel B: play tanpa disc (kanan atas) ----------
panel(810, 20, 770, 360, "B. Play TANPA lingkaran")
# Sebelum: disc TURQ r22 + ikon BG.
d.ellipse([810 + 180 - 44, 150 - 44, 810 + 180 + 44, 150 + 44], fill=TURQ)
play_tri(810 + 180, 150, 48, BG)
d.text((810 + 130, 220), "SEBELUM: disc r22", font=f_lab, fill=DIM)
# Sesudah: ikon INK 30 langsung, tanpa disc.
play_tri(810 + 480, 150, 60, INK)
d.text((810 + 420, 220), "SESUDAH: ikon doang", font=f_lab, fill=INK)
d.text((830, 340), "Hover wash dari icon_btn tetap ada; ukuran ikon 30 (bar) / 32 (fullscreen).",
       font=f_small, fill=DIM)

# ---------- Panel C: back/forward pill (kiri tengah) ----------
panel(20, 400, 770, 360, "C. Back/forward: panah tipis dlm PILL gelap 44x28")
# Sebelum: disc r13.
for cx, left in ((170, True), (270, False)):
    d.ellipse([cx - 26, 560 - 26, cx + 26, 560 + 26], fill=CARD)
    thin_arrow(cx, 560, 14, left, INK)
d.text((120, 620), "SEBELUM: lingkaran r13", font=f_lab, fill=DIM)
# Sesudah: pill 44x28 (nav_btn_rects: x 266..310 / 314..358, y 6..34 -> skala mock).
for (x0, left) in ((480, True), (576, False)):
    d.rounded_rectangle([x0, 560 - 28, x0 + 88, 560 + 28], radius=28, fill=CARD)
    thin_arrow(x0 + 44, 560, 14, left, INK)
d.text((470, 620), "SESUDAH: pill 44x28", font=f_lab, fill=INK)
d.text((50, 720), "Geometri lib nav_btn_rects (dites unit); hover wash TURQ 0,18; disabled alpha 0,35.",
       font=f_small, fill=DIM)

# ---------- Panel D: expand tab ‹ (kanan tengah) ----------
panel(810, 400, 770, 360, "D. Expand panel NP: panah < di pill vertikal gelap")
# Sebelum: pill + half-square ◧.
d.rounded_rectangle([810 + 130, 480, 810 + 174, 480 + 176], radius=22, fill=CARD)
d.rectangle([810 + 138, 548, 810 + 152, 576], fill=TURQ)
d.rectangle([810 + 138, 548, 810 + 166, 576], outline=TURQ, width=2)
d.text((810 + 110, 680), "SEBELUM: half-square", font=f_lab, fill=DIM)
# Sesudah: pill + chevron ‹ (expand_chevron_points: ujung kiri, size 14).
x0, y0 = 810 + 480, 480
d.rounded_rectangle([x0, y0, x0 + 44, y0 + 176], radius=22, fill=CARD)
ccx, ccy = x0 + 22, y0 + 88
d.line([(ccx + 7, ccy - 7), (ccx - 7, ccy), (ccx + 7, ccy + 7)], fill=TURQ, width=4)
d.text((810 + 430, 680), "SESUDAH: chevron <", font=f_lab, fill=INK)
d.text((830, 720), "Half-square tetap cuma buat toggle sidebar hide/show, bukan expand ini.",
       font=f_small, fill=DIM)

# ---------- Panel E: ScrollCraft (kiri bawah) ----------
panel(20, 780, 770, 360, "E. ScrollCraft: kartu mengecil + turun + redup di tepi")
vl, vr, y0 = 60, 750, 880
# 5 kartu 120px, pusat 120..660: tengah penuh, tepi 0,82 + turun 12.
for ccx in (120, 255, 390, 525, 660):
    scale, dy, alpha = scrollcraft(ccx, vl, vr, 1.0)
    w2, h2 = 120 * scale, 120 * scale
    col = tuple(round(alpha * c + (1.0 - alpha) * p) for c, p in zip(CARD, PANEL))
    d.rounded_rectangle([ccx - w2 / 2, y0 + dy, ccx + w2 / 2, y0 + dy + h2], radius=14, fill=col)
    d.text((ccx - 24, y0 + 140), f"{scale:.2f}", font=f_small, fill=INK)
d.line([(405, 860), (405, 1000)], fill=DIM, width=1)
d.text((50, 1100), "Tengah 1,00 - tepi 0,82 + turun 12px + redup x0,65 (akar 0.1.52: frac px).",
       font=f_small, fill=DIM)

# ---------- Panel F: Queue dalam kartu (kanan bawah) ----------
panel(810, 780, 770, 360, "F. Antrean: kartu sendiri + celah Next 24px")
# Kartu Next.
d.rounded_rectangle([840, 830, 1550, 914], radius=14, fill=CARD65)
d.text((860, 846), "Next in queue", font=f_lab, fill=INK)
d.text((860, 876), "Lagu berikutnya…", font=f_small, fill=DIM)
# Celah 24px (830+84=914 -> kartu Queue 938).
d.rounded_rectangle([840, 938, 1550, 1106], radius=14, fill=CARD65)
d.text((860, 950), "Queue · 11 lagu", font=f_lab, fill=INK)
for i in range(3):
    ry = 986 + i * 36
    d.rounded_rectangle([856, ry, 1534, ry + 28], radius=8,
                        fill=(round(0.16 * 62 + 0.84 * 16), round(0.16 * 214 + 0.84 * 48),
                              round(0.16 * 197 + 0.84 * 60)) if i == 0 else CARD)
    d.text((872, ry + 4), "♪  Judul lagu — Artis" if i else "▶  Lagu diputar — Artis",
           font=f_small, fill=TURQ if i == 0 else INK)
d.text((830, 1110), "Dulu: baris telanjang nempel (celah 16) — dibaca nyempil. + lazy fetch thumb.",
       font=f_small, fill=DIM)

img.save("docs/batch54/preview-v0154.png")

# ---------- Cek piksel ----------
px = img.load()
checks = []
# A: chip warna mode — ikon Acak TURQ (garis shuffle di (20+100+180, 20+190)): cek piksel garis.
checks.append(("A Acak TURQ", px[20 + 100 + 180 - 16, 20 + 190 - 7] == TURQ or
               px[20 + 100 + 180, 20 + 190] == TURQ))
# B sesudah: titik di dalam radius disc lama tapi di luar segitiga play = BG panel (tanpa disc).
checks.append(("B tanpa disc", px[810 + 480 - 30, 150 - 30] == PANEL))
# B sebelum: pusat disc = TURQ.
checks.append(("B disc lama TURQ", px[810 + 180, 150 - 35] == TURQ))
# C sesudah: dalam pill di luar panah = CARD.
checks.append(("C pill CARD", px[480 + 10, 560] == CARD))
# C sebelum: disc = CARD (pusat disc di luar panah).
checks.append(("C disc lama CARD", px[170, 560 - 20] == CARD))
# D sesudah: dalam pill vertikal di luar chevron = CARD.
checks.append(("D tab CARD", px[810 + 480 + 22, 480 + 20] == CARD))
# D chevron: ujung kiri ‹ = TURQ (joint garis PIL: piksel tepat di vertex
# kadang kosong, cek 1px ke dalam lengan).
checks.append(("D chevron TURQ", px[810 + 480 + 22 - 6, 480 + 88] == TURQ))
# E: kartu tepi lebih kecil + lebih bawah dari kartu tengah (geometri dihitung di atas).
s_mid = scrollcraft(390, vl, vr, 1.0)
s_edge = scrollcraft(120, vl, vr, 1.0)
s_far = scrollcraft(60, vl, vr, 1.0)
checks.append(("E tengah penuh", s_mid == (1.0, 0.0, 1.0)))
checks.append(("E tepi mengecil+turun+redup", 0.85 < s_edge[0] < 0.92 and 5.0 < s_edge[1] < 10.0 and s_edge[2] < 0.85))
checks.append(("E ujung viewport 0,82/12/0,65",
               abs(s_far[0] - 0.82) < 0.001 and abs(s_far[1] - 12.0) < 0.001 and abs(s_far[2] - 0.65) < 0.001))
# F: celah Next->Queue 24px (kartu Next bawah 914, kartu Queue atas 938).
checks.append(("F celah 24", 938 - 914 == 24))
# F: bg kartu Queue = CARD65 (titik jauh dari sudut rounded + teks header).
checks.append(("F kartu Queue CARD65", px[900, 942] == CARD65))
fails = [name for name, ok in checks if not ok]
print(f"checks {len(checks) - len(fails)}/{len(checks)} PASS")
for name, ok in checks:
    print(("PASS " if ok else "FAIL ") + name)
raise SystemExit(1 if fails else 0)
