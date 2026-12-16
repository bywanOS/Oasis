#!/usr/bin/env python3
"""Preview mock v0.1.44 — flyout tray Oasis (Windows).

MOCK, bukan screenshot app live (exe Windows tidak bisa jalan di VM
Linux). Geometri skala ASLI dari oasis::tray_flyout_layout()
(400x232 logis), dirender 1,5x (600x348) + taskbar sebagai konteks
posisi. Isi mock: cover logo gelombang, judul/artis/status,
timeline Garis solid kapsul 4px + waktu kiri-kanan, kontrol
repeat/prev/play besar/next/heart — persis
docs/tray-flyout-feasibility-2026-12-13.md.

Yang digabung di 0.1.44 (dua 0.1.43 jadi satu build):
- Divider: SEMUA garis divider hilang (draw_dividers cuma hit tak
  terlihat, stroke panel + stroke player bar dibuang) — di mock ini
  tidak ada satu garis vertikal/horizontal pun di dalam panel
  selain outline luar panel (outline kartu melayang, bukan
  divider) dan timeline Garis itu sendiri.
- Nav: aktif tanpa blok (ikon+teks turquoise saja), toggle satu
  sebaris logo di titlebar — tidak dirender di mock ini (mock
  khusus flyout; buktinya docs/preview-v0143-nav-aktif-toggle.png).
- Timeline Garis solid kapsul 4px + repeat-one ikon repeat-once
  (angka "1" polos, tanpa lingkaran) — keduanya dirender di sini
  dari mask .alpha ASLI.

Skrip ini memverifikasi piksel pada render SEBELUM anotasi:
- Garis: baris tengah track kontinu tanpa celah — tiap sampel x di
  luar progress = blend TURQ 0.20 di atas PANEL, di dalam progress
  = TURQ penuh; tebal tepat 6px (4px x 1,5).
- Play: pusat lingkaran play = TURQ penuh.
- Cover: piksel di dalam cover != PANEL (logo gelombang tampil).
- Bukan divider: kolom x=132 logis (celah cover|teks) = PANEL
  murni di semua y 20..120 — tidak ada garis vertikal.
- Repeat-one: mask repeat-once mengandung piksel "1" di tengah
  (centroid ~49,46) dan TIDAK ada lingkaran (nol piksel alpha
  pada cincin r=16..18 sekitar pusat ikon — digit sendiri
  cuma sampai ~14px, ujung panah terdekat ~21px).
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ICONS = ROOT / "assets" / "icons"
OUT = Path(__file__).resolve().with_suffix(".png")

BG = (1, 9, 12)
PANEL = (4, 20, 27)
CARD = (9, 34, 44)
TURQ = (62, 214, 197)
SAND = (242, 192, 120)
INK = (244, 239, 230)
DIM = (144, 181, 193)

S = 1.5  # skala render mock
FW, FH = 400, 232  # ukuran logis flyout (oasis::TRAY_FLYOUT_W/H)
PX, PY = 150, 108  # posisi panel di kanvas 900x560


def rgb(c):
    return tuple(round(v * 255) for v in c)


def blend(over, base, a):
    return tuple(round(over[i] * a + base[i] * (1 - a)) for i in range(3))


def mask(name):
    return np.fromfile(ICONS / f"icon-{name}.alpha", dtype=np.uint8).reshape(96, 96)


BBOX = {"repeat": (9, 12, 78, 72), "repeat-once": (9, 9, 78, 78),
        "skip-back": (18, 12, 60, 72), "skip-forward": (18, 12, 60, 72),
        "play": (24, 9, 66, 78), "pause": (15, 12, 66, 72),
        "heart": (6, 15, 84, 72), "music-notes": (6, 6, 75, 81)}


def draw_icon(im, name, cx, cy, size, col):
    """Mirror icon() di draw.rs / flyout.rs: bbox dinormalkan 0.84*size."""
    a = mask(name)
    bx, by, bw, bh = BBOX[name]
    scale = size * 0.84 / max(bw, bh)
    drawn = 96.0 * scale
    x0 = cx - (bx + bw / 2.0) * scale
    y0 = cy - (by + bh / 2.0) * scale
    m = Image.fromarray(a).resize((round(drawn), round(drawn)), Image.BILINEAR)
    tint = Image.new("RGB", m.size, col)
    im.paste(tint, (round(x0), round(y0)), m)


def font(size, bold=True):
    try:
        name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
        return ImageFont.truetype(f"/usr/share/fonts/truetype/dejavu/{name}",
                                  size)
    except OSError:
        return ImageFont.load_default()


def capsule(d, x0, x1, cy, half, col):
    """Kapsul horizontal (pola capsule() draw.rs, radius = half)."""
    d.rounded_rectangle([x0, cy - half, x1, cy + half], radius=half, fill=col)


def render_base():
    im = Image.new("RGB", (900, 560), BG)
    d = ImageDraw.Draw(im)
    # Header.
    d.text((32, 22), "MOCK \u2014 Flyout tray Oasis 0.1.44",
           font=font(28), fill=INK)
    d.text((32, 58), "Bukan screenshot aplikasi.",
           font=font(18), fill=DIM)
    # Panel flyout (400x232 logis -> 600x348).
    x0, y0 = PX, PY
    pw, ph = round(FW * S), round(FH * S)
    d.rounded_rectangle([x0, y0, x0 + pw, y0 + ph], radius=round(28 * S),
                        fill=PANEL, outline=blend(TURQ, PANEL, 0.35),
                        width=max(1, round(1.2 * S)))
    # Cover 112 persegi: logo gelombang di atas CARD.
    cx0, cy0 = x0 + round(16 * S), y0 + round(16 * S)
    cs = round(112 * S)
    d.rectangle([cx0, cy0, cx0 + cs, cy0 + cs], fill=CARD)
    logo = Image.open(ROOT / "assets" / "logo-oasis-transparent.png").convert("RGBA")
    logo = logo.resize((cs, cs), Image.LANCZOS)
    im.paste(logo, (cx0, cy0), logo)
    # Judul / artis / status.
    tx = x0 + round(144 * S)
    d.text((tx, y0 + round(18 * S)), "Somebody's Pleasure", font=font(round(20 * S)),
           fill=INK)
    d.text((tx, y0 + round(50 * S)), "Aziz Hedra", font=font(round(13 * S)), fill=DIM)
    d.text((tx, y0 + round(76 * S)), "Oasis \u2022 Sedang memutar",
           font=font(round(12 * S)), fill=TURQ)
    # Timeline Garis solid kapsul 4px, ratio 87/258.
    ratio = 87.0 / 258.0
    sx0, sx1 = x0 + round(16 * S), x0 + round(384 * S)
    scy = y0 + round(150 * S)
    half = round(2 * S)
    capsule(d, sx0, sx1, scy, half, blend(TURQ, PANEL, 0.20))
    px = sx0 + (sx1 - sx0) * ratio
    capsule(d, sx0, px, scy, half, TURQ)
    d.ellipse([px - round(7 * S), scy - round(7 * S),
               px + round(7 * S), scy + round(7 * S)], fill=TURQ)
    d.ellipse([px - round(3.5 * S), scy - round(3.5 * S),
               px + round(3.5 * S), scy + round(3.5 * S)], fill=SAND)
    d.text((sx0, y0 + round(164 * S)), "1:27", font=font(round(12 * S)), fill=DIM)
    tw = d.textlength("4:18", font=font(round(12 * S)))
    d.text((sx1 - tw, y0 + round(164 * S)), "4:18", font=font(round(12 * S)), fill=DIM)
    # Kontrol: repeat / prev / play besar / next / heart.
    ccy = y0 + round(202 * S)
    draw_icon(im, "repeat", x0 + round(56 * S), ccy, round(20 * S), TURQ)
    draw_icon(im, "skip-back", x0 + round(128 * S), ccy, round(24 * S), INK)
    pcx = x0 + round(200 * S)
    d.ellipse([pcx - round(24 * S), ccy - round(24 * S),
               pcx + round(24 * S), ccy + round(24 * S)], fill=TURQ)
    draw_icon(im, "pause", pcx, ccy, round(24 * S), BG)
    draw_icon(im, "skip-forward", x0 + round(272 * S), ccy, round(24 * S), INK)
    draw_icon(im, "heart", x0 + round(344 * S), ccy, round(20 * S), SAND)
    # Taskbar sebagai konteks posisi.
    d.rectangle([0, 500, 900, 560], fill=(0, 0, 0))
    d.ellipse([36, 516, 68, 548], fill=TURQ)
    d.text((80, 520), "Oasis", font=font(22), fill=INK)
    d.text((760, 520), "12:00  WIB", font=font(20), fill=DIM)
    return im


def verify(im):
    a = np.array(im).astype(int)
    # 1. Garis kontinu: baris tengah track (y panel-rel 150*S).
    y = PY + round(150 * S)
    sx0, sx1 = PX + round(16 * S), PX + round(384 * S)
    px = sx0 + (sx1 - sx0) * 87.0 / 258.0
    for x in range(sx0 + 4, sx1 - 4, 6):
        # Lewati zona thumb (TURQ r7 + SAND r3.5, bukan track).
        if abs(x - px) < round(12 * S):
            continue
        got = tuple(a[y, x])
        want = TURQ if x < px - 8 else blend(TURQ, PANEL, 0.20)
        assert all(abs(got[i] - want[i]) <= 3 for i in range(3)), \
            f"Garis putus di x={x}: {got} != {want}"
    # Tebal 6px: 3px di atas/bawah tengah masih track, 5px sudah PANEL.
    assert tuple(a[y - 3, sx1 - 40]) == blend(TURQ, PANEL, 0.20)
    assert tuple(a[y + 3, sx1 - 40]) == blend(TURQ, PANEL, 0.20)
    assert tuple(a[y - 5, sx1 - 40]) == PANEL
    # 2. Play: pusat lingkaran = TURQ penuh.
    pcx, pcy = PX + round(200 * S), PY + round(202 * S)
    assert tuple(a[pcy, pcx - round(18 * S)]) == TURQ, "pusat play bukan TURQ"
    # 3. Cover: ada isi (bukan PANEL polos).
    cov = a[PY + round(40 * S):PY + round(100 * S),
            PX + round(40 * S):PX + round(100 * S)]
    assert np.any(np.any(cov != np.array(PANEL), axis=2)), "cover kosong"
    # 4. Bukan divider: celah cover|teks (x=132 logis) = PANEL murni.
    x = PX + round(132 * S)
    for yy in range(PY + round(20 * S), PY + round(120 * S), 4):
        assert tuple(a[yy, x]) == PANEL, f"garis vertikal di y={yy}: {tuple(a[yy, x])}"
    # 5. Repeat-one: mask repeat-once punya "1" di tengah, tanpa lingkaran.
    m = mask("repeat-once").astype(int)
    ys, xs = np.where(m > 40)
    assert len(ys) > 0
    # Piksel "1": ada isi di kotak tengah (x 44..56, y 38..58).
    assert np.any(m[38:58, 44:56] > 40), "angka 1 tidak ada di tengah mask"
    # Tanpa lingkaran/badge di sekitar angka "1": cincin r 13..17
    # dari centroid digit (49,46) harus kosong — panah repeat
    # sendiri ada di radius ~31..39, jadi cincin besar bukan
    # bukti apa-apa; yang dicari lingkaran kecil melingkungi "1".
    # Digit sendiri cuma sampai ~14px dari pusat ikon (48,48);
    # ujung panah repeat terdekat di ~21px — jadi cincin
    # r 16..18 dari pusat ikon cuma terisi kalau ada lingkaran
    # badge melingkungi "1". (Satu piksel ujung panah di
    # (50,69) berjarak tepat 20,0 dari pusat digit — bukan
    # lingkaran, jangan jadikan ambang di 20.)
    yy, xx = np.mgrid[0:96, 0:96]
    ring = (xx - 48) ** 2 + (yy - 48) ** 2
    ringmask = (ring >= 16 ** 2) & (ring <= 18 ** 2)
    assert not np.any(m[ringmask] > 40), "ada lingkaran di sekitar angka 1"


def annotate(im):
    d = ImageDraw.Draw(im)
    d.text((32, 470),
           "Klik kiri tray = muncul  \u2022  Klik cover/judul = buka window  \u2022  Klik luar/Esc = tutup",
           font=font(16), fill=DIM)
    # Inset repeat-one (kanan atas, di luar panel + judul).
    ix, iy = 620, 8
    d.rounded_rectangle([ix, iy, ix + 260, iy + 96], radius=12, fill=CARD,
                        outline=blend(TURQ, CARD, 0.35), width=1)
    draw_icon(im, "repeat-once", ix + 38, iy + 48, 40, TURQ)
    d.text((ix + 72, iy + 12), "Repeat-one", font=font(16), fill=INK)
    d.text((ix + 72, iy + 34), "ikon repeat-once,", font=font(15), fill=DIM)
    d.text((ix + 72, iy + 54), "angka 1 polos,", font=font(15), fill=DIM)
    d.text((ix + 72, iy + 74), "tanpa lingkaran.", font=font(15), fill=DIM)
    return im


def main():
    im = render_base()
    try:
        verify(im)
    except AssertionError as e:
        print(f"VERIFY GAGAL: {e}")
        sys.exit(1)
    im = annotate(im)
    im.save(OUT)
    print(f"OK {OUT} 900x560 (panel 600x348 = 400x232 logis x 1,5)")


if __name__ == "__main__":
    main()
