#!/usr/bin/env python3
"""Mock animasi peel strip 0.1.56 fix batch 4 (MOCK, bukan screenshot live).
Geometri dihitung dari rumus yang SAMA dengan src/lib.rs:
  strip_card_reveal  (vis + alpha 0,45+0,55*frac)
  scrollcraft        (SEBELUM 0.1.54: skala 0,82 + turun 12px di tepi)
  peel_rects         (SESUDAH fix batch 4: rect layout penuh, lebar
                      kelihatan = irisan viewport, cover selebar kartu
                      penuh + parallax, terungkap bukan di-scale)
Token: PAD 16, GAP 12, RADIUS 14, card 180, step 192, view 880.
Frame: scroll 0 / 60 / 120 (tengah-drag, ikut jari per piksel) /
192 (posisi akhir, snap 1 kartu penuh, 300ms easeOutCubic).
Cek di bawah = geometri + piksel mock-nya sendiri, bukan app.
"""
from PIL import Image, ImageDraw, ImageFont

BG = (1, 9, 12)
CARD = (9, 34, 44)
INK = (240, 244, 243)
DIM = (140, 160, 158)
SAND = (242, 192, 120)
RED = (230, 80, 80)
GREEN = (90, 210, 140)
HUES = [(46, 110, 140), (120, 70, 90), (70, 120, 80),
        (150, 110, 50), (90, 80, 150), (60, 140, 120)]

CARD_W = 180.0
GAP = 12.0
STEP = CARD_W + GAP
VL, VR = 60.0, 940.0  # tepi viewport strip di mock
N = 6


def strip_card_reveal(card_left, card_w, vl, vr):
    vis = min(card_left + card_w, vr) - max(card_left, vl)
    vis = max(0.0, min(vis, card_w))
    frac = vis / card_w if card_w > 0 else 0.0
    return vis, 0.45 + 0.55 * frac


def scrollcraft(cx, vl, vr, frac):
    mid = (vl + vr) / 2.0
    half = max((vr - vl) / 2.0, 1.0)
    d = min(abs(cx - mid) / half, 1.0)
    t = max(0.0, min(1.0, (d - 0.55) / 0.45))
    scale = 1.0 - 0.18 * t
    dy = 12.0 * t
    f = max(0.0, min(1.0, frac))
    alpha = (0.45 + 0.55 * f) * (1.0 - 0.35 * t)
    return scale, dy, alpha


def peel_rects(cl, ct, cw, vl, vr, shift):
    vis, alpha = strip_card_reveal(cl, cw, vl, vr)
    return (cl, ct, cl + cw, ct + cw), (cl + shift, ct, cl + cw + shift, ct + cw), vis, alpha


def strip_cover_parallax(drag_dx):
    return max(-16.0, min(16.0, -drag_dx * 0.12))


def blend(fg, bg, a):
    return tuple(round(fg[i] * a + bg[i] * (1 - a)) for i in range(3))


def dark(c, f):
    return tuple(round(v * f) for v in c)


# ---------- cek geometri (dicetak, gagal = assert) ----------
checks = []
for scroll in (0.0, 60.0, 120.0, 192.0):
    shift = strip_cover_parallax(-scroll)  # jari geser kiri sejauh scroll
    for i in range(N):
        cl = VL + i * STEP - scroll
        r, cov, vis, a = peel_rects(cl, 0.0, CARD_W, VL, VR, shift)
        assert abs((r[2] - r[0]) - CARD_W) < 1e-4 and abs((r[3] - r[1]) - CARD_W) < 1e-4, "SESUDAH tinggi/lebar berubah"
        assert abs((cov[2] - cov[0]) - CARD_W) < 1e-4, "SESUDAH cover menyempit"
        assert abs((cov[0] - r[0]) - shift) < 1e-4, "SESUDAH parallax salah"
        if i > 0:
            pl = VL + (i - 1) * STEP - scroll
            assert cl - pl == STEP, "SESUDAH gap berubah"
        # SEBELUM: kartu tepi mengecil + turun (drift yang diperbaiki)
        v2, _ = strip_card_reveal(cl, CARD_W, VL, VR)
        sc, dy, _ = scrollcraft(cl + CARD_W / 2.0, VL, VR, v2 / CARD_W)
        if vis < CARD_W and vis > 0:
            assert sc < 1.0 and dy > 0.0, "SEBELUM tepi harus mengecil+turun"
    checks.append(f"scroll {scroll:>5.0f}: SESUDAH tinggi 180 gap 192 tetap, cover 180+shift {shift:+.1f}")
# angka kunci scroll 120 (tengah-drag): kartu 0 celah kiri 60px
r, cov, vis, a = peel_rects(VL - 120.0, 0.0, CARD_W, VL, VR, strip_cover_parallax(-120.0))
assert vis == 60.0 and abs(a - (0.45 + 0.55 * 60.0 / 180.0)) < 1e-6
checks.append(f"scroll 120: kartu 0 vis {vis:.0f}px alpha {a:.4f} (SESUDAH)")
sc, dy, ab = scrollcraft(VL - 120.0 + 90.0, VL, VR, 60.0 / 180.0)
checks.append(f"scroll 120: SEBELUM kartu 0 skala {sc:.2f} turun {dy:.1f}px tinggi {CARD_W*sc:.1f} alpha {ab:.4f}")

# ---------- gambar ----------
W, H = 1000, 40 + 8 * 236
im = Image.new("RGB", (W, H), BG)
d = ImageDraw.Draw(im, "RGBA")
try:
    f15 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 20)
    f12 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 15)
    f11 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 13)
except Exception:
    f15 = f12 = f11 = ImageFont.load_default()

d.text((24, 10), "Oasis 0.1.56 fix batch 4 — efek slide nyingkap: SEBELUM (ScrollCraft 0.1.54) vs SESUDAH (peel_rects)  (MOCK, bukan screenshot live)",
       font=f11, fill=INK)


def draw_card(layer, cov_r, clip_r, hue, alpha):
    """Cover full-bleed dua-nada (split 60/40) supaya parallax kelihatan.
    Cover digambar di cov_r (selebar kartu + shift) lalu DIPOTONG clip
    kartu clip_r (rounded) — persis push_rounded_clip di draw.rs.
    Judul/artis digambar di clip_r (tidak ikut parallax)."""
    tmp = Image.new("RGBA", layer.size, (0, 0, 0, 0))
    dr = ImageDraw.Draw(tmp, "RGBA")
    x0, y0, x1, y1 = [round(v) for v in cov_r]
    if x1 > x0 and y1 > y0:
        split = x0 + round((x1 - x0) * 0.6)
        dr.rounded_rectangle([x0, y0, x1, y1], radius=14,
                             fill=blend(hue, BG, alpha))
        dr.rectangle([split, y0, x1, y1], fill=blend(dark(hue, 0.55), BG, alpha))
    cx0, cy0, cx1, cy1 = [round(v) for v in clip_r]
    dr.rounded_rectangle([cx0 + 12, cy1 - 52, cx0 + 118, cy1 - 38], radius=3,
                         fill=blend(INK, BG, alpha))
    dr.rounded_rectangle([cx0 + 12, cy1 - 30, cx0 + 82, cy1 - 18], radius=3,
                         fill=blend(DIM, BG, alpha))
    mask = Image.new("L", layer.size, 0)
    md = ImageDraw.Draw(mask)
    md.rounded_rectangle([cx0, cy0, cx1, cy1], radius=14, fill=255)
    layer.paste(tmp, (0, 0), mask)


def panel(y, label, scroll, before):
    d.text((24, y), label, font=f12, fill=INK)
    sy = y + 30
    # garis tepi viewport (tanda batas potong clip strip)
    d.line([(VL, sy - 6), (VL, sy + CARD_W + 6)], fill=DIM, width=1)
    d.line([(VR, sy - 6), (VR, sy + CARD_W + 6)], fill=DIM, width=1)
    shift = strip_cover_parallax(-scroll)
    clip = Image.new("L", (W, H), 0)
    cd = ImageDraw.Draw(clip)
    cd.rectangle([VL, sy, VR, sy + CARD_W], fill=255)
    layer = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    for i in range(N):
        cl = VL + i * STEP - scroll
        if cl + CARD_W < VL or cl > VR:
            continue
        if before:
            vis, _ = strip_card_reveal(cl, CARD_W, VL, VR)
            sc, dy, alpha = scrollcraft(cl + CARD_W / 2.0, VL, VR, vis / CARD_W)
            half = (1.0 - sc) * CARD_W / 2.0
            r = (cl + half, sy + half + dy, cl + CARD_W - half, sy + CARD_W - half + dy)
            # cover = rect r + shift (ikut mengecil -> gepeng konten)
            cov = (r[0] + shift, r[1], r[2] + shift, r[3])
            draw_card(layer, cov, r, HUES[i], alpha)
        else:
            r, cov, vis, alpha = peel_rects(cl, sy, CARD_W, VL, VR, shift)
            draw_card(layer, cov, r, HUES[i], alpha)
    comp = Image.new("RGBA", (W, H), BG + (255,))
    comp.alpha_composite(layer)
    im.paste(comp.convert("RGB"), (0, 0), clip)
    return sy


y = 44
for scroll, tag in ((0.0, "awal"), (60.0, "tengah-drag"), (120.0, "tengah-drag"), (192.0, "akhir (snap)")):
    panel(y, f"SEBELUM — scroll {scroll:.0f} ({tag})", scroll, True)
    y += 236
for scroll, tag in ((0.0, "awal"), (60.0, "tengah-drag"), (120.0, "tengah-drag"), (192.0, "akhir (snap)")):
    panel(y, f"SESUDAH — scroll {scroll:.0f} ({tag})", scroll, False)
    y += 236

out = "/home/hatch/workspace/music-player-bywan/docs/batch56-fix4/mock-fix4-peel.png"
im.save(out)
print("saved", out, im.size)

# ---------- cek piksel (panel SESUDAH scroll 120 vs SEBELUM) ----------
# panel ke-3 SEBELUM di y=44+2*236=516 (strip y 546..726); panel ke-3
# SESUDAH di y=44+6*236=1460 (strip y 1490..1670).
# scroll 120: kartu 0 layout x -60..120 (kelihatan 60..119, vis 60px),
# kartu 1 di 132..312 (gap 12px). SEBELUM kartu 0 mengecil: rect
# -43,8..103,8, atas sy+28,2.
px = im.load()
sy_b, sy_a = 546, 1490
# SESUDAH: kartu 0 nempel tepi atas strip (x=90, y+2 = warna cover)
c_after_top = px[90, sy_a + 2][:3]
# SEBELUM: kartu 0 turun 28,2px -> (90, y+2) masih BG
c_before_top = px[90, sy_b + 2][:3]


def right_edge(sy):
    """Tepi kanan kartu 0 = BG pertama sesudah warna kartu (dari x=100)."""
    seen = False
    for x in range(100, 200):
        if px[x, sy + 90][:3] != BG:
            seen = True
        elif seen:
            return x - 1
    return -1


edge_a = right_edge(sy_a)  # harus 119 (vis 60px: 60..119)
edge_b = right_edge(sy_b)  # harus ~103 (vis ~44px, menyempit karena skala)
print(f"piksel SESUDAH scroll120 kartu0 top (90,y+2): {c_after_top} (harus cover, bukan BG {BG})")
print(f"piksel SEBELUM scroll120 kartu0 top (90,y+2): {c_before_top} (harus BG {BG})")
print(f"piksel SESUDAH kartu0 tepi kanan x: {edge_a} (harus 119-120, vis 60px, PIL inklusif +1)")
print(f"piksel SEBELUM kartu0 tepi kanan x: {edge_b} (harus ~103-104, vis ~44px, menyempit karena skala)")
assert c_after_top != BG, "SESUDAH kartu tepi harus nempel atas strip"
assert c_before_top == BG, "SEBELUM kartu tepi turun, atasnya BG"
assert edge_a in (119, 120), f"SESUDAH vis kartu0 harus 60px (tepi 119-120), dapat {edge_a}"
assert 102 <= edge_b <= 105, f"SEBELUM vis kartu0 harus ~44px (tepi ~103-104), dapat {edge_b}"
print("CEK GEOMETRI:")
for c in checks:
    print(" -", c)
print("CEK PIKSEL: PASS (4/4)")
