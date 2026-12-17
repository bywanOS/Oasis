# Oasis 0.1.56 — batch 10 "PERKAYA ISI": laporan akhir merge W3 + W4

- **Worktree merge:** `~/workspace/music-player-bywan-fix10-merge`, branch **`batch10-merge`** (bukan `batch10` — lihat §7 soal nama branch).
- **Base:** `f07358d` (batch10: merge diagnosis Library Fase 1).
- **Merge W3:** `951a2c8` ← `bc3dcae` (fix10-w3: parser + model + `home_rich`).
- **Merge W4:** `eefe1c5` ← `9e79d56` (fix10-w4: render baris artis + klik per kind).
- **Exe:** `274820ba85f7a9f0712a98840c354a87d736f7ebda04d47fd23a30dcca2a0fb6`, **4.356.608 B**.
- **Version resource (dari biner PE, VS_FIXEDFILEINFO):** FileVersion **0.1.56.0**, ProductVersion **0.1.56.0**.
- **Updater rebuild:** `4bac694e2cb5c8d3750f8c3f2ed58ada0e92602325cb6fe9792f7a636e6e5543`, 445.440 B — **JANGAN INSTALL. Pakai updater laptop `34b5b7f3…` seperti pola batch 5/6/8/9.**
- **Tes (log: `docs/batch56-fix10/run-fix10.log`):** lib **146 passed + 1 ignored**, helper **2 passed**, core **32 passed**, **0 failed**. Baseline batch 9b: lib 145, core 26 → +1 lib (`parse_dur_id_text`), +6 core (fixture Explore/Charts/Home + order + dedup + key).
- **`cargo check --target x86_64-pc-windows-gnu --bin Oasis` + `--tests`: 0 error.** 2 tes unit baru W4 ikut terkompilasi.
- **Warnings baru: 0.** Semua warning yang muncul pra-ada (lihat §5).

## 1. Apa yang masuk (gabungan W3 + W4)

### W3 — parser + model + `home_rich()` (laporan: `BUILD-W3.md`)
- `CardKind { Playlist, Album, Artist, Video }` (default Playlist = perilaku lama kartu VL). **Tidak ada varian `Episode`** — episode podcast diparse jadi `Track` di `section.songs` (lihat §6).
- `PlaylistCard` tambah `kind` + `video_id: Option<String>` (hanya kartu Video); `key()` tetap `"pl:{browse_id}"`, kartu Video tanpa browseId → `"vid:{video_id}"`.
- `HomeSection` tambah `artists: Vec<PlaylistCard>` — kartu artis pisah dari `playlists`.
- Parser baru: twoRow MPRE → Album, UC → Artist, OMV watchEndpoint → Video; `parse_responsive_card` (MPRE/UC/VL tanpa videoId); `parse_episode_track` (multiRow → Track, durasi Indonesia via `parse_dur_id_text`: "1 j, 2 mnt" → 3720, "44 mnt" → 2640, "12 mnt, 18 dtk" → 738).
- `home_rich()` (tamu): `home()` + Explore (`FEmusic_explore`) + Charts (`FEmusic_charts`), urutan lewat `order_rich_sections` (pure, dites). Endpoint gagal = seksi dilewati + log ke `error.log`, bukan fatal. `home_rich_auth(cookie)` sudah ditulis tapi **belum di-wire** (lihat §4).
- SATU call site diubah: `load_home` cabang tamu `home()` → `home_rich()` (`src/app/actions.rs:920`, terverifikasi di tree merge).

### W4 — render + klik per kind (laporan: `BUILD-W4.md`)
- `draw_section_artist_strip` baru (`src/app/draw.rs:2294`): lingkaran 84 px, tinggi baris 112 px, step 96 px, lewat plumbing generik batch 9 (chevron 1 kartu/klik, 1400 ms, tanpa snap). Scroll/geometri per seksi via `StripKind::HomeSecArtists(usize)` baru. Foto utama dari `card.cover_url` (eksak server), fallback cache `artist_thumbs`, terakhir inisial.
- Dispatch klik per kind (`home_card_target`, `src/app/actions.rs:85`): Playlist → detail jalur lama; Album → detail jalur lama (status "Membuka album …"); Artist → `open_artist_by_id` (UC eksak); Video + `video_id` → `play_home_video` (Track baru, `Source::YouTube`, `queue.set(vec![track], 0)` + `play_current()`); Video tanpa id → status jujur, bukan kartu mati.
- `Action::HomeArtistCard(si, i)` baru — klik lingkaran baris artis seksi → halaman artis.
- `featured_playlist()` kini hanya Playlist/Album (guard, `actions.rs:724`).
- Mood chips: **hardcoded 7 chip, dibiarkan** (`draw.rs:4106`), tidak pakai `categories()` (dipakai halaman Explore).
- 2 tes unit baru di `src/app/actions.rs` (`home_card_target_per_kind`, `video_track_artist_ambil_bagian_pertama`).

### Urutan 10 seksi Home tamu (kontrak INVESTIGASI.md §7, ditegakkan `order_rich_sections`)
1. Mix lagu (20 lagu) 2. Throwbacks (10 kartu Playlist) 3. Trending (20 lagu) 4. Album & single terbaru (24 Album) 5. Artis teratas (40 Artist, baris lingkaran) 6. Album teratas (50 Album) 7. Episode populer (24 Track podcast) 8. Tangga lagu video (4 kartu) 9. Genre (8 kartu Playlist) 10. Video musik terbaru (24 Video). Angka dari fixture probe 2026-12-17 10:10 WIB — rotasi server bisa menggeser (lihat §8).

## 2. Merge — bukti, bukan klaim
- Kedua merge `--no-ff`, **tanpa konflik**: `actions.rs` auto-merge (W3 1 baris call site + W4 handler/dispatch). Tree bersih sesudah merge (hanya `run-fix10.log` untracked, kini di `docs/batch56-fix10/`).
- Integritas merge diverifikasi langsung di tree gabungan (grep, bukan kata worker): call site `home_rich()` di `actions.rs:920`; `home_card_target` + `play_home_video` + `open_artist_by_id` + `HomeArtistCard` ada; `draw_section_artist_strip` + `HomeSecArtists` ada; `CardKind` 4 varian di `src/model.rs:80`.
- Diff merge vs base `f07358d`: **12 file, +1315/−30** — persis cakupan W3 + W4 (model, innertube, lib, actions, draw, mod, tests/core, 3 fixture, 2 laporan worker). Tidak ada file lain berubah.
- Repo utama **tidak disentuh**: `stash@{0}` (lyrics) utuh, perubahan uncommitted (`.gitignore`, `README.md`, `android/*`) tidak berubah.

## 3. Behavior changes — butuh ACC Mr Wan sebelum install
1. Home tamu (guest) kini 10 seksi, bukan 2 — Mix lagu, Throwbacks, Trending, Album & single terbaru, Artis teratas, Album teratas, Episode populer, Tangga lagu video, Genre, Video musik terbaru.
2. Baris artis baru "Artis teratas" — lingkaran 84 px, klik buka halaman artis.
3. Klik kartu "Video musik terbaru" langsung memutar videonya — dan antrean saat ini DIGANTI dengan satu track itu saja (`queue.set` satu lagu). Beda dengan klik lagu biasa yang mengantrekan seksi.
4. Klik kartu Album (MPRE) membuka halaman detail album (8–10 lagu; baru terbukti parsing browse tamu, klik live penuh belum terbukti).
5. Episode podcast muncul sebagai baris lagu di "Episode populer" — durasi panjang (mis. 1 jam+), artis = nama acara; klik = putar seperti lagu.
6. Tombol Play/Shuffle Featured kini hanya mengambil kartu Playlist/Album — kalau kartu pertama sebuah seksi adalah Video/Artist, Featured tidak lagi salah membuka detail.
7. Login: TIDAK berubah — user login tetap Home personal lama tanpa 10 seksi baru (`home_rich_auth` belum di-wire; butuh keputusan lanjutan).
8. Mood chips tetap 7 hardcoded — tidak berubah.
9. Rasa slide tetap batch 9 (center-crop, tanpa snap, 1400 ms, peek 64 px) — tidak berubah.

## 4. Yang TIDAK masuk / celah yang diketahui
- **Login belum dapat seksi kaya.** `home_rich_auth(cookie)` sudah ada di `src/innertube.rs` tapi grep tree merge membuktikan **nol call site** — user login tetap Home personal lama. Wiring-nya langkah berikut, butuh keputusan koordinator.
- **Library tidak diperbaiki di batch ini** — diagnosis Fase 1 (LIBRARY.md): data lokal memang sepi (0 file lagu lokal, 1 playlist lokal "Lagu Disukai" 1 lagu, Downloads 0), bukan bug. Dua celah struktural (file lokal tidak muncul di filter Semua/Playlist; lagu tanpa tag terfilter dari Album/Artis) dicatat sebagai keputusan Mr Wan nanti.
- **Tidak masuk:** podcast MPSP sebagai kartu, Top Songs Charts (tidak ada di respons tamu), liked-playlists tamu (login-gate).

## 5. Audit warning — 0 baru
- lib 2: `romanize.rs:10` unreachable pattern + `lib.rs:33` `let mut tls` tidak perlu mut — keduanya pra-ada (di luar baris yang diubah W3; diff W3 ke `lib.rs` hanya menambah `parse_dur_id_text` + tesnya).
- bin Oasis 4 (check Windows): `romanize.rs:10`, `mod.rs:2691` parens, `actions.rs:1427` `fetched` tidak dibaca, `mod.rs:63` `search_pill_w` + `mod.rs:296` `SearchPill` tidak terpakai — semuanya pra-ada (nol baris `SearchPill` diubah merge ini; sim W4 juga mencatat 4 warning pra-ada yang sama).
- core 1: `tests/core.rs:612` `let mut c` di tes builder lama — pra-ada, bukan tes W3.
- updater 11: semua `oasis-updater.rs` tidak terpakai — pra-ada.

## 6. Koreksi atas laporan W4
- **Klaim W4 §10 "model W3 masih uncommitted" SALAH.** Saat merge, `bc3dcae` sudah commit di `fix10-w3` dengan tree bersih (diverifikasi koordinator merge sebelum merge; status W3 juga bersih). Merge dilakukan dari commit, bukan working tree. Kemungkinan W4 membaca status worktree W3 sebelum W3 commit.
- **Deviasi `Episode`: DITERIMA.** Brief W4 menyebut 5 varian termasuk `Episode`; model W3 yang nyata hanya 4 varian karena episode diparse jadi Track. W4 mengikuti model nyata — dispatch tidak butuh pola `Episode`. Kalau nanti `Episode` mau jadi varian kartu tersendiri, W3 tinggal menambahkannya dan dispatch W4 tinggal tambah satu pola. Deviasi ini **tidak menghalangi merge**.

## 7. Catatan branch
- Branch `batch10` sedang ter-checkout di worktree `~/workspace/music-player-bywan-fix10-w1` (fix7-w1, base batch 9/9b), jadi worktree merge dibuat di branch **`batch10-merge`** dari base yang sama (`f07358d`). Isi `batch10-merge` = `batch10` + merge W3 + merge W4 + laporan ini. Untuk menyatukan: fast-forward `batch10` ke commit laporan ini (atau merge `batch10-merge` ke `batch10`) — jangan hapus worktree `fix7-w1` sebelum itu.

## 8. Yang BELUM terbukti (jujur, menunggu laptop + install)
- `home_rich()` belum pernah dieksekusi live terhadap server dari build gabungan — tes hanya parse fixture. Home live harus memuat 10 seksi dengan angka sesuai fixture (± rotasi server).
- Render baris "Artis teratas" (lingkaran, foto, nama, scroll, pill) belum terbukti live.
- Klik live tiap kind: Playlist/Album detail, Artist UC, Video play, episode play — belum terbukti live. Bukti MPRE W4 baru level parsing browse tamu.
- 2 tes unit baru W4 hanya **terkompilasi** (`cargo check --tests` Windows 0 error) — tidak bisa dieksekusi di VM (binari Windows, Wine tidak ada). Bukti eksekusi logika hanya harness sekali-pakai W4 (10/10, fungsi disalin verbatim).
- RAM saat muter < 80 MB belum terukur. Rasa slide baris artis (1400 ms, tanpa snap) belum dinilai Mr Wan.
- Sim sekali-pakai W4 `~/workspace/oasis-w4-sim/` (~955 MB) masih ada — throwaway, boleh dihapus sesudah merge nyata ini (tidak dihapus merger; keputusan koordinator/parent).
- `cargo fmt` tidak pernah dijalankan di tree ini (insiden batch 4).
