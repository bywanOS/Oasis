# Oasis 0.1.56 fix batch 5 — Item 8 (W6): "+□□" di detail playlist + tab ">" tepi kiri

Worker: W6 · Repo: `music-player-bywan-fix5-w6`, branch `fix5-w6` · Versi tetap 0.1.56
Gambar acuan: `image-1a122ab8.png` (detail playlist "Indie Berulang", 2026-12-16 14:06 WIB)

## 1. Akar masalah "+□□" — TERBUKTI, bukan tebak

**Draw call penyebab:** `song_row()` di `src/app/draw.rs` (dulu baris ~1625),
satu-satunya tempat indikator playing digambar di baris lagu:

```rust
if is_cur && self.playing {
    let px = if drag.is_some() { r.right - 116.0 } else { r.right - 76.0 };
    self.icon("pause", px, (r.top + r.bottom) / 2.0, 16.0, SAND);
}
```

Hanya di baris yang sedang diputar — persis gejala di gambar
(baris "Menari-nari / Raim Laode" saja yang ber-"□□", baris lain cuma "+").

**Kenapa jadi dua kotak tofu:**

1. Mask `assets/icons/icon-pause.alpha` adalah Lucide `pause` VERBATIM
   (lucide-react v0.469.0, `scripts/make-lucide-view-icons.py:440`):
   dua `rect` **STROKE** 4×16 rx=1 (`fill="none"`, stroke-width 2) —
   tengah tiap batang KOSONG. Render mask 96×96 (ASCII, terverifikasi):
   dua persegi panjang hollow, bukan dua batang solid.
2. Di 16px nominal, normalisasi optik `icon()` bikin tiap rect cuma
   ~4px lebar × ~13px tinggi dengan outline ~2px — di layar terbaca
   sebagai dua kotak kosong `□□`, identik dengan tofu/missing glyph.
3. Posisi menumpuk tombol "+": `px = r.right-76` jatuh DI DALAM kotak
   hit "+" (`icon_btn` tengah `r.right-92`, box 36 → `r.right-110..r.right-74`).
   Nilai lama 924 (untuk `r.right=1000`) ada di dalam 890..926 — lihat tes.
   Jadi bukan cuma tofu, tapi tofu yang nempel ke "+".

**Bukti piksel dari gambar acuan** (diukur, bukan kira-kira): di baris
playing, kolom x 845..960: "+" di x≈860, lalu DUA rect hollow warna
pasir di x≈869–873 dan 875–879 (pola `S  S  S  S`, atas `.SS. .SS.`,
bawah `SSSS SSSS`, tinggi 12px, y 127..139), lalu durasi "6:29" di
x≈917. Baris kedua (tidak diputar): hanya "+" di x≈860 + durasi —
tanpa kotak. Cocok 1:1 dengan mask pause.

**Kenapa bukan font/glyph teks:** tidak ada `draw_text` di kolom itu —
yang digambar adalah mask ikon Lucide `pause` (stroke), bukan karakter
teks. Font tidak terlibat; "tofu" di sini adalah rect stroke kosong,
bukan missing glyph font.

**Pola yang sama di halaman lain:** `song_row` dipakai SEMUA halaman
list (Search / Home List mode / Detail / Playlist lokal / Lokal /
Antrean / Top Songs artis) — satu sumber, satu perbaikan. `song_card`
(grid Card) TIDAK punya indikator ini, jadi tidak kena. Ikon `pause`
di player bar / fullscreen / mini player (draw.rs ~8985/10155/10421)
adalah transport — TIDAK disentuh (item 6, worker lain).

## 2. Perbaikan (98/2 — tanpa redesign)

Ikon dihapus, BUKAN diganti ikon lain. Alasan:

- Baris diputar sudah ditandai DUA kali: tint turquoise 0.14 + judul
  turquoise. Aturan "Penanda aktif SATU saja" (AGENTS.md) — ikon pause
  adalah penanda ketiga yang redundan.
- Glyph itu tidak punya interaksi (tanpa hit, tanpa tooltip) dan
  maknanya ambigu (ikon pause sebagai indikator "sedang diputar").
- Status play/pause tetap kelihatan di player bar.
- Menghapus = kolom "+" identik di semua baris, sesuai deliverable.

**Yang diubah:**

- `src/app/draw.rs` — `song_row()`: blok `if is_cur && self.playing`
  (ikon `pause`) dihapus; geometri slot kanan (durasi / "+" / "x" /
  gagang drag) sekarang dari helper, tanpa perubahan angka.
- `src/lib.rs` — baru `SongRowRight` + `song_row_right(r_right,
  has_add, has_remove, has_drag)`: rumus slot kanan yang sama persis
  (durasi `r-68..r-14` / drag `r-96..r-40`; "+" `r-92` / drag `r-132`;
  "x" 40px sesudahnya; gagang `r-30`). TIDAK ADA field/slot indikator
  playing — tidak bisa kambuh lewat helper ini.
- `src/lib.rs` (tes) — `song_row_right_tanpa_indikator_pause_tofu`:
  detail playlist (`r_right=1000`): `add_cx=908`, durasi `932..986`,
  kotak "+" `890..926`, celah bersih 6px ke durasi; nilai px lama
  924 terbukti di dalam kotak "+"; varian drag (playlist lokal) dan
  Home/Search (kolom "+" sama persis antar halaman).

## 3. Temuan tab ">" tepi kiri — UKUR + LAPOR (tidak diubah)

Batas: `np_tab_strip` / `rail_tab_strip` / `slide_pill_rect` TIDAK
disentuh (milik W1, item 1+4). Temuan dari pengukuran piksel gambar
acuan (token theme 0: BG (1,9,12), PANEL (4,20,27), CARD (9,34,44)):

- **"\" kepotong — TERBUKTI.** Piksel turquoise di tepi kiri cuma
  x 1..8, y 361..375. Bentuknya chevron yang vertex-nya di x≈8–9 dan
  kedua lengannya keluar dari gambar di x=0 — hanya ~setengah glyph
  yang kelihatan. Pusat glyph ≈ x 1.
- **Strip ikut kepotong.** Pita CARD cuma x 0..15 (16px, mulai TEPAT
  di tepi window), lalu PANEL x 16..23, celah BG x 24..31, panel
  konten baru mulai x 32.
- **Kode worktree TIDAK akan menghasilkan ini.** `rail_tab_strip(46)`
  = strip 8..30 (chevron tengah x 19), `main_x` rail-sembunyi = 46 —
  strip utuh di dalam layar, dan tes `tab_strip_setinggi_penuh_bukan_pill`
  mengunci angka itu. Ketinggian chevron COCOK dengan strip
  (tengah y≈368 vs hitung 371 untuk ch≈754), jadi ini MEMANG chevron
  tab rail — cuma posisinya ~14–18px lebih ke kiri dari hitungan kode.
- **Akar yang paling mungkin (belum bisa dibedakan dari gambar saja):**
  (a) window live diposisikan sebagian keluar layar kiri (x negatif
  ~14px) saat screenshot diambil; (b) gambar di-crop ~14px di kiri
  saat dibagikan; (c) biner live geometrinya beda dari worktree ini
  (live 0.1.56 batch 4 terinstal 06:23 WIB; window saat itu 1312×801,
  sedangkan gambar ini 992×740 — window sudah di-resize/dipindah
  sesudahnya). Bukan clip yang benar (bukan "tab memang setengah
  tersembunyi") — strip hasil hitungan kode selalu utuh 8..30.
- **Rekomendasi buat W1 / koordinator:** saat merombak tab jadi sliver,
  jepit slot tab ke dalam window (kiri ≥ 8) apa pun nilai `main_x`,
  jangan percaya posisi window; lalu verifikasi dengan screenshot
  live BARU yang posisi window-nya dicatat (x/y/w/h) supaya bisa
  dibedakan "kode salah" vs "window keluar layar". Catatan: di gambar
  yang sama ada satu artefak titlebar yang tidak bisa dijelaskan dari
  worktree ini (pill CARD x 32..75 berisi "+" putih di titlebar) —
  kemungkinan kursor crosshair Mr Wan atau varian titlebar biner live;
  bukan scope item 8, dicatat saja.

## 4. Tes + hasil

Semua hijau, 0 gagal (dijalankan 2026-12-16 ~14:30 WIB):

- `cargo test`: lib **122 passed + 1 ignored** (baseline 121 + 1 —
  verifikasi via `git stash`: baseline lib 121, core 26, helper 2,
  0 gagal; sesudah fix lib 122 = +1 tes baru), helper **2 passed**,
  core **26 passed**, 0 gagal di semua target.
  - Catatan jujur: brief tugas menyebut baseline "core 42", tapi di
    worktree ini `tests/core.rs` berisi 26 tes — SAMA sebelum dan
    sesudah fix (file tidak disentuh). Angka 42 tidak terreproduksi
    di sini; yang penting tidak ada regresi (26/26 sebelum dan
    sesudah).
- `cargo test --lib song_row_right_tanpa_indikator_pause_tofu`: ok.
- `cargo check --target x86_64-pc-windows-gnullvm`: Finished, 0 error.
  Warning yang tersisa pre-existing, bukan dari edit ini
  (`romanize.rs` unreachable pattern, `lib.rs:32` unused `mut`,
  bin Oasis: unused `fetched` / `search_pill_w` / `SearchPill`,
  + `windres tidak ketemu` dari environment). Satu warning
  `unused_assignments` dari draf awal helper sudah diperbaiki
  (hapus `bx -= 40.0` mati di cabang remove).
- Tidak ada `cargo fmt` yang dijalankan (sesuai aturan); tidak ada
  build release.

## 5. File bukti

- `docs/batch56-fix5/fix5-w6-before-after.png` — mock before/after
  (geometri persis kode): SEBELUM "+□□", SESUDAH "+" bersih, baris
  lain tidak berubah. Generator: `docs/batch56-fix5/fix5-w6-mock.py`.
- `docs/batch56-fix5/fix5-w6-evidence.png` — crop ASLI gambar acuan
  (kolom "+" baris playing vs baris biasa, 4×).
- Laporan ini: `docs/batch56-fix5/REPORT-0156-fix5-w6.md`.

## 6. Yang JUJUR belum terbukti live

- Tampilan sesudah fix di laptop Mr Wan (Wine tidak bisa load konten
  Home asli — tanpa Schannel/TLS → empty state; bukti visual = unit
  test + mock di atas). Perlu install + screenshot live detail
  playlist "Indie Berulang" sambil "Menari-nari" diputar.
- Penyebab pasti tab ">" kepotong (butuh screenshot live baru dengan
  posisi window tercatat, lihat §3).
- RAM / perilaku lain: tidak disentuh, tidak berubah.
