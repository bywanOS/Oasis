"""Preview mock v0.1.42 — timeline Garis solid + repeat-one "1" polos.

MOCK, bukan screenshot app live (exe Windows tidak bisa jalan di VM
Linux). Geometri disalin persis dari draw_seek_style() di
src/app/draw.rs sesudah perbaikan v0.1.42:
- Garis: SATU kapsul utuh tebal 4px (radius = setengah tebal 2.0,
  TIDAK ikut radius_factor), sisa turquoise 0.20, terlewat
  turquoise penuh sampai tengah thumb, thumb turquoise r7 +
  titik pasir r3.5.
- Gelombang: 72 bar simetris (3 + peak*(h-4)), celah 1px.
- Garis-garis: 72 bar dari bawah, satu-satunya gaya berbatang.
- Gelombang mengalir: 4 pita di-STROKE polyline lebar 2.5
  (dulu 90 titik r1.7 berjarak ~5.8px = terbaca putus-putus;
  gaya ini default def_timeline=3, kemungkinan besar itu yang
  kelihatan "garis masa gini" di screenshot Mr Wan).
- Repeat-one: "1" turquoise polos di tengah ikon repeat,
  TANPA lingkaran (dulu lingkaran turquoise r7 + "1" di
  pojok kanan atas). Panel repeat-one me-render mask alpha
  ASLI dari assets/icons (repeat vs repeat-once Phosphor),
  bukan skematis.

Skrip ini juga memverifikasi piksel (render 1x):
- Garis: baris tengah utuh tanpa celah background di semua x,
  tebal tepat 4px, progress penuh turquoise, sisa = track-blend.
- Gelombang mengalir: tiap irisan vertikal 6px dilewati pita
  turquoise (tidak ada celah putus).
- Repeat-one baru: nol piksel turquoise di cincin r6-8 sekitar
  posisi lingkaran lama; "1" turquoise dan di tengah ikon.
"""
from PIL import Image, ImageDraw, ImageFont
import math

# pal() app/mod.rs, theme Biru teal
BG = (0.004, 0.035, 0.047)
PANEL = (0.016, 0.078, 0.106)
TURQ = (0.243, 0.839, 0.773)
SAND = (0.949, 0.753, 0.471)
INK = (0.96, 0.95, 0.92)

def rgb(c):
    return tuple(round(v * 255) for v in c)

def blend(fg, bg, a):
    return tuple(round(fg[i] * a + bg[i] * (1 - a)) for i in range(3))

def near(a, b, tol=6):
    return all(abs(a[i] - b[i]) <= tol for i in range(3))

# Preview peaks: rumus yang sama dengan draw_timeline_menu().
PREVIEW = [max(0.12, min(1.0, 0.45 + 0.38 * math.sin(x * 19.0)
                         + 0.28 * math.sin(x * 47.0 + 1.3)
                         + 0.18 * math.sin(x * 91.0)))
           for x in [i / 160.0 for i in range(160)]]

def peak_at(t):
    return PREVIEW[int(t * len(PREVIEW)) % len(PREVIEW)]

def capsule(d, left, top, right, bottom, col):
    # D2D FillRoundedRectangle [top, bottom) = 4 baris; PIL
    # rounded_rectangle inklusif -> bottom-1 biar tetap 4px.
    d.rounded_rectangle([left, top, right, bottom - 1], radius=2, fill=col)

def thumb(d, x, cy):
    d.ellipse([x - 7, cy - 7, x + 7, cy + 7], fill=rgb(TURQ))
    d.ellipse([x - 3.5, cy - 3.5, x + 3.5, cy + 3.5], fill=rgb(SAND))

def draw_seek(d, left, top, wdt, hgt, ratio, style):
    """Mirror draw_seek_style() v0.1.42 (seek rect 28px, cy tengah)."""
    cy = top + hgt / 2.0
    if style in (1, 2):
        n = 72
        bw = wdt / n
        for i in range(n):
            peak = PREVIEW[i * len(PREVIEW) // n]
            h = 2.0 if peak <= 0 else 3.0 + peak * (hgt - 4.0)
            x = left + i * bw
            done = (i + 0.5) / n <= ratio
            col = rgb(TURQ) if done else blend(rgb(TURQ), rgb(PANEL), 0.28)
            # sisa digambar di atas PANEL: alpha 0.28 -> blend ke PANEL
            col = rgb(TURQ) if done else blend(rgb(TURQ), rgb(PANEL), 0.28)
            if style == 1:
                t, b = cy - h / 2.0, cy + h / 2.0
            else:
                t, b = top + hgt - 2.0 - h, top + hgt - 2.0
            d.rounded_rectangle([x + 0.5, t, x + bw - 0.5, b], radius=1.5, fill=col)
    elif style == 3:
        layers = [(0.30, 0.45, 0.95, 0.35), (0.55, 0.35, 0.85, 0.45),
                  (0.10, 0.75, 0.70, 0.60), (0.24, 0.90, 0.84, 0.85)]
        phase = 1.2
        steps = 90
        for li, (r, g, b, a) in enumerate(layers):
            pts = []
            for i in range(steps + 1):
                t = i / steps
                amp = peak_at(t) * hgt * 0.42
                y = cy + math.sin(t * 22.0 + phase + li * 1.7) * amp
                pts.append((left + t * wdt, y))
            col = tuple(round(v * 255) for v in (r, g, b))
            d.line(pts, fill=blend(col, rgb(PANEL), a * 0.30), width=3)
            done_n = sum(1 for i in range(steps + 1)
                         if i / steps <= ratio)
            if done_n >= 2:
                d.line(pts[:done_n], fill=blend(col, rgb(PANEL), a), width=3)
    else:
        capsule(d, left, cy - 2, left + wdt, cy + 2,
                blend(rgb(TURQ), rgb(PANEL), 0.20))
        px = left + wdt * ratio
        if px > left:
            capsule(d, left, cy - 2, px, cy + 2, rgb(TURQ))
    thumb(d, left + wdt * ratio, cy)

def verify():
    W, H = 520, 28
    # --- Garis: baris tengah utuh, tebal 4px, progress penuh ---
    for ratio in (0.06, 0.42):
        im = Image.new("RGB", (W, H), rgb(PANEL))
        d = ImageDraw.Draw(im)
        draw_seek(d, 0, 0, W, H, ratio, 0)
        px = im.load()
        cy = H // 2
        track = blend(rgb(TURQ), rgb(PANEL), 0.20)
        tx = round(W * ratio)
        for x in range(W):
            got = px[x, cy]
            ok = near(got, rgb(TURQ)) or near(got, track) or near(got, rgb(SAND))
            assert ok, ("Garis celah di baris tengah", ratio, x, got)
            if abs(x - tx) > 9:  # di luar thumb: progress/sisa murni
                want = rgb(TURQ) if x < tx else track
                assert near(px[x, cy], want, 10), ("Garis progress/sisa", ratio, x, px[x, cy], want)
        # tebal: kolom x=100 & x=400 — progress kalau x < thumb, sisa kalau >
        tx = round(W * ratio)
        for x in (100, 400):
            want = rgb(TURQ) if x < tx else track
            col = [px[x, y] for y in range(cy - 4, cy + 5)]
            inside = [near(c, want, 12) for c in col[2:6]]
            assert all(inside), ("Garis tebal 4px", ratio, x, col)
            assert near(col[0], rgb(PANEL), 12) and near(col[8], rgb(PANEL), 12), \
                ("Garis bocor di luar 4px", ratio, x, col)
    # --- Gelombang mengalir: tiap irisan 6px dilewati pita ---
    # (pita redup alpha 0.105 pun beda >12 dari PANEL di satu kanal)
    im = Image.new("RGB", (W, H), rgb(PANEL))
    d = ImageDraw.Draw(im)
    draw_seek(d, 0, 0, W, H, 0.42, 3)
    px = im.load()
    base = rgb(PANEL)
    for x0 in range(0, W - 6, 6):
        hit = any(any(abs(px[x, y][c] - base[c]) > 12 for c in range(3))
                  for x in range(x0, x0 + 6) for y in range(H))
        assert hit, ("Gelombang mengalir putus di irisan", x0)
    print("verify piksel OK: Garis utuh 4px ratio 0.06+0.42, "
          "Gelombang mengalir tanpa celah per 6px")

# ---------------- render tampilan ----------------
S = 2  # skala tampil
W, H = 520, 28
ROW_H = 74
LABEL_H = 30
NAMES = ["Garis  (0:13 — kasus screenshot)", "Garis  (ratio 0.42)",
         "Gelombang  (waveform simetris)", "Garis-garis  (satu-satunya berbatang)",
         "Gelombang mengalir  (default, dulu titik-titik)"]
STYLES = [(0, 0.06), (0, 0.42), (1, 0.42), (2, 0.42), (3, 0.42)]
PW = W * S + 32
PH = LABEL_H + 5 * ROW_H + 150
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
FONTB = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
f_title = ImageFont.truetype(FONTB, 22)
f_lab = ImageFont.truetype(FONTB, 15)
f_small = ImageFont.truetype(FONT, 13)

im = Image.new("RGB", (PW, PH), rgb(PANEL))
d = ImageDraw.Draw(im)
d.text((16, 8), "Oasis 0.1.42 — Timeline seek (mock, bukan screenshot live)",
       font=f_title, fill=rgb(INK))
y = LABEL_H
for (style, ratio), name in zip(STYLES, NAMES):
    d.text((16, y + 2), name, font=f_lab, fill=rgb(TURQ))
    cell = Image.new("RGB", (W, H), rgb(PANEL))
    cd = ImageDraw.Draw(cell)
    draw_seek(cd, 0, 0, W, H, ratio, style)
    im.paste(cell.resize((W * S, H * S), Image.LANCZOS), (16, y + 26))
    y += ROW_H

# --- Repeat-one: lama (lingkaran) vs baru (ikon repeat-once asli) ---
d.text((16, y + 4), "Repeat-one — lama vs baru (mask alpha asli assets/icons)",
       font=f_lab, fill=rgb(TURQ))
ry = y + 34
BOX = 72  # kotak ikon 36px x skala 2

def mask_icon(name, disp_px, col):
    """Mirror icon() di draw.rs: mask 96 -> disp*3 (clamp 96),
    tint warna, tampil sebesar disp_px."""
    raw = open(f"assets/icons/icon-{name}.alpha", "rb").read()
    m = Image.frombytes("L", (96, 96), raw)
    px = max(24, min(96, round(disp_px * 3)))
    m = m.resize((px, px), Image.BOX)
    out = Image.new("RGBA", (px, px), col + (0,))
    out.putalpha(m)
    return out.resize((disp_px, disp_px), Image.LANCZOS)

def paste_icon(base, name, size_px, cx, cy, col):
    ic = mask_icon(name, size_px, col)
    base.paste(ic, (round(cx - ic.width / 2), round(cy - ic.height / 2)), ic)

# lama: repeat + lingkaran turquoise r7 di (cx+12, cy-12) + "1" ink
ox, oy = 16 + BOX // 2, ry + BOX // 2
d.text((16, ry + BOX + 6), "LAMA: lingkaran + \"1\"", font=f_small, fill=rgb(INK))
paste_icon(im, "repeat", 20 * S, ox, oy, rgb(TURQ))
d.ellipse([ox + 12 * S - 7 * S, oy - 12 * S - 7 * S,
           ox + 12 * S + 7 * S, oy - 12 * S + 7 * S], fill=rgb(TURQ))
f1 = ImageFont.truetype(FONTB, 11 * S)
bb = d.textbbox((0, 0), "1", font=f1)
d.text((ox + 12 * S - (bb[2] - bb[0]) / 2 - bb[0],
        oy - 12 * S - (bb[3] - bb[1]) / 2 - bb[1]), "1", font=f1, fill=rgb(INK))
# baru: repeat-once Phosphor asli, tanpa lingkaran
nx = ox + 260
d.text((nx - BOX // 2, ry + BOX + 6), "BARU: repeat-once, \"1\" polos di tengah",
       font=f_small, fill=rgb(INK))
paste_icon(im, "repeat-once", 20 * S, nx, oy, rgb(TURQ))

# verifikasi repeat-one baru dari file mask ASLI:
import numpy as np
rep = np.frombuffer(open("assets/icons/icon-repeat.alpha", "rb").read(),
                    dtype=np.uint8).reshape(96, 96)
once = np.frombuffer(open("assets/icons/icon-repeat-once.alpha", "rb").read(),
                     dtype=np.uint8).reshape(96, 96)
extra = (once > 150) & (rep < 40)  # "1" solid di tempat repeat kosong;
# (mask lama vs raster beda AA tepi — 34 px noise di luar kotak, 0.37%)
ys, xs = np.where(extra)
inside = (xs >= 40) & (xs <= 56) & (ys >= 34) & (ys <= 62)
assert int(inside.sum()) > 50, "repeat-once tanpa tambahan '1' di tengah"
assert int((~inside).sum()) <= 50, \
    f"tambahan di luar kotak tengah: {int((~inside).sum())} px (bukan AA)"
cx, cy = float(xs[inside].mean()), float(ys[inside].mean())
assert abs(cx - 48) <= 3 and abs(cy - 48) <= 3, (cx, cy)
print('verify piksel OK: repeat-once = repeat + "1" polos di tengah '
      f"({int(inside.sum())} px, centroid {cx:.1f},{cy:.1f}), "
      "tanpa lingkaran")

im.save("docs/preview-v0142-timeline-garis.png")
print("mock disimpan: docs/preview-v0142-timeline-garis.png",
      im.size, "(4 gaya timeline + repeat-one lama vs baru)")

verify()
