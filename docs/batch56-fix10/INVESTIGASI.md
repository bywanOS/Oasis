# INVESTIGASI — Home kaya desktop (Fase 1, batch 10, Oasis 0.1.56)

- Tanggal probe: **Kamis 2026-12-17 ~10:10 WIB** (2 run, 03:07 dan 03:10 UTC — angka
  identik di kedua run, kecuali ukuran byte fixture yang bergeser sedikit karena
  rotasi isi).
- Cara probe: HTTPS langsung dari VM ke
  `https://music.youtube.com/youtubei/v1/browse`, mereplikasi persis request
  desktop `browse_params` (`src/innertube.rs:438-461`): client `WEB_REMIX`
  `1.20260114.03.00`, `hl=id gl=ID utcOffsetMinutes=420`, header `UA_WEB` +
  `Origin` + `Referer` + `X-YouTube-Client-Name: 67`. **Tamu, tanpa cookie.**
  Skrip: `docs/batch56-fix10/probe/probe_browse.py` (Python, tanpa dependensi).
- Wine TIDAK ADA di VM; tidak ada build/cargo yang dijalankan. Tidak ada `src/`
  yang diubah. Tidak ada install ke laptop.

## 1. Tamu `FEmusic_home` SEKARANG

| Seksi | Lagu | Kartu playlist (VL) | Artis distinct |
|---|---|---|---|
| Mix lagu | 20 | 0 | 20 |
| Throwbacks | 0 | 10 | 0 |
| **Total** | **20** | **10** | **20** |

- Sama persis dengan probe 2026-12-10 ("Mix lagu" 20 lagu, "Throwbacks" 10
  playlist) — **tidak ada perubahan isi**.
- Contoh isi sekarang: Mix lagu diawali "Negoro Angin", "Teh Hijau",
  "Dunia Yang Nanti"; Throwbacks: "Hit Terbaik 80-an", "Rock Alternatif 90-an",
  "Classic Rock's Greatest Hits".
- **0 kartu artis UC yang dilewati** di Home tamu — tidak ada kartu album MPRE /
  artis UC di kedua seksi ini. (Soal "kartu artis dilewati parse_playlist_card"
  hanya relevan di Explore/Charts, lihat bawah.)
- Catatan struktur: respons Home juga berisi 1 `musicTastebuilderShelfRenderer`
  (prompt personalisasi, thumbnail + teks + tombol aksi) — `parse_home` desktop
  sudah benar mengabaikannya; bukan seksi konten.

## 2. Explore — `FEmusic_explore` ✅ BERHASIL

BrowseId ini **bukan tebakan**: dari `android/src/id/bywan/oasis/Innertube.java:124`
(`homeRich`: `{"FEmusic_explore","FEmusic_charts"}`).

| Seksi | Isi terukur |
|---|---|
| Album & single terbaru | 24 kartu album MPRE (`musicTwoRowItemRenderer`, browseId `MPREb_…`) |
| Jenis musik & suasana | 39 tombol kategori (`musicNavigationButtonRenderer`, browseId `FEmusic_moods_and_genres_category` + params) — BUKAN lagu/kartu |
| Episode populer | 24 episode podcast, `musicMultiRowListItemRenderer`, videoId ada, tipe `MUSIC_VIDEO_TYPE_PODCAST_EPISODE` |
| Trending | 20 lagu (`musicResponsiveListItemRenderer` + videoId), 20 artis distinct |
| Video musik terbaru | 24 kartu video (`musicTwoRowItemRenderer` **tanpa** browseEndpoint; `watchEndpoint` videoId, tipe `MUSIC_VIDEO_TYPE_OMV`) |
| **Total** | **20 lagu + 24 episode + 24 album + 39 tombol kategori + 24 video** |

- Contoh: album "Wake the eagle" (Chuck Sherry), "The Bones Of Kings";
  episode "The Catch Up Club Eps. 47 - Brangkuttt", "SIMAMAUNG PODCAST S4 EPS. 24";
  Trending diawali "Exit", "La Noche Perfecta (Live)", "LNMLDM"; video "ZYARA –
  Love Me One More Time".
- **Yang dilewati `parse_playlist_card` desktop saat ini:** 24 kartu album MPRE
  (hanya `VL…` yang diterima) + 24 kartu video (tidak punya browseId sama sekali).
  Episode populer juga dilewati `parse_home` karena renderer-nya
  `musicMultiRowListItemRenderer` (Android menanganinya via `parseMultiRow`,
  `Innertube.java` parseHome).
- **Yang dilewati `parse_home` tapi sudah ada jalurnya:** 39 tombol kategori =
  data yang sama dengan `categories()` desktop (`FEmusic_moods_and_genres`,
  terverifikasi 39 tombol juga di fixture itu) — tinggal dipakai ulang, bukan
  parse baru.

## 3. Charts — `FEmusic_charts` ✅ BERHASIL (dengan satu lubang)

| Seksi | Isi terukur | Renderer |
|---|---|---|
| Tangga lagu video | 4 kartu playlist VL | `musicTwoRowItemRenderer` |
| Genre | 8 kartu playlist VL | `musicTwoRowItemRenderer` |
| Album teratas | 50 kartu album MPRE | `musicResponsiveListItemRenderer` tanpa videoId, `navigationEndpoint.browseEndpoint` `MPREb_…` |
| Artis teratas | 40 kartu artis UC | `musicResponsiveListItemRenderer` tanpa videoId, `browseEndpoint` `UC…` |
| Acara podcast teratas mingguan | 50 kartu acara MPSP | `musicResponsiveListItemRenderer` tanpa videoId, `browseEndpoint` `MPSPPL…` |
| **Total** | **12 VL + 50 MPRE + 40 UC + 50 MPSP = 152 kartu, 0 lagu** | |

- Contoh: album "NITROUS" (Don Toliver • 2026); artis Fuerza Regida
  (7,39 jt subscriber), YoungBoy Never Broke Again, Drake; podcast
  "Financial Audit" (Caleb Hammer), "The Joe Rogan Experience".
- **Lubang — daftar lagu tangga lagu TIDAK ADA di respons tamu:** item pertama
  `sectionListRenderer.contents[0]` adalah `musicShelfRenderer` KOSONG (hanya
  `trackingParams`, `shelfDivider`, `subheaders`) — subheader-nya cuma pemilih
  negara ("Amerika Serikat" / "Pilih negara"). Tidak ada seksi "Top songs" /
  daftar 100 lagu di respons tamu. Diduga daftar itu dimuat lewat continuation
  sesudah pilih negara, atau butuh login — **belum diprobe, jangan diklaim**.
- **Yang dilewati `parse_playlist_card` desktop saat ini:** 50 MPRE + 40 UC +
  50 MPSP (bukan VL, dan ketiganya ber-renderer responsif, bukan twoRow —
  perlu cabang parser baru, bukan sekadar melonggarkan prefix).
- Catatan hitung: 140 `musicResponsiveListItemRenderer` di fixture Charts =
  50 + 40 + 50 di atas; tidak ada satu pun yang punya videoId lagu.

## 4. Endpoint lain yang dicoba

| BrowseId | Hasil |
|---|---|
| `FEmusic_home` | ✅ 200, 2 seksi (lihat §1) |
| `FEmusic_explore` | ✅ 200, 5 seksi (lihat §2) |
| `FEmusic_charts` | ✅ 200, 5 seksi + 1 shelf kosong (lihat §3) |
| `FEmusic_moods_and_genres` | ✅ 200, 0 seksi carousel — isinya 2 `gridRenderer` dengan **39 tombol kategori** (dipakai `categories()` desktop; konsisten dengan §2) |
| `FEmusic_moods_and_genres_category` + params `ggMPOg1uX044Z2o5WERLckpU` (kategori "Bepergian", params diambil dari server, bukan karangan) | ✅ 200, **12 seksi, 383 kartu VL** ("Musik asyik" 16, "Relaxing commute" 42, "Penyemangat Suasana Hati" 44, "Lagu hits klasik" 76, "Berkendara Dimalam Hari" 42, "Lagu klasik di jalan" 15, "Lagu hip-hop saat mengemudi" 13, "Temukan musik baru" 64, "Hits hari ini" 40, "Christian drive" 12, "Korean wave hits" 9, "Música tropical saat mengemudi" 10). Fixture 3,1 MB. |
| `FEmusicExplore` (varian tanpa underscore) | ❌ **HTTP 400** — body persis: `{"error":{"code":400,"message":"Request contains an invalid argument.","errors":[{"message":"Request contains an invalid argument.","domain":"global","reason":"badRequest"}],"status":"INVALID_ARGUMENT"}}` |
| `FEmusic_liked_playlists` (tamu) | ⚠️ HTTP 200 tapi **kosong**: 0 seksi; isinya `messageRenderer` "Mencari lagu yang Anda sukai?" + tombol "Login" (`signInEndpoint`), dan `serviceTrackingParams` `logged_in=0`. **Bukti langsung halaman ini butuh login.** |

- Semua respons tamu membawa `responseContext.visitorData` (visitor ditangkap
  server walau tanpa cookie).
- Tidak ada browseId lain yang dicoba. Tidak ada browseId yang dikarang.

## 5. Tamu vs login — apa yang bisa vs tidak bisa diketahui tanpa login

**Bisa diketahui (dari struktur respons + kode):**
- Tamu dapat: Home (2 seksi), Explore (5 seksi), Charts (5 seksi + shelf kosong),
  halaman kategori (12 seksi / 383 kartu untuk satu kategori), `categories()`.
- `FEmusic_liked_playlists` tamu = halaman login-gate (pesan + tombol Login,
  `logged_in=0`) — tanpa login tidak ada isinya.
- Jalur login ada di kode desktop (`browse_auth`, `src/innertube.rs:1302`;
  `home` personal `1523/1530`) dan Android (`home()` + `FEmusic_liked_playlists`
  bila cookie ada, `Innertube.java:105-112`), tapi **belum pernah dieksekusi
  di VM ini** — tidak ada cookie di VM.

**Tidak bisa diketahui tanpa login (jangan karang angkanya):**
- Apakah Home login menambah seksi / mengubah jumlah lagu & playlist, dan
  apakah ada mix personal.
- Apakah `FEmusic_liked_playlists` login mengembalikan kartu, berapa jumlahnya.
- Apakah daftar lagu Top Songs Charts muncul bila login / lewat continuation
  pemilih negara.
- Apakah Explore/Charts login berbeda isinya dari tamu.

## 6. Verdict per endpoint (tamu)

| Endpoint | Verdict |
|---|---|
| `FEmusic_home` | JALAN, tetap 2 seksi (20 lagu + 10 playlist). Fondasi Home, bukan "kaya". |
| `FEmusic_explore` | JALAN, kaya: 20 lagu Trending + 24 episode + 24 album + 24 video + 39 kategori. |
| `FEmusic_charts` | JALAN SEBAGIAN: 152 kartu (album/artis/podcast/playlist) jalan; **daftar lagu tangga lagu tidak ada** di respons tamu. |
| `FEmusic_moods_and_genres` | JALAN sebagai sumber 39 kategori (bukan seksi Home). |
| `FEmusic_moods_and_genres_category` | JALAN, sangat kaya per kategori (383 kartu VL untuk "Bepergian" saja). |
| `FEmusicExplore` | GAGAL, 400 INVALID_ARGUMENT — jangan dipakai. |
| `FEmusic_liked_playlists` (tamu) | GAGAL ISI (bukan error HTTP): halaman login-gate, 0 kartu. |

## 7. Rekomendasi konkret seksi untuk Home desktop (untuk worker berikutnya)

Urutan prioritas — semua dari server asli, tanpa seksi karangan:

1. **Trending (Explore, 20 lagu)** — langsung masuk: renderer sama dengan
   "Mix lagu" (`musicResponsiveListItemRenderer` + videoId), `parse_home`
   sudah bisa tanpa perubahan parser.
2. **Album & single terbaru (Explore, 24 MPRE)** — perlu cabang parser kartu
   `musicTwoRowItemRenderer` yang menerima MPRE (buka halaman detail album
   yang sudah ada jalurnya; jangan karang isi album).
3. **Artis teratas (Charts, 40 UC)** — perlu cabang parser kartu responsif
   tanpa videoId (`navigationEndpoint.browseEndpoint` UC → halaman artis;
   Android sudah punya pola ini: `parseResponsiveCard`).
4. **Album teratas (Charts, 50 MPRE)** — cabang parser yang sama dengan (3),
   renderer responsif.
5. **Episode populer (Explore, 24 episode)** — perlu cabang
   `musicMultiRowListItemRenderer` (videoId + tipe podcast; Android:
   `parseMultiRow`). Bisa diputar langsung seperti lagu.
6. **Tangga lagu video + Genre (Charts, 4 + 8 VL)** — langsung masuk:
   kartu VL, `parse_playlist_card` sudah bisa.
7. **Video musik terbaru (Explore, 24 video OMV)** — kartu `watchEndpoint`
   (bukan browse): bisa diputar sebagai lagu via videoId, atau dilewati
   jujur. Jangan diklik sebagai browse — tidak ada browseId-nya.
8. **Jenis musik & suasana (Explore, 39 tombol)** — pakai ulang data
   `categories()` sebagai chips Jelajah; bukan seksi kartu.
9. **Acara podcast teratas mingguan (Charts, 50 MPSP)** — tunda: butuh
   halaman detail podcast (jalur `browseDetail` MPSP belum ada di desktop);
   jangan tampilkan kartu yang diklik lalu kosong.
10. **Daftar lagu Top Songs Charts** — JANGAN dijanjikan: tidak ada di
    respons tamu. Butuh probe lanjutan (continuation pemilih negara dan/atau
    login) sebelum masuk rencana.
11. **Playlist YouTube Music kamu (`FEmusic_liked_playlists`)** — hanya
    tampil bila login; tamu = sembunyikan, jangan tampilkan seksi kosong.

## 8. Fixture (mentah, apa adanya)

`docs/batch56-fix10/fixtures/` — semua < 5 MB, disimpan utuh:

| File | Ukuran (run ke-2) | Isi |
|---|---|---|
| `browse_FEmusic_home.json` | 424.804 byte | Home tamu |
| `browse_FEmusic_explore.json` | 880.464 byte | Explore |
| `browse_FEmusic_charts.json` | 1.139.393 byte | Charts |
| `browse_FEmusic_moods_and_genres.json` | 16.853 byte | 39 kategori |
| `browse_FEmusic_moods_and_genres_category.json` | 3.142.618 byte | Kategori "Bepergian" |
| `browse_FEmusic_liked_playlists.json` | 1.782 byte | Halaman login-gate (tamu) |
| (`FEmusicExplore` — 400, tidak ada fixture; body error dicatat di §4) | — | — |

Skrip probe: `docs/batch56-fix10/probe/probe_browse.py` (jalankan ulang:
`python3 probe_browse.py` — menimpa fixture dengan data segar + mencetak
ringkasan per seksi).

## 9. Yang tidak bisa diprobe di tugas ini

- **Login** (cookie tidak ada di VM): semua angka login di §5.
- **Daftar lagu Top Songs Charts**: butuh probe continuation / login.
- **Perilaku di laptop / build desktop**: tidak ada cargo build, tidak ada
  install — ini murni probe HTTP dari VM.
- **Stabilitas jangka panjang**: angka di atas adalah potret 2026-12-17
  10:10 WIB; isi Home/Explore/Charts berotasi dari server (ukuran fixture
  bergeser sedikit antar-run 3 menit).
