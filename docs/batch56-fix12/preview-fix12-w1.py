"""Mock geometri batch 12 W1 — 3 fitur (Poster, Audio Pipeline, Dengarkan lagi).

MOCK, bukan screenshot app live (exe Windows tidak bisa jalan di VM
Linux; Wine tidak ada di VM). Geometri disalin dari kode sesudah
perubahan fix12 W1:

- Poster (draw_fullscreen, np_mode 4): poster_layout(1312, 801) di
  src/lib.rs — cover kotak side 524.8 (40% lebar), top 78.1,
  judul f28 di y 618.9, artis f15 di y 666.9, seek di ch-92 = 709,
  kontrol di bawahnya. Tanpa vinyl, tanpa lirik.
- Audio Pipeline (draw_now_playing): panel NP 272 (default),
  cover = panel-32 = 240, judul/artis 78, Next 108, Credits 140,
  Pipeline kartu 140 (np_pipeline_card_h: baris y+36, pitch 17,
  6 baris) + celah 16. Baris contoh stream AAC 128 kbps 44.1 kHz,
  bit depth "—" (stream tidak punya), decoder Symphonia (rodio),
  output Speaker (default sistem).
- Dengarkan lagi (draw_home): strip lagu id 1003, card_w dari
  strip_card_w(832, 4) = 180, gap 12, peek 64 (STRIP_PEEK_W),
  judul seksi f15 36px, kartu cover kotak + judul/artis di dalam.
  Lagu di mock fiktif (placeholder), bukan lagu asli.

Warna dari palet theme gelap 0 di src/app/mod.rs: BG (1,9,12),
PANEL (4,20,27), CARD (9,34,44), TURQ (62,214,197),
SAND (242,192,120), INK (244,239,230), DIM (144,181,193).
"""

import os

from PIL import Image, ImageDraw, ImageFont

here = os.path.dirname(os.path.abspath(__file__))

BG = (1, 9, 12)
PANEL = (4, 20, 27)
CARD = (9, 34, 44)
CARD65 = (9, 34, 44)
TURQ = (62, 214, 197)
SAND = (242, 192, 120)
INK = (244, 239, 230)
DIM = (144, 181, 193)
COVER_A = (16, 90, 100)
COVER_B = (62, 214, 197)


def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    try:
        return ImageFont.truetype(f"/usr/share/fonts/truetype/dejavu/{name}", size)
    except OSError:
        return ImageFont.load_default()


def rr(d, box, r, fill=None, outline=None, width=1):
    d.rounded_rectangle(box, radius=r, fill=fill, outline=outline, width=width)


def cover_block(d, box, label="Cover"):
    x0, y0, x1, y1 = [int(v) for v in box]
    steps = 24
    for i in range(steps):
        t = i / (steps - 1)
        c = tuple(int(COVER_A[k] + (COVER_B[k] - COVER_A[k]) * t) for k in range(3))
        d.rectangle([x0 + (x1 - x0) * i / steps, y0, x0 + (x1 - x0) * (i + 1) / steps + 1, y1], fill=c)
    d.text(((x0 + x1) / 2, (y0 + y1) / 2), label, font=font(16), fill=INK, anchor="mm")


def mock_tag(d, w, text):
    d.rectangle([0, 0, w, 26], fill=(120, 30, 30))
    d.text((8, 13), "MOCK — bukan screenshot app", font=font(13, bold=True), fill=(255, 255, 255), anchor="lm")


def footer(d, w, h, text):
    d.text((8, h - 8), text, font=font(11), fill=DIM, anchor="lb")


# ---------------------------------------------------------------- Poster
def poster(path):
    S = 0.5
    W, H = int(1312 * S), int(801 * S)
    img = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(img)
    mock_tag(d, W, "")
    # Latar: warna cover digelapkan 0.55 (fs_col * 0.55) — mock pakai teal gelap.
    d.rectangle([0, 26, W, H], fill=(5, 26, 30))
    # Dropdown mode.
    rr(d, [10, 30, 75, 54], 7, fill=CARD)
    d.text((18, 42), "Poster", font=font(13, bold=True), fill=INK, anchor="lm")
    d.text((62, 42), "v", font=font(12, bold=True), fill=TURQ, anchor="lm")
    # Cover: side 524.8, top 78.1 (poster_layout 1312x801).
    side = 524.8 * S
    ct = 78.1 * S
    cx = W / 2
    rr(d, [cx - side / 2, ct, cx + side / 2, ct + side], 14, fill=CARD)
    cover_block(d, [cx - side / 2, ct, cx + side / 2, ct + side])
    # Judul gede (f28) + artis (f15).
    d.text((W / 2, (618.9 + 20) * S), "Judul Lagu Yang Panjang Sekali", font=font(15, bold=True), fill=INK, anchor="mm")
    d.text((W / 2, (666.9 + 14) * S), "Nama Artis", font=font(11), fill=DIM, anchor="mm")
    # Seek (by = ch-92) + kontrol.
    by = (801 - 92) * S
    d.text((W * 0.18 - 26, by + 7), "1:12", font=font(10), fill=DIM, anchor="rm")
    rr(d, [W * 0.18, by + 5, W * 0.82, by + 9], 2, fill=(20, 60, 66))
    rr(d, [W * 0.18, by + 5, W * 0.18 + (W * 0.64) * 0.3, by + 9], 2, fill=TURQ)
    d.ellipse([W * 0.18 + (W * 0.64) * 0.3 - 5, by + 2, W * 0.18 + (W * 0.64) * 0.3 + 5, by + 12], fill=INK)
    d.text((W * 0.82 + 26, by + 7), "4:02", font=font(10), fill=DIM, anchor="lm")
    ccx, ccy = W / 2, by + 44
    d.text((ccx - 56, ccy), "<<", font=font(14, bold=True), fill=INK, anchor="mm")
    d.text((ccx, ccy), ">", font=font(18, bold=True), fill=INK, anchor="mm")
    d.text((ccx + 56, ccy), ">>", font=font(14, bold=True), fill=INK, anchor="mm")
    # Tanpa footer: kontrol di by+44 sudah dekat tepi bawah
    # (mock_tag di atas sudah melabeli MOCK).
    img.save(path)
    print("saved", path)


# --------------------------------------------------------- Audio Pipeline
def pipeline(path):
    S = 2
    PW = 272
    W, H = PW * S, 800 * S
    img = Image.new("RGB", (W, H), PANEL)
    d = ImageDraw.Draw(img)
    mock_tag(d, W, "")
    y = 26
    d.text((16 * S, (y + 12) * S), "Now Playing", font=font(13, bold=True), fill=INK, anchor="lm")
    y = 52
    cov = PW - 32
    rr(d, [16 * S, y * S, (16 + cov) * S, (y + cov) * S], 14 * S, fill=CARD)
    cover_block(d, [16 * S, y * S, (16 + cov) * S, (y + cov) * S])
    y += cov + 16
    d.text((16 * S, (y + 13) * S), "Judul Lagu", font=font(15, bold=True), fill=INK, anchor="lm")
    y += 26
    d.text((16 * S, (y + 11) * S), "Nama Artis", font=font(12), fill=DIM, anchor="lm")
    y += 36
    # Next card 84.
    rr(d, [16 * S, y * S, (PW - 16) * S, (y + 84) * S], 14 * S, fill=CARD)
    d.text((32 * S, (y + 23) * S), "Next in queue", font=font(13, bold=True), fill=INK, anchor="lm")
    d.text((32 * S, (y + 46) * S), "Lagu Berikutnya", font=font(13, bold=True), fill=INK, anchor="lm")
    d.text((32 * S, (y + 66) * S), "Artis Berikutnya", font=font(12), fill=DIM, anchor="lm")
    y += 84 + 24
    # Credits card 124.
    rr(d, [16 * S, y * S, (PW - 16) * S, (y + 124) * S], 14 * S, fill=CARD)
    d.text((32 * S, (y + 23) * S), "Credits", font=font(13, bold=True), fill=INK, anchor="lm")
    for i, (k, v) in enumerate([("Judul", "Judul Lagu"), ("Artis", "Nama Artis"),
                                ("Album", "-"), ("Durasi", "4:02"), ("Sumber", "YouTube Music")]):
        ry = y + 38 + i * 17
        d.text((32 * S, (ry + 8) * S), k, font=font(12), fill=DIM, anchor="lm")
        d.text((96 * S, (ry + 8) * S), v, font=font(12), fill=INK, anchor="lm")
    y += 124 + 16
    # Audio Pipeline card 140 (BARU).
    rr(d, [16 * S, y * S, (PW - 16) * S, (y + 140) * S], 14 * S, fill=CARD)
    rr(d, [16 * S, y * S, (PW - 16) * S, (y + 140) * S], 14 * S, outline=TURQ, width=2)
    d.text((32 * S, (y + 23) * S), "Audio Pipeline", font=font(13, bold=True), fill=TURQ, anchor="lm")
    rows = [("Codec", "AAC"), ("Bitrate", "128 kbps"), ("Sample rate", "44.1 kHz"),
            ("Bit depth", "—"), ("Decoder", "Symphonia (rodio)"),
            ("Output", "Speaker (default sistem)")]
    for i, (k, v) in enumerate(rows):
        ry = y + 36 + i * 17
        d.text((32 * S, (ry + 8) * S), k, font=font(12), fill=DIM, anchor="lm")
        d.text((116 * S, (ry + 8) * S), v, font=font(12), fill=INK, anchor="lm")
    footer(d, W, H, "MOCK fix12 W1 — Audio Pipeline: kartu 140 di bawah Credits, 6 baris.")
    img.save(path)
    print("saved", path)


# ----------------------------------------------------------- Dengarkan lagi
def replay(path):
    S = 1
    W, H = 864, 340
    img = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(img)
    mock_tag(d, W, "")
    y = 40
    d.text((16, y + 16), "Dengarkan lagi", font=font(15, bold=True), fill=INK, anchor="lm")
    y += 36
    # strip_card_w(832, 4) = 180, gap 12, peek 64.
    cw, gap = 180, 12
    songs = [("Lagu Satu", "Artis A"), ("Lagu Dua", "Artis B"),
             ("Lagu Tiga", "Artis C"), ("Lagu Empat", "Artis D"),
             ("Lagu Lima", "Artis E")]
    for i, (t, a) in enumerate(songs):
        x0 = 16 + i * (cw + gap)
        if x0 >= W:
            break
        vis_w = min(cw, W - 16 - x0)
        rr(d, [x0, y, x0 + cw, y + cw], 14, fill=CARD)
        cover_block(d, [x0, y, x0 + vis_w, y + cw], label="")
        # Fade bawah + label (gradasi diagonal mock: strip gelap).
        d.rectangle([x0, y + cw - 56, x0 + vis_w, y + cw], fill=(1, 9, 12))
        d.text((x0 + 12, y + cw - 40), t, font=font(13, bold=True), fill=INK, anchor="lm")
        d.text((x0 + 12, y + cw - 18), a, font=font(12), fill=DIM, anchor="lm")
    # Pill chevron kanan (scroll > 0 / < max).
    rr(d, [W - 40, y + cw / 2 - 20, W - 12, y + cw / 2 + 20], 20, fill=CARD)
    d.text((W - 26, y + cw / 2), ">", font=font(14, bold=True), fill=TURQ, anchor="mm")
    footer(d, W, H, "MOCK fix12 W1 — Dengarkan lagi: strip id 1003, kartu 180, gap 12, peek 64.")
    img.save(path)
    print("saved", path)


poster(os.path.join(here, "mock-fix12-poster.png"))
pipeline(os.path.join(here, "mock-fix12-pipeline.png"))
replay(os.path.join(here, "mock-fix12-replay.png"))
print("3 mock tersimpan di", here)
