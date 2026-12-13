#!/usr/bin/env python3
"""Preview mock v0.1.44 APK — toggle List/Card di HOME + audit ikon play card.

MOCK skematik, bukan screenshot device (APK tidak bisa jalan di VM Linux).
Geometri skala ASLI (konten tablet lebar, kartu grid detailCols, baris
detail bernomor 52dp cover + nomor 38dp, dropdown v31 border TURQ 1dp).

Yang baru vs 0.1.43:
1. Home BELUM punya toggle (detail playlist/album sudah punya sejak
   v26 via detail_view). v0.1.44 tambah dropdown List/Card di baris
   sapaan Home (pref "home_view", default Card = tampilan lama),
   dropdown v31 yang sama (OasisDialog, auto-hide klik luar/Back).
2. List = baris bernomor (addDetailRows, pola detail): nomor + cover
   52 + judul/artis + durasi + menu titik-tiga, klik baris = play.
   Berlaku quick picks + lagu tiap seksi Home.
3. Card = grid multi-baris kartu kotak 1:1 (addTrackGrid, kolom ikut
   lebar konten, gap 12; playlist/artis addBrowseGrid), klik card =
   play. Seksi Home TIDAK LAGI revealRow horizontal satu baris
   (bawahnya kosong = keluhan v26 di halaman detail).
4. Audit ikon play di card: NOL tersisa. Parameter showPlay di
   squareCard sudah mati (songCard kirim true tapi tidak pernah
   digambar) -> dihapus total + 3 call site; satu-satunya ic_play
   tinggal player bar/notifikasi (transport) + pill "Putar".
5. TIDAK berubah: hero, chips mood, speed dial (strip horizontal
   tetap), toggle sidebar v0.1.43, nav tanpa blok, Garis solid,
   repeat-one "1" tanpa lingkaran, Home rapat, Logout pintu-panah.

Verifikasi piksel skrip ini (render SEBELUM anotasi):
- LIST: border dropdown TURQ, baris quick picks bg PANEL, cover
  baris terisi, nomor baris di kolom 38dp = area PANEL (tanpa ikon
  play di cover).
- CARD: border dropdown TURQ, cover kartu grid terisi, fade bawah
  kartu gelap pekat, judul kartu putih di atas fade, gap antar
  kartu = BG (12dp).
"""
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

OUT = Path(__file__).resolve().parent / "preview-v44-home-list-card-mock.png"

BG = (1, 9, 12); PANEL = (4, 20, 27); CARD = (9, 34, 44)
TURQ = (62, 214, 197); SAND = (242, 192, 120)
TEXT = (232, 244, 242); MUTED = (143, 179, 184)
WHITE = (255, 255, 255)
DARK = (20, 24, 28)
COVER1 = (16, 90, 96); COVER2 = (52, 110, 88); COVER3 = (90, 70, 60)
COVER4 = (40, 80, 120); COVER5 = (100, 60, 90); COVER6 = (70, 100, 50)

S = 2  # 1dp = 2px
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
FONTB = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"


def font(px, bold=False):
    try:
        return ImageFont.truetype(FONTB if bold else FONT, px)
    except OSError:
        return ImageFont.load_default()


def rr(d, box, r, fill=None, outline=None, width=1):
    d.rounded_rectangle(box, radius=r, fill=fill, outline=outline, width=width)


def dropdown(d, x, y, label):
    w, h = 92 * S, 36 * S
    rr(d, [x, y, x + w, y + h], 12 * S, fill=CARD, outline=TURQ, width=2)
    d.text((x + 14 * S, y + 8 * S), label, font=font(14 * S, True), fill=TEXT)
    d.text((x + 66 * S, y + 8 * S), "v", font=font(14 * S, True), fill=TURQ)
    return (x, y, w, h)


def chips_row(d, x, y, w):
    cx = x
    for label in ["Santai", "Fokus", "Semangat!", "Gaming"]:
        tw = (len(label) * 8 + 28) * S
        rr(d, [cx, y, cx + tw, y + 30 * S], 15 * S, fill=PANEL)
        d.text((cx + 12 * S, y + 6 * S), label, font=font(13 * S), fill=TURQ)
        cx += tw + 8 * S
    d.text((cx + 4 * S, y + 6 * S), "", font=font(13 * S), fill=MUTED)


def hero_bar(d, x, y, w):
    h = 96 * S
    rr(d, [x, y, x + w, y + h], 20 * S, fill=(10, 48, 52))
    rr(d, [x + w - 96 * S, y, x + w, y + h], 20 * S, fill=COVER1)
    d.text((x + 18 * S, y + 16 * S), "Judul hero", font=font(18 * S, True), fill=TEXT)
    d.text((x + 18 * S, y + 42 * S), "Artis hero", font=font(13 * S), fill=MUTED)
    rr(d, [x + 18 * S, y + 64 * S, x + 96 * S, y + 64 * S + 26 * S],
       13 * S, fill=SAND)
    d.text((x + 32 * S, y + 69 * S), "Putar", font=font(13 * S, True), fill=(26, 18, 6))


def list_row(d, x, y, w, num, cover):
    h = 68 * S
    rr(d, [x, y, x + w, y + h], 16 * S, fill=PANEL)
    d.text((x + 12 * S, y + 22 * S), str(num), font=font(15 * S, True), fill=MUTED)
    rr(d, [x + 38 * S, y + 8 * S, x + 38 * S + 52 * S, y + 8 * S + 52 * S],
       10 * S, fill=cover)
    d.text((x + 100 * S, y + 12 * S), "Judul lagu %d" % num,
           font=font(14 * S, True), fill=TEXT)
    d.text((x + 100 * S, y + 36 * S), "Artis lagu", font=font(12 * S), fill=MUTED)
    d.text((x + w - 78 * S, y + 22 * S), "3:24", font=font(13 * S), fill=MUTED)
    d.text((x + w - 30 * S, y + 20 * S), "...", font=font(15 * S, True), fill=MUTED)
    return h


def grid_card(d, x, y, size, cover, title):
    rr(d, [x, y, x + size, y + size], 16 * S, fill=cover)
    # fade bawah gelap pekat + judul/artis putih (scrim 0,92)
    d.rectangle([x, y + size - 52 * S, x + size, y + size], fill=(1, 9, 12))
    d.text((x + 10 * S, y + size - 46 * S), title, font=font(13 * S, True), fill=WHITE)
    d.text((x + 10 * S, y + size - 26 * S), "Artis", font=font(11 * S),
           fill=(204, 255, 255))
    return size


def panel_list(d, x, y, w):
    d.text((x, y), "A.  LIST  (home_view = list)", font=font(17 * S, True), fill=TURQ)
    y += 30 * S
    d.text((x, y), "Selamat sore", font=font(24 * S, True), fill=TEXT)
    dd = dropdown(d, x + w - 92 * S, y, "List")
    y += 40 * S
    d.text((x, y), "Rekomendasi umum  ·  mode tamu", font=font(13 * S), fill=MUTED)
    y += 26 * S
    chips_row(d, x, y, w)
    y += 44 * S
    hero_bar(d, x, y, w)
    y += 96 * S + 18 * S
    d.text((x, y), "Quick picks", font=font(18 * S, True), fill=TEXT)
    d.text((x + w - 90 * S, y + 4 * S), "Putar semua", font=font(13 * S, True), fill=TURQ)
    y += 30 * S
    covers = [COVER1, COVER2, COVER3]
    for i, c in enumerate(covers):
        list_row(d, x, y, w, i + 1, c)
        y += 68 * S + 8 * S
    d.text((x, y), "Mix harian", font=font(18 * S, True), fill=TEXT)
    y += 30 * S
    for i, c in enumerate([COVER4, COVER5]):
        list_row(d, x, y, w, i + 1, c)
        y += 68 * S + 8 * S
    return dd


def panel_card(d, x, y, w):
    d.text((x, y), "B.  CARD  (default)", font=font(17 * S, True), fill=TURQ)
    y += 30 * S
    d.text((x, y), "Selamat sore", font=font(24 * S, True), fill=TEXT)
    dd = dropdown(d, x + w - 92 * S, y, "Card")
    y += 40 * S
    d.text((x, y), "Rekomendasi umum  ·  mode tamu", font=font(13 * S), fill=MUTED)
    y += 26 * S
    chips_row(d, x, y, w)
    y += 44 * S
    hero_bar(d, x, y, w)
    y += 96 * S + 18 * S
    d.text((x, y), "Quick picks", font=font(18 * S, True), fill=TEXT)
    d.text((x + w - 90 * S, y + 4 * S), "Putar semua", font=font(13 * S, True), fill=TURQ)
    y += 30 * S
    size = (w - 2 * 12 * S) // 3
    covers = [COVER1, COVER2, COVER3, COVER4, COVER5, COVER6]
    for r in range(2):
        for c in range(3):
            i = r * 3 + c
            grid_card(d, x + c * (size + 12 * S), y, size, covers[i],
                      "Lagu %d" % (i + 1))
        y += size + 12 * S
    d.text((x, y), "Mix harian", font=font(18 * S, True), fill=TEXT)
    y += 30 * S
    for c in range(3):
        grid_card(d, x + c * (size + 12 * S), y, size,
                  covers[c + 3], "Mix %d" % (c + 1))
    return dd


def main():
    W, H = 1480, 1520
    img = Image.new("RGB", (W, H), DARK)
    d = ImageDraw.Draw(img)
    pw = 700
    px0, px1 = 20, 760
    py = 16
    dd_list = panel_list(d, px0, py, pw)
    dd_card = panel_card(d, px1, py, pw)

    # --- verifikasi piksel SEBELUM anotasi ---
    checks = []
    def check(name, xy, want):
        got = img.getpixel(xy)
        ok = got == want
        checks.append((name, ok, got, want))
        print(("PASS " if ok else "FAIL "), name, "got", got, "want", want)

    # LIST: border dropdown TURQ (tepi atas tombol)
    check("list dropdown border TURQ",
          (dd_list[0] + 46 * S, dd_list[1]), TURQ)
    # LIST: baris quick picks bg PANEL (antara nomor dan cover)
    check("list row bg PANEL",
          (px0 + 34 * S, py + 30 * S + 40 * S + 26 * S + 44 * S + 96 * S + 18 * S + 30 * S + 34 * S),
          PANEL)
    # LIST: cover baris pertama terisi (tanpa ikon play di atasnya)
    check("list row cover terisi",
          (px0 + 38 * S + 26 * S, py + 30 * S + 40 * S + 26 * S + 44 * S + 96 * S + 18 * S + 30 * S + 34 * S),
          COVER1)
    # CARD: border dropdown TURQ
    check("card dropdown border TURQ",
          (dd_card[0] + 46 * S, dd_card[1]), TURQ)
    # CARD: cover kartu grid pertama terisi
    gy = py + 30 * S + 40 * S + 26 * S + 44 * S + 96 * S + 18 * S + 30 * S
    size = (pw - 2 * 12 * S) // 3
    check("card grid cover terisi",
          (px1 + size // 2, gy + size // 3), COVER1)
    # CARD: fade bawah kartu gelap pekat
    check("card grid fade bawah gelap",
          (px1 + size // 2, gy + size - 6 * S), (1, 9, 12))
    # CARD: gap antar kartu = BG (12dp)
    check("card grid gap BG",
          (px1 + size + 6 * S, gy + size // 2), DARK)

    # --- anotasi ---
    ay = H - 232
    d.text((20, ay), "Anotasi: dropdown List/Card di baris sapaan (kanan atas tiap panel),",
           font=font(15 * S, True), fill=SAND)
    d.text((20, ay + 26 * S), "pilihan persisten home_view. List = baris bernomor, klik baris = play.",
           font=font(15 * S), fill=TEXT)
    d.text((20, ay + 52 * S), "Card = grid multi-baris kartu kotak 1:1, klik card = play, TANPA ikon play di card.",
           font=font(15 * S), fill=TEXT)
    d.text((20, ay + 78 * S), "Seksi Home tidak lagi slide horizontal satu baris. Hero / chips / speed dial tidak berubah.",
           font=font(15 * S), fill=TEXT)
    img.save(OUT)
    print("saved", OUT)
    bad = [c for c in checks if not c[1]]
    if bad:
        print("GAGAL:", len(bad), "cek")
        sys.exit(1)
    print("semua cek piksel PASS:", len(checks))


if __name__ == "__main__":
    main()
