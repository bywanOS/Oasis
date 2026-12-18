#!/usr/bin/env python3
"""Mock frame animasi hover Lucide batch 13 W2 (Oasis).

MOCK — BUKAN render Direct2D (Wine tidak ada di VM).
Membaca mask alpha ASLI assets/icons/icon-*.alpha (96x96)
dan menerapkan transform hover dari definisi situs (dokumen W1)
dengan matematika yang SAMA PERSIS kayak src/lib.rs
(hover_keyframes, hover_spring, icon_hover_xform):
- keyframe linear / easeInOutCubic per segmen,
- spring underdamped analitik,
- durasi/settle yang sama.

Perbedaan penyajian vs kode (dinyatakan jujur di laporan):
- Ikon dirender 4x (112px dari 28px situs); geser dx/dy ikut
  diskala 4x supaya gerakannya proporsional dan kelihatan
  (di app, 2px pada ikon 20px = 10%; di mock, 8px pada 112px
  = 7% — sama kayak situs 2px/28px). Derajat putar dan skala
  TIDAK diskala (sama persis dengan kode).
- Warna: TURQ tema default (62,214,197), BG (1,9,12).
- Garis bantu: salib tipis di tengah sel (pusat bbox) supaya
  rotasi/geser kebaca.

Keluar: docs/batch56-fix13/mock-hover-keyframes.png dan
docs/batch56-fix13/mock-hover-springs.png.
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

DOCDIR = os.path.dirname(os.path.abspath(__file__))
# Script tinggal di docs/batch56-fix13/, repo root = dua tingkat di atas.
REPO = os.path.dirname(os.path.dirname(DOCDIR))
ASSETS = os.path.join(REPO, "assets", "icons")
OUT = DOCDIR

TURQ = (62, 214, 197)
SAND = (242, 192, 120)
BG = (1, 9, 12)
PANEL = (4, 20, 27)
GRID = (30, 60, 70)
LABEL = (200, 220, 220)
DIM = (120, 150, 155)

# Bbox (bx, by, bw, bh) verbatim src/app/mod.rs icon_bbox.
BBOX = {
    "play": (24.0, 12.0, 56.0, 72.0),
    "heart": (4.0, 8.0, 89.0, 81.0),
    "settings": (7.0, 4.0, 82.0, 89.0),
    "search": (8.0, 8.0, 81.0, 81.0),
    "chevron-down": (20.0, 32.0, 57.0, 33.0),
    "moon": (8.0, 8.0, 81.0, 80.0),
    "folder-open": (4.0, 8.0, 88.0, 77.0),
    "compass": (4.0, 4.0, 89.0, 89.0),
    "plus": (16.0, 16.0, 65.0, 65.0),
    "check": (12.0, 20.0, 73.0, 53.0),
    "download": (8.0, 8.0, 81.0, 81.0),
    "arrow-left": (16.0, 16.0, 65.0, 65.0),
    "maximize": (8.0, 8.0, 81.0, 81.0),
}


def ease_in_out_cubic(t):
    t = min(1.0, max(0.0, t))
    if t < 0.5:
        return 4.0 * t * t * t
    return 1.0 - (-2.0 * t + 2.0) ** 3 / 2.0


def keyframes(times, values, t, ease):
    t = min(1.0, max(0.0, t))
    if t <= times[0]:
        return values[0]
    for i in range(1, len(times)):
        if t <= times[i]:
            span = max(times[i] - times[i - 1], 1e-9)
            u = (t - times[i - 1]) / span
            if ease:
                u = ease_in_out_cubic(u)
            return values[i - 1] + (values[i] - values[i - 1]) * u
    return values[-1]


def spring(t_sec, k, c, m=1.0):
    t_sec = max(0.0, t_sec)
    w = math.sqrt(k / m)
    if w <= 0:
        return 1.0
    z = c / (2.0 * math.sqrt(k * m))
    if z >= 1.0:
        return 1.0 - math.exp(-w * t_sec)
    wd = w * math.sqrt(1.0 - z * z)
    env = math.exp(-z * w * t_sec)
    osc = math.cos(wd * t_sec) + (z / math.sqrt(1.0 - z * z)) * math.sin(wd * t_sec)
    return 1.0 - env * osc


def settle_ms(k, c, m=1.0):
    w = math.sqrt(k / m)
    z = c / (2.0 * math.sqrt(k * m))
    return min(3000, max(100, round(math.log(100) / (z * w) * 1000)))


def xform(name, elapsed_ms):
    """Cerminan Python dari oasis::icon_hover_xform (hovered=true).
    Kembalian: (dx, dy, rot_deg, scale, opacity) atau None."""
    dur = {
        "play": 500, "heart": 1350, "settings": settle_ms(50, 10),
        "search": 1000, "chevron-down": 500, "moon": 1200,
        "folder-open": 600, "compass": settle_ms(120, 15),
        "check": 400, "download": settle_ms(200, 10),
        "arrow-left": 400, "maximize": settle_ms(250, 25),
        "plus": settle_ms(100, 15),
    }[name]
    springs = {"settings", "plus", "compass", "download", "maximize"}
    if elapsed_ms >= dur and name not in springs:
        return None
    t = elapsed_ms / dur
    xf = [0.0, 0.0, 0.0, 1.0, 1.0]
    if name == "play":
        ts = [0.0, 0.2, 0.5, 1.0]
        xf[0] = keyframes(ts, [0.0, -1.0, 2.0, 0.0], t, False)
        xf[2] = keyframes(ts, [0.0, -10.0, 0.0, 0.0], t, False)
    elif name == "heart":
        cyc = (elapsed_ms % 450) / 450.0
        xf[3] = keyframes([0.0, 0.5, 1.0], [1.0, 1.08, 1.0], cyc, False)
    elif name == "settings":
        xf[2] = 180.0 * spring(elapsed_ms / 1000.0, 50, 10)
    elif name == "search":
        ts = [0.0, 1 / 3, 2 / 3, 1.0]
        xf[0] = keyframes(ts, [0.0, 0.0, -3.0, 0.0], t, False)
        xf[1] = keyframes(ts, [0.0, -4.0, 0.0, 0.0], t, False)
    elif name == "chevron-down":
        xf[1] = keyframes([0.0, 0.4, 1.0], [0.0, 2.0, 0.0], t, False)
    elif name == "moon":
        ts = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0]
        xf[2] = keyframes(ts, [0.0, -10.0, 10.0, -5.0, 5.0, 0.0], t, True)
    elif name == "folder-open":
        ts = [0.0, 0.25, 0.5, 0.75, 1.0]
        xf[2] = keyframes(ts, [0.0, -8.0, 6.0, -4.0, 0.0], t, True)
    elif name == "compass":
        xf[2] = 360.0 * spring(elapsed_ms / 1000.0, 120, 15)
    elif name == "plus":
        xf[2] = 180.0 * spring(elapsed_ms / 1000.0, 100, 15)
    elif name == "check":
        e = ease_in_out_cubic(t)
        xf[3] = 0.5 + 0.5 * e
        xf[4] = e
    elif name == "download":
        xf[1] = 2.0 * spring(elapsed_ms / 1000.0, 200, 10)
    elif name == "arrow-left":
        xf[0] = keyframes([0.0, 0.5, 1.0], [0.0, 3.0, 0.0], t, False)
    elif name == "maximize":
        xf[3] = 1.0 + 0.08 * spring(elapsed_ms / 1000.0, 250, 25)
    if xf == [0.0, 0.0, 0.0, 1.0, 1.0]:
        return None
    return tuple(xf)


def load_mask(name):
    with open(os.path.join(ASSETS, f"icon-{name}.alpha"), "rb") as f:
        return f.read()


def render_frame(name, elapsed_ms, cell, scale_render=4.0, color=TURQ):
    """Satu frame mock: sel cell x cell, ikon 28px * scale_render."""
    img = Image.new("RGBA", (cell, cell), PANEL + (255,))
    d = ImageDraw.Draw(img)
    cx = cy = cell // 2
    # Salib pusat bbox (garis bantu).
    d.line([(cx - 12, cy), (cx + 12, cy)], fill=GRID + (255,), width=1)
    d.line([(cx, cy - 12), (cx, cy + 12)], fill=GRID + (255,), width=1)
    mask = load_mask(name)
    bx, by, bw, bh = BBOX[name]
    size = 28.0 * scale_render  # 112px
    scale = size * 0.84 / max(bw, bh)
    xf = xform(name, elapsed_ms)
    dx = dy = rot = 0.0
    sx = sy = 1.0
    op = 1.0
    if xf is not None:
        dx, dy, rot, s, op = xf
        sx = sy = s
        dx *= scale_render
        dy *= scale_render
    # Mask -> RGBA tint, ukuran gambar penuh 96*scale*sx.
    base = Image.new("RGBA", (96, 96), (0, 0, 0, 0))
    px = base.load()
    for yy in range(96):
        for xx in range(96):
            a = mask[yy * 96 + xx]
            if a:
                px[xx, yy] = (color[0], color[1], color[2], a)
    w = max(1, round(96 * scale * sx))
    h = max(1, round(96 * scale * sy))
    base = base.resize((w, h), Image.LANCZOS)
    if rot != 0.0:
        # PIL rotate (+) = berlawanan jarum jam; D2D (+) = searah.
        base = base.rotate(-rot, resample=Image.BICUBIC, center=(w / 2, h / 2))
    if op < 1.0:
        r, g, b, a = base.split()
        a = a.point(lambda v: round(v * op))
        base = Image.merge("RGBA", (r, g, b, a))
    # Pusat bbox -> (cx, cy): offset kiri/atas dari pusat bbox.
    left = round(cx - (bx + bw / 2.0) * scale * sx + dx)
    top = round(cy - (by + bh / 2.0) * scale * sy + dy)
    img.alpha_composite(base, (left, top))
    return img


def sheet(rows, title, subtitle, path):
    """rows: [(nama_ikon, [(t_ms, label), ...]), ...]"""
    cell = 150
    label_w = 190
    ncols = max(len(frames) for _, frames in rows)
    W = label_w + ncols * cell + 16
    H = 96 + len(rows) * cell + 16
    img = Image.new("RGBA", (W, H), BG + (255,))
    d = ImageDraw.Draw(img)
    try:
        font_big = ImageFont.truetype("DejaVuSans-Bold.ttf", 22)
        font = ImageFont.truetype("DejaVuSans.ttf", 15)
        font_small = ImageFont.truetype("DejaVuSans.ttf", 13)
    except OSError:
        font_big = font = font_small = ImageFont.load_default()
    d.text((16, 14), title, fill=LABEL + (255,), font=font_big)
    d.text((16, 46), subtitle, fill=DIM + (255,), font=font_small)
    d.text((16, 68), "MOCK — bukan render Direct2D (Wine tidak ada di VM). Mask asli assets/icons, matematika = src/lib.rs.",
           fill=(255, 190, 90, 255), font=font_small)
    for ri, (name, frames) in enumerate(rows):
        y0 = 96 + ri * cell
        d.text((16, y0 + cell // 2 - 10), name, fill=LABEL + (255,), font=font)
        for ci, (t, lab) in enumerate(frames):
            x0 = label_w + ci * cell
            # Frame dikecilkan (cell-36) supaya 2 baris label
            # muat di bawahnya tanpa menimpa garis sel.
            frame = render_frame(name, t, cell - 36)
            img.alpha_composite(frame, (x0 + 6, y0 + 6))
            d.rectangle([x0 + 6, y0 + 6, x0 + cell - 6, y0 + cell - 34],
                        outline=GRID + (255,), width=1)
            lines = lab.split("\n")
            d.text((x0 + 10, y0 + cell - 28), lines[0], fill=DIM + (255,), font=font_small)
            if len(lines) > 1:
                d.text((x0 + 10, y0 + cell - 14), lines[1], fill=DIM + (255,), font=font_small)
    img.convert("RGB").save(path)
    print("tulis", path, img.size)


def main():
    keyframes_rows = [
        ("play", [(0, "t=0"), (100, "t=100ms\nx=-1 rot=-10"),
                  (250, "t=250ms\nx=+2 rot=0"), (500, "t=500ms\nkembali")]),
        ("heart", [(0, "t=0"), (225, "t=225ms\nscale 1.08"),
                   (675, "t=675ms\nputaran 2"), (1350, "t=1350ms\nselesai (3x)")]),
        ("search", [(0, "t=0"), (500, "t=500ms\nx=-1.5 y=-2"),
                    (1000, "t=1000ms\nkembali")]),
        ("chevron-down", [(0, "t=0"), (200, "t=200ms\ny=+2"),
                          (500, "t=500ms\nkembali")]),
        ("moon", [(0, "t=0"), (300, "t=300ms\nrot ~-8.8"),
                  (600, "t=600ms\nrot +2.5"), (1200, "t=1200ms\nkembali")]),
        ("folder-open", [(0, "t=0"), (150, "t=150ms\nrot -8"),
                         (300, "t=300ms\nrot +6"), (600, "t=600ms\nkembali")]),
        ("check", [(0, "t=0\nscale .5 op 0"), (200, "t=200ms\nscale .75"),
                   (400, "t=400ms\npenuh")]),
        ("arrow-left", [(0, "t=0"), (200, "t=200ms\nx=+3 (adaptasi)"),
                        (400, "t=400ms\nkembali")]),
    ]
    spring_rows = [
        ("settings", [(0, "t=0"), (300, "t=300ms\nrot ~137"),
                      (600, "t=600ms\nrot ~188"), (921, "t=921ms\nrot 180 TAHAN")]),
        ("plus", [(0, "t=0"), (300, "t=300ms\nrot ~168"),
                  (614, "t=614ms\nrot 180 TAHAN")]),
        ("compass", [(0, "t=0"), (300, "t=300ms\nrot ~364"),
                     (614, "t=614ms\nrot 360 TAHAN")]),
        ("download", [(0, "t=0"), (460, "t=460ms\ny ~+1.8"),
                      (921, "t=921ms\ny +2 TAHAN")]),
        ("maximize", [(0, "t=0"), (184, "t=184ms\nscale ~1.07"),
                      (368, "t=368ms\nscale 1.08 TAHAN")]),
    ]
    sheet(keyframes_rows, "Batch 13 W2 — hover keyframe (jalan sekali)",
          "play / heart / search / chevron-down / moon / folder-open / check / arrow-left",
          os.path.join(OUT, "mock-hover-keyframes.png"))
    sheet(spring_rows, "Batch 13 W2 — hover spring (tahan selama hover)",
          "settings / plus / compass / download (adaptasi) / maximize (adaptasi)",
          os.path.join(OUT, "mock-hover-springs.png"))


if __name__ == "__main__":
    main()
