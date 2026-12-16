"""Preview mock v0.1.39 — ikon toggle sidebar half-square ◧/◨.

MOCK, bukan screenshot app live (exe Windows tidak bisa jalan di VM
Linux). Geometri disalin persis dari half_square() di src/app/draw.rs:
persegi 14px, outline stroke 1.5, separuh terisi FillRectangle inset
0.75 dari tepi luar; warna TURQ per theme dari pal() di src/app/mod.rs.
Dua konteks: lingkaran toggle (di atas CARD) + pembatas rail (di atas
BG celah). Tiga state x tiga theme. Skrip ini juga memverifikasi piksel:
separuh terisi harus ~TURQ, separuh kosong harus ~background.
"""
from PIL import Image, ImageDraw, ImageFont

# (nama, BG, PANEL, CARD, TURQ) — pal() app/mod.rs
THEMES = [
    ("Biru teal", (0.004, 0.035, 0.047), (0.016, 0.078, 0.106),
     (0.035, 0.133, 0.173), (0.243, 0.839, 0.773)),
    ("Gelap netral", (0.039, 0.039, 0.047), (0.071, 0.071, 0.086),
     (0.118, 0.118, 0.141), (0.243, 0.839, 0.773)),
    ("Pasir terang", (0.957, 0.929, 0.878), (1.0, 0.984, 0.949),
     (0.929, 0.886, 0.800), (0.055, 0.486, 0.435)),
]
STATES = [("Lebar (terbuka) -> klik ciut", "◧", True),
          ("Ciut (64px) -> klik buka", "◨", False),
          ("Sembunyi -> klik buka", "◨", False)]

def rgb(c):
    return tuple(round(v * 255) for v in c)

def half_square(d, cx, cy, size, fill_left, col, s):
    """Mirror half_square(): outline 1.5px + isi separuh inset 0.75."""
    h = size / 2.0
    inset = 0.75
    fl, fr = (cx - h + inset, cx) if fill_left else (cx, cx + h - inset)
    d.rectangle([fl * s, (cy - h + inset) * s, fr * s, (cy + h - inset) * s],
                fill=col)
    d.rectangle([ (cx - h) * s, (cy - h) * s, (cx + h) * s, (cy + h) * s],
                outline=col, width=max(1, round(1.5 * s)))

def verify():
    """Render 1x, cek rata-rata warna separuh kiri/kanan interior."""
    for name, bg, _p, card, turq in THEMES:
        for _label, _g, fill_left in STATES[:2]:
            for ctx, base in (("toggle-CARD", card), ("divider-BG", bg)):
                im = Image.new("RGB", (14, 14), rgb(base))
                d = ImageDraw.Draw(im)
                half_square(d, 7, 7, 14, fill_left, rgb(turq), 1)
                px = im.load()
                left = [px[x, y] for x in (3, 4, 5) for y in (4, 7, 10)]
                right = [px[x, y] for x in (8, 9, 10) for y in (4, 7, 10)]
                def mean(p):
                    return tuple(sum(c[i] for c in p) // len(p) for i in range(3))
                lm, rm = mean(left), mean(right)
                filled, empty = (lm, rm) if fill_left else (rm, lm)
                assert filled == rgb(turq), (name, ctx, fill_left, filled)
                assert empty == rgb(base), (name, ctx, fill_left, empty)
    print("verify piksel OK: separuh terisi=TURQ, separuh kosong=background, 3 theme x 2 konteks")

S = 4  # skala tampil: glyph 14px -> 56px, lingkaran r13 -> r52
CELL = 124
LABEL_H = 26
COL_W = 240
try:
    FONT = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 15)
    FONT_S = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 13)
except OSError:
    FONT = FONT_S = ImageFont.load_default()

def main():
    verify()
    rows = len(STATES)
    cols = len(THEMES)
    X0 = 170
    W = X0 + cols * COL_W + 16
    H = 70 + rows * (CELL + LABEL_H)
    im = Image.new("RGB", (W, H), (24, 24, 24))
    d = ImageDraw.Draw(im)
    d.text((16, 12), "Oasis 0.1.39 — toggle sidebar half-square ◧ / ◨ (MOCK, bukan screenshot live)",
           fill=(255, 255, 255), font=FONT)
    d.text((16, 36), "Geometri D2D: persegi 14px, outline 1.5, separuh terisi — bukan emoji.",
           fill=(180, 180, 180), font=FONT_S)
    for j, (tname, bg, _p, card, turq) in enumerate(THEMES):
        d.text((X0 + j * COL_W + 8, 62), tname, fill=(255, 255, 255), font=FONT)
    for i, (slabel, glyph, fill_left) in enumerate(STATES):
        y0 = 92 + i * (CELL + LABEL_H)
        d.text((16, y0 + CELL // 2 - 22), glyph, fill=(255, 255, 255), font=FONT)
        d.text((16, y0 + CELL // 2 + 2), slabel.split(" -> ")[0], fill=(200, 200, 200), font=FONT_S)
        d.text((16, y0 + CELL // 2 + 20), "klik " + slabel.split(" -> ")[1], fill=(160, 160, 160), font=FONT_S)
        for j, (tname, bg, _p, card, turq) in enumerate(THEMES):
            x0 = X0 + j * COL_W
            # sel kiri (110px): panel PANEL + lingkaran toggle CARD r=13
            d.rectangle([x0, y0, x0 + 110, y0 + CELL], fill=rgb(_p))
            cx, cy = x0 + 55, y0 + CELL // 2
            d.ellipse([cx - 13 * S, cy - 13 * S, cx + 13 * S, cy + 13 * S],
                      fill=rgb(card))
            half_square(d, cx / S, cy / S, 14, fill_left, rgb(turq), S)
            # sel kanan (110px): pembatas rail di atas BG. Garis
            # vertikal di mock ini skematis (stub pendek): di app
            # asli garisnya sepanjang panel dengan celah 24px
            # (12px tiap sisi glyph) — glyph-nya sendiri skala pas.
            x1 = x0 + 118
            d.rectangle([x1, y0, x1 + 110, y0 + CELL], fill=rgb(bg))
            gx = x1 + 55
            gy = y0 + CELL // 2
            lw = max(1, round(1.5 * S))
            d.line([(gx, y0 + 8), (gx, gy - 12 * S - 8)], fill=rgb(turq), width=lw)
            d.line([(gx, gy + 12 * S + 8), (gx, y0 + CELL - 8)], fill=rgb(turq), width=lw)
            half_square(d, gx / S, gy / S, 14, fill_left, rgb(turq), S)
            d.text((x0, y0 + CELL + 6), "toggle  |  pembatas", fill=(170, 170, 170), font=FONT_S)
    out = "/home/hatch/workspace/music-player-bywan/docs/preview-v0139-half-square.png"
    im.save(out)
    print("saved", out, im.size)

if __name__ == "__main__":
    main()
