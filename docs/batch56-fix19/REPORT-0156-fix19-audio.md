# Ronde fix19 — Audio: prefetch + refresh latar + validasi + logging + visitor

Tanggal: 2026-12-20 ~08:10 WIB. Perintah Mr Wan 07:52 WIB: "ini sekalian
yt music gagal kan.?? fix nya.."
Branch: `fix19-audio`, dari fix17 HEAD `8a76781`.
Status: **kode + build jadi, BELUM terbukti live.** Tidak ada install,
publish, atau push. Push fix15–fix18 masih DITAHAN (perintah 05:28 WIB).

## 1. Dua gejala yang dibetulin (satu jalur audio)

1. Audio kadang macet (dilaporkan 06:43 WIB).
2. Stream YouTube Music gagal diambil — error di UI 07:26 WIB:
   "Stream YouTube Music gagal diambil (ANDROID_VR: LOGIN_REQUIRED)" +
   footer "Home: 50 lagu + 17 playlist rekomendasi umum. Personal
   butuh login Google."

Diagnosis sudah selesai sebelum ronde ini (laporan
`docs/batch56-fix17/REPORT-audio-stutter-investigasi.md`, tidak ada
kode diubah): penyebab #1 = chunk fetch tersendat di jalur audio
tanpa prefetch; penyebab #2 = bot-wall YouTube; penyebab #3 = URL
kedaluwarsa → refresh sinkron di jalur audio. Bukan UI thread /
bukan RAM.

## 2. Perbaikan (5 item, semua sesuai diagnosis)

### #1 — Prefetch + buffer di thread latar (UTAMA)

`src/range_reader.rs` ditulis ulang: `HttpRangeReader` sekarang
punya thread fetch sendiri (`"stream-prefetch"`).

- Thread fetch mengambil chunk 256 KiB sekuensial dari jaringan
  dan mengirimnya lewat kanal berbatas (`sync_channel`,
  `PREFETCH_CHUNKS = 3`) — 3 chunk ≈ 48 detik audio @128 kbps
  (≈ 24 detik @256 kbps). RAM: 3 × 256 KiB.
- `Read::read()` (jalur audio / callback WASAPI) cuma menerima
  dari kanal — selama buffer prefetch masih ada, read tidak
  menyentuh jaringan sama sekali. Fetch lambat 5–10 detik tidak
  terdengar; target diagnosis terpenuhi dengan margin besar.
- Seek = generasi naik + perintah `SeekTo{pos, gen}` ke thread
  fetch; chunk basi (generasi lama) dibuang reader maupun thread
  fetch (dua lapis). Thread fetch berhenti sendiri kalau reader
  di-drop (kanal putus) — tidak perlu perintah stop.
- API publik tidak berubah (`new` / `set_refresh` / `Read` /
  `Seek` / `ReaderStats` / `range_response_ok` / `CHUNK_SIZE`),
  jadi `engine.rs` dan `probe.rs` tidak disentuh.
- Perubahan perilaku kecil yang dicatat: dulu seek ke posisi
  yang masih di dalam chunk lama memakai chunk itu; sekarang
  chunk selalu dibuang dan di-fetch ulang (lebih sederhana dan
  selalu benar; seek dalam chunk jadi satu fetch jaringan).

### #2 — Refresh URL di luar jalur audio

Dulu: `fill()` di jalur audio memanggil closure refresh
(`stream_url()`: 1–3 API Innertube + validasi 1 MiB +
`fetch_visitor()`) secara sinkron — bisa menahan produksi audio
hitungan detik. Sekarang: closure yang sama dipanggil oleh
**thread fetch** (bukan jalur audio). Sambil refresh jalan,
decoder tetap membaca chunk yang sudah di-buffer. Tidak ada
perubahan di `engine.rs` — closure `set_refresh` yang sama
sekarang dieksekusi di thread yang benar.

### #3 — Validasi 1 MiB bedakan 403 vs gangguan sesaat

`src/innertube.rs::url_reaches_past_1mib` ditulis ulang:

- 403/410 dan 4xx lain = URL memang mentok → tolak langsung
  (tanpa coba ulang), perilaku lama dipertahankan di sini.
- 429 / 5xx / error transport (Io/timeout/DNS/TLS) = gangguan
  sesaat → coba ulang validasi maks 3x (jeda 300/600 ms).
- Sesudah 3x masih tidak tuntas (jaringan benar-benar tidak
  bisa memastikan), URL tetap **DIPAKAI** + dicatat ke error.log
  — menolaknya lebih buruk (lagu gagal mulai total), sementara
  kalau ternyata mentok, refresh latar (#2) menanganinya di
  tengah lagu dengan buffer menahan.
- Klasifikasi lewat `ureq::Error` (3.6.0, terverifikasi di
  registry): `StatusCode(u16)` vs sisanya.

### #4 — Logging jeda/underrun

Dulu macet tidak meninggalkan jejak sama sekali (log diam
06:21–06:43). Sekarang, semua ke `error.log` via
`settings::log_error` (append per panggilan, aman dari thread
mana pun):

- Fetch chunk yang totalnya > 500 ms: `stream: fetch chunk
  lambat {ms} ms di byte {start} (percobaan {n})`
  (thread fetch, `range_reader.rs`).
- Refresh URL: `stream: URL diperbarui (403/410) dalam {ms} ms,
  lanjut byte {start}` + counter `stats.refreshes` tetap.
- Gagal total sesudah coba ulang: `stream putus: {msg}`.
- Tiap jeda auto-recover: `stream putus: auto-recover #{n} dari
  {pos} (lagu {judul})` (`actions.rs`, cabang tick yang sudah
  ada — status UI "Stream putus di … — mencoba lagi…" tetap).
- Validasi tidak tuntas: `validasi 1 MiB tidak tuntas sesudah
  3x (jaringan: {e}), URL tetap dipakai`.

### #5 — Visitor dari semua respons + pemanasan sebelum play

`src/innertube.rs`:

- Cache proses `VISITOR_CACHE: Mutex<Option<String>>` +
  `remember_visitor` / `cached_visitor` / `warmup_visitor`.
- `post_json()` (choke point semua endpoint innertube)
  menangkap `/responseContext/visitorData` dari **semua**
  respons — search/home/browse/player — bukan cuma search.
- `stream_url()`: urutan visitor = argumen eksplisit →
  cache → pemanasan sekali (`warmup_visitor()`; dulu
  `fetch_visitor()` dipanggil TIAP `stream_url()`).
- `actions.rs`: thread play memanaskan visitor sekali sebelum
  `stream_url()` kalau App belum punya visitor (thread latar,
  bukan jalur audio); `Msg::StreamReady` Ok menyinkronkan
  `self.visitor` dari cache (buat play/download berikutnya).

## 3. Verifikasi saya sendiri

- Tes dijalankan sendiri (`cargo test`, VM Linux):
  **lib 200 lulus / 0 gagal / 1 diabaikan** (192 fix17 + 8 baru),
  **helper updater 3 lulus**, **core 40 lulus**.
- 8 tes baru:
  - `range_reader`: baca utuh + seek lewat thread fetch;
    prefetch terbukti dua lapis (request chunk 1 masuk server
    SEBELUM chunk 0 selesai dibaca, DAN baca pertama chunk 1
    instan < 250 ms padahal delay server 500 ms);
    403 terus-menerus gagal jujur sesudah coba ulang + backoff
    (~1,8 dtk) dan stats.error terisi.
  - `innertube`: visitor cache simpan/baca (+ string kosong
    tidak menimpa); validasi 403 ditolak langsung; 500 dua kali
    lalu 206 lolos sesudah coba ulang; koneksi ditolak tetap
    dipakai (tidak tuntas ≠ mentok); lagu < 1 MiB tidak dicek.
- Server HTTP lokal buat tes: `src/test_http.rs` (baru, hanya
  `cfg(test)`) — Range 206, mode Normal/Slow/Forbidden/
  FailFirst, body deterministik; tidak ada jaringan luar.
- Build release gnullvm: `Oasis.exe` **4.511.232 B, SHA-256
  `1ba139fca0196c5b72e5a411fb5804d865dba8da07bfc6afcae81a6be9d8a591`**
  (diukur dari disk sesudah build ulang; build sebelumnya
  `ad8de832…` beda hash tapi ukuran sama persis — timestamp
  link PE berubah tiap build, fenomena yang sama dicatat ronde
  fix16).
- `rustfmt --check` (file yang diubah saja, tanpa `cargo fmt`):
  kode baru bersih; diff yang tersisa hanya di kode lama yang
  tidak disentuh.
- Warning build: 4 (bin) + 1 (lib) — semuanya pra-ada
  (romanize.rs pola tidak terjangkau, mod.rs parens +
  `search_pill_w`/`SearchPill` mati, actions.rs:1497
  assignment tidak dibaca). **Nol warning dari file yang
  diubah ronde ini.**

### Insiden build (diperbaiki, dicatat jujur)

Build Windows pertama gagal `E0277`: `Decoder: TryFrom<
BufReader<HttpRangeReader>>` tidak terpenuhi — `TryFrom`
rodio menuntut `R: Read + Seek + Send + Sync`, sementara
`mpsc::Receiver` hanya `Send`, bukan `Sync`. Tes lib di host
Linux tidak menangkap ini (kode `src/app/engine.rs` hanya
dikompilasi target Windows). Perbaikan: kanal penerima
dibungkus `Arc<Mutex<Receiver<ChunkMsg>>>` (kunci cuma
dipegang `read()` di thread decoder, tidak ada perebutan).
Sesudah perbaikan: tes lib tetap 200 hijau + build Windows
hijau. Pelajaran: perubahan tipe reader wajib dibuktikan
dengan build gnullvm, bukan cuma `cargo test` host.

## 4. Yang masih butuh Mr Wan (cek live)

1. Putar lagu YouTube di jaringan yang biasa macet: jeda
   harus hilang (prefetch menahan fetch lambat 5–10 dtk).
2. Lagu yang dulu gagal LOGIN_REQUIRED: coba play ulang —
   visitor hangat dari Home + pemanasan sebelum play harus
   mengurangi gagal total (bukan jaminan 100%: bot-wall
   YouTube bisa tetap menolak sesekali; login Google tetap
   urusan dia, bukan kode).
3. Sesudah macet (kalau masih ada): cek `%APPDATA%\Oasis\
   error.log` — sekarang harus ada baris `fetch chunk lambat`
   / `URL diperbarui` / `auto-recover` di jam kejadian, jadi
   penyebabnya bisa dibaca (dulu log diam total).
4. Seek beruntun / ganti lagu cepat: tidak ada suara aneh
   atau lagu nyangkut (generasi chunk + seek ulang).
5. RAM pas muter lagu (target < 80 MB) — prefetch menambah
   maks ~768 KiB buffer, tapi angka live tetap harus diukur
   di laptop dia.

## 5. Batasan + follow-up yang sengaja TIDAK dikerjakan

- Validasi 1 MiB masih probe 1 byte (bukan segmen 64 KiB
  ala APK v23): probe 1 byte bisa lolos 206 sementara segmen
  nyata 403 — tapi di desktop, 403 tengah lagu sekarang
  ditangani refresh latar + buffer, jadi dampaknya hanya
  refresh diam-diam, bukan macet. Segmen 64 KiB bisa jadi
  ronde lanjutan kalau refresh tengah lagu terbukti sering.
- Kalau thread fetch sedang terjebak di satu fetch yang
  menggantung (timeout baca 20 dtk) pas user seek, seek itu
  menunggu fetch basi selesai — sama seperti perilaku lama
  (fill() blokir). Bukan regresi; membatalkan fetch HTTP
  yang sedang jalan butuh abort handle ureq (belum ada).
- `fetch_visitor()` masih memakai search("music") sebagai
  sumber visitor segar — sama seperti sebelumnya, hanya
  sekarang sekali per proses (cache), bukan tiap play.
- Tidak ada perubahan: sidebar, play membulat, hero
  CoverColor, peel rounded, History/Library solid, cover
  lazy fetch (fix17), chevron (fix18, worker lain), theme,
  player bar, installer, APK, update.json.

## 6. Diff

- `src/range_reader.rs` — tulis ulang prefetch (618 baris
  berubah, termasuk tes baru).
- `src/innertube.rs` — visitor cache + validasi (+175).
- `src/app/actions.rs` — warmup + sinkron visitor +
  log auto-recover (+25).
- `src/lib.rs` — deklarasi `test_http` cfg(test) (+2).
- `src/test_http.rs` — baru (server tes lokal).
- Total: 4 file diubah + 1 file baru.
