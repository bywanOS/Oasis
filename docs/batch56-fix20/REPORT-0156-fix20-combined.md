# REPORT-0156-fix20-combined — Gabung fix18 + fix19 jadi satu build

- **Tanggal:** 2026-12-20 08:14–08:22 WIB
- **Perintah:** Mr Wan 08:13 WIB, tap "Gas, gabung + install (fix18 chevron + fix19 audio)"
- **Branch:** `fix20-combined`, dari fix17 HEAD `8a76781`
- **Worktree:** `~/workspace/music-player-bywan-fix20-combined`
- **Status jujur:** kode + build jadi, **BELUM terbukti live**. Tidak ada install di ronde ini
  (install fix17 masih jalan di laptop — dua install tidak boleh bentrok).
  Tidak ada publish, tidak ada push (push fix15–fix19 masih DITAHAN perintah 05:28 WIB).

## Yang digabung

| Cabang | Commit | Isi |
|---|---|---|
| fix18-chevron-fade | `0c231f2` | Chevron strip pudar, muncul pas hover doang |
| fix19-audio | `c639780` | Prefetch + buffer thread latar, refresh URL di luar jalur audio, validasi 1 MiB bedakan 403 vs gangguan sesaat, logging jeda/underrun, visitor dari semua respons + pemanasan |

Keduanya bercabang dari fix17 HEAD `8a76781` yang sama.

## Merge

- Urutan: fix18 dulu (`49bc9d5`), lalu fix19 (`784f7ec`). Dua-duanya `--no-ff`.
- **Konflik: NOL.** Satu-satunya file yang disentuh kedua cabang, `src/lib.rs`,
  auto-merge dengan benar:
  - fix19: 2 baris `#[cfg(test)] pub mod test_http;` (depan file).
  - fix18: `slide_pill_alpha(strip_hover, pill_hover)` + 2 tes alpha yang diubah
    (bagian lain file, tidak bersinggungan).
  - Tidak ada resolusi manual — diff gabungan vs `8a76781` persis jumlah kedua
    cabang: **+1438/−162** (fix18 +274/−71, fix19 +1164/−91).
- Isi fix18/fix19 **tidak diubah** — hanya merge commit + laporan ini.
- Worktree fix17/fix18/fix19 tidak disentuh (HEAD masing-masing tetap
  `8a76781` / `0c231f2` / `c639780`).

## Isi gabungan (ringkas — detail di laporan masing-masing)

**fix18 — chevron pudar:**
- `slide_pill_alpha(strip_hover, pill_hover)`: mouse di luar strip = (0,0)
  pill SEMBUNYI total; di atas strip = (0,25/0,60) pudar; tepat di atas pill =
  (0,45/0,75) naik sedikit; terang lama (0,75/1,0) tidak ada lagi.
- `draw_slide_pill` tambah param `strip_r`; alpha (0,0) tidak digambar tapi hit
  klik tetap didaftar — perilaku klik sama persis. 12 panggilan di 6 strip.
- Tidak diubah: chevron lain (NP, dropdown, antrean, lirik), bentuk pill,
  durasi 1400 ms, aturan pill cuma tampil pas bisa di-scroll.

**fix19 — audio:**
- `range_reader.rs` ditulis ulang: thread fetch `stream-prefetch` ambil chunk
  256 KiB lewat kanal berbatas (3 chunk ≈ 48 dtk @128 kbps, RAM +768 KiB);
  `read()` di jalur audio cuma terima dari kanal (selama buffer ada, tidak
  sentuh jaringan); seek = generasi naik + `SeekTo`, chunk basi dibuang dua lapis.
- Refresh URL (`stream_url()`: 1–3 API + validasi + `fetch_visitor()`) pindah
  ke thread fetch, bukan lagi sinkron di `fill()`.
- Validasi 1 MiB: 403/410/4xx tolak langsung; 429/5xx/transport retry maks 3x;
  sesudah 3x tidak tuntas URL tetap dipakai + dicatat.
- Logging baru ke `error.log`: fetch chunk >500 ms, tiap refresh + durasi,
  gagal total, tiap jeda auto-recover, validasi tidak tuntas.
- Visitor: `VISITOR_CACHE` + `post_json()` tangkap `visitorData` dari semua
  respons; `stream_url()` pakai cache; thread play memanaskan sekali sebelum
  player kalau App belum punya visitor.
- Batasan (dari fix19, tetap berlaku): validasi masih probe 1 byte (bukan
  segmen 64 KiB ala APK v23); seek saat fetch basi bisa nunggu sampai timeout
  (perilaku lama); seek ke posisi dalam chunk lama sekarang selalu fetch ulang.

## Verifikasi (diukur sendiri, bukan klaim worker — ronde ini tidak pakai worker)

- **Tes `cargo test`:** lib **200 lulus / 0 gagal / 1 diabaikan**
  (192 fix17 + 8 fix19; fix18 mengubah 2 tes alpha yang ada, tidak menambah),
  helper updater **3 lulus**, core **40 lulus**, bin/probe/doc 0.
- **Build release gnullvm:** `cargo build --release --target x86_64-pc-windows-gnullvm`,
  selesai 3m 42s, exit 0.
  - Exe: `target/x86_64-pc-windows-gnullvm/release/Oasis.exe`
  - **4.511.744 B, SHA-256 `64ef6154e6313a3b1b9aee299b1967e10b447045940fcdd45e8775e0cffcb3ef`**
    (diukur dari file di disk; +512 B dari fix19 4.511.232 B — kode fix18).
  - Warning: 4 bin, semuanya lama (yang terlihat di ekor output: `SearchPill`
    dead_code di `src/app/mod.rs` — pra-ada). Merge ini tidak menambah kode
    baru, dan kedua build induk sudah dinyatakan nol warning baru di filenya.
- **`cargo fmt --check`:** 117 diff, semuanya lama (sama seperti fix18, vs 118
  baseline fix17); nol diff di file ronde ini. `cargo fmt` (rewrite) TIDAK
  dijalankan, sesuai aturan.
- **Bukti kode di hasil merge (grep):**
  - fix18: `draw_slide_pill(&mut self, r: D2D_RECT_F, strip_r: D2D_RECT_F, ...)`
    di `src/app/draw.rs:1812`; 12 panggilan `draw_slide_pill(`;
    `slide_pill_alpha(strip_hover, pill_hover)` di `src/lib.rs:1141`
    dengan (0,0)/(0,25/0,60)/(0,45/0,75).
  - fix19: thread `"stream-prefetch"` di `src/range_reader.rs:166`;
    `sync_channel::<ChunkMsg>(PREFETCH_CHUNKS)` di `src/range_reader.rs:151`;
    `VISITOR_CACHE` + tangkap `visitorData` di `src/innertube.rs`;
    `enum FetchStatus` di `src/app/actions.rs:5770`;
    logging `"stream: fetch chunk lambat ..."` di `src/range_reader.rs:322`.

## Commit

- `49bc9d5` fix20-combined: gabung fix18-chevron-fade
- `784f7ec` fix20-combined: gabung fix19-audio
- (laporan ini: commit terpisah sesudah build)

## Yang masih butuh Mr Wan / ronde berikut

1. Install + cek live build gabungan ini (ronde terpisah, sesudah install fix17
   kelar — jangan bentrok).
2. Cek live: chevron muncul pudar pas hover strip + hilang total di luar strip,
   klik tetap geser; lagu YouTube di jaringan yang biasa macet (jeda harus
   hilang); lagu yang dulu gagal LOGIN_REQUIRED (coba play ulang).
3. Kalau masih macet: cek `%APPDATA%\Oasis\error.log` — sekarang harus ada
   baris `fetch chunk lambat` / `URL diperbarui` / `auto-recover` di jam kejadian.
4. Keputusan terbuka yang belum dijawab: radius peel 14 vs 16 (sejak fix16);
   naik sedikit di hover pill (0,45/0,75) sudah pas atau mau satu tingkat pudar
   saja (0,25/0,60).
5. Push fix15–fix20 masih DITAHAN (perintah 05:28 WIB).
