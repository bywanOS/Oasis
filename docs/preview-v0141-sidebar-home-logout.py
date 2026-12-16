#!/usr/bin/env python3
"""Preview mock v0.1.41 — Home rapat ke atas + ikon Logout sign-out.

MOCK, bukan screenshot app live (exe Windows tidak bisa jalan di VM
Linux). Geometri skala ASLI (rail 176/64px, baris 44 pitch 50,
toggle lingkaran r13 glyph 14, pill auth 44): yang dikompres cuma
jumlah baris tengah (Disukai/Unduh/Lokal/Playlist diganti "…",
posisinya ikut geser naik 32px karena semua baris atas naik;
grup bawah menempel bawah panel, tidak berubah).

Yang berubah vs 0.1.40:
- Lebar: baris nav mulai y=16 (dulu 48) — pad 8 di dalam panel,
  sama kayak inset horizontal baris (RP-111). Ruang kosong di
  atas Home 40 -> 8. Toggle half-square menempel di baris Home
  (cy=38, tengah baris), digambar di atas pill Home.
- Ciut: tetap y=48 + toggle baris sendiri di atas (ikon Home di
  tengah bertabrakan dengan lingkaran toggle kalau ditempel).
- Logout/Login: headset DIBUANG. Logout = Phosphor sign-out
  (pintu kiri + panah keluar), Login = Phosphor sign-in (panah
  masuk + pintu kanan). Mask digambar dari file .alpha ASLI
  (assets/icons/icon-sign-out.alpha / icon-sign-in.alpha),
  bukan gambar ulang — bentuknya persis yang masuk exe.
- Headset tetap ada di registry ikon buat audio/musik, tapi
  tidak dipakai permukaan auth mana pun (grep draw.rs = 0).

Skrip ini memverifikasi piksel pada render 1x SEBELUM anotasi:
- Sebelum/lebar: y=20 di tengah baris = PANEL (kosong), pill Home
  mulai y=48.
- Sesudah/lebar: y=12 = PANEL (pad 8), pill Home mulai y=16;
  toggle: (tcx-4,38) TURQ (separuh kiri terisi), (tcx+4,38) CARD
  (separuh kanan kosong), (tcx+10,38) CARD (lingkaran).
- Sesudah/ciut: pill Home mulai y=48, toggle cy=24.
- Glyph auth: mask sign-out bbox (15,12,72,72) / sign-in
  (6,12,72,72); render glyph 40px: palang pintu kiri + ujung
  panah kanan ada, sudut kanan-atas kosong (headphones justru
  penuh di sana — busur atas).
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ICONS = ROOT / "assets" / "icons"

THEMES = [
    ("Biru teal", (0.004, 0.035, 0.047), (0.016, 0.078, 0.106),
     (0.035, 0.133, 0.173), (0.243, 0.839, 0.773)),
    ("Gelap netral", (0.039, 0.039, 0.047), (0.071, 0.071, 0.086),
     (0.118, 0.118, 0.141), (0.243, 0.839, 0.773)),
    ("Pasir terang", (0.957, 0.929, 0.878), (1.0, 0.984, 0.949),
     (0.929, 0.886, 0.800), (0.055, 0.486, 0.435)),
]
# (label baris, collapsed, nav_y, auth_lama_headset, toggle_di_atas)
ROWS = [
    ("SEBELUM 0.1.40 — lebar", False, 48.0, True, True),
    ("SESUDAH 0.1.41 — lebar (Home naik 32px: 48 → 16)", False, 16.0, False, False),
    ("SESUDAH 0.1.41 — ciut (toggle tetap di atas)", True, 48.0, False, True),
]
CELL_W, CELL_H = 200, 560  # 560: 8 baris atas (berakhir y=448 pas
# nav_y=48) + grup bawah menempel bawah panel tanpa tumpang-tindih.
LABEL_H = 26
S = 2  # upscale PNG akhir


def rgb(c):
    return tuple(round(v * 255) for v in c)


def blend(over, base, a):
    return tuple(round(over[i] * a + base[i] * (1 - a)) for i in range(3))


def mask(name):
    return np.fromfile(ICONS / f"icon-{name}.alpha", dtype=np.uint8).reshape(96, 96)


BBOX = {"sign-out": (15, 12, 72, 72), "sign-in": (6, 12, 72, 72),
        "headphones": (9, 9, 79, 70), "home": (9, 9, 78, 78),
        "compass": (9, 9, 78, 78), "library": (16, 18, 72, 64),
        "clock-counter-clockwise": (9, 12, 75, 72),
        "heart": (6, 15, 84, 72), "download-simple": (12, 9, 72, 72),
        "folder-open": (9, 18, 84, 63), "plus": (12, 12, 72, 72),
        "gear": (5, 5, 86, 86)}


def draw_icon(d_img, name, cx, cy, size, col):
    """Mirror icon() di draw.rs: bbox dinormalkan ke 0.84*size."""
    a = mask(name)
    bx, by, bw, bh = BBOX[name]
    scale = size * 0.84 / max(bw, bh)
    drawn = 96.0 * scale
    x0 = cx - (bx + bw / 2.0) * scale
    y0 = cy - (by + bh / 2.0) * scale
    # raster mask 96 -> kotak drawn, tint col
    m = Image.fromarray(a).resize((round(drawn), round(drawn)), Image.BILINEAR)
    tint = Image.new("RGB", m.size, col)
    d_img.paste(tint, (round(x0), round(y0)), m)
    return (round(x0), round(y0), round(drawn))


def half_square(d, cx, cy, size, fill_left, col, s):
    h = size / 2.0
    inset = 0.75
    fl, fr = (cx - h + inset, cx) if fill_left else (cx, cx + h - inset)
    d.rectangle([fl * s, (cy - h + inset) * s, fr * s, (cy + h - inset) * s],
                fill=col)
    d.rectangle([(cx - h) * s, (cy - h) * s, (cx + h) * s, (cy + h) * s],
                outline=col, width=max(1, round(1.5 * s)))


def draw_cell(im, x0, y0, s, theme, collapsed, nav_y, old_headset, toggle_top,
              annotate):
    _name, bg, panel, card, turq = theme
    d = ImageDraw.Draw(im)
    rw = 64 if collapsed else 176
    X = lambda v: (x0 + v) * s
    Y = lambda v: (y0 + v) * s
    try:
        fl = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
                                round(12 * s))
        dim_c = (150, 165, 160) if "Pasir" not in _name else (90, 100, 95)
    except OSError:
        fl = ImageFont.load_default()
        dim_c = (150, 165, 160)
    d.rectangle([X(0), Y(0), X(CELL_W), Y(CELL_H)], fill=rgb(bg))
    # Panel sidebar (rect 8,8 .. 8+rw, CELL_H-8) — seperti draw.rs.
    d.rounded_rectangle([X(8), Y(8), X(8 + rw), Y(CELL_H - 8)],
                        radius=18 * s, fill=rgb(panel))
    # Baris nav: Home aktif + Jelajah/Library/Riwayat (ikon + label asli).
    y = nav_y
    nav = [("home", "Home", True), ("compass", "Jelajah", False),
           ("library", "Library", False),
           ("clock-counter-clockwise", "Riwayat", False)]
    for icon, lab, active in nav:
        if active:
            d.rounded_rectangle([X(16), Y(y), X(8 + rw - 8), Y(y + 44)],
                                radius=14 * s,
                                fill=blend(rgb(turq), rgb(panel), 0.20))
        icx = (x0 + 8 + rw / 2) * s if collapsed else (x0 + 16 + 28) * s
        draw_icon(im, icon, icx, (y0 + y + 22) * s, 20 * s,
                  rgb(turq) if active else dim_c)
        if not collapsed:
            d.text((X(16 + 52), Y(y + 13)), lab, font=fl,
                   fill=rgb(turq) if active else dim_c)
        y += 50
    # Baris tinted: Disukai/Unduh/Lokal (kotak warna + ikon + label).
    tinted = [("heart", "Disukai", (0.243, 0.839, 0.773)),
              ("download-simple", "Unduh", (0.949, 0.753, 0.471)),
              ("folder-open", "Lokal", (0.949, 0.753, 0.471))]
    for icon, lab, tint in tinted:
        sq = [X(16 + 13), Y(y + 7), X(16 + 43), Y(y + 37)] if not collapsed else \
             [X(8 + rw / 2 - 15), Y(y + 7), X(8 + rw / 2 + 15), Y(y + 37)]
        d.rounded_rectangle(sq, radius=8 * s, fill=rgb(tint))
        icx = (x0 + 8 + rw / 2) * s if collapsed else (x0 + 16 + 28) * s
        draw_icon(im, icon, icx, (y0 + y + 22) * s, 17 * s, (16, 18, 20))
        if not collapsed:
            d.text((X(16 + 52), Y(y + 13)), lab, font=fl, fill=dim_c)
        y += 50
    # Baris Playlist (+).
    icx = (x0 + 8 + rw / 2) * s if collapsed else (x0 + 16 + 28) * s
    draw_icon(im, "plus", icx, (y0 + y + 22) * s, 20 * s, rgb(turq))
    if not collapsed:
        d.text((X(16 + 52), Y(y + 13)), "Playlist", font=fl, fill=dim_c)
    # Toggle half-square: di atas (cy=24) atau di baris Home (cy=nav_y+22).
    tcx = 8 + rw - 20
    tcy = 24.0 if toggle_top else nav_y + 22.0
    d.ellipse([X(tcx - 13), Y(tcy - 13), X(tcx + 13), Y(tcy + 13)],
              fill=rgb(card))
    half_square(d, x0 + tcx, y0 + tcy, 14, True, rgb(turq), s)
    # Grup bawah menempel bawah panel: Pengaturan + Logout/Login.
    gy = CELL_H - 8 - 44 - 6 - 44
    d.rounded_rectangle([X(16), Y(gy), X(8 + rw - 8), Y(gy + 44)],
                        radius=14 * s, outline=rgb(card), width=max(1, round(s)))
    icx = (x0 + 8 + rw / 2) * s if collapsed else (x0 + 16 + 28) * s
    draw_icon(im, "gear", icx, (y0 + gy + 22) * s, 20 * s, dim_c)
    if not collapsed:
        d.text((X(16 + 52), Y(gy + 13)), "Pengaturan", font=fl, fill=dim_c)
    ay = gy + 50
    d.rounded_rectangle([X(16), Y(ay), X(8 + rw - 8), Y(ay + 44)],
                        radius=22 * s, fill=rgb(card))
    auth = "headphones" if old_headset else "sign-out"
    acx = (x0 + 8 + rw / 2) * s if collapsed else (x0 + 16 + 28) * s
    draw_icon(im, auth, acx, (y0 + ay + 22) * s, 18 * s, rgb(turq))
    if not collapsed:
        d.text((X(16 + 52), Y(ay + 13)), "Logout", font=fl, fill=rgb(turq))
    return (tcx, tcy)


def glyph_check():
    """Glyph auth dari mask asli: pintu+panah ada, busur headset tidak."""
    for name, (bx, by, bw, bh) in [("sign-out", BBOX["sign-out"]),
                                   ("sign-in", BBOX["sign-in"])]:
        a = mask(name)
        assert a.shape == (96, 96) and len(a.tobytes()) == 9216, name
        ys, xs = np.where(a > 40)
        assert (int(xs.min()), int(ys.min()), int(xs.max() - xs.min() + 1),
                int(ys.max() - ys.min() + 1)) == (bx, by, bw, bh), name
        # render 40px seperti icon(): palang pintu + ujung panah terisi,
        # sudut kanan-atas kosong (di headphones sudut itu busur penuh).
        scale = 40 * 0.84 / max(bw, bh)
        drawn = 96.0 * scale
        m = np.array(Image.fromarray(a).resize((round(drawn), round(drawn))))
        # titik tengah kiri (palang pintu sign-out / poros panah sign-in)
        assert m[int(drawn * 0.5), int(drawn * 0.19)] > 100, f"{name} palang"
        # ujung panah: sign-out di kanan, sign-in di tengah-kanan
        tip_x = int(drawn * 0.90) if name == "sign-out" else int(drawn * 0.55)
        assert m[int(drawn * 0.5), tip_x] > 100, f"{name} ujung panah"
        assert m[int(drawn * 0.08), int(drawn * 0.9)] < 40, f"{name} sudut kosong"
    # headphones pembanding: busur atas penuh di tengah-atas.
    a = mask("headphones")
    m = np.array(Image.fromarray(a).resize((40, 40)))
    assert m[5, 20] > 100, "headphones busur atas (pembanding salah)"
    print("glyph_check OK: sign-out/sign-in pintu+panah, headphones busur (lama)")


def verify():
    """Render 1x tanpa anotasi, cek piksel geometri + toggle."""
    for tname, bg, panel, card, turq in THEMES:
        for rlabel, collapsed, nav_y, old, toggle_top in ROWS:
            im = Image.new("RGB", (CELL_W, CELL_H), rgb(bg))
            tcx, tcy = draw_cell(im, 0, 0, 1, (tname, bg, panel, card, turq),
                                 collapsed, nav_y, old, toggle_top,
                                 annotate=False)
            px = im.load()
            cx = 8 + (64 if collapsed else 176) // 2
            pill = blend(rgb(turq), rgb(panel), 0.20)
            # pill Home mulai tepat di nav_y, 1px di atasnya = PANEL.
            assert px[cx, int(nav_y)] == pill, (tname, rlabel, "pill top")
            assert px[cx, int(nav_y) - 1] == rgb(panel), (tname, rlabel, "pad atas")
            # toggle: separuh kiri terisi TURQ, kanan kosong CARD.
            assert px[int(tcx - 4), int(tcy)] == rgb(turq), (tname, rlabel, "toggle isi")
            assert px[int(tcx + 4), int(tcy)] == rgb(card), (tname, rlabel, "toggle kosong")
            assert px[int(tcx + 10), int(tcy)] == rgb(card), (tname, rlabel, "lingkaran")
            # toggle di atas (sebelum/ciut) = cy 24, tidak menimpa Home;
            # toggle di baris Home (sesudah lebar) = cy nav_y+22.
            assert tcy == (24.0 if toggle_top else nav_y + 22.0), (tname, rlabel, "tcy")
            if not collapsed and nav_y == 16:
                assert px[cx, 12] == rgb(panel), (tname, rlabel, "pad 8 lebar")
            if toggle_top:
                assert px[cx, 40] == rgb(panel), (tname, rlabel, "kosong atas")
    print("verify OK: Home y=16 lebar / y=48 ciut+sebelum, toggle di baris Home (lebar)")


def main():
    glyph_check()
    verify()
    try:
        f = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 13 * S)
        fs = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 11 * S)
        fl = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 12 * S)
    except OSError:
        f = fs = fl = ImageFont.load_default()
    gap = 12
    W = 3 * CELL_W + 4 * gap
    H = 34 + 22 + 3 * (LABEL_H + CELL_H) + 4 * gap + 64
    im = Image.new("RGB", (W * S, H * S), (10, 10, 12))
    d = ImageDraw.Draw(im)
    d.text((gap * S, 8 * S),
           "Oasis 0.1.41 — Home rapat ke atas + Logout sign-out (MOCK, bukan live)",
           font=f, fill=(230, 245, 242))
    y = 34
    for ci, theme in enumerate(THEMES):
        d.text(((gap + ci * (CELL_W + gap)) * S, (y + 2) * S), theme[0],
               font=fs, fill=(160, 180, 175))
    y += 22
    for rlabel, collapsed, nav_y, old, toggle_top in ROWS:
        d.text((gap * S, y * S), rlabel, font=fs, fill=(200, 220, 215))
        y += LABEL_H
        for ci, theme in enumerate(THEMES):
            x = gap + ci * (CELL_W + gap)
            draw_cell(im, x, y, S, theme, collapsed, nav_y, old, toggle_top,
                      annotate=True)
        y += CELL_H + gap
    # Strip bawah: glyph auth asli 40px — baru vs lama (dicoret).
    d.text((gap * S, y * S), "Ikon auth (mask .alpha asli, 40px) — headset lama dicoret:",
           font=fs, fill=(200, 220, 215))
    strip = [("sign-out", "Logout (baru)", False),
             ("sign-in", "Login (baru)", False),
             ("headphones", "headset (lama, SALAH)", True)]
    for i, (name, lab, cross) in enumerate(strip):
        bx = gap + i * 150
        draw_icon(im, name, (bx + 20) * S, (y + 30) * S, 40 * S,
                  (62, 214, 197) if name != "headphones" else (255, 120, 90))
        d.text(((bx + 44) * S, (y + 22) * S), lab, font=fl, fill=(230, 245, 242))
        if cross:
            d.line([((bx + 2) * S, (y + 12) * S), ((bx + 38) * S, (y + 48) * S)],
                   fill=(255, 80, 60), width=3 * S)
    out = ROOT / "docs" / "preview-v0141-sidebar-home-logout.png"
    im.save(out)
    print(f"tulis {out} {im.size}")


if __name__ == "__main__":
    main()
