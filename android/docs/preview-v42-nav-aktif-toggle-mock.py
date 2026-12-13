#!/usr/bin/env python3
"""Preview mock v0.1.42 APK — penanda aktif nav tanpa blok + toggle ciut sebaris logo.

MOCK skematik, bukan screenshot device (APK tidak bisa jalan di VM Linux).
Geometri skala ASLI (sidebar lebar 236dp / ciut 76dp, baris nav 44dp pitch 50,
brand 44dp, bottom nav ikon 22 + label 11): yang dikompres cuma ruang kosong
tengah sidebar (daftar playlist dipangkas jadi 2 baris + Settings/Login
menempel bawah, seperti aslinya).

Yang berubah vs 0.1.41:
1. Penanda aktif nav: DULU rounded(CARD,16) selebar baris — di screenshot Mr Wan
   tampil sebagai kotak/balon besar teal. SEKARANG tanpa background: aktif =
   ikon + teks TURQ + tebal saja. Berlaku sidebar lebar/ciut + bottom nav
   sempit, semua theme (TURQ: teal gelap/gelap netral #3ED6C5, terang #0E7C6F).
2. Baris playlist sidebar dapat penanda aktif ringan yang sama: mode lebar
   nama TURQ+tebal (contoh: Lagu Disukai aktif), mode ciut garis tepi TURQ
   1dp di thumb 40dp.
3. Toggle mode ciut: DULU brand VERTIKAL (logo 40dp atas, toggle baris sendiri
   di bawahnya, makan tempat ~42dp). SEKARANG satu baris rapat: logo 32dp +
   toggle ringkas 24dp (ikon 18) = 56dp pas dengan lebar konten ciut
   (76-10-10). Mode lebar sudah sebaris (logo+Oasis+toggle 44dp), tak berubah.

Verifikasi piksel skrip ini (render SEBELUM anotasi):
- SEBELUM lebar: tengah pill Home = CARD; SESUDAH lebar: titik yang sama = BG,
  dan piksel garis atap ikon Home = TURQ.
- SEBELUM ciut: baris di bawah logo berisi toggle (piksel separuh kiri
  toggle = MUTED) + balon Home = CARD; SESUDAH ciut: baris brand berisi logo
  (piksel busur = TURQ) DAN toggle (separuh kiri = MUTED) pada y yang sama,
  baris di bawah brand = BG (tidak ada baris toggle lagi), balon Home hilang
  (tengah baris Home = BG, ikon Home = TURQ).
- Bottom nav SESUDAH: tengah item Home = PANEL (bukan CARD), ikon = TURQ.
"""
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent.parent  # workspace/music-player-bywan
OUT = Path(__file__).resolve().parent / "preview-v42-nav-aktif-toggle-mock.png"

BG = (1, 9, 12); PANEL = (4, 20, 27); CARD = (9, 34, 44)
TURQ = (62, 214, 197); SAND = (242, 192, 120)
TEXT = (232, 244, 242); MUTED = (143, 179, 184)
DARK = (20, 24, 28)  # latar kanvas luar panel

S = 2  # skala sidebar (1dp = 2px)
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
FONTB = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"


def font(px, bold=False):
    try:
        return ImageFont.truetype(FONTB if bold else FONT, px)
    except OSError:
        return ImageFont.load_default()


def rr(d, box, r, fill=None, outline=None, width=1):
    d.rounded_rectangle(box, radius=r, fill=fill, outline=outline, width=width)


def wave_logo(d, x, y, s, color=TURQ, dot=SAND):
    # logo gelombang Oasis skematik: 3 busur + titik pasir tengah
    for i, r in enumerate((s * 0.46, s * 0.34, s * 0.22)):
        d.arc([x + s / 2 - r, y + s * 0.62 - r, x + s / 2 + r, y + s * 0.62 + r],
              start=200, end=340, fill=color, width=max(2, s // 16))
    d.ellipse([x + s / 2 - s * 0.045, y + s * 0.60 - s * 0.045,
               x + s / 2 + s * 0.045, y + s * 0.60 + s * 0.045], fill=dot)


def icon_home(d, cx, cy, s, color):
    w = max(2, s // 8)
    pts = [(cx - s / 2, cy + s * 0.05), (cx, cy - s / 2), (cx + s / 2, cy + s * 0.05)]
    d.line(pts, fill=color, width=w, joint="curve")
    d.line([(cx - s * 0.32, cy + s * 0.02), (cx - s * 0.32, cy + s / 2),
            (cx + s * 0.32, cy + s / 2), (cx + s * 0.32, cy + s * 0.02)],
           fill=color, width=w, joint="curve")


def icon_compass(d, cx, cy, s, color):
    w = max(2, s // 8)
    d.ellipse([cx - s / 2, cy - s / 2, cx + s / 2, cy + s / 2], outline=color, width=w)
    d.line([(cx - s * 0.28, cy + s * 0.28), (cx + s * 0.28, cy - s * 0.28)],
           fill=color, width=w)


def icon_library(d, cx, cy, s, color):
    bw = s * 0.16
    for i, h in enumerate((0.55, 0.9, 0.7)):
        x0 = cx - s / 2 + i * s * 0.36
        d.rectangle([x0, cy + s / 2 - s * h, x0 + bw, cy + s / 2], fill=color)


def icon_user(d, cx, cy, s, color):
    w = max(2, s // 8)
    d.ellipse([cx - s * 0.22, cy - s / 2, cx + s * 0.22, cy - s * 0.06],
              outline=color, width=w)
    d.arc([cx - s * 0.38, cy - s * 0.05, cx + s * 0.38, cy + s * 0.75],
          start=180, end=360, fill=color, width=w)


def icon_gear(d, cx, cy, s, color):
    import math
    w = max(2, s // 9)
    d.ellipse([cx - s * 0.26, cy - s * 0.26, cx + s * 0.26, cy + s * 0.26],
              outline=color, width=w)
    for k in range(8):
        a = math.pi * k / 4
        d.line([(cx + math.cos(a) * s * 0.32, cy + math.sin(a) * s * 0.32),
                (cx + math.cos(a) * s * 0.5, cy + math.sin(a) * s * 0.5)],
               fill=color, width=w)


def icon_heart(d, cx, cy, s, color):
    d.ellipse([cx - s * 0.42, cy - s * 0.30, cx - s * 0.02, cy + s * 0.10], fill=color)
    d.ellipse([cx + s * 0.02, cy - s * 0.30, cx + s * 0.42, cy + s * 0.10], fill=color)
    d.polygon([(cx - s * 0.44, cy), (cx + s * 0.44, cy), (cx, cy + s * 0.48)], fill=color)


def icon_queue(d, cx, cy, s, color):
    w = max(2, s // 8)
    for i, yy in enumerate((-0.28, 0.0, 0.28)):
        d.line([(cx - s * 0.4, cy + s * yy), (cx + s * 0.4, cy + s * yy)],
               fill=color, width=w)


def half_toggle(d, x, y, w, h, fill_left, color):
    # half_expand (kiri terisi) / half_collapse (kanan terisi), skematik Lucide
    d.rectangle([x, y, x + w, y + h], outline=color, width=max(2, w // 10))
    if fill_left:
        d.rectangle([x + 2, y + 2, x + w // 2, y + h - 2], fill=color)
    else:
        d.rectangle([x + w // 2, y + 2, x + w - 2, y + h - 2], fill=color)


NAV = [("Home", icon_home), ("Jelajah", icon_compass),
       ("Library", icon_library), ("Profile", icon_user)]


def wide_panel(d, ox, oy, before):
    """Sidebar lebar 236dp. Return dict titik sampel buat verifikasi."""
    W, H = 236 * S, 1060
    d.rectangle([ox, oy, ox + W, oy + H], fill=BG)
    pad, top = 18 * S, 8 * S
    # brand row 44dp
    by = oy + top
    wave_logo(d, ox + pad, by + 4, 40 * S)
    d.text((ox + pad + 40 * S + 12 * S, by + 22), "Oasis",
           font=font(24 * S), fill=TEXT)
    tg_x, tg_y = ox + W - pad - 44 * S, by
    half_toggle(d, tg_x, tg_y, 44 * S, 44 * S, False, MUTED)
    # nav rows: 44dp, pitch 50dp, mulai 16dp sesudah brand
    y = by + 44 * S + 8 * S
    samples = {}
    for label, fn in NAV:
        active = label == "Home"
        if before and active:
            rr(d, [ox + pad, y, ox + W - pad, y + 44 * S], 16 * S, fill=CARD)
            samples["pill_center"] = (ox + W // 2, y + 22 * S)
        col = TURQ if active else MUTED
        fn(d, ox + pad + 12 * S + 11 * S, y + 22 * S, 22 * S, col)
        if active:
            samples["home_icon"] = (ox + pad + 12 * S + 11 * S - 14, y + 22 * S + 11)
            samples["home_row_bg"] = (ox + W // 2, y + 22 * S)
        d.text((ox + pad + 12 * S + 22 * S + 14 * S, y + 11 * S), label,
               font=font(15 * S), fill=col)
        y += 50 * S
    # Playlists header + 2 baris
    d.text((ox + pad, y + 12), "Playlists", font=font(16 * S), fill=TEXT)
    y += 44 * S
    for name, thumb in (("Lagu Disukai", "heart"), ("Chill Mix", "queue")):
        pl_active = (not before) and name == "Lagu Disukai"
        th_x, th_y = ox + pad, y + 2
        if thumb == "heart":
            rr(d, [th_x, th_y, th_x + 40 * S, th_y + 40 * S], 10 * S, fill=SAND)
            icon_heart(d, th_x + 20 * S, th_y + 20 * S, 20 * S, (26, 18, 6))
        else:
            rr(d, [th_x, th_y, th_x + 40 * S, th_y + 40 * S], 10 * S, fill=CARD)
            icon_queue(d, th_x + 20 * S, th_y + 20 * S, 20 * S, TURQ)
        d.text((th_x + 40 * S + 12 * S, th_y + 4), name,
               font=font(14 * S), fill=TURQ if pl_active else TEXT)
        d.text((th_x + 40 * S + 12 * S, th_y + 24 * S), "12 lagu",
               font=font(12 * S), fill=MUTED)
        y += 50 * S
    # Settings + Login menempel bawah
    for label, fn, yy in (("Pengaturan", icon_gear, oy + H - 96 * S),
                          ("Logout", None, oy + H - 48 * S)):
        if fn:
            fn(d, ox + pad + 12 * S + 11 * S, yy + 22 * S, 22 * S, MUTED)
        else:
            dx = ox + pad + 12 * S
            d.rectangle([dx, yy + 6 * S, dx + 16 * S, yy + 38 * S],
                        outline=TURQ, width=3)
            d.line([(dx + 8 * S, yy + 22 * S), (dx + 30 * S, yy + 22 * S)],
                   fill=TURQ, width=3)
            d.line([(dx + 30 * S, yy + 22 * S), (dx + 24 * S, yy + 16 * S)],
                   fill=TURQ, width=3)
            d.line([(dx + 30 * S, yy + 22 * S), (dx + 24 * S, yy + 28 * S)],
                   fill=TURQ, width=3)
        d.text((ox + pad + 12 * S + 22 * S + 14 * S, yy + 11 * S), label,
               font=font(15 * S), fill=MUTED)
    return samples


def collapsed_panel(d, ox, oy, before):
    """Sidebar ciut 76dp. Return dict titik sampel."""
    W, H = 76 * S, 1060
    d.rectangle([ox, oy, ox + W, oy + H], fill=BG)
    pad, top = 10 * S, 8 * S
    samples = {}
    if before:
        # brand VERTIKAL: logo 40dp atas, toggle baris sendiri di bawah
        wave_logo(d, ox + (W - 40 * S) // 2, oy + top, 40 * S)
        tg_x = ox + (W - 44 * S) // 2
        tg_y = oy + top + 40 * S + 6 * S
        half_toggle(d, tg_x, tg_y, 44 * S, 36 * S, True, MUTED)
        samples["toggle_left"] = (tg_x + 8 * S, tg_y + 18 * S)
        samples["below_brand"] = (ox + W // 2, tg_y + 18 * S + 44 * S)
        nav_y = tg_y + 36 * S + 8 * S
    else:
        # brand SATU BARIS: logo 32dp kiri + toggle 24dp kanan
        wave_logo(d, ox + pad, oy + top, 32 * S)
        tg_x = ox + pad + 32 * S
        tg_y = oy + top
        half_toggle(d, tg_x, tg_y, 24 * S, 40 * S, True, MUTED)
        samples["logo_arc"] = (ox + pad + 16 * S, oy + top + 10 * S)
        samples["toggle_left"] = (tg_x + 6 * S, tg_y + 20 * S)
        samples["below_brand"] = (ox + W // 2, oy + top + 40 * S + 10 * S)
        nav_y = oy + top + 40 * S + 8 * S
    for label, fn in NAV:
        active = label == "Home"
        if before and active:
            rr(d, [ox + pad, nav_y, ox + W - pad, nav_y + 44 * S], 16 * S, fill=CARD)
            samples["pill_center"] = (ox + W // 2, nav_y + 22 * S)
        col = TURQ if active else MUTED
        fn(d, ox + W // 2, nav_y + 22 * S, 22 * S, col)
        if active:
            samples["home_icon"] = (ox + W // 2 - 14, nav_y + 22 * S + 11)
            samples["home_row_bg"] = (ox + W // 2, nav_y + 22 * S)
        nav_y += 50 * S
    # 2 thumb playlist (ikon saja), Settings + Login ikon di bawah
    for thumb in ("heart", "queue"):
        th_x, th_y = ox + (W - 40 * S) // 2, nav_y + 2
        if thumb == "heart":
            rr(d, [th_x, th_y, th_x + 40 * S, th_y + 40 * S], 10 * S, fill=SAND)
            icon_heart(d, th_x + 20 * S, th_y + 20 * S, 20 * S, (26, 18, 6))
        else:
            rr(d, [th_x, th_y, th_x + 40 * S, th_y + 40 * S], 10 * S, fill=CARD)
            icon_queue(d, th_x + 20 * S, th_y + 20 * S, 20 * S, TURQ)
        nav_y += 50 * S
    icon_gear(d, ox + W // 2, oy + H - 74 * S, 22 * S, MUTED)
    lcx = ox + W // 2
    d.rectangle([lcx - 12, oy + H - 40 * S, lcx + 4, oy + H - 12 * S],
                outline=TURQ, width=3)
    d.line([(lcx - 4, oy + H - 26 * S), (lcx + 14, oy + H - 26 * S)],
           fill=TURQ, width=3)
    d.line([(lcx + 14, oy + H - 26 * S), (lcx + 8, oy + H - 32 * S)],
           fill=TURQ, width=3)
    d.line([(lcx + 14, oy + H - 26 * S), (lcx + 8, oy + H - 20 * S)],
           fill=TURQ, width=3)
    return samples


def bottom_nav(d, ox, oy, before, scale=1.5):
    """Bottom nav sempit: Home/Explore/Library/Profile + Login."""
    W = int(390 * scale)
    H = int(64 * scale)
    d.rectangle([ox, oy, ox + W, oy + H], fill=PANEL)
    items = [("Home", icon_home, True), ("Explore", icon_compass, False),
             ("Library", icon_library, False), ("Profile", icon_user, False),
             ("Login", None, False)]
    cw = W // 5
    samples = {}
    for i, (label, fn, active) in enumerate(items):
        cx = ox + cw * i + cw // 2
        if before and active:
            rr(d, [ox + cw * i + 6, oy + 4, ox + cw * (i + 1) - 6, oy + H - 4],
               16, fill=CARD)
            samples["pill_center"] = (cx, oy + H - 10)
        col = TURQ if active else MUTED
        if fn:
            fn(d, cx, oy + int(20 * scale), int(22 * scale), col)
        else:
            d.line([(cx - 8, oy + int(12 * scale)), (cx - 8, oy + int(30 * scale))],
                   fill=col, width=3)
        if active:
            samples["home_icon"] = (cx - 11, oy + int(20 * scale) + 8)
            samples["home_bg"] = (cx, oy + H // 2 + int(16 * scale))
        d.text((cx - 18, oy + int(38 * scale)), label, font=font(int(11 * scale)),
               fill=col)
    return samples


def main():
    W, H = 1400, 2520
    img = Image.new("RGB", (W, H), DARK)
    d = ImageDraw.Draw(img)
    LX = 24
    # --- baris 1: lebar sebelum/sesudah
    d.text((LX, 8), "SEBELUM v0.1.41 — lebar (balon CARD)",
           font=font(20), fill=MUTED)
    d.text((LX + 544, 8), "SESUDAH v0.1.42 — lebar (tanpa blok)",
           font=font(20), fill=TURQ)
    s_bw = wide_panel(d, LX, 40, before=True)
    s_aw = wide_panel(d, LX + 544, 40, before=False)
    # --- baris 2: ciut sebelum/sesudah
    y2 = 40 + 1060 + 24
    d.text((LX, y2 - 22), "SEBELUM v0.1.41 — ciut (toggle baris sendiri)",
           font=font(20), fill=MUTED)
    d.text((LX + 544, y2 - 22), "SESUDAH v0.1.42 — ciut (logo+toggle sebaris)",
           font=font(20), fill=TURQ)
    s_bc = collapsed_panel(d, LX + 120, y2, before=True)
    s_ac = collapsed_panel(d, LX + 544 + 120, y2, before=False)
    # --- baris 3: bottom nav sebelum/sesudah
    y3 = y2 + 1060 + 24
    d.text((LX, y3 - 22), "BOTTOM NAV — SEBELUM (blok CARD)",
           font=font(20), fill=MUTED)
    d.text((LX + 640, y3 - 22), "SESUDAH (tanpa blok)",
           font=font(20), fill=TURQ)
    s_bb = bottom_nav(d, LX, y3, before=True)
    s_ab = bottom_nav(d, LX + 640, y3, before=False)
    # --- verifikasi piksel (sebelum anotasi catatan kaki)
    px = img.load()

    def near(p, c, tol=12):
        r, g, b = px[p]
        return abs(r - c[0]) <= tol and abs(g - c[1]) <= tol and abs(b - c[2]) <= tol

    checks = [
        ("lebar SEBELUM pill Home = CARD", near(s_bw["pill_center"], CARD)),
        ("lebar SESUDAH baris Home = BG (tanpa blok)", near(s_aw["home_row_bg"], BG)),
        ("lebar SESUDAH ikon Home = TURQ", near(s_aw["home_icon"], TURQ)),
        ("ciut SEBELUM toggle ada di baris bawah logo",
         near(s_bc["toggle_left"], MUTED)),
        ("ciut SEBELUM balon Home = CARD", near(s_bc["pill_center"], CARD)),
        ("ciut SESUDAH logo+toggle sebaris (busur logo TURQ)",
         near(s_ac["logo_arc"], TURQ)),
        ("ciut SESUDAH toggle sebaris (kiri terisi MUTED)",
         near(s_ac["toggle_left"], MUTED)),
        ("ciut SESUDAH bawah brand = BG (tak ada baris toggle)",
         near(s_ac["below_brand"], BG)),
        ("ciut SESUDAH baris Home = BG (tanpa balon)",
         near(s_ac["home_row_bg"], BG)),
        ("ciut SESUDAH ikon Home = TURQ", near(s_ac["home_icon"], TURQ)),
        ("bottom SEBELUM blok Home = CARD", near(s_bb["pill_center"], CARD)),
        ("bottom SESUDAH item Home = PANEL (tanpa blok)",
         near(s_ab["home_bg"], PANEL)),
        ("bottom SESUDAH ikon Home = TURQ", near(s_ab["home_icon"], TURQ)),
    ]
    failed = [name for name, ok in checks if not ok]
    for name, ok in checks:
        print(("PASS " if ok else "FAIL ") + name)
    if failed:
        print("GAGAL:", failed)
        sys.exit(1)
    # --- catatan kaki
    fy = y3 + 150
    notes = [
        "Catatan: mock skematik (bukan screenshot device). Warna identitas tidak berubah",
        "(turquoise/pasir/blue-teal). Satu penanda aktif per permukaan: ikon+teks TURQ;",
        "playlist lebar = nama TURQ+tebal, playlist ciut = garis tepi TURQ 1dp di thumb.",
        "Trade-off: target sentuh toggle ciut 44x36dp -> 24x40dp (lebar 24dp) demi satu",
        "baris rapat; perluasan masih bisa lewat seret tepi sidebar (edge drag).",
    ]
    for i, line in enumerate(notes):
        d.text((LX, fy + i * 26), line, font=font(17), fill=TEXT)
    img.save(OUT)
    print("OK ->", OUT, img.size)


if __name__ == "__main__":
    main()
