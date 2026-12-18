# REPORT-0156-fix12 — Batch 12: 4 fitur aplikasi musik + fix UAC cara A (0.1.57)

**Tanggal:** 2026-12-18 · **Base:** batch11 `df13875` · **Branch:** `batch12`
**Worktree merge:** `~/workspace/music-player-bywan-fix12-merge`
**Status:** BUILD + REPORT SAJA — belum install ke laptop, belum rebuild installer,
belum push GitHub, belum publish/update manifest. Installer baru (Setup 0.1.57 ke
Program Files) dibangun SESUDAH Mr Wan ACC behavior changes di §4.

## 0. Ringkasan eksekutif

Batch 12 = semua yang Mr Wan ACC 23:20 WIB ("1234" = keempat fitur + UAC cara A),
satu batch, satu install nanti via Setup 0.1.57 (Setup 0.1.56 di Desktop SUPERSEDED,
jangan di-double-klik; install batch 11 terpisah juga SUPERSEDED).

| Item | Hasil |
|---|---|
| 1. Panel Audio Pipeline | Baru di Now Playing, 6 baris read-only dari engine |
| 2. Lirik multi-provider | Mesin LRCLIB+Kugou di-cherry-pick (BUKAN raw merge) + lrc.red, PaxSenix, BetterLyrics terverifikasi live |
| 3. Layout Poster | Mode fullscreen ke-5, cover gede + judul gede |
| 4. "Dengarkan lagi" | Seksi Home baru dari Riwayat yang sudah ada |
| 5. Fix UAC cara A | `runas` per update + relaunch tanpa elevasi via `explorer.exe` |

**Exe (saya build + verifikasi sendiri di merge tree):**
`Oasis.exe` **4.409.344 B, SHA-256
`e6aa2654ec316c661ff4068a933ce75b601ca67904124f192610fbad857bcbe3`**,
FileVersion/ProductVersion **0.1.57.0** (diparese dari `VS_FIXEDFILEINFO` di PE;
pola 0.1.56 tidak ada lagi di `.rsrc`).
`oasis-updater.exe` **446.976 B, SHA-256
`a68bd6e6e1383ae609d93c012433f143001dc4795366240a483c2e7e52c2b4b9`**
— rebuild, JANGAN install; updater laptop `34b5b7f3…` tetap yang berlaku sampai
Setup 0.1.57 (helper dipatok ke versi installer, lihat §3.5).

**Tes (saya jalankan sendiri di merge tree, `cargo test --offline`):**
**lib 172 lulus + 1 ignored, helper 3, core 40, 0 gagal.**
Baseline batch 11: lib 151/2/37. Rekonsiliasi: lib +21 (W1 +5, W2 +15, W3 +1 —
tes relaunch W3 yang satu lagi ada di bin helper, bukan lib), helper +1, core +3
(tes lirik W2). Dicek silang via `cargo test --lib -- --list`: 173 terdaftar
termasuk 1 ignored — semua angka cocok, tidak ada tes hilang di merge.
Build release gnullvm exit 0 (2m 52s), **0 warning baru** — 5 warning yang ada
semuanya pre-existing (`romanize.rs`, `mod.rs:63/2765/296`, `actions.rs:1492`),
bukan dari kode batch 12.

**Merge:** W1 `d7d62d8` → `f796729`, W2 `2c5d160` → `563d190`, W3 `bd3c667` →
`f797eca` — ketiganya merge bersih, **nol konflik**. Diff vs base: 29 file,
+3921/−60. `cargo fmt` tidak pernah dijalankan tanpa `--check`.

**Yang BELUM terbukti (jujur, berlaku untuk SEMUA item):** tidak satu pun perilaku
baru yang terlihat live — Wine tidak ada di VM, jadi tidak ada render, tidak ada
klik, tidak ada prompt UAC, tidak ada fetch Schannel yang terbukti di app.
Yang terbukti di VM: kompilasi Windows + logika murni via unit test + mock
berlabel MOCK (hanya W1). Rasa/tampilan/angka live hanya bisa diputuskan
sesudah install di laptop Mr Wan.

---

## 1. Panel Audio Pipeline / Signal Path (W1)

**Commit:** `d7d62d8` (branch `fix12-w1`) · **Report:** `BUILD-W1.md`

Kartu read-only 6 baris di Now Playing, di bawah Credits, hanya kalau ada lagu:
Codec, Bitrate, Sample rate, Bit depth, Decoder, Output. Panel menambah tinggi
konten NP 156px (kartu 140 + celah 16); panel bisa discroll, tidak ada yang
ketutup.

**Sumber datum (asli dari engine, bukan karangan):**
- Codec/bitrate stream: mime/itag/`averageBitrate` Innertube (`StreamInfo.bitrate`
  baru, dibawa `Cmd::PlayStream`); lokal: probe header lofty.
- Sample rate: decoder rodio. Output: nama device sink yang sedang dibuka
  (`EngineState`, dari cpal).
- **Bit depth stream selalu "—"** — rodio tidak mengekspos bit depth sumber;
  tidak dikarang, tidak diprobe ulang. Bit depth lokal (lofty) juga belum
  terbukti (belum ada file lokal yang diputar di VM).

**Bukti kode:** `src/app/draw.rs:8458-8475` (kartu "Audio Pipeline"),
`src/app/engine.rs` (+124, info stream), `src/lib.rs` (+226, `StreamInfo` +
`contrast_tests`), `src/innertube.rs` (+5).

**Celah jujur:**
- Panel saat loading stream: semua baris "—" kecuali Decoder — jujur, tapi
  bisa terlihat seperti panel rusak sesaat.
- Codec lokal "MP3" dari varian lofty `Mpeg` (MP1/MP2 langka akan salah label).
- Nama output device bisa panjang dan ter-clip (DirectWrite clip ke rect nilai).
- Nilai panel belum pernah dicocokkan dengan stream nyata di laptop.

## 2. Lirik multi-provider (W2)

**Commit:** `33821c7` (langkah 1) + `2c5d160` (langkah 2), branch `fix12-w2` ·
**Report:** `BUILD-W2.md`

### 2a. Cherry-pick mesin lirik — BUKAN raw merge

`git cherry-pick -n 58cec80` (branch `lyrics-engines`), file non-lirik
dikembalikan ke base. Diff langkah 1 vs base hanya: `src/lyrics.rs` (baru,
1241 baris), `src/lib.rs` (+1 `pub mod lyrics`), `src/lrc.rs` (+20),
`src/lrclib.rs`, `src/app/actions.rs` (2 call site), 3 tes lirik di
`tests/core.rs` + fixture `uslt.mp3`. **Tidak ada hunk ambigu, tidak ada
revert batch 6–10.** Satu koreksi tipe saat build: `Source::Local.path` di
batch 11 adalah `String` (bukan `PathBuf` seperti base batch 5) → call site
ditambah `.map(std::path::Path::new)`. `tests/core.rs` yang konflik
dikembalikan ke versi base + 3 tes lirik ditambah manual; `tests/live_kugou_probe.rs`
+ doc laporan dari commit itu dihapus (bukan bagian engine).

### 2b. Probe provider tambahan — LANGSUNG via curl dari VM

| Provider | Hasil probe | Masuk? |
|---|---|---|
| **lrc.red** | ✅ `search.json` → ISRC → `/s/{isrc}.lrc`; Blinding Lights 37 baris ber-waktu; `.lrc` enhanced, 290 tag kata di-strip. Cadangan `.ttml` terbukti perlu: Someone To Stay `.lrc` 404 tapi TTML ada 72 baris. Tanpa key. Miss = `hits: []` | Ya |
| **PaxSenix** | ✅ iTunes Search (tanpa key) → Apple id → `/apple-music/lyrics?id=`, field `lrc` siap parse; Blinding Lights 35 baris, Bohemian Rhapsody 73 baris. Miss = 404; kadang 503 "busy" → retry sekali lalu lanjut | Ya |
| **BetterLyrics** | ⚠️ sebagian: `/getLyrics` → JSON `ttml` (35/73/72 baris, cache HIT). Tapi query belum di-cache = **401 "API key required"** — tanpa key hanya lagu populer yang terbantu; 401 dicatat sebagai `Error`, bukan `NotFound` | Ya, cache-only |
| **BiniLyrics** | ❌ 307 redirect ke `lrc.red/api/v1` — data sama dengan lrc.red, bukan sumber independen | TIDAK |
| LRCLIB / Kugou | Pembanding masih jalan (LRCLIB 37/56 baris; Kugou search hash 晴天 cocok fixture lama) | Tetap |

**Urutan fetch:** lokal `.lrc`/USLT → LRCLIB → Kugou → lrc.red → PaxSenix →
BetterLyrics. Sinkron pertama menang; kalau semua polos, polos dari provider
paling awal. Gagal satu provider = lanjut + log ke `error.log`, bukan crash.
Baru: parser TTML (`ttml_to_lyrics`), `strip_angle_tags`, `fetch_lyrics_traced` +
`ProviderAttempt`/`ProviderOutcome`, field `Lyrics.provider`. 4 fixture respons
nyata di `tests/fixtures/` (lrc.red LRC+search, BetterLyrics JSON, PaxSenix JSON).

**Tampilan:** strip panel lirik `Lirik sinkron · {provider}` (turquoise) /
`Lirik polos · {provider}…`; empty state menampilkan hasil nyata per provider
(`Tidak ketemu di … . BetterLyrics gagal, coba lagi nanti.`). Satu koreksi
jujur saat nulis tes: "PaxSenix 36 baris" awal ternyata termasuk 1 baris
metadata `[by:…]` — yang benar 35 baris ber-waktu.

**Celah jujur:**
- Tampilan provider belum pernah dilihat live; fetch di dalam app (Schannel
  Windows) belum teruji di laptop — probe curl VM ≠ bukti fetch di app.
- BetterLyrics butuh API key untuk lagu non-cache (pertanyaan §6.1).
- Kasus offline: provider lama (LRCLIB/Kugou/lokal) tidak membedakan network
  error vs miss — empty note bisa bilang "tidak ketemu" padahal internet mati.
- Cari lirik manual masih LRCLIB saja.

## 3. Layout Poster (W1)

**Commit:** `d7d62d8` · **Report:** `BUILD-W1.md`

Mode fullscreen ke-5 di dropdown mode (Both/Cover/Lirik/Video/**Poster**),
persisten di `settings.np_mode`; nilai lama 0–3 tetap valid, >4 dijepit ke 4.
Cover kotak gede di tengah + judul f28 + artis, tanpa vinyl/riak, tanpa lirik;
seek/kontrol bawah tetap jalan. Mode lama tidak berubah.

**Bukti kode:** `src/app/draw.rs:10535-10733` (mode Poster), `:11029` (dropdown
5 mode). **Mock:** `mock-fix12-poster.png` (berlabel MOCK).

**Celah jujur:** belum terlihat live (ukuran cover di jendela kecil, pill
bahasa/status terjemahan tetap tampil walau tanpa lirik — pertanyaan §6.5).

## 4. "Dengarkan lagi" (W1)

**Commit:** `d7d62d8` · **Report:** `BUILD-W1.md`

Seksi Home baru (strip id 1003) dari seksi Riwayat server yang SUDAH ADA —
tanpa data baru, tanpa ubah format penyimpanan riwayat. Strip plumbing batch 9
(center-crop, no snap, 1400ms, peek 64); klik kartu = putar seperti kartu Home
lain. Riwayat kosong / mode tamu = seksi tidak tampil (tidak ada seksi kosong
palsu). **Seksi Riwayat tidak lagi tampil di bawah judul servernya di Home**
(diganti strip ini) — tapi Recents di rail + halaman Library > Riwayat TIDAK
berubah.

**Bukti kode:** `src/app/draw.rs:4103-4156`. **Mock:** `mock-fix12-replay.png`
(4 kartu + peek 64px + pill chevron kanan, berlabel MOCK).

**Celah jujur:** strip dengan data Riwayat akun asli belum terlihat live; klik
kartu memutar lagu yang benar belum terbukti; posisi seksi (saat ini sesudah
"Recommended artists") belum diputuskan final (§6.4).

## 5. Fix UAC cara A (W3)

**Commit:** `bd3c667` (branch `fix12-w3`) · **Report:** `BUILD-W3.md` ·
**Dasar:** `~/workspace/oasis-uac-investigation.md` §4A, diimplementasi persis.

- **(a) `runas`:** `src/updater.rs:312-406` — `UAC_CANCELLED = 1223`, enum
  `ElevatedLaunchError` + `message()`, `classify_elevated_launch_error()`
  (murni, dites unit), `launch_elevated_helper()` via `ShellExecuteExW` verb
  `"runas"`, `nShow` SW_HIDE, `SEE_MASK_NOCLOSEPROCESS`.
  `src/app/actions.rs:1167` — `apply_update` memanggil itu menggantikan
  `Command::new(&helper).spawn()` (grep: spawn lama sudah tidak ada);
  quit hanya sesudah launch OK; tolak UAC → status persis
  "Update dibatalkan di prompt UAC", app tidak keluar.
  `Cargo.toml:71-74` — tambah fitur `Win32_System_Registry` ke crate `windows`
  0.57 yang sudah ada (bukan dependensi baru; `SHELLEXECUTEINFOW` butuh field
  `HKEY`).
- **(b) Relaunch tanpa elevasi — dipilih jalur pragmatis `explorer.exe`:**
  `src/bin/oasis-updater.rs:302-304` `relaunch_command()` (murni) + `:411-417`
  pemakaian; spawn langsung `Command::new(&exe_path)` dihapus. Alasan +
  kelemahan (bergantung Explorer jalan; kalau gagal, user buka dari shortcut)
  didokumentasikan di kode. Cara benar (token explorer + `CreateProcessAsUser`)
  ditolak untuk batch ini karena helper sengaja std-saja — pertanyaan §6.2.
- **(c) `install_staged_helper` (`src/updater.rs:505`) — kode TIDAK diubah**,
  hanya komentar dokumentasi: helper dipatok ke versi installer, gagal
  diam-diam di Program Files adalah perilaku sadar, bukan bug.

**Tidak ada perubahan `.iss`, tidak ada publish/update manifest live.**
**Celah jujur (paling penting di batch ini):** tidak ada perilaku runtime
Windows yang terbukti live — prompt UAC muncul sekali, tolak-UAC → status +
app tetap jalan, terima-UAC → `swap_file` di Program Files berhasil, dan
Oasis sesudah update **tidak jalan sebagai admin** (poin paling rawan) semuanya
masih harus dites di laptop Mr Wan sebelum rilis 0.1.57. Yang terbukti di VM
hanya kompilasi Windows + logika murni via unit test.

---

## 4. DAFTAR BEHAVIOR CHANGES (butuh ACC sebelum install)

1. **Panel "Audio Pipeline" baru di Now Playing** (di bawah Credits, hanya
   kalau ada lagu): 6 baris read-only dari engine. Tanpa lagu panel tidak ada;
   lagu habis/gagal/stop → semua baris "—". Konten NP bertambah 156px (bisa
   discroll, tidak ada yang ketutup).
2. **Mode fullscreen "Poster" baru** (ke-5 di dropdown, persisten): cover gede
   tengah + judul gede + artis; tanpa vinyl/riak, tanpa lirik. Mode lama
   tidak berubah; settings lama tetap valid.
3. **Seksi Home "Dengarkan lagi" baru** (dari Riwayat server): tampil kalau
   Riwayat ada isinya, tidak tampil kalau kosong/tamu. Seksi Riwayat TIDAK
   lagi tampil di bawah judul servernya di Home (Recents rail + halaman
   Library > Riwayat tidak berubah).
4. **Lirik dicari juga di lrc.red, PaxSenix, BetterLyrics** sesudah Kugou
   gagal — lagu yang dulu kosong bisa ketemu (khususnya lagu Barat populer
   yang ada di Apple Music). Urutan lokal → LRCLIB → Kugou tetap didahulukan;
   sinkron pertama tetap menang.
5. **Panel lirik menampilkan provider pemenang + status sync**
   (`Lirik sinkron · lrc.red` / `Lirik polos · LRCLIB …`); empty state
   menampilkan daftar provider yang sudah dicoba + mana yang gagal teknis.
6. **Klik "Update sekarang" kini memunculkan prompt UAC** (sekali per update).
   Sebelumnya: tidak ada prompt, helper jalan tanpa elevasi dan update gagal
   di Program Files.
7. **Tolak UAC = status baru** "Update dibatalkan di prompt UAC", app tetap
   jalan, lagu tetap muter. Gagal luncurkan helper lain = status baru
   "Update batal: helper gagal diluncurkan (kode Windows {kode})".
8. **Sesudah update sukses, Oasis diluncurkan lagi lewat `explorer.exe`**
   (bukan spawn langsung dari helper). Secara kasat mata sama — bedanya hanya
   token/integrity proses: tidak lagi admin.
9. **Helper tetap dipatok ke versi installer** — `install_staged_helper` tetap
   gagal diam-diam di Program Files; helper baru hanya masuk lewat Setup.
10. **Versi naik ke 0.1.57** (version resource + `CARGO_PKG_VERSION` +
    `current_version_code()` 57). Manifest live belum di-update — itu urusan
    rilis, bukan batch ini.

## 5. Yang TIDAK berubah

- Urutan Home lain, mode fullscreen lama, format penyimpanan riwayat/settings,
  perilaku putar/audio (panel + `StreamInfo` hanya data tambahan), cek
  manifest/unduh/verifikasi hash/`pending.json`/`swap_file` atomik/
  `update-result.json` (alur update selain elevasi + relaunch).
- Tidak ada provider lirik yang dihapus; tidak ada seksi palsu / kartu mati.
- APK tidak disentuh (masih v0.1.44); `.iss` tidak disentuh; manifest
  `update-desktop.json` tidak disentuh.

## 6. Pertanyaan terbuka (untuk Mr Wan)

1. **BetterLyrics API key?** Daftar API key (gratis?) supaya lagu yang belum
   di-cache juga bisa diambil, atau biarkan cache-only? Kalau mau, siapa yang
   daftar + simpan key-nya (jangan di-hardcode di repo).
2. **Strip provider di fullscreen juga?** Tambahkan `Lirik sinkron ·
   {provider}` di `draw_fullscreen`, atau panel saja cukup?
3. **Cari lirik manual multi-provider?** Dialog cari manual saat ini hanya
   LRCLIB — perluas ke lrc.red (search.json sudah ada) atau biarkan?
4. **BiniLyrics sebagai alias?** W2 sudah memutuskan TIDAK (duplikat lrc.red)
   — konfirmasi saja.
5. **Kasus offline:** perlukah `lrclib`/`kugou` membedakan network error vs
   miss supaya empty note tidak bilang "tidak ketemu" pas internet mati?
   (Refactor kecil, bisa batch berikut.)
6. **Relaunch via `explorer.exe` vs `CreateProcessAsUser`:** apakah
   `explorer.exe` diterima sebagai solusi permanen, atau mau cara benar di
   batch berikut? Cara benar butuh Win32 di helper (mengubah arsitektur
   "helper = std saja").
7. **"Dengarkan lagi" saat Riwayat = seksi pertama** (lagu sudah di
   hero/grid/quick picks) — biarkan tampil atau sembunyikan?
8. **Panel Pipeline saat tidak ada lagu:** sembunyikan total (saat ini) atau
   selalu tampil penuh "—"? Bit depth stream: biarkan "—" atau sembunyikan
   barisnya buat stream?
9. **Posisi "Dengarkan lagi"** (saat ini sesudah "Recommended artists") —
   mau dipindah?
10. **Pill bahasa/status terjemahan di mode Poster** walau tanpa lirik —
    sembunyikan?
11. **User non-admin:** tanpa kredensial admin, update in-app tidak bisa jalan
    sama sekali — harus pakai Setup. Apakah Settings perlu menjelaskan ini
    saat update gagal karena 1223 berulang?
12. **Verifikasi live UAC (paling penting):** siapa yang menjalankan skenario
    UAC terima/tolak + cek admin di laptop, dan kapan? Sampai itu jalan,
    perbaikan UAC berstatus "terbukti kompilasi + unit, belum terbukti live".

## 7. Bukti verifikasi koordinator (bukan klaim worker mentah)

- Merge W1/W2/W3 ke `batch12` bersih, nol konflik; HEAD merge `f797eca`.
- `cargo test --offline` di merge tree: lib 172 + 1 ignored, helper 3,
  core 40, 0 gagal (log `run-fix12-merge-test.log`).
- `cargo build --offline --release --target x86_64-pc-windows-gnullvm --bin
  Oasis --bin oasis-updater` exit 0 (log `run-fix12-merge-build.log`).
- Exe + SHA + version resource 0.1.57.0 diverifikasi dari file hasil build
  (bukan dari laporan worker): `Oasis.exe` 4.409.344 B SHA `e6aa2654…`,
  helper 446.976 B SHA `a68bd6e6…`.
- Grep bukti di merge tree: `"runas"` ada (`updater.rs`, `actions.rs`);
  `Command::new(&helper)` di `apply_update` = tidak ada; relaunch
  `explorer.exe` ada (`oasis-updater.rs`); provider lrc.red/PaxSenix/
  BetterLyrics = 48 referensi di `src/lyrics.rs`; mode Poster ada
  (`draw.rs`); "Dengarkan lagi" = 7 referensi; "Audio Pipeline" = 3.
- Cherry-pick langkah 1 W2: diff hanya file lirik + tes lirik (tidak ada
  revert batch 6–10); `git diff --stat df13875..HEAD` total 29 file
  +3921/−60.
- 0 warning baru (5 warning pre-existing, lokasi di luar kode batch 12).

## 8. Langkah berikut (bukan bagian batch ini)

1. Mr Wan ACC behavior changes §4 (+ jawab pertanyaan §6 yang mau dijawab
   sekarang; sisanya bisa batch berikut).
2. Build Setup 0.1.57 baru ke Program Files (installer dibangun sesudah ACC).
3. Mr Wan double-klik Setup 0.1.57 → verifikasi jalan dari
   `C:\Program Files\BywanOS\Oasis\` → baru bersih-bersih install lama
   (E: + AppData).
4. Verifikasi live di laptop: tampilan + klik ketiga fitur UI, nilai panel
   Pipeline vs stream nyata, lirik multi-provider (fetch Schannel + strip
   provider), skenario UAC terima/tolak + cek Oasis tidak jalan sebagai admin
   sesudah update, RAM saat muter <80 MB (target belum terukur).
5. Rilis: publish/update manifest `update-desktop.json` (versionCode 57) —
   sesudah install 0.1.57 terverifikasi live.
