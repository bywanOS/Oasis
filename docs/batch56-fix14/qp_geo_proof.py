"""Bukti geometri peel Quick picks batch 14 — dirender dari rumus ASLI kode.

Rumus yang dipakai (disalin persis dari src/lib.rs):
- peel_rects: rect layout kartu penuh (tidak di-scale/rotasi);
  cover = vis_center +/- card_w/2 (center-crop, tengah foto di
  tengah celah); label di-clip ke rect kartu (DrawText CLIP).
- strip_rest_scroll: posisi diam = step/2.
- strip_anim_pos: easeInOutCubic, t=0.5 -> setengah jarak.
- slide: cx0 = x + PAD + i*(card_w+GAP) - scroll (translateX saja).
- clip strip = PushAxisAlignedClip(strip_r) -> potongan LURUS di
  tepi viewport saja.

Dimensi = video referensi Mr Wan (732x226): PAD 16, kartu 172x172,
gap 12, step 184, view 700 (16..716). Dua frame:
1. DIAM (scroll = rest 92): kartu parsial di kedua tepi.
2. TENGAH-GESER (scroll = 184, t=50% animasi rest 92 -> 276):
   kartu cuma translateX, ukuran tetap, jarak antar kartu tetap
   12px, potongan lurus, judul terpotong rapi di tepi kartu.
"""
from PIL import Image, ImageDraw, ImageFont

W, H = 732, 226
PAD = 16
CARD = 172
GAP = 12
STEP = CARD + GAP
VIEW_L, VIEW_R = PAD, W - PAD


def rest_scroll(step, maxv):
    return max(0.0, min(step / 2.0, maxv))


def strip_anim_pos(frm, to, el_ms, dur_ms):
    t = max(0.0, min(1.0, el_ms / dur_ms))
    e = 4 * t ** 3 if t < 0.5 else 1 - (-2 * t + 2) ** 3 / 2
    return frm + (to - frm) * e


def peel_rects(card_left, card_top, card_w, view_left, view_right):
    vis_left = max(card_left, view_left)
    vis_right = min(card_left + card_w, view_right)
    vis = max(0.0, vis_right - vis_left)
    vis_center = (vis_left + vis_right) / 2.0
    cov = (vis_center - card_w / 2.0, card_top,
           vis_center + card_w / 2.0, card_top + card_w)
    return (card_left, card_top, card_left + card_w, card_top + card_w), cov, vis


CARDS = [
    ("Pulung", "Ajeng Febria", (88, 60, 120)),
    ("Orang Bilang (feat. Laila..", "Maulana Ardiansyah", (70, 70, 74)),
    ("Kangen", "Dewa 19", (18, 18, 20)),
    ("DI CARI ONTY ONTY", "Mastay Remix", (70, 170, 220)),
    ("Negoro Angin", "Silvy Kumalasari", (60, 110, 80)),
    ("Mutiara", "Ipank", (40, 90, 110)),
    ("Menungso Ora Toto", "Yeni Inka & Yesa Oktavia", (120, 120, 125)),
]

try:
    FB = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 15)
    FR = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 12)
    FS = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 11)
except Exception:
    FB = FR = FS = ImageFont.load_default()


def render(scroll, title, path):
    im = Image.new("RGB", (W, H), (10, 10, 12))
    d = ImageDraw.Draw(im)
    d.text((PAD, 6), "Quick picks", font=FB, fill=(255, 255, 255))
    d.text((W - PAD - 78, 10), "Putar semua", font=FR, fill=(160, 160, 165))
    y = 36
    # viewport clip: potong gambar kartu ke [VIEW_L, VIEW_R]
    clip = Image.new("RGB", (W, H), (0, 0, 0))
    cd = ImageDraw.Draw(clip)
    for i, (t, a, col) in enumerate(CARDS):
        cx0 = PAD + i * STEP - scroll
        rt, cov, vis = peel_rects(cx0, y, CARD, VIEW_L, VIEW_R)
        if vis <= 0:
            continue
        # kartu layout penuh (rounded), digambar lalu di-clip viewport
        cd.rounded_rectangle([rt[0], rt[1], rt[2], rt[3]], radius=16, fill=col)
        # cover = rect center-crop (tengah foto di tengah celah)
        cd.rounded_rectangle([cov[0], cov[1], cov[2], cov[3]], radius=16,
                             outline=(255, 255, 255), width=1)
        # label: DrawText CLIP ke rect kartu (peel_label_rects) —
        # judul TIDAK meluber ke kartu tetangga; dipotong rapi di
        # tepi kartu sendiri. Di sini dimask per kartu.
        lab = Image.new("RGB", (W, H), (0, 0, 0))
        ld = ImageDraw.Draw(lab)
        lab_l, lab_r = rt[0] + 12, rt[2] - 12
        ld.rectangle([rt[0], rt[3] - 56, rt[2], rt[3]], fill=(0, 0, 0))
        ld.text((lab_l, rt[3] - 52), t, font=FB, fill=(255, 255, 255))
        ld.text((lab_l, rt[3] - 30), a, font=FR, fill=(170, 170, 175))
        lmask = Image.new("L", (W, H), 0)
        lmd = ImageDraw.Draw(lmask)
        # Mask HANYA zona label (56px bawah kartu) — bukan
        # seluruh kartu, supaya cover di atasnya tidak ketutup.
        lmd.rectangle([max(rt[0], VIEW_L), rt[3] - 56,
                       min(rt[2], VIEW_R), rt[3]], fill=255)
        clip.paste(lab, (0, 0), lmask)
    mask = Image.new("L", (W, H), 0)
    md = ImageDraw.Draw(mask)
    md.rectangle([VIEW_L, y, VIEW_R, y + CARD], fill=255)
    im.paste(clip, (0, 0), mask)
    # garis tepi viewport (bukti potongan lurus) + info scroll
    d.line([(VIEW_L, y), (VIEW_L, y + CARD)], fill=(255, 80, 80), width=2)
    d.line([(VIEW_R, y), (VIEW_R, y + CARD)], fill=(255, 80, 80), width=2)
    d.text((PAD, H - 16), title, font=FS, fill=(200, 200, 205))
    im.save(path)
    return im


max_scroll = len(CARDS) * STEP - GAP - (VIEW_R - VIEW_L)
rest = rest_scroll(STEP, max_scroll)
mid = strip_anim_pos(rest, rest + STEP, 700, 1400)
print(f"max={max_scroll} rest={rest} mid_animasi={mid}")
render(rest, f"DIAM scroll={rest:.0f} (rest=step/2) — kartu parsial di kedua tepi",
       "/tmp/qp_geo_diam.png")
render(mid, f"TENGAH-GESER scroll={mid:.0f} (t=50% animasi 1400ms) — translateX saja, ukuran+jarak tetap",
       "/tmp/qp_geo_mid.png")
print("ok")
