# Laporan Rebuild Sidebar Batch 15 — Desktop (Space Oasis UI → aplikasi Windows)

**Perintah:** Koordinator, 2026-12-20 04:11 WIB — rebuild sidebar desktop
jadi replika persis sidebar Space (oasis-ui), rute TETAP NATIVE tanpa
WebView2. RAM tetap ~130 MB, audio/tray tetap native.

**Yang dikerjakan:** rebuild sidebar di worktree
`music-player-bywan-fix15-sidebar`, branch `fix15-sidebar`, di atas
batch 14 (HEAD `00076c6`). Versi tetap **0.1.57.0**. VM saja. TIDAK ADA
install ke laptop/tablet, TIDAK ADA publish, TIDAK ADA push GitHub.
Space `oasis-ui` cuma dibaca, tidak disentuh. Worktree fix14-merge
tidak disentuh.

**Cara kerja:** nilai Space diukur langsung dari sumbernya
(`~/workspace/ts-spaces/oasis-ui/index.html`, CSS "sidebar Desktop
rata satu garis" + HTML sidebar + `FOOT` + JS toggle/nav) dan dari
screenshot referensi `image-777d8f72.png`. Setiap angka tugas
dibandingkan ke CSS Space itu — dua tempat tugas dan Space ternyata
beda (lihat "Catatan jujur" no. 1 dan 2); yang dipakai nilai Space.

## Daftar beda awal (Space vs desktop batch 14)

| # | Item Space | Desktop batch 14 | Status awal |
|---|---|---|---|
| A | Logo + "Oasis" di DALAM panel sidebar paling atas (logo 26px, teks 15px bold, padding 4px 12px 14px, gap 10px) | Logo di titlebar (chip CARD 28x28 + logo 22px + teks 13px) | BEDA |
| B | Toggle SATU tombol 28x28 di ujung kiri titlebar, ikon panel-right-close 18px, warna dim jelas, hover bg turq 0.10 + ink, tooltip "Tutup/Buka sidebar" | Toggle di kanan rail (cx = tepi kanan rail − 20), ikon panel-collapse turq, FAINT alpha 0,55 + wash, tooltip "Ciutkan rail" | BEDA |
| C | Back/forward lingkaran 28px transparan, ikon 16px, disabled 0.30, hover bg card + ink, posisi TETAP di titlebar kiri sesudah toggle | Dua PILL 44x28 gelap, ikon 20px, disabled 0.35, di ujung kiri area konten (ikut lebar rail) | BEDA |
| D | Baris nav full-width, pitch 48, ikon 20px x=12, label x=48, gap 16; aktif SEMUA ikon scale 1.12 + teks turq tanpa blok; flash bg + label slide pas baru aktif | Inset 8px, pitch 50, ikon x+36 (pusat), label x+60, gap 24; aktif cuma Library scale 1.12; tanpa flash/slide | BEDA |
| E | Search 40px, full-width, margin 6 atas, padding 0 11px, gap 16, ikon 20px x=11, teks 12px x=47 | 36px, inset 8px, ikon 16px x+20, teks x+36 | BEDA |
| F | Divider margin 16 atas + 12 bawah, inset 12 | Margin 8 atas, inset 16 | BEDA |
| G | Header "Your Library" x=12, tinggi 22 | x+16, tinggi 24 | BEDA |
| H | Baris Library full-width, pitch 48, chip 26x26 radius 8, ikon chip 15, ikon gelap #1A1206, chip x=12, label x=48 | Inset 8px, pitch 50, chip 30x30, ikon 17, chip x+21, label x+60 | BEDA |
| I | Baris Playlist: plus di kotak 26x26 (.lib-plus, plus 20px turq), label x=48, pitch 48 | Plus 20px tanpa kotak, pusat x+36, label x+60 | BEDA |
| J | Footer kontekstual FOOT (12px dim, line-height 1.5, padding 14px 12px 0, bottom-anchored), tanpa "Antrean N" | Bawah sidebar cuma "Antrean N" + status | BEDA |
| K | Ciut: logo 26px tengah, ikon nav 20px tengah, chip 26px tengah, plus 26px tengah; search/label/divider/footer sembunyi | Logo tidak ada di panel; sisanya sudah | SEBAGIAN |
| L | Ritme: brand 12..38 (+14) → nav y≈52, 4×48 → search (+6) 40 → divider (+16/+12) → label 22 → 3×48 → Playlist 48 → footer bawah | Nav y=16, pitch 50, search 36, divider 12, header 24 | BEDA |
| M | Space tidak punya Recents di sidebar | Desktop punya Recents antara Library dan Playlist | FITUR DESKTOP (dipertahankan) |
| N | Saklar mode Desktop/HP/Tab di bawah sidebar | Tidak ada | PENGECUALIAN (tidak dibuat) |

Yang sudah COCOK dan tidak diubah: lebar terbuka 192 (>1240px) /
176 (≤1240px), ciut 56px, sembunyi 0, drag pembatas 144–280 +
double-click reset, expand/collapse INSTANT tanpa animasi lebar,
toggle selalu tampil, konten reflow in-flow, hover nav bg turq 0.07
(saat tidak aktif), radius baris 14, warna chip Liked turq .85 /
Downloads palm .85 / Lokal sand .85, font label 13px/600 dan 12px.

## Perubahan per item

- **A. Logo + brand — PINDAH ke panel sidebar.** Chip CARD 28x28,
  logo, dan teks "Oasis" di `draw_titlebar` DIHAPUS total.
  Brand digambar di `draw_sidebar` paling atas: logo 26px tanpa
  chip (x=12..38, y=12..38), teks "Oasis" f15b 15px di x=48.
  Tentang font: tugas bilang "format baru 15px semi-bold", tapi
  CSS Space `.side-brand span` = 15px **bold (700)** — jadi
  dipakai `f15b` yang sudah ada (15px bold), tidak ada format
  baru. Lazy-load `logo_bmp` ikut pindah ke `draw_sidebar`
  (pemakaian lain — foto akun Settings — memuat sendiri).
- **B. Toggle — PINDAH ke ujung kiri titlebar.**
  `sidebar_toggle_rect` sekarang TETAP `(8, 6, 36, 34)` di semua
  keadaan rail dan semua lebar window (argumen `rail_w`/`w`
  dipertahankan supaya pemanggil tidak berubah tanda tangan,
  nilainya tidak dipakai lagi). Ikon ganti ke `panel-right-close`
  18px (Lucide asli, helper baru `icon_flip_x` — cermin
  horizontal via matriks scale(−1,1) di sekitar pusat, pola
  `icon_at_rot`). Faint DIHAPUS: helper
  `sidebar_toggle_faint_alpha` + tesnya dibuang; glyph warna DIM
  tampil jelas, hover lingkaran turq 0.10 + ink. Tooltip samakan
  Space: "Tutup sidebar" / "Buka sidebar" (dulu "Ciutkan rail").
  `WM_NCHITTEST` di `mod.rs`: toggle = HTCLIENT di SEMUA keadaan
  rail (dulu ada bug: pas ciut rect toggle jadi drag window,
  padahal toggle digambar selalu sejak batch 14). Zona client
  `(96..184)` di titlebar DIHAPUS — itu bekas teks "Oasis"
  titlebar; area itu sekarang drag window (caption).
- **C. Back/forward — jadi lingkaran tetap.**
  `nav_btn_rects()` sekarang tanpa argumen, TETAP back
  `(40, 6, 68, 34)` dan fwd `(70, 6, 98, 34)`: sesudah toggle
  (gap 4), gap antar tombol 2, cy 20. Lingkaran 28px transparan
  (dulu pill 44x28 gelap), ikon arrow-left/right Lucide asli
  16px (dulu 20px), disabled opacity **0.30** (dulu 0.35),
  hover bg CARD lingkaran + ink (dulu wash turq 0.18 di atas
  pill gelap). Tanpa hit pas disabled. `WM_NCHITTEST` ikut
  rumus baru.
- **D. Baris nav — full-width + pitch 48 + flash.**
  Rect baris `x..x+rw` (dulu inset 8px), pitch 48 (dulu 50),
  ikon 20px pusat `x+22` (dulu `x+36`), label `x+48` (dulu
  `x+60`). Aktif: SEMUA ikon nav scale 1.12 + teks turq tanpa
  blok (dulu cuma Library). Tambah flash Space: helper baru
  `nav_flash_bg_alpha` (bg turq 0.30 → 0, 800 ms) +
  `nav_flash_label` (label −7px → 0, opacity 0.3 → 1, 500 ms,
  ease-out), dipicu `icon_nav_anim` yang sudah ada.
- **E. Search box — 40px full-width.** Margin-top 6, rect
  `x..x+rw` tinggi 40 (dulu inset 8px, 36px), ikon search 20px
  pusat `x+21` (dulu 16px di `x+20`), teks 12px di `x+47`
  (dulu `x+36`). Radius 14 + bg CARD tetap.
- **F. Divider — margin 16/12, inset 12.** Garis 1px DIM 0.30
  tetap, di `x+12..x+rw−12` (dulu `x+16`).
- **G. Header "Your Library" — x=12, tinggi 22** (dulu x+16,
  24). Font 12 dim tetap.
- **H. Baris Library — chip 26px.** Rect baris full-width,
  pitch 48. Chip 26x26 radius 8 (dulu 30x30) di `x+12` (dulu
  `x+21`), ikon chip 15px (dulu 17), label `x+48` (dulu `x+60`).
  Warna ikon chip sudah gelap #1A1206 via `on_fill_c` (turq/
  palm/sand terang → on_fill gelap) — diverifikasi tes unit,
  tidak diubah.
- **I. Baris Playlist — plus berkotak 26x26.** Kotak `.lib-plus`
  transparan 26x26 di `x+12` (ciut: tengah rail), plus 20px
  turq di tengah kotak (dulu plus tanpa kotak, pusat `x+36`),
  label "Playlist" `x+48`. Outline aktif ciut ikut ukuran baru.
- **J. Footer — GANTI isi jadi teks kontekstual Space.**
  Helper baru `sidebar_foot_text` (lib.rs, enum
  `SidebarFootCtx`, + tes unit): home/browse/library/history/
  liked/downloads/local/search/detail/settings sesuai peta
  `FOOT` Space, dipetakan dari tab + detail + kotak cari di
  `draw_sidebar`. Angka dari data ASLI: home = total lagu +
  total playlist rekomendasi di `home_sections`, browse =
  `explore_categories.len()`; angka yang 0 tidak ditulis —
  kalau data belum dimuat, teks tampil tanpa angka. Angka Space
  (40/60/38) TIDAK PERNAH disalin. Pengaturan: versi dari
  `CARGO_PKG_VERSION` (0.1.57) + status login asli ("mode tamu"
  / "sudah masuk"). Baris "Antrean N" DIHAPUS. Status live
  (`self.status`) TETAP sebagai baris di atas footer (f11wrap,
  dim 0.9) HANYA saat tidak kosong DAN berbeda dari teks FOOT
  view itu; saat tidak ada status, sidebar sama persis seperti
  Space. **Ini satu-satunya penyimpangan visual yang disengaja.**
  Footer digambar f12wrap (format baru `f12wrap` di `App`,
  12px wrap — Space line-height 1.5), rect teks
  `panel_bottom−80 .. panel_bottom−8`, bottom-anchored; ciut:
  footer + status disembunyikan (ikut Space).
- **K. State ciut.** Brand logo 26px tengah panel (tanpa teks);
  ikon nav 20px tengah; chip 26px tengah; plus 26px tengah;
  search/label/divider/footer sembunyi (sudah). Mode switch
  vertikal TIDAK dibuat (lihat N).
- **L. Ritme vertikal baru + `sidebar_compact` dihitung ulang.**
  Terbuka: brand 12..38 (+14) → nav y=52, 4×48 → search (+6)
  40 → divider (+16/+12) → label 22 → 3×48 → Playlist 48 →
  footer bawah. `sidebar_nav_top` 16 → **52** (lebar dan ciut).
  Ambang compact baru (konstanta `SIDEBAR_FOOTER_RESERVE` 94 =
  14 + 4 baris×18 + 8 — 4 baris menutup teks FOOT terpanjang di
  rail tersempit 144px; `SIDEBAR_STATUS_RESERVE` 52): penuh
  ≥631, sembunyikan search+divider+header 534..630 (pitch
  tetap 48), pitch 46 di bawah 534; ciut penuh ≥448, pitch 46
  di bawahnya. Mekanisme compact dipertahankan (window pendek
  sembunyikan search + header, pitch 46 — Space scroll, desktop
  tidak scroll; perbedaan yang disengaja). Di bawah 520
  (terbuka) kolom tetap sesak — dicatat, bukan dipaksa muat
  (butuh sidebar bisa-scroll, follow-up).
- **M. Recents — TETAP** di tempatnya (antara baris Library dan
  Playlist, header + baris 40px, maks 5). Space tidak punya
  Recents di sidebar; ini fitur desktop — perbedaan yang
  disengaja, tidak dihapus.
- **N. PENGECUALIAN — mode Desktop/HP/Tab TIDAK dimasukkan.**
  Itu cuma alat preview di Space, bukan fitur aplikasi desktop.
- **O. TIDAK diubah:** versi 0.1.57.0, update.json, installer,
  APK, tema, player bar, strip, hero, Now Playing. Scope hanya
  sidebar + titlebar kiri + helper geometri + tesnya.
  Ketidakcocokan di luar scope yang ketemu selama kerja: tidak
  ada.

## Geometri baru vs referensi Space (koordinat offset dari tepi panel; x panel = 8 di draw)

| Elemen | Space (index.html) | Desktop fix15 |
|---|---|---|
| Brand | padding 4 12 14, logo 26, teks 15px/700, gap 10 | Sama (logo y 12..38, teks x=48, f15b) |
| Toggle | 28x28 titlebar kiri, panel-right-close 18px, dim, hover turq .10 + ink | Sama, rect (8,6,36,34) |
| Back/fwd | lingkaran 28 transparan, ikon 16, disabled .30, hover card + ink, gap 2, margin-left 4 | Sama, (40,6,68,34) + (70,6,98,34) |
| Nav | full-width, 44 pitch 48, ikon 20 x=12, label x=48, gap 16, aktif scale 1.12, flash .30→0 0.8 dtk, label slide 0.5 dtk | Sama |
| Search | 40px, full-width, margin 6, padding 0 11, gap 16, ikon 20 x=11, teks x=47 | Sama |
| Divider | margin 16/12, inset 12, 1px dim .30 | Sama |
| Header Your Library | x=12, 22px, 12px dim | Sama |
| Lib | full-width, pitch 48, chip 26 radius 8, ikon 15, ikon gelap #1A1206, chip x=12, label x=48 | Sama |
| Playlist | plus kotak 26 transparan, plus 20 turq, label x=48 | Sama |
| Footer | 12px dim, lh 1.5, padding 14 12 0, bottom-anchored, teks FOOT | Sama (teks FOOT + angka data asli) |

## Bukti verifikasi (VM saja — tidak ada laptop yang disentuh)

- **Build Windows:** `cargo build --release --target
  x86_64-pc-windows-gnullvm --bin Oasis` dengan
  `RUSTFLAGS="-C link-arg=-lunwind -C target-feature=+crt-static"`,
  selesai, **0 error**. Catatan: percobaan pertama gagal di
  linker (`x86_64-w64-mingw32-clang not found`) — linker ada di
  `~/workspace/.tools/llvm-mingw/bin`, harus masuk PATH dulu;
  sesudah itu build jalan. 5 warning — semuanya lama, bukan dari
  edit ini (romanize, parens `actions.rs:1494`, fetched
  `mod.rs:2875`, `SearchPill`/`search_pill_w` mati
  `mod.rs:341`/`mod.rs:63`).
- **Exe hasil build:** `target/x86_64-pc-windows-gnullvm/release/Oasis.exe`,
  **4.438.528 byte**, SHA-256
  `0813afac4876bce1d0004eb0661448cd6b36b119cb587f6abe2e5c1bd9056c34`,
  string versi `0.1.57` + string footer baru ("Tutup sidebar",
  "Buka sidebar", teks FOOT) ada di dalam exe. Exe TIDAK
  di-install ke mana pun (diam di worktree).
- **Tes hijau semua:** lib **185 lulus** (0 gagal, 1 diabaikan),
  helper updater **3 lulus**, core **40 lulus**. Termasuk tes
  baru: `sidebar_nav_top_brand_di_atas_nav`,
  `sidebar_toggle_rect_ujung_kiri_titlebar`,
  `nav_btn_lingkaran_tetap_kiri_titlebar`,
  `sidebar_compact_ambang_dan_pitch`,
  `sidebar_kolom_tidak_tumpang_di_ambang_compact` (simulasi
  kolom penuh di 6 tinggi panel × lebar/ciut),
  `sidebar_foot_teks_konteks_dan_angka_asli` (angka 0 = tanpa
  angka; angka Space tidak pernah muncul),
  `nav_flash_bg_dan_label_space`. Tes lama yang mengunci
  geometri lama diperbarui (nav_top, toggle, nav_btn, compact);
  tes faint toggle + helper-nya DIHAPUS.
- **fmt:** `rustfmt --check` pada 3 file yang diubah — NOL diff
  di sekitar baris baru; sisa diff di repo itu bawaan toolchain
  (sudah ada sebelum batch ini, bukan dari edit saya) dan tidak
  disentuh.
- **Grep bukti:** `sidebar_toggle_faint_alpha` = 0 referensi;
  "Ciutkan rail" = 0; "Antrean N" di sidebar = 0 (angka antrean
  cuma di panel antrean); `panel-collapse` tidak lagi dipakai
  di `draw.rs` (ikon tetap ada di tabel aset, tidak dihapus).

## Catatan jujur (beda tugas vs Space — dipakai nilai Space)

1. **Flip ikon toggle.** Tugas bilang "flip horizontal saat
   ciut". Di Space, flip-nya STATIS: `$("tbToggle").innerHTML =
   icon("panel-right-close","flip")` dipasang sekali dan tidak
   pernah diubah pas collapse (setRail cuma ganti title).
   Jadi ikon toggle Space selalu tercermin di kedua keadaan.
   Implementasi ikut Space apa adanya (selalu flip). Kalau
   koordinator mau flip cuma pas ciut, itu satu baris.
2. **Font brand.** Tugas bilang "format baru 15px semi-bold";
   CSS Space `.side-brand span` = 15px **bold 700**. Dipakai
   `f15b` yang sudah ada — tidak ada format baru.
3. **Teks "Lagu disukai butuh login Google dulu."** dipakai
   verbatim dari Space walau pengguna sudah login (tugas tidak
   minta kondisional di baris ini, cuma di Pengaturan). Kalau
   login, kalimat itu kurang tepat — calon perbaikan kecil.
4. **Footer 4 baris.** Cadangan footer 94px menutup teks FOOT
   terpanjang di rail tersempit (144px). Di rail biasa cuma
   2–3 baris, jadi ada ruang kosong lebih di bawah footer
   teks pendek — itu padding Space juga (14 atas + 8 bawah),
   bukan bug.
5. **Status live vs footer.** Status cuma tampil bila berbeda
   dari teks FOOT. Kalau status KEBETULAN sama persis dengan
   teks FOOT (mis. status "History: lagu yang baru kamu putar
   di sesi ini."), status tidak tampil — tapi isinya sudah sama
   dengan footer, jadi tidak ada info yang hilang.

## Yang masih belum terbukti / butuh cek live dari Mr Wan

1. **Screenshot live aplikasi desktop TIDAK MUNGKIN dibuat di
   VM** (aplikasi Windows; laptop tidak boleh disentuh). Bukti
   "persis" di laporan ini = build + tes hijau + pemeriksaan
   kode lawan angka Space + string di exe. Screenshot live
   per seksi (Space vs hasil port, berdampingan) tetap menunggu
   ACC + akses laptop. **Jangan anggap sudah terbukti live.**
   Status sekarang: **kode + build jadi, BELUM terbukti live.**
2. **Install buat tes live belum bisa sekarang.** Laptop saat
   ini TANPA Oasis (tes install MSI 0.1.57 selesai 04:29 WIB,
   lalu di-uninstall bersih; Mr Wan install sendiri .exe-nya
   dari GitHub). Install build fix15 ini butuh ACC dia per
   pemasangan + jendela idle — dan per catatan tes MSI,
   uninstall selagi Oasis masih jalan di tray meninggalkan
   Oasis.exe + WebView2Loader.dll (uninstaller tidak mematikan
   paksa), jadi sebelum install baru pastikan Oasis tidak jalan.
3. **Yang mesti dilihat langsung pas live:** brand di panel
   (logo 26 + "Oasis" 15px) di rail 176/192 dan 144; toggle di
   ujung kiri + tooltip "Tutup/Buka sidebar"; back/forward
   lingkaran 28 (disabled 0.30); flash nav pas pindah tab
   (bg turq memudar 0.8 dtk + label slide); footer kontekstual
   per tab dengan angka ASLI (Home: N lagu + M playlist dari
   data Home yang ke-load; Browse: N kategori; Settings:
   versi + status login); status live muncul di atas footer
   cuma saat ada status yang beda dari footer; kolom di
   window pendek (compact: search+header hilang, pitch 46);
   rail ciut (logo tengah, tanpa footer).
4. **RAM tidak diukur ulang** — perubahan ini cuma gambar +
   teks (tanpa WebView2, tanpa thread/buffer baru), jadi RAM
   mestinya tetap ~130 MB; tetap butuh ukur di laptop.
5. **Hover umum + skala tekan ikon sidebar** tidak berubah
   (batch 14) — tetap butuh dilihat langsung di laptop.

## Catatan keras (dipatuhi)

- TIDAK ADA install / launch / ubah apa pun di laptop Mr Wan
  (tidak pakai lap.sh / SSH sama sekali). Semua build +
  verifikasi di VM saja.
- TIDAK ADA publish. Branch `fix15-sidebar` TIDAK di-push ke
  GitHub.
- Space `oasis-ui` tidak disentuh. Worktree fix14-merge dan
  repo utama tidak disentuh.
- Updater laptop tidak di-rebuild.

## File yang diserahkan

- Commit di branch `fix15-sidebar` worktree ini (lihat
  `git log`).
- Laporan ini: `docs/batch56-fix15/REPORT-0156-fix15-sidebar.md`.
- Exe hasil build (di worktree saja, tidak di-install):
  `target/x86_64-pc-windows-gnullvm/release/Oasis.exe`
  (4.438.528 byte, SHA-256 0813afac…).
- File diubah (3): `src/lib.rs`, `src/app/mod.rs`,
  `src/app/draw.rs` (+753/−403).
