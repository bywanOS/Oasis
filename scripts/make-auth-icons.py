#!/usr/bin/env python3
"""Regenerasi mask alpha 96x96 buat ikon auth Oasis (v0.1.41).

Sumber path: Phosphor Icons regular (grid 256x256), MIT — disalin
verbatim dari halaman resmi Phosphor di shadcn.io (dicek 2026-12-13):
- sign-out: https://www.shadcn.io/icon/ph-sign-out
- sign-in:  https://www.shadcn.io/icon/ph-sign-in
Jangan gambar manual: satu makna satu ikon, dan headset DILARANG
buat login/logout (audit v0.1.41) — auth pakai pintu + panah ini.

Format keluar sama seperti mask lain di assets/icons: raw alpha
96x96 (9216 byte), diraster dari path SVG dengan supersample 4x +
box-average — tepi antialias seperti mask Phosphor yang sudah ada
(stroke regular 16/256 = 6px di skala 96).

Jalankan: python3 scripts/make-auth-icons.py
Cek: python3 scripts/make-auth-icons.py --check  (bbox alpha>40)
"""
import math
import re
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "icons"

# Path Phosphor regular v2 (viewBox 0 0 256 256), verbatim.
PATHS = {
    # Pintu kiri + panah keluar ke kanan.
    "sign-out": (
        "M120 216a8 8 0 0 1-8 8H48a8 8 0 0 1-8-8V40a8 8 0 0 1 8-8h64"
        "a8 8 0 0 1 0 16H56v160h56a8 8 0 0 1 8 8"
        "m109.66-93.66l-40-40a8 8 0 0 0-11.32 11.32L204.69 120H112"
        "a8 8 0 0 0 0 16h92.69l-26.35 26.34a8 8 0 0 0 11.32 11.32"
        "l40-40a8 8 0 0 0 0-11.32"
    ),
    # Panah masuk ke kanan + pintu kanan.
    "sign-in": (
        "m141.66 133.66l-40 40a8 8 0 0 1-11.32-11.32L116.69 136H24"
        "a8 8 0 0 1 0-16h92.69L90.34 93.66a8 8 0 0 1 11.32-11.32"
        "l40 40a8 8 0 0 1 0 11.32"
        "M200 32h-64a8 8 0 0 0 0 16h56v160h-56a8 8 0 0 0 0 16h64"
        "a8 8 0 0 0 8-8V40a8 8 0 0 0-8-8"
    ),
}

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


def raster(name, ss=4, size=96):
    subs = parse(PATHS[name])
    big = Image.new("L", (256 * ss, 256 * ss), 0)
    d = ImageDraw.Draw(big)
    for poly in subs:
        pts = [(x * ss, y * ss) for x, y in poly]
        d.polygon(pts, fill=255)
    return big.resize((size, size), Image.BOX)


def bbox(mask):
    a = np.frombuffer(mask.tobytes(), dtype=np.uint8).reshape(96, 96)
    ys, xs = np.where(a > 40)
    return (int(xs.min()), int(ys.min()),
            int(xs.max() - xs.min() + 1), int(ys.max() - ys.min() + 1))


def main():
    check_only = "--check" in sys.argv
    for name in ("sign-out", "sign-in"):
        img = raster(name)
        bb = bbox(img)
        print(f"{name}: bbox alpha>40 (x,y,w,h) = {bb}")
        if not check_only:
            path = OUT / f"icon-{name}.alpha"
            path.write_bytes(img.tobytes())
            print(f"  tulis {path} ({len(img.tobytes())} byte)")


if __name__ == "__main__":
    main()
