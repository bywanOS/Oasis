# Fix batch 5 item 2 (w2) — Thumbnail artis: IMPLEMENTASI

Versi tetap 0.1.56. Branch `fix5-w2`. VM saja — tidak install/publish/SSH.

## Ringkas

Lingkaran artis Home + baris halaman "Semua artis" sekarang berfoto dari
server YouTube Music. Foto di-resolve SEKALI per nama (search 1 panggilan),
di-cache disk + memori, digambar di-clip lingkaran; inisial huruf tetap jadi
fallback kalau foto belum ke-load / server tidak kirim / nama tidak cocok.

## Rute yang dipilih — B1 (kartu teratas search) + B2 (halaman artis)

| Rute | Hasil probe nyata 2026-12-16 | Keputusan |
|---|---|---|
| (a) Kartu artis UC di `parse_home` | Kartu `musicTwoRowItemRenderer` UC MEMANG bawa thumbnail (`/thumbnailRenderer/musicThumbnailRenderer/thumbnail/thumbnails`), tapi `home_artists` dihitung dari **nama artis lagu** (disukai + antrean + rekomendasi), bukan dari kartu shelf — tidak ada pemetaan nama-ke-kartu yang bisa diandalkan. | **DITOLAK** |
| (b1) Search-by-name | Baris artis bawa avatar persegi; kartu teratas `musicCardShelfRenderer` = pilihan server sendiri (judul persis + `thumbnailCrop: CIRCLE`). | **UTAMA** |
| (b2) `artist_page` header | `musicImmersiveHeaderRenderer.thumbnail` (APK `ap.cover`, desktop `ArtistPage.cover_url`) — banner lebar `=w1440-h600`. | **CADANGAN** kalau B1 tidak bawa foto |
| APK | `Innertube.java:795-820` `artistPage()` ambil cover dari header (`=w1080-h1080`); `parseCard`/`parseResponsiveCard` ambil thumbnail kartu. Desktop sudah mem-parse keduanya (`largest_thumb`, `parse_playlist_card`) — yang belum ada hanya pemakaian buat lingkaran artis. | Petunjuk rute, terkonfirmasi |

### Bukti struktur respons nyata (VM, 2026-12-16)

- Search "Tulus": kartu teratas judul `Tulus`, subjudul `Artis • 51,1 jt
  audiens bulanan`, browseId `UC_DHlXllTSMB8pTC38_leFg`, thumbnail
  `yt3.googleusercontent.com/…=w120-h120-p-l90-rj`, `thumbnailCrop:
  MUSIC_THUMBNAIL_CROP_CIRCLE`. Baris artis di `itemSectionRenderer`:
  kolom 2 `Artis • 8,65 rb subscriber`, avatar `=w60-h60` / `=w120-h120`.
- Browse `UC7Q4a29g7y4eqsN1FpBYU8g` ("Tulus M", channel LAIN): header
  `Tulus M`, thumbnail banner `…=w1440-h600-p-l90-rj` … `=w2880-h1200`.
- Kedelapan artis gambar acuan ter-resolve via kartu teratas (nama persis):
  NIKI `UCFeCzD2Fqr3jlMcGTt0Jnlg`, Denny Caknan `UCrXRY_7SVVmc6TykwhRGUNQ`,
  Tulus `UC_DHlXllTSMB8pTC38_leFg`, Raim Laode `UC2ArcMzVC3E4X_hTXpQNzlg`,
  NOAH `UCCMnLkUAdm_NGMDTTC-nvDQ`, Jeyma Monica `UCFAoslxAx04SAVEDrJpnTlQ`,
  Backstreet Boys `UCQsJi7L4_zXzYRN2X0Fw3Zg`, Adrian Khalif
  `UCFYKl1_rI8Yf2o-y9xozcFw`.

### Pelajaran probe — pencocokan nama WAJIB persis

Ranking longgar ("mengandung nama" / UC pertama, seperti `artist_search`
lama) SALAH ARTIS, terbukti pada 8 nama: `NOAH` → Noah Kahan,
`Denny Caknan` → NDX A.K.A, `Backstreet Boys` → \*NSYNC,
`NIKI` → Niki El Poeta Obsesionado, `Tulus` → (tanpa kartu teratas) tidak
ketemu. Maka `parse_artist_search_thumb` hanya menerima: (1) kartu teratas
judul persis, (2) baris artis nama persis (normalisasi lowercase + spasi).
Tidak cocok = `Err` → inisial huruf, JANGAN foto orang lain.

### Dua temuan URL avatar

1. **Segmen `-p` wajib dipertahankan.** `=w224-h224-l90-rj` → server
   mengembalikan 224×126, `=w224-h224-p-l90-rj` → 224×224 (terbukti
   unduh langsung). `avatar_url_sized()` baru di `lib.rs` mempertahankan
   `-p` + segmen lain (`-l90-rj`, `-c-k-no`); `cover_url_sized` lama
   membuangnya. Dipakai buat lingkaran artis.
2. **Avatar generik dibuang.** Adrian Khalif sempat dapat
   `gstatic …/artist_avatar@1200.png` (siluet abu-abu) — URL mengandung
   `artist_avatar` diperlakukan tidak ada foto (filter di B1 + B2).

### Cache

- Disk `artist-thumbs.json` di samping `settings.json` (pola
  `wave-cache.json` peaks.rs), cap 32 entri, kunci nama lowercase,
  nilai `cover_url` boleh `None` (= server tidak kirim foto, browseId
  tetap kesimpan — jangan resolve ulang tiap sesi).
- Memori `App::artist_thumbs` (nama lowercase → `Option<String>`).
- Gambar: pipeline thumb yang sudah ada (`fetch_thumb_urls` tier kecil
  160/decode 96, `thumbs`/`thumbs_big` LRU) — kunci = URL hasil
  `avatar_url_sized(url, 160)`.
- Worker: SATU spawn sekuensial buat semua nama yang hilang
  (`maybe_fetch_artist_thumbs`, dipanggil pas `draw_home` sesudah
  `home_artists` dihitung). Nama gagal jaringan = `artist_thumb_dead`
  sesi ini (tidak dihantam tiap frame); kegagalan TIDAK masuk cache disk.
- Gambar lingkaran: `cover_circle` (clip ellipse ala vinyl fullscreen) +
  `artist_photo` (balik false → pemanggil gambar inisial).

## File:fungsi yang diubah

- `src/innertube.rs` — `ArtistThumb`, `artist_thumb()` (B1+B2),
  `parse_artist_search_thumb()`, `parse_top_card_thumb()`,
  `collect_artist_thumbs()`, `is_placeholder_avatar()`, `norm_name()`;
  tes: 7 baru (kartu teratas, nama persis, tolak nama mirip, avatar
  generik, tanpa foto tetap bawa id, tanpa baris UC, cover header B2).
- `src/artist_thumbs.rs` (BARU) — cache disk `artist-thumbs.json`
  (`cache_path`, `cached_at`, `cache_at`, `load_entries_at`, `key_of`);
  tes: 2 (miss→hit + tanpa foto, timbang ulang + cap 32).
- `src/lib.rs` — `pub mod artist_thumbs`; `avatar_url_sized()` + tes 1.
- `src/app/mod.rs` — field `artist_thumbs` / `artist_thumb_fetching` /
  `artist_thumb_dead` / `artist_thumbs_disk_loaded`; `Msg::ArtistThumbs`.
- `src/app/actions.rs` — `maybe_fetch_artist_thumbs()`; handler
  `Msg::ArtistThumbs` (memori + cache disk + dead).
- `src/app/draw.rs` — `cover_circle()`, `artist_photo()`; dipakai
  `draw_artist_strip` (lingkaran 84) + `draw_all_artists` (lingkaran 40);
  trigger `maybe_fetch_artist_thumbs()` di `draw_home`; komentar lama
  "server tidak kirim" diperbarui. Geometri/nama/desain TIDAK berubah
  (98/2).

## Tes + hasil (VM, 2026-12-16)

- `cargo test`: lib **131 passed** (baseline 121 + 10 baru), 1 ignored;
  helper (oasis-updater) **2 passed**; core `tests/core.rs` **26 passed**;
  **0 gagal**.
- Catatan baseline: brief tugas menyebut "core 42", tapi `tests/core.rs`
  di HEAD repo ini berisi 26 tes (`grep -c #\[test\]` = 26, sama sebelum
  dan sesudah perubahan saya) — bukan regresi dari item ini.
- `cargo check --target x86_64-pc-windows-gnullvm`: **Finished, 0 error**.
  7 warning semuanya pre-existing (`romanize.rs`, `mod.rs:2654/63/297`,
  `actions.rs:1304`) — nol dari kode baru.
- Tidak ada `cargo fmt` (dilarang di repo ini).

## Bukti

- `docs/batch56-fix5/fix5-w2-mock-artists.png` (1240×1040) — SIMULASI,
  bukan screenshot aplikasi: strip "Recommended artists" 8 lingkaran
  berfoto + halaman "Semua artis" 8 baris berfoto + contoh fallback
  inisial. Foto = thumbnail server nyata (diunduh 2026-12-16, 224×224).
- Skrip probe (bukan bagian repo, di `/tmp/fix5w2/`): `fetch_avatars2.py`
  (resolve 8 artis via logika B1), `redownload.py`, `make_mock.py`.
  Respons search/browse mentah: `/tmp/ytm_probe.json`,
  `/tmp/ytm_browse_tulus.json`.

## Yang JUJUR belum terbukti live

- **Foto artis live di laptop Mr Wan belum terbukti.** Wine tidak bisa
  load konten Home asli (tanpa Schannel/TLS → empty state); bukti di sini
  = unit test + probe respons server nyata + mock. Butuh: install
  0.1.56 batch 5 + Home asli termuat, lalu lihat lingkaran "Recommended
  artists" + halaman "Semua artis" — foto muncul sesudah worker resolve
  (1 search per nama) + fetch thumbnail; nama yang tidak cocok persis
  tetap inisial.
- **Kecepatan/rasa:** 8 nama = maks 8 search + (kalau perlu) browse
  header, sekali per nama per sesi pertama, lalu cache disk. Dampak RAM:
  8 bitmap tier kecil (decode 96) di LRU `thumbs` (cap 36) — belum diukur
  live.
- **Catatan curl VM:** `curl` ke Innertube dengan key repo (`WEB_REMIX_KEY`
  di `src/innertube.rs`) mengembalikan 000 (empty reply) dua kali dari VM,
  sementara key publik standar bekerja (200). Aplikasi memakai
  `http_agent()` sendiri (ureq + pool, jalur yang sama dengan Home yang
  terbukti jalan live di laptop) — kemungkinan artefak egress VM/curl,
  BUKAN bukti key mati. Kalau live nanti resolve artis gagal massal,
  cek ini dulu.
- Nama strip panjang ("Backstreet Boys") memang mepet di pitch 100px —
  perilaku layout lama, bukan bagian item ini (98/2, tidak diubah).

## Catatan buat koordinator (di luar item 2)

Selama kerja, `~/MEMORY.md` berubah dari sesi lain: batch 5 bertambah
item 8 (baris lagu "+□□" tofu + tab ">" kepotong) dan item 9 (ikon lirik
kebesaran). Saya TIDAK mengerjakannya — hanya dicatat di sini.
