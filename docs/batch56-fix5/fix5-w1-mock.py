#!/usr/bin/env python3
"""Mock/simulasi geometri fix5-w1 (Oasis 0.1.56, ITEM 1 + ITEM 4).

Skematik top-level layout, window live 1312x761. Semua angka dari fungsi
geometri di src/lib.rs (np_tab_strip / rail_tab_strip /
np_tab_content_right / content_main_x) — BUKAN dari screenshot live.
Sebelum = geometri batch 4 (tab = overlay di atas konten);
sesudah = fix batch 5 (tab = sliver CARD di slot layout sendiri,
gap TAB_STRIP_PAD 16 di kedua sisi, konten clip ke areanya sendiri).
Tiap setengah memakai panel setinggi slot-nya sendiri (bukan tinggi
penuh window) supaya perbandingan sebelum/sesudah terbaca 1:1.
"""
from PIL import Image, ImageDraw, ImageFont

W = 1312
BG = (1, 9, 12)
PANEL = (9, 34, 44)
CARD = (18, 58, 72)
TAB = (26, 78, 94)
TURQ = (62, 214, 197)
INK = (235, 245, 243)
DIM = (150, 172, 168)
RED = (255, 90, 80)
GREEN = (90, 220, 150)

try:
    F_TITLE = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 19)
    F = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 15)
    F_S = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 14)
    F_BIG = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 24)
except OSError:
    F_TITLE = F = F_S = F_BIG = ImageFont.load_default()


def panel(d, box, fill=PANEL):
    d.rounded_rectangle(box, radius=14, fill=fill)


def chevron(d, cx, cy, direction, s=8):
    if direction == "<":
        pts = [(cx + s, cy - s), (cx - s, cy), (cx + s, cy + s)]
    else:
        pts = [(cx - s, cy - s), (cx + s, cy), (cx - s, cy + s)]
    d.line(pts, fill=TURQ, width=3, joint="curve")


def np_half(d, y0, h, before):
    d.text((16, y0), "NP TERSEMBUNYI (w=1312) — tab < di tepi kanan",
           font=F_TITLE, fill=INK)
    top, bot = y0 + 34, y0 + h - 30
    tab_l, tab_r = W - 46.0, W - 24.0
    c_right = (W - 8.0) if before else (W - 62.0)
    panel(d, [200, top, c_right, bot])
    d.text((216, top + 10), "About the artist", font=F, fill=INK)
    for i, ln in enumerate(["lebih dari 30 tahun berkarya, dikenal lewat",
                            "lagu-lagu pop Indonesia. Sumber: Wikipedia…"]):
        d.text((216, top + 38 + i * 22), ln, font=F_S, fill=DIM)
    panel(d, [tab_l, top, tab_r, bot], fill=TAB)
    chevron(d, (tab_l + tab_r) / 2, (top + bot) / 2, "<")
    if before:
        d.rectangle([tab_l, top + 34, tab_r, top + 84], outline=RED, width=3)
        d.text((200, bot + 6),
               "SEBELUM: konten sampai w-8, teks s.d. 1288 — tab 1266..1288 menimpa teks",
               font=F_S, fill=RED)
    else:
        d.line([(c_right - 16, top + 34), (c_right - 16, top + 88)],
               fill=GREEN, width=2)
        d.text((200, bot + 6),
               "SESUDAH: konten berakhir 1250 (= w-62), teks maks 1234, gap 16 | tab 1266..1288 | gap 16",
               font=F_S, fill=GREEN)


def rail_half(d, y0, h, before):
    d.text((16, y0), "RAIL CIUT 64px (w=1312) — tab > di tepi rail",
           font=F_TITLE, fill=INK)
    top, bot = y0 + 34, y0 + h - 30
    if before:
        main_x, tab_l, tab_r = 80.0, 42.0, 64.0
    else:
        main_x, tab_l, tab_r = 126.0, 88.0, 110.0
    panel(d, [8, top, 72, bot])
    for yy in (top + 28, top + 66, top + 104):
        d.rounded_rectangle([30, yy - 10, 50, yy + 10], radius=4,
                            outline=TURQ, width=2)
    panel(d, [main_x, top, W - 8, bot])
    d.text((main_x + 16, top + 10), "Konten Home", font=F, fill=INK)
    panel(d, [tab_l, top, tab_r, bot], fill=TAB)
    chevron(d, (tab_l + tab_r) / 2, (top + bot) / 2, ">")
    if before:
        d.rectangle([tab_l, top + 24, tab_r, top + 144], outline=RED, width=3)
        d.text((200, bot + 6),
               "SEBELUM: tab 42..64 di DALAM panel rail 8..72 — menimpa ikon rail 30..50 (overlap 8px)",
               font=F_S, fill=RED)
    else:
        d.text((200, bot + 6),
               "SESUDAH: rail 8..72 | gap 16 | tab 88..110 | gap 16 | konten mulai 126 — ikon 30..50 utuh",
               font=F_S, fill=GREEN)


def main():
    H = 1000
    img = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(img)
    d.text((16, 8), "Oasis 0.1.56 fix batch 5 — ITEM 1 + ITEM 4 (mock geometri, w=1312)",
           font=F_BIG, fill=INK)
    d.text((16, 44), "SEBELUM (batch 4) — tab = overlay", font=F_TITLE, fill=RED)
    np_half(d, 74, 190, before=True)
    rail_half(d, 300, 190, before=True)
    d.text((16, 526), "SESUDAH (fix5-w1) — tab = sliver CARD di slot layout sendiri",
           font=F_TITLE, fill=GREEN)
    np_half(d, 556, 190, before=False)
    rail_half(d, 782, 190, before=False)
    img.save("/tmp/fix5-w1-mock-before-after.png")
    print("saved", img.size)


if __name__ == "__main__":
    main()
