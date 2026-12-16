#!/usr/bin/env python3
"""Mock geometri header fix batch 6 (Oasis 0.1.56) — SEBELUM vs SESUDAH.

BUKAN screenshot app (Wine tidak bisa load Home asli): semua angka
diambil dari konstanta + rect di src/app/draw.rs (PAD=16, pill
14..54, draw_artist top 72->14, draw_detail judul back.right+12 ->
x+PAD). Lebar pill "Kembali" (bw) dan "Putar semua" (pw2) diukur
runtime dari font (pill_w), jadi di skema ini pakai lebar
ilustratif dan DILABELI sebagai ilustratif — posisi/tepi yang
dihitung dari kanan TIDAK berubah.

Jalankan: python3 mock-header-fix6.py  -> mock-header-fix6.svg
"""
import html

PAD = 16.0
W = 800.0  # lebar konten skema (x=0 di skema = tepi kiri konten)

# --- draw_artist ---
# SEBELUM: pill (16,14)-(16+bw,54); top=72; hero cover 160 kotak
# di (16,72); nama top+4; tombol top+128; list_top top+184.
# SESUDAH: pill hilang; top=14; hero (16,14); nama 18; tombol 142;
# list_top 198.
BW_ARTIST = 110.0  # ilustratif: pill_w("Kembali") runtime

artist_before = [
    ("pill ← Kembali", PAD, 14, PAD + BW_ARTIST, 54, "#123038", "pill hapus"),
    ("hero cover 160×160", PAD, 72, PAD + 160, 232, "#0e2b33", "top=72"),
    ("nama artis (f20b)", 192, 76, 700, 112, "#123038", "top+4"),
    ("stats", 192, 114, 700, 134, "#123038", "top+42"),
    ("deskripsi (3 baris)", 192, 138, 700, 198, "#123038", "top+66"),
    ("[Putar] [Acak] [Radio]", 192, 200, 560, 240, "#3a2f14", "top+128"),
    ("Lagu Teratas (list_top)", PAD, 256, 784, 288, "#0b1e24", "top+184"),
]
artist_after = [
    ("hero cover 160×160", PAD, 14, PAD + 160, 174, "#0e2b33", "top=14"),
    ("nama artis (f20b)", 192, 18, 700, 54, "#123038", "top+4"),
    ("stats", 192, 56, 700, 76, "#123038", "top+42"),
    ("deskripsi (3 baris)", 192, 80, 700, 140, "#123038", "top+66"),
    ("[Putar] [Acak] [Radio]", 192, 142, 560, 182, "#3a2f14", "top+128"),
    ("Lagu Teratas (list_top)", PAD, 198, 784, 230, "#0b1e24", "top+184"),
]

# --- draw_detail ---
# SEBELUM: pill (16,14)-(16+bw,54); judul x=back.right+12;
# kanan: menu 36 + dropdown 104 + "Putar semua" pw2, semua dari kanan.
# SESUDAH: judul x=PAD=16; kanan TIDAK BERGESER.
PW2 = 140.0  # ilustratif: pill_w("Putar semua") runtime
RIGHT_TITLE = W - PAD - PW2 - 8 - 104 - 8 - 36 - 8  # = 480
detail_before = [
    ("pill ← Kembali", PAD, 14, PAD + BW_ARTIST, 54, "#123038", "pill hapus"),
    ("judul playlist (f15b)", PAD + BW_ARTIST + 12, 14, RIGHT_TITLE, 50, "#123038", "x=back.right+12"),
    ("⋮ menu", RIGHT_TITLE + 8, 14, RIGHT_TITLE + 8 + 36, 50, "#0e2b33", "kanan, tetap"),
    ("dropdown List/Card", RIGHT_TITLE + 8 + 36 + 8, 14, RIGHT_TITLE + 8 + 36 + 8 + 104, 50, "#0e2b33", "kanan, tetap"),
    ("[▶ Putar semua]", W - PAD - PW2, 14, W - PAD, 54, "#3a2f14", "kanan, tetap"),
    ("gradasi cover (58..66)", PAD, 58, W - PAD, 66, "#0e2b33", "tetap"),
    ("daftar lagu (top=72)", PAD, 72, 784, 288, "#0b1e24", "top=72, tetap"),
]
detail_after = [
    ("judul playlist (f15b)", PAD, 14, RIGHT_TITLE, 50, "#123038", "x=x+PAD"),
    ("⋮ menu", RIGHT_TITLE + 8, 14, RIGHT_TITLE + 8 + 36, 50, "#0e2b33", "kanan, tetap"),
    ("dropdown List/Card", RIGHT_TITLE + 8 + 36 + 8, 14, RIGHT_TITLE + 8 + 36 + 8 + 104, 50, "#0e2b33", "kanan, tetap"),
    ("[▶ Putar semua]", W - PAD - PW2, 14, W - PAD, 54, "#3a2f14", "kanan, tetap"),
    ("gradasi cover (58..66)", PAD, 58, W - PAD, 66, "#0e2b33", "tetap"),
    ("daftar lagu (top=72)", PAD, 72, 784, 288, "#0b1e24", "top=72, tetap"),
]


def panel(items, title, ox, oy, scale=0.62):
    s = [f'<text x="{ox}" y="{oy - 8}" fill="#e8f4f2" font-size="15" font-family="sans-serif" font-weight="bold">{html.escape(title)}</text>']
    for label, x0, y0, x1, y1, fill, note in items:
        X0, Y0 = ox + x0 * scale, oy + y0 * scale
        wdt, hgt = (x1 - x0) * scale, (y1 - y0) * scale
        s.append(f'<rect x="{X0:.1f}" y="{Y0:.1f}" width="{wdt:.1f}" height="{hgt:.1f}" rx="6" fill="{fill}" stroke="#2dd4bf" stroke-opacity="0.45"/>')
        s.append(f'<text x="{X0 + 6:.1f}" y="{Y0 + hgt / 2 + 4:.1f}" fill="#e8f4f2" font-size="11" font-family="sans-serif">{html.escape(label)}</text>')
        s.append(f'<text x="{X0 + wdt - 6:.1f}" y="{Y0 + hgt / 2 + 4:.1f}" fill="#7dd3c8" font-size="10" font-family="sans-serif" text-anchor="end">{html.escape(note)}</text>')
    return "\n".join(s)


def main():
    H = 560
    parts = ['<svg xmlns="http://www.w3.org/2000/svg" width="1040" height="560" viewBox="0 0 1040 560">',
             '<rect width="1040" height="560" fill="#04141b"/>',
             '<text x="20" y="24" fill="#e8f4f2" font-size="17" font-family="sans-serif" font-weight="bold">Oasis 0.1.56 fix batch 6 — mock header SEBELUM vs SESUDAH (dari konstanta draw.rs, bukan screenshot)</text>',
             panel(artist_before, "draw_artist SEBELUM — pill (16,14), top=72", 20, 60),
             panel(artist_after, "draw_artist SESUDAH — pill hilang, top=14, hero naik 58px", 540, 60),
             panel(detail_before, "draw_detail SEBELUM — judul x=back.right+12", 20, 330),
             panel(detail_after, "draw_detail SESUDAH — judul x=x+PAD=16, kanan tetap", 540, 330),
             '<text x="20" y="548" fill="#7dd3c8" font-size="11" font-family="sans-serif">Lebar pill bw/pw2 ilustratif (pill_w diukur runtime dari font); yang diuji: posisi y/x dari konstanta kode. Window back titlebar (arrow-left, NavBack) menggantikan kedua pill.</text>',
             '</svg>']
    open("mock-header-fix6.svg", "w").write("\n".join(parts))
    print("mock-header-fix6.svg ditulis")
    # Tabel angka buat laporan — dihitung dari konstanta, bukan dikarang.
    print("draw_artist: hero top 72 -> 14 (naik 58); nama 76 -> 18; tombol 200 -> 142; list_top 256 -> 198")
    print(f"draw_detail: judul x {PAD + BW_ARTIST + 12:.0f} -> {PAD:.0f} (geser kiri {BW_ARTIST + 12:.0f}); tepi kanan judul {RIGHT_TITLE:.0f} tetap; Putar semua/dropdown/menu tetap")


if __name__ == "__main__":
    main()
