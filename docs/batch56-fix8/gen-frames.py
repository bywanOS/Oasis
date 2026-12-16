#!/usr/bin/env python3
"""Mock frame-by-frame gerakan strip batch 8 — Oasis 0.1.56 fix batch 8.

Geometri DIHITUNG dari kode (bukan karangan), state S1 window 1312x801:
  - draw_main: main_x = 192, NP 280 -> konten w = 832 (draw.rs, lib.rs)
  - strip view: x+PAD .. x+w-PAD = 208 .. 1008 (lebar 800)
  - R2 strip_card_w(800, 4) = (800-16-12-3*12)/4 = 184, step = 196
    (batch 7: peek 48 -> card 176, step 188, max 692)
  - R4 rest offset setengah-step: rest 0, 98, 294, 490, 686, max 756
    (total 8 lagu = 8*196-12 = 1556, max = 1556-800 = 756)
  - R1: strip_anim_start_dur kick SetTimer(16) + InvalidateRect —
    frame pertama <=16-32ms (dulu 0-250ms, wheel worst-case 98% lompat)
  - R3-a/b batch 7 dipertahankan: 600 ms easeInOutCubic; chevron =
    1 rest per klik (bukan scroll +- step buta)
  - R5: pill fade ke bg 0,25 selama animasi (glyph ikut diskala)
  - Revisi Mr Wan 2026-12-17 04:15 WIB: pill default bg 0,72 ->
    0,45, glyph 0,90 -> 0,75; hover bg 0,95 -> 0,75, glyph 1,0 tetap
  - peel: strip_card_reveal -> alpha = 0.45 + 0.55*frac
  - label: peel_label_alpha, 0 di frac<0.45, penuh di frac>=0.80
  - parallax shift = 0 (chevron/wheel: drag_dx = 0, cuma drag yang
    punya parallax +-20) — cover TIDAK bergeser di frame ini.

Satu gerakan chevron kanan: scroll 98 -> 294 (1 rest = 1 kartu), 600 ms.
Frame: t=0 (scroll 98, rest), t=300 (scroll 196, easeInOut(0.5)=0.5),
t=600 (scroll 294, rest baru). Plus DIAM baru vs DIAM batch 7 dan
panel perbandingan alpha pill (lama / baru / selama animasi).

Output: strip-fix8-frames.svg (+ .png via rsvg-convert).
"""
import math

# --- konstanta dari kode (batch 8) ---
PAD = 16.0
VIEW_L, VIEW_R = 208.0, 1008.0   # tepi strip, koordinat window
CARD_W = 184.0                   # strip_card_w(800, 4) = (800-16-12-36)/4
STEP = CARD_W + 12.0             # 196
DUR = 600.0
MAX_SCROLL = 756.0               # 8*196-12-800

# --- konstanta batch 7 (pembanding) ---
CARD_W7 = 176.0
STEP7 = CARD_W7 + 12.0           # 188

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

def reveal(card_left, cw=CARD_W):
    vis = min(card_left + cw, VIEW_R) - max(card_left, VIEW_L)
    vis = max(0.0, min(vis, cw))
    frac = vis / cw
    return vis, 0.45 + 0.55 * frac

def label_alpha(vis, cw=CARD_W):
    frac = max(0.0, min(vis / cw, 1.0))
    t = max(0.0, min((frac - 0.45) / 0.35, 1.0))
    return t * t * (3 - 2 * t)

def strip_cards(scroll, cw=CARD_W, step=STEP):
    """(i, left, vis, alpha, label_a) untuk kartu yang tergambar."""
    out = []
    for i in range(len(SONGS)):
        left = VIEW_L + i * step - scroll
        if left + cw < VIEW_L or left > VIEW_R:
            continue
        vis, alpha = reveal(left, cw)
        if vis <= 0:
            continue
        out.append((i, left, vis, alpha, label_alpha(vis, cw)))
    return out

# --- gambar SVG ---
W, H = 1440, 2060
BG, CARD, TURQ, SAND, INK, DIM = "#01090C", "#09222C", "#3ED6C5", "#D9C08A", "#E8F4F2", "#7FA3A0"
PILL_BG = "#050D11"  # (0.02, 0.05, 0.07) kira-kira
parts = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}">',
         f'<rect width="{W}" height="{H}" fill="{BG}"/>',
         '<style>text{font-family:monospace}</style>',
         f'<text x="20" y="34" fill="{INK}" font-size="20" font-weight="bold">Oasis 0.1.56 fix batch 8 — mock frame-by-frame strip "Mix lagu" (geometri dari kode, S1 1312x801)</text>',
         f'<text x="20" y="58" fill="{DIM}" font-size="13">view 208..1008 (800 px) · card 184 · step 196 · rest 0/98/294/490/686/756 · chevron 1 rest/klik · 600 ms easeInOutCubic · lantai celah 16 px · pill 0,45/0,75 (anim 0,25)</text>']

def esc(s):
    return s.replace("&", "&amp;")

def draw_strip_panel(ox, oy, pw, title, sub, scroll, show_pills=None, cw=CARD_W, step=STEP, pill_bg=0.45, pill_ch=0.75):
    """Panel strip skala 1:1 (lebar 800 -> skala pw/800).
    show_pills: None | "right" | "left" | "both" — pill 40px di tepi."""
    s = pw / 800.0
    ph = int(cw * s) + 96
    parts.append(f'<text x="{ox}" y="{oy}" fill="{TURQ}" font-size="15" font-weight="bold">{esc(title)}</text>')
    parts.append(f'<text x="{ox}" y="{oy+20}" fill="{DIM}" font-size="12">{esc(sub)}</text>')
    y0 = oy + 34
    parts.append(f'<rect x="{ox}" y="{y0}" width="{pw}" height="{cw*s}" fill="none" stroke="{DIM}" stroke-width="1" stroke-dasharray="4 3"/>')
    parts.append(f'<text x="{ox}" y="{y0 + cw*s + 16}" fill="{DIM}" font-size="11">tepi kiri 208</text>')
    parts.append(f'<text x="{ox+pw-70}" y="{y0 + cw*s + 16}" fill="{DIM}" font-size="11">tepi kanan 1008</text>')
    for (i, left, vis, alpha, la) in strip_cards(scroll, cw, step):
        cx = ox + (left - VIEW_L) * s
        cwd = cw * s
        ch = cw * s
        title_s, artist_s = SONGS[i]
        cid = f"c{ox}_{oy}_{i}"
        parts.append(f'<clipPath id="{cid}"><rect x="{ox}" y="{y0}" width="{pw}" height="{ch}"/></clipPath>')
        parts.append(f'<g clip-path="url(#{cid})">')
        parts.append(f'<rect x="{cx:.1f}" y="{y0}" width="{cwd:.1f}" height="{ch:.1f}" rx="{14*s:.1f}" fill="{CARD}" fill-opacity="{alpha:.2f}" stroke="{TURQ}" stroke-opacity="{0.25*alpha:.2f}"/>')
        parts.append(f'<rect x="{cx:.1f}" y="{y0}" width="{cwd:.1f}" height="{ch:.1f}" rx="{14*s:.1f}" fill="{TURQ}" fill-opacity="{0.18*alpha:.2f}"/>')
        parts.append(f'<rect x="{cx:.1f}" y="{y0+ch-56*s:.1f}" width="{cwd:.1f}" height="{56*s:.1f}" fill="{BG}" fill-opacity="{0.55*alpha:.2f}"/>')
        if la > 0:
            fs = 12 * s
            parts.append(f'<text x="{cx+10*s:.1f}" y="{y0+ch-34*s:.1f}" fill="{INK}" font-size="{fs:.1f}" font-weight="bold" fill-opacity="{(alpha*la):.2f}">{esc(title_s[:18])}</text>')
            parts.append(f'<text x="{cx+10*s:.1f}" y="{y0+ch-16*s:.1f}" fill="{DIM}" font-size="{11*s:.1f}" fill-opacity="{(alpha*la):.2f}">{esc(artist_s[:18])}</text>')
        parts.append(f'<text x="{cx+6:.1f}" y="{y0+16:.1f}" fill="{SAND}" font-size="10">#{i+1} {vis:.0f}/{alpha:.2f}/{la:.2f}</text>')
        parts.append('</g>')
    # pill chevron (40px, setinggi kartu) — bg + glyph sesuai alpha
    if show_pills in ("right", "both"):
        parts.append(f'<rect x="{ox+pw-40*s:.1f}" y="{y0}" width="{40*s:.1f}" height="{cw*s:.1f}" rx="8" fill="{PILL_BG}" fill-opacity="{pill_bg:.2f}" stroke="{TURQ}" stroke-opacity="0.3"/>')
        parts.append(f'<text x="{ox+pw-20*s:.1f}" y="{y0+cw*s/2+7:.1f}" fill="{INK}" font-size="22" text-anchor="middle" fill-opacity="{pill_ch:.2f}">&#8250;</text>')
    if show_pills in ("left", "both"):
        parts.append(f'<rect x="{ox}" y="{y0}" width="{40*s:.1f}" height="{cw*s:.1f}" rx="8" fill="{PILL_BG}" fill-opacity="{pill_bg:.2f}" stroke="{TURQ}" stroke-opacity="0.3"/>')
        parts.append(f'<text x="{ox+20*s:.1f}" y="{y0+cw*s/2+7:.1f}" fill="{INK}" font-size="22" text-anchor="middle" fill-opacity="{pill_ch:.2f}">&#8249;</text>')
    return ph + 24

# --- Frame 1: DIAM BARU (rest 98) ---
oy = 84
ph = draw_strip_panel(20, oy, 800,
    "FRAME 1 — POSISI DIAM BARU batch 8 (scroll 98 = rest setengah-step)",
    "kiri #1 86 px + kanan #5 114 px — parsial di KEDUA tepi (batch 7: kiri flush 0, kanan 48). Pill 40 px cuma tutupi 40 dari 114 px.",
    98.0, show_pills="both")
oy += ph + 8

# --- Frame 2: DIAM BATCH 7 (pembanding, geometri lama) ---
ph = draw_strip_panel(20, oy, 800,
    "FRAME 2 — POSISI DIAM BATCH 7 (scroll 0, geometri lama: card 176, step 188) — PEMBANDING",
    "kiri #1 penuh 176 (flush), kanan #5 48 px — pill lama bg 0,72 menutupi 40 dari 48 px, cuma 8 px terang kelihatan (akar #4).",
    0.0, show_pills="right", cw=CARD_W7, step=STEP7, pill_bg=0.72, pill_ch=0.90)
oy += ph + 8

# --- Frame 3-5: satu gerakan chevron kanan 98 -> 294 ---
for (t_ms, label) in [(0, "FRAME 3 — t=0 ms (awal slide, scroll 98, rest)"),
                      (300, "FRAME 4 — t=300 ms (tengah, scroll 196 = 50% jarak)"),
                      (600, "FRAME 5 — t=600 ms (akhir, scroll 294, rest baru)")]:
    scroll = 98.0 + 196.0 * ease_in_out(t_ms / DUR)
    cards = strip_cards(scroll)
    if t_ms == 0:
        sub = (f"easeInOutCubic(0.00) = 0.00 · scroll 98 px · kiri #1 86 px, kanan #5 114 px · "
               f"pill fade ke bg 0,25 pas animasi jalan (R5)")
        pills, pbg, pch = "both", 0.25, 0.42
    elif t_ms == 300:
        ent = [c for c in cards if c[0] == 5][0]
        sub = (f"easeInOutCubic(0.50) = 0.50 · scroll 196 px · kartu #6 MASUK dari celah 16 px (lantai R2), "
               f"#1 sudah keluar · batch 7 di titik ini: #1 82 px / #5 142 px")
        pills, pbg, pch = "both", 0.25, 0.42
    else:
        sub = (f"easeInOutCubic(1.00) = 1.00 · scroll 294 px · kiri #2 86 px, kanan #6 114 px — rest baru "
               f"simetris lagi · tidak ada ekor translasi murni")
        pills, pbg, pch = "both", 0.45, 0.75
    ph = draw_strip_panel(20, oy, 800, label, sub, scroll, show_pills=pills, pill_bg=pbg, pill_ch=pch)
    oy += ph + 8

# --- Frame 6: perbandingan alpha pill ---
oy += 4
parts.append(f'<text x="20" y="{oy}" fill="{TURQ}" font-size="15" font-weight="bold">FRAME 6 — Pill chevron: LAMA vs BARU vs SELAMA ANIMASI (40 px, setinggi kartu, di atas strip)</text>')
parts.append(f'<text x="20" y="{oy+20}" fill="{DIM}" font-size="12">Revisi Mr Wan 2026-12-17 04:15 WIB ("chevron sama pillnya dibuat lebih transparan lagi") + R5 fade animasi. Kartu di bawah pill = #5 di rest 98 (114 px, alpha 0,79).</text>')
y0 = oy + 34
sw = 260
labels = [
    ("LAMA (batch 7)", "bg 0,72 · glyph 0,90", 0.72, 0.90, "menutupi 83% peek 48 px"),
    ("BARU (batch 8, diam)", "bg 0,45 · glyph 0,75", 0.45, 0.75, "74 px dari 114 px tetap kelihatan"),
    ("BARU (batch 8, animasi)", "bg 0,25 · glyph 0,42", 0.25, 0.42, "kartu masuk kelihatan tumbuh"),
]
for j, (t, a, bga, cha, note) in enumerate(labels):
    x = 20 + j * (sw + 20)
    parts.append(f'<text x="{x}" y="{y0}" fill="{INK}" font-size="13" font-weight="bold">{esc(t)}</text>')
    parts.append(f'<text x="{x}" y="{y0+18}" fill="{DIM}" font-size="11">{esc(a)}</text>')
    # kartu di bawah (lebar 114 px skala 1:1 -> gambar 114 px, tinggi 184 skala 0,62)
    chh = 114
    parts.append(f'<rect x="{x}" y="{y0+28}" width="114" height="{chh}" rx="8" fill="{CARD}" fill-opacity="0.79" stroke="{TURQ}" stroke-opacity="0.25"/>')
    parts.append(f'<rect x="{x}" y="{y0+28}" width="114" height="{chh}" rx="8" fill="{TURQ}" fill-opacity="0.14"/>')
    parts.append(f'<text x="{x+6}" y="{y0+44}" fill="{SAND}" font-size="10">#5 114/0,79</text>')
    # pill 40 px di tepi kanan kartu
    parts.append(f'<rect x="{x+114-40}" y="{y0+28}" width="40" height="{chh}" rx="8" fill="{PILL_BG}" fill-opacity="{bga:.2f}" stroke="{TURQ}" stroke-opacity="0.3"/>')
    parts.append(f'<text x="{x+114-20}" y="{y0+28+chh/2+7}" fill="{INK}" font-size="22" text-anchor="middle" fill-opacity="{cha:.2f}">&#8250;</text>')
    parts.append(f'<text x="{x}" y="{y0+28+chh+18}" fill="{DIM}" font-size="11">{esc(note)}</text>')
oy = y0 + 28 + 114 + 40
parts.append(f'<text x="20" y="{oy+8}" fill="{DIM}" font-size="12">Catatan jujur: mock ini skema geometri (posisi/vis/alpha/label dihitung dari fungsi lib), BUKAN screenshot aplikasi — cover asli, font, dan warna cover tidak digambar.</text>')
parts.append(f'<text x="20" y="{oy+28}" fill="{DIM}" font-size="12">Tegangan pill-vs-peek: di rest ujung (scroll 0 / max 756) peek cuma 16 px dan pill 40 px menutupinya penuh — tapi pill baru 0,45 tembus pandang,</text>')
parts.append(f'<text x="20" y="{oy+48}" fill="{DIM}" font-size="12">jadi sliver tetap samar kelihatan; pill sendiri jadi isyarat gesernya.</text>')
parts.append('</svg>')

open("docs/batch56-fix8/strip-fix8-frames.svg", "w").write("\n".join(parts))
print("frames svg written")
# verifikasi angka kunci
for (t_ms, sc) in [(0, 98.0), (300, 196.0), (600, 294.0)]:
    print(f"t={t_ms} scroll={sc:.1f} cards={[(i, round(l), round(v,1), round(a,2), round(la,2)) for (i,l,v,a,la) in strip_cards(sc)]}")
print("batch7 diam:", [(i, round(l), round(v,1)) for (i,l,v,a,la) in strip_cards(0.0, CARD_W7, STEP7)])
print("strip_card_w check: (800-16-12-3*12)/4 =", (800-16-12-3*12)/4)
print("max check: 8*196-12-800 =", 8*196-12-800)
print("timer kick: chevron first frame 16ms -> easeInOut(16/600) =", ease_in_out(16/600), "-> px:", 196*ease_in_out(16/600))
print("timer kick: wheel first frame 16ms -> easeInOut(16/300) =", ease_in_out(16/300), "-> px of 60:", 60*ease_in_out(16/300))
print("tanpa kick worst 250ms: chevron", 196*ease_in_out(250/600), "px; wheel", 60*ease_in_out(250/300), "px")
