# Diagnosis Library — Oasis 0.1.56 (batch 10, Fase 1 "PERKAYA ISI")

- Worktree: `~/workspace/music-player-bywan-fix10-w2`, branch `fix10-w2`, HEAD `56b47d1`
- Tanggal cek: 2026-12-17 ~10:08 WIB
- Sifat: DIAGNOSIS ONLY — tidak ada kode diubah, tidak ada install ke laptop.
- Metode: baca kode worktree + baca-HANYA-BACA settings laptop via `~/workspace/lap.sh`
  (SSH, tidak pernah SSH langsung) + hitung file audio di disk. Tidak ada file
  apa pun ditulis/diubah di laptop.

## Verdict: (a) — datanya memang sedikit

Library sedikit **bukan** karena scan rusak. Fungsi scan ada, dipanggil di semua
jalur yang benar, dan tidak ada error scan di `error.log`. Masalahnya: **tidak ada
folder lokal yang pernah dikonfigurasi (`last_folder: null`), playlist lokal cuma
1 lagu, Downloads 0, dan di disk pun tidak ada koleksi lagu musik lokal**
(0 file musik di Music/Downloads/Desktop; 15 file audio di D: semuanya rekaman
VO ALFA + TTS/cache, bukan lagu).

Angka kunci (bukti di §2):

| Sumber | Di disk / settings | Tampil di Library |
| --- | --- | --- |
| Folder lokal terkonfigurasi (`last_folder`) | `null` — tidak ada | — (scan tidak pernah jalan) |
| File lagu musik lokal di disk (lokasi dicek) | **0** | 0 |
| Playlist lokal | 1 playlist: "Lagu Disukai", **1 lagu** (`lowkey` — NIKI) | 1 baris + kartu Liked "1 lokal + N dari akun" |
| Downloads (offline) | **0** | kartu "Belum ada lagu offline" |
| Antrean sesi (`queue`, YouTube) | 20 lagu | bukan isi Library, tidak dihitung |
| `pinned_home` | 0 | strip "Disematkan" tidak tampil |

Jadi "artisnya sedikit, librarynya sedikit" = cerminan data yang memang segitu.
Tidak ada isi yang disembunyikan bug. **Jangan karang isi** (jangan tambah lagu/
artis/album dummy ke Library).

## 1. Peta sumber halaman Library (kode)

Halaman Library = `draw_playlist_tab`, `src/app/draw.rs:4904`. Judul "Library",
subjudul "Koleksi lu: lokal + akun YouTube". Filter: Semua / Playlist / Album /
Artis (`lib_filter`, `draw.rs:4927`).

| Elemen di halaman | Sumber data | Kondisi tampil | Bukti kode |
| --- | --- | --- | --- |
| Kartu "Lagu Disukai" | `playlists` cari nama `"Lagu Disukai"` (lokal) + `home_sections` judul mengandung `"disukai"` (akun) | Selalu tampil; teks `"{n} lokal + {m} dari akun"` | `draw.rs:4958-5010` |
| Kartu "Downloads" | `settings.downloads` (`Vec<DownloadedTrack>`), total byte nyata | Selalu tampil; kosong = "Belum ada lagu offline" | `draw.rs:5011-5065`, `src/downloads.rs` |
| Daftar playlist (filter Semua/Playlist) | `settings.playlists` (lokal) + kartu `"Playlist YouTube Music kamu"` dari `home_sections` (akun, `home_personal`, login saja) | Keduanya kosong → empty state "Belum ada playlist" (`draw.rs:~5210`); seksi akun kosong = seksi tidak tampil sama sekali | `draw.rs:5159-5215` |
| Filter Album | `library_albums()` dari kolam Library | Kolam kosong / tanpa tag album → empty "Belum ada album" | `draw.rs:5926-5960`, `actions.rs:92-110` |
| Filter Artis | `library_artists()` dari kolam Library, lingkaran inisial | Kolam kosong / tanpa tag artis → empty "Belum ada artis" | `draw.rs:5961-6030`, `actions.rs:108-125` |
| Tab "Lokal" (terpisah dari Library) | `local_tracks` (hasil scan folder / drag-drop / pilih file) | Selalu ada di rail; kosong = label "Belum ada folder dipilih" + tombol folder/file | `draw.rs:7176` (`draw_search_local`), `actions.rs:1879` |
| Riwayat / Terakhir diputar | **Bukan bagian Library** — tab History sendiri, dari `home_sections` judul mengandung `"Riwayat"` (server, login saja); tamu = empty "Login Google…" | — | `draw.rs:3414` (`draw_history`) |

Kolam Library (`library_pool`, `src/app/actions.rs:64-90`): gabungan
**playlist lokal + `local_tracks` + lagu disukai akun**, deduplikasi per `key()`.
Artis/album **hanya** dari kolam ini — tidak ada daftar artis dari server di
halaman Library.

### Dua celah struktural (bukan penyebab "sedikit" saat ini, tapi bikin Library terasa lebih kosong)

1. **File lokal tidak tampil sebagai daftar di halaman Library.**
   Di filter Semua/Playlist, `local_tracks` tidak dirender sama sekali — hanya
   playlist lokal + playlist akun. File lokal baru kelihatan lewat filter
   Album/Artis (kolam) atau tab "Lokal" yang terpisah. Kalau user punya 100 file
   lokal tapi 0 playlist, halaman Library tetap menampilkan empty "Belum ada
   playlist".
2. **Lagu tanpa tag hilang dari Album/Artis.** `library_albums()` skip lagu
   dengan `album` kosong; `library_artists()` skip lagu dengan `artist` kosong
   (`actions.rs:92-125`). `track_from_file` (`src/local.rs:44-76`) mengisi
   artis/album dari tag lofty; file tanpa tag = artis/album kosong = tidak
   muncul di kedua filter itu. File hasil unduhan/rip tanpa tag adalah kasus umum.

### "Lagu Disukai" — playlist lokal persisten

- Disimpan di `settings.playlists` (`src/settings.rs`, field `playlists`,
  `#[serde(default)]`), persistensi lewat `save_settings()`.
- **Tidak dibuat otomatis saat start.** Playlist `"Lagu Disukai"` baru dibuat
  (insert di indeks 0) saat user pertama kali like lagu —
  `toggle_like_track`, `src/app/actions.rs:3516-3533`. Kalau belum pernah like,
  playlist ini tidak ada; kartu Liked tetap tampil dengan hitungan 0.
- Toggle like: hati player bar / menu lagu; `is_liked` cek `key()` di playlist
  itu (`actions.rs:58-62`). Klik kartu Liked → `Action::LikedSongs` →
  `open_local_detail("Lagu Disukai")` (`actions.rs:2022-2027, 385-425`): pakai
  playlist lokal kalau ada, kalau tidak pakai seksi akun "disukai", kalau tidak
  ada keduanya dan belum login → status "butuh login Google dulu".

## 2. Settings + data nyata di laptop (bukti)

File: `%APPDATA%\Oasis\settings.json` (7.160 byte, dibaca 2026-12-17 ~10:08 WIB
via `lap.sh`, disalin ke `/tmp/oasis-settings.json` di VM untuk dihitung —
laptop tidak ditulis apa pun).

- `last_folder`: **`null`** → tidak ada folder lokal terkonfigurasi sama sekali.
  Ini temuan utama sisi settings.
- `playlists`: **1** — `"Lagu Disukai"` isi **1 lagu**: `lowkey` — NIKI
  (YouTube). Tidak ada playlist buatan lain.
- `downloads`: **[] (0)**.
- `queue`: 20 lagu YouTube (antrean sesi, bukan Library). `pinned_home`: 0.
  `hidden_tracks`/`hidden_artists`: 0.
- Tidak ada folder legacy `%APPDATA%\MusicPlayerBywan\settings.json`
  (`Test-Path` = False) — migrasi bukan faktor.
- `%APPDATA%\Oasis\error.log` (5 baris terakhir): hanya error stream
  (403 / timeout / `LOGIN_REQUIRED`) — **tidak ada satu pun error scan lokal**.
  Konsisten dengan scan yang memang tidak pernah jalan.

Hitungan file audio di disk laptop (PowerShell `-Recurse -Include
*.mp3,*.flac,*.ogg,*.wav,*.m4a,*.aac,*.oga`, ekstensi yang sama dengan
`AUDIO_EXTS` di `src/local.rs:7`):

| Lokasi | File audio | Keterangan |
| --- | --- | --- |
| `%USERPROFILE%\Music` (ada, kosong) | **0** | — |
| `%USERPROFILE%\Downloads` | **0** | — |
| `%USERPROFILE%\Desktop` | **0** | — |
| `D:\2. CONTENTS` | 10 | Semua `.wav` VO ALFA mentah (`01. Referensi Suara ALFA\…_alwan_…_raw.wav`, scene ep01/ep11/ep13) — bukan lagu |
| `D:\koncettt` | 5 | `audio\speech-*.wav` (TTS) + `cache\audio\*.wav` — bukan lagu |
| `D:\Concat` | 0 | — |

**Total lagu musik lokal di semua lokasi yang dicek: 0.** Bahkan kalau
`last_folder` diisi salah satu folder D: itu, scan hanya akan menemukan
rekaman suara/TTS, bukan koleksi lagu. Jadi (a) berlaku ganda: settings kosong
**dan** disk memang tidak punya koleksi lagu.

## 3. Settings: field folder lokal (`src/settings.rs`)

- Satu-satunya field folder lokal: **`last_folder: Option<String>`**
  (`settings.rs:9`), default **`None`** (`settings.rs:280`, `Default`).
- **Tidak ada** field `local_dirs` / daftar multi-folder / folder default
  (mis. `%USERPROFILE%\Music`). Settings tidak pernah menunjuk ke folder musik
  mana pun dengan sendirinya.
- Persistensi: `save_settings()` menulis `last_folder: self.local_folder.clone()`
  (`src/app/actions.rs:158`). Jadi sekali user memilih folder, folder itu
  tersimpan dan discan ulang tiap start — tapi di laptop nilainya `null`,
  artinya folder belum pernah dipilih (atau tidak tersimpan).
- Jalur scan (`src/local.rs:17-41` `scan_folder`): rekursif, kedalaman maks 8,
  cap 5.000 file, urut nama file, ekstensi mp3/flac/ogg/wav/m4a/aac/oga
  (**opus TIDAK masuk** — decoder symphonia tidak punya codec opus, komentar
  `local.rs:5-6`). Metadata via lofty; file rusak/tanpa tag tetap masuk pakai
  nama file.
- Pemicu scan — semua jalan, tidak ada yang mati:
  - Start aplikasi: `if let Some(folder) = settings.last_folder` →
    `spawn_scan(folder)` (`src/app/mod.rs:1937-1939`). Dengan `last_folder: null`
    cabang ini tidak pernah jalan — **ini by design, bukan bug**.
  - `PickFolder` (dialog FolderBrowserDialog PowerShell, `actions.rs:4894`) →
    `Msg::PickedFolder` → `spawn_scan`.
  - `PickFiles` (OpenFileDialog multiselect, `actions.rs:4907`).
  - Drag-drop folder ke window → `on_drop` (`actions.rs:1054-1068`).
  - `spawn_scan` (`actions.rs:960-967`) jalan di worker thread, hasil balik
    lewat `Msg::LocalScan` (`actions.rs:4551-4562`): isi `local_tracks`,
    `local_folder`, status `"{n} lagu lokal dari {folder}."`, lalu
    `save_settings()`. **Tidak ditemukan fungsi scan yang tidak dipanggil.**
- Catatan: `local_tracks` hanya hidup di memori sesi + `last_folder` di settings;
  daftar file hasil scan tidak disimpan — tiap start di-scan ulang dari folder.

## 4. Usulan perbaikan (TIDAK dikerjakan — diputuskan sesudah diagnosis)

Urutan prioritas, dari yang paling menjelaskan keluhan "Library sedikit":

1. **Tampilkan file lokal sebagai seksi di halaman Library (filter Semua).**
   Seksi "File lokal" (jumlah + daftar/baris lagu, klik = putar) dari
   `local_tracks`, supaya Library tidak menampilkan "Belum ada playlist"
   padahal file lokal ada. Lokasi: `draw_playlist_tab` (`draw.rs:4904`),
   di atas/bersama daftar playlist lokal. Ini perbaikan UX terbesar dari
   celah struktural §1.1.
2. **Tawarkan folder musik saat pertama kali (sekali, dengan ACC).**
   Kalau `last_folder` masih `null`, tampilkan ajakan sekali di tab Lokal /
   Library ("Pilih folder musikmu") — default yang disarankan
   `%USERPROFILE%\Music`, tetap pilihan user, bukan scan diam-diam seluruh
   drive. Sesudah dipilih, `last_folder` persisten dan scan tiap start sudah
   jalan (kode sudah ada, `mod.rs:1937`).
3. **Jangan buang lagu tanpa tag dari Album/Artis.** Di `library_artists()` /
   `library_albums()` (`actions.rs:92-125`), kelompokkan artis kosong sebagai
   "Artis tidak dikenal" dan album kosong sebagai "(Tanpa album)" (atau satu
   grup "Lainnya"), supaya file lokal tanpa tag tetap ketemu.
4. **(Opsional, nanti) multi-folder `local_dirs`.** Kalau koleksinya tersebar
   di beberapa folder, satu `last_folder` tidak cukup. Butuh field settings
   baru + migrasi `last_folder` lama → butuh keputusan desain dulu.
5. **Tidak usah:** menambah opus ke `AUDIO_EXTS` (decoder tidak mendukung —
   file akan gagal putar), membuat playlist "Lagu Disukai" kosong otomatis
   (kartu Liked sudah tampil dengan hitungan 0), atau mengarang isi Library
   dari rekomendasi Home (itu data server, bukan koleksi user).

## 5. File yang dirujuk

- `src/app/draw.rs:4904` `draw_playlist_tab` (halaman Library)
- `src/app/draw.rs:5926` `draw_library_albums_artists`
- `src/app/draw.rs:7176` `draw_search_local` (tab Lokal)
- `src/app/draw.rs:3414` `draw_history` (tab Riwayat, bukan Library)
- `src/app/actions.rs:64-125` `library_pool` / `library_albums` / `library_artists`
- `src/app/actions.rs:960-967` `spawn_scan`; `:4551-4562` `Msg::LocalScan`
- `src/app/actions.rs:3516-3533` `toggle_like_track`; `:385-460` `open_local_detail` / `open_downloads_detail`
- `src/app/actions.rs:4894-4918` `pick_folder` / `pick_files`
- `src/app/mod.rs:1937-1939` rescan `last_folder` saat start
- `src/settings.rs:9,280` `last_folder`; `src/local.rs:7,17` `AUDIO_EXTS` / `scan_folder`
- `src/model.rs:33` `Playlist`; `src/downloads.rs` unduhan offline
