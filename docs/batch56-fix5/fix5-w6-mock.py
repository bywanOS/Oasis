#!/usr/bin/env python3
"""Mock before-after fix batch 5 item 8 (W6): baris lagu yang
diputar di detail playlist — dulu "+□□", sekarang "+" bersih.

Geometri PERSIS kode (song_row + oasis::song_row_right):
- ROW_H 56, PAD 16, baris x+16..x+w-16 (r), tinggi r 52
- "+" icon_btn: tengah bx = r.right-92, box 36, glyph plus 18
- durasi: rect r.right-68..r.right-14, teks rata kanan
- SEBELUM: ikon "pause" Lucide stroke di px = r.right-76,
  16px nominal -> 2 rect hollow pasir (mask 96x96 verbatim:
  rect 4x16 rx1 di x=6 dan x=14, stroke 2) — di layar jadi
  dua kotak kosong, menumpuk ~9px ke kotak "+" (890..926)
- SESUDAH: tidak ada glyph di antara "+" dan durasi; penanda
  baris diputar cukup tint turquoise + judul turquoise.

Warna token theme 0: BG (1,9,12), PANEL (4,20,27),
CARD (9,34,44), TURQ (62,214,197), SAND (242,192,120),
INK (244,239,230), DIM (144,181,193).
Jalankan: python3 docs/batch56-fix5/fix5-w6-mock.py
Keluar: docs/batch56-fix5/fix5-w6-before-after.png
"""
import os
from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "fix5-w6-before-after.png")

BG = (1, 9, 12)
PANEL = (4, 20, 27)
CARD = (9, 34, 44)
TURQ = (62, 214, 197)
SAND = (242, 192, 120)
INK = (244, 239, 230)
DIM = (144, 181, 193)
TINT = (7, 52, 52)  # PANEL + TURQ 0.14 (perkiraan visual)

F_B = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
F_R = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
f13b = ImageFont.truetype(F_B, 15)
f12 = ImageFont.truetype(F_R, 14)
f12r = ImageFont.truetype(F_R, 14)
f11 = ImageFont.truetype(F_R, 13)
f16b = ImageFont.truetype(F_B, 18)

ROW_W = 900
ROW_H = 56


def draw_row(d, y, playing, with_pause):
    """Satu baris lagu selebar ROW_W di y. r.right = ROW_W-16."""
    r_left, r_right = 16, ROW_W - 16
    r_top, r_bot = y + 2, y + ROW_H - 2
    d.rounded_rectangle([r_left, r_top, r_right, r_bot], radius=14,
                        fill=TINT if playing else PANEL)
    # thumb 40x40 + ikon music (dua not balok skematik)
    th = (r_left + 8, r_top + 6, r_left + 48, r_bot - 6)
    d.rounded_rectangle(th, radius=6, fill=CARD)
    cx = (th[0] + th[2]) / 2
    cy = (th[1] + th[3]) / 2
    d.ellipse([cx - 11, cy - 2, cx - 5, cy + 4], outline=DIM, width=2)
    d.ellipse([cx + 3, cy - 5, cx + 9, cy + 1], outline=DIM, width=2)
    d.line([cx - 5, cy - 1, cx - 5, cy - 12], fill=DIM, width=2)
    d.line([cx + 9, cy - 4, cx + 9, cy - 14], fill=DIM, width=2)
    d.line([cx - 5, cy - 12, cx + 9, cy - 14], fill=DIM, width=2)
    # judul + artis
    tx = th[2] + 12
    d.text((tx, r_top + 4), "Menari-nari", font=f13b,
           fill=TURQ if playing else INK)
    d.text((tx, r_top + 27), "Raim Laode", font=f12, fill=DIM)
    # durasi rata kanan di r.right-14
    dur = "6:29"
    dw = d.textlength(dur, font=f12r)
    d.text((r_right - 14 - dw, cy - 8), dur, font=f12r, fill=DIM)
    # tombol "+" : tengah bx = r.right-92, glyph 18
    bx = r_right - 92
    d.line([bx - 9, cy, bx + 9, cy], fill=INK, width=2)
    d.line([bx, cy - 9, bx, cy + 9], fill=INK, width=2)
    if with_pause:
        # Ikon pause Lucide stroke 16px: 2 rect hollow pasir,
        # tengah px = r.right-76; tiap rect ~4px lebar, 13px
        # tinggi, outline ~2px, tengah kosong (= tofu).
        px = r_right - 76
        for ox in (-7, 3):
            d.rounded_rectangle(
                [px + ox, cy - 7, px + ox + 4, cy + 7],
                radius=1, outline=SAND, width=2)
    return d


def label(d, x, y, text, color):
    d.text((x, y), text, font=f16b, fill=color)


def main():
    W = ROW_W + 32
    H = 56 + 44 + 56 + 44 + 56 + 24
    im = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(im)
    y = 16
    label(d, 16, y, "SEBELUM — baris diputar:  + \u25a1\u25a1  (ikon pause stroke)",
          SAND)
    draw_row(d, y + 28, playing=True, with_pause=True)
    y += 56 + 44
    label(d, 16, y, "SESUDAH — baris diputar:  +  saja (tint + judul turquoise tetap)",
          TURQ)
    draw_row(d, y + 28, playing=True, with_pause=False)
    y += 56 + 44
    label(d, 16, y, "Baris lain (tidak diputar) — tidak berubah, \"+\" sudah bersih",
          DIM)
    draw_row(d, y + 28, playing=False, with_pause=False)
    im.save(OUT)
    print("wrote", OUT, im.size)


if __name__ == "__main__":
    main()
