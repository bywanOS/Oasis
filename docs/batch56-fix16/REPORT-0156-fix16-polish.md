# Laporan fix16 — polish 6 isu UI desktop Oasis

- **Branch:** `fix16-polish` (dari HEAD fix15 `2dde1eb`), worktree `~/workspace/music-player-bywan-fix16-polish`
- **Tanggal kerja:** 2026-12-20 (sesi VM, pagi WIB)
- **Perintah:** Mr Wan 2026-12-20 05:17 WIB (sesudah cek live fix15: "udah mantep cuy, persis") + tambahan 05:25 WIB (isu 6, warna hero ikut cover)
- **Status jujur semua item: kode + build jadi, BELUM terbukti live.** Tidak ada screenshot live dari VM. Exe hanya dibangun di worktree, TIDAK di-install, TIDAK di-publish, TIDAK di-push (push fix15 DITAHAN atas perintah Mr Wan 05:28 WIB).
- **Build Windows:** `cargo build --release --target x86_64-pc-windows-gnullvm --bin Oasis` — jadi. Exe **4.481.024 B**, SHA-256 **243adcbfc24b0663a30cf298db2a38940330c69b3d18120935e514dffc142c58** (di `target/x86_64-pc-windows-gnullvm/release/Oasis.exe`, di worktree saja).
- **Tes:** lib **188 lulus, 0 gagal, 1 diabaikan** (dari 185 fix15 → +3 tes baru fix16); core **40 lulus, 0 gagal**. Tes updater (di dalam lib) lulus.
- **Format:** `rustfmt --check` file yang diubah — kode baru fix16 bersih. Sisa 22 diff ada di kode LAMA yang tidak disentuh (mis. `innertube.rs`, `artist_thumbs.rs`, `nav.rs`) — drift versi rustfmt yang sudah ada sebelum fix16. `cargo fmt` TIDAK dijalankan (akan mengaduk seluruh repo).
- **Daftar revisi Mr Wan yang dikerjakan (disebut lagi, sesuai permintaan):** (1) feel Glass belum dapet; (2) ikon play bukan Lucide; (3) ikon sidebar aktif tidak jadi solid; (4) kartu pas singkap harus tetap rounded, jangan rigid; (5) animated icon Lucide di player (shuffle dkk) belum ada; (6) warna hero harus ikut cover (contoh: "Negoro Angin" abu gelap generik, harusnya merah gelap ikut cover).

---

## Item 1 — Feel Glass (samakan dengan Space tema 3)

**Apa yang diubah**

- `src/app/draw.rs` — `draw()` (~baris 1205): kalau tema 3 aktif, latar window digambar ulang: gradasi diagonal 165° `#232326 → #1B1B1E (55%) → #202023` + tiga radial hangat Space (`rgba(214,69,48,.10)` di 18%/-12%, `rgba(232,116,44,.07)` di 84%/-14%, `rgba(214,164,32,.06)` di -12%/46%, radius diskalakan lebar window). Di tema lain latar tetap `BG()` polos.
- `src/app/draw.rs` — helper baru `is_glass()` (:89, tema == 3) dan `glass_edge()` (:101): garis 1px putih + kilap tepi atas. Diterapkan ke: panel sidebar/konten/NP (`draw()` ~1301, ~1328, border .08), player bar (`draw_nowbar` ~10484, border .08 + kilap atas .09), hero (~4991, border .08), kartu strip lagu + playlist (~3041, ~5424, border .10), kartu grid `song_card` (~3041, border .10).
- Warna panel/kartu tema 3 sudah benar dari dulu (panel/kartu di-blend di atas BG) — tidak diubah.

**Yang TIDAK tercapai (jujur)**

- **Blur backdrop beneran TIDAK ada.** Target render desktop `ID2D1HwndRenderTarget` tidak punya efek blur; blur backdrop Win32/DWM butuh refactor besar + API acrylic yang tidak terdokumentasi dan berisiko — tidak dikerjakan. Yang dibuat: warna + gradasi latar + border + kilap (pendekatan maksimal tanpa blur).
- **Bayangan lembut Space (`0 10px 28px rgba(0,0,0,.28)`) TIDAK dibuat.** Bayangan kotak keras tanpa blur justru merusak tampilan, jadi tidak digambar.
- **Blur fullscreen (`fsnp` blur 10px) TIDAK di-port.** Fullscreen tetap warna cover ×0,55 seperti sebelumnya.
- Baris lagu (song row) belum dapat tepi Glass — hanya panel, player bar, hero, dan kartu.
- **Catatan aturan:** v0.1.43 Mr Wan membuang garis tepi panel total. Glass mengembalikan border hairline HANYA di tema 3 (theme-scoped, sesuai perintah fix16). Di tema 1/2 tetap tanpa tepi. Kalau dia tidak suka bordernya kembali, `glass_edge()` tinggal dimatikan satu tempat.

---

## Item 2 — Ikon play bukan Lucide

**Akar masalah (terverifikasi, bukan tebakan):** mask play SUDAH polygon Lucide verbatim (`"6 3 20 12 6 21 6 3"`, byte-identik output generator lucide-react 0.469.0; terukur di crop player bar: play 18×23, aspek 0,78 = Lucide 14:18 persis). Yang beda dari Lucide ASLI adalah SUDUT: Lucide me-render play dengan `fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"` → segitiga bersudut MEMBULAT. Mask desktop lama diisi polos bersudut TAJAM → terbaca segitiga generik. Sejarah: batch 3 bikin transport stroke → DITOLAK Mr Wan; batch 5 ITEM 6 mengembalikan SOLID (verdict terkunci, jangan dicabut).

**Solusi:** transport tetap SOLID, tapi polygon diisi + di-stroke warna yang sama lebar 2 round join ("polygon-stroke") = siluet Lucide terisi penuh bersudut membulat. Batang skip `rect-fill rx=1` (round cap). Pause rect sudah benar verbatim (`x=14/6, y=4, w=4, h=16, rx=1`).

**Apa yang diubah**

- `scripts/make-lucide-view-icons.py` — elemen baru `polygon-stroke` (isi + stroke 2 round join), `disc`, dict `STROKE_W` dan `CUTOUTS`; play/skip-back/skip-forward → polygon-stroke, batang skip rx=1. Mask diregenerasi: hanya `icon-play.alpha`, `icon-skip-back.alpha`, `icon-skip-forward.alpha` yang berubah.
- Audit semua transport vs lucide-react 0.469.0 (`~/workspace/ts-spaces/bywan-design/node_modules/lucide-react/dist/esm/icons/`, hanya dibaca): shuffle, repeat, repeat-1, pause, volume-2, volume-x, heart, settings, house, history, library, compass — path-nya cocok, tidak ada gambar tangan yang tersisa. Tidak ada yang diganti selain play + skip.
- `src/lib.rs` — tes `lucide_mask_transport_stroke_bukan_isi_penuh` diperbarui + asersi sudut membulat (sudut bbox play (20,8) HARUS kosong, tengah penuh; ujung batang skip harus membulat).

**Bukti ukur (bbox alpha>40):** play (20,8,65,81), skip-back (16,12,65,73), skip-forward (16,12,65,73). Piksel terverifikasi: sudut bbox play (20,8)=0 (membulat), tengah 255; batang skip tengah 255, sudut 0.

---

## Item 3 — Ikon sidebar aktif jadi solid

**Apa yang diubah**

- `scripts/make-lucide-view-icons.py` — 4 mask baru: `icon-house-solid.alpha` (siluet rumah terisi + cutout pintu warna panel), `icon-compass-solid.alpha` (cakram terisi + cutout jarum), `icon-history-solid.alpha` + `icon-library-solid.alpha` (path sama, stroke ditebalkan).
- `src/app/mod.rs` — `icon_mask()` + 4 entri solid; `icon_bbox()`: house-solid (12,8,73,77), compass-solid (8,8,81,81), history-solid (6,6,84,84), library-solid (9,9,78,78).
- `src/app/draw.rs` — `draw_sidebar` (~2085): saat item aktif, nama mask diganti ke varian solid, warna tetap turq + scale 1.12 (dari fix15, tidak diubah). Spec hover tetap nama asli (compass aktif tetap bisa putar 360 pas hover, kayak Space).
- `src/lib.rs` — tes baru `fix16_sidebar_solid_mask_terisi_dan_cutout_kosong` (pintu house (48,68)=0, jarum compass tengah=0, cakram penuh).

**PENGECUALIAN (sesuai Space, laporkan eksplisit supaya Mr Wan bisa putuskan):** History + Library IKUTI Space — tetap OUTLINE, bukan solid. History stroke 2.7, Library stroke 3.1. Item Library di chip berwarna: aktif hanya ubah warna ke turq (sudah begitu dari fix15, tidak diubah). Sidebar fix15 yang lain tidak disentuh.

---

## Item 4 — Peel tetap rounded

**Apa yang diubah**

- `src/app/draw.rs` — clip viewport strip diganti dari `PushAxisAlignedClip` (kotak) → `push_rounded_clip(strip_r, RADIUS)` (rounded-rect) di 4 situs: strip lagu Home `draw_song_strip` (~2848), strip artis Home (~3116), strip artis seksi (~3245), strip playlist seksi (~5348). Pop-nya ikut berubah `PopAxisAlignedClip` → `PopLayer` (pola `push_rounded_clip` yang sudah ada; kalau pembuatan geometri gagal, `clipped=false` jadi tidak ada Pop yang nyasar).
- Yang TIDAK diubah: clip vertikal lain (sidebar Recents, `scroll_list`, sidebar ciut + konten) — bukan strip singkap. Mekanisme peel lain tidak disentuh: cover center-crop, judul clip polos tanpa fade, 1400ms/kartu, tanpa snap, posisi diam setengah langkah (batch 14, sudah ada).

**Deviasi dari spek tugas (laporkan eksplisit):** tugas bilang pakai radius 16px (radius kartu Space). Desktop memakai **RADIUS = 14** (skala Mr Wan 20:02 WIB: SM 8 / RADIUS 14 / LG 18). Clip 16px akan men-shave sudut kartu 2px — jadi clip memakai 14 supaya sama persis dengan kartu yang digambar. Parent bisa override ke 16 kalau Mr Wan mau.

---

## Item 5 — Animated Lucide di player (keyframe Space)

**Apa yang diubah**

- `src/lib.rs` — helper murni baru (sesudah `icon_flip` lama, yang dipertahankan buat tes lama): `icon_flip2` (:1753, iaFlip: putar [0,-200,-360], scale [1,1.45,1], ganti ikon di t>=0.5), konstanta `ICON_ANIM_SLIDE_MS=500`, `ICON_ANIM_VOL_MS=550`, `ICON_ANIM_SPIN_MS=650`, `icon_slide` (:1772, geser [0,7,-3,0] + scale [1,1.3,1,1]), `icon_ring` (:1785, scale .35→2, opacity .95→0), `icon_spin` (:1794, putar [0,250,360] + scale [1,1.3,1]), `icon_vol_pop` (:1808, scale [1,1.5,.85,1], rot [0,-10,5,0]).
- `src/app/mod.rs` — field App baru: `icon_slide_anim`, `icon_vol_anim`, `icon_settings_anim` (:988-994) + init `None` (:1974-1976).
- `src/app/actions.rs` — kick helper `icon_anim_slide(right)` (:4201), `icon_anim_vol()` (:4210), `icon_anim_settings()` (:4219), semuanya lewat gerbang `icon_anim_enabled()` (hormat reduce-motion) + `icon_anim_kick()` (timer 16ms). Dispatch: `Action::Prev`/`Next` → slide kiri/kanan, `Action::Mute` → vol pop, `Action::TabSettings` → spin gear. `icon_animating()` + `icon_anim_expire()` mencakup 3 slot baru (durasi 500/550/650ms).
- `src/app/draw.rs` — `icon_btn_mode` (:1043): flip lama (menciut 0,55 tanpa putar) diganti `icon_flip2` + cincin turq .22s. `icon_btn_play` (:899): cincin turq selama morph .25s. `icon_btn_heart` (:967): cincin pasir selama pop .3s. Helper baru `icon_btn_slide` (:1069) dipakai di 3 situs skip: player bar, fullscreen, mini player. Helper baru `icon_btn_vol` (:1103) dipakai di tombol mute player bar + fullscreen. Gear titlebar (~1644): klik = spin `icon_spin` .65s (klik menang atas hover rotate 180°). Helper cincin `icon_ring_at` (:69): lingkaran border 2px membesar + memudar, diameter awal = box tombol − 10 (inset 5px Space).
- Yang sudah ada dari dulu dan TIDAK diubah: play lucPlay hover .5s, morph .25s, heart pop .3s, settings hover rotate 180° spring, hover generik scale 1.28 rot -8° (port existing — Space iaHover one-shot .45s berakhir 1.12, dibiarkan apa adanya).

**Catatan jujur:** gelombang per-anak speaker Space (iaWave) TIDAK portabel ke mask raster — yang di-port adalah pop seluruh ikon speaker. Klik media-key/SMTC ikut beranimasi karena lewat dispatch yang sama.

---

## Item 6 — Warna hero ikut cover (CoverColor Space, verbatim)

**Akar masalah (terverifikasi):** desktop SUDAH punya pengekstrak warna (`Cover::dominant()` = rata-rata berbobot saturasi + jepit value 0.34, disimpan ke `cover_colors` cap 64 FIFO). Tapi hero "Negoro Angin" tampil abu gelap generik `rgb(14,14,17)` = tema 1 + fallback `PANEL()` — bitmap cover tampil tapi `cover_colors` miss (kemungkinan besar ter-evict cap 64 tanpa recompute; thumbs LRU 36 + thumbs_big 15).

**Algoritma yang diimplementasikan (Space coverRGB verbatim, bukan dominant):**

- `src/lib.rs` — `HERO_FALLBACK_RGB = (102,86,85)` (:1827) dan `hero_cover_rgb(r,g,b)` (:1828): luminance Rec.709 `lum = 0.2126R + 0.7152G + 0.0722B`; bila `lum > 92`, kalikan semua kanal `k = 92/lum` (hue dipertahankan); bulatkan `Math.round`. Tanpa ubah saturasi/HSL.
- `src/app/cover.rs` — `Cover::cover_rgb()` (:70): rata-rata aritmetik SELURUH piksel decode (== rata-rata 24×24 box-average Space; cover decode desktop = persegi center-crop, cover YouTube persegi jadi sama dengan Space; cover lokal non-persegi bisa beda tipis — didokumentasikan di komentar). Fallback `(102,86,85)` bila tidak ada piksel. `dominant()` TIDAK diubah (tetap buat header detail lama + fullscreen ×0.55).
- `src/app/actions.rs` — `Msg::Thumb` (~5362): selain `cover_colors`, push `c.cover_rgb()` ke `hero_colors` (cache sendiri, cap 256 FIFO — hero tidak boleh kehilangan warna karena evict FIFO 64). `Action::ClearCache` juga membersihkan `hero_colors`.
- `src/app/draw.rs` — hero Home (~4983): `col_of` baca `hero_colors`, fallback `(102,86,85)/255` (BUKAN `PANEL()` lagi). Overlay diagonal BG 0.72 DIHAPUS (Space tidak punya overlay itu — latar hero = warna cover murni). Fade diganti pita Space `#heroFade` verbatim: selebar 2× cover, berpusat di tepi kiri cover, 9 stop alpha (0, .16, .5, .84, 1, .84, .5, .16, 0), warna = hero_col. Tinta judul/artis dihitung dari hero_col murni (bukan campuran BG 0.72) — hero_col selalu gelap (lum ≤ 92) jadi tinta terang terbaca di semua tema termasuk Pasir terang.
- Garis aksen header detail playlist (~6049) ikut pindah ke `hero_colors` (satu sistem CoverColor). Fullscreen TIDAK diubah (tetap dominant ×0.55 — bukan hero). Judul/artis/tombol Play/Shuffle/dots TIDAK ikut berubah warna. `notifRGB` (saturasi ×1.32) dan `--apk-cc` TIDAK dipakai — jalur berbeda, sesuai perintah.

**Verifikasi angka — cover "Negoro Angin" (Denny Caknan, `mix0.jpg` 480×480, jaket merah):**

| Sumber | RGB |
|---|---|
| coverRGB Space (rata-rata aritmetik 576 piksel, lum 69.4 < 92 → tanpa clamp) | **(75, 67, 71)** |
| Fallback awal Space (abu-cokelat yang dikeluhkan) | (102, 86, 85) |
| `dominant()` lama desktop | (87, 74, 79) |

Jujur: (75,67,71) itu mauve gelap, BUKAN merah terang — rata-rata seluruh cover (banyak latar gelap + kulit) memang menghasilkan itu, bukan merah jaketnya. Tapi itu hasil algoritma Space yang diperintahkan, dan beda jelas dari abu generik (102,86,85) maupun fallback PANEL lama. Tes `fix16_hero_cover_rgb_algoritma_space` di `src/lib.rs` mengunci angka ini (termasuk: putih → (92,92,92); (200,40,40) tetap; kuning (220,200,60) → (104,95,28)).

---

## Insiden saat build (dilaporkan jujur)

Build Windows pertama GAGAL dengan 6 error — semuanya bug saya di ronde ini, diperbaiki sebelum laporan:

1. `src/app/cover.rs` memakai `crate::HERO_FALLBACK_RGB` / `crate::hero_cover_rgb` — helper itu ada di lib crate `oasis`, bukan crate root bin. Diperbaiki ke `oasis::` (sama kayak `draw.rs`).
2. `src/app/draw.rs` sidebar: `match icon` — `icon` bertipe `&&str`, harus `match *icon`.

Sesudah perbaikan, build hijau + tes hijau (angka di atas). Tidak ada warning BARU dari kode fix16 (4 warning bin + 1 lib semuanya lama: `romanize.rs`, parens `mod.rs:2915`, `fetched` `actions.rs:1494`, `search_pill_w` / `SearchPill` tidak terpakai).

---

## File yang berubah (diff vs `2dde1eb`)

| File | Perubahan |
|---|---|
| `src/lib.rs` | Helper animasi fix16 + `hero_cover_rgb` + fallback + 3 tes baru (264 baris stat) |
| `src/app/draw.rs` | Glass, ring, slide/vol, sidebar solid, strip clip, hero, tepi kartu (495 baris stat) |
| `src/app/actions.rs` | `hero_colors`, kick slide/vol/settings, ClearCache (83 baris stat) |
| `src/app/mod.rs` | Field + init baru, 4 mask solid, bbox baru (50 baris stat) |
| `src/app/cover.rs` | `Cover::cover_rgb()` (37 baris stat) |
| `scripts/make-lucide-view-icons.py` | `polygon-stroke`, `disc`, `STROKE_W`, `CUTOUTS`, 4 ikon solid (140 baris stat) |
| `assets/icons/icon-play.alpha`, `icon-skip-back.alpha`, `icon-skip-forward.alpha` | Mask diregenerasi (sudut membulat) |
| `assets/icons/icon-{house,compass,history,library}-solid.alpha` | Mask baru |

Total: 9 file diubah + 4 file baru (mask solid). `git diff --stat`: 934 insertions, 135 deletions.

## Yang masih butuh Mr Wan (BELUM terbukti live)

1. Lihat langsung di laptop: feel Glass (apakah border + kilap + latar hangat cukup, atau blur beneran tetap diminta), play membulat, nav solid, peel rounded, animasi player, hero Negoro Angin berwarna (75,67,71).
2. Putuskan pengecualian History/Library tetap outline (2.7/3.1) — mau ikut solid juga atau tidak.
3. Putuskan deviasi radius clip 14 vs 16.
4. Push fix15 + fix16 ke GitHub masih DITAHAN — butuh perintah dia sesudah fix16 dikonfirmasi.
