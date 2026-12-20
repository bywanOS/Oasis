# REPORT-0156-fix18-chevron-fade — Chevron strip pudar, muncul pas hover doang

- Branch: `fix18-chevron-fade`, dari fix17 HEAD `8a76781`
- Worktree: `~/workspace/music-player-bywan-fix18-chevron-fade`
- Status: **kode + build jadi, BELUM terbukti live** (tidak ada screenshot live dari VM)
- Tidak ada install, publish, atau push (push fix15+fix16+fix17 masih DITAHAN, perintah 05:28 WIB)

## 1. Permintaan Mr Wan

- 07:50 WIB: "cuy chevronnya dibikin pudar kyk gini aja cuy... jadi munculnya pas hover doang terus faded gitu jadi nggk ganggu.."
- Video referensi: `~/workspace/user/media_library/video/01/01f21b73a649dfda4912c4341c4f1524725b5ae34a8bc385d5e91e090f4a61bb.mp4`
  (strip poster film — Tantara 2026, The Body 2026, Black Clover 2017, dst).
  Ditonton frame per detik (19 frame): chevron "<" TIPIS putih di tepi kiri
  strip, TANPA lingkaran/box latar, muncul pas kursor di atas strip, pudar
  (faded) — tidak pernah jadi terang/tegas.
- Klarifikasi 07:51 WIB (screenshot `image-2120f68f.png`, dikotakin hijau):
  chevron yang dimaksud = ">" di tepi KANAN strip "Riwayat putar", menimpa
  kartu keempat yang terpotong sebagian ("S-Thank" - Maher Zain). Jadi
  targetnya chevron strip seperti itu — yang di tepi strip, menimpa kartu
  tepi yang terpotong. Berlaku untuk SEMUA strip yang chevron-nya seperti
  ini, bukan cuma Riwayat putar.

## 2. Keadaan lama (sebelum fix18)

- `draw_slide_pill` (draw.rs): pill vertikal GELAP rounded, setinggi penuh
  strip, lebar 40px (`SLIDE_PILL_W`), glyph chevron Lucide 28px putih di
  tengah, radius 24.
- Pill SELALU kelihatan: default bg 0,25 / glyph 0,60 (batch 9b, "pill
  chevron lebih disamarkan lagi"), hover pill TERANG bg 0,75 / glyph 1,0.
- Di screenshot Mr Wan, pill gelap itu kelihatan menimpa kartu "S-Thank"
  yang terpotong — itu yang dia bilang ganggu.

## 3. Perubahan

### 3.1 Aturan alpha baru — `slide_pill_alpha` (src/lib.rs)

Tanda tangan lama `slide_pill_alpha(hover: bool)` → baru
`slide_pill_alpha(strip_hover: bool, pill_hover: bool) -> (bg, glyph)`:

| Keadaan | (bg, glyph) | Arti |
|---|---|---|
| Mouse TIDAK di atas strip | (0,0, 0,0) | Pill SEMBUNYI total |
| Mouse di atas strip | (0,25, 0,60) | Pill muncul PUDAR |
| Mouse tepat di atas pill | (0,45, 0,75) | Naik SEDIKIT saja |

- Nilai (0,25/0,60) = nilai default batch 9b yang sudah dia ACC sebagai
  "lebih disamarkan"; nilai (0,45/0,75) = nilai default batch 8.
- Terang lama (0,75/1,0) TIDAK ADA LAGI — pill tidak pernah seterang itu.
- `slide_pill_anim_alpha` (R5, fade pas strip beranimasi) TIDAK berubah:
  dari hover pill (0,45/0,75) fade animasi → bg 0,25, glyph ~0,42 — kartu
  yang masuk tetap kelihatan tumbuh dari celah, bukan tertutup pill.

### 3.2 `draw_slide_pill` (src/app/draw.rs)

- Tanda tangan baru: `draw_slide_pill(&mut self, r, strip_r, left, action)`
  — `strip_r` = rect strip itu sendiri (ruang koordinat konten, sama
  dengan rect pill; `hov()` memang cek mouse di koordinat konten).
- Hitung `strip_hov = self.hov(strip_r)` dan `pill_hov = self.hov(r)`,
  alpha dari `slide_pill_alpha(strip_hov, pill_hov)`.
- Kalau alpha (0,0): JANGAN gambar apa-apa (tidak ada pill, tidak ada
  glyph) — tapi `self.hit(r, action, None)` TETAP didaftar, jadi
  **perilaku klik sama persis** (klik di zona pill tetap geser strip).
- Pill hover tidak mungkin tanpa strip hover (pill ada di dalam strip),
  jadi tiga keadaan di atas sudah lengkap.

### 3.3 Semua situs pemanggil (12 panggilan, 6 strip)

`strip_r` diteruskan di semua situs — semuanya sudah punya `strip_r`
di scope, dan rect-nya sama dengan area kartu strip:

1. Strip lagu Home (Mix lagu / Riwayat putar) — `strip_r` = (x+PAD, y, x+w-PAD, y+card_w)
2. Strip artis Home — (x+PAD, y, x+w-PAD, y+card_h)
3. Strip playlist seksi — (x+PAD, y, x+w-PAD, y+card_h)
4. Strip seksi (Home, fungsi bebas) — (x+PAD, y, x+w-PAD, y+card_h)
5. Album artis (ArtistAlbumsLeft/Right) — (x+PAD, y+44, x+w-PAD, y+204)
6. Kategori Browse (BrowseCatLeft/Right) — strip_y + `category_card_h`

Catatan: strip "Riwayat putar" di screenshot Mr Wan digambar lewat situs
(1)/(4) — jalur yang sama dengan Mix lagu — jadi ikut aturan baru.

### 3.4 Yang TIDAK diubah

- Chevron LAIN bukan strip: toggle chevron panel Now Playing, chevron
  dropdown (bahasa/mode/lirik), toggle ciut antrean, prev/next lirik —
  semuanya di luar permintaan ini.
- Bentuk pill (lebar 40, glyph 28, radius 24), arah geser, durasi animasi
  strip 1400ms, dan aturan "pill cuma tampil pas seksi BISA di-scroll ke
  arah itu" — tidak berubah.
- Sidebar, play membulat, hero CoverColor, peel rounded, History/Library
  solid, cover lazy fetch (fix15–fix17) — tidak disentuh.
- Space dan APK tidak disentuh (desktop saja).

## 4. Verifikasi

- Tes (dijalankan sendiri, `cargo test`): **lib 192 lulus / 0 gagal /
  1 diabaikan** (sama seperti fix17 — 2 tes alpha diubah, tidak ada tes
  baru), **helper updater 3 lulus**, **core 40 lulus**.
- Tes alpha yang diubah: `slide_pill_alpha(false,false)==(0,0)`,
  `(false,true)==(0,0)`, `(true,false)==(0.25,0.60)`,
  `(true,true)==(0.45,0.75)`; fade animasi dari (0,45/0,75) → bg 0,25,
  glyph ~0,42 (diuji dengan toleransi 0,001).
- Build release gnullvm: `Oasis.exe` **4.488.704 B, SHA-256
  `dd20bf5f72e2eb75887bf382ef8582d7632291e713a6a4bffe4e281d8f805c7b`**
  (diukur dari file di disk; build pertama mengukur `5a02999d…` dengan
  ukuran SAMA — hash berubah antar build ulang, kemungkinan timestamp
  link PE, sama seperti temuan fix16; yang dikutip di sini hash build
  terakhir di disk).
- `cargo fmt --check`: baris baru bersih. Total 117 diff lokasi vs 118
  di baseline fix17 — semuanya diff LAMA; 2 diff yang jatuh di dalam
  hunk fungsi ini (`draw.rs:1839` match arms, `:1878` blok `self.hit`)
  sudah dikonfirmasi sama dengan diff lama di fix17 (`:1828`, `:1863`,
  cuma bergeser nomor baris). `cargo fmt` (rewrite) TIDAK dijalankan,
  sesuai aturan.
- Warning build: 4 bin + 1 lib, SEMUANYA lama, tidak ada di file yang
  disentuh (mod.rs:2944 parens, actions.rs:1497 `fetched`, mod.rs:63
  `search_pill_w`, mod.rs:341 `SearchPill`, romanize.rs:10 unreachable
  pattern).
- Diff: 2 file, +143/−71 (`src/app/draw.rs`, `src/lib.rs`). Tree bersih
  sesudah commit. Fix17 tidak tersentuh (HEAD tetap `8a76781`).

## 5. Yang masih butuh Mr Wan (cek live + keputusan)

1. Cek live di laptop: gerakkan mouse ke strip (Mix lagu / Riwayat putar /
   artis / kategori) — pill harus MUNCUL pudar; gerakkan mouse keluar
   strip — pill harus HILANG total; klik di zona pill tetap geser strip.
2. Keputusan: naik sedikit di hover pill (0,45/0,75) sudah pas, atau mau
   SATU tingkat pudar saja (0,25/0,60) tanpa naik sama sekali?
3. Radius peel 14 vs 16 (terbuka sejak fix16, belum dijawab).
4. Push fix15+fix16+fix17+fix18 masih DITAHAN (perintah 05:28 WIB).
5. Ronde lain yang jalan terpisah: install fix17 + cek live (worker lain),
   perbaikan audio fix19 (prefetch + refresh latar + logging, GAS 07:52 WIB).
