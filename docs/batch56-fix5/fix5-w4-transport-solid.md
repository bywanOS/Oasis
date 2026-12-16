# Oasis 0.1.56 fix batch 5 — ITEM 6: Transport SOLID (fix5-w4)

Worker: fix batch 5 item 6 · 2026-12-16 · branch `batch5-base` · versi tetap 0.1.56.
Spek: `~/workspace/proactivity/oasis-home-fix-0156.md` §13 item 6.
Gambar acuan Mr Wan: `~/workspace/user/media_library/image/image-1264fa4e.png`
(skip-back / pause / skip-forward masih outline/hollow — terverifikasi:
ketiganya garis outline di atas hitam).

## 1. Yang diubah

| File | Perubahan |
|---|---|
| `scripts/make-lucide-view-icons.py` | 4 entri transport di `ICONS` diganti mode isi penuh + komentar riwayat batch 3 → batch 5. Tidak ada perubahan rasterizer (tipe `polygon`, `rect-fill` sudah ada, dipakai heart-fill). |
| `assets/icons/icon-play.alpha` | Segitiga SOLID (dulu stroke outline). |
| `assets/icons/icon-pause.alpha` | Dua batang SOLID (dulu dua rect outline). |
| `assets/icons/icon-skip-back.alpha` | Segitiga + batang SOLID (dulu segitiga outline + garis). |
| `assets/icons/icon-skip-forward.alpha` | Segitiga + batang SOLID (dulu segitiga outline + garis). |
| `docs/batch56-fix5/fix5-w4-contact-sheet.png` | Contact sheet before hollow vs after solid (4 ikon besar + strip ukuran app). |
| `docs/batch56-fix5/fix5-w4-transport-solid.md` | Laporan ini. |

Ikon lain TIDAK berubah: `git status` menunjukkan hanya 4 mask + script
yang berubah; `--check` 47 ikon vs `icon_bbox` di `src/app/mod.rs` hanya
berbeda di 4 transport (bukti §4).

## 2. Verifikasi path Lucide (bukan gambar tangan)

Sumber: `~/workspace/ts-spaces/bywan-design/node_modules/lucide-react/dist/esm/icons/`
(header tiap file: `lucide-react v0.469.0 - ISC`).

| Ikon | Lucide v0.469.0 verbatim | Yang dipakai di script sekarang |
|---|---|---|
| play | `polygon points="6 3 20 12 6 21 6 3"` | `("polygon", "6 3 20 12 6 21 6 3")` — isi penuh |
| pause | `rect x=14 y=4 w=4 h=16 rx=1`, `rect x=6 y=4 w=4 h=16 rx=1` | `("rect-fill", 14, 4, 4, 16, 1)`, `("rect-fill", 6, 4, 4, 16, 1)` |
| skip-back | `polygon points="19 20 9 12 19 4 19 20"`, `line x1=5 x2=5 y1=19 y2=5` | polygon isi + `("rect-fill", 4, 5, 2, 14, 0)` |
| skip-forward | `polygon points="5 4 15 12 5 20 5 4"`, `line x1=19 x2=19 y1=5 y2=19` | polygon isi + `("rect-fill", 18, 5, 2, 14, 0)` |

Geometri SAMA PERSIS dengan batch 3 — cuma cara gambarnya berubah dari
stroke ke fill. Batang skip = garis stroke-2 yang diisi: lebar 2 unit,
tengah di x garisnya (x=5 → 4..6; x=19 → 18..20), y sama dengan garis
(5..19). Ini matematika yang sama dengan stroke-nya, bukan karangan.
Aturan 98/2 dipatuhi: tidak ada redesign, tidak ada ikon lain yang disentuh.

## 3. Bbox baru (ukur `--check`, alpha>40)

| Ikon | Lama (stroke, batch 3) | Baru (SOLID, batch 5) |
|---|---|---|
| play | (20, 8, 65, 81) | (24, 12, 56, 72) |
| pause | (20, 12, 57, 73) | (24, 16, 49, 65) |
| skip-back | (16, 12, 65, 73) | (16, 16, 61, 64) |
| skip-forward | (16, 12, 65, 73) | (20, 16, 61, 64) |

## 4. Verifikasi yang dijalankan (VM)

1. `python3 scripts/make-lucide-view-icons.py` — regenerasi; lalu
   `--check` 2x (tulis + cek): bbox di atas stabil di kedua jalan.
2. `--check` 47 ikon vs `icon_bbox` di `src/app/mod.rs` (dibaca saja):
   **hanya 4 transport yang berbeda** — 43 ikon lain bbox-nya identik,
   jadi tidak ada mask lain yang ikut berubah.
3. Cek piksel pusat (alpha 0..255): baru `play (48,48)=255`,
   `pause (32,48)=255 + (64,48)=255`, `skip-back (48,48)=255 + batang
   (20,48)=255`, `skip-forward (48,48)=255 + batang (76,48)=255`.
   Lama (backup `/tmp/icon-*.alpha`): pusat segitiga/pause = 0 (hollow),
   batang skip sudah 255 (garis stroke memang padat di tengah).
   Jumlah piksel isi>200: play 1540→2000, pause 2314→2016,
   skip-back 1683→1704, skip-forward 1680→1720.
4. Contact sheet `fix5-w4-contact-sheet.png` (1400×1010): baris BEFORE
   hollow vs AFTER solid + strip ukuran app (bottom bar 28px play/pause,
   24px skip) — dicek visual: segitiga penuh, dua batang penuh,
   segitiga+batang penuh, tanpa outline tersisa.

## 5. Audit situs pemakaian (grep `play|pause|skip-back|skip-forward` di `src/`)

Cara gambar di SEMUA situs: `App::icon` (`src/app/draw.rs:399`) atau
`Flyout::icon` (`src/app/flyout.rs:350`) — keduanya men-tint mask alpha
jadi bitmap isi (box-average downscale, premultiplied BGRA) lalu
`DrawBitmap`. **Tidak ada satu situs pun yang men-stroke mask atau
menggambar ikon transport manual** (nol gambar tangan, nol `DrawLine`/
`FillGeometry` buat keempat ikon ini). Jadi mask baru otomatis terpakai
di semua situs di bawah — tidak ada kode situs yang perlu diubah.

Keduanya memakai `icon_bbox(name)` buat normalisasi optik (dimensi bbox
terbesar → 0,84×size, pusat bbox di tengah). Lihat §6: nilai bbox di
`src/` masih nilai stroke lama — itu satu-satunya tindak lanjut kode.

| # | Situs (fungsi) | File:baris | Ikon | Ukuran | Hasil cek |
|---|---|---|---|---|---|
| 1 | Baris lagu sedang diputar (`song_row`, indikator pause pasir) | `draw.rs:1632` | `pause` | 16 | via `App::icon`, aman |
| 2 | Hero carousel, pill Play (`FeaturedPlay`) | `draw.rs:3756` | `play` | pill | via `pill_btn` → `App::icon`, aman |
| 3 | Kartu Featured, pill Play (`FeatCardPlay`) | `draw.rs:3907` | `play` | pill | via `pill_btn`, aman |
| 4 | Halaman artis, pill Putar (`ArtistPlay`) | `draw.rs:4351` | `play` | pill | via `pill_btn`, aman |
| 5 | Halaman detail, pill Putar semua (`DetailPlayAll`) | `draw.rs:4698` | `play` | pill | via `pill_btn`, aman |
| 6 | Tab playlist, tombol putar baris (`PlPlay`) | `draw.rs:5208` | `play` | 18 | via `icon_btn` → `App::icon`, aman |
| 7 | Playlist Builder, pill Buat playlist (`BuilderGenerate`) | `draw.rs:5706` | `play` | pill | via `pill_btn`, aman |
| 8 | Playlist Builder, pill Putar (`BuilderPlay`) | `draw.rs:5756` | `play` | pill | via `pill_btn`, aman |
| 9 | Detail playlist, pill Putar semua (`PlPlayAll`) | `draw.rs:5945` | `play` | pill | via `pill_btn`, aman |
| 10 | Menu lagu, baris Play next (`TrackPlayNext`) | `draw.rs:6041` | `play` | menu | via menu → `App::icon`, aman |
| 11 | **Bottom bar transport** Prev / PlayPause / Next | `draw.rs:8991/9001/9011` | `skip-back` 24, `play`/`pause` 28, `skip-forward` 24 | via `icon_btn`, aman — ini situs di gambar acuan |
| 12 | Fullscreen transport Prev / PlayPause / Next | `draw.rs:10143/10155/10165` | `skip-back` 26, `play`/`pause` 32, `skip-forward` 26 | via `icon_btn`, aman |
| 13 | Mini player transport Prev / PlayPause / Next | `draw.rs:10409/10421/10431` | `skip-back` 22, `play`/`pause` 26, `skip-forward` 22 | via `icon_btn`, aman |
| 14 | Tray flyout transport Prev / PlayPause / Next | `flyout.rs:630/643/653` | `skip-back` 24, `play`/`pause` 30, `skip-forward` 24 | via `ctrl_btn` → `Flyout::icon`, aman |

Total 14 situs gambar (4 transport × bottom bar/fullscreen/mini/flyout
+ 10 situs `play`/`pause` tunggal). Nol situs bermasalah. Ikon `shuffle` /
`repeat` / `repeat-1` (mode-cycle) TIDAK termasuk item ini — tetap stroke,
sesuai spek ("Ikon lain tetap stroke").

## 6. ⚠️ TINDAK LANJUT WAJIB — di luar batas file worker ini (src/ dilarang)

Dua tempat di `src/` masih mengacu ke geometri STROKE lama dan HARUS
disinkronkan worker lain / parent sebelum build — kalau tidak, mask SOLID
tetap tampil, tapi (a) ukuran optiknya salah skala dan (b) tes lib gagal:

1. **`src/app/mod.rs` `icon_bbox`** — ganti 4 nilai ke bbox baru §3:
   `play (24,12,56,72)`, `pause (24,16,49,65)`,
   `skip-back (16,16,61,64)`, `skip-forward (20,16,61,64)`.
   Dampak kalau lupa: `App::icon`/`Flyout::icon` menghitung
   `scale = size*0,84 / max(bw,bh)` dari bbox lama (lebih besar) →
   ikon SOLID tampil ~7–12% lebih kecil dari seharusnya + pusat
   sedikit geser (bbox lama x=20 vs baru 24 buat play, dst).
2. **`src/lib.rs` tes mask** (`bbox(play)` dkk. + `assert!(play[48*96+48] < 40,
   "play masih isi penuh")` dkk.) — tes ini MENEGASKAN hollow dan AKAN
   GAGAL dengan mask baru: bbox lama + pusat harus kosong. Update ke
   bbox §3 + balik asersi pusat jadi penuh (`> 200`, kayak `heart-fill`),
   dan perbarui komentar "Tengah segitiga play/skip harus kosong".

Saya tidak menyentuh keduanya karena tugas ini melarang tulis `src/`
(boleh baca/grep saja). Mask + script di commit ini sudah benar berdiri
sendiri; sinkronisasi `src/` adalah satu langkah kecil terpisah.

## 7. Yang JUJUR belum terbukti

- **Tampilan SOLID live di laptop: BELUM.** VM saja (sesuai tugas).
  Yang terbukti di VM: mask 96×96 solid, bbox, dan contact sheet.
  Yang belum: build exe → install → screenshot bottom bar / fullscreen /
  mini player / tray flyout di laptop Mr Wan, dan verdict dia bahwa
  transport sekarang solid sesuai gambar acuan.
- **Ukuran optik live** juga bergantung pada sinkronisasi `icon_bbox` §6 —
  sebelum itu dikerjakan, jangan klaim ukuran tampilnya sudah pas.
- Tes Rust (`cargo test`) BELUM dijalankan ulang sesudah perubahan ini —
  dan memang AKAN ada 1 tes gagal (`src/lib.rs` mask test, §6.2) sampai
  asersinya diperbarui; itu ekspektasi, bukan temuan baru.
- `cargo fmt` TIDAK dijalankan (dilarang — tree pasca-`cargo fmt`).
