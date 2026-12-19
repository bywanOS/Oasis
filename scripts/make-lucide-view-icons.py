#!/usr/bin/env python3
"""Regenerasi mask alpha 96x96 buat ikon Lucide Oasis 0.1.56.

Isi (stroke, viewBox 24x24, stroke-width 2, round cap + round join):
- Lucide ASLI (ISC, lucide-react v0.469.0), node disalin verbatim dari
  ~/workspace/ts-spaces/bywan-design/node_modules/lucide-react/dist/esm/icons/:
  chevron-left, chevron-right, chevron-up, chevron-down,
  layout-list, panel-right-close,
  arrow-left, arrow-right, settings, search, volume-2, volume-x,
  ellipsis, quote, share, house, history, download, log-in, log-out,
  repeat-1, maximize, picture-in-picture-2, list-music, list-plus,
  heart (+ heart-outline = path yang sama tanpa isi), play, pause,
  skip-back, skip-forward, shuffle, repeat, music, compass, moon,
  library, folder-open, check, plus, x, trash-2, eye-off,
  grip-vertical.
- heart-fill = path Lucide heart yang sama, diisi penuh (bukan
  stroke); play/pause/skip-back/skip-forward juga diisi penuh —
  mock OASIS-REFIX.svg + aturan APK v5: transport filled solid.
  DIBATALKAN 0.1.56 fix batch 3 (Mr Wan 04:35 WIB, gambar
  transport SOLID vs shuffle/list-music/quote/speaker outline):
  transport WAJIB Lucide stroke kayak ikon lain — Lucide
  render SEMUA ikon fill="none" stroke-width 2 (createLucideIcon),
  jadi play/pause/skip-back/skip-forward outline. heart-fill
  TETAP isi penuh (itu STATE disukai, bukan gaya ikon).
  DIKEMBALIKAN 0.1.56 fix batch 5 ITEM 6 (Mr Wan 14:01 WIB,
  gambar image-1264fa4e.png): transport WAJIB SOLID lagi —
  batch 3 yang bikin hollow DITOLAK ("pause sekarang dua kotak
  outline, harusnya dua batang solid; play segitiga solid; skip
  segitiga+batang solid"). Geometri TETAP path Lucide yang sama
  (polygon/rect/line verbatim v0.469.0), cuma cara gambarnya
  diisi penuh: polygon -> polygon isi, rect -> rect-fill,
  line skip (stroke 2) -> batang isi lebar 2 (x-1..x+1).
  Ikon lain TETAP stroke sesuai desain — jangan ubah mask lain.
- 0.1.57 fix16 (Mr Wan 05:17 WIB, "ikon planya juga bukan
  lucide nih.."): mask transport SUDAH polygon Lucide verbatim
  (terukur: aspek play 14:18 persis, byte-identik dengan
  generator) — yang membedakan dari Lucide ASLI adalah
  SUDUTNYA: Lucide render play dengan fill="none" stroke-width
  2 stroke-linejoin round (lihat lucide-static play.js: svg
  fill="none" stroke="currentColor" stroke-width="2"
  stroke-linecap="round" stroke-linejoin="round"), jadi
  segitiga Lucide bersudut MEMBULAT; mask desktop lama diisi
  polos bersudut TAJAM = terbaca segitiga generik, bukan
  Lucide. Perbaikan: transport SOLID tetap (verdict batch 5
  TIDAK dicabut), tapi polygon diisi + di-stroke warna yang
  sama lebar 2 round join ("polygon-stroke") — gabungan isi +
  outline 1 unit = siluet Lucide yang terisi penuh dengan
  sudut membulat persis render Lucide; batang skip
  rect-fill rx=1 (round cap ujung garis Lucide). Pause
  rect-fill rx=1 sudah benar (verbatim pause.js).
- 0.1.57 fix16 (Mr Wan 05:17 WIB, "sidebarnya ikon-ikon yang
  aktif nggk jadi solid"): varian SOLID sidebar, port CSS
  Space .ic.solid (index.html oasis-ui): house-solid =
  siluet rumah diisi penuh + pintu di-CUTOUT (Space:
  .solid.nav-home>*:nth-child(1) fill panel); compass-solid
  = cakram r10 diisi + jarum di-CUTOUT (Space:
  .solid.nav-browse>*:nth-child(2) fill panel); history-solid
  = path history yang sama, stroke 2.7 (Space:
  .solid.nav-history stroke-width 2.7 — PENGECUALIAN, tetap
  outline); library-solid = 4 garis library yang sama,
  stroke 3.1 (Space: .solid.nav-library stroke-width 3.1 —
  PENGECUALIAN, tetap outline, garis ditebalkan supaya tidak
  hilang). Cutout = alpha 0 (panel tembus di baliknya —
  di desktop panel sidebar = PANEL(), sama kayak fill panel
  di Space). Stroke per-ikon via STROKE_W; cutout via CUTOUTS.
- 0.1.57 fix17 (Mr Wan 06:22 WIB, "History & Library ikut
  SOLID" — keputusan dia MENANG atas Space): history-solid +
  library-solid jadi TERISI BENERAN, bukan outline ditebalkan.
  Space (.ic.solid.nav-history/.nav-library) memang outline
  (stroke 2.7/3.1) — itu yang ditiru fix16 — tapi dia minta
  solid, jadi ikut dia: history-solid = cakram r9 diisi +
  jarum di-CUTOUT (pola compass-solid); panah melingkar TIDAK
  ikut di-cutout (posisinya di luar cakram, cuma bikin coak).
  library-solid = 4 batang buku terisi lebar 3,5 unit ikut
  garis Lucide (3 rect-fill + 1 polygon miring) — garis
  terbuka tanpa area fill tidak bisa "diisi" cara lain.
  Lib-chip (baris Your Library) ikut solid pas aktif:
  heart -> heart-fill (sudah ada); download-solid = tray
  diisi + panah diisi (satu siluet, pola download solid
  umum) — panah TIDAK bisa cutout karena di atas tray
  kosong; folder-open-solid = path Lucide diisi penuh.
- CUSTOM persis mock OASIS-REFIX.svg (BUKAN Lucide — tidak ketemu di
  lucide-react v0.469.0, jangan diklaim Lucide):
  view-card = 2 rect 7x7 atas + garis "M3 18H21" + panah
  "m18 21 3,-3 -3,-3" (ikon trigger Card + baris Card di popup);
  panel-collapse = rect 18x18 rx2 + garis x=15 + chevron-left
  (10,15)-(7,12)-(10,9) (toggle ciut titlebar; bagian chevron-nya
  geometri Lucide chevron-left 45 derajat).
- Lucide "list" (3 titik + 3 garis) TIDAK dipakai: ikon List di mock
  adalah layout-list, bukan list. File icon-list.alpha lama dihapus.
- Phosphor lama SUDAH DIGANTI semua (0.1.56 fix batch): speaker-high
  -> volume-2, speaker-slash -> volume-x, magnifying-glass -> search,
  music-notes -> music, list-bullets -> list-music (buka antrean) /
  list-plus (tambah ke antrean), quotes -> quote, dots-three ->
  ellipsis, gear -> settings, home -> house, clock-counter-clockwise
  -> history, download-simple -> download, share-network -> share
  (mock NP: kotak + panah ke atas, BUKAN share-2), repeat-once ->
  repeat-1, sign-in -> log-in, sign-out -> log-out, arrow-square-out
  -> maximize (mock player bar: sudut fullscreen), squares-four ->
  picture-in-picture-2 (mini player), trash -> trash-2, headphones
  DIBUANG (tidak ada call site; auth sudah log-in/log-out).
  Nama yang sama dengan Lucide (play, pause, skip-back, skip-forward,
  shuffle, repeat, heart, heart-outline, heart-fill, check, plus, x,
  moon, compass, library, folder-open) diganti ISINYA dari Phosphor
  fill ke Lucide verbatim — nama file tidak berubah.

Format keluar sama seperti mask lain di assets/icons: raw alpha
96x96 (9216 byte), diraster dengan supersample 4x + box-average.
Rasterizer STROKE: garis tebal 2 unit + lingkaran di ujung (round
cap) + lingkaran di tiap simpul (round join); rect outline rounded.
Arc (A/a) + kubik (C/c) diratakan jadi polyline; circle stroke =
cincin tengah di r; dot = cakram isi radius r+1 unit (ellipsis:
lingkaran r=1 + stroke 2 = cakram r=2); polygon/rect-fill/fill-path
= isi penuh (heart-fill + transport SOLID fix batch 5 — transport
sudah stroke sejak fix batch 3, kembali SOLID di fix batch 5).

Jalankan: python3 scripts/make-lucide-view-icons.py
Cek:     python3 scripts/make-lucide-view-icons.py --check  (bbox alpha>40)
"""
import math
import re
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "icons"

SS = 4
CANVAS = 96 * SS  # 384
SCALE = CANVAS / 24.0  # 16.0 px per unit pada kanvas 4x
STROKE = 2.0 * SCALE  # 32px pada kanvas 4x (= 8px pada 96)

TOKEN = re.compile(r"[MmLlHhVvAaCcZz]|-?\d*\.?\d+")


def arc_points(x1, y1, x2, y2, rx, ry, large, sweep):
    """Busur elips SVG -> titik-titik (parametrisasi pusat, spek SVG).
    Disalin dari scripts/make-auth-icons.py (grid-agnostic)."""
    dx, dy = (x1 - x2) / 2.0, (y1 - y2) / 2.0
    lam = (dx * dx) / (rx * rx) + (dy * dy) / (ry * ry)
    if lam > 1:
        s = math.sqrt(lam)
        rx, ry = rx * s, ry * s
    num = rx * rx * ry * ry - rx * rx * dy * dy - ry * ry * dx * dx
    den = rx * rx * dy * dy + ry * ry * dx * dx
    co = math.sqrt(max(0.0, num / den)) if den else 0.0
    if large == sweep:
        co = -co
    cxp, cyp = co * rx * dy / ry, -co * ry * dx / rx
    cx, cy = cxp + (x1 + x2) / 2.0, cyp + (y1 + y2) / 2.0

    def angle(ux, uy, vx, vy):
        dot = ux * vx + uy * vy
        det = ux * vy - uy * vx
        return math.atan2(det, dot)

    t1 = angle(1, 0, (x1 - cx) / rx, (y1 - cy) / ry)
    dt = angle((x1 - cx) / rx, (y1 - cy) / ry, (x2 - cx) / rx, (y2 - cy) / ry)
    if not sweep and dt > 0:
        dt -= 2 * math.pi
    if sweep and dt < 0:
        dt += 2 * math.pi
    n = max(2, int(abs(dt) / (math.pi / 16)) + 1)
    pts = []
    for k in range(1, n + 1):
        t = t1 + dt * k / n
        pts.append((cx + rx * math.cos(t), cy + ry * math.sin(t)))
    return pts


def _cubic(p0, p1, p2, p3, n=20):
    pts = []
    for k in range(1, n + 1):
        t = k / n
        mt = 1 - t
        pts.append((
            mt ** 3 * p0[0] + 3 * mt * mt * t * p1[0]
            + 3 * mt * t * t * p2[0] + t ** 3 * p3[0],
            mt ** 3 * p0[1] + 3 * mt * mt * t * p1[1]
            + 3 * mt * t * t * p2[1] + t ** 3 * p3[1],
        ))
    return pts


def parse_path(d):
    """Path garis lurus + busur + kubik SVG -> list polyline, tiap
    polyline list titik (x, y) grid 24. M/m/L/l/H/h/V/v/A/a/C/c/Z/z."""
    toks = TOKEN.findall(d)
    subs, cur, start = [], [], None
    cx = cy = 0.0
    i = 0
    cmd = None
    while i < len(toks):
        t = toks[i]
        if t.isalpha():
            cmd = t
            i += 1
            if cmd in "Zz":
                if cur:
                    cur.append(start)
                    subs.append(cur)
                    cur = []
                continue
            continue
        nums = []
        while i < len(toks) and not toks[i].isalpha():
            nums.append(float(toks[i]))
            i += 1
        if cmd in "Mm":
            # Pasangan pertama = moveto, pasangan berikut = lineto
            # implisit DALAM subpath yang sama (bukan subpath baru).
            rel = cmd == "m"
            for k in range(0, len(nums), 2):
                nx, ny = nums[k], nums[k + 1]
                if rel:
                    nx, ny = cx + nx, cy + ny
                if k == 0:
                    if cur:
                        subs.append(cur)
                    cur = [(nx, ny)]
                    start = (nx, ny)
                else:
                    cur.append((nx, ny))
                cx, cy = nx, ny
            cmd = "l" if rel else "L"
        elif cmd in "Ll":
            for k in range(0, len(nums), 2):
                nx, ny = nums[k], nums[k + 1]
                if cmd == "l":
                    nx, ny = cx + nx, cy + ny
                cur.append((nx, ny))
                cx, cy = nx, ny
        elif cmd in "Hh":
            for v in nums:
                nx = cx + v if cmd == "h" else v
                cur.append((nx, cy))
                cx = nx
        elif cmd in "Vv":
            for v in nums:
                ny = cy + v if cmd == "v" else v
                cur.append((cx, ny))
                cy = ny
        elif cmd in "Aa":
            for k in range(0, len(nums), 7):
                rx, ry, _rot, large, sweep, dx, dy = nums[k:k + 7]
                ex = cx + dx if cmd == "a" else dx
                ey = cy + dy if cmd == "a" else dy
                cur.extend(arc_points(cx, cy, ex, ey, rx, ry, large, sweep))
                cx, cy = ex, ey
        elif cmd in "Cc":
            for k in range(0, len(nums), 6):
                x1, y1, x2, y2, ex, ey = nums[k:k + 6]
                if cmd == "c":
                    x1, y1, x2, y2, ex, ey = (cx + x1, cy + y1, cx + x2,
                                               cy + y2, cx + ex, cy + ey)
                cur.extend(_cubic((cx, cy), (x1, y1), (x2, y2), (ex, ey)))
                cx, cy = ex, ey
        else:
            raise ValueError(f"perintah tak dikenal: {cmd}")
    if cur:
        subs.append(cur)
    return subs


def _pt(x, y):
    return (x * SCALE, y * SCALE)


def _dot(d, p):
    r = STROKE / 2.0
    d.ellipse([p[0] - r, p[1] - r, p[0] + r, p[1] + r], fill=255)


def _polyline(d, pts):
    """Garis tebal + round cap di ujung + round join di simpul."""
    sp = [_pt(x, y) for x, y in pts]
    if len(sp) == 1:
        _dot(d, sp[0])
        return
    d.line(sp, fill=255, width=int(STROKE), joint="curve")
    for p in sp:
        _dot(d, p)


def _rect(d, x, y, w, h, rx):
    # Stroke Lucide = garis TENGAH di path (centered), bukan
    # outline PIL yang menggambar ke DALAM box. PIL
    # rounded_rectangle outline=width menggambar ke dalam dari
    # tepi box: rect 4 lebar (pause) + stroke 2 unit dari tiap
    # sisi = tertutup penuh jadi bar solid — BUKAN stroke.
    # Perbaiki dengan pola yang sama kayak _circle: box diperluas
    # STROKE/2 (= 1 unit) di tiap sisi, radius luar = rx+1 unit,
    # jadi outline dalam box persis menutup path-1..path+1.
    x0, y0 = _pt(x - 1.0, y - 1.0)
    x1, y1 = _pt(x + w + 1.0, y + h + 1.0)
    d.rounded_rectangle([x0, y0, x1, y1], radius=(rx + 1.0) * SCALE,
                        outline=255, width=int(STROKE))


def _rect_fill(d, x, y, w, h, rx):
    x0, y0 = _pt(x, y)
    x1, y1 = _pt(x + w, y + h)
    d.rounded_rectangle([x0, y0, x1, y1], radius=rx * SCALE, fill=255)


def _circle(d, cx, cy, r):
    """Cincin stroke tengah di radius r (lebar STROKE)."""
    x0, y0 = _pt(cx - r - 1.0, cy - r - 1.0)
    x1, y1 = _pt(cx + r + 1.0, cy + r + 1.0)
    d.ellipse([x0, y0, x1, y1], outline=255, width=int(STROKE))


def _disc(d, cx, cy, r):
    """Cakram isi radius r+1 unit (lingkaran r + stroke 2)."""
    x0, y0 = _pt(cx - r - 1.0, cy - r - 1.0)
    x1, y1 = _pt(cx + r + 1.0, cy + r + 1.0)
    d.ellipse([x0, y0, x1, y1], fill=255)


def _polygon_fill(d, points):
    pts = [(float(p[0]) * SCALE, float(p[1]) * SCALE)
           for p in (points.split()[i:i + 2]
                     for i in range(0, len(points.split()), 2))]
    d.polygon(pts, fill=255)


def _polygon_fill_stroke(d, points):
    """Polygon diisi penuh + di-stroke warna sama lebar STROKE
    (round join via _polyline): siluet Lucide yang terisi dengan
    sudut membulat persis render Lucide (stroke-linejoin round).
    Dipakai transport SOLID fix16 — isi polos bersudut tajam
    terbaca segitiga generik, bukan Lucide."""
    _polygon_fill(d, points)
    nums = [float(v) for v in points.split()]
    pts = list(zip(nums[0::2], nums[1::2]))
    if len(pts) >= 2:
        _polyline(d, pts + [pts[0]])


def _disc_fill(d, cx, cy, r):
    """Cakram isi radius r unit TEPAT (tanpa +1 stroke):
    lingkaran Lucide yang diisi penuh (compass-solid r10)."""
    x0, y0 = _pt(cx - r, cy - r)
    x1, y1 = _pt(cx + r, cy + r)
    d.ellipse([x0, y0, x1, y1], fill=255)


# Lebar stroke per ikon (unit grid 24; default 2.0 = Lucide):
# fix17: history-solid 2.0 = lebar CUTOUT jarum (stroke Lucide
# asli); library-solid tidak pakai stroke lagi (batang isi).
STROKE_W = {
    "history-solid": 2.0,
}


# (elemen: ("rect", x, y, w, h, rx) | ("rect-fill", x, y, w, h, rx) |
#  ("circle", cx, cy, r) | ("dot", cx, cy, r) |
#  ("line", x1, y1, x2, y2) | ("polyline", "x y ...") |
#  ("polygon", "x y ...") | ("path", d) | ("fill-path", d))
SPEAKER = ("M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 "
           "0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 "
           "1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z")
HEART_D = ("M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 "
           "0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 "
           "2.3 1.5 4.05 3 5.5l7 7Z")
SETTINGS_D = ("M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25"
              "a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 "
              "0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-"
              ".15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-"
              ".08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 "
              "2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 "
              "0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-"
              "2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15"
              "-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l.15"
              ".08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 "
              "0-2-2z")
QUOTE_D = ("M16 3a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2 1 1 0 0 1 1 1v1a2 2 0 "
           "0 1-2 2 1 1 0 0 0-1 1v2a1 1 0 0 0 1 1 6 6 0 0 0 6-6V5a2 2 "
           "0 0 0-2-2z")
QUOTE_D2 = ("M5 3a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2 1 1 0 0 1 1 1v1a2 2 0 "
            "0 1-2 2 1 1 0 0 0-1 1v2a1 1 0 0 0 1 1 6 6 0 0 0 6-6V5a2 2 "
            "0 0 0-2-2z")

ICONS = {
    # --- 6 ikon batch 0.1.56 kemarin (JANGAN ubah isinya) ---
    # Lucide chevron-left: m15 18-6-6 6-6.
    "chevron-left": [("path", "m15 18-6-6 6-6")],
    # Lucide chevron-right: m9 18 6-6-6-6.
    "chevron-right": [("path", "m9 18 6-6-6-6")],
    # Lucide chevron-up (0.1.56 fix batch 4, ITEM C: tombol
    # prev lirik + toggle antrean — dulu glyph teks, tofu di
    # Wine): m18 15-6-6-6 6, verbatim lucide-react v0.469.0.
    "chevron-up": [("path", "m18 15-6-6-6 6")],
    # Lucide chevron-down (fix batch 4, ITEM C: tombol next
    # lirik + toggle antrean + ▾ dropdown): m6 9 6 6 6-6,
    # verbatim lucide-react v0.469.0.
    "chevron-down": [("path", "m6 9 6 6 6-6")],
    # Lucide layout-list: 2 rect + 4 garis.
    "layout-list": [
        ("rect", 3, 3, 7, 7, 1), ("rect", 3, 14, 7, 7, 1),
        ("path", "M14 4h7"), ("path", "M14 9h7"),
        ("path", "M14 15h7"), ("path", "M14 20h7"),
    ],
    # CUSTOM mock (bukan Lucide): 2 rect atas + garis + panah kanan.
    "view-card": [
        ("rect", 3, 3, 7, 7, 1), ("rect", 14, 3, 7, 7, 1),
        ("path", "M3 18H21"), ("path", "m18 21 3,-3 -3,-3"),
    ],
    # CUSTOM mock (bukan Lucide utuh): rect + garis x=15 +
    # chevron-left (10,15)-(7,12)-(10,9); chevron = geometri Lucide.
    "panel-collapse": [
        ("rect", 3, 3, 18, 18, 2),
        ("path", "M15 3v18"), ("path", "M10 15 7 12 10 9"),
    ],
    # Lucide panel-right-close: rect + garis x=15 + chevron-right.
    "panel-right-close": [
        ("rect", 3, 3, 18, 18, 2),
        ("path", "M15 3v18"), ("path", "m8 9 3 3-3 3"),
    ],
    # --- Fix batch 0.1.56: SEMUA ikon Home/player bar ke Lucide ---
    # Lucide arrow-left: m12 19-7-7 7-7 + M19 12H5.
    "arrow-left": [("path", "m12 19-7-7 7-7"), ("path", "M19 12H5")],
    # Lucide arrow-right: M5 12h14 + m12 5 7 7-7 7.
    "arrow-right": [("path", "M5 12h14"), ("path", "m12 5 7 7-7 7")],
    # Lucide settings: gear + circle cx12 cy12 r3.
    "settings": [("path", SETTINGS_D), ("circle", 12, 12, 3)],
    # Lucide search: circle cx11 cy11 r8 + m21 21-4.3-4.3.
    "search": [("circle", 11, 11, 8), ("path", "m21 21-4.3-4.3")],
    # Lucide volume-2: speaker + 2 gelombang.
    "volume-2": [
        ("path", SPEAKER),
        ("path", "M16 9a5 5 0 0 1 0 6"),
        ("path", "M19.364 18.364a9 9 0 0 0 0-12.728"),
    ],
    # Lucide volume-x: speaker + silang.
    "volume-x": [
        ("path", SPEAKER),
        ("line", 22, 9, 16, 15), ("line", 16, 9, 22, 15),
    ],
    # Lucide ellipsis: 3 cakram (circle r=1 + stroke 2).
    "ellipsis": [("dot", 12, 12, 1), ("dot", 19, 12, 1), ("dot", 5, 12, 1)],
    # Lucide quote: 2 petik (verbatim, ada arc).
    "quote": [("path", QUOTE_D), ("path", QUOTE_D2)],
    # Lucide share: kotak + panah ke atas (mock NP — BUKAN share-2).
    "share": [
        ("path", "M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"),
        ("polyline", "16 6 12 2 8 6"), ("line", 12, 2, 12, 15),
    ],
    # Lucide house: pintu + atap.
    "house": [
        ("path", "M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8"),
        ("path", "M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 "
                 "0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 "
                 "0 1-2-2z"),
    ],
    # Lucide history: busur + panah + jarum jam.
    "history": [
        ("path", "M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"),
        ("path", "M3 3v5h5"), ("path", "M12 7v5l4 2"),
    ],
    # Lucide download: tray + panah bawah.
    "download": [
        ("path", "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"),
        ("polyline", "7 10 12 15 17 10"), ("line", 12, 15, 12, 3),
    ],
    # Lucide log-in: pintu kanan + panah masuk.
    "log-in": [
        ("path", "M15 3h4a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-4"),
        ("polyline", "10 17 15 12 10 7"), ("line", 15, 12, 3, 12),
    ],
    # Lucide log-out: pintu kiri + panah keluar.
    "log-out": [
        ("path", "M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"),
        ("polyline", "16 17 21 12 16 7"), ("line", 21, 12, 9, 12),
    ],
    # Lucide repeat-1: repeat + angka "1" polos (M11 10h1v4),
    # TANPA lingkaran/badge (aturan v0.1.41/42).
    "repeat-1": [
        ("path", "m17 2 4 4-4 4"),
        ("path", "M3 11v-1a4 4 0 0 1 4-4h14"),
        ("path", "m7 22-4-4 4-4"),
        ("path", "M21 13v1a4 4 0 0 1-4 4H3"),
        ("path", "M11 10h1v4"),
    ],
    # Lucide maximize: 4 sudut fullscreen (mock player bar).
    "maximize": [
        ("path", "M8 3H5a2 2 0 0 0-2 2v3"),
        ("path", "M21 8V5a2 2 0 0 0-2-2h-3"),
        ("path", "M3 16v3a2 2 0 0 0 2 2h3"),
        ("path", "M16 21h3a2 2 0 0 0 2-2v-3"),
    ],
    # Lucide picture-in-picture-2: mini player.
    "picture-in-picture-2": [
        ("path", "M21 9V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v10c0 1.1.9 "
                 "2 2 2h4"),
        ("rect", 12, 13, 10, 7, 2),
    ],
    # Lucide list-music: antrean (mock player bar, sesudah shuffle).
    "list-music": [
        ("path", "M21 15V6"),
        ("path", "M18.5 18a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5Z"),
        ("path", "M12 12H3"), ("path", "M16 6H3"), ("path", "M12 18H3"),
    ],
    # Lucide list-plus: tambah ke playlist (AddCurrent, mock
    # player bar sesudah hati — fungsi dikonfirmasi Mr Wan).
    "list-plus": [
        ("path", "M11 12H3"), ("path", "M16 6H3"), ("path", "M16 18H3"),
        ("path", "M18 9v6"), ("path", "M21 12h-6"),
    ],
    # Lucide heart (stroke): M19 14c1.49... (kubik + busur).
    "heart": [("path", HEART_D)],
    # heart-outline = path heart yang sama, tanpa isi.
    "heart-outline": [("path", HEART_D)],
    # heart-fill = path heart yang sama, diisi penuh.
    "heart-fill": [("fill-path", HEART_D)],
    # Lucide play: segitiga SOLID (isi penuh, fill=currentColor,
    # stroke none) — 0.1.56 fix batch 5 ITEM 6 (Mr Wan 14:01 WIB,
    # gambar image-1264fa4e.png): batch 3 yang bikin stroke
    # DITOLAK, kembali SOLID kayak APK v5. Polygon verbatim
    # lucide-react v0.469.0, points "6 3 20 12 6 21 6 3".
    # fix16: polygon-stroke (isi + stroke 2 round join warna
    # sama) — sudut membulat persis render Lucide (svg
    # fill="none" stroke-width 2 linejoin round); isi polos
    # bersudut tajam terbaca segitiga generik ("bukan lucide").
    "play": [("polygon-stroke", "6 3 20 12 6 21 6 3")],
    # Lucide pause: 2 batang SOLID (rect-fill, dulu rect STROKE
    # sejak fix batch 3). Rect verbatim v0.469.0: x=14/6, y=4,
    # w=4, h=16, rx=1.
    "pause": [("rect-fill", 14, 4, 4, 16, 1), ("rect-fill", 6, 4, 4, 16, 1)],
    # Lucide skip-back: segitiga SOLID + batang SOLID. Polygon
    # verbatim v0.469.0 "19 20 9 12 19 4 19 20"; line x=5 y5..19
    # (stroke 2) jadi batang isi x=4..6, y=5..19 (lebar 2 unit,
    # tengah di x=5 — sama persis kayak garis stroke-nya).
    # fix16: polygon-stroke (sudut membulat) + batang rx=1
    # (round cap ujung garis Lucide).
    "skip-back": [("polygon-stroke", "19 20 9 12 19 4 19 20"),
                  ("rect-fill", 4, 5, 2, 14, 1)],
    # Lucide skip-forward: segitiga SOLID + batang SOLID. Polygon
    # verbatim v0.469.0 "5 4 15 12 5 20 5 4"; line x=19 y5..19
    # (stroke 2) jadi batang isi x=18..20, y=5..19.
    # fix16: polygon-stroke + batang rx=1 (round cap).
    "skip-forward": [("polygon-stroke", "5 4 15 12 5 20 5 4"),
                     ("rect-fill", 18, 5, 2, 14, 1)],
    # Lucide eye-off (0.1.56 fix batch 3, pill hero "Tidak
    # tertarik"): 4 path verbatim lucide-react v0.469.0.
    "eye-off": [
        ("path", "M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49"),
        ("path", "M14.084 14.158a3 3 0 0 1-4.242-4.242"),
        ("path", "M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143"),
        ("path", "m2 2 20 20"),
    ],
    # Lucide grip-vertical (0.1.56 fix batch 3, gagang drag
    # baris antrean ganti "=" gambar tangan): 6 circle r=1
    # (2x3), verbatim lucide-react v0.469.0. ("dot" = cakram
    # isi radius r+1 unit = circle r + stroke 2, sama kayak
    # ellipsis.)
    "grip-vertical": [
        ("dot", 9, 12, 1), ("dot", 9, 5, 1), ("dot", 9, 19, 1),
        ("dot", 15, 12, 1), ("dot", 15, 5, 1), ("dot", 15, 19, 1),
    ],
    # Lucide shuffle (mode-cycle Off->Shuffle->Repeat All->Repeat One).
    "shuffle": [
        ("path", "m18 14 4 4-4 4"), ("path", "m18 2 4 4-4 4"),
        ("path", "M2 18h1.973a4 4 0 0 0 3.3-1.7l5.454-8.6a4 4 0 0 1 "
                 "3.3-1.7H22"),
        ("path", "M2 6h1.972a4 4 0 0 1 3.6 2.2"),
        ("path", "M22 18h-6.041a4 4 0 0 1-3.3-1.8l-.359-.45"),
    ],
    # Lucide repeat.
    "repeat": [
        ("path", "m17 2 4 4-4 4"),
        ("path", "M3 11v-1a4 4 0 0 1 4-4h14"),
        ("path", "m7 22-4-4 4-4"),
        ("path", "M21 13v1a4 4 0 0 1-4 4H3"),
    ],
    # Lucide music: 2 not (pengganti music-notes Phosphor).
    "music": [
        ("path", "M9 18V5l12-2v13"),
        ("circle", 6, 18, 3), ("circle", 18, 16, 3),
    ],
    # Lucide compass: lingkaran r10 + jarum.
    "compass": [
        ("path", "m16.24 7.76-1.804 5.411a2 2 0 0 1-1.265 1.265L7.76 "
                 "16.24l1.804-5.411a2 2 0 0 1 1.265-1.265z"),
        ("circle", 12, 12, 10),
    ],
    # Lucide moon: M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z.
    "moon": [("path", "M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z")],
    # Lucide library: 4 garis rak buku.
    "library": [
        ("path", "m16 6 4 14"), ("path", "M12 6v14"),
        ("path", "M8 8v12"), ("path", "M4 4v16"),
    ],
    # Lucide folder-open.
    "folder-open": [
        ("path", "m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 "
                 "2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 "
                 "2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 "
                 "1.67.9H18a2 2 0 0 1 2 2v2"),
    ],
    # Lucide check: M20 6 9 17l-5-5.
    "check": [("path", "M20 6 9 17l-5-5")],
    # Lucide plus: M5 12h14 + M12 5v14.
    "plus": [("path", "M5 12h14"), ("path", "M12 5v14")],
    # Lucide x: M18 6 6 18 + m6 6 12 12.
    "x": [("path", "M18 6 6 18"), ("path", "m6 6 12 12")],
    # Lucide trash-2: tempat sampah + 2 garis.
    "trash-2": [
        ("path", "M3 6h18"),
        ("path", "M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"),
        ("path", "M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"),
        ("line", 10, 11, 10, 17), ("line", 14, 11, 14, 17),
    ],
    # --- fix16: varian SOLID sidebar (port CSS Space .ic.solid) ---
    # house-solid: siluet rumah diisi penuh (fill-path atap+
    # dinding, verbatim house v0.469.0); pintu di-cutout
    # (CUTOUTS di bawah, Space: anak pertama fill panel).
    "house-solid": [("fill-path", "M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z")],
    # compass-solid: cakram r10 diisi penuh (Space: circle
    # fill currentColor); jarum di-cutout (Space: anak kedua
    # fill panel).
    "compass-solid": [("disc", 12, 12, 10)],
    # history-solid (fix17, Mr Wan 06:22 WIB: SOLID beneran,
    # keputusan dia menang atas Space yang outline 2.7):
    # cakram r9 diisi penuh (pola compass-solid) + jarum
    # di-CUTOUT (CUTOUTS di bawah). Panah melingkar TIDAK
    # di-cutout: posisinya di luar cakram, cuma bikin coak.
    "history-solid": [("disc", 12, 12, 9)],
    # library-solid (fix17, SOLID beneran — Space outline 3.1
    # ditolak dia): 4 batang buku TERISI lebar 3,5 unit, ikut
    # garis Lucide verbatim (x=4/8/12 + miring 16,6->20,20).
    # Batang 1-3 rect-fill (rx 0 = ujung buku kotak); batang
    # miring polygon (offset tegak lurus 1,75 dari garis).
    # Celah antar batang 0,5 unit = garis rambut pemisah.
    "library-solid": [
        ("rect-fill", 2.25, 4, 3.5, 16, 0),
        ("rect-fill", 6.25, 8, 3.5, 12, 0),
        ("rect-fill", 10.25, 6, 3.5, 14, 0),
        ("polygon", "17.68 5.52 21.68 19.52 18.32 20.48 14.32 6.48"),
    ],
    # download-solid (fix17, lib-chip aktif): tray Lucide
    # diisi penuh + panah diisi (batang rect 2 unit +
    # kepala segitiga ikut polyline Lucide) = satu siluet.
    # Panah TIDAK bisa cutout (di atas tray kosong, tidak
    # ada yang dipotong) — jadi digabung ke siluet.
    "download-solid": [
        ("fill-path", "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"),
        ("rect-fill", 11, 3, 2, 12, 1),
        ("polygon", "7 10 12 15 17 10"),
    ],
    # folder-open-solid (fix17, lib-chip aktif): path
    # Lucide folder-open verbatim diisi penuh.
    "folder-open-solid": [
        ("fill-path", "m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 "
                      "2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 "
                      "2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 "
                      "1.67.9H18a2 2 0 0 1 2 2v2"),
    ],
}

# Cutout varian solid: bentuk yang DIKURANGI dari mask (alpha 0
# = panel tembus). Pintu house = path pertama house ("M15 21v-8
# a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8", polygon fill menutup
# sendiri di y=21); jarum compass = path jarum verbatim
# v0.469.0 ("m16.24 7.76-1.804 5.411a2 2 0 0 1-1.265 1.265
# L7.76 16.24l1.804-5.411a2 2 0 0 1 1.265-1.265z").
CUTOUTS = {
    "house-solid": [("fill-path", "M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8")],
    "compass-solid": [("fill-path", "m16.24 7.76-1.804 5.411a2 2 0 0 1-1.265 1.265L7.76 16.24l1.804-5.411a2 2 0 0 1 1.265-1.265z")],
    # fix17: jarum jam history-solid (verbatim "M12 7v5l4 2",
    # stroke 2.0 via STROKE_W) = slot cutout di cakram.
    "history-solid": [("path", "M12 7v5l4 2")],
}


def _draw_elems(d, elems):
    for el in elems:
        if el[0] == "rect":
            _rect(d, *el[1:])
        elif el[0] == "rect-fill":
            _rect_fill(d, *el[1:])
        elif el[0] == "circle":
            _circle(d, *el[1:])
        elif el[0] == "dot":
            _disc(d, *el[1:])
        elif el[0] == "disc":
            _disc_fill(d, *el[1:])
        elif el[0] == "line":
            _polyline(d, [(el[1], el[2]), (el[3], el[4])])
        elif el[0] == "polyline":
            nums = [float(v) for v in el[1].split()]
            _polyline(d, list(zip(nums[0::2], nums[1::2])))
        elif el[0] == "polygon":
            _polygon_fill(d, el[1])
        elif el[0] == "polygon-stroke":
            _polygon_fill_stroke(d, el[1])
        elif el[0] == "fill-path":
            for poly in parse_path(el[1]):
                sp = [_pt(x, y) for x, y in poly]
                d.polygon(sp, fill=255)
        else:  # "path"
            for poly in parse_path(el[1]):
                _polyline(d, poly)


def raster(name, ss=4, size=96):
    global STROKE
    # Lebar stroke per-ikon (STROKE_W, unit grid 24) — fix17:
    # history-solid 2.0 = lebar cutout jarum; sisanya 2.0.
    # Library/download/folder-open-solid tidak pakai stroke
    # (elemen isi), jadi tidak ada di STROKE_W.
    STROKE = STROKE_W.get(name, 2.0) * SCALE
    big = Image.new("L", (CANVAS, CANVAS), 0)
    d = ImageDraw.Draw(big)
    _draw_elems(d, ICONS[name])
    if name in CUTOUTS:
        # Cutout solid (pintu house / jarum compass): gambar
        # bentuk cutout di layer sendiri lalu kurangi dari mask.
        cut = Image.new("L", (CANVAS, CANVAS), 0)
        _draw_elems(ImageDraw.Draw(cut), CUTOUTS[name])
        a = np.array(big)
        b = np.array(cut)
        big = Image.fromarray(np.where(b > 0, 0, a).astype(np.uint8))
    return big.resize((size, size), Image.BOX)


def bbox(mask):
    a = np.frombuffer(mask.tobytes(), dtype=np.uint8).reshape(96, 96)
    ys, xs = np.where(a > 40)
    return (int(xs.min()), int(ys.min()),
            int(xs.max() - xs.min() + 1), int(ys.max() - ys.min() + 1))


def main():
    check_only = "--check" in sys.argv
    for name in ICONS:
        img = raster(name)
        bb = bbox(img)
        print(f"{name}: bbox alpha>40 (x,y,w,h) = {bb}")
        if not check_only:
            path = OUT / f"icon-{name}.alpha"
            path.write_bytes(img.tobytes())
            print(f"  tulis {path} ({len(img.tobytes())} byte)")


if __name__ == "__main__":
    main()
