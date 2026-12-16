# Oasis 0.1.56 — fix batch 5, worker W3: ITEM 3 + ITEM 5 + ITEM 9

Repo: `~/workspace/music-player-bywan-fix5-w3`, branch `fix5-w3`.
Versi tetap **0.1.56** (Cargo.toml tidak diubah). VM saja — tidak install,
tidak publish, tidak SSH, tidak sentuh cursor. `cargo fmt` TIDAK dijalankan.

## Ringkasan perubahan

| Item | Perubahan | File:fungsi |
|---|---|---|
| 3 | Pill "← Kembali" di halaman "Semua artis" DIHAPUS; judul naik y=72 → 14 | `src/app/draw.rs:draw_all_artists` |
| 5 | "Fullscreen" DIHAPUS dari menu titik-tiga; menu tinggal Sleep timer + Mini player; tinggi 148 → **104px** | `src/app/draw.rs:draw_more_menu`, `src/lib.rs:more_menu_h` (baru) |
| 9 | Ikon lirik `quote` player bar 24.0 → **20.0**, sama kayak ikon bar lain | `src/app/draw.rs:draw_nowbar` (+ komentar), `AGENTS.md` (koreksi klaim lama) |

## ITEM 3 — Double back (hapus pill "← Kembali" di Semua artis)

`draw_all_artists`: blok `pill_btn(..., "Kembali", Action::DetailBack)` dihapus,
`let top = 72.0` → `14.0`. Judul "Semua artis" (14–50), subjudul (52–72),
`list_top = top + 72` = 86. Tidak ada yang lain berubah di halaman ini.

Aman karena halaman ini **hanya** masuk lewat `nav.push(Route::AllArtists)`
(`src/app/actions.rs`, `Action::AllArtists`), jadi history back selalu ada —
window back (pill titlebar `arrow-left`, `Action::NavBack` → `go_back()`)
menangani navigasi ini. Tes baru `nav::tests::semua_artis_selalu_punya_history_back`
mengunci invarian itu.

### HASIL AUDIT pill "Kembali" in-page (grep "Kembali" di src/app/)

| # | Lokasi | Fungsi (aksi) | Keputusan |
|---|---|---|---|
| 1 | `draw.rs` ~4566 `draw_all_artists` | `DetailBack` → `go_back()` (history) | **DIHAPUS** — duplikat murni window back; masuk halaman selalu push history (tes di atas) |
| 2 | `draw.rs` ~4244 `draw_artist` (halaman artis) | `DetailBack` → `go_back()` kalau ada history, kalau tidak tutup `artist_page`/`detail` | **DIBIARKAN** — di jalur normal duplikat window back juga, TAPI punya fallback tutup-halaman saat history kosong yang window back tidak punya, dan coretan Mr Wan cuma di Semua artis. Perlu keputusan koordinator/Mr Wan kalau mau dihapus. |
| 3 | `draw.rs` ~4654 `draw_detail` (detail playlist/album) | `DetailBack`, sama kayak #2 | **DIBIARKAN** — alasan sama kayak #2; judul halaman juga dihitung dari `back.right + 12`, jadi hapus = reflow judul. |
| 4 | `draw.rs` ~5379 `draw_builder` (Playlist Builder) | `BuilderBack` → `builder_open = false` | **DIBIARKAN** — BUKAN navigasi history; Builder itu mode flag, window back tidak menutupnya (malah pindah tab). |
| 5 | `draw.rs` ~5906 `draw_playlist_detail` | `PlBack` → `pl_open = None` | **DIBIARKAN** — BUKAN navigasi history; detail playlist itu mode dalam tab Playlist, window back akan pindah tab, bukan menutup detail. |
| 6 | `draw.rs` ~8018 `draw_np_queue` (Queue expanded) | `QueueExpand` → keluar mode expand ("Kembali ke Now Playing", Esc juga) | **DIBIARKAN** — BUKAN navigasi history; menutup expanded view (sesuai instruksi tugas). |
| — | `draw.rs` ~889 titlebar | `NavBack`/`NavFwd` (pill arrow-left/right) | **DIBIARKAN** — ini window back-nya sendiri, bukan duplikat. |
| — | `actions.rs` ~2054/2063, `draw.rs` ~6734 | status/tooltip teks "Kembali ke..." | Bukan pill — tidak diubah. |

## ITEM 5 — Fullscreen double (hapus dari menu titik-tiga)

`draw_more_menu`: baris `("maximize", "Fullscreen", Action::FullscreenToggle)`
dihapus. Array `rows` 3 → 2 (`SleepMenu`, `MiniToggle`). "Tambah ke playlist" +
"Antrean" **tetap tidak ada** (batch 3) — diverifikasi: array akhir tepat 2 baris.
Tombol fullscreen player bar (`draw.rs` ~9136, ikon `maximize` 20.0,
`Action::FullscreenToggle`) dan mode fullscreen Now Playing TIDAK diubah —
handler `FullscreenToggle` tetap dipakai di sana.

Tinggi menu: `mh = oasis::more_menu_h(rows.len())` — helper baru di `src/lib.rs`:
`16.0 + rows * 44.0`. 2 baris → **104px** (dulu 148 buat 3 baris, 236 buat 5 baris).
Rumus lama inline `16.0 + rows.len() * 44.0` diganti panggilan helper supaya
angkanya dites unit (tes `contrast_tests::menu_titik_tiga_dua_baris_tinggi_104`:
2→104, 3→148, 5→236, 0→16).

## ITEM 9 — Ikon lirik kebesaran (Mr Wan 14:09 WIB)

### Akar masalah (terukur, bukan tebak)

- `draw_nowbar` (~9063): ikon `quote` digambar `icon_btn(..., "quote", 24.0, ...)`
  sementara tetangga segrup kanan: mode/shuffle 20.0, `list-music` 20.0,
  speaker 20.0, `maximize` 20.0 (ellipsis 22.0).
- `App::icon` (`draw.rs` ~399) menormalkan dimensi bbox terbesar ke
  `0.84 * size`, pusat bbox di tengah. Jadi `size` = ukuran optik:
  quote 24 → tinta 20,2px, tetangga 20 → 16,8px (**20% lebih besar**).
- Mask `.alpha` terukur (Python, ambang alpha>40, sama kayak generator
  `--check`): `quote` 81×81, `shuffle` 89×89, `list-music` 81×57 —
  **persis sama** dengan `icon_bbox` di `src/app/mod.rs`. Jadi bbox
  BUKAN penyebab; satu-satunya penyebab = angka 24 vs 20.
- Klaim lama di `AGENTS.md` ("optik 23, glyph 80×59 lebih pendek dari
  speaker") SALAH dua-duanya: kode memakai 24 (bukan 23), mask Lucide
  quote terukur 81×81 (bukan 80×59) — hampir sepenuh box kayak ikon lain.
  Baris itu dikoreksi di `AGENTS.md` (tetap: quotes DIPERTAHANKAN, ukuran
  sekarang 20 = ikon bar lain, rujukan Mr Wan 14:09 WIB).
- Pengukuran dari screenshot Mr Wan (`image-755412ac.png`, 156×53):
  shuffle 16px, list-music 16px, **quote 20px**, speaker 14px.
  Rasio 20/16 = 1,25 ≈ 24/20 + pembulatan — cocok dengan akar di atas.

### Audit pemakaian ikon lirik lain

- `"quote"` cuma dipakai di **satu** tempat: player bar (`draw.rs` ~9063).
  Fullscreen Now Playing tidak punya tombol lirik quote; Settings
  ("Panel lirik") pakai pill teks "Tutup/Buka lirik" (`draw.rs` ~3052,
  tanpa ikon). Jadi tidak ada tempat lain yang ikut kebesaran — fix satu
  angka ini menutup item 9.

### Perbaikan

`"quote", 24.0` → `20.0` di `draw_nowbar`. Transport tengah (skip 24,
play 28) TIDAK diubah — itu grup tengah yang memang lebih besar, bukan
tetangga quote. Komentar di atas baris diperbarui (dulu "DIPERTAHANKAN
ukuran optik 24").

### Bukti ukur sesudah fix (render Wine ASLI, bukan cuma mock)

`fix5-w3-wine-after.png` (jendela 1174×754) + zoom
`fix5-w3-wine-after-nowbar-zoom.png` — tinggi tinta terukur dari piksel:
skip-back 20, play 24, skip-forward 20, **shuffle 16, list-music 12,
quote 16, speaker 14, maximize 16**. Quote 16px = shuffle 16px =
maximize 16px. (list-music 12px dan speaker 14px itu bentuk glyph-nya
yang memang pendek/lebar — max-dim ternormalisasi sama 16,8px.)

## Tes

- `cargo test`: **lib 123 passed + 1 ignored** (baseline 121+1; +2 tes baru:
  `menu_titik_tiga_dua_baris_tinggi_104`, `semua_artis_selalu_punya_history_back`),
  **helper 2 passed**, **core 26 passed**, 0 gagal.
- Catatan jujur soal angka baseline: tugas menyebut "core 42", tapi
  `tests/core.rs` di worktree ini berisi **26** `#[test]` — di HEAD
  (sebelum edit saya) juga 26, tidak berubah. Saya laporkan 26 apa adanya;
  koordinator mohon rekonsiliasi angka 42 itu (mungkin dari repo lain).
- `cargo check --target x86_64-pc-windows-gnullvm`: **OK** (selesai, 4 warning —
  semuanya pra-ada, bukan dari edit saya: `romanize.rs` unreachable pattern,
  `mod.rs:2627` parens, `actions.rs:1255` `fetched` never read,
  `search_pill_w`/`SearchPill` dead code).
- `cargo build --target x86_64-pc-windows-gnullvm` (debug, BUKAN release):
  selesai 5m43s, `Oasis.exe` 115.358.720 byte — dipakai buat screenshot Wine,
  tidak di-commit.

## Bukti (docs/batch56-fix5/)

- `fix5-w3-lyrics-icon-before.png` / `fix5-w3-lyrics-icon-after.png` —
  mock PIL (rumus `App::icon` + mask `.alpha` asli, dilabeli SIMULASI):
  sebelum quote 22px vs shuffle 18px; sesudah quote 18px = shuffle 18px.
- `fix5-w3-more-menu-before.png` / `fix5-w3-more-menu-after.png` —
  mock PIL menu: 3 baris 148px → 2 baris 104px.
- `fix5-w3-allartists-before.png` / `fix5-w3-allartists-after.png` —
  diagram geometri halaman (pill 14–54 dihapus, judul 72 → 14).
- `fix5-w3-mock.py` — script mock di atas.
- `fix5-w3-wine-after.png` + `fix5-w3-wine-after-nowbar.png` +
  `fix5-w3-wine-after-nowbar-zoom.png` — **screenshot Wine ASLI**
  (debug exe + `libunwind.dll` dari llvm-mingw di samping exe,
  Xvfb :99 1400×900). Home empty state ("Mata airnya lagi kering",
  native-tls −2146762480) seperti biasa di Wine.
- Tidak ada `fix5-w3-wine-before.png`: Wine "before" butuh build debug
  kedua dari kode dasar (~6 menit + CPU lagi) — keadaan sebelum sudah
  dibuktikan screenshot Mr Wan sendiri (`image-755412ac.png`, quote
  20px vs shuffle 16px) + mock di atas.

## Yang JUJUR belum terbukti live

- Semua perubahan ini **belum terlihat di laptop Mr Wan** — butuh install
  + verifikasi live sesudah batch 5 di-ACC (koordinator yang build final).
- Halaman "Semua artis" tanpa pill + judul y=14: belum pernah dirender
  nyata di mana pun (di Wine, Home empty state sehingga `home_artists`
  kosong dan halaman ini tidak bisa dibuka — temuan yang sama kayak
  fix batch 4). Yang terbukti: kode (pill dihapus, `top = 14.0`),
  invarian history (tes nav), dan diagram geometri.
- Menu 2 baris 104px: belum diklik nyata (di Wine tidak ada alat klik —
  `xdotool`/Xlib tidak tersedia; klik manual di laptop yang membuktikan).
  Yang terbukti: array rows = 2, `more_menu_h(2) = 104` (tes unit),
  mock PIL rumus sama.
- Ikon quote 20: **terbukti di render Wine asli** (16px = tetangga).
  Tampilan di layar laptop (DPI/font Segoe UI tidak berpengaruh ke ikon —
  ikon dari mask, bukan font) tinggal konfirmasi visual Mr Wan.
- RAM pas muter, klik back di AllArtists di laptop, klik menu di laptop:
  belum — butuh install live.
