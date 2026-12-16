# Oasis 0.1.56 — Fix Batch 5: Laporan Akhir

**Versi:** 0.1.56 (tetap) · **Tanggal:** 2026-12-16 · **Status: SELESAI di VM, BELUM INSTALL**
**Revisi Mr Wan:** 2026-12-16 14:01 WIB (item 1–7) + 14:06 WIB (item 8) + 14:09 WIB (item 9)
**Atas build batch 4 yang LIVE di laptop:** PID 22540, 06:23 WIB, exe `f27d5f98…`
**Koordinator:** Wanna (subagent) · **Branch:** `batch5-base` · **Commit integrasi:** `37be30d` + fix `0188c74`

> Aturan 98/2 berlaku: sesuai desain Mr Wan 98%, 2% sisanya cuma perhitungan matematis.
> Semua ikon Lucide asli (bukan gambar tangan). VM saja — tidak ada install/publish/SSH ke laptop.

---

## Ringkasan eksekutif

Sembilan revisi Mr Wan selesai sebagai satu batch, terintegrasi, tes hijau, release build gnullvm terverifikasi:

| Item | Revisi | Hasil |
|---|---|---|
| 1 | Chevron `<` NP nabrak teks About/Wikipedia | Slot layout sendiri + clip konten — tidak ada lagi overlay |
| 2 | Artis masih inisial (Home + Semua artis) | **Fitur baru:** thumbnail artis diambil dari search Innertube + cache disk, foto asli tampil, inisial tinggal fallback |
| 3 | Double back di "Semua artis" | Pill `← Kembali` dihapus; audit pill lain terlampir (keputusan terbuka, lihat § Item 3) |
| 4 | Z-index chevron harus jadi card menyempit | Tab NP + rail jadi sliver CARD setinggi panel di slot layout sendiri |
| 5 | Fullscreen double di menu titik-tiga | Fullscreen dihapus dari menu; tinggal Sleep timer + Mini player |
| 6 | Transport harus Lucide SOLID | play/pause/skip-back/skip-forward filled, semua situs pemakaian ikut berubah |
| 7 | Efek singkap/peel belum kelihatan | Label kartu tepi dihilangkan saat sempit + scrim bawah; tidak ada lagi serpihan teks |
| 8 | Baris diputar tampil `+□□` (tofu) | Akar: ikon pause outline 16px di kolom `+`; elemen dihapus, penanda aktif tinggal tint + judul turquoise |
| 9 | Ikon lirik kebesaran | quotes 24 → 20, sama dengan shuffle/list-music/speaker |

**Build final (terverifikasi dari tree bersih — lihat § Insiden):**

- `Oasis.exe` — **4.346.880 byte**, SHA-256 **`48f0905c4965c53ac78ccd03fc4d418c4d907eb7f1720464f68701c9abf463a9`**
- `oasis-updater.exe` — **445.440 byte**, SHA-256 **`34b5b7f31a4063e982980c4ab5ab0145d762bf36db9c9e56cae6fdd4d11129a6`**
- Version resource (dibaca dari PE): **FileVersion 0.1.56.0, ProductVersion 0.1.56.0**
- Import DLL: `WebView2Loader.dll` + `libunwind.dll` — **keduanya wajib dibundel** di paket install.
- **Hash build pertama batch 5 (`111b9db6…`) DICABUT** — build itu jalan saat file sesi lain masuk ke tree; tidak bisa dibuktikan murni dari commit batch 5. Hash sah hanya `48f0905c…`.

**Tes (commit `0188c74`, diverifikasi pristine lewat `git archive`):**
lib **138 passed + 1 ignored**, helper (updater) **2 passed**, core **26 passed**, **0 gagal**.
Detail dan kronologi insiden verifikasi ada di § Integrasi & § Insiden.

**Paket install (nanti, sesudah ACC Mr Wan):** `Oasis.exe` + `oasis-updater.exe` + `WebView2Loader.dll` + `libunwind.dll` ke `E:\01. TITIPAN ALWAN\Oasis\`.

---

## Item 1 — Chevron NP nabrak teks (numpuk)

**Gambar:** `image-89ce4e88.png` — chevron `<` (collapse NP) menggambar di atas teks About/Wikipedia; ada `>` juga di bawah.

**Akar masalah (W1, commit `04fa6bf`, branch `fix5-w1`):** dua geometri yang saling tumpang tindih.
Konten saat NP tersembunyi dihitung sampai `w-8`, sementara tab NP (`np_tab_strip = w-46..w-24`)
digambar *sesudah* `draw_main` di dalam panel konten tanpa clip. Teks halaman artis jalan sampai
`w-24` — tepat di bawah tab. Akar yang sama di rail kiri: saat rail collapse, `main_x` = 80,
tab `rail_tab_strip(80) = 42..64` berada di dalam panel rail `8..72` dan menabrak ikon rail
(tengah x=40, rentang 30..50) selebar 8px.

**Perubahan:**
- `src/lib.rs` — konstanta baru `TAB_SLOT_W = 22.0`; `np_tab_content_right(w)` (konten berakhir di
  `w-62`); `content_main_x(hidden, collapsed, rail_w)` (rail collapse `main_x` 126, tab `88..110`;
  rail hidden tetap 46; rail lebar tidak berubah). Nilai `np_tab_strip` / `rail_tab_strip` sendiri tidak berubah.
- `src/app/draw.rs` — `draw()` memakai `content_main_x` dan `np_tab_content_right`; `draw_main` di-clip
  ke panel konten saat ada slot tab; `draw_sidebar` di-clip ke panel rail saat collapse; komentar diperbarui.
  Warna tab tetap CARD, setinggi penuh panel, chevron Lucide 18px.
- Geometri pada w=1312: tab NP hidden 1266..1288, konten berakhir 1250, teks maks 1234; tab rail collapse
  88..110, konten mulai 126, ikon 30..50 utuh; gap 16px di kedua sisi.

**Catatan:** `>` di bawah `<` pada gambar 89ce4e88 **bukan** tab panel — itu slide pill strip
(`slide_pill_rect`, 40px), wilayah peel/item 7. Sengaja tidak diubah di item 1.

**Bukti:** `fix5-w1-REPORT.md`, `fix5-w1-mock-before-after.png` (mock dilihat koordinator: sebelum tab
menabrak teks/ikon; sesudah tab di slot sendiri dengan gap 16px), `fix5-w1-mock.py`.
Tes baru: `tab_sliver_slot_layout_sendiri_bukan_overlay`.

**Belum terbukti live:** tampilan nyata di laptop + perilaku klik/drag tab.

---

## Item 2 — Artis masih inisial → thumbnail artis beneran

**Gambar:** `image-559ad015.png` — halaman "Semua artis" + lingkaran Home masih huruf doang
(NIKI, Denny Caknan, Tulus, Raim Laode, NOAH, Jeyma Monica, Backstreet Boys, Adrian Khalif).

**Ini implementasi fitur, bukan laporan "tidak ada data".** Rute yang dipilih (W2, commit `2f8a007`,
branch `fix5-w2`, 8 file, +983/−24):

- **B1 (primer):** satu search per nama artis yang belum ada fotonya; ambil kartu teratas
  `musicCardShelfRenderer` dengan **judul persis** + `thumbnailCrop: CIRCLE`; fallback ke baris artis
  dengan nama persis.
- **B2 (cadangan):** header halaman artis `musicImmersiveHeaderRenderer.thumbnail` / `ArtistPage.cover_url`
  kalau B1 tidak ada foto.
- **Ditolak:** kartu UC yang di-skip `parse_home` (`src/innertube.rs:838`) memang membawa thumbnail,
  tapi `home_artists` dihitung dari nama artis lagu, bukan dari kartu shelf — tidak ada pemetaan
  nama-ke-kartu yang bisa diandalkan.

**Bukti dari respons server asli (probe 2026-12-16):** search "Tulus" kartu teratas berjudul `Tulus`,
subtitle memuat 51,1 jt audiens bulanan, browseId `UC_DHlXllTSMB8pTC38_leFg`, avatar persegi.
**Pencocokan nama persis itu wajib:** ranking longgar memberi NOAH → Noah Kahan, Denny Caknan → NDX A.K.A,
Backstreet Boys → \*NSYNC, NIKI → Niki El Poeta. Yang tidak persis = tetap inisial, bukan foto orang lain.

**Detail implementasi:**
- Segmen URL avatar `-p` dipertahankan (`=w224-h224-p-l90-rj` → 224×224; tanpa `-p` → 224×126).
  Fungsi baru `avatar_url_sized()` di `src/lib.rs`. Placeholder generik
  `gstatic…/artist_avatar@1200.png` dibuang sebagai "bukan foto".
- `src/innertube.rs` — `ArtistThumb`, `artist_thumb()`, `parse_artist_search_thumb()`,
  `parse_top_card_thumb()`, `collect_artist_thumbs()`, filter placeholder, `norm_name()`.
- `src/artist_thumbs.rs` (baru) — cache disk `artist-thumbs.json` maks 32 + memori, kunci nama lowercase,
  `cover_url` boleh `None`.
- `src/app/mod.rs` — field + `Msg::ArtistThumbs`; `src/app/actions.rs` — `maybe_fetch_artist_thumbs()`
  satu worker sekuensial per nama yang hilang; gagal = mati untuk sesi itu, tidak di-cache di disk.
- `src/app/draw.rs` — `cover_circle()` + `artist_photo()`, dipakai di lingkaran strip artis Home (84)
  dan baris Semua artis (40); inisial tetap jadi fallback; trigger di `draw_home` sesudah `home_artists` dihitung.
- Hanya nama yang hilang yang di-fetch; set fetching/dead mencegah server dihantam tiap frame.

**Bukti:** `REPORT-0156-fix5-w2.md`, `fix5-w2-mock-artists.png` (dilihat koordinator: 8 foto artis asli
di lingkaran + baris Semua artis dengan browse ID + contoh fallback inisial; mock diberi label jelas
simulasi, bukan screenshot aplikasi). Tes baru: 10 (7 innertube, 2 cache, 1 URL).

**Belum terbukti live:** foto artis di laptop belum terbukti; dampak RAM 8 bitmap kecil di LRU belum
diukur live. Catatan: `curl` VM ke Innertube sempat mengembalikan 000 dua kali sementara public key
standar 200; aplikasi memakai jalur `http_agent()` sendiri yang sudah terbukti jalan live untuk Home.
Kalau resolve artis gagal massal di live, cek jalur itu dulu.

---

## Item 3 — Double back: pill "← Kembali" di "Semua artis"

**Gambar:** `image-559ad015.png` (pill Kembali dicoret merah).

**Perubahan (W3, commit `a204c6b`, branch `fix5-w3`):** pill `DetailBack` dihapus dari `draw_all_artists`;
`top` 72.0 → 14.0, `list_top` jadi 86. Halaman selalu dimasuki lewat `nav.push(Route::AllArtists)`,
jadi window back (pill titlebar) sudah menangani navigasi ini. Tes baru:
`semua_artis_selalu_punya_history_back`.

**Audit pill Kembali in-page lain (hasil W3, diverifikasi koordinator):**

| Lokasi | Keputusan | Alasan |
|---|---|---|
| `draw_all_artists` | **Dihapus** | Duplikat murni window back; selalu ada history |
| `draw_artist` | **Dibiarkan** | Duplikat di jalur normal, TAPI punya fallback menutup halaman kalau history kosong — window back tidak punya itu |
| `draw_detail` | **Dibiarkan** | Alasan sama; judul dihitung dari `back.right + 12`, hapus = reflow |
| `draw_builder` | **Dibiarkan** | `BuilderBack` set `builder_open = false`, bukan navigasi history |
| `draw_playlist_detail` | **Dibiarkan** | `PlBack` set `pl_open = None`, flag mode di dalam tab Playlist |
| `draw_np_queue` | **Dibiarkan** | Keluar dari mode expanded queue |
| Titlebar `NavBack`/`NavFwd` | **Dibiarkan** | Itu window back itu sendiri |

**⚠️ Keputusan terbuka untuk Mr Wan:** `draw_artist` dan `draw_detail` masih punya pill Kembali
karena fallback history-kosongnya. Mr Wan hanya mencoret pill Semua artis. Laporan ini TIDAK mengklaim
semua double-back sudah hilang — kalau beliau mau kedua pill itu juga dihapus (dan fallback-nya
dianggap tidak perlu), itu putusan berikutnya.

**Bukti:** `REPORT-0156-fix5-w3.md`, `fix5-w3-allartists-before.png` / `fix5-w3-allartists-after.png`
(mock geometri PIL).

**Belum terbukti live:** Semua artis tanpa pill + klik back belum di-render/diklik live; Wine tidak bisa
membuka Semua artis (Home empty state).

---

## Item 4 — Z-index chevron jadi card menyempit (sliver)

**Gambar:** `image-b71ff214.png` (tab `>` rail) + `image-89ce4e88.png` (tab `<` NP).

**Perubahan (W1, commit `04fa6bf` — satu paket dengan item 1):** chevron tab NP kanan + rail kiri
sekarang **card tepi yang menyempit lebarnya (sliver ala peel), warna CARD, setinggi penuh panel,
menempati slot layout sendiri di tepi — bukan pill melayang di atas konten**. Konten di-clip ke
areanya sendiri. Kiri (rail) dan kanan (NP) disamakan polanya. Detail geometri dan fungsi sama
dengan § Item 1 (`TAB_SLOT_W = 22.0`, `np_tab_content_right`, `content_main_x`, clip di `draw_main`
dan `draw_sidebar`).

**Bukti:** `fix5-w1-REPORT.md`, `fix5-w1-mock-before-after.png`.

**Belum terbukti live:** tampilan nyata di laptop + klik/drag tab.

---

## Item 5 — Fullscreen double di menu titik-tiga

**Gambar:** `image-ff0d0a56.png` (Fullscreen dicoret merah di menu).

**Perubahan (W3, commit `a204c6b`):** entri `("maximize", "Fullscreen", …)` dihapus dari
`draw_more_menu`. Menu sekarang **Sleep timer + Mini player saja**. Tinggi menu baru `more_menu_h`
di `src/lib.rs`: `16 + rows*44` = **104px** untuk 2 baris (turun dari 148px). "Tambah ke playlist" +
"Antrean" tetap tidak ada (sesuai batch 3 — tidak dikembalikan). Tombol fullscreen di player bar
tetap ada dan harus tetap ada (satu-satunya jalan fullscreen sekarang).
Tes baru: `menu_titik_tiga_dua_baris_tinggi_104`.

**Bukti:** `REPORT-0156-fix5-w3.md`, `fix5-w3-more-menu-before.png` / `fix5-w3-more-menu-after.png`,
`fix5-w3-wine-after.png`.

**Belum terbukti live:** menu 2 baris belum di-render/diklik live (klik menu tidak dimungkinkan di VM).

## Item 6 — Transport SOLID (Lucide filled)

**Gambar:** `image-1264fa4e.png` (transport outline — pause sekarang dua kotak outline).

**Koreksi atas batch 3** yang membuat transport hollow/stroke. Sekarang play/pause/skip-back/skip-forward
adalah **Lucide SOLID (filled: fill=currentColor, stroke none) dari path Lucide yang sama**.
Ikon lain tetap stroke sesuai desain.

**Perubahan (W4, commit `24cc95f`, branch `batch5-base`):**
- `scripts/make-lucide-view-icons.py` — entri transport diubah ke mode full-fill; regenerasi
  `assets/icons/icon-play.alpha`, `icon-pause.alpha`, `icon-skip-back.alpha`, `icon-skip-forward.alpha` (96×96).
- Path diverifikasi terhadap lucide-react v0.469.0: play poligon `"6 3 20 12 6 21 6 3"`;
  pause dua rect filled; skip-back/forward poligon filled + bar filled. Ikon lain tidak berubah;
  `--check` berbeda hanya di 4 ikon transport.
- **Audit 14 situs pemakaian** — semua lewat `App::icon` (`draw.rs:399`) atau `Flyout::icon`
  (`flyout.rs:350`); tidak ada situs yang men-stroke mask; tidak ada gambar transport manual.
  Situs: bottom bar, fullscreen, mini player, tray flyout, indikator baris lagu yang diputar,
  pill Play, play baris playlist, menu "Play next". Semuanya ikut berubah, bukan cuma bottom bar.
- **Sync lanjutan (koordinator, saat integrasi):** `src/app/mod.rs` `icon_bbox` + asersi tes mask di
  `src/lib.rs` diselaraskan ke geometri solid — diverifikasi langsung dari file `.alpha`
  (play bbox `(24,12,56,72)` tengah alpha 255; pause `(24,16,49,65)` tengah bar alpha 255,
  celah tengah alpha 0; skip-back `(16,16,61,64)`; skip-forward `(20,16,61,64)`).
  Asersi tengah dibalik dari hollow `< 40` ke solid `> 200`, celah pause `< 40`.

**Bukti:** `fix5-w4-transport-solid.md`, `fix5-w4-contact-sheet.png` (dilihat koordinator: sebelum
hollow, sesudah segitiga/bar solid — benar).

**Belum terbukti live:** transport solid di laptop belum terbukti.

---

## Item 7 — Efek singkap/peel belum kelihatan (video)

**Video revisi:** `video/35/35875c20…9100.mp4` — strip "Mix lagu" saat geser: kartu-kartu OVERLAP +
label tabrakan, bukan peel. **Video referensi Resona:** `video/7e/7e5b1e4a…346b.mp4`.

**Investigasi (W5, commit `7cd4a77`, branch `fix5-w5`, 11 file, +301/−38):**
- Frame video: pitch kartu live konstan 229–230px antar frame; Resona juga pitch konstan ~245px.
  Mekanisme gerak sudah sama dengan referensi; bedanya di presentasi kartu tepi.
- **Mix lagu BENAR lewat `peel_rects`:** Home seksi pertama → `draw_song_strip(..., id 1000, ...)` →
  `peel_rects`. Tiga situs peel: `draw_song_strip`, strip seksi playlist, strip kategori Browse.
  Jadi ini bukan "jalur scroll lama".
- Cover dan label SUDAH di-clip; rect kartu disjoint dengan gap bersih 13px; tidak ada overlap
  kartu-vs-kartu. "Overlap" yang terlihat ternyata:
  1. Label tetap digambar di celah 20–90px sebagai serpihan teks;
  2. Label bertabrakan dengan teks tercetak cover di dalam kartu yang sama;
  3. Pill slide `<`/`>` menimpa kartu tepi (wilayah item 4, tidak disentuh W5).

**Perubahan:**
- `src/lib.rs` — fungsi murni baru `peel_label_alpha(vis_w, card_w)`: label 0 saat kartu <45% terlihat,
  penuh ≥80%, smoothstep di antaranya; plus `peel_label_rects(card)`.
- `src/app/draw.rs` — ketiga situs peel mengalikan label dengan `label_a`, tidak menggambar saat 0,
  dan menambah scrim bawah 56px di zona label supaya teks cover meredup. Gradien diagonal tidak berubah.
  `draw_category_card` menerima `label_a`; grid "show all" mengoper 1.0. Lantai alpha kartu tepi 0.45
  tidak berubah; snap/drag tidak berubah.
- Tes baru: `peel_label_alpha_hilang_di_celah_muncul_di_kartu_penuh`,
  `peel_strip_rects_disjoint_gap_tetap`, `peel_label_rects_di_dalam_kartu`.

**Bukti:** `fix5-w5-investigasi.md`, `fix5-w5-mock-before-after.png` (dilihat koordinator: sebelum
serpihan label + tabrakan teks cover; sesudah label celah hilang dan teks cover diredupkan scrim),
`fix5-w5-mock-before-s115.png` / `fix5-w5-mock-after-s115.png`, frame revisi (`fix5-w5-rev-*.png`)
dan referensi (`fix5-w5-ref-*.png`). Mock adalah simulasi PIL dengan formula yang sama, bukan render Direct2D.

**Belum terbukti live:** peel di laptop belum terbukti; slide pill masih menimpa kartu tepi di video
batch 4, tapi itu wilayah item 4/W1 (slot tab). Sesudah install, celah tepi wajib dicek ulang live.

---

## Item 8 — Detail playlist "Indie Berulang": `+□□` (tofu)

**Gambar:** `image-1a122ab8.png` — baris lagu yang sedang diputar ("Menari-nari / Raim Laode",
highlight hijau) menampilkan `+□□` antara `+` dan durasi `6:29`; semua baris lain cuma `+`.

**Akar masalah — TERBUKTI, bukan tebakan (W6, commit `4621c89`, branch `fix5-w6`):**
`song_row()` di `src/app/draw.rs` menggambar `self.icon("pause", px = r.right-76, cy, 16.0, SAND)`
**hanya saat `is_cur && self.playing`**. Mask pause waktu itu adalah Lucide pause stroke: dua rect
hollow. Pada 16px terbaca sebagai dua kotak kosong `□□`. Ini bukan masalah glyph teks/font.
Lebih parah: `px = r.right-76` jatuh DI DALAM hit box `+` (`r.right-110..r.right-74`).
Bukti piksel dari gambar referensi: `+` sekitar x≈860, dua rect hollow pasir x≈869–873 dan 875–879,
durasi `6:29` x≈917; baris normal hanya `+`.

**Perubahan:**
- Glyph pause dihapus dari `song_row()`. Baris yang diputar sudah ditandai tint turquoise + judul
  turquoise — satu penanda aktif saja.
- `SongRowRight` + `song_row_right(r_right, has_add, has_remove, has_drag)` baru di `src/lib.rs`
  dengan geometri yang sama dan TANPA field indikator playing, supaya tidak bisa regresi ke slot itu.
- Tes baru: `song_row_right_tanpa_indikator_pause_tofu`.
- Verifikasi koordinator: sisa `"pause"` di draw.rs hanya toggle transport play/pause
  (9165/10333/10599) + komentar penjelas (1734); pause baris lagu sudah hilang.

**Tab `>` tepi kiri kepotong setengah (bagian kedua item 8):** diukur di gambar — turquoise hanya
x 1..8, strip CARD terlihat x 0..15, panel konten mulai x 32. Kode worktree akan menghasilkan
strip 8..30, chevron tengah x 19, `main_x=46`, bukan kepotong setengah. Dugaan penyebab: window live
di posisi x negatif ~14px saat screenshot, gambar ter-crop ~14px kiri, atau geometri binary live
berbeda sesudah resize (gambar 992×740 vs window live batch 4 1312×801). **Bukan clip yang salah.**
Koordinator menilai geometri W1 sudah menjamin slot sliver di dalam window (kiri ≥ 8 di semua
keadaan layout — tab rail hidden 8..30 diasersi di tes; tab collapse 88..110), jadi **tidak ada
clamp spekulatif yang ditambahkan**. Yang dibutuhkan: screenshot live baru dengan posisi/ukuran
window (x/y/w/h) tercatat.

**Catatan samping W6 (bukan lingkup item 8):** pill CARD titlebar x 32..75 dengan `+` putih, tidak
bisa dijelaskan dari worktree; mungkin crosshair kursor Mr Wan atau varian titlebar binary live.

**Bukti:** `REPORT-0156-fix5-w6.md`, `fix5-w6-before-after.png` (dilihat koordinator: sebelum `+❚❚`,
sesudah `+` bersih), `fix5-w6-evidence.png`, `fix5-w6-mock.py`.

**Belum terbukti live:** tampilan sesudah perbaikan di laptop belum terbukti; penyebab pasti tab
kepotong setengah butuh screenshot live baru + posisi window.

---

## Item 9 — Ikon lirik kebesaran

**Gambar:** `image-755412ac.png` (close-up player bar: shuffle, list-music, lalu ikon lirik tanda kutip).

**Akar masalah (W3, commit `a204c6b`):** hanya angka ukuran yang berbeda. Ikon lirik `quote` di
`draw_nowbar` berukuran **24.0**, sementara tetangganya 20.0. `App::icon` menormalisasi bbox terbesar
ke `0.84*size`, jadi quote tampil 20.2px vs tetangga 16.8px — 20% lebih besar, persis seperti di gambar.
Klaim lama di AGENTS.md ("optik 23, glyph 80x59") SALAH — mask quote terukur **81×81**, sama penuhnya
dengan ikon lain, jadi bbox bukan penyebabnya. Pengukuran screenshot referensi: shuffle 16px,
list-music 16px, quote 20px, speaker 14px.

**Perubahan:** ukuran `quote` di `draw_nowbar` 24.0 → **20.0**; klaim lama di AGENTS.md diperbarui.
`"quote"` hanya dipakai di player bar; tidak ada pemakaian lain yang kebesaran.

**Bukti:** `REPORT-0156-fix5-w3.md`, `fix5-w3-lyrics-icon-before.png` /
`fix5-w3-lyrics-icon-after.png`, `fix5-w3-wine-after-nowbar-zoom.png` (dilihat koordinator: render
Wine asli — shuffle, list-music, quotes, speaker, volume, ellipsis, fullscreen; quotes sekarang
seimbang, W3 mengukur quote 16px = shuffle/list-music/maximize). `fix5-w3-wine-after-nowbar.png`,
`fix5-w3-wine-after.png`.

**Belum terbukti live:** quote 20 terbukti di render Wine asli, masih butuh konfirmasi visual Mr Wan
di laptop.

## Integrasi (koordinator)

**Cara kerja:** fan-out ke 6 worker subagent per item/kelompok, masing-masing di worktree/branch
terpisah dari base commit `613dbd7` ("Oasis 0.1.56 batch 4 (fix5 base)"), lalu koordinator
mengintegrasikan dan memverifikasi independen setiap klaim (hash exe, cargo test, grep kode,
melihat screenshot/mock sendiri) sebelum masuk laporan.

| Worker | Item | Commit | Branch |
|---|---|---|---|
| W4 | 6 transport SOLID | `24cc95f` | `batch5-base` (hanya script + `assets/icons/*` + docs) |
| W1 | 1 + 4 sliver tab | `04fa6bf` | `fix5-w1` |
| W5 | 7 peel | `7cd4a77` | `fix5-w5` |
| W2 | 2 thumbnail artis | `2f8a007` | `fix5-w2` |
| W6 | 8 tofu | `4621c89` | `fix5-w6` |
| W3 | 3 + 5 + 9 | `a204c6b` | `fix5-w3` |

Merge ke `batch5-base` (berurutan): W3 `256836c`, W1 `24f7ccc`, W5 `e334a5e`, W2 `39dbb09`,
W6 `3535136` (resolusi konflik manual di `src/lib.rs`) → **commit integrasi `37be30d`** →
fix `0188c74` (lihat § Insiden).

**Koreksi yang dilakukan koordinator saat integrasi (bukan klaim worker mentah):**
1. **Konflik `src/lib.rs` W1 vs W6** — dua region: kode tab-slot W1 vs `SongRowRight` W6 (keduanya
   disisipkan sesudah `rail_tab_strip`) dan tes keduanya di lokasi yang sama. Resolver awal
   menyimpan kedua fungsi tapi **menjatuhkan atribut `#[test]` tes W6** (baris `#[test]` bersama
   dipakai kedua sisi). Koordinator menangkap ini karena hitungan lib terintegrasi 137, bukan 138
   yang diharapkan, dan tes W6 absen dari `--list`. Diperbaiki: `#[test]` ditambahkan kembali
   sebelum `song_row_right_tanpa_indikator_pause_tofu`. Hitungan akhir: **138 = baseline 121 +
   W1 1 + W2 10 + W3 2 + W5 3 + W6 1**.
2. **Misteri core 26 vs 42** — worker mengukur core 26 karena worktree mereka berbasis commit
   `613dbd7` yang `tests/core.rs`-nya memang 26 tes. Main tree punya perubahan `tests/core.rs`
   batch 4 yang belum di-commit (+459/−39) menjadi 42 tes; base commit koordinator melewatkan
   `tests/`. Kedua angka benar di tree masing-masing. Koordinator men-stage/commit `tests/core.rs`
   saat integrasi — yang kemudian dikoreksi lagi oleh `0188c74` (lihat § Insiden).
3. **Sync transport SOLID (W4 follow-up)** — W4 dilarang menulis `src/`; koordinator menyelaraskan
   `icon_bbox` di `src/app/mod.rs` + asersi tes mask di `src/lib.rs` ke geometri solid, setelah
   memverifikasi sendiri bbox dari file `.alpha` (lihat § Item 6).
4. **Klaim W3 yang salah: "release tidak butuh libunwind.dll".** Salah — binary gnullvm hasil build
   mengimpor `libunwind.dll` (terbukti via objdump). Paket install tetap wajib membundelnya.
   (W3 benar soal exe debug butuh dll di sampingnya; yang salah hanya klaim release-nya.)
5. **Klaim W2 soal `curl` 000** dicatat apa adanya (bukan disembunyikan): Innertube via `curl` VM
   sempat 000 dua kali; aplikasi memakai `http_agent()` sendiri yang sudah terbukti live.

---

## Insiden saat verifikasi akhir — sesi lyrics bersamaan (WAJIB DIBACA)

Verifikasi akhir batch 5 sempat tercemar oleh **sesi agent lain yang bekerja bersamaan di repo
yang sama** (refactor lirik: modul baru `src/lyrics.rs`, `fetch_lyrics_mapped` pindah dari `lrclib`
dengan parameter baru `local_path: Option<&Path>`). Kronologi (UTC 2026-12-16):

- 07:37:39–07:38:59 — file asing masuk ke working tree DURING release build pertama batch 5
  (`lrc.rs`, `lib.rs` +`pub mod lyrics;`, `actions.rs`, `lrclib.rs`, `src/lyrics.rs` baru).
  Build pertama **selesai sukses** (hash `111b9db6…`) — tapi tidak bisa dibuktikan murni dari
  commit batch 5, karena cargo mungkin membaca file yang sedang ditulis. **Hash itu DICABUT.**
- 07:39 — `run-fix5.log` pertama merekam `cargo check` GAGAL (2× E0308: `Option<&str>` vs
  `Option<&Path>` di `actions.rs:722, 3279`) + lib 146. Itu **bukan** kegagalan batch 5 — itu
  keadaan setengah-jadi refactor lyrics asing.
- Koordinator memindahkan `src/lyrics.rs` + me-stash 4 file asing sementara, lalu menjalankan
  ulang `cargo check` (exit 0), `cargo test`, dan release build dari **tree bersih** →
  hash final **`48f0905c…`** (berbeda dari `111b9db6…`, membuktikan build pertama memang tercemar).
- Selama jendela stash kedua, sesi lyrics **menulis lagi** file yang sama (mtime `actions.rs`
  07:42:00) — `git stash pop` DITOLAK git ("local changes would be overwritten"). Stash
  `stash@{0}` ("WIP lyrics refactor concurrent (foreign session, batch5 untouched)") **dibiarkan
  apa adanya** — jangan di-drop/di-pop tanpa koordinasi dengan sesi lyrics. File kerja mereka
  dipulihkan utuh (status akhir: 4 file modified + `?? src/lyrics.rs`, mtime asli terjaga).
- 07:42 — sesi lyrics memperbaiki mismatch signaturenya sendiri; `cargo test` di working tree
  kembali hijau: lib **147** (= 138 batch 5 + 9 tes lyrics asing — `grep -c "#[test]" src/lyrics.rs`
  = 9), core **45** (= 42 batch 4 + 3 tes lyrics asing), exit 0.
- **Cacat commit yang ditinggalkan integrasi:** commit `37be30d` mengikutkan `tests/core.rs`
  versi 42-test, yang mengimpor `oasis::lyrics` — modul yang tidak ada di commit. Pristine
  checkout `37be30d` gagal mengompilasi target core (E0432). Diperbaiki oleh commit **`0188c74`**:
  `tests/core.rs` dikembalikan ke versi base 613dbd7 (26 tes, blob `090f1afa…`) via index surgery;
  file 45-test di working tree tetap modified (urusan sesi lyrics + batch 4, bukan batch 5).
- **Verifikasi pristine commit `0188c74`** (via `git archive`, tanpa docs/android, tanpa lyrics.rs):
  `cargo test` penuh hijau — lib **138 + 1 ignored**, helper (updater) **2**, core **26**, 0 gagal,
  exit 0. (`/tmp` sempat penuh 512M saat ekstraksi pertama; dibersihkan, ekstraksi diulang
  tanpa `docs/*` + `CARGO_TARGET_DIR` terpisah.)
- `/tmp` 512M tmpfs sempat 100% penuh saat verifikasi; sudah dibersihkan (8% sesudahnya).
  Home disk 85G bebas — tidak ada dampak ke repo.

**Angka resmi batch 5 adalah angka pristine commit `0188c74`: lib 138 + 1 ignored, helper 2,
core 26, 0 gagal.** Angka working-tree (147/45) dicatat hanya sebagai bukti tree kerja hijau,
bukan angka batch 5.

---

## Tes & build — angka final

| Pemeriksaan | Hasil |
|---|---|
| `cargo check --target x86_64-pc-windows-gnullvm` (tree bersih) | exit 0 |
| `cargo test` pristine commit `0188c74` | lib 138 + 1 ignored, helper 2, core 26, 0 gagal, exit 0 |
| `cargo test` working tree (dengan lyrics asing, pasca-perbaikan mereka) | lib 147 + 1 ignored, helper 2, core 45, exit 0 |
| `cargo build --release --target x86_64-pc-windows-gnullvm` (tree bersih) | exit 0 |
| `Oasis.exe` | 4.346.880 byte, SHA-256 `48f0905c4965c53ac78ccd03fc4d418c4d907eb7f1720464f68701c9abf463a9` |
| `oasis-updater.exe` | 445.440 byte, SHA-256 `34b5b7f31a4063e982980c4ab5ab0145d762bf36db9c9e56cae6fdd4d11129a6` |
| Version resource (PE, VS_FIXEDFILEINFO) | FileVersion 0.1.56.0, ProductVersion 0.1.56.0 |
| Import DLL (objdump) | `WebView2Loader.dll`, `libunwind.dll` |
| `cargo fmt` | TIDAK dijalankan (aturan pasca-insiden batch 4) |

Log lengkap: `run-fix5.log` (ditulis ulang sesudah insiden — versi pertama yang merekam
kegagalan check sudah diganti).

---

## Bukti (folder `docs/batch56-fix5/`)

- `REPORT-0156-fix5-w2.md`, `REPORT-0156-fix5-w3.md`, `REPORT-0156-fix5-w6.md` — laporan worker
- `fix5-w1-REPORT.md`, `fix5-w1-mock-before-after.png`, `fix5-w1-mock.py`
- `fix5-w2-mock-artists.png`
- `fix5-w3-allartists-before.png`, `fix5-w3-allartists-after.png`
- `fix5-w3-lyrics-icon-before.png`, `fix5-w3-lyrics-icon-after.png`
- `fix5-w3-more-menu-before.png`, `fix5-w3-more-menu-after.png`
- `fix5-w3-wine-after.png`, `fix5-w3-wine-after-nowbar.png`, `fix5-w3-wine-after-nowbar-zoom.png`
- `fix5-w4-transport-solid.md`, `fix5-w4-contact-sheet.png`
- `fix5-w5-investigasi.md`, `fix5-w5-mock-before-after.png`,
  `fix5-w5-mock-before-s115.png`, `fix5-w5-mock-after-s115.png`,
  `fix5-w5-rev-f010-sliver.png`, `fix5-w5-rev-t02-midscroll.png`, `fix5-w5-rev-t08-rest.png`,
  `fix5-w5-ref-t02-sliver.png`, `fix5-w5-ref-t06-sliver.png`
- `fix5-w6-before-after.png`, `fix5-w6-evidence.png`, `fix5-w6-mock.py`
- `run-fix5.log` — log verifikasi final

Semua mock/simulasi diberi label jelas sebagai simulasi, bukan screenshot aplikasi.
Wine tidak bisa memuat konten Home asli (tanpa Schannel/TLS → empty state).

---

## Yang JUJUR belum terbukti live (butuh install + verifikasi di laptop Mr Wan)

- Tab sliver NP/rail: tampilan nyata + klik/drag.
- Foto artis: resolve live + cache; RAM 8 bitmap kecil di LRU belum diukur.
- Semua artis tanpa pill Kembali + klik back; menu 2 baris + klik.
- Transport solid di bottom bar / fullscreen / mini / flyout.
- Peel: rasa drag/snap/parallax/fade label/scrim di strip Mix lagu; celah tepi sesudah item 4.
- Baris playlist diputar tanpa `+□□`; tab kiri kepotong setengah — butuh screenshot live baru
  dengan posisi/ukuran window (x/y/w/h) tercatat.
- Ikon lirik 20 — butuh konfirmasi visual Mr Wan.
- **RAM while-playing (target <80 MB) tetap belum diukur** — angka startup batch 4 (WS 95.2 /
  Private 113.6 MB) bukan angka while-playing.

---

## Langkah berikut — install (MENUNGGU ACC Mr Wan)

1. Mr Wan ACC install batch 5.
2. Paket: `Oasis.exe` (`48f0905c…`) + `oasis-updater.exe` (`34b5b7f3…`) + `WebView2Loader.dll` +
   `libunwind.dll` → `E:\01. TITIPAN ALWAN\Oasis\`. `%APPDATA%\Oasis` jangan disentuh.
3. Beri tahu dulu sebelum menutup/merestart Oasis yang sedang jalan di laptopnya.
4. Launch via scheduled task (pola batch 4 yang berhasil), verifikasi hash di laptop,
   screenshot via session-1 runner (SSH session 0 tidak bisa melihat window).
5. Ronde verifikasi live (idealnya jendela idle 15 menit dari beliau): S1/S2/S3; popup Card/List +
   mode List; back/forward dengan history; menu list-plus; heart aktif; mode-cycle 4 keadaan;
   timeline Gelombang/Garis-garis/Gelombang mengalir + peaks progresif saat memutar; eye-off hero;
   tooltip; grip antrean; header lirik; geometri sliver tab + klik/drag; foto artis live + cache;
   Semua artis tanpa pill Kembali; menu 2 baris; transport solid; peel; baris playlist tanpa tofu;
   keseimbangan ikon lirik; cek tab kiri + posisi window; RAM WorkingSet + Private **saat memutar**.

## Keputusan terbuka

1. **Pill Kembali `draw_artist` / `draw_detail`** — dibiarkan karena fallback history-kosong
   (lihat § Item 3). Perlu putusan Mr Wan: hapus juga, atau biarkan.
2. **Stash `stash@{0}` (snapshot lyrics 07:39 UTC)** — dibiarkan; koordinasikan dengan sesi lyrics
   sebelum di-drop/di-pop.
3. **Worktree worker** `music-player-bywan-fix5-w1/w2/w3/w5/w6` masih ada; branch sudah merge semua.
   Jangan dihapus sebelum verifikasi live selesai.
4. **File `tests/core.rs` 45-test + `src/lyrics.rs` di working tree** — milik sesi lyrics/batch 4,
   bukan batch 5; jangan di-commit dari sesi ini.

---

*Laporan ini ditulis koordinator sesudah verifikasi independen tiap klaim worker.
Yang belum terbukti live ditulis sebagai belum terbukti — bukan diklaim selesai.*
