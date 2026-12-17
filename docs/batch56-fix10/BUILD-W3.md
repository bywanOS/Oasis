# Oasis 0.1.56 — batch 10, worker W3: parser + model + merge (home_rich)

- **Worktree:** `~/workspace/music-player-bywan-fix10-w3`, branch `fix10-w3`, base `f07358d`
- **Sumber kebenaran:** `docs/batch56-fix10/INVESTIGASI.md` §7 (11 seksi prioritas) + fixture asli probe 2026-12-17 10:10 WIB (`browse_FEmusic_home/explore/charts.json`, disalin utuh ke `tests/fixtures/`).
- **Cakupan W3:** model (`CardKind`, `PlaylistCard.kind/video_id`, `HomeSection.artists`) + cabang parser (twoRow MPRE/OMV, responsif MPRE/UC, episode multiRow) + `home_rich()` + SATU call site (`load_home` tamu: `home()` → `home_rich()`). TIDAK dikerjakan di sini: rendering seksi baru / klik kartu per-kind / baris artis (pekerjaan draw berikutnya), Library (LIBRARY.md, worker lain), login.
- **Exe:** `a5be3e0b1bfb87c0f8cfaf3340c7f31a217b80f22fef4ff2d7dc766fab4a67e1`, 4.352.512 B. Updater rebuild: `feae1f3b1d34f3bf058815ca1738e103844f8b0dfd52ff95cd437d754eafafc9`, 445.440 B — **jangan install yang ini; pakai updater laptop `34b5b7f3…` seperti pola batch 5+6/8/9**. Catatan: build pertama menghasilkan `a37336d2…` (ukuran sama); relink ulang menghasilkan `a5be3e0b…` — nondeterminisme linker yang sudah dikenal; hash yang berlaku adalah file di disk sekarang.
- **Version resource:** 0.1.56.0 (FileVersion DWORDs + VS_VERSION_INFO di PE binary).
- **Tes:** lib **146 passed + 1 ignored**, helper 2, core **32 passed**, **0 failed**. Baseline: lib 145, core 26. Naik: +1 lib (`parse_dur_id_text`), +6 core (fixture Explore/Charts/Home + order + dedup + key).
- **Warnings baru:** nol (2 lib + 1 updater pre-existing, tidak disentuh).

## 1. Model (`src/model.rs`)

- `CardKind { Playlist, Album, Artist, Video }` (default Playlist = perilaku lama kartu VL).
- `PlaylistCard` tambah `kind: CardKind` + `video_id: Option<String>` (hanya kartu Video).
- `key()`: tetap `"pl:{browse_id}"`; bila `browse_id` kosong → `"vid:{video_id}"` (kartu Video tanpa browseId).
- `HomeSection` tambah `artists: Vec<PlaylistCard>` — kartu artis pisah dari `playlists` supaya strip playlist tidak kecampur artis; dirender baris artis sendiri (draw berikutnya).

## 2. Parser (`src/innertube.rs`)

### `parse_playlist_card` — twoRow diperluas
- browseEndpoint: `VL…` → Playlist, `MPRE…` → Album, `UC…` → Artist; prefix lain (termasuk MPSP) → None.
- watchEndpoint: `videoId` + `musicVideoType == MUSIC_VIDEO_TYPE_OMV` → Video (`browse_id` kosong, `video_id` terisi). Tipe lain → None.
- Judul/subjudul/cover dari path yang sama seperti sebelumnya.

### `parse_responsive_card` — baru
- `musicResponsiveListItemRenderer` TANPA `playlistItemData.videoId` (baris ber-videoId = lagu, tetap `parse_item`): `MPRE…` → Album, `UC…` → Artist, `VL…` → Playlist; MPSP/lain → None. Judul = flexColumn[0], subjudul = flexColumn[1], cover path sama seperti `parse_item`.

### `parse_episode_track` — baru
- `musicMultiRowListItemRenderer` episode → Track: videoId dari `onTap.watchEndpoint.videoId`, judul dari `title/runs`, artis = nama acara (`secondTitle/runs`), durasi dari `playbackProgress…durationText` via `parse_dur_id_text` (0.0 bila tidak ada), cover path sama seperti `parse_item`. Tipe bukan `MUSIC_VIDEO_TYPE_PODCAST_EPISODE` (bila field ada) → None.

### `parse_home` — cabang baru di loop shelf
- Responsif: `parse_item` dulu (lagu); bila None → `parse_responsive_card` (Artist → `section.artists`, sisanya → `section.playlists`).
- TwoRow: `parse_playlist_card` (Artist → `section.artists`, sisanya → `section.playlists`).
- MultiRow: `parse_episode_track` → `section.songs` (dedup per `key()`, sama seperti lagu).
- Seksi dipertahankan bila songs / playlists / artists ada isinya.

### Yang SENGAJA tidak berubah
- `parse_library_cards`: seksi library tetap VL saja — cabang twoRow-nya difilter `kind == Playlist` (aturan lama yang dites: "Album MPREb tidak masuk"). Alasan: seksi itu "Playlist YouTube Music kamu", bukan daftar album.
- `collect_albums` (halaman artis): tetap MPRE saja, kini `kind: Album`.
- `parse_search` / `category_tracks` / `home_personal`: perilaku sama (home_personal hanya tambah field `artists: Vec::new()` di konstruksi literal).

## 3. Durasi Indonesia (`src/lib.rs`)

- `parse_dur_id_text`: "1 j, 2 mnt" → 3720.0, "44 mnt" → 2640.0, "12 mnt, 18 dtk" → 738.0, "9 mnt, 51 dtk" → 591.0; format titik-dua ("3:57") diteruskan ke `parse_dur_text`; bukan durasi → None. Satuan: j/jam, mnt/menit, dtk/detik. Unit test di `src/lib.rs` (contoh nyata fixture).

## 4. `home_rich()` (`src/innertube.rs`)

- `home_rich()` (tamu): `home()` + `browse("FEmusic_explore")` + `browse("FEmusic_charts")`.
- `home_rich_auth(cookie)` (belum dipanggil dari mana pun): dasar `home_personal(cookie)` (gagal → jatuh ke `home()` tamu), Explore + Charts lewat `browse_auth`. Disiapkan buat wiring login berikutnya.
- `order_rich_sections(base, extra)` (pure, dites): dasar utuh di depan, tambahan diurutkan stabil per `rich_rank` (Trending 3, Album & single terbaru 4, Artis teratas 5, Album teratas 6, Episode populer 7, Tangga lagu video 8, Genre 9, Video musik terbaru 10; tak dikenal 99), duplikat judul dibuang (dasar menang).
- Endpoint gagal = seksi dilewati + `settings::log_error` ke `error.log`, bukan fatal; error hanya kalau SEMUA endpoint gagal.
- TIDAK MASUK: podcast MPSP, daftar lagu Top Songs Charts (tidak ada di respons tamu), liked-playlists tamu (login-gate, kosong).

## 5. Call site (`src/app/actions.rs`, SATU-SATUNYA yang disentuh di src/app/)

- `load_home`, cabang tamu: `oasis::innertube::home()` → `oasis::innertube::home_rich()`.
- Cabang login (`home_personal`, fallback `home()` bila sesi ditolak) TIDAK disentuh — user login tetap dapat Home personal + liked + riwayat seperti sebelumnya, TANPA seksi kaya baru sampai `home_rich_auth` di-wire (langkah berikut, butuh keputusan koordinator).

## 6. Bukti tes (fixture ASLI, bukan karangan)

`tests/fixtures/browse_FEmusic_{home,explore,charts}.json` = salinan utuh fixture probe (424.804 / 880.464 / 1.139.393 byte).

| Tes | Hasil terukur |
|---|---|
| `batch10_parse_home_fixture_home_tetap_dua_seksi` | Mix lagu 20 lagu (pertama "Negoro Angin"), Throwbacks 10 kartu Playlist |
| `batch10_parse_home_fixture_explore` | 4 seksi (Jenis musik & suasana tidak muncul); Album 24 Album ("Valhalla Reckoning", MPREb_KYyoq6qEQvd); Episode 24 Track (pertama "The Catch Up Club Eps. 47 - Brangkuttt", artis "The Catch Up Club [Season 1]", durasi 3720.0, `yt:95CNI0xIlGg`); Trending 20 lagu (pertama "Exit"); Video 24 Video ("ZYARA – Love Me One More Time", `vid:UzxG3z4Iefg`) |
| `batch10_parse_home_fixture_charts` | 4 seksi (MPSP + Top Songs tidak muncul); Tangga lagu video 4, Genre 8 (Playlist); Album teratas 50 Album ("NITROUS", MPREb_guBwKxyD5gR); Artis teratas 40 Artist di `artists` (playlists kosong; pertama "Fuerza Regida", UC0kxNxFQCK6d2spPz5Sme7Q) |
| `batch10_order_rich_sections_urutan_kontrak` | Urutan persis kontrak §7: Mix, Throwbacks, Trending, Album & single terbaru, Artis teratas, Album teratas, Episode populer, Tangga lagu video, Genre, Video musik terbaru |
| `batch10_order_rich_sections_dedup_dan_judul_tak_dikenal` | Duplikat judul dibuang; judul tak dikenal di belakang |
| `batch10_playlist_card_key_pl_dan_vid` | `pl:VLabc`, `vid:UzxG3z4Iefg` |
| `parse_dur_id_text_durasi_episode_indonesia` (lib) | 3720 / 2640 / 738 / 591 / 7620; "3:57" → 237; "" / "gajelas" / "1 x" → None |
| Tes lama yang diubah maknanya | `parse_home_seksi_lagu_dan_playlist`: MPRE twoRow kini diterima (2 kartu, ke-2 kind Album). `parse_library_cards_dan_nama_akun`: tetap 2 kartu (library VL saja, aturan sengaja dipertahankan). |

## 7. Yang BELUM terbukti / blocker & handoff

1. **Klik kartu Video BELUM dirutekan.** `Action::HomeCard` (actions.rs:1642) membaca `section.playlists[idx]` lalu `open_detail_by_browse(title, browse_id)` — untuk kartu Video `browse_id` kosong → `playlist_tracks("")` akan gagal dengan status jujur. Draw worker WAJIB merutekan per `kind`: Video → putar via `video_id`; Album (MPRE) → detail (mekanisme `playlist_tracks(MPRE…)` sudah generik — album page berisi track responsif — tapi BELUM pernah diprobe live, jadi jangan klaim jalan); Artist → baris `artists` + `ArtistCard`.
2. **Baris artis belum dirender.** `section.artists` terisi (40 kartu Charts) tapi belum ada draw yang membacanya — seksi "Artis teratas" ada di model, tidak kelihatan di UI sampai draw berikutnya.
3. **Live belum terbukti.** `home_rich()` belum pernah dieksekusi terhadap server dari build ini (tes hanya parse fixture). Butuh: build terinstall → Home memuat 10 seksi → tiap seksi isinya sesuai angka fixture (rotasi server bisa menggeser angka). Wine tidak ada di VM; render tidak dicoba.
4. **Login belum dapat seksi kaya.** `home_rich_auth` siap tapi belum di-wire; user login tetap Home personal lama (lihat §5).
5. **Tidak ada blocker untuk merge W3.** Semua tes hijau, 0 warning baru.
