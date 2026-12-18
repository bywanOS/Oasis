# Playlist Builder — persiapan implementasi (APK, penamaan versi DITAHAN)

Status: persiapan saja. **Jangan kunci versionCode/versionName dulu** — user
klarifikasi "versi bawah" maksudnya penamaan versi di GitHub, bukan demo mock.
Manifest `android/dist/update.json` dan `AndroidManifest.xml` masih v33/33.0,
belum disentuh. Tidak ada commit, tidak ada build APK baru.

## Sumber desain
- Demo mock: `android/docs/preview-demo-playlist-builder-mock.png`
  (6 langkah: mood → genre/artis acuan → energi → bahasa/era → jumlah → hasil)
- Wizard 5 pertanyaan + 1 layar hasil; lagu hasil contoh di mock, bukan data server.

## Rencana implementasi (APK saja, desktop jangan disentuh dulu)
- File baru: `PlaylistBuilder.java` (state wizard + logika generate) di
  `android/src/id/bywan/oasis/`; UI wizard di `MainActivity.java` pakai
  komponen yang sudah ada (`pill`, `dropdown`, `OasisDialog`, `plainRow`,
  `addTrackRows`, `renderLocalPlaylist`, `play(List,int)`).
- Entry point: tombol "Playlist Builder" di Library (dekat "+ Playlist baru")
  + dari sidebar Playlists; rute baru `Route("builder",...)` supaya
  back/forward history v30 tetap jalan.
- State: `mood, seedText, genre, energi, bahasa, era, count(10/20/30)`.
  Genre/artis acuan boleh skip (langkah 2). Semua pilihan bisa diubah
  sebelum generate; hasil bisa di-generate ulang.

## Generate — dari Innertube asli, jangan karang lagu
Sumber yang sudah ada di `Innertube.java` (dipakai ulang, bukan duplikat):
- `search(q)` — query gabungan, contoh: `"lagu santai indie indonesia"`.
- `categories()` + `browseDetail("FEmusic_moods_and_genres_category", params)`
  — mood chip Home sudah pakai jalur ini (`renderHome` baris ~2064):
  Santai/Fokus/Semangat!/Sedih/Romantis/Tidur/Olah Raga/Bepergian.
- `radio(videoId)` — perluasan dari lagu benih kalau seed artis/lagu ketemu.
- `filteredOut(t)` + `store.isHidden(t)` — hasil wajib lewat filter yang sama
  (hide explicit/video, Tidak tertarik).

Urutan generate (background thread, seperti `applySearch`):
1. Kueri utama: mood + genre + bahasa (mis. `"lagu santai indie"`,
   `"lagu fokus lofi"`, `"lagu semangat upbeat indonesia"`).
2. Kalau ada seed artis: `search(seed)` ambil 1–3 lagu benih → `radio()` tiap
   benih buat perluasan; seed dipakai sebagai benih, bukan batas kaku.
3. Kalau mood punya kategori server: ambil lagu dari halaman kategori itu.
4. Gabung → dedupe by `Track.key()` (videoId) → buang `filteredOut`/`isHidden`
   → buang tanpa videoId → potong ke count yang diminta.
5. Validasi putar (jujur, jangan klaim): TIDAK pre-flight semua lagu
   (mahal, N× player call). Lagu yang gagal saat diputar sudah ditangani
   jalur normal `PcmEngine`/fallback kandidat; kalau hasil < count,
   tampilkan jujur "dapat X dari Y yang diminta, N dilewati" + tombol
   "Cari lagi" (generate ulang dengan kueri cadangan). Jangan isi dengan
   lagu asal biar angka pas.
6. Simpan: `store.playlists()` + nama default `"Builder — <Mood> <Genre>"`
   (hindari tabrakan nama: tambah `(2)` kalau sudah ada) →
   `store.savePlaylists(m)` → buka `renderLocalPlaylist` + tombol Putar
   (`play(list, 0)`).

## Pemetaan pilihan → kueri (draft)
- Mood: Santai/Fokus/Semangat/Sedih/Romantis/Tidur/Olahraga/Bepergian
  (sesuai chip Home; "Semangat!" di chip, "Olah Raga" di chip).
- Energi: Slow → tambah "slow acoustic"; Sedang → tanpa kata tempo;
  Ngebut → "upbeat energetic".
- Bahasa: Indo → "indonesia"; Barat → "western english"; Campur → tanpa kata.
- Era: 2010-an → "2010s"; 2020-an → "2020s"; Bebas → tanpa kata.
- Genre chip: Pop/Indie/R&B/Lofi (+ teks bebas seed).
- Jumlah: 10 (±40 mnt) / 20 (±1 j 20 mnt) / 30 (±2 jam) — estimasi dari
  `totalDur()` hasil nyata, bukan angka tetap.

## Bukti probe VM (2026-12-12, persiapan)
- `Innertube.search` via endpoint yang sama (`WEB_REMIX`, key repo):
  kueri "lagu santai indonesia", "lagu fokus lofi",
  "lagu semangat upbeat indonesia" — ketiganya mengembalikan respons
  `tabbedSearchResultsRenderer` berisi shelf "Songs" + `visitorData`
  (bukan error). Regex hitung videoId kasar di probe = 0 karena videoId
  bersarang di `playlistItemData`, bukan tidak ada lagu — parser
  `Innertube.parseItem` yang sudah ada yang menangani itu.
- Jadi jalur search buat generate sudah terbukti hidup dari VM.

## Yang masih diputuskan user (penghalang rilis)
1. **Penamaan versi di GitHub** — opsi yang disiapkan (belum dipilih):
   a. Lanjut angka berurutan: v34 / 34.0 (konsisten v30–v33).
   b. Semver fitur: 1.1.0 (fitur baru besar pertama sesudah 1.0/33.0).
   c. Penamaan lain dari dia (mis. nama rilisan / tanggal).
   Sampai dia pilih, JANGAN ubah `versionCode`/`versionName`, jangan tulis
   `update.json` baru, jangan commit.
2. Setelah penamaan dipilih: implementasi → build `build.sh` (aapt2/javac/
   d8/zipalign/apksigner) → `apksigner verify` → SHA-256 + size →
   manifest siap TIDAK publish → preview mock/screenshot → commit lokal.
