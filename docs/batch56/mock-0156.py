#!/usr/bin/env python3
"""Mock geometri Home 0.1.56 (BUKAN screenshot live — Wine tidak
bisa muat data Home karena Schannel/native-TLS tidak ada).

Gambar layout dari rumus yang SAMA dengan draw_home/draw.rs:
- window 1312x801, titlebar 40, rail 176/64, NP 272/0, PAD 16, GAP 12
- baris cari: [input][tombol pasir 44][tombol view 68x44]
- judul seksi pertama server 36px di atas strip
- LaguCard 4 kolom (cap 4, rumus lib card_cols/card_w):
  S1 konten 832 -> kartu 191, S2 1112 -> 261, S3 1224 -> 289
- Quick picks 1 baris; hero digambar sebagai panel kosong
  berlabel (bukan data asli) supaya proporsi kelihatan.
- List mode: baris lagu (cover + judul + artis + durasi + menu).

Jalankan: python3 docs/batch56/mock-0156.py
Keluar: docs/batch56/mock-0156-{s1,s2,s3}-card.png,
        docs/batch56/mock-0156-s1-list.png
"""
from PIL import Image, ImageDraw, ImageFont

W, H = 1312, 801
BG = (4, 20, 27)
PANEL = (9, 34, 44)
CARD = (13, 48, 61)
SAND = (232, 197, 132)
TURQ = (62, 214, 197)
INK = (235, 245, 244)
DIM = (140, 165, 165)

try:
    F20 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 20)
    F13 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 13)
    F13B = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 13)
    F12 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 12)
except OSError:
    F20 = F13 = F13B = F12 = ImageFont.load_default()


def rr(d, r, fill, rad=14):
    d.rounded_rectangle(r, radius=rad, fill=fill)


def card_cols(w, min_card=180.0, max_cols=4):
    cols = int((w - 16 * 2 + 12) // (min_card + 12))
    return max(2, min(cols, max_cols))


def card_w(w, cols):
    return (w - 16 * 2 - (cols - 1) * 12) / cols


def mock(state, mode, path):
    rail = 176 if state != "S3" else 64
    np = 272 if state == "S1" else 0
    im = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(im)
    # titlebar
    d.text((44, 12), "Oasis", font=F13B, fill=INK)
    # panel rail + konten + NP
    ch = H - 40
    main_x = 8 + rail + 8
    list_w = W - main_x - (np + 8 if np else 0) - 8
    rr(d, (8, 48, 8 + rail, ch - 84 - 8), PANEL, 18)
    rr(d, (main_x, 48, main_x + list_w, ch - 84 - 8), PANEL, 18)
    if np:
        rr(d, (W - np - 8, 48, W - 8, ch - 84 - 8), PANEL, 18)
        d.text((W - np - 8 + 16, 60), "Now Playing", font=F13B, fill=INK)
    # rail label (lebar saja)
    if rail > 100:
        d.text((28, 76), "Home", font=F13B, fill=TURQ)
        d.text((28, 120), "Browse", font=F13, fill=INK)
        d.text((28, 164), "Library", font=F13, fill=INK)
    # konten: sapaan + sublabel
    x, w = main_x, list_w
    d.text((x + 16, 56), "Good evening, Alwan", font=F20, fill=INK)
    d.text((x + 16, 86), "Rekomendasi umum · mode tamu", font=F12, fill=DIM)
    # baris cari: [input][pasir 44][view 68]
    view_r = x + w - 16
    rr(d, (x + 16, 112, view_r - 128, 156), CARD, 14)
    d.text((x + 60, 126), "Cari lagu, artis, album…", font=F13, fill=DIM)
    rr(d, (view_r - 120, 112, view_r - 76, 156), SAND, 14)
    # ikon cari: lingkaran + gagang (bukan emoji — tofu di DejaVu)
    d.ellipse((view_r - 106, 124, view_r - 90, 140), outline=(0, 0, 0), width=2)
    d.line((view_r - 92, 138, view_r - 86, 144), fill=(0, 0, 0), width=2)
    rr(d, (view_r - 68, 112, view_r, 156), CARD, 14)
    d.text((view_r - 52, 126), "▦ ▾" if mode == "card" else "☰ ▾", font=F13, fill=INK)
    y = 168
    # hero (panel kosong berlabel)
    rr(d, (x + 16, y, x + w - 16, y + 196), CARD, 18)
    d.text((x + 36, y + 24), "HERO (carousel, 5 lagu)", font=F13B, fill=INK)
    y += 196 + 16
    # chips
    for i, m in enumerate(["Feel good", "Relax", "Commute", "Energize"]):
        cx = x + 16 + i * 110
        rr(d, (cx, y, cx + 100, y + 32), CARD, 14)
        d.text((cx + 12, y + 8), m, font=F12, fill=INK)
    y += 44
    # judul seksi pertama (0.1.56: judul server, 36px)
    d.text((x + 16, y), "Lagu untukmu (judul server)", font=F13B, fill=INK)
    y += 36
    if mode == "card":
        cols = card_cols(w)
        cw = card_w(w, cols)
        for i in range(4):
            cx = x + 16 + i * (cw + 12)
            rr(d, (cx, y, cx + cw, y + cw), CARD, 14)
            d.text((cx + 12, y + cw - 44), f"Lagu {i + 1}", font=F13B, fill=INK)
            d.text((cx + 12, y + cw - 22), "Artis", font=F12, fill=DIM)
        y += cw + 16
    else:
        for i in range(4):
            rr(d, (x + 16, y, x + w - 16, y + 56), CARD, 14)
            d.text((x + 76, y + 8), f"Lagu {i + 1}", font=F13B, fill=INK)
            d.text((x + 76, y + 30), "Artis", font=F12, fill=DIM)
            d.text((x + w - 90, y + 18), "3:24", font=F12, fill=DIM)
            y += 64
    # Quick picks 1 baris
    d.text((x + 16, y), "Quick picks", font=F13B, fill=INK)
    d.text((x + w - 100, y), "Putar semua", font=F12, fill=DIM)
    y += 40
    if mode == "card":
        cols = card_cols(w)
        cw = card_w(w, cols)
        for i in range(4):
            cx = x + 16 + i * (cw + 12)
            rr(d, (cx, y, cx + cw, y + cw), CARD, 14)
    else:
        for i in range(2):
            rr(d, (x + 16, y, x + w - 16, y + 56), CARD, 14)
            y += 64
    # player bar
    rr(d, (8, H - 84, W - 8, H - 8), PANEL, 18)
    d.text((24, H - 56), "▶  Belum ada lagu", font=F13B, fill=INK)
    # label MOCK + state (di titlebar, bukan di bawah — konten
    # bisa lebih panjang dari viewport)
    d.text((W - 620, 12),
           f"MOCK GEOMETRI 0.1.56 — bukan screenshot live · {state} · {mode} · konten {w:.0f} · kartu {card_w(w, card_cols(w)):.0f} (4 kolom)",
           font=F12, fill=SAND)
    im.save(path)
    print(f"{path}: konten={w:.0f} kartu={card_w(w, card_cols(w)):.0f}")


if __name__ == "__main__":
    import os
    os.makedirs("docs/batch56", exist_ok=True)
    mock("S1", "card", "docs/batch56/mock-0156-s1-card.png")
    mock("S2", "card", "docs/batch56/mock-0156-s2-card.png")
    mock("S3", "card", "docs/batch56/mock-0156-s3-card.png")
    mock("S1", "list", "docs/batch56/mock-0156-s1-list.png")
