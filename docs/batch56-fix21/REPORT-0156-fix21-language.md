# REPORT-0156-fix21-language — Pilihan bahasa di Pengaturan (Indonesia + Inggris)

- **Tanggal:** 2026-12-20 10:39–11:45 WIB
- **Perintah:** Mr Wan 10:39 WIB, "sekalian dah cuy tambahin pilihan bahasa di pengaturan.."
- **Branch:** `fix21-language`, dari fix20 HEAD `e5800b6`
- **Worktree:** `~/workspace/music-player-bywan-fix21-language`
- **Status jujur:** kode + build jadi, **BELUM terbukti live**. Tidak ada install,
  tidak ada publish, tidak ada push di ronde ini (push fix15–fix20 baru dicabut
  hold-nya 11:19 WIB untuk publish fix20 — fix21 TIDAK ikut, tetap di VM).

## Ringkasnya

- Pengaturan sekarang punya baris **Bahasa** (APPEARANCE, persis sesudah Theme):
  dropdown Indonesia / English, nilai aktif dicentang, auto-hide klik luar + Esc
  sama seperti dropdown Theme.
- Default **Indonesia** — tampilan yang sekarang tidak berubah sepatah kata pun.
  Pilih English, seluruh UI langsung ganti bahasa **tanpa restart**; pilihan
  tersimpan di `settings.json` (`ui_language: "Indonesia" | "English"`).
- Sistem i18n **baru dibangun** — sebelumnya tidak ada: semua teks UI hardcoded
  Indonesia di `draw.rs`/`actions.rs`. Satu-satunya "terjemahan" lama adalah
  `src/translate.rs` (terjemahan LIRIK via layanan luar), bukan UI.

## Sistem i18n yang dipakai (baru)

**`src/locale.rs` (baru, 2041 baris)** — satu tabel, dua bahasa:

- `UI_LANGS = [("Indonesia", "id"), ("English", "en")]`, enum `Lang::{Id, En}`
  (Id=0, En=1 — dipakai `self.ui_lang as u8` buat menu).
- Enum kunci `T` — **458 kunci**, tiap kunci satu pasangan
  `("Indonesia", "English")` lewat `tr(lang, key) -> &'static str`.
- `tr1..tr4(lang, key, args: &dyn Display)` — format string dengan placeholder
  `{}` posisional. **Pelajaran build:** `format!` butuh string literal, jadi
  `format!(self.tr(T::X), ...)` TIDAK bisa compile — semua 127 call site format
  diubah ke helper ini (lihat "Perjalanan build").
- `theme_names_lang` / `theme_descs_lang`, `foot_home` / `foot_text` (footer
  sidebar, bentuk jamak Inggris: "1 song" / "2 songs"), enum `FootCtx`.
- Nama tema diterjemahkan kecuali "Glass" tetap. Nama bahasa lirik (Indonesia,
  English, Melayu, …) tetap proper noun dari `translate::LANGS`.
- Tes: semua kunci tidak kosong di kedua bahasa (daftar eksplisit di
  `fix21_tabel_lengkap_kedua_bahasa`), spot-check beda bahasa, label tak dikenal
  → Indonesia, footer Inggris, helper placeholder urut.

**Penyimpanan + state:**

- `src/settings.rs`: field baru `ui_language: String` (serde default
  `"Indonesia"`); `Default` dilengkapi (build pertama gagal di sini, lihat bawah).
- `src/app/mod.rs`: field App `ui_lang: Lang` (dimuat dari settings),
  `language_menu` + `language_menu_xy`; method `App::tr(key)`; Action baru
  `LanguageMenu` + `SetLanguage(u8)` (pola ThemeMenu/SetTheme persis);
  `theme_names(lang)` / `theme_descs(lang)` delegasi ke locale.
- `src/app/actions.rs`: `save_settings` menulis `ui_language`; handler
  `LanguageMenu` (toggle + anchor + tutup menu lain) dan `SetLanguage`
  (tutup menu, simpan). `language_menu = false` ditambah ke close-all +
  TimelineMenu/ThemeMenu/QualityMenu.
- `src/app/draw.rs`: `draw_language_menu` (panel 300px, 2 baris 40px, centang
  aktif, `floating` auto-hide) + baris Bahasa di `draw_settings` (dropdown
  240px + chevron, tooltip "Pilih bahasa"). APPEARANCE sekarang 8 baris,
  `total_h = 3388.0 + rec_rows * 60.0`.
- `src/app/login.rs`: `open_login_window(..., lang)` — bahasa diteruskan ke
  thread jendela login; 5 pesan gagal ikut bahasa UI.
- `src/builder.rs`: konstanta EN (`MOODS_EN`, `ENERGIES_EN`, `LANGS_EN`,
  `ERAS_EN`, `COUNT_ESTIMATES_EN`) + accessor `moods/energies/langs/eras/
  count_estimates(lang)`; `summary_lang(lang)` (genre Pop/Indie/R&B/Lofi tetap —
  nama gaya); `summary()` delegasi ke `summary_lang(Id)` supaya tes lama tetap.

**Jumlah:** 458 kunci, 563 call site `tr`/`trN` (draw.rs 384, actions.rs 167,
flyout.rs 6, login.rs 5, builder.rs 1).

## Yang diterjemahkan (per area)

- **Pengaturan (penuh):** judul, NOTIFICATIONS, APPEARANCE (Theme, Bahasa,
  Rounded, Hero, KeepScreen, ReduceMotion, Timeline + semua opsi/deskripsi),
  PLAYBACK (Crossfade, Shuffle, Repeat, Autoplay, HideExplicit, HideVideo),
  AUDIO QUALITY (Streaming, kualitas, Download, MV, Output, Volume), EQUALIZER,
  CONTENT (Library, OpenLibrary), REKOMENDASI (kosong, sembunyikan, tampilkan),
  LYRICS (auto, highlight, panel, romanization, terjemahan, cache), WINDOWS
  (Rail, PanelWidth, ResetLayout, CloseToTray), STORAGE (cache, unduhan),
  ACCOUNT (login/logout, akun, update, versi, lisensi).
- **Sidebar/Home:** tooltip nav + footer (bentuk jamak ikut bahasa), "Dengarkan
  lagi", subtitle mode tamu/personal, "Sebentar ya" + loading, "Semua artis" +
  hitungan rekomendasi, Play/Acak, "Putar semua", "Disematkan", "Lagu Teratas",
  "Belum ada artis" + hint, "Lagu Disukai", "Kembali".
- **Library/playlist:** filter Semua/Playlist/Album/Artis, "Koleksi lu…",
  "Belum ada lagu offline", hitungan lagu, "Buat", "Playlist Builder",
  "Nama playlist baru…", "Belum ada playlist" + hint, "Playlist YouTube Music
  kamu", "Lihat isi playlist", "Putar/Hapus playlist", "Playlist baru",
  tempel link, nama playlist, "Buat playlist", rename, "Belum ada album" +
  hint, "Lihat lagu album/artis ini", "Tambah ke playlist" (4 situs),
  "Keluarkan dari playlist", "Tambah N lagu ke playlist".
- **Builder (penuh):** judul + 5 langkah (mood, genre/artis acuan, energi,
  bahasa/era, jumlah) + sub-teks, ringkasan hasil, "Membuat playlist…",
  "Belum ada hasil.", "Pilih jawaban di langkah 1–5…", "+ N lagu lagi • total",
  estimasi durasi, pilihan mood/energi/bahasa/era ikut bahasa.
- **Player/antrean/lirik:** header Antrean/Now Playing, kosong, "Kembali ke Now
  Playing", "Antrean penuh", judul Lirik, "Cari lirik manual", placeholder,
  mode fullscreen, menu titik-tiga (Suka, Tambah ke playlist, Antrean, Lirik,
  Mini player, Fullscreen), "Volume" (4 situs), sleep timer (label menit +
  "sisa m:ss"), "Mati" (3 situs), divider tooltip (3), popup update
  ("Update sekarang", catatan restart), "Tidak ada perangkat output".
- **Detail/artis/NP:** "Membuka halaman artis…", "Lagi ngambil data artis…",
  label Judul/Artis/Album/Durasi/Sumber, "Tidak tertarik (lagu ini)",
  "Jangan tampilkan artis ini", "Keluarkan dari Lagu Disukai", "Suka lagu ini",
  "Antrean habis sesudah lagu ini.", "Hapus antrean/dari antrean",
  "Bersihkan pencarian", "Liriknya belum ketemu" (3 varian), provider lirik,
  "Belum ada lagu" (4 permukaan: NP, fullscreen, mini player, SMTC) +
  "Pilih dari Home/daftar".
- **Login/auth:** panel info panjang, "Login YouTube (opsional)",
  "Jendela login kebuka…", "Login dengan Google", "Simpan cookie",
  "Buka di browser", "Belum ada folder dipilih", "Lagi nyari lagunya…",
  "Memuat kategori…", "Sembunyikan Now Playing", 5 pesan gagal jendela login.
- **Status (~100 pesan):** semua `self.status` / `mv_status` /
  `translation_status` / `cache_status` / `update_last_result` yang berformat —
  cari, buka, unduh, playlist dibuat/disimpan/dihapus/diurut, antrean,
  repeat, login/logout, Home personal/tamu, impor, pencarian, radio, artis,
  download, Builder (termasuk catatan di thread Builder — bahasa ditangkap
  sebelum `spawn`, karena `self` tidak ada di dalam closure), update
  (tersedia/sudah terbaru/gagal), stream putus + auto-recover, lirik,
  MV, file lokal, drag-drop, sleep timer.
- **Flyout:** "Belum ada lagu", "Pilih dari daftar", "Lagi memuat", "Diputar/
  Dijeda".

## Yang TIDAK diterjemahkan (sengaja, jujur)

- **Judul seksi dari server YouTube Music** ("Riwayat putar", "Quick picks",
  "Dengarkan lagi" dari server, nama chart) — data, bukan string UI. Judul
  "Dengarkan lagi" yang digambar manual dari seksi Riwayat SUDAH diterjemahkan
  ("Listen again") karena itu label buatan app.
- **Sapaan + "Quick picks"** — sudah Inggris di mode Indonesia ("Good
  morning…", "Quick picks"); tidak diubah.
- **Nama data:** playlist "Lagu Disukai" (nama playlist di data + pencocokan
  `.name == "Lagu Disukai"`), "Playlist N" otomatis, "Playlist impor N",
  nama playlist Builder "Builder — Santai Indie" (nama hasil, bukan label UI).
- **Nama produk + teknis:** "Oasis", "Open Audio Streaming & Internal Songs",
  "Glass", "Sleep timer", "Downloaded", judul jendela "Login YouTube — Oasis",
  URL ("Link lagu: https://…"), nama file.
- **Log internal:** baris `error.log` ("stream putus: auto-recover #…") tetap
  Indonesia — log teknisi, bukan UI.
- **Terjemahan lirik** (`translate.rs`, gtx/MyMemory) tidak disentuh — hanya
  label pill/menu-nya yang ikut bahasa UI.

## Cara kerja pergantian

- Pilih bahasa di Pengaturan → `SetLanguage` → `ui_lang` berubah + tersimpan
  ke `settings.json` → **seluruh UI langsung ikut tanpa restart** (semua teks
  dibaca lewat `tr()` tiap frame gambar; tidak ada cache string UI).
- Satu-satunya yang tidak ikut seketika: **tidak ada** — tidak ditemukan bagian
  yang butuh restart. (Catatan: teks yang sudah dikirim ke status bar sebelum
  ganti bahasa tetap tampil dalam bahasa lama sampai status berikutnya — itu
  riwayat, bukan bug.)
- Nilai `settings.json` yang tidak dikenal (mis. edit manual) → fallback
  Indonesia (`valid_label`).

## Build + tes

- **Build release gnullvm:** `RUSTFLAGS="-C target-feature=+crt-static" cargo
  build --release --target x86_64-pc-windows-gnullvm` — **exit 0**.
- **Exe:** `target/x86_64-pc-windows-gnullvm/release/Oasis.exe`,
  **4.592.128 B, SHA-256
  `c505a42d6b12a0efd9a1c09a2426e653d13dcf37aaa44f479c24c18d7bc04b21`**.
- **Tes:** lib **207 lulus / 0 gagal / 1 diabaikan** (baseline fix20: 200 — +7
  tes baru fix21: tabel kunci, beda bahasa, label tak dikenal, footer Inggris,
  helper `tr1..tr4`, ringkasan Builder Inggris, footer sidebar Inggris),
  helper (oasis-updater) **3 lulus**, core **40 lulus**.
- **Warning:** 1 lib (pola unreachable di `romanize.rs`, lama) + 4 bin
  (parens tak perlu, `fetched` tak dibaca, `search_pill_w`/`SearchPill` tak
  terpakai — semuanya kode lama, bukan dari ronde ini).
- **`cargo fmt --check`:** 120 diff vs baseline fix20 117. Semua 121 hunk fmt
  yang menyentuh baris ronde ini sudah diterapkan; sisa 120 adalah diff lama,
  kecuali 3 pecahan hunk di `draw.rs` (baris settings/"Quick picks"/strip lagu
  lama yang kepecah karena baris baru di dekatnya) — tidak ada pelanggaran fmt
  baru di kode ronde ini. `cargo fmt` rewrite TIDAK dijalankan (aturan lama).

## Perjalanan build (3 kegagalan, semua diperbaiki di ronde ini)

1. **`format!` butuh string literal** — `format!(self.tr(T::X), ...)` tidak
   compile (127 call site). Solusi: helper `tr1..tr4` + konverter skrip
   (atomik, hitungan asersi) + bungkus argumen `&(...)`.
2. **`Settings::default` kurang field `ui_language`** (E0063) — ditambah
   `ui_language: def_ui_lang()`.
3. **Borrow/move di closure + thread:**
   - `self.tr`/`self.ui_lang` di dalam closure `scroll_list` bentrok dengan
     `&mut self` (E0502, 3 situs) → pakai `app.tr` / `app.ui_lang`.
   - Helper `trN` ambil argumen by-value → memindahkan `String` (E0507/E0382,
     23 situs) → helper jadi `&dyn Display`, semua argumen dibungkus `&`.
   - `lang` tidak diteruskan ke thread jendela login (E0423, 5 situs) →
     `run_login_window(tx, main_hwnd, lang)`.
   - `icon_hover_at` di menu bahasa kurang 2 argumen (E0061) → tambah
     `1.0, self.hov(r)` seperti menu Theme.

## Batasan + yang belum terbukti

- **BELUM terbukti live** — belum install, belum dilihat Mr Wan. Terjemahan
  Inggris belum dibaca penutur asli; kalau ada yang kaku, itu revisi kata,
  bukan kode.
- Lebar teks Inggris lebih panjang dari Indonesia di beberapa tempat (mis.
  tombol/pill diukur dari teks — `pill_w`/`text_w` mengukur tiap frame, jadi
  layout ikut membesar, tapi belum dilihat mata).
- Dropdown Bahasa meniru Theme 1:1 (panel 300px, 2 baris) — kalau Mr Wan mau
  bentuk lain (mis. segmented kayak Timeline), itu revisi desain.
- Bahasa lain (Melayu, Arab, dsb.) = tambahan terpisah: tambah satu kolom di
  `tr()` + satu entri `UI_LANGS` — tidak ada perubahan arsitektur.

## File yang diubah

| File | Perubahan |
|---|---|
| `src/locale.rs` (baru) | Tabel 458 kunci + `Lang` + `tr/tr1..tr4` + footer + tes |
| `src/settings.rs` | Field `ui_language` + default |
| `src/app/mod.rs` | Field `ui_lang`, `language_menu`, `App::tr`, Action `LanguageMenu`/`SetLanguage` |
| `src/app/actions.rs` | Simpan bahasa, handler menu, ~100 status ikut bahasa, `lang` ke thread Builder/Home |
| `src/app/draw.rs` | `draw_language_menu`, baris Bahasa, wiring UI + Builder + NP + lirik + sleep |
| `src/app/flyout.rs` | 6 string flyout ikut bahasa |
| `src/app/login.rs` | `lang` diteruskan ke thread login, 5 pesan gagal |
| `src/builder.rs` | Konstanta EN + accessor + `summary_lang` + tes Inggris |
| `src/lib.rs` | `pub mod locale`, footer sidebar pakai `lang` + tes footer Inggris |

Diff vs `e5800b6`: **+4206/−830** (10 file, termasuk `src/locale.rs` baru +
laporan ini).
