# Oasis batch 12 (0.1.56 → 0.1.57 saat merge) — BUILD-W1

**Worker:** W1 · **Branch:** `fix12-w1` (dari batch11 HEAD `df13875`) ·
**Worktree:** `~/workspace/music-player-bywan-fix12-w1` ·
**Versi tetap 0.1.56** (naik ke 0.1.57 dikerjakan koordinator saat merge) ·
**Perintah:** 3 fitur UI — Audio Pipeline, layout Poster, "Dengarkan lagi".
Lirik dan UAC TIDAK dikerjakan (di luar scope W1).

> **Status:** build VM selesai, tes lulus, exe + SHA + version resource
> terverifikasi. **BELUM TERBUKTI LIVE:** tidak ada satu pun fitur baru
> yang pernah dilihat atau dicoba di laptop Mr Wan — Wine tidak ada di
> VM, semua bukti visual adalah mock skema geometri berlabel MOCK
> (bukan screenshot). Rasa, layout nyata, dan angka RAM HANYA bisa
> diputuskan sesudah install.

---

## 1. Yang dibangun

### 1a. Panel Audio Pipeline / Signal Path (Now Playing)

Kartu read-only baru di panel kanan Now Playing, di bawah kartu
Credits (pola kartu yang sama: bg CARD 0.65, radius RADIUS, judul
f13b, baris label f12 dim + nilai f12 ink). Enam baris tetap, urutan
tetap: Codec, Bitrate, Sample rate, Bit depth, Decoder, Output.
Datum yang TIDAK tersedia dari engine tampil "—" — tidak ada satu
pun nilai karangan di panel ini.

**Sumber tiap datum (hasil investigasi engine):**

| Baris | Sumber asli | Bukti |
|---|---|---|
| Codec | Stream: mimeType + itag innertube (`codec_from_mime`, cadangan `codec_from_itag` buat itag 139/140/141, 249/250/251, 171/172). Lokal: probe lofty `file_type()` | `src/lib.rs:1138,1152`, `src/app/engine.rs:872` |
| Bitrate | Stream: `averageBitrate` format server (baru di `StreamInfo`). Lokal: `audio_bitrate()` lofty | `src/innertube.rs:25,435`, `src/app/engine.rs:872` |
| Sample rate | Decoder rodio yang sedang jalan (`src.sample_rate()`), stream + lokal | `src/app/engine.rs:228,316` |
| Bit depth | Lokal saja: `bit_depth()` lofty. **Stream = "—" selalu** — decoder rodio tidak mengekspos bit depth sumber | `src/app/engine.rs:872` |
| Decoder | Selalu "Symphonia (rodio)" — itu decoder yang dipakai engine, bukan tebakan per lagu | `src/lib.rs:1205` |
| Output | Nama device sink yang sedang dibuka engine (`open_device`), dibersihkan pas sink dilepas | `src/app/engine.rs:701,740,569` |

**Plumbing engine (`src/app/engine.rs`):**

- `StreamFacts` baru (91) + `EngineState.stream` (107) dan
  `EngineState.output_device` (110).
- `Cmd::PlayStream` tambah `mime`, `itag`, `bitrate` (18-23);
  pengirim di `src/app/actions.rs:5000-5002` meneruskan
  `info.mime / info.itag / info.bitrate` dari `StreamInfo`.
- `StreamInfo.bitrate` baru di `src/innertube.rs:25`, diisi dari
  `averageBitrate` di `parse_player` (435).
- Fakta stream diisi pas decoder sukses (lokal 228-242, stream
  316-333), dibersihkan pas `set()` gagal/stop (859: `!loaded`)
  dan pas lagu habis/gagal + sink dilepas (`drop_sink`, 569-570).
- `open_device` sekarang menerima `state` dan mencatat nama
  device yang berhasil dibuka (701, 740); 4 call site
  diperbarui (470, 480, 785, 790).
- `probe_local_file` (872-899): lofty `Probe::open().read()`,
  baca header saja (bukan decode penuh). Gagal probe = semua
  None ("—"), lagu tetap diputar normal. Perangkap API lofty
  0.26 yang ketemu saat compile: `file_type()`/`properties()`
  butuh trait `TaggedFileExt` + `AudioFile` di scope, dan varian
  `FileType` adalah `Mpeg` (bukan `Mp3`), `Aac`, `Mp4`, dst.

**Gambar (`src/app/draw.rs`):**

- `content_h` tambah `pipeline_h` (8106-8120): kartu 140 +
  celah 16, hanya kalau ada lagu (`track.is_some()`) dan bukan
  mode Queue expand — tanpa lagu panel tidak tampil (bukan kartu
  penuh "—").
- Kartu digambar 8458-8516: tinggi dari `np_pipeline_card_h()`
  (140.0 = baris y+36, pitch 17, 6 baris, pad 2 — `src/lib.rs:1126-1132`),
  satu rumus dipakai gambar + `content_h` supaya tidak drift.
  Label dim lebar 80 ("Sample rate" muat), nilai dari x+100.
  `y` sengaja tidak dimajukan sesudah kartu (tidak ada seksi
  lagi di bawahnya — pola yang sama kayak Credits).

**Helper murni + tes (`src/lib.rs`):** `codec_from_mime` (1152),
`codec_from_itag` (1138), `format_bitrate` (1172),
`format_sample_rate` (1180), `format_bit_depth` (1194),
`stream_rows` (1205) — 3 tes unit baru
(`codec_dari_mime_innertube_dan_ambigu_jadi_none`,
`format_stream_datum_kosong_jadi_strip`,
`stream_rows_enam_baris_urutan_tetap_dan_jujur`).

### 1b. Layout Now Playing "Poster" (mode fullscreen 4)

Satu pilihan layout fullscreen BARU di samping Both/Cover/Lirik/
Video yang sudah ada: cover kotak gede di tengah + judul gede
(f28bcwrap) + artis (f15bc), minimal — tanpa vinyl, tanpa lirik.
Seek/kontrol/volume di bawah tetap jalan (digambar sesudah blok
Poster, sama kayak mode lain).

**Plumbing mode (mengikuti yang ada):**

- `settings.np_mode` komentar +4 (`src/settings.rs:68-69`),
  clamp `min(3)` → `min(4)` di `src/app/mod.rs:1890` (load) dan
  `src/app/actions.rs:2475` (handler `NpMode` — mode 4 tidak
  memicu pencarian MV, hanya mode 3).
- Dropdown fullscreen: `modes` tambah `"Poster"`
  (`src/app/draw.rs:11031`), `modes[self.np_mode.min(4)]`
  (11039), tinggi panel menu `4.0*44` → `5.0*44` (11067).
  Pilihan persisten lewat `save_settings()` yang sudah ada.
- `draw_fullscreen`: `show_vinyl` tambah `&& np_mode != 4`
  (10538); cabang judul/artis kecil mode Lirik dilewati buat
  mode 4 (10716-10719); blok Poster 10733-10767 (cover dari
  `poster_layout`, fallback ikon "music" 64 kalau tidak ada
  cover); guard lirik tambah `|| np_mode == 4` (10776).
- Geometri murni `poster_layout` (`src/lib.rs:1238`): cover
  side = min(40% lebar, ruang vertikal), top 64 (di bawah
  dropdown mode), bawah dijaga di atas seek (ch-92) dengan
  judul 40 + gap 8 + artis 28. Semua gap kelipatan 4
  (16/8/48). Di jendela live 1312×801: cover 524.8, top 78.1,
  judul 618.9, artis 666.9. Jendela kecil: cover dijepit 96.
- 1 tes unit baru (`poster_layout_cover_tengah_judul_artis_di_bawah`).

### 1c. "Dengarkan lagi" (seksi Home baru dari Riwayat)

Strip lagu Home baru dari data Riwayat yang SUDAH ADA — seksi
"Riwayat" server di `home_sections` (predikat judul mengandung
"riwayat", sama kayak Recents di rail). **Tidak ada data baru
yang dikumpulkan, format penyimpanan riwayat tidak diubah.**

**Plumbing (`src/app/draw.rs`, mengikuti strip batch 9):**

- `replay_idx = oasis::replay_section_index(&sections)` (4106)
  dari `sections` yang sudah difilter "tidak tertarik".
- Seksi Riwayat dilewati di loop total_h (4155-4160) dan loop
  gambar seksi lain (4576-4578) — diganti strip "Dengarkan lagi",
  jadi lagu Riwayat tampil SATU kali, bukan dua (judul server +
  judul baru).
- `total_h` tambah 36 + strip + GAP kalau ada lagu (4192-4199);
  riwayat kosong = 0, seksi tidak tampil.
- Strip digambar sebelum loop seksi lain (4555-4572): judul
  "Dengarkan lagi" f15b 36px + `draw_song_strip` id **1003**
  (1000 grid pertama, 1001 quick picks, 1002 Disematkan) dengan
  `card_w` yang sama, center-crop, no snap, animasi 1400ms
  (`STRIP_ANIM_MS`), peek 64 (`STRIP_PEEK_W`) — semua lewat
  plumbing strip yang sudah ada. Klik kartu = putar
  (`Action::HomeSong(ri, i)` — handler memakai
  `visible_home_songs(ri)` dengan filter yang sama, jadi klik
  selalu memutar lagu yang kelihatan).
- Helper + tes (`src/lib.rs:1226`): `replay_section_index` +
  `replay_section_dari_judul_riwayat_case_insensitive`.
- **Keputusan yang dicatat:** strip tampil juga kalau seksi
  Riwayat adalah seksi pertama (`first_idx`) — saat itu lagu
  yang sama sudah muncul di hero + grid + quick picks. Alasan:
  spek tidak menyebut kasus ini, dan menyembunyikan strip
  justru bikin fitur tidak kelihatan di akun yang Riwayat-nya
  di urutan pertama. Lihat pertanyaan terbuka #1.

---

## 2. Verifikasi

Log lengkap: `docs/batch56-fix12/run-fix12-w1.log`.

- `cargo test` (host, penuh, FINAL): **lib 156 passed + 1 ignored,
  helper 2 passed, core 37 passed, 0 gagal.**
  Baseline batch 11: lib 151 + 1 ignored, helper 2, core 37.
  Selisih: **+5 tes unit baru** (codec, format datum, stream_rows,
  replay_section, poster_layout) + 2 asersi baru di
  `tests/core.rs` (`innertube_parse_player…`: `bitrate` ikut
  `StreamInfo`, codec AAC lewat cadangan itag 140).
- `cargo check --target x86_64-pc-windows-gnu --bin Oasis`: **0 error**,
  4 warning — semuanya pre-existing (bukan dari kode W1:
  `romanize.rs` unreachable pattern, `mod.rs` parens,
  `actions.rs` `fetched`, `search_pill_w`/`SearchPill` dead code).
- `cargo check --tests --target x86_64-pc-windows-gnu --bin Oasis`:
  **0 error** (warning duplikat yang sama).
- `rustfmt --check --edition 2021` (8 file yang diubah, eksplisit):
  69 hunk — **0 di antaranya menyentuh baris yang diubah W1**
  (dicek silang vs `git diff -U0`). Baseline memang sudah tidak
  fmt-clean (hunk yang sama ada di log batch 11); 2 baris W1 yang
  sempat kena rustfmt sudah dirapikan (`stream_rows(...)` satu
  baris, `assert_eq!(codec_from_mime("audio/webm…"))` satu baris).
- `cargo build --release --target x86_64-pc-windows-gnullvm`
  (llvm-mingw di PATH): **selesai 4m 13d**.
  - Exe: `target/x86_64-pc-windows-gnullvm/release/Oasis.exe`
  - Ukuran: **4.378.112 byte** (batch 11: 4.362.240; +15.872)
  - SHA-256: `b2b896dd1fedb75351f75ecb271232ac17ff0a8ec443786433f7ed7bfddb4668`
  - Version resource (dibaca dari `VS_FIXEDFILEINFO` di PE):
    **FileVersion 0.1.56.0, ProductVersion 0.1.56.0** — tidak naik,
    sesuai tugas. (Sumber: `assets/oasis.rc:7` FILEVERSION 0,1,56,0.)
- **Tidak dilakukan:** install ke laptop, rebuild installer,
  push GitHub — sesuai tugas.

---

## 3. Bukti visual (MOCK — bukan screenshot)

Wine tidak ada di VM, exe Windows tidak bisa jalan di sini.
Tiga mock skema geometri (generator `docs/batch56-fix12/preview-fix12-w1.py`,
geometri disalin dari kode; lagu di mock fiktif):

- `docs/batch56-fix12/mock-fix12-poster.png` — Poster 1312×801
  (skala 0.5): dropdown "Poster", cover 524.8, judul f28, artis,
  seek + kontrol. Tanpa vinyl/lirik.
- `docs/batch56-fix12/mock-fix12-pipeline.png` — Panel NP 272
  (skala 2): cover 240, Next, Credits, kartu **Audio Pipeline**
  (outline turquoise = baru) dengan 6 baris contoh stream
  AAC / 128 kbps / 44.1 kHz / — / Symphonia (rodio) /
  Speaker (default sistem).
- `docs/batch56-fix12/mock-fix12-replay.png` — "Dengarkan lagi":
  4 kartu 180 + kartu ke-5 ter-peek 64px + pill chevron kanan.

---

## 4. DAFTAR BEHAVIOR CHANGES

1. **Panel "Audio Pipeline" baru di Now Playing** (di bawah
   Credits, hanya kalau ada lagu): 6 baris read-only dari engine.
   Tanpa lagu panel tidak ada; lagu habis/gagal/stop → semua
   baris "—" (stream dibersihkan). Panel menambah tinggi konten
   NP 156px (kartu 140 + celah 16) — panel bisa discroll, jadi
   tidak ada yang ketutup.
2. **Mode fullscreen "Poster" baru** (ke-5 di dropdown mode,
   persisten di `settings.np_mode`): cover kotak gede tengah +
   judul gede + artis; tanpa vinyl/riak, tanpa lirik. Mode
   Both/Cover/Lirik/Video tidak berubah. Settings lama
   (`np_mode` 0-3) tetap valid; nilai >4 dijepit ke 4.
3. **Seksi Home "Dengarkan lagi" baru** (strip id 1003, dari
   seksi Riwayat server): tampil kalau Riwayat ada isinya,
   tidak tampil kalau kosong/tamu. Seksi Riwayat TIDAK lagi
   tampil di bawah judul servernya di Home (diganti strip ini)
   — tapi Recents di rail dan halaman Library > Riwayat TIDAK
   berubah (pakai lookup judul yang sama, tidak tersentuh).
4. **Codec/bitrate stream kini disimpan** (`StreamInfo.bitrate`
   dari `averageBitrate` server; `Cmd::PlayStream` bawa mime/
   itag/bitrate). Tidak ada perubahan perilaku putar — hanya
   data tambahan buat panel.
5. **Output device kini dicatat di `EngineState`** (nama device
   sink yang sedang dibuka). Tidak ada perubahan perilaku audio
   — picker/fallback output tidak disentuh.
6. **Tidak berubah:** lirik (semua jalur), UAC/installer, versi
   (0.1.56), format penyimpanan riwayat/settings, urutan Home
   lain, mode fullscreen lama.

---

## 5. Celah jujur / yang BELUM terbukti

- **Tidak ada satu pun yang terbukti live.** Semua bukti di atas
  adalah compile + tes unit + mock geometri. Yang HANYA bisa
  diputuskan di laptop Mr Wan: tampilan nyata ketiga fitur
  (posisi kartu Pipeline di panel sempit <300px, cover Poster di
  jendela kecil, strip "Dengarkan lagi" dengan data Riwayat
  akun asli), klik kartu "Dengarkan lagi" memutar lagu yang
  benar, dan nilai panel (codec/bitrate/sample rate/output)
  sesuai stream yang sedang jalan.
- **Bit depth stream selalu "—".** Decoder rodio tidak
  mengekspos bit depth sumber; tidak ada cara jujur menampilkannya
  buat stream tanpa probe ulang file jaringan (tidak dilakukan).
  Bit depth lokal (lofty) juga belum terbukti — belum ada file
  lokal yang diputar di VM.
- **Codec lokal "MP3"** dari varian lofty `Mpeg` (mencakup
  MP1/MP2/MP3). File MP1/MP2 (sangat langka) akan salah label
  "MP3". MP4 yang bisa diputar selalu AAC (ALAC gagal decode
  duluan), jadi label "AAC (M4A)" aman.
- **Output device** tampil nama dari `open_device` — nama itu
  datang dari cpal (`description().name()`), belum pernah
  dilihat bentuk aslinya di laptop (bisa panjang, teks
  DirectWrite akan meng-clip ke rect nilai).
- **Panel Pipeline saat loading:** lagu dipilih tapi stream
  belum selesai diambil → semua baris "—" kecuali Decoder.
  Jujur, tapi mungkin terlihat seperti panel rusak sesaat.
- **Riwayat tamu = tidak ada seksi.** "Dengarkan lagi" hanya
  muncul kalau server mengirim seksi Riwayat (login). Tamu
  tidak akan pernah melihatnya — itu disengaja (jangan tampilkan
  seksi kosong/palsu), tapi artinya fitur ini tidak bisa
  diverifikasi tanpa akun login.

---

## 6. Pertanyaan terbuka

1. **"Dengarkan lagi" saat Riwayat = seksi pertama:** lagu yang
   sama sudah tampil di hero + grid + quick picks, lalu strip
   "Dengarkan lagi" mengulanginya lagi. Sembunyikan strip dalam
   kasus ini, atau biarkan (pilihan W1 saat ini: biarkan)?
2. **Panel Pipeline saat tidak ada lagu:** saat ini panel
   disembunyikan total (bukan kartu penuh "—"). Apakah lebih
   baik panel selalu ada dengan "—" semua, supaya posisinya
   stabil saat lagu berganti?
3. **Bit depth stream:** biarkan "—" selamanya, atau sembunyikan
   baris Bit depth buat stream (dan tampilkan hanya buat file
   lokal)? Spek mengizinkan keduanya.
4. **Posisi "Dengarkan lagi":** saat ini sesudah "Recommended
   artists", sebelum seksi server lain. Apakah mau dipindah
   (mis. tepat sesudah Quick picks)?
5. **Poster + terjemahan:** pill bahasa + status terjemahan
   tetap tampil di mode Poster (sama kayak mode Cover) walau
   tidak ada lirik yang terlihat. Sembunyikan di mode Poster?

---

## 7. File yang diubah

```
src/lib.rs                 +226  helper murni + 5 tes unit baru
src/app/draw.rs            +158/-9  Pipeline, Dengarkan lagi, Poster
src/app/engine.rs          +119/-5  StreamFacts, probe lofty, output_device
src/app/actions.rs           +4/-1  PlayStream bawa mime/itag/bitrate, NpMode min(4)
src/app/mod.rs               +3/-1  komentar + clamp np_mode min(4)
src/settings.rs              +2  komentar np_mode 4
src/innertube.rs             +5  StreamInfo.bitrate
tests/core.rs                +8  asersi bitrate + codec cadangan itag
docs/batch56-fix12/BUILD-W1.md            (file ini)
docs/batch56-fix12/run-fix12-w1.log       (log verifikasi)
docs/batch56-fix12/preview-fix12-w1.py    (generator mock)
docs/batch56-fix12/mock-fix12-poster.png
docs/batch56-fix12/mock-fix12-pipeline.png
docs/batch56-fix12/mock-fix12-replay.png
```

Main repo, `stash@{0}`, worktree lain, dan branch `lyrics-engines`
tidak disentuh.
