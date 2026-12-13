#!/usr/bin/env python3
"""Regenerasi mask alpha 96x96 buat ikon repeat-one Oasis (v0.1.42).

Ikon Phosphor repeat-once FILL (grid 256x256, MIT) — panah repeat
+ angka "1" polos di tengah, TANPA lingkaran/badge di sekeliling
angka 1 (permintaan Mr Wan 2026-12-13). Path disalin verbatim dari
dua sumber independen yang isinya sama persis:
- https://www.shadcn.io/icon/ph-repeat-once-fill
- https://www.powerlibs.com/icons/phosphor/repeat-once-fill
dan ekor "1"-nya cocok dengan Lucide repeat-1 (M11 10h1v4) yang
dipakai APK v41. Jangan gambar manual.

Rasterizer sama seperti scripts/make-auth-icons.py (v0.1.41):
supersample 4x + box-average, keluar raw alpha 96x96 (9216 byte).
--check memvalidasi dulu terhadap mask repeat yang sudah ada:
mask repeat hasil raster path fill Phosphor HARUS cocok dengan
assets/icons/icon-repeat.alpha (bbox sama, piksel ~sama) — kalau
tidak cocok, path/rasterizer salah, jangan tulis repeat-once.

Jalankan: python3 scripts/make-repeat-one-icon.py
Cek:     python3 scripts/make-repeat-one-icon.py --check
"""
import math
import re
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "icons"

# Phosphor repeat FILL (tanpa "1") — validasi vs icon-repeat.alpha.
REPEAT = (
    "M24 128a72.08 72.08 0 0 1 72-72h96V40a8 8 0 0 1 13.66-5.66l24 24"
    "a8 8 0 0 1 0 11.32l-24 24A8 8 0 0 1 192 88V72H96a56.06 56.06 0 0 0"
    "-56 56a8 8 0 0 1-16 0m200-8a8 8 0 0 0-8 8a56.06 56.06 0 0 1-56 56"
    "H64v-16a8 8 0 0 0-13.66-5.66l-24 24a8 8 0 0 0 0 11.32l24 24"
    "A8 8 0 0 0 64 216v-16h96a72.08 72.08 0 0 0 72-72a8 8 0 0 0-8-8"
)

# Phosphor repeat-once FILL = repeat + angka "1" polos di tengah.
REPEAT_ONCE = REPEAT + (
    "m-88 40a8 8 0 0 0 8-8v-48a8 8 0 0 0-11.58-7.16l-16 8"
    "a8 8 0 1 0 7.16 14.31l4.42-2.21V152a8 8 0 0 0 8 8"
)

TOKEN = re.compile(r"[MmLlHhVvAaZz]|-?\d*\.?\d+(?:e-?\d+)?")


def parse(d):
    """Path -> list subpath, tiap subpath list titik (x, y) 256-grid."""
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
            for k in range(0, len(nums), 2):
                nx, ny = nums[k], nums[k + 1]
                if cmd == "m":
                    nx, ny = cx + nx, cy + ny
                if cur:
                    subs.append(cur)
                cur = [(nx, ny)]
                start = (nx, ny)
                cx, cy = nx, ny
                cmd = "l" if cmd == "m" else "L"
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
                rx, ry, _rot, large, sweep, dx, dy = nums[k : k + 7]
                ex = cx + dx if cmd == "a" else dx
                ey = cy + dy if cmd == "a" else dy
                cur.extend(arc_points(cx, cy, ex, ey, rx, ry, large, sweep))
                cx, cy = ex, ey
        else:
            raise ValueError(f"perintah tak dikenal: {cmd}")
    if cur:
        subs.append(cur)
    return subs


def arc_points(x1, y1, x2, y2, rx, ry, large, sweep):
    """Busur elips SVG -> titik-titik (parametrisasi pusat, spek SVG)."""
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


def raster(d, ss=4, size=96):
    subs = parse(d)
    big = Image.new("L", (256 * ss, 256 * ss), 0)
    dr = ImageDraw.Draw(big)
    for poly in subs:
        pts = [(x * ss, y * ss) for x, y in poly]
        dr.polygon(pts, fill=255)
    return big.resize((size, size), Image.BOX)


def arr(img):
    return np.frombuffer(img.tobytes(), dtype=np.uint8).reshape(96, 96)


def bbox(a):
    ys, xs = np.where(a > 40)
    return (int(xs.min()), int(ys.min()),
            int(xs.max() - xs.min() + 1), int(ys.max() - ys.min() + 1))


def check():
    # 1. Validasi pipeline: repeat hasil raster vs mask yang sudah ada.
    old = np.frombuffer((OUT / "icon-repeat.alpha").read_bytes(),
                        dtype=np.uint8).reshape(96, 96)
    rep = arr(raster(REPEAT))
    bb_old, bb_rep = bbox(old), bbox(rep)
    assert all(abs(a - b) <= 1 for a, b in zip(bb_old, bb_rep)), \
        (bb_old, bb_rep)
    diff = np.abs(old.astype(int) - rep.astype(int))
    frac = float((diff > 40).mean())
    print(f"repeat: bbox lama {bb_old} vs raster {bb_rep}, "
          f"piksel beda>40: {frac:.4f}")
    assert frac < 0.02, "raster repeat tidak cocok mask lama — path salah?"
    # 2. repeat-once: bbox sama kayak repeat, "1" di tengah.
    once = arr(raster(REPEAT_ONCE))
    bb_once = bbox(once)
    print(f"repeat-once: bbox {bb_once}")
    assert all(abs(a - b) <= 1 for a, b in zip(bb_old, bb_once)), \
        (bb_old, bb_once)
    extra = (once.astype(int) - rep.astype(int)) > 40
    ys, xs = np.where(extra)
    assert len(xs) > 50, "tidak ada tambahan '1'"
    # tambahan HANYA di kotak tengah (x 40-56, y 34-62 grid 96)
    assert xs.min() >= 40 and xs.max() <= 56, (xs.min(), xs.max())
    assert ys.min() >= 34 and ys.max() <= 62, (ys.min(), ys.max())
    cx, cy = float(xs.mean()), float(ys.mean())
    print(f"'1': {len(xs)} px, centroid ({cx:.1f}, {cy:.1f}), "
          f"x {xs.min()}-{xs.max()}, y {ys.min()}-{ys.max()}")
    assert abs(cx - 48) <= 3 and abs(cy - 48) <= 3, "angka 1 tidak di tengah"
    # 3. nol lingkaran: repeat-once tidak menambah apa pun di luar
    # kotak tengah + panah (sudah dijamin poin 2: extra cuma di tengah).
    print("check OK: repeat cocok mask lama; repeat-once = repeat + "
          "'1' polos di tengah, tanpa lingkaran")
    return once


def main():
    check_only = "--check" in sys.argv
    once = check()
    if not check_only:
        path = OUT / "icon-repeat-once.alpha"
        img = Image.fromarray(once.astype(np.uint8), "L")
        path.write_bytes(img.tobytes())
        print(f"tulis {path} ({len(img.tobytes())} byte)")


if __name__ == "__main__":
    main()
