# REPORT-0156-fix24-seek-line — Playhead timeline seek TANPA TITIK, ganti garis pasir

- **Tanggal:** 2026-12-20 11:10–11:38 WIB
- **Perintah:** Mr Wan 11:09 WIB, verbatim: "jangan ada titik nya dong coba, tapi ganti jadi garisnya aja yang berwarna beda cuy, untuk yang lain juga timeline seek nya..."
- **Gambar acuan:** `~/workspace/user/media_library/image/image-f425f098.png` — waveform batang vertikal teal + TITIK emas/kuning di tengah (playhead) + garis putus-putus ke kanan.
- **Branch:** `fix24-seek-line`, dari fix20 HEAD `e5800b6` ("fix20-combined: laporan gabung fix18-chevron-fade + fix19-audio")
- **Worktree:** `~/workspace/music-player-bywan-fix24-seek-line`
- **Status jujur:** kode + build jadi, **BELUM terbukti live**. Tidak ada install, tidak ada publish, tidak ada push (fix21–fix24 TIDAK ikut publish fix20 yang hold-nya dicabut 11:19 WIB — perintah itu hanya untuk fix15–fix20).

## 1. Inventaris semua timeline seek — sebelum vs sesudah

Titik playhead desktop ternyata SATU tempat saja: ujung `draw_seek_style` menggambar
lingkaran di posisi progress **sesudah** `match` gaya — jadi titik itu muncul di
keempat gaya dan di semua pemanggil. Titiknya: lingkaran luar **turquoise r7**
+ lingkaran dalam **pasir (SAND) r3,5**, di `(seek.left + wdt*ratio, cy)`.

| # | Lokasi | File + fungsi | Sebelum (titik) | Sesudah (garis) |
|---|---|---|---|---|
| 1 | Player bar (bar bawah) | `src/app/draw.rs`, `draw_nowbar` → `draw_seek` (slot 40px, cy±20) | Titik turquoise r7 + pasir r3,5 | **DIUBAH** — garis pasir vertikal 2px setinggi slot (40px) |
| 2 | Fullscreen Now Playing | `src/app/draw.rs`, `draw_fullscreen` → `draw_seek` (area 34px) | Titik yang sama | **DIUBAH** — garis pasir vertikal 2px setinggi area (34px) |
| 3 | Mini player (dalam window) | `src/app/draw.rs`, `draw_mini_flyout` → `draw_seek` (area 24px) | Titik yang sama | **DIUBAH** — garis pasir vertikal 2px setinggi area (24px) |
| 4 | Flyout tray (jendela mini terpisah) | `src/app/flyout.rs`, `draw_flyout` — seek digambar sendiri (SELALU Garis kapsul 4px) | Titik turquoise r7 + pasir r3,5 | **DIUBAH** — garis pasir vertikal 2px setinggi area seek |
| 5 | Preview 4 gaya di menu Timeline seek | `src/app/draw.rs`, `draw_timeline_menu` → `draw_seek_style(..., preview)` | Titik yang sama di tiap preview mini | **DIUBAH** — ikut `draw_seek_style`, garis tampil di preview juga |
| 6 | Timeline lirik | — | **Tidak ada titik** — lirik tidak punya penanda posisi sendiri; klik baris lirik = seek, dan seek-nya digambar oleh fullscreen (baris 2 di atas, sudah diubah). Tidak diubah apa-apa di sini. | — |
| 7 | Notifikasi / SMTC | `src/app/smtc.rs` | **Tidak ada titik** — SMTC hanya kirim posisi/durasi ke sistem (timeline Windows), tidak menggambar seek. | — |

Keempat gaya seek (`draw_seek_style`, `src/app/draw.rs:3641`): Garis (0),
Gelombang (1), Garis-garis (2), Gelombang mengalir (3) — semuanya tadinya
diakhiri titik yang sama, semuanya sekarang diakhiri garis yang sama.
Progress tetap kebaca seperti sebelumnya: batang/pita/kapsul sebelum garis
terang penuh, sesudah garis redup (0,28 / 0,20 / 0,30) — tidak diubah.

### Yang dicek tapi SENGAJA tidak diubah (bukan penanda posisi timeline seek)

- Thumb slider volume (3 tempat: player bar, menu titik-tiga, fullscreen) +
  thumb crossfade — lingkaran slider, bukan seek.
- Titik pasir orbit vinyl fullscreen (`draw_fullscreen`, r5, "titik pasir
  orbit") + cincin resonansi + hub tengah vinyl — hiasan vinyl, bukan seek.
- Titik-titik penanda aktif dropdown Card/List (Settings) + titik pasir logo
  Oasis — penanda aktif/logo, bukan seek.
- Hero carousel dots (stadium 24x8) — indikator slide, bukan seek.
- Avatar lingkaran, toggle knob, ikon bulat — bukan seek.
- Semua `circle(` lain di `draw.rs` diaudit satu per satu (26 pemakaian);
  hanya 2 yang seek (keduanya sudah diganti).

### Catatan jujur soal gambar acuan

Titik di gambar **cocok persis** dengan titik desktop (lingkaran luar
turquoise + inti pasir — di thumbnail kecil terbaca sebagai titik emas).
Tapi **garis putus-putus ke kanan titik** di gambar TIDAK punya pasangan di
kode desktop: area belum-diputar di desktop adalah batang vertikal redup
(alpha 0,28, gaya Gelombang) / kapsul redup / pita redup — bukan garis
putus-putus horizontal. Jadi gambar itu kemungkinan dari Space (web) atau
crop/perbesaran, BUKAN tangkapan desktop 1:1. Yang pasti: titiknya nyata
ada di desktop, dan titik itulah yang dibuang. Garis putus-putus itu tidak
diubah/ditiru karena tidak ada di desktop.

## 2. Warna garis + alasan

- **Warna: PASIR (SAND) — (0,949, 0,753, 0,471), ≈ #F2C078, alpha 1,0** —
  warna yang SAMA dengan inti titik lama. Sinyal "posisi sekarang" tetap
  dikenali (emas di atas teal), hanya bentuknya berubah dari titik jadi
  garis. Ini default yang disarankan di tugas, dan kode tidak menunjukkan
  warna lain yang lebih cocok: turquoise sudah dipakai batang/kapsul
  progress, jadi garis turquoise akan menyatu dengan progress; pasir
  adalah satu-satunya aksen kontras kedua di palet (token `SAND()` di
  `src/app/mod.rs:220`, sama di keempat tema).
- **Lebar: 2px** (`px-1 .. px+1`), ujung atas-bawah radius 1 (lewat `rr`).
- **Tinggi: setinggi area seek** (slot penuh: 40px player bar, 34px
  fullscreen, 24px mini, area seek flyout) — bukan cuma setinggi kapsul
  4px, supaya di gaya Gelombang garis sejajar tinggi batang waveform.
- **Posisi: `oasis::seek_line_x(left, width, ratio)`** (baru, `src/lib.rs:374`) —
  x = ujung progress, dijepit 1px dari tiap tepi supaya garis 2px tidak
  keluar trek; trek sempit (≤2px) = tengah trek; ratio di luar 0..1 dijepit.
- Deskripsi gaya di menu ikut diubah: "Garis lurus + titik pasir" →
  "Garis lurus + garis pasir". Komentar lama yang menyebut "thumb"/"titik"
  di jalur seek diperbarui (3 tempat); perilaku klik/drag seek TIDAK
  berubah (hit rect sama, `seek_commit` pas lepas sama, animasi sama).
- Helper `circle` di `flyout.rs` + import `D2D1_ELLIPSE`/`D2D_POINT_2F`
  yang jadi tidak terpakai sesudah titik dibuang ikut dihapus, supaya
  tidak menambah warning baru.

## 3. Bukti build + tes (angka persis dari output)

- **Tes `cargo test --lib`:** **201 lulus / 0 gagal / 1 diabaikan**
  (200 fix20 + 1 tes baru `seek_line_x_di_ujung_progress_dijepit_tepi`).
- **Tes helper updater `cargo test --bin oasis-updater`:** **3 lulus**.
- **Tes core `cargo test --test core`:** **40 lulus**.
- **Build release gnullvm:** `cargo build --release --target x86_64-pc-windows-gnullvm`,
  selesai 5m 35s, exit 0. (Upaya build pertama mati di tengah karena VM
  restart sendiri — SIGTERM sesudah ~8 menit, uptime reset ke 1 menit;
  build diulang dari awal dan selesai.)
  - Exe: `target/x86_64-pc-windows-gnullvm/release/Oasis.exe`
  - **4.511.744 B, SHA-256 `251c6e08273a678ce0f205af7cd9d14cd6dd1dd6a6ae3672caf99f8047e4917c`**
    (diukur dari file di disk; ukuran sama persis dengan fix20 4.511.744 B.)
  - Warning: lib 1 + bin 4, semuanya lama — `cargo check` ulang
    memastikan nol warning baru di file ronde ini (lib: `romanize.rs:10`
    unreachable pattern; bin: `mod.rs:2944` parens, `actions.rs:1497`
    `fetched` tak terbaca, `mod.rs:63` `search_pill_w`, `mod.rs:341`
    `SearchPill` — semua pra-ada).
- **`cargo fmt --check`:** 117 diff, semuanya lama (sama seperti fix20);
  nol diff di baris ronde ini. `cargo fmt` (rewrite) TIDAK dijalankan.
- **Bukti titik hilang dari jalur seek (grep):**
  - `draw_seek_style` tidak lagi memanggil `circle(` — hanya `seek_line_x`
    + `rr` garis pasir (`src/app/draw.rs:3775`).
  - `draw_flyout` sama (`src/app/flyout.rs:572`).
  - `circle(` di `draw.rs` tinggal 26 pemakaian non-seek (sudah diaudit).

## Commit

- `cb1a249` fix24-seek-line: playhead titik → garis pasir + tes seek_line_x
  (exe 251c6e08, lib 201/updater 3/core 40) — kode + laporan ini.
- (komit ini: perbaikan baris hash laporan di atas, sesudah commit kode)

## Yang masih butuh Mr Wan / ronde berikut

1. Install + cek live: garis pasir muncul di posisi lagu di player bar,
   fullscreen, mini player, dan flyout tray — di keempat gaya timeline;
   klik/drag seek tetap jalan; progress sebelum/sesudah garis tetap beda
   jelas.
2. Keputusan desain terbuka: garis setinggi area seek (40px di player bar)
   di gaya Garis yang track-nya cuma 4px — kalau terasa terlalu tinggi,
   alternatifnya garis setinggi ~14px di tengah (tinggal ubah tinggi di
   `draw_seek_style`, satu tempat).
3. Push fix24 TIDAK ikut publish fix20 (hold dicabut 11:19 WIB hanya untuk
   fix15–fix20); push tetap ditahan sampai Mr Wan bilang.
