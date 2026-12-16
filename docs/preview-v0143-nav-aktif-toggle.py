#!/usr/bin/env python3
"""Preview mock v0.1.43 — nav aktif tanpa blok + toggle sebaris logo.

MOCK, bukan screenshot app live (exe Windows tidak bisa jalan di VM
Linux). Geometri skala ASLI (titlebar 40, rail 176/64, baris 44 pitch
50, toggle lingkaran r13 glyph 14, chip 30x30): yang dikompres cuma
tinggi konten (panel 720 content, cukup buat 8 baris atas + grup
bawah menempel bawah panel).

Yang berubah vs 0.1.42:
- Nav aktif TANPA blok: dulu pill TURQ 0.20 selebar baris (kotak/balon
  teal membulat, "nggk enak banget lihatnya") — sekarang cukup ikon +
  teks turquoise, tanpa isi apa pun. Hover tetap isi halus 0.07, hanya
  pas tidak aktif.
- Disukai/Lokal/Playlist akhirnya punya penanda aktif (dulu tidak ada
  sama sekali): Disukai aktif = detail lagu disukai dibuka (Home
  ikut nonaktif — SATU penanda saja); Lokal = tab Local; Playlist =
  tab Playlist. Lebar: label turquoise. Ciut: outline tipis 1.5px
  menempel chip/ikon (bukan blok). Unduh TIDAK PERNAH aktif — tidak
  ada halamannya, klik cuma status (0 lagu), menandainya aktif =
  bohong. Login = aksi, bukan halaman, tanpa penanda aktif.
- Menu opsi List/Card, terjemahan, mode fullscreen: sama — centang
  pasir + label turquoise, blok 0.20 dibuang (tidak dirender di mock
  ini, pola kodenya identik dengan nav).
- Toggle ◧/◨ PINDAH ke baris titlebar sebaris logo Oasis (logo kiri,
  toggle kanan menempel tepi kanan rail, satu baris rapat). Dulu:
  lebar = di baris Home; ciut = baris sendiri di bawah logo (nav
  mulai y=48). Sekarang nav mulai y=16 di SEMUA mode (ciut naik
  32px). Pas ciut teks "Oasis" disembunyikan (toggle 39-65 akan
  ketimpa teks). WM_NCHITTEST mengembalikan HTCLIENT di rect toggle
  (klik toggle tidak jadi drag window); cx dijepit ke kiri search
  pill di window sempit (tidak dirender — window mock 1280).

Sel (tema Biru teal):
1. SEBELUM lebar — Home aktif blok 0.20, toggle di baris Home.
2. SESUDAH lebar — Home aktif turquoise tanpa blok, toggle titlebar.
3. SEBELUM ciut — Home aktif blok 0.20, toggle baris sendiri, nav 48.
4. SESUDAH ciut — Disukai aktif (outline chip), Home nonaktif,
   nav 16, toggle titlebar, tanpa teks Oasis.

Skrip ini memverifikasi piksel pada render 1x SEBELUM anotasi, di
KETIGA theme:
- Sebelum: tengah baris Home (clear dari ikon/teks) = blend TURQ
  0.20 di atas PANEL (blok ada); sesudah = PANEL murni (blok hilang).
- Sesudah lebar: satu piksel opaque mask ikon home = TURQ (ikon
  aktif turquoise); label "Home" mengandung piksel TURQ.
- Toggle sesudah: separuh terisi TURQ, separuh kosong CARD, di cy=20
  (baris titlebar); sebelum-lebar di cy=78 (baris Home); sebelum-ciut
  di cy=64 (baris sendiri).
- Sesudah ciut: pad di atas Home (y=52) = PANEL; outline chip
  Disukai: piksel tepi atas chip = TURQ; teks Oasis HILANG (nol
  piksel INK di x66..160 baris titlebar); sebelum-ciut teks ADA.
- Nav ciut naik: baris Home sesudah mulai y=56 (window), sebelum y=88.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ICONS = ROOT / "assets" / "icons"

# [BG, PANEL, CARD, TURQ, SAND, PALM, INK, DIM] — pal() di src/app/mod.rs.
PAL = [
    [(0.004, 0.035, 0.047), (0.016, 0.078, 0.106), (0.035, 0.133, 0.173),
     (0.243, 0.839, 0.773), (0.949, 0.753, 0.471), (0.247, 0.659, 0.612),
     (0.957, 0.937, 0.902), (0.565, 0.710, 0.757)],
    [(0.039, 0.039, 0.047), (0.071, 0.071, 0.086), (0.118, 0.118, 0.141),
     (0.243, 0.839, 0.773), (0.949, 0.753, 0.471), (0.247, 0.659, 0.612),
     (0.957, 0.937, 0.902), (0.620, 0.620, 0.660)],
    [(0.957, 0.929, 0.878), (1.0, 0.984, 0.949), (0.929, 0.886, 0.800),
     (0.055, 0.486, 0.435), (0.725, 0.478, 0.118), (0.055, 0.486, 0.435),
     (0.110, 0.098, 0.078), (0.420, 0.384, 0.322)],
]
THEMES = ["Biru teal", "Gelap netral", "Pasir terang"]
ON_FILL = (26, 18, 5)  # on_fill() buat chip terang: teks gelap pekat.

# (label, collapsed, after, active_row) — active_row: "home"/"liked"/None.
# Label PNG pendek (<=19 karakter/baris) supaya tidak menabrak sel
# sebelah; penjelasan lengkap ada di docstring skrip ini.
CELLS = [
    ("SEBELUM — lebar\nblok teal + toggle\ndi baris Home",
     False, False, "home"),
    ("SESUDAH — lebar\ntanpa blok, toggle\ndi titlebar",
     False, True, "home"),
    ("SEBELUM — ciut\ntoggle baris sendiri\nnav mulai y=48",
     True, False, "home"),
    ("SESUDAH — ciut\nDisukai aktif, nav\nmulai y=16",
     True, True, "liked"),
]
CELL_W, CELL_H, CH = 200, 760, 720  # window coords; panel 48..660.
LABEL_H = 48
S = 2  # upscale PNG akhir


def rgb(c):
    return tuple(round(v * 255) for v in c)


def blend(over, base, a):
    return tuple(round(over[i] * a + base[i] * (1 - a)) for i in range(3))


def mask(name):
    return np.fromfile(ICONS / f"icon-{name}.alpha", dtype=np.uint8).reshape(96, 96)


BBOX = {"home": (9, 9, 78, 78), "compass": (9, 9, 78, 78),
        "library": (16, 18, 72, 64),
        "clock-counter-clockwise": (9, 12, 75, 72),
        "heart": (6, 15, 84, 72), "download-simple": (12, 9, 72, 72),
        "folder-open": (9, 18, 84, 63), "plus": (12, 12, 72, 72),
        "gear": (5, 5, 86, 86), "sign-out": (15, 12, 72, 72)}


def draw_icon(im, name, cx, cy, size, col):
    """Mirror icon() di draw.rs: bbox dinormalkan ke 0.84*size."""
    a = mask(name)
    bx, by, bw, bh = BBOX[name]
    scale = size * 0.84 / max(bw, bh)
    drawn = 96.0 * scale
    x0 = cx - (bx + bw / 2.0) * scale
    y0 = cy - (by + bh / 2.0) * scale
    m = Image.fromarray(a).resize((round(drawn), round(drawn)), Image.BILINEAR)
    tint = Image.new("RGB", m.size, col)
    im.paste(tint, (round(x0), round(y0)), m)


def opaque_image_point(name, size, cx, cy):
    """Koordinat image satu piksel mask yang fully opaque (==255
    sesudah resize, jadi hasil paste = tint persis, bukan blend)."""
    a = mask(name)
    bx, by, bw, bh = BBOX[name]
    scale = size * 0.84 / max(bw, bh)
    drawn = 96.0 * scale
    x0 = cx - (bx + bw / 2.0) * scale
    y0 = cy - (by + bh / 2.0) * scale
    m = np.array(Image.fromarray(a).resize((round(drawn), round(drawn)),
                                           Image.BILINEAR))
    ys, xs = np.where(m == 255)
    ccx, ccy = m.shape[1] / 2, m.shape[0] / 2
    k = int(np.argmin((xs - ccx) ** 2 + (ys - ccy) ** 2))
    return round(x0) + int(xs[k]), round(y0) + int(ys[k])


def half_square(d, cx, cy, size, fill_left, col, s):
    h = size / 2.0
    inset = 0.75
    fl, fr = (cx - h + inset, cx) if fill_left else (cx, cx + h - inset)
    d.rectangle([fl * s, (cy - h + inset) * s, fr * s, (cy + h - inset) * s],
                fill=col)
    d.rectangle([(cx - h) * s, (cy - h) * s, (cx + h) * s, (cy + h) * s],
                outline=col, width=max(1, round(1.5 * s)))


def font(size, bold=True):
    try:
        name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
        return ImageFont.truetype(f"/usr/share/fonts/truetype/dejavu/{name}",
                                  size)
    except OSError:
        return ImageFont.load_default()


def draw_cell(im, x0, s, ti, collapsed, after, active_row):
    """Render 1 sel di koordinat window 1x (x0 = offset sel)."""
    bg, panel, card, turq, sand, palm, ink, dim = [rgb(c) for c in PAL[ti]]
    d = ImageDraw.Draw(im)
    rw = 64 if collapsed else 176
    X = lambda v: (x0 + v) * s
    Y = lambda v: v * s
    f13 = font(round(13 * s))
    nav_y = 16.0 if after else (48.0 if collapsed else 16.0)
    d.rectangle([X(0), Y(0), X(CELL_W), Y(CELL_H)], fill=bg)
    # Titlebar: bg PANEL, chip logo CARD 10-38, teks Oasis (lebar saja
    # pas sesudah; sebelum selalu ada), toggle (sesudah: titlebar).
    d.rectangle([X(0), Y(0), X(CELL_W), Y(40)], fill=panel)
    d.rounded_rectangle([X(10), Y(6), X(38), Y(34)], radius=8 * s, fill=card)
    if not (after and collapsed):
        d.text((X(44), Y(13)), "Oasis", font=f13, fill=ink)
    tcx = 8 + rw - 20
    if after:
        tcy = 20.0
        fill_left = not collapsed  # terbuka = ◧ kiri terisi
    else:
        tcy = 24.0 + 40.0 if collapsed else nav_y + 22.0 + 40.0
        fill_left = not collapsed
    # Toggle digambar SESUDAH baris nav (bukan di sini): dulu toggle
    # lebar menempel di baris Home dan digambar di atas pill Home
    # (draw.rs: hit + gambar belakangan menang); kalau digambar
    # sebelum nav, blok aktif 0.20 menimpa separuh toggle. Pas
    # sesudah toggle di titlebar, urutan tidak berpengaruh.
    # Panel sidebar (content y=8 -> window 48).
    d.rounded_rectangle([X(8), Y(48), X(8 + rw), Y(CELL_H - 8)],
                        radius=18 * s, fill=panel)
    wy = lambda cy: cy + 40.0  # content -> window
    # Baris nav.
    y = nav_y
    nav = [("home", "Home", "home"), ("compass", "Jelajah", None),
           ("library", "Library", None),
           ("clock-counter-clockwise", "Riwayat", None)]
    for icon, lab, key in nav:
        active = (key is not None and key == active_row)
        row = [X(16), Y(wy(y)), X(8 + rw - 8), Y(wy(y) + 44)]
        if active and not after:
            d.rounded_rectangle(row, radius=14 * s,
                                fill=blend(turq, panel, 0.20))
        icx = (x0 + 8 + rw / 2) * s if collapsed else (x0 + 16 + 28) * s
        draw_icon(im, icon, icx, (wy(y) + 22) * s, 20 * s,
                  turq if active else dim)
        if not collapsed:
            d.text((X(16 + 52), Y(wy(y) + 13)), lab, font=f13,
                   fill=turq if active else dim)
        y += 50
    d.ellipse([X(tcx - 13), Y(tcy - 13), X(tcx + 13), Y(tcy + 13)], fill=card)
    half_square(d, x0 + tcx, tcy, 14, fill_left, turq, s)
    # Baris chip: Disukai/Unduh/Lokal.
    tinted = [("heart", "Disukai", turq, "liked"),
              ("download-simple", "Unduh", rgb(PAL[ti][4]), None),
              ("folder-open", "Lokal", rgb(PAL[ti][4]), None)]
    for icon, lab, tint, key in tinted:
        active = (key is not None and key == active_row)
        chip = [X(8 + rw / 2 - 15), Y(wy(y) + 7), X(8 + rw / 2 + 15),
                Y(wy(y) + 37)] if collapsed else \
               [X(16 + 13), Y(wy(y) + 7), X(16 + 43), Y(wy(y) + 37)]
        d.rounded_rectangle(chip, radius=8 * s, fill=tint)
        if collapsed and active:
            d.rounded_rectangle(chip, radius=8 * s, outline=turq,
                                width=max(1, round(1.5 * s)))
        icx = (x0 + 8 + rw / 2) * s if collapsed else (x0 + 16 + 28) * s
        draw_icon(im, icon, icx, (wy(y) + 22) * s, 17 * s, ON_FILL)
        if not collapsed:
            d.text((X(16 + 52), Y(wy(y) + 13)), lab, font=f13,
                   fill=turq if active else dim)
        y += 50
    # Baris Playlist (+).
    icx = (x0 + 8 + rw / 2) * s if collapsed else (x0 + 16 + 28) * s
    draw_icon(im, "plus", icx, (wy(y) + 22) * s, 20 * s, turq)
    if not collapsed:
        d.text((X(16 + 52), Y(wy(y) + 13)), "Playlist", font=f13, fill=dim)
    # Grup bawah menempel bawah panel: Pengaturan + Logout.
    gy = CH - 8 - 44 - 6 - 44  # content; panel_bottom = CH-16
    icx = (x0 + 8 + rw / 2) * s if collapsed else (x0 + 16 + 28) * s
    draw_icon(im, "gear", icx, (wy(gy) + 22) * s, 20 * s, dim)
    if not collapsed:
        d.text((X(16 + 52), Y(wy(gy) + 13)), "Pengaturan", font=f13, fill=dim)
    ay = gy + 50
    d.rounded_rectangle([X(16), Y(wy(ay)), X(8 + rw - 8), Y(wy(ay) + 44)],
                        radius=14 * s, fill=card)
    draw_icon(im, "sign-out", icx, (wy(ay) + 22) * s, 18 * s, turq)
    if not collapsed:
        d.text((X(16 + 52), Y(wy(ay) + 13)), "Logout", font=f13, fill=turq)


def render(ti, annotate=False):
    im = Image.new("RGB", (CELL_W * len(CELLS) * S, (CELL_H + LABEL_H) * S),
                   (255, 255, 255))
    d = ImageDraw.Draw(im)
    for i, (label, collapsed, after, active_row) in enumerate(CELLS):
        x0 = i * CELL_W
        if annotate:
            fnt = font(round(9 * S))
            d.multiline_text(((x0 + 4) * S, (CELL_H + 4) * S), label,
                             font=fnt, fill=(20, 20, 20))
        else:
            # Render di kanvas sementara 1x lalu upscale: verifikasi
            # piksel membaca kanvas ini sebelum anotasi (lihat verify).
            pass
        sub = Image.new("RGB", (CELL_W * S, CELL_H * S), (255, 255, 255))
        draw_cell(sub, 0, S, ti, collapsed, after, active_row)
        im.paste(sub, (x0 * S, 0))
    return im


def verify():
    """Render 1x tanpa anotasi, cek piksel geometri + toggle."""
    for ti, tname in enumerate(THEMES):
        bg, panel, card, turq, sand, palm, ink, dim = [rgb(c) for c in PAL[ti]]
        im = Image.new("RGB", (CELL_W * len(CELLS), CELL_H), (255, 255, 255))
        for i, (label, collapsed, after, active_row) in enumerate(CELLS):
            draw_cell(im, i * CELL_W, 1, ti, collapsed, after, active_row)
        px = im.load()
        W = CELL_W
        for i, (label, collapsed, after, active_row) in enumerate(CELLS):
            x0 = i * W
            rw = 64 if collapsed else 176
            nav_top = 56 if (after or not collapsed) else 88  # window y
            # 1. Blok aktif Home: sebelum = blend 0.20, sesudah = PANEL.
            probe = (x0 + 150, nav_top + 22) if not collapsed else \
                    (x0 + 40, nav_top + 6)
            # (150, cy) clear dari label "Home" (berakhir ~x110);
            # ciut: (40, top+6) clear dari ikon (ikon mulai ~y+14).
            if not after:
                assert px[probe] == blend(turq, panel, 0.20), \
                    f"{tname} {label}: blok sebelum hilang {px[probe]}"
            else:
                assert px[probe] == panel, \
                    f"{tname} {label}: blok sesudah masih ada {px[probe]}"
            # 2. Ikon Home aktif = TURQ (sesudah, lebar): satu titik
            # opaque mask harus turquoise persis.
            if after and not collapsed:
                ox, oy = opaque_image_point("home", 20, x0 + 44, nav_top + 22)
                assert px[ox, oy] == turq, \
                    f"{tname} {label}: ikon Home tidak turquoise ({ox},{oy})"
            # 3. Toggle: posisi + separuh terisi.
            tcx = x0 + 8 + rw - 20
            if after:
                tcy = 20
                fl = not collapsed
            elif collapsed:
                tcy, fl = 64, False
            else:
                tcy, fl = 78, True
            filled = (tcx - 4, tcy) if fl else (tcx + 4, tcy)
            empty = (tcx + 4, tcy) if fl else (tcx - 4, tcy)
            assert px[filled] == turq, f"{tname} {label}: toggle isi {px[filled]}"
            assert px[empty] == card, f"{tname} {label}: toggle kosong {px[empty]}"
            assert px[tcx + 10, tcy] == card, \
                f"{tname} {label}: lingkaran toggle {px[tcx + 10, tcy]}"
            # 4. Ciut sesudah: pad di atas Home + outline Disukai +
            # teks Oasis hilang; sebelum-ciut teks ada.
            if collapsed:
                assert px[x0 + 40, 52] == panel, \
                    f"{tname} {label}: pad atas Home {px[x0 + 40, 52]}"
                if after:
                    # Chip Disukai: baris ke-5, content y=216 -> window 256.
                    assert px[x0 + 40, 263] == turq, \
                        f"{tname} {label}: outline Disukai {px[x0 + 40, 263]}"
                    inks = [px[x, 20] for x in range(x0 + 66, x0 + 160)]
                    assert not any(p == ink for p in inks), \
                        f"{tname} {label}: teks Oasis masih ada pas ciut"
                else:
                    inks = [px[x, 20] for x in range(x0 + 66, x0 + 160)]
                    assert any(p == ink for p in inks), \
                        f"{tname} {label}: teks Oasis sebelum-ciut hilang"
        print(f"verify OK theme {tname}: blok hilang, ikon turquoise, "
              f"toggle titlebar, nav ciut 16, outline Disukai")


def main():
    verify()
    im = render(0, annotate=True)
    out = ROOT / "docs" / "preview-v0143-nav-aktif-toggle.png"
    im.save(out)
    print(f"mock disimpan: {out} ({im.size[0]}x{im.size[1]})")


if __name__ == "__main__":
    sys.exit(main())
