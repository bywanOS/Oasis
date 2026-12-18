#!/usr/bin/env python3
"""Mock frame animasi ikon Lucide — Oasis fix batch 11 W2.

MOCK, BUKAN SCREENSHOT: Wine tidak ada di VM, jadi frame ini
digambar dari mask Lucide ASLI (assets/icons/*.alpha, 96x96)
dengan RUMUS YANG SAMA PERSIS kayak src/lib.rs
(icon_morph / icon_pop / icon_flip + ease_in_out_cubic) dan
normalisasi optik bbox yang sama kayak draw.rs::icon_at.
Yang dibuktikan mock ini: geometri + alpha + timing tiap frame
— BUKAN render Direct2D (interpolasi bitmap D2D vs PIL bisa
beda 1-2px di tepi).

Frame:
  play-morph : play -> pause, 250ms, t = 0/100/200/300ms
  heart-pop  : outline -> fill pasir, 300ms, t = 0/100/200/300ms
  mode-flip  : repeat -> shuffle, 220ms, t = 0/73/147/220ms
  nav-pop    : house TURQ, 250ms, t = 0/83/167/250ms

Palet = tema gelap Oasis (src/app/mod.rs pal(0)):
  BG #01090C, PANEL #04141B, CARD #09222C, TURQ #3ED6C5,
  SAND #F2C078, INK #F4EFE6, DIM #90B5C1.

Jalankan dari repo root: python3 docs/batch56-fix11/make-preview-w2.py
Keluar: 4 PNG di docs/batch56-fix11/ + cek-piksel di stdout.
"""
import math
import os
import sys

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
ICONS = os.path.join(ROOT, "assets", "icons")
OUT = os.path.join(ROOT, "docs", "batch56-fix11")

# --- palet tema gelap Oasis (pal(0), src/app/mod.rs) ---
BG = (1, 9, 12)
PANEL = (4, 20, 27)
CARD = (9, 34, 44)
TURQ = (62, 214, 197)
SAND = (242, 192, 120)
INK = (244, 239, 230)
DIM = (144, 181, 193)

# --- bbox terukur icon_bbox (src/app/mod.rs), alpha>40 ---
BBOX = {
    "play": (24.0, 12.0, 56.0, 72.0),
    "pause": (24.0, 16.0, 49.0, 65.0),
    "heart-outline": (4.0, 8.0, 89.0, 81.0),
    "heart-fill": (8.0, 12.0, 81.0, 72.0),
    "repeat": (8.0, 4.0, 81.0, 89.0),
    "shuffle": (4.0, 4.0, 89.0, 89.0),
    "house": (8.0, 4.0, 81.0, 85.0),
}


# --- rumus MURNI, cerminan src/lib.rs (jangan diubah sepihak) ---
def ease_in_out_cubic(t):
    t = min(1.0, max(0.0, t))
    if t < 0.5:
        return 4.0 * t * t * t
    return 1.0 - (-2.0 * t + 2.0) ** 3 / 2.0


def icon_morph(t):
    """(alpha_dari, alpha_ke, scale_x_dari, scale_x_ke)."""
    e = ease_in_out_cubic(t)
    return (1.0 - e, e, 1.0 - 0.8 * e, 0.2 + 0.8 * e)


def icon_pop(t, peak):
    """(scale, show_to)."""
    t = min(1.0, max(0.0, t))
    return (1.0 + peak * math.sin(math.pi * t), t >= 0.5)


def icon_flip(t):
    """(scale, show_to)."""
    t = min(1.0, max(0.0, t))
    return (1.0 - 0.45 * math.sin(math.pi * t), t >= 0.5)


def load_mask(name):
    with open(os.path.join(ICONS, f"icon-{name}.alpha"), "rb") as f:
        data = f.read()
    assert len(data) == 96 * 96, f"{name}: {len(data)} byte, bukan 96x96"
    return Image.frombytes("L", (96, 96), data)


def render_icon(name, color, disp, sx=1.0, sy=1.0, opacity=1.0):
    """Satu ikon: mask Lucide -> layer RGBA, normalisasi optik
    bbox persis draw.rs::icon_at (dimensi terbesar -> 0.84*disp,
    pusat bbox di tengah layer). Layer dikembalikan ukuran
    disp x disp (transparan di luar ikon)."""
    mask = load_mask(name)
    bx, by, bw, bh = BBOX[name]
    scale = disp * 0.84 / max(bw, bh)
    w = max(1, round(96 * scale * sx))
    h = max(1, round(96 * scale * sy))
    m = mask.resize((w, h), Image.BILINEAR)
    layer = Image.new("RGBA", (disp, disp), (0, 0, 0, 0))
    # Offset supaya pusat bbox mendarat di tengah layer.
    ox = round(disp / 2 - (bx + bw / 2.0) * scale * sx)
    oy = round(disp / 2 - (by + bh / 2.0) * scale * sy)
    tint = Image.new("RGBA", (w, h), color + (255,))
    a = m.point(lambda v: round(v * opacity))
    layer.paste(tint, (ox, oy), a)
    return layer


def font(size):
    for p in (
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    ):
        if os.path.exists(p):
            try:
                return ImageFont.truetype(p, size)
            except OSError:
                pass
    return ImageFont.load_default()


def sheet(title, subtitle, frames, fname):
    """frames: list (layer_rgba, [label...]). 4 sel sebaris."""
    cell = 220
    pad = 24
    title_h = 64
    w = pad * 2 + cell * 4 + 16 * 3
    h = title_h + pad + cell + 8
    img = Image.new("RGB", (w, h), PANEL)
    d = ImageDraw.Draw(img)
    d.text((pad, 14), title, font=font(22), fill=INK)
    d.text((pad, 42), subtitle, font=font(13), fill=DIM)
    for i, (layer, labels) in enumerate(frames):
        x = pad + i * (cell + 16)
        y = title_h
        d.rounded_rectangle([x, y, x + cell, y + cell], radius=14, fill=CARD)
        img.paste(layer, (x + (cell - layer.width) // 2, y + 10), layer)
        n = len(labels)
        for j, lab in enumerate(labels):
            # Baris label ditumpuk dari bawah sel (12px + 22px/baris).
            ly = y + cell - 12 - 22 * (n - j)
            col = INK if j == 0 else DIM
            d.text((x + 12, ly), lab, font=font(12), fill=col)
    path = os.path.join(OUT, fname)
    img.save(path)
    return path


def px_diff(im1, im2):
    d = 0
    p1 = im1.convert("RGB").tobytes()
    p2 = im2.convert("RGB").tobytes()
    for i in range(0, len(p1), 3):
        if p1[i:i + 3] != p2[i:i + 3]:
            d += 1
    return d


def main():
    os.makedirs(OUT, exist_ok=True)
    disp = 150
    checks = []

    # --- 1. play -> pause morph, 250ms ---
    frames, layers = [], []
    for ms in (0, 100, 200, 300):
        t = min(1.0, ms / 250.0)
        fa, ta, fsx, tsx = icon_morph(t)
        base = Image.new("RGBA", (disp, disp), (0, 0, 0, 0))
        base.alpha_composite(render_icon("play", INK, disp, sx=fsx, opacity=fa))
        base.alpha_composite(render_icon("pause", INK, disp, sx=tsx, opacity=ta))
        layers.append(base)
        frames.append((
            base,
            [f"t={ms}ms  (progress {t:.2f})",
             f"play  a={fa:.2f}  sx={fsx:.2f}",
             f"pause a={ta:.2f}  sx={tsx:.2f}"],
        ))
    p = sheet(
        "Play -> Pause morph (250ms)",
        "MOCK — mask Lucide SOLID asli + icon_morph (crossfade + jepit-X). BUKAN screenshot.",
        frames, "preview-w2-play-morph.png",
    )
    checks.append(("play morph f0 vs f2 beda piksel", px_diff(layers[0], layers[2]) > 500))
    checks.append(("play morph f3 = pause penuh (f0 vs f3)", px_diff(layers[0], layers[3]) > 500))
    print("tulis", p)

    # --- 2. heart pop, 300ms ---
    frames, layers = [], []
    for ms in (0, 100, 200, 300):
        t = min(1.0, ms / 300.0)
        s, show_to = icon_pop(t, 0.30)
        name, col = ("heart-fill", SAND) if show_to else ("heart-outline", INK)
        layer = render_icon(name, col, disp, sx=s, sy=s)
        layers.append(layer)
        frames.append((
            layer,
            [f"t={ms}ms  (progress {t:.2f})",
             f"scale={s:.2f}  glyph={'fill pasir' if show_to else 'outline'}"],
        ))
    p = sheet(
        "Heart pop — like (300ms)",
        "MOCK — mask Lucide asli + icon_pop (1 -> 1,30 -> 1, tukar di puncak). BUKAN screenshot.",
        frames, "preview-w2-heart-pop.png",
    )
    checks.append(("heart pop tengah membesar (f1 vs f0)", px_diff(layers[0], layers[1]) > 200))
    checks.append(("heart pop akhir = fill pasir (f0 vs f3)", px_diff(layers[0], layers[3]) > 500))
    print("tulis", p)

    # --- 3. mode flip repeat -> shuffle, 220ms ---
    frames, layers = [], []
    for ms in (0, 73, 147, 220):
        t = min(1.0, ms / 220.0)
        s, show_to = icon_flip(t)
        name = "shuffle" if show_to else "repeat"
        layer = render_icon(name, TURQ, disp, sx=s, sy=s)
        layers.append(layer)
        frames.append((
            layer,
            [f"t={ms}ms  (progress {t:.2f})",
             f"scale={s:.2f}  glyph={'shuffle' if show_to else 'repeat'}"],
        ))
    p = sheet(
        "Mode flip — Off -> Shuffle (220ms)",
        "MOCK — mask Lucide asli + icon_flip (menciut 0,55 di tengah, tukar di tengah). BUKAN screenshot.",
        frames, "preview-w2-mode-flip.png",
    )
    checks.append(("mode flip tengah menciut (f1 vs f0)", px_diff(layers[0], layers[1]) > 200))
    checks.append(("mode flip akhir = shuffle (f0 vs f3)", px_diff(layers[0], layers[3]) > 500))
    print("tulis", p)

    # --- 4. nav pop house, 250ms ---
    frames, layers = [], []
    for ms in (0, 83, 167, 250):
        t = min(1.0, ms / 250.0)
        s, _ = icon_pop(t, 0.18)
        layer = render_icon("house", TURQ, disp, sx=s, sy=s)
        layers.append(layer)
        frames.append((
            layer,
            [f"t={ms}ms  (progress {t:.2f})",
             f"scale={s:.2f}  (puncak 1,18)"],
        ))
    p = sheet(
        "Nav aktif pop — Home (250ms)",
        "MOCK — mask Lucide asli + icon_pop peak 0,18. BUKAN screenshot.",
        frames, "preview-w2-nav-pop.png",
    )
    checks.append(("nav pop tengah membesar (f1 vs f0)", px_diff(layers[0], layers[1]) > 100))
    checks.append(("nav pop akhir = skala 1 lagi (f0 vs f3 ~sama)", px_diff(layers[0], layers[3]) < 50))
    print("tulis", p)

    # --- cek rumus cermin Rust (harus sama dengan tes unit lib.rs) ---
    assert icon_morph(0.0) == (1.0, 0.0, 1.0, 0.2)
    fa, ta, fsx, tsx = icon_morph(0.5)
    assert abs(fa - 0.5) < 1e-9 and abs(fsx - 0.6) < 1e-9, (fa, fsx)
    s, to = icon_pop(0.5, 0.30)
    assert abs(s - 1.3) < 1e-9 and to is True
    s, to = icon_flip(0.5)
    assert abs(s - 0.55) < 1e-9 and to is True
    print("cek rumus (cermin tes unit Rust): LULUS")

    failed = [c for c, ok in checks if not ok]
    for c, ok in checks:
        print(("LULUS  " if ok else "GAGAL  ") + c)
    if failed:
        print("CEK PIKSEL GAGAL:", failed)
        sys.exit(1)
    print("semua cek piksel: LULUS")


if __name__ == "__main__":
    main()
