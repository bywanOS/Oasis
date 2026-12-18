"""Mock geometri drag-reorder feel (fix11 W1) — 3 momen.

MOCK, bukan screenshot app live (exe Windows tidak bisa jalan di VM
Linux; Wine tidak ada di VM). Geometri disalin persis dari kode
sesudah perbaikan fix11 W1:
- Panel antrean: pitch 52 (normal, np_queue_pitch(false)), baris
  setinggi pitch-4 = 48, x = PAD+8 .. w-PAD-8 (PAD 16).
- Warna dari palet theme gelap 0 di src/app/mod.rs: CARD
  (0.035,0.133,0.173), TURQ (0.243,0.839,0.773), SAND
  (0.949,0.753,0.471) = #F2C078, INK (0.957,0.937,0.902),
  DIM (0.565,0.710,0.757), BG (0.004,0.035,0.047).
- Target/garis/geser dari helper murni src/lib.rs (drag_target,
  drag_row_shift, drag_drop_line_y, drag_lift_top): target dari
  TENGAH baris terangkat, garis di tepi atas slot tujuan,
  baris lain geser +-pitch (animasi drag_anim_step tau 70ms,
  mock menampilkan keadaan geser penuh).
- Garis putus-putus: segmen 12px + jeda 8px, tebal 2px, SAND
  (draw.rs dashed_line). Outline baris terangkat: SAND 2px,
  radius RADIUS (draw.rs drag_outline). Bg baris terangkat:
  CARD 0.92.
- Momen 1: Lagu B (from=1) di-drag ke target=3; baris C,D naik
  52px; garis di 236, baris terangkat di 250 (tengah 276 -> slot 3).
- Momen 2: Lagu E (from=4) di-drag ke target=1; baris B,C,D turun
  52px; garis di 132, baris terangkat di 150 (tengah 176 -> slot 1).
- Momen 3: sesudah lepas (commit): urutan A,C,D,B,E,F; tanpa
  outline/garis/geser.

Nama lagu A-F fiktif (placeholder mock), bukan lagu asli.
"""

from PIL import Image, ImageDraw, ImageFont

S = 2  # skala render
W, H = 720, 470
BG = (1, 9, 12)
CARD = (9, 34, 44)
PANEL = (4, 20, 27)
TURQ = (62, 214, 197)
SAND = (242, 192, 120)
INK = (244, 239, 230)
DIM = (144, 181, 193)
CARD_LIFT = (9, 34, 44)

try:
    FB = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 13 * S)
    F = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 12 * S)
    FS = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 11 * S)
    FCAP = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 14 * S)
except OSError:
    FB = F = FS = FCAP = ImageFont.load_default()

PITCH = 52
ROW_H = 48
LIST_TOP = 80
X0, X1 = 64, 656
TRACKS = [
    ("Lagu A", "Artis A", "3:24", True),
    ("Lagu B", "Artis B", "2:58", False),
    ("Lagu C", "Artis C", "4:12", False),
    ("Lagu D", "Artis D", "3:03", False),
    ("Lagu E", "Artis E", "2:41", False),
    ("Lagu F", "Artis F", "5:17", False),
]


def col(c, a=1.0):
    return tuple(round(v * a + b * (1 - a)) for v, b in zip(c, BG))


def rr(d, box, rad, fill=None, outline=None, width=1):
    d.rounded_rectangle(box, radius=rad, fill=fill, outline=outline, width=width)


def draw_row(d, idx, top, lifted=False):
    title, artist, dur, is_cur = TRACKS[idx]
    r = [X0 * S, top * S, X1 * S, (top + ROW_H) * S]
    if lifted:
        rr(d, r, 14 * S, fill=CARD_LIFT, outline=SAND, width=2 * S)
    else:
        if is_cur:
            rr(d, r, 14 * S, fill=col(TURQ, 0.16))
    # grip 6 titik
    gy = (top + ROW_H / 2) * S
    gx = (X0 + 14) * S
    for dx, dy in [(-4, -7), (4, -7), (-4, 0), (4, 0), (-4, 7), (4, 7)]:
        d.ellipse([gx + dx * S - 2 * S, gy + dy * S - 2 * S,
                   gx + dx * S + 2 * S, gy + dy * S + 2 * S], fill=DIM)
    # cover 36
    th = [(X0 + 28) * S, (top + 6) * S, (X0 + 64) * S, (top + 42) * S]
    rr(d, th, 8 * S, fill=CARD)
    d.text(((X0 + 46) * S, (top + 24) * S), "\u266a", font=F, fill=DIM, anchor="mm")
    tc = TURQ if is_cur else INK
    d.text(((X0 + 72) * S, (top + 13) * S), title, font=FB, fill=tc, anchor="lm")
    d.text(((X0 + 72) * S, (top + 34) * S), artist, font=F, fill=DIM, anchor="lm")
    d.text(((X1 - 40) * S, (top + 24) * S), dur, font=F, fill=DIM, anchor="rm")
    d.text(((X1 - 16) * S, (top + 24) * S), "\u00d7", font=F, fill=DIM, anchor="mm")


def dashed_line(d, y):
    x = (X0 + 8) * S
    x1 = (X1 - 8) * S
    while x < x1:
        xe = min(x + 12 * S, x1)
        d.rectangle([x, y * S - 1 * S, xe, y * S + 1 * S], fill=SAND)
        x += 20 * S


def header(d, caption):
    d.text((40 * S, 22 * S), "Antrean \u00b7 6 lagu", font=FCAP, fill=INK, anchor="lm")
    d.text((40 * S, 44 * S), caption, font=FS, fill=DIM, anchor="lm")


def footer(d, note):
    d.text((40 * S, (H - 24) * S), note, font=FS, fill=DIM, anchor="lm")


def moment1(path):
    img = Image.new("RGB", (W * S, H * S), BG)
    d = ImageDraw.Draw(img)
    header(d, "MOMEN 1 \u2014 tengah drag ke bawah: Lagu B (from=1) -> target=3")
    # slot asal: A 80, B 132, C 184, D 236, E 288, F 340; C,D naik 52.
    draw_row(d, 0, LIST_TOP)
    draw_row(d, 2, LIST_TOP + 52)    # C naik ke slot B
    draw_row(d, 3, LIST_TOP + 104)   # D naik ke slot C
    draw_row(d, 4, LIST_TOP + 208)
    draw_row(d, 5, LIST_TOP + 260)
    dashed_line(d, LIST_TOP + 156)   # garis = tepi atas slot 3 (236)
    draw_row(d, 1, LIST_TOP + 170, lifted=True)  # B terangkat, tengah 276
    d.text((40 * S, (H - 44) * S),
           "Garis putus SAND 12/8 di y=236 (tepi atas slot tujuan 3) \u00b7 "
           "C,D geser -52px \u00b7 B terangkat, outline SAND 2px, ikut kursor",
           font=FS, fill=SAND, anchor="lm")
    footer(d, "MOCK fix11 W1 \u2014 bukan screenshot. Geometri: pitch 52, baris 48, "
              "drag_target/drag_row_shift/drag_drop_line_y (src/lib.rs).")
    img.save(path)


def moment2(path):
    img = Image.new("RGB", (W * S, H * S), BG)
    d = ImageDraw.Draw(img)
    header(d, "MOMEN 2 \u2014 tengah drag ke atas: Lagu E (from=4) -> target=1")
    # B,C,D turun 52: B 184, C 236, D 288; A 80, F 340.
    draw_row(d, 0, LIST_TOP)
    draw_row(d, 1, LIST_TOP + 104)
    draw_row(d, 2, LIST_TOP + 156)
    draw_row(d, 3, LIST_TOP + 208)
    draw_row(d, 5, LIST_TOP + 260)
    dashed_line(d, LIST_TOP + 52)    # garis = tepi atas slot 1 (132)
    draw_row(d, 4, LIST_TOP + 70, lifted=True)   # E terangkat, tengah 176
    d.text((40 * S, (H - 44) * S),
           "Garis putus SAND 12/8 di y=132 (tepi atas slot tujuan 1) \u00b7 "
           "B,C,D geser +52px \u00b7 E terangkat, outline SAND 2px",
           font=FS, fill=SAND, anchor="lm")
    footer(d, "MOCK fix11 W1 \u2014 bukan screenshot. Geometri: pitch 52, baris 48, "
              "drag_target/drag_row_shift/drag_drop_line_y (src/lib.rs).")
    img.save(path)


def moment3(path):
    img = Image.new("RGB", (W * S, H * S), BG)
    d = ImageDraw.Draw(img)
    header(d, "MOMEN 3 \u2014 sesudah lepas (commit): B pindah 2 -> 4")
    order = [0, 2, 3, 1, 4, 5]
    for slot, idx in enumerate(order):
        draw_row(d, idx, LIST_TOP + slot * PITCH)
    d.text((40 * S, (H - 44) * S),
           "Urutan baru A,C,D,B,E,F \u00b7 tanpa outline, tanpa garis, tanpa geser "
           "\u00b7 commit sekali pas lepas (queue.move_to 1->3)",
           font=FS, fill=TURQ, anchor="lm")
    footer(d, "MOCK fix11 W1 \u2014 bukan screenshot. Geometri: pitch 52, baris 48.")
    img.save(path)


if __name__ == "__main__":
    import os
    here = os.path.dirname(os.path.abspath(__file__))
    moment1(os.path.join(here, "mock-dragfeel-m1-tengah-drag-bawah.png"))
    moment2(os.path.join(here, "mock-dragfeel-m2-tengah-drag-atas.png"))
    moment3(os.path.join(here, "mock-dragfeel-m3-sesudah-lepas.png"))
    print("3 mock tersimpan di", here)
