#!/usr/bin/env python3
"""Mock frame-by-frame gerakan strip batch 9 — Oasis 0.1.56 fix batch 9.

MOCK — skema geometri, BUKAN screenshot aplikasi. Semua angka DIHITUNG
dari kode (bukan karangan), state S1 window 1312x801:
  - strip view: 208..1008 (lebar 800), card 172 = (800-64-12-36)/4,
    step 184, max scroll 8 lagu = 8*184-12-800 = 660
  - chevron: 1 step (184 px) per klik, 1400 ms easeInOutCubic, TANPA SNAP
    (dulu 600 ms + rest setengah-step 0/98/294/490/686/756)
  - wheel: 700 ms per notch (dulu 300 ms)
  - peek ujung: 64 px (dulu 16 px)
  - cover CENTER_CROP (baru): cover selebar kartu penuh, tengahnya di
    tengah rect kelihatan: cover_left = vis_center - card_w/2, di-clip
    ke rect kelihatan. Kartu utuh -> cover == rect kartu (identik lama).
  - parallax DIHAPUS (dulu +-20 px pas drag); label tanpa fade (dulu
    peel_label_alpha, 0 di bawah 45%); alpha tepi 1.0 selalu (dulu
    0.45 + 0.55*frac). Label di-clip kiri biasa (DrawText CLIP +
    PushAxisAlignedClip strip) — "Biar Kita" kepotong tengah kata.
  - pill slide 40 px: bg 0,45 / glyph 0,75 diam, 0,25 selama animasi
    (batch 8, tidak berubah di batch 9).
  - Ukur pembanding Resona (§27): celah 108 px kartu 240 px -> jendela
    foto [72..180] (tengah); frame 4 memakai geometri KITA (kartu 172,
    celah 108 -> jendela foto [32..140], pusat 86 = pusat celah 54+32).

Satu gerakan chevron kanan: scroll 0 -> 184 (1 kartu), 1400 ms.
Frame: t=0 (diam, scroll 0), t=700 (tengah, scroll 92, easeInOut(0.5)=0.5),
t=1400 (diam, scroll 184). Plus close-up aturan CENTER vs translate+clip.
"""
from PIL import Image, ImageDraw, ImageFont

VIEW_L, VIEW_R = 208.0, 1008.0
CARD_W, STEP = 172.0, 184.0
DUR = 1400.0
MAX_SCROLL = 660.0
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
BG, CARD, TURQ, SAND, INK, DIM = (1,9,12), (9,34,44), (62,214,197), (217,192,138), (232,244,242), (127,163,160)
OUTSIDE = (7, 18, 18)
PILL = (5,13,17)

FB = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
FR = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
def font(sz, bold=False):
    return ImageFont.truetype(FB if bold else FR, sz)

def ease_in_out(t):
    return 4*t**3 if t < 0.5 else 1 - (-2*t + 2)**3 / 2

def make_photo(w=172, h=172):
    """Foto contoh: matahari kiri + siluet (subjek) DI TENGAH."""
    ph = Image.new("RGB", (w, h))
    d = ImageDraw.Draw(ph)
    for y in range(h):
        t = y / h
        d.line([(0, y), (w, y)], fill=(int(230-60*t), int(90-30*t), int(40+20*t)))
    d.ellipse([18, 28, 52, 62], fill=(255, 220, 150))          # matahari kiri
    d.ellipse([w//2-24, 48, w//2+24, 100], fill=(20, 8, 8))    # kepala (pusat foto)
    d.ellipse([w//2-46, 100, w//2+46, 200], fill=(20, 8, 8))   # bahu
    return ph

PHOTO = make_photo()

def cover_window(card_left):
    """(vis_left, vis_right, photo_lo, photo_hi) aturan CENTER batch 9."""
    vl = max(card_left, VIEW_L)
    vr = min(card_left + CARD_W, VIEW_R)
    vis = max(0.0, vr - vl)
    vc = (vl + vr) / 2.0
    cl = vc - CARD_W / 2.0            # cover_left
    return vl, vr, vl - cl, vr - cl   # jendela foto = [vl-cl, vr-cl]

def draw_strip(img, ox, oy, pw, scroll, pill="right", pill_bg=0.45, pill_ch=0.75):
    """Gambar strip skala pw/800. Kembalikan tinggi panel."""
    s = pw / 800.0
    ch = int(CARD_W * s)
    layer = Image.new("RGB", (pw, ch), BG)
    ld = ImageDraw.Draw(layer)
    for i, (t, a) in enumerate(SONGS):
        left = VIEW_L + i * STEP - scroll
        vl, vr, plo, phi = cover_window(left)
        if vr - vl <= 0:
            continue
        x0 = int((vl - VIEW_L) * s)
        x1 = int((vr - VIEW_L) * s)
        # kartu: foto di-crop ke jendela center, label dari tepi kiri kartu
        slice_im = PHOTO.crop((int(plo), 0, int(phi), 172)).resize((max(x1 - x0, 1), ch))
        layer.paste(slice_im, (x0, 0))
        # scrim + label (alpha 1.0, clip kiri biasa: teks mulai dari
        # card_left+12 meski di luar view -> kepotong tengah kata)
        lx = int((left + 10 - VIEW_L) * s)
        ld.rectangle([x0, ch - 52, x1, ch], fill=(1, 9, 12))
        ld.text((lx, ch - 46), t[:18], font=font(12), fill=INK)
        ld.text((lx, ch - 28), a[:18], font=font(11), fill=DIM)
    img.paste(layer, (ox, oy))
    d = ImageDraw.Draw(img)
    d.rectangle([ox, oy, ox + pw, oy + ch], outline=DIM, width=1)
    if pill in ("right", "both"):
        px = ox + pw - int(40 * s)
        d.rectangle([px, oy, ox + pw, oy + ch], fill=PILL)
        d.text((px + 12, oy + ch // 2 - 14), "\u203a", font=font(28), fill=INK)
    if pill in ("left", "both"):
        d.rectangle([ox, oy, ox + int(40 * s), oy + ch], fill=PILL)
        d.text((ox + 12, oy + ch // 2 - 14), "\u2039", font=font(28), fill=INK)
    return ch + 8

W, H = 1440, 1560
img = Image.new("RGB", (W, H), BG)
d = ImageDraw.Draw(img)
d.text((20, 16), "Oasis 0.1.56 fix batch 9 — mock frame-by-frame strip \"Mix lagu\" (geometri dari kode, S1 1312x801)",
       font=font(17), fill=INK)
d.text((20, 40), "MOCK — skema geometri, BUKAN screenshot. card 172 · step 184 · max 660 · chevron 1400 ms easeInOut, TANPA SNAP · peek 64 · cover CENTER · label tanpa fade · alpha tepi 1,0",
       font=font(12), fill=DIM)
oy = 76

def frame(title, sub, scroll, pill="right", pbg=0.45, pch=0.75):
    global oy
    d.text((20, oy), title, font=font(14), fill=TURQ)
    d.text((20, oy + 20), sub, font=font(11), fill=DIM)
    oy += 44
    oy += draw_strip(img, 20, oy, 800, scroll, pill, pbg, pch)
    oy += 14

frame("FRAME 1 — DIAM scroll 0 (tanpa rest — rest batch 8 sudah dihapus)",
      "#1..#4 penuh, #5 peek 64 px (pill 40 px di atasnya, 24 px masih kelihatan). Kiri flush: parsial kiri baru muncul pas slide.",
      0.0, pill="right")
frame("FRAME 2 — t=700 ms (tengah slide chevron 0->184, scroll 92)",
      "easeInOut(0.50)=0.50. Kiri #1 80 px — cover TER-CENTER: jendela foto [46..126] dari 172 (pusat 86). Kanan #5 156 px. Pill fade 0,25 selama animasi.",
      92.0, pill="both", pbg=0.25, pch=0.42)
frame("FRAME 3 — t=1400 ms (akhir, scroll 184)",
      "easeInOut(1.00)=1.00. #2..#5 penuh, #6 peek 64 px. Tidak ada rest: scroll berhenti di 184 apa adanya.",
      184.0, pill="both")

# --- Frame 4: close-up aturan CENTER ---
d.text((20, oy), "FRAME 4 — ATURAN CENTER, close-up 1 kartu di tepi (celah 108 px, kartu 172)", font=font(14), fill=TURQ)
d.text((20, oy + 20), "Kiri: translate+clip LAMA (foto nempel kartu) — celah nunjukin sisi foto, subjek kepotong. Kanan: CENTER batch 9 — celah nunjukin TENGAH foto, subjek utuh di tengah celah.",
       font=font(11), fill=DIM)
oy += 44
y0 = oy
for j, (title, center) in enumerate([("LAMA — translate+clip", False), ("BARU — CENTER (batch 9)", True)]):
    x = 20 + j * 430
    d.text((x, y0), title, font=font(13), fill=INK)
    # jendela kelihatan 216 px (108 px skala 2x); sisa kartu 128 px dashed = di luar layar
    win_w, hidden_w, ch2 = 216, 128, 172
    if center:
        off = (172 - 108) // 2  # jendela foto [32..140], pusat 86
        win = PHOTO.crop((off, 0, off + 108, 172)).resize((win_w, ch2))
        label = "jendela foto [32..140] — pusat 86"
        pc_x = x + win_w // 2  # pusat foto jatuh di tengah celah
    else:
        win = PHOTO.crop((64, 0, 172, 172)).resize((win_w, ch2))
        label = "jendela foto [64..172] — sisi kanan"
        pc_x = x + (86 - 64) * 2  # pusat foto (86) di jendela [64..172]
    img.paste(win, (x, y0 + 28))
    dd = ImageDraw.Draw(img)
    dd.rectangle([x, y0 + 28, x + win_w, y0 + 28 + ch2], outline=(62, 214, 197), width=2)
    dd.rectangle([x + win_w, y0 + 28, x + win_w + hidden_w, y0 + 28 + ch2], fill=OUTSIDE)
    for xx in range(x + win_w, x + win_w + hidden_w, 12):
        dd.line([(xx, y0 + 28), (xx + 7, y0 + 28)], fill=(255, 80, 80), width=2)
        dd.line([(xx, y0 + 28 + ch2), (xx + 7, y0 + 28 + ch2)], fill=(255, 80, 80), width=2)
    dd.line([(x + win_w + hidden_w, y0 + 28), (x + win_w + hidden_w, y0 + 28 + ch2)], fill=(255, 80, 80), width=2)
    dd.text((x + win_w + 10, y0 + 28 + ch2 // 2 - 12), "di luar\nlayar", font=font(11), fill=DIM)
    # garis tengah: pasir = pusat foto, hijau = pusat celah
    vc_x = x + win_w // 2
    dd.line([(pc_x, y0 + 20), (pc_x, y0 + 28 + ch2 + 8)], fill=SAND, width=3)
    dd.line([(vc_x, y0 + 20), (vc_x, y0 + 28 + ch2 + 8)], fill=(80, 255, 120), width=3)
    d.text((x, y0 + 28 + ch2 + 14), label, font=font(11), fill=DIM)
    d.text((x, y0 + 28 + ch2 + 32), "pasir = pusat foto · hijau = pusat celah", font=font(11), fill=DIM)
oy = y0 + 28 + 172 + 58
d.text((20, oy), "Catatan jujur: mock ini skema geometri (posisi/jendela/label dihitung dari fungsi lib), BUKAN screenshot aplikasi — cover asli, font, dan warna cover tidak digambar.",
       font=font(11), fill=DIM)
d.text((20, oy + 20), "Yang berubah di batch 9 vs batch 8: cover center (dulu nempel+parallax), label tanpa fade (dulu 0 di bawah 45%), alpha tepi 1,0 (dulu 0,45), 1400 ms (dulu 600 ms),",
       font=font(11), fill=DIM)
d.text((20, oy + 40), "tanpa snap (dulu rest 0/98/294/490/686/756), peek 64 (dulu 16). Yang TIDAK berubah: pill 0,45/0,75 + fade animasi 0,25, step 184, gap 12, card S1 172.",
       font=font(11), fill=DIM)

img.save("docs/batch56-fix9/strip-fix9-frames.png")
print("mock written docs/batch56-fix9/strip-fix9-frames.png", img.size)
# verifikasi angka kunci
for (t_ms, sc) in [(0, 0.0), (700, 92.0), (1400, 184.0)]:
    cards = []
    for i in range(8):
        vl, vr, plo, phi = cover_window(VIEW_L + i * STEP - sc)
        if vr - vl > 0:
            cards.append((i + 1, round(vl - VIEW_L), round(vr - vl), (round(plo), round(phi))))
    print(f"t={t_ms} scroll={sc:.0f} cards={cards}")
print("card_w check: (800-64-12-36)/4 =", (800 - 64 - 12 - 36) / 4)
print("max check: 8*184-12-800 =", 8 * 184 - 12 - 800)
print("center case 108/172: vis_center=54 cover=[-32,140] window=[32,140]")
print("ease check t=700:", ease_in_out(700 / 1400))
