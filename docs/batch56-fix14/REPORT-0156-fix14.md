# Laporan Port Batch 14 — Desktop (Space Oasis UI → aplikasi Windows)

**Perintah:** Mr Wan, 2026-12-20 02:13 WIB — "belum persis cuy gw lihat sendiri..
mending luh build ulang.."

**Yang dikerjakan:** build ulang port batch 14 desktop dari worktree
`music-player-bywan-fix14-merge`, branch `batch14`, di atas batch 13
(`e64cfc9`). Versi tetap **0.1.57.0** (tidak ada alasan naik).

**Cara kerja:** perubahan lama yang belum di-commit (4 file, 825 tambah /
473 hapus) dibaca baris per baris dan dinilai lawan spec + delta + hasil
inspeksi Space 3292e5ff + video Quick picks Mr Wan. Yang benar
dipertahankan, yang salah dibetulkan, yang kurang dilengkapi (4 perbaikan
baru di bawah). Tidak ada kode yang dipertahankan cuma karena sudah ada.

## Perbaikan baru di build ulang ini (di luar diff lama)

1. **Posisi diam strip = setengah langkah.** Dulu strip diam di scroll 0
   (kartu penuh di tepi kiri). Sekarang diam di `step/2` — kartu parsial
   di KEDUA tepi, ikut Space + video Quick picks. Berlaku semua strip
   (Home, Browse, album artis, artis). Fungsi murni baru
   `oasis::strip_rest_scroll(step, max)` + tes unit.
2. **Toggle "Kurangi animasi" di Pengaturan.** Dulu cuma ikut setelan
   Windows (tidak ada tombolnya). Sekarang ada toggle di Pengaturan >
   APPEARANCE, tersimpan di `settings.json` (`reduce_motion`), mematikan
   semua gerak ikon (hover + klik). Gerbang Windows tetap jalan.
3. **Skala tekan ikon 0.8.** Dulu diff lama jujur menulis belum ada
   sinyal "tombol ditekan". Sekarang ada: mouse ditekan di atas tombol
   ikon = ikon mengecil ke 0.8 sampai dilepas (ikut Space iaHover).
4. **Mini player flyout menempel player bar.** Dulu ada gap 16px di
   bawah panel. Sekarang menempel persis (bottom 84px, ikut Space).

## Space vs hasil port

| # | Item Space | Hasil port | Status |
|---|---|---|---|
| 1 | Tema Glass pilihan ke-4: panel rgba(40,40,45,.93), kartu rgba(54,54,60,.95), blur 8px, border rgba(255,255,255,.08), kilap cuma garis tipis tepi atas kartu, radius 16/20, tanpa highlight ngikut kursor, semburat hangat sangat samar; nama "Glass" di mana-mana | Panel/kartu sudah di-blend ke nilai Space persis (panel 0.153, kartu 0.209); nama "Glass" + deskripsi netral; sebutan lama yang dilarang Mr Wan = nol kemunculan di kode (grep bersih) | COCOK, kecuali blur — lihat bawah |
| 2 | Rail 56px ikon-only saat ketutup, in-flow (konten reflow, tidak menutupi Home). Toggle sidebar SATU tombol 28px lingkaran di titlebar kiri atas, SELALU tampil. Chevron/tab tepi rail HAPUS TOTAL (0 referensi) | Rail ciut 56px; `content_main_x` ciut 72 / sembunyi 16 (tanpa slot tab); toggle selalu tampil (termasuk pas sembunyi, cx 52); fungsi `rail_tab_strip` + gambar strip/chevron dihapus; grep `rail_tab_strip` nol | COCOK |
| 3 | Hero: sisi gelap = warna cover album (CoverColor) di SEMUA slide, fade halus tanpa seam; cover kotak 1:1 setinggi penuh hero; ring/gelombang dekoratif DIHAPUS; "Tidak tertarik" = ikon eye-off saja (40px, tanpa label) | CoverColor per slide + interpolasi warna pas transisi; fade smoothstep alpha persis 0 di tepi kiri cover (tanpa seam); cover 196x196; tidak ada ring di hero; tombol eye-off 40px ikon saja | COCOK |
| 4 | Peel spek Resona: geser + clip tepi SAJA (kartu tidak digepeng/scale/rotasi); cover center-crop (tengah foto tetap di tengah celah); label ke-clip polos tanpa fade, brightness penuh; 1400 ms/kartu; tanpa snap; kartu parsial substansial di kedua tepi; semua strip | Clip lurus `PushAxisAlignedClip` di tepi viewport saja; `peel_rects` center-crop teruji unit; label `DrawText CLIP` ke rect kartu, alpha 1.0; `STRIP_ANIM_MS` = 1400; tanpa snap (target = scroll ± step dijepit); posisi diam baru setengah langkah (perbaikan no. 1) | COCOK (bukti tengah-geser di bawah) |
| 5 | Animasi ikon: 10 hover Lucide + transisi klik batch 11 (klik menang atas hover); ikon lain hover UMUM scale 1.28 + rotate -8° dan scale 0.8 saat ditekan; toggle "Kurangi animasi" mematikan semua | 10 definisi situs + hover umum `is_generic_hover` (kecuali grip-vertical yang tetap diam); skala tekan 0.8 baru (perbaikan no. 3); toggle baru (perbaikan no. 2); tes unit hover umum hijau | COCOK |
| 6 | Player bar responsif: kontrol masuk menu titik tiga bertahap (Layar penuh → Mini player → Lirik → Antrean → Tambah ke playlist → Suka → slider volume). TIDAK PERNAH masuk menu: cover, judul/artis, timeline (mengecil), prev/play/next, tombol mode, ikon volume, titik tiga. Shuffle tidak pernah masuk menu. Isi menu berfungsi semua | `nowbar_row` 2 fase (menu dulu sampai timeline ≥168, baru teks/waktu dikorbankan); tes unit urutan di 1312/900/800/700 hijau; isi menu jalan dari aksi yang sama (Suka, Tambah, Antrean, Lirik, Mini player, Fullscreen, slider Volume klik-atur, Sleep timer) | COCOK |
| 7 | Transport next/back pakai garis (|◀ ▶|) setinggi segitiga. Play segitiga polos, pause dua bar | Bitmap mask `icon-skip-back.alpha` dicek piksel per piksel: batang vertikal kiri + segitiga — garisnya memang ada (Lucide skip-back/forward). Play/pause tidak berubah | COCOK |
| 8 | Popup "Tampilan" + menu sejenis dirapatkan pas isi (maks 280px, padding 4px, tanpa ruang kosong berlebih). Semua menu auto-hide klik luar + Esc | `more_menu_h` padding 8 (dulu 16); menu List/Card 96px padding 4; menu titik-tiga maks 8 baris = 360px, muat di tinggi window minimum (cek hitung di bawah); auto-hide lewat `floating` + `close_floating` (Esc/klik luar/klik kanan/Alt-Tab) | COCOK |
| 9 | Mini player flyout 400×232 di atas player bar (cover, judul/artis, progress bisa di-seek, prev/play/next, tutup klik luar/Esc; TIDAK ADA tombol X) | Flyout 400×232, cover 88×88, judul 16px + artis + album, timeline sendiri + waktu, play 54px lingkaran turq; tutup: tombol expand (maximize), klik luar, Esc; tidak ada tombol X; sekarang menempel player bar (perbaikan no. 4) | COCOK |
| 10 | Drag antrean: grip kiri, baris terangkat outline amber #F5B301, garis putus-putus posisi jatuh, baris lain geser halus, nomor berubah langsung, urutan baru langsung kepakai. Berlaku panel Antrean + detail playlist | Outline + garis putus-putus pakai `DRAG_AMBER` #F5B301 persis (dulu SAND #F2C078); grip `grip-vertical` di baris antrean + detail playlist (`PlDrag`, `drag_geom_pl`, garis drop digambar); baris lain geser via `drag_row_cur` | COCOK |
| 11 | Tulisan "Geser kanan" DIHAPUS di semua tempat. Ikon Library solid saat aktif | Tooltip "Geser kanan" dihapus (sisa 3 kemunculan cuma komentar kode, bukan teks tampil); ikon Library scale 1.12 + turquoise pas aktif | COCOK, kecuali tebal stroke — lihat bawah |
| 12 | Target RAM <80 MB saat main + C3 (COM leak di draw.rs) DICATAT SAJA | Tidak disentuh, sesuai perintah. Dicatat di bawah | DICATAT |

## Bukti tengah-geser (video Quick picks Mr Wan + standar "kepotong tapi tetep rapih")

Video referensi ditonton frame per frame (ffmpeg, 633 frame, 732×226):
judul tebal putih + artis redup di kiri bawah MENEMPEL di atas cover
(bukan di bawah kartu); kartu cuma translateX, ukuran tetap penuh,
tidak digepeng/scale/rotasi/miring; kartu tepi tampil sebagian
terpotong lurus di tepi viewport; judul ikut kegeser dan sempat
tumpang-tindih sebentar pas tengah-geser — itu perilaku singkap yang
benar, bukan bug. Chevron < > lingkaran semi-transparan di tepi strip,
setengah tinggi kartu.

Dua gambar bukti geometri (dirender dari rumus ASLI kode — `peel_rects`,
`strip_rest_scroll`, `strip_anim_pos` — bukan dari video):

- `docs/batch56-fix14/qp_geo_diam.png` — posisi DIAM scroll=92
  (rest=step/2, kartu 172 + gap 12 = step 184): kartu parsial di kedua
  tepi, potongan lurus di garis merah tepi viewport, judul terpotong
  rapi di tepi kartu sendiri (tidak meluber ke kartu tetangga).
- `docs/batch56-fix14/qp_geo_mid.png` — TENGAH-GESER scroll=184
  (t=50% animasi 1400ms dari rest 92 ke 276): kartu cuma translateX,
  ukuran tetap 172, jarak antar kartu tetap 12px, potongan tetap lurus,
  judul tetap kebaca dan teratur (terpotong di tepi kartu, bukan
  numpuk berantakan). Skrip render: `docs/batch56-fix14/qp_geo_proof.py`.

Satu catatan jujur soal judul yang "tumpang-tindih": di video, yang
tumpang-tindih itu judul dengan TEKS DI DALAM COVER-nya sendiri
(mis. "Negoro Angin" di atas tulisan "ANGIN" di cover) dan judul
panjang yang terpotong di tepi kartu. Di desktop, judul di-clip ke
rect kartu (`DrawText CLIP`), jadi judul tidak pernah meluber ke kartu
tetangga — hasilnya sama rapihnya, bahkan sedikit lebih rapih dari
video. Bukan bug, bukan juga penyimpangan yang perlu diperbaiki.

## Bukti verifikasi (VM saja — tidak ada laptop yang disentuh)

- **Build Windows:** `cargo build --release --target
  x86_64-pc-windows-gnullvm --bin Oasis` dengan
  `RUSTFLAGS="-C link-arg=-lunwind -C target-feature=+crt-static"`,
  selesai 2m 39d, **0 error**, 4 warning — semuanya lama
  (romanize, parens, fetched, SearchPill mati; sama kayak batch 51).
- **Exe hasil build:** `target/x86_64-pc-windows-gnullvm/release/Oasis.exe`,
  **4.436.992 byte**, SHA-256
  `e040e39dc905d9e4895f6da9b899bce2a977c5849ab76da39b0fcb71941e2642`,
  string versi `0.1.57` ada di dalam exe. Exe TIDAK di-install ke mana
  pun (diam di worktree).
- **Tes hijau semua:** lib **184 lulus** (0 gagal, 1 diabaikan),
  helper updater **3 lulus**, core **40 lulus**. Termasuk tes baru:
  `strip_rest_setengah_langkah_kedua_tepi_parsial`,
  `rail_open_w_dua_breakpoint_space`,
  `nowbar_row_overflow_urutan_space`,
  `hover_tanpa_definisi_dapat_hover_umum_space`,
  `menu_titik_tiga_dua_baris_tinggi_96`, round-trip settings
  `reduce_motion`.
- **fmt:** `cargo fmt --check` pada 5 file yang diubah — baris baru
  sudah bersih; sisa diff di repo itu bawaan toolchain (sudah ada
  sebelum batch ini, bukan dari edit saya) dan tidak disentuh.
- **Grep bukti:** sebutan lama tema yang dilarang Mr Wan = 0 kemunculan
  di seluruh worktree (kode + aset, grep bersih);
  `rail_tab_strip` = 0 referensi; "Geser kanan" tampil = 0;
  `DRAG_AMBER` = (0.961, 0.702, 0.004) = #F5B301.
- **Hitung muat menu:** menu titik-tiga paling penuh 8 baris =
  8 + 8×44 = 360px; di tinggi window minimum (560, konten 520) menu
  mulai di y=60 — muat, tidak kepotong atas.
- **Mask skip-back dicek piksel per piksel** (Python, baca file
  `assets/icons/icon-skip-back.alpha` 96×96): batang vertikal di
  kolom ~16–23 + segitiga ke kiri — garis |◀ memang ada.

## Yang masih belum persis / belum terbukti (jujur)

1. **Screenshot live aplikasi desktop TIDAK MUNGKIN dibuat di VM**
   (aplikasi Windows; laptop Mr Wan tidak boleh disentuh). Jadi bukti
   "persis" di laporan ini = build + tes hijau + pemeriksaan kode lawan
   angka spec + gambar geometri di atas. Screenshot live per seksi
   (Space vs hasil port, berdampingan) tetap menunggu ACC Mr Wan +
   akses laptop. **Jangan anggap sudah terbukti live.**
2. **Blur Glass 8px belum beneran blur.** Direct2D di sini tidak ada
   pipeline blur latar, jadi warna panel/kartu Glass sudah di-blend di
   atas BG (panel .93, kartu .95) — tampilannya sama dengan Space di
   atas latar gelap, tapi TIDAK tembus pandang beneran. Kalau Mr Wan
   minta blur beneran, itu kerjaan terpisah.
3. **Ikon Library aktif: scale 1.12 + turquoise sudah, tebal stroke
   belum.** Space menebalkan stroke jadi 3.1 ("mode solid"), tapi
   desktop cuma punya satu mask `icon-library.alpha` — tebal stroke
   menempel di aset. Butuh mask baru (regenerasi ikon) kalau mau
   persis. Bukan blocker.
4. **RAM <80 MB saat main belum terukur** — butuh laptop Mr Wan.
5. **C3 (COM leak di draw.rs) dicatat saja**, tidak diperbaiki di
   luar scope port ini, sesuai perintah.
6. **Tes hover ikon live masih utang** (dulu cuma gear yang kelihatan
   gerak; sekarang semua ikon dapat hover umum + skala tekan — tapi
   tetap butuh dilihat langsung di laptop).
7. **Slider volume di dalam menu titik-tiga baru bisa klik-atur**
   (klik di track = atur volume), belum bisa di-drag sambil menu
   terbuka. Klik berfungsi; drag jadi catatan kecil.
8. **Strip artis (lingkaran) masih pakai edge-scale ScrollCraft**
   (diameter mengecil di tepi) — lihat pertanyaan terbuka no. 1.

## Pertanyaan terbuka (jangan ditebak sendiri — tunggu jawaban)

1. **Strip artis lingkaran:** Space belum terverifikasi buat strip
   artis (inspeksi 3292e5ff cuma layar pertama). Desktop sekarang
   mengecilkan diameter avatar di tepi (ScrollCraft, sesuai aturan
   APK v24/v25: peel cuma buat kartu cover kotak). Apakah strip artis
   ikut disamakan jadi geser + clip polos kayak kartu lagu, atau
   tetap seperti sekarang?
2. **Chevron Browse/Album melangkah selebar view** (~4 kartu per klik,
   bukan 1 kartu). Spec bilang 1400 ms/kartu; langkah selebar view
   ini warisan lama (v0.1.50). Apakah disamakan jadi 1 kartu per klik
   kayak strip lagu?
3. **Blur Glass beneran** (butir 2 di atas): apakah perlu dibangun
   pipeline blur latar, atau blend warna sekarang sudah cukup?

## Catatan keras (dipatuhi)

- TIDAK ADA install / launch / ubah apa pun di laptop Mr Wan
  (tidak pakai lap.sh / SSH sama sekali). Semua build + verifikasi di
  VM saja.
- TIDAK ADA publish. Branch `batch14` TIDAK di-push ke GitHub.
- Space `oasis-ui` tidak disentuh. Worktree APK
  (`music-player-bywan-fix14-apk`) dan repo utama tidak disentuh.
- Updater laptop tidak di-rebuild (tetap 34b5b7f3…).

## File yang diserahkan

- Commit di branch `batch14` worktree ini (lihat `git log`).
- Laporan ini: `docs/batch56-fix14/REPORT-0156-fix14.md`.
- Bukti geometri: `docs/batch56-fix14/qp_geo_diam.png`,
  `docs/batch56-fix14/qp_geo_mid.png`,
  `docs/batch56-fix14/qp_geo_proof.py`.
- Exe hasil build (di worktree saja, tidak di-install):
  `target/x86_64-pc-windows-gnullvm/release/Oasis.exe`
  (4.436.992 byte, SHA-256 e040e39d…).
