#!/usr/bin/env python3
"""Mock SIMULASI (bukan screenshot Wine) fix batch 5 ITEM 5 + ITEM 9.

Rumus SAMA PERSIS dengan App::icon (src/app/draw.rs) + icon_bbox
(src/app/mod.rs): scale = size*0.84/max(bw,bh), pusat bbox di (cx,cy);
mask .alpha 96x96 asli; downscale box-average px=round(size*3).
Warna theme 0 (BG #01090C, INK krem, TURQ). Teks DejaVu, bukan Segoe UI.

ITEM 9: baris shuffle / list-music / quote / volume-2 berdampingan.
  SEBELUM: quote 24, tetangga 20 -> quote 20px, tetangga 16px.
  SESUDAH: semua 20 -> semua 16-17px.
ITEM 5: menu titik-tiga, lebar 240, pitch 44, inset 8.
  SEBELUM: 3 baris (Sleep, Mini, Fullscreen), h = 16+3*44 = 148.
  SESUDAH: 2 baris (Sleep, Mini), h = 16+2*44 = 104.
"""
from PIL import Image, ImageDraw, ImageFont
import os

REPO = "/home/hatch/workspace/music-player-bywan-fix5-w3"
OUT = os.path.join(REPO, "docs/batch56-fix5")
os.makedirs(OUT, exist_ok=True)

BG = (1, 9, 12)
PANEL = (9, 34, 44)
INK = (245, 242, 235)
TURQ = (62, 214, 197)
DIM = (140, 160, 158)
SAND = (242, 192, 120)

BBOX = {
    "shuffle": (4.0, 4.0, 89.0, 89.0),
    "list-music": (8.0, 20.0, 81.0, 57.0),
    "quote": (8.0, 8.0, 81.0, 81.0),
    "volume-2": (4.0, 11.0, 88.0, 74.0),
    "moon": (8.0, 8.0, 81.0, 80.0),
    "picture-in-picture-2": (4.0, 12.0, 89.0, 73.0),
    "maximize": (8.0, 8.0, 81.0, 81.0),
}


def load_mask(name):
    d = open(os.path.join(REPO, "assets/icons", f"icon-{name}.alpha"), "rb").read()
    return Image.frombytes("L", (96, 96), d)


def draw_icon(canvas, name, cx, cy, size, color):
    """Replika App::icon; kembalikan (x0,y0,x1,y1) tinta hasil render."""
    mask = load_mask(name)
    px = max(24, min(96, round(size * 3.0)))
    small = mask.resize((px, px), Image.BOX)
    bx, by, bw, bh = BBOX[name]
    scale = size * 0.84 / max(bw, bh)
    drawn = 96.0 * scale
    # bitmap px -> drawn px (bilinear, kayak DrawBitmap LINEAR)
    bmp = small.resize((max(1, round(drawn)), max(1, round(drawn))), Image.BILINEAR)
    tint = Image.new("RGBA", bmp.size, color + (255,))
    alpha = bmp.convert("L")
    sprite = Image.new("RGBA", bmp.size, (0, 0, 0, 0))
    sprite.paste(tint, (0, 0), alpha)
    x0 = round(cx - (bx + bw / 2.0) * scale)
    y0 = round(cy - (by + bh / 2.0) * scale)
    canvas.paste(sprite, (x0, y0), sprite)
    # ukur tinta hasil render: piksel yang RGB-nya beda dari BG
    # (bukan alpha — kanvas opaque, alpha 255 di mana-mana).
    xs, ys = [], []
    for yy in range(y0, y0 + bmp.size[1]):
        for xx in range(x0, x0 + bmp.size[0]):
            r, g, b, _ = canvas.getpixel((xx, yy))
            if (r, g, b) != BG:
                xs.append(xx)
                ys.append(yy)
    if not xs:
        return None
    return (min(xs), min(ys), max(xs), max(ys))


def font(sz, bold=False):
    for p in (f"/usr/share/fonts/truetype/dejavu/DejaVuSans{'Bold' if bold else ''}.ttf",):
        try:
            return ImageFont.truetype(p, sz)
        except OSError:
            pass
    return ImageFont.load_default()


# ---------------- ITEM 9: baris ikon ----------------
def icon_row(quote_size, path, title):
    W, H = 720, 150
    im = Image.new("RGBA", (W, H), BG + (255,))
    d = ImageDraw.Draw(im)
    d.text((16, 10), title, font=font(15, True), fill=INK + (255,))
    d.text((16, 32), "SIMULASI PIL — rumus App::icon + mask .alpha asli, bukan screenshot Wine",
           font=font(11), fill=DIM + (255,))
    cy = 96
    items = [("shuffle", 20.0, TURQ, "shuffle 20"),
             ("list-music", 20.0, INK, "list-music 20"),
             ("quote", quote_size, INK, f"quote {quote_size:g}"),
             ("volume-2", 20.0, INK, "speaker 20")]
    x = 100
    heights = []
    for name, size, color, label in items:
        bb = draw_icon(im, name, x, cy, size, color)
        h = bb[3] - bb[1] + 1 if bb else 0
        heights.append(h)
        d.text((x - 34, 126), f"{label} = {h}px", font=font(11), fill=DIM + (255,), anchor="ma")
        x += 150
    im.save(path)
    return heights


h_before = icon_row(24.0, os.path.join(OUT, "fix5-w3-lyrics-icon-before.png"),
                    "ITEM 9 — SEBELUM: quote 24, tetangga 20")
h_after = icon_row(20.0, os.path.join(OUT, "fix5-w3-lyrics-icon-after.png"),
                   "ITEM 9 — SESUDAH: semua 20 (fix batch 5)")
print("ITEM9 before heights (shuffle,list,quote,speaker):", h_before)
print("ITEM9 after  heights (shuffle,list,quote,speaker):", h_after)

# ---------------- ITEM 5: menu titik-tiga ----------------
def menu(rows, path, title):
    W = 300
    H = 30 + int(16 + len(rows) * 44) + 30
    im = Image.new("RGBA", (W, H), BG + (255,))
    d = ImageDraw.Draw(im)
    d.text((16, 8), title, font=font(13, True), fill=INK + (255,))
    mh = 16 + len(rows) * 44
    top = 30
    d.rounded_rectangle([16, top, 16 + 240, top + mh], radius=18,
                        fill=PANEL + (255,), outline=TURQ + (255,), width=1)
    for i, (name, label) in enumerate(rows):
        ry = top + 8 + i * 44
        draw_icon(im, name, 16 + 24, ry + 22, 20.0, INK)
        d.text((16 + 48, ry + 11), label, font=font(14), fill=INK + (255,))
    d.text((16, top + mh + 8), f"tinggi menu = {mh}px  (16 + {len(rows)}x44)",
           font=font(11), fill=DIM + (255,))
    im.save(path)
    print("ITEM5", path, "h=", mh)


menu([("moon", "Sleep timer"), ("picture-in-picture-2", "Mini player"),
      ("maximize", "Fullscreen")],
     os.path.join(OUT, "fix5-w3-more-menu-before.png"),
     "ITEM 5 — SEBELUM: 3 baris, 148px")
menu([("moon", "Sleep timer"), ("picture-in-picture-2", "Mini player")],
     os.path.join(OUT, "fix5-w3-more-menu-after.png"),
     "ITEM 5 — SESUDAH: 2 baris, 104px")
print("OK", OUT)

# ---------------- ITEM 3: halaman Semua artis (diagram geometri) ----------------
# Bukan render app: diagram posisi dari draw_all_artists (top 72 -> 14,
# pill 14..54 dihapus). Teks DejaVu, bukan Segoe UI; lebar pill perkiraan.
def artists_page(before, path, title):
    W, H = 640, 360
    im = Image.new("RGBA", (W, H), BG + (255,))
    d = ImageDraw.Draw(im)
    d.text((16, 8), title, font=font(13, True), fill=INK + (255,))
    x0, x1 = 16, W - 16
    top = 72 if before else 14
    y = 40
    if before:
        # pill Kembali 14..54 (relatif: y+14..y+54 -> di diagram 54..94)
        d.rounded_rectangle([x0, 54, x0 + 118, 94], radius=20,
                            fill=PANEL + (255,), outline=(220, 60, 60, 255), width=2)
        d.text((x0 + 40, 66), "Kembali", font=font(13), fill=INK + (255,))
        d.line([x0 + 22, 74, x0 + 34, 74], fill=INK + (255,), width=2)
        d.text((x0 + 124, 66), "DIHAPUS (duplikat window back)", font=font(12),
               fill=(220, 90, 90, 255))
    # judul + subjudul (top = 72 sebelum, 14 sesudah)
    ty = 40 + (top - 14) if before else 40
    d.text((x0, ty + 14), "Semua artis", font=font(20, True), fill=INK + (255,))
    d.text((x0, ty + 52), "8 artis rekomendasi", font=font(12), fill=DIM + (255,))
    # 3 baris artis
    ly = ty + 86
    for i, name in enumerate(["NIKI", "Tulus", "NOAH"]):
        d.ellipse([x0 + 8, ly + 6, x0 + 48, ly + 46], fill=PANEL + (255,))
        d.text((x0 + 28, ly + 15), name[0], font=font(13, True),
               fill=TURQ + (255,), anchor="ma")
        d.text((x0 + 60, ly + 14), name, font=font(13, True), fill=INK + (255,))
        ly += 56
    d.text((16, H - 22), "DIAGRAM GEOMETRI — posisi dari draw_all_artists, bukan screenshot Wine",
           font=font(11), fill=DIM + (255,))
    im.save(path)
    print("ITEM3", path)


artists_page(True, os.path.join(OUT, "fix5-w3-allartists-before.png"),
             "ITEM 3 — SEBELUM: pill Kembali 14..54, judul y=72")
artists_page(False, os.path.join(OUT, "fix5-w3-allartists-after.png"),
             "ITEM 3 — SESUDAH: tanpa pill, judul naik y=14")
