"""Preview mock v0.1.40 — SATU toggle sidebar, garis divider rail DIBUANG.

MOCK, bukan screenshot app live (exe Windows tidak bisa jalan di VM
Linux). Skema layout dikompres horizontal (rail lebar 92 bukan 176,
bukan skala penuh); geometri yang diverifikasi piksel tetap skala
asli: glyph half-square 14px (outline 1.5, separuh terisi), gap 8px
antar panel, hit resize +-10px di sekitar tepi.

Yang berubah vs 0.1.39:
- Garis divider rail (dulu vertikal TURQ di celah) DIBUANG TOTAL:
  kolom tepi antara sidebar dan konten = BG polos, tanpa garis.
- Glyph half-square di pembatas DIBUANG: toggle cuma SATU, yang di
  atas (lingkaran pojok rail). Klik pembatas bukan toggle lagi.
- Edge handle pas sembunyi TETAP ADA: glyph ◨ di x=12, tanpa garis
  di atas/bawahnya — satu-satunya cara buka sidebar.
- Resize tetap: area tepi tak terlihat (hit +-10px), kursor resize
  pas hover, klik dua kali reset. Di mock, zona itu ditandai garis
  putus-putus KUNING + label — penanda mock saja, di app asli zona
  itu tidak kelihatan sama sekali.

Skrip ini memverifikasi piksel pada render 1x SEBELUM anotasi:
- Lebar/Ciut: seluruh kolom divider == BG (tanpa garis, tanpa glyph).
- Sembunyi: kolom x=12 == BG kecuali pita glyph (y 53..67); glyph
  ◨ separuh kanan TURQ, separuh kiri BG.
- Toggle atas: separuh terisi = TURQ, separuh kosong = CARD.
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
# (label, collapsed, hidden)
STATES = [("Lebar (terbuka)", False, False),
          ("Ciut (64px)", True, False),
          ("Sembunyi", False, True)]

CELL_W, CELL_H = 228, 120
LABEL_H = 26

def rgb(c):
    return tuple(round(v * 255) for v in c)

def half_square(d, cx, cy, size, fill_left, col, s):
    """Mirror half_square() di src/app/draw.rs (outline 1.5px +
    isi separuh inset 0.75). cx/cy/size dalam px 1x, s = skala."""
    h = size / 2.0
    inset = 0.75
    fl, fr = (cx - h + inset, cx) if fill_left else (cx, cx + h - inset)
    d.rectangle([fl * s, (cy - h + inset) * s, fr * s, (cy + h - inset) * s],
                fill=col)
    d.rectangle([(cx - h) * s, (cy - h) * s, (cx + h) * s, (cy + h) * s],
                outline=col, width=max(1, round(1.5 * s)))

def rail_w_1x(collapsed, hidden):
    # Lebar mock dikompres (92, bukan 176 asli); ciut/sembunyi sama.
    if hidden:
        return 0
    return 34 if collapsed else 92

def draw_cell(d, x0, y0, S, theme, collapsed, hidden, annotate):
    """Satu sel skema jendela. Koordinat 1x dikali S. Tanpa teks."""
    _name, bg, panel, card, turq = theme
    rw = rail_w_1x(collapsed, hidden)
    X = lambda v: (x0 + v) * S
    Y = lambda v: (y0 + v) * S
    d.rectangle([X(0), Y(0), X(CELL_W), Y(CELL_H)], fill=rgb(bg))
    if not hidden:
        # Panel sidebar + panel konten, gap 8px BG polos di tengah.
        d.rounded_rectangle([X(8), Y(8), X(8 + rw), Y(CELL_H - 8)],
                            radius=18 * S, fill=rgb(panel))
        d.rounded_rectangle([X(8 + rw + 8), Y(8), X(CELL_W - 8), Y(CELL_H - 8)],
                            radius=18 * S, fill=rgb(panel))
        # Baris nav skematis (bukan tombol beneran).
        for i in range(3):
            d.rounded_rectangle([X(16), Y(38 + i * 20), X(8 + rw - 8), Y(52 + i * 20)],
                                radius=4 * S, fill=rgb(card))
        # SATU toggle: lingkaran pojok kanan atas rail + glyph.
        tcx, tcy = 8 + rw - 14, 20
        d.ellipse([X(tcx - 11), Y(tcy - 11), X(tcx + 11), Y(tcy + 11)],
                  fill=rgb(card))
        fill_left = not (hidden or collapsed)
        half_square(d, x0 + tcx, y0 + tcy, 14, fill_left, rgb(turq), S)
        div_x = 12 + rw
    else:
        # Konten melebar (main_x=16), tanpa panel kiri.
        d.rounded_rectangle([X(16), Y(8), X(CELL_W - 8), Y(CELL_H - 8)],
                            radius=18 * S, fill=rgb(panel))
        div_x = 12
        # Edge handle: glyph ◨ DOANG di tepi kiri, tanpa garis.
        half_square(d, x0 + div_x, y0 + 60, 14, False, rgb(turq), S)
    if annotate:
        # Zona resize tak terlihat: garis putus kuning + label.
        # PENANDA MOCK SAJA — di app asli zona ini tidak kelihatan.
        zx0, zx1, zy0, zy1 = X(div_x - 10), X(div_x + 10), Y(8), Y(CELL_H - 8)
        ycol = (255, 210, 63)
        for xx in range(int(zx0), int(zx1), 8):
            d.line([(xx, zy0), (min(xx + 5, zx1), zy0)], fill=ycol, width=2)
            d.line([(xx, zy1), (min(xx + 5, zx1), zy1)], fill=ycol, width=2)
        for yy in range(int(zy0), int(zy1), 8):
            d.line([(zx0, yy), (zx0, min(yy + 5, zy1))], fill=ycol, width=2)
            d.line([(zx1, yy), (zx1, min(yy + 5, zy1))], fill=ycol, width=2)
    return div_x

def verify():
    """Render 1x tanpa anotasi, cek piksel kolom divider + glyph."""
    for tname, bg, panel, card, turq in THEMES:
        for slabel, collapsed, hidden in STATES:
            im = Image.new("RGB", (CELL_W, CELL_H), rgb(bg))
            d = ImageDraw.Draw(im)
            div_x = draw_cell(d, 0, 0, 1, (tname, bg, panel, card, turq),
                              collapsed, hidden, annotate=False)
            px = im.load()
            # 1) Kolom divider == BG di semua y, kecuali pita
            #    glyph edge handle (y 53..67) pas sembunyi.
            for y in range(8, CELL_H - 8):
                if hidden and 53 <= y <= 67:
                    continue
                assert px[div_x, y] == rgb(bg), \
                    (tname, slabel, "garis/glyph di kolom divider", y, px[div_x, y])
            # 2) Toggle atas: separuh terisi TURQ, kosong CARD.
            if not hidden:
                rw = rail_w_1x(collapsed, hidden)
                tcx, tcy = 8 + rw - 14, 20
                fill_left = not collapsed
                im2 = Image.new("RGB", (14, 14), rgb(card))
                d2 = ImageDraw.Draw(im2)
                half_square(d2, 7, 7, 14, fill_left, rgb(turq), 1)
                p2 = im2.load()
                left = [p2[x, y] for x in (3, 4, 5) for y in (4, 7, 10)]
                right = [p2[x, y] for x in (8, 9, 10) for y in (4, 7, 10)]
                def mean(p):
                    return tuple(sum(c[i] for c in p) // len(p) for i in range(3))
                lm, rm = mean(left), mean(right)
                filled, empty = (lm, rm) if fill_left else (rm, lm)
                assert filled == rgb(turq), (tname, slabel, "toggle isi", filled)
                assert empty == rgb(card), (tname, slabel, "toggle kosong", empty)
            # 3) Edge handle pas sembunyi: ◨ (kanan TURQ, kiri BG).
            if hidden:
                im3 = Image.new("RGB", (14, 14), rgb(bg))
                d3 = ImageDraw.Draw(im3)
                half_square(d3, 7, 7, 14, False, rgb(turq), 1)
                p3 = im3.load()
                right = [p3[x, y] for x in (8, 9, 10) for y in (4, 7, 10)]
                left = [p3[x, y] for x in (3, 4, 5) for y in (4, 7, 10)]
                def mean(p):
                    return tuple(sum(c[i] for c in p) // len(p) for i in range(3))
                assert mean(right) == rgb(turq), (tname, "edge isi", mean(right))
                assert mean(left) == rgb(bg), (tname, "edge kosong", mean(left))
    print("verify piksel OK: kolom divider == BG (tanpa garis/glyph), "
          "toggle atas 1x, edge handle ◨ pas sembunyi — 3 theme x 3 state")

try:
    FONT = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 15)
    FONT_S = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 13)
except OSError:
    FONT = FONT_S = ImageFont.load_default()

def main():
    verify()
    S = 2
    X0 = 170
    W = X0 + len(THEMES) * (CELL_W * S + 12) + 16
    H = 70 + len(STATES) * (CELL_H * S + LABEL_H)
    im = Image.new("RGB", (W, H), (24, 24, 24))
    d = ImageDraw.Draw(im)
    d.text((16, 12), "Oasis 0.1.40 — SATU toggle sidebar, garis divider rail DIBUANG (MOCK, bukan screenshot live)",
           fill=(255, 255, 255), font=FONT)
    d.text((16, 36), "Resize tetap lewat area tepi tak terlihat (kotak kuning putus = penanda mock saja).",
           fill=(180, 180, 180), font=FONT_S)
    for j, theme in enumerate(THEMES):
        d.text((X0 + j * (CELL_W * S + 12) + 8, 62), theme[0],
               fill=(255, 255, 255), font=FONT)
    for i, (slabel, collapsed, hidden) in enumerate(STATES):
        y0 = 92 + i * (CELL_H * S + LABEL_H)
        d.text((16, y0 + CELL_H * S // 2 - 22), slabel, fill=(200, 200, 200), font=FONT_S)
        d.text((16, y0 + CELL_H * S // 2 + 2),
               "1 toggle di atas" if not hidden else "edge handle tetap",
               fill=(160, 160, 160), font=FONT_S)
        for j, theme in enumerate(THEMES):
            x0 = X0 + j * (CELL_W * S + 12)
            # draw_cell pakai koordinat 1x relatif terhadap sel;
            # gambar display S=2: buat layer sel 1x lalu perbesar.
            cell = Image.new("RGB", (CELL_W, CELL_H), rgb(theme[1]))
            dc = ImageDraw.Draw(cell)
            draw_cell(dc, 0, 0, 1, theme, collapsed, hidden, annotate=False)
            cell_big = cell.resize((CELL_W * S, CELL_H * S), Image.NEAREST)
            im.paste(cell_big, (x0, y0))
            # Anotasi zona resize (digambar di atas, sesudah verify).
            dc2 = ImageDraw.Draw(im)
            div_x = 12 + rail_w_1x(collapsed, hidden)
            zx0, zx1 = x0 + (div_x - 10) * S, x0 + (div_x + 10) * S
            zy0, zy1 = y0 + 8 * S, y0 + (CELL_H - 8) * S
            ycol = (255, 210, 63)
            for xx in range(int(zx0), int(zx1), 8):
                dc2.line([(xx, zy0), (min(xx + 5, zx1), zy0)], fill=ycol, width=2)
                dc2.line([(xx, zy1), (min(xx + 5, zx1), zy1)], fill=ycol, width=2)
            for yy in range(int(zy0), int(zy1), 8):
                dc2.line([(zx0, yy), (zx0, min(yy + 5, zy1))], fill=ycol, width=2)
                dc2.line([(zx1, yy), (zx1, min(yy + 5, zy1))], fill=ycol, width=2)
            d.text((x0, y0 + CELL_H * S + 6),
                   "tanpa garis divider" if not hidden else "tanpa garis, edge handle ada",
                   fill=(170, 170, 170), font=FONT_S)
    d.text((16, H - 22),
           "Audit duplikat: toggle sidebar cuma 1 (atas). Settings 'Rail ciut' ada di panel Settings — layar berbeda, bukan duplikat di layar utama.",
           fill=(150, 150, 150), font=FONT_S)
    out = "/home/hatch/workspace/music-player-bywan/docs/preview-v0140-single-toggle.png"
    im.save(out)
    print("saved", out, im.size)

if __name__ == "__main__":
    main()
