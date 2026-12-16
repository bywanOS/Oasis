#!/usr/bin/env python3
"""Mock frame-by-frame gerakan strip batch 7 — Oasis 0.1.56 fix batch 7.

Geometri DIHITUNG dari kode (bukan karangan), state S1 window 1312x801:
  - draw_main: main_x = 192, NP 280 -> konten w = 832 (draw.rs, lib.rs)
  - strip view: x+PAD .. x+w-PAD = 208 .. 1008 (lebar 800)
  - R2-a strip_card_w(800, 4) = (800-48-12-3*12)/4 = 176, step = 188
  - R3-a/b: 600 ms easeInOutCubic; R3-c: chevron = 1 kartu (188 px)
  - peel: strip_card_reveal -> alpha = 0.45 + 0.55*frac
  - label: peel_label_alpha, 0 di frac<0.45, penuh di frac>=0.80
  - parallax shift = 0 (chevron/wheel: drag_dx = 0, cuma drag yang
    punya parallax +-20) — cover TIDAK bergeser di frame ini.

Satu gerakan chevron kanan: scroll 0 -> 188 (1 kartu), 600 ms.
Frame: t=0 (scroll 0), t=300 (scroll 94, easeInOut(0.5)=0.5),
t=600 (scroll 188). Plus frame DIAM (scroll 0, peek 48 px) dan
panel List lama (grid 2x4) vs baru (strip).

Output: strip-fix7-frames.svg (+ .png via rsvg-convert).
"""
import math

# --- konstanta dari kode ---
PAD = 16.0
VIEW_L, VIEW_R = 208.0, 1008.0   # tepi strip, koordinat window
CARD_W = 176.0                   # strip_card_w(800, 4)
STEP = CARD_W + 12.0             # 188
DUR = 600.0

SONGS = [
    ("Negoro Angin", "Denny Caknan"),
    ("Teh Hijau", "Sal Priadi"),
    ("Dunia Yang Nanti", "Sheila On 7"),
    ("All I Want for Christmas", "Mariah Carey"),
    ("Jangan Paksa Rindu", "Raim Laode"),
    ("Yang Terdalam", "Peterpan"),
    ("Bila Kau Tak Disampingku", "Sheila On 7"),
    ("Terbelah Jadi Dua", "Nadin Amizah"),
]

def ease_in_out(t):
    return 4*t**3 if t < 0.5 else 1 - (-2*t + 2)**3 / 2

def reveal(card_left):
    vis = min(card_left + CARD_W, VIEW_R) - max(card_left, VIEW_L)
    vis = max(0.0, min(vis, CARD_W))
    frac = vis / CARD_W
    return vis, 0.45 + 0.55 * frac

def label_alpha(vis):
    frac = max(0.0, min(vis / CARD_W, 1.0))
    t = max(0.0, min((frac - 0.45) / 0.35, 1.0))
    return t * t * (3 - 2 * t)

def strip_cards(scroll):
    """(i, left, vis, alpha, label_a) untuk kartu yang tergambar."""
    out = []
    for i in range(len(SONGS)):
        left = VIEW_L + i * STEP - scroll
        if left + CARD_W < VIEW_L or left > VIEW_R:
            continue
        vis, alpha = reveal(left)
        if vis <= 0:
            continue
        out.append((i, left, vis, alpha, label_alpha(vis)))
    return out

# --- gambar SVG ---
W, H = 1240, 1620
BG, CARD, TURQ, SAND, INK, DIM = "#01090C", "#09222C", "#3ED6C5", "#D9C08A", "#E8F4F2", "#7FA3A0"
parts = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">',
         f'<rect width="{W}" height="{H}" fill="{BG}"/>',
         '<style>text{font-family:monospace}</style>',
         f'<text x="20" y="34" fill="{INK}" font-size="20" font-weight="bold">Oasis 0.1.56 fix batch 7 — mock frame-by-frame strip "Mix lagu" (geometri dari kode, S1 1312x801)</text>',
         f'<text x="20" y="58" fill="{DIM}" font-size="13">view 208..1008 (800 px) · card 176 · step 188 · chevron 1 kartu · 600 ms easeInOutCubic · peek 48 px · shift cover 0 (parallax cuma saat drag)</text>']

def esc(s):
    return s.replace("&", "&amp;")

def draw_strip_panel(ox, oy, pw, title, sub, scroll, show_chevron=None):
    """Panel strip skala 1:1 (lebar 800 -> skala pw/800)."""
    s = pw / 800.0
    ph = int(176 * s) + 96
    parts.append(f'<text x="{ox}" y="{oy}" fill="{TURQ}" font-size="15" font-weight="bold">{esc(title)}</text>')
    parts.append(f'<text x="{ox}" y="{oy+20}" fill="{DIM}" font-size="12">{esc(sub)}</text>')
    y0 = oy + 34
    # viewport
    parts.append(f'<rect x="{ox}" y="{y0}" width="{pw}" height="{176*s}" fill="none" stroke="{DIM}" stroke-width="1" stroke-dasharray="4 3"/>')
    parts.append(f'<text x="{ox}" y="{y0 + 176*s + 16}" fill="{DIM}" font-size="11">tepi kiri 208</text>')
    parts.append(f'<text x="{ox+pw-70}" y="{y0 + 176*s + 16}" fill="{DIM}" font-size="11">tepi kanan 1008</text>')
    for (i, left, vis, alpha, la) in strip_cards(scroll):
        cx = ox + (left - VIEW_L) * s
        cw = CARD_W * s
        ch = 176 * s
        title_s, artist_s = SONGS[i]
        # kartu penuh (rect layout), alpha dari reveal; yang kelihatan
        # cuma irisan viewport karena clip panel (clipPath per kartu)
        cid = f"c{ox}_{oy}_{i}"
        parts.append(f'<clipPath id="{cid}"><rect x="{ox}" y="{y0}" width="{pw}" height="{ch}"/></clipPath>')
        parts.append(f'<g clip-path="url(#{cid})">')
        parts.append(f'<rect x="{cx:.1f}" y="{y0}" width="{cw:.1f}" height="{ch:.1f}" rx="{14*s:.1f}" fill="{CARD}" fill-opacity="{alpha:.2f}" stroke="{TURQ}" stroke-opacity="{0.25*alpha:.2f}"/>')
        # cover = gradasi diagonal sederhana (placeholder cover asli)
        parts.append(f'<rect x="{cx:.1f}" y="{y0}" width="{cw:.1f}" height="{ch:.1f}" rx="{14*s:.1f}" fill="{TURQ}" fill-opacity="{0.18*alpha:.2f}"/>')
        # scrim bawah 56px + label (alpha label_a * alpha)
        parts.append(f'<rect x="{cx:.1f}" y="{y0+ch-56*s:.1f}" width="{cw:.1f}" height="{56*s:.1f}" fill="{BG}" fill-opacity="{0.55*alpha:.2f}"/>')
        if la > 0:
            fs = 12 * s
            parts.append(f'<text x="{cx+10*s:.1f}" y="{y0+ch-34*s:.1f}" fill="{INK}" font-size="{fs:.1f}" font-weight="bold" fill-opacity="{(alpha*la):.2f}">{esc(title_s[:18])}</text>')
            parts.append(f'<text x="{cx+10*s:.1f}" y="{y0+ch-16*s:.1f}" fill="{DIM}" font-size="{11*s:.1f}" fill-opacity="{(alpha*la):.2f}">{esc(artist_s[:18])}</text>')
        # info geometri di atas kartu
        parts.append(f'<text x="{cx+6:.1f}" y="{y0+16:.1f}" fill="{SAND}" font-size="10">#{i+1} {vis:.0f}/{alpha:.2f}/{la:.2f}</text>')
        parts.append('</g>')
    # chevron pill kanan (setinggi kartu, lebar 40) kalau ada
    if show_chevron == "right":
        parts.append(f'<rect x="{ox+pw-40*s:.1f}" y="{y0}" width="{40*s:.1f}" height="{176*s:.1f}" rx="8" fill="{CARD}" fill-opacity="0.85" stroke="{TURQ}" stroke-opacity="0.6"/>')
        parts.append(f'<text x="{ox+pw-20*s:.1f}" y="{y0+88*s+6:.1f}" fill="{INK}" font-size="22" text-anchor="middle">&#8250;</text>')
    if show_chevron == "left":
        parts.append(f'<rect x="{ox}" y="{y0}" width="{40*s:.1f}" height="{176*s:.1f}" rx="8" fill="{CARD}" fill-opacity="0.85" stroke="{TURQ}" stroke-opacity="0.6"/>')
        parts.append(f'<text x="{ox+20*s:.1f}" y="{y0+88*s+6:.1f}" fill="{INK}" font-size="22" text-anchor="middle">&#8249;</text>')
    return ph + 24

# --- Frame 1-3: satu gerakan chevron kanan ---
oy = 84
for (t_ms, label) in [(0, "FRAME 1 — t=0 ms (awal, scroll 0)"),
                      (300, "FRAME 2 — t=300 ms (tengah, scroll 94 = 50% jarak)"),
                      (600, "FRAME 3 — t=600 ms (akhir, scroll 188 = 1 kartu)")]:
    scroll = 188.0 * ease_in_out(t_ms / DUR)
    sub = (f"easeInOutCubic({t_ms/600:.2f}) = {ease_in_out(t_ms/DUR):.2f} · scroll {scroll:.0f} px · "
           f"kartu #5 vis {strip_cards(scroll)[-1][2]:.0f} px" if t_ms != 600 else
           f"easeInOutCubic(1.00) = 1.00 · scroll 188 px · kartu #1 keluar, kartu #6 masuk dari celah (vis 48 px)")
    ph = draw_strip_panel(20, oy, 800, label, sub, scroll, show_chevron="right" if t_ms < 600 else None)
    oy += ph + 8
    if t_ms == 0:
        # garis penjelas peek di frame 1
        parts.append(f'<text x="840" y="{oy-ph+60}" fill="{SAND}" font-size="12">peek: kartu #5</text>')
        parts.append(f'<text x="840" y="{oy-ph+78}" fill="{SAND}" font-size="12">terpotong 48 px,</text>')
        parts.append(f'<text x="840" y="{oy-ph+96}" fill="{SAND}" font-size="12">alpha 0,60,</text>')
        parts.append(f'<text x="840" y="{oy-ph+114}" fill="{SAND}" font-size="12">label hilang</text>')
        parts.append(f'<text x="840" y="{oy-ph+132}" fill="{SAND}" font-size="12">(frac 0,27 &lt; 0,45)</text>')

# --- Frame 4: posisi DIAM ---
oy += 6
ph = draw_strip_panel(20, oy, 800,
    "FRAME 4 — POSISI DIAM sesudah perbaikan (scroll 0, tanpa disentuh)",
    "4 kartu penuh (176 px) + kartu #5 terpotong 48 px di tepi kanan — peek permanen, isyarat strip bisa digeser",
    0.0, show_chevron="right")
oy += ph + 8

# --- Frame 5: List lama vs baru ---
oy += 4
parts.append(f'<text x="20" y="{oy}" fill="{TURQ}" font-size="15" font-weight="bold">FRAME 5 — Mode List LAMA vs BARU untuk "Mix lagu" (8 lagu pertama)</text>')
parts.append(f'<text x="20" y="{oy+20}" fill="{DIM}" font-size="12">LAMA (batch 6, detail_view=0): grid 2 kolom x 4 baris, 394x56 px — statis, tak bisa digeser. BARU (batch 7): strip 1 baris, kartu 176x176, drag/wheel/chevron.</text>')
y0 = oy + 34
# grid lama, skala 0.5: col 394->197, row 56->28
gw, gh = 197, 28
for i in range(8):
    gx = 20 + (i % 2) * (gw + 6)
    gy = y0 + (i // 2) * (gh + 6)
    t, a = SONGS[i]
    parts.append(f'<rect x="{gx}" y="{gy}" width="{gw}" height="{gh}" rx="6" fill="{CARD}"/>')
    parts.append(f'<rect x="{gx+3}" y="{gy+3}" width="22" height="22" rx="4" fill="{TURQ}" fill-opacity="0.35"/>')
    parts.append(f'<text x="{gx+30}" y="{gy+12}" fill="{INK}" font-size="10" font-weight="bold">{esc(t[:22])}</text>')
    parts.append(f'<text x="{gx+30}" y="{gy+23}" fill="{DIM}" font-size="9">{esc(a[:20])}</text>')
parts.append(f'<text x="20" y="{y0+4*gh+3*6+18}" fill="{DIM}" font-size="11">LAMA — grid 2x4 (lebar total 800 px, tinggi 4x56+3x8 = 248 px)</text>')
# strip baru, skala 0.5
bx = 640
for (i, left, vis, alpha, la) in strip_cards(0.0):
    cx = bx + (left - VIEW_L) * 0.5
    parts.append(f'<rect x="{cx:.1f}" y="{y0}" width="{CARD_W*0.5:.1f}" height="{CARD_W*0.5:.1f}" rx="7" fill="{CARD}" fill-opacity="{alpha:.2f}" stroke="{TURQ}" stroke-opacity="0.3"/>')
    parts.append(f'<text x="{cx+4:.1f}" y="{y0+12}" fill="{SAND}" font-size="9">#{i+1}</text>')
parts.append(f'<text x="640" y="{y0+4*gh+3*6+18}" fill="{DIM}" font-size="11">BARU — strip 1 baris (tinggi 176 px, kartu #5 peek 48 px -> 24 px di skala ini)</text>')
parts.append(f'<text x="20" y="{y0+4*gh+3*6+42}" fill="{DIM}" font-size="12">Catatan jujur: mock ini skema geometri (posisi/vis/alpha/label dihitung dari fungsi lib), BUKAN screenshot aplikasi — cover asli, font, dan warna cover tidak digambar.</text>')
parts.append('</svg>')

open("docs/batch56-fix7/strip-fix7-frames.svg", "w").write("\n".join(parts))
print("frames svg written")
# verifikasi angka kunci
for t_ms in (0, 300, 600):
    sc = 188.0 * ease_in_out(t_ms / DUR)
    print(f"t={t_ms} scroll={sc:.1f} cards={[(i, round(l), round(v,1), round(a,2), round(la,2)) for (i,l,v,a,la) in strip_cards(sc)]}")
print("strip_card_w check: (800-48-12-3*12)/4 =", (800-48-12-3*12)/4)
