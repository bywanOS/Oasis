# REPORT — Verifikasi Fix Batch Oasis 0.1.56 (revisi Mr Wan 02:47 WIB)

- **Versi:** 0.1.56 (tetap, tidak naik)
- **Repo:** `~/workspace/music-player-bywan` (working tree, tidak ada commit baru)
- **Tanggal verifikasi:** 2026-12-16 ~03:13–04:00 WIB
- **Metode:** VM saja. `cargo test` + exe Windows dijalankan di Wine (Xvfb, window 1312×801, klik XTest beneran). **Tidak ada kode diubah, tidak ada commit, tidak ada install/publish, tidak ada SSH laptop, tidak ada sentuhan cursor.** Satu-satunya sentuhan ke repo: `touch src/lib.rs` (mtime saja, isi tidak berubah) untuk cek warning.
- **Acuan:** `~/workspace/proactivity/oasis-home-fix-0156.md` (§6 revisi 02:47 WIB + aturan 98/2 + bottom bar 02:53/02:56), mock PNG `Oasis-Home_Page_1..3.png`, close-up bottom bar `image-7fd74398.png`, anotasi merah `image-8496b702.png`, `image-7578d68a.png`, `image-00002873.png`, dan `docs/batch56/REPORT-0156.md`.

## Ringkasan verdict

| # | Poin koreksi Mr Wan | Verdict |
|---|---|---|
| 1 | Back/forward = Lucide arrow-left/right (bukan panah tipis) | ✅ COCOK (visual) |
| 2 | NP normal tanpa Queue & tanpa About; expanded queue Option B tetap ada | ✅ COCOK (visual + klik) |
| 3 | Semua ikon Home/player bar/titlebar Lucide | ✅ COCOK, dengan catatan (lihat bawah) |
| 4 | Tab chevron setinggi penuh (kanan = tinggi panel NP, kiri = tinggi rail) | ✅ COCOK (diukur dari piksel) |
| 5 | Gear titlebar = Lucide settings | ✅ COCOK (visual) |
| 6 | Bottom bar satu baris, urutan persis mock; mode-cycle SATU tombol; list-plus = AddCurrent; slot timeline bersih | ⚠️ SEBAGIAN — urutan & mode-cycle & slot ✅, **tapi label `0:00` bertabrakan dengan ikon list-plus (bug visual, lihat §6)** |

**Temuan utama (bug baru di build ini):** di bottom bar, label waktu `0:00` digambar menimpa ikon list-plus — keduanya jadi satu gumpalan huruf/garis yang tidak terbaca saat di-zoom. Bukan klaim dari kode: terbukti dari piksel screenshot Wine + geometri kode (`lib.rs` `nowbar_row_compute` + `draw.rs` ~5197). Detail di §6.

## 0. Artefak & tes

- **Exe:** `target/x86_64-pc-windows-gnullvm/release/Oasis.exe`
  - Ukuran: **4.286.976 byte** — cocok klaim agen kode.
  - SHA-256: **`e8bc1a174176e1148617df2849887dfd475fdb444446241fa01cc91f00cdcdfe`** — cocok persis klaim agen kode (lama `a86018be…`, 4.280.832 byte).
  - Versi Cargo: 0.1.56.
- **`cargo test --lib --tests`** (cargo di `~/.cargo/bin`, perlu `export PATH="$HOME/.cargo/bin:$PATH"`):
  - **lib: 100 passed + 1 ignored, helper: 2 passed, core: 42 passed — 0 failed.** Cocok persis klaim agen kode.
  - Tes unit fix batch ada & lolos: `nowbar_row_satu_baris_urutan_mock`, `nowbar_row_sempit_tidak_pernah_tumpang`, `tab_strip_setinggi_penuh_bukan_pill`, `home_0156_empat_kolom_semua_state`.
  - Warning lib: 2, keduanya pra-ada (romanize.rs unreachable pattern; `lib.rs:31` `let mut tls` tidak perlu `mut`). Warning `unused import Duration` ada di `src/bin/oasis-updater.rs` (bin updater, bukan fix batch).

### Temuan distribusi: exe tidak bisa jalan sendiri

Exe di `target/` **gagal start di Wine (exit 53, status c0000135) karena `WebView2Loader.dll` tidak ada di samping exe** (import langsung). Solusi tanpa menyentuh repo/exe: copy `WebView2Loader.dll` dari `dist-next55/` ke `~/.wine/drive_c/windows/system32/`, baru exe jalan. Paket `dist` memang membundel DLL itu — tapi siapa pun yang menjalankan exe `target/` mentah akan gagal start. Wajib dipastikan paket rilis tetap membundel DLL-nya.

### Metodologi Wine (dicatat supaya tidak diulang dari nol)

- VM awalnya tidak punya wine (binary hilang, hanya prefix `~/.wine` tersisa). Proses "os-intent replay" apt me-reinstall wine/xdotool/imagemagick (±10 menit, apt terkunci) — **jangan dibunuh kalau muncul lagi**.
- `wine64` TIDAK di PATH; pakai `/usr/lib/wine/wine64`. Wrapper `/usr/bin/wine` mengeluh wine32 missing — abaikan, exe 64-bit jalan via wine64 langsung.
- Settings segar tiap run: `rm -rf ~/.wine/drive_c/users/*/AppData/Roaming/Oasis` (default: rail lebar, NP kebuka, detail_view List).
- Window default 1174×754 di (69,23). Klik maximize tidak membesar di Xvfb (tanpa window manager) — pakai `xdotool windowmove 0 0 windowsize 1312 801` sesudah klik Restore, sesuai metodologi batch56.
- Sistem koordinat (window 1312×801 di 0,0): titlebar & nowbar root = koordinat draw; **konten (draw_home/NP/popup/strip) root = draw + (0,40)** (TITLEBAR_H). Klik gagal kalau Y kurang 40.
- Tools buatan sendiri di `/tmp`: `xshot.py` (screenshot XGetImage), `xlist.py`, `xkey` (XTest key, compile manual link `/usr/lib/x86_64-linux-gnu/libXtst.so.6`).

## 1. Back/forward = Lucide arrow-left/right — ✅ COCOK

- Bukti: `wine-fix1-backforward.png` (crop titlebar). Panah **tebal bergaya Lucide** (stroke ~2/24, kepala panah jelas), di dalam pill kapsul 44×28. Bukan panah tipis gambar ulang.
- Kode: `arrow-left`/`arrow-right` 20px, `nav_btn_rects(rail)` x0=8+rail+8 (`draw.rs` ~627-643).
- Di screenshot panah tampak redup (alpha 0.35) karena history kosong — itu perilaku benar (disabled), bukan cacat. Belum teruji klik (tidak ada history di Wine) — klik back/forward masuk daftar verifikasi laptop.

## 2. NP normal tanpa Queue & tanpa About — ✅ COCOK

- Bukti: `wine-fix1-np-noqueue.png` (crop panel NP S1) + `wine-fix1-s1.png`.
- Isi panel NP normal, lengkap: header "Now Playing" + tombol tutup `panel-right-close`; cover placeholder (ikon musik); "Belum ada lagu" / "Pilih dari Home"; aksi hati + plus + share; kartu "Next in queue" + pill "Open queue"; "Antrean habis sesudah lagu ini."; seksi Credits (Judul/Artis/Album/Durasi/Sumber).
- **Tidak ada** daftar Queue, tidak ada About, tidak ada tab Queue/Details. Kode: `draw.rs` ~4399-4588.
- Expanded queue Option B tetap ada — terbukti klik:
  - Klik "Open queue" (1226,436) → mode expand: header "Antrean", label "Queue", pill "‹ Kembali", trash, X; cover/Next/Credits sembunyi. Bukti: `wine-fix1-queue-expand.png`.
  - Klik "Kembali" (1170,110) → NP normal lagi.
- Observasi minor (warisan 0.1.55, bukan regresi fix batch): teks kosong "Antrean kosong. Putar lagu dari Home d..." **kepotong di tepi panel tanpa ellipsis rapi**.

## 3. Semua ikon Lucide — ✅ COCOK, dengan catatan

- 43 file mask di `assets/icons/`; semua nama `icon("...")`/`icon_btn` di `draw.rs`+`mod.rs` ada mask-nya. Contact sheet 21 ikon kunci dirender dari mask dan diperiksa satu-satu.
- Yang terverifikasi visual di screenshot Wine (crop diperbesar): arrow-left/right, settings (gear), heart-outline, list-music, quote, shuffle, repeat, repeat-1 (angka 1 polos tanpa lingkaran), layout-list, view-card, panel-collapse, skip-back/forward, play, chevron-left/right, volume-2, ellipsis, maximize, search, x, plus, music.
- **Custom persis mock (BUKAN Lucide, jangan diklaim Lucide): `view-card`, `panel-collapse`** — geometri chevron-nya Lucide, tapi bentuk kartunya digambar mengikuti mock.
- Sisa gambar tangan: glyph min/max/close titlebar (DrawLine — chrome window standar, wajar); `sidebar_toggle_half_filled` di `lib.rs` sudah tidak dipakai draw code (API mati + tesnya). Edge handle rail sembunyi sudah diganti strip chevron penuh di fix batch ini.
- Ikon Phosphor lama (gear, dots-three, list-bullets, dll) sudah dihapus dari assets; mask yang dimodifikasi di working tree (heart, play, shuffle, dll) sudah gaya Lucide.
- Catatan: `icon_bbox()` mengembalikan `(x, y, w, h)` — bukan `(x0, y0, x1, y1)`. Semua bbox cocok dengan isi mask sebenarnya (sempat dikira mismatch, ternyata salah baca konvensi).

## 4. Tab chevron setinggi penuh — ✅ COCOK (diukur dari piksel)

- Bukti: `wine-fix1-tab-right.png`, `wine-fix1-tab-left.png`, `wine-fix1-s2.png`, `wine-fix1-s3.png`.
- **Strip kanan (S2, NP ketutup):** x 1282..1303 (**22px lebar**), kolom tengah x=1293: y 48..700 = **653px**, vs tinggi panel penuh 48..701 = 654px (selisih 1px AA di tepi bawah). Dekat tepi (x=1285/1300): 51..697 = 647px, konsisten rx=11.
- **Strip kiri (S3, rail ciut):** x 65..86 (22px), y 48..700 = **653px**.
- Warna strip (8,32,42) beda dari panel (4,20,27) & bg (1,9,12). Chevron turquoise: kanan bbox x 1289..1296, y 367..381 (tengah y≈374); kiri x 72..79, y 367..381.
- **Kesimpulan: setinggi penuh, bukan pill 22×88 lama.** Kode: `np_tab_strip(1312,761,84)=(1282,8,1304,661)`, `rail_tab_strip(rcx,top,bottom)` lebar 22, chevron 18px tengah, CARD 0.92 rx 11.
- Uji klik beneran:
  - Hide NP → S2 (konten melebar, strip kanan `<` kelihatan). Klik tab kanan (1293,374) → NP nongol lagi (`wine-fix1-np-reopen.png`). ✅
  - Hide lagi + toggle ciut rail (164,20) → S3 (rail ikon-only 64px, strip kiri `>` + kanan `<` dua-duanya kelihatan). Klik tab kiri (76,374) → rail melebar (`wine-fix1-rail-reopen.png`). ✅
  - Tooltip "Liked songs" nyangkut di `rail-reopen.png` karena pointer parkir di rail — artefak hover, bukan bug.
- Catatan crop: di `wine-fix1-tab-right.png` versi pertama ada segitiga kecil di ujung atas — itu artefak interpolasi LANCZOS dari sudut membulat strip + tepi panel, BUKAN elemen UI (dicek ulang dengan NEAREST: hanya sudut membulat strip).

## 5. Gear titlebar = Lucide settings — ✅ COCOK

- Bukti: `wine-fix1-gear.png` (crop ulang, gear di tengah crop — crop pertama kepotong di tepi, pusat gear x≈1151).
- Gear 8 gigi + lingkaran tengah, gaya Lucide, 20px. Kode: ikon `"settings"` (`draw.rs:673`), `titlebar_account_rects(1312) = (1128, 0, 1174, 40)`.

## 6. Bottom bar — ⚠️ SEBAGIAN (urutan ✅, mode-cycle ✅, slot ✅, tapi ada tabrakan list-plus × 0:00)

### Yang cocok

- **Satu baris, urutan persis mock.** Bukti: `wine-fix1-bottombar.png`. Geometri `nowbar_row(1312)` (`lib.rs` `nowbar_row_compute`): cover 24..84, judul/artis 96..302, hati cx330, list-plus cx374, 0:00, timeline 410..705, durasi, prev 781, play 833, next 885, mode 941, list-music 985, quote 1029, speaker 1073, slider 1090..1186, ellipsis 1224, maximize 1268. Di Wine: "Belum ada lagu / Pilih dari daftar", durasi 0:00, timeline garis + thumb pasir.
- **Mode-cycle SATU tombol, 4 klik terbukti.** Klik (941,751) berulang: Off → Shuffle (ikon shuffle turquoise, status "Shuffle nyala.") → Repeat All (ikon repeat turquoise, "Repeat semua.") → Repeat One (ikon repeat-1, "Repeat lagu ini.") → Off ("Mode putar mati."). Bukti: `wine-fix1-mode-shuffle.png`, `-mode-repeatall.png`, `-mode-repeatone.png`, plus crop `/tmp/mode-*.png` (tidak disimpan di repo). Kode: `PlayMode::icon()` Off→"repeat" DIM, Shuffle→"shuffle", RepeatAll→"repeat", RepeatOne→"repeat-1".
  - Catatan jujur: dalam keadaan Off (tidak ada lagu, mode mati) tombol menampilkan glyph **repeat redup**, sedangkan mock menampilkan shuffle. Itu perbedaan *state*, bukan ikon salah — glyph-nya sendiri Lucide dan benar per state. Di laptop dengan lagu + mode aktif, tampilannya mengikuti mode yang aktif.
- **Slot timeline bersih atas-bawah.** Seek rect (410, cy-20, 705, cy+20) = 40px; di pita vertikal itu tidak ada elemen lain selain garis timeline + thumb. Efek Gelombang/Garis-garis/Gelombang mengalir TIDAK terbukti visual — butuh lagu yang sedang diputar dengan peaks asli (di Wine timeline tampil garis datar karena tidak ada lagu).
- **list-plus = AddCurrent (kode).** `Action::AddCurrent` di nowbar (`draw.rs` ~5184). Mask `list-plus` benar (3 garis + plus, diverifikasi dari file mask).

### ❌ BUG: label `0:00` menimpa ikon list-plus

- **Gejala visual:** di `wine-fix1-bottombar.png` area antara hati dan timeline terlihat seperti gumpalan; di-zoom 3× (`/tmp/bb-000.png`, tidak disimpan di repo — lihat `wine-fix1-bottombar.png` + peta piksel di bawah) ikon list-plus dan teks `0:00` saling tindih — garis-garis ikon bercampur digit "0:00", keduanya tidak terbaca bersih.
- **Bukti piksel (S1, y 740..761, x 360..435):**
  - Garis ikon list-plus benar di tempatnya: atas y745-746 x366-378, tengah y750-751 x366-381, bawah y755-756 x366-377.
  - Tapi di antara garis-garis itu ada stroke vertikal tambahan di x≈366, 370, 374, 379, 385, dan outline digit "0" di x380-384 y746-753 — itu glyph teks `0:00` yang digambar di atas ikon.
  - Label durasi kanan ("0:00" setelah timeline, x≈713-749) bersih, tidak ada masalah.
- **Penyebab (kode):**
  - `lib.rs` `nowbar_row_compute`: `listplus = heart + 44` → cx 374 (lebar w=1312); `seek_left = listplus + 36` → 410.
  - `draw.rs` ~5197: label waktu digambar di rect `(seek_left - 44, cy - 8, seek_left - 8, cy + 8)` = **(366, 743, 402, 759)**.
  - Glyph ikon list-plus menempati ~364..384. Rect label mulai di 366 — **18px di dalam glyph ikon**. Penulis geometri mengasumsikan label duduk di antara ikon dan timeline, tapi lupa setengah lebar glyph ikon (±10px dari pusat 374).
  - Di lebar 1920 masalah yang sama akan terjadi (text_w=220 → listplus cx388, seek_left 424, label 380..416 vs glyph 378..398 — tabrakan ~18px juga).
- **Dampak:** murni visual (klik tidak kena — hit box Seek mulai di seek_left=410, icon_btn list-plus 354..394 tetap utuh). Tapi di bottom bar — permukaan yang paling sering dilihat — ikon "tambah ke playlist" + jam `0:00` jadi tidak terbaca. **Perlu perbaikan sebelum rilis: geser label `0:00` ke kanan (mulai sesudah glyph list-plus) atau geser `seek_left`.**
- **Status asal:** tidak bisa dipastikan dari git apakah ini regresi fix batch atau warisan 0.1.55 (working tree tidak ter-commit, riwayat git berhenti di 0.1.35/0.1.36). Yang pasti: **bug ini ada di build 0.1.56 yang diverifikasi ini.** Agen verifikasi tidak memperbaikinya (sesuai larangan).

### Popup Card/List — ✅ (bagian dari poin 6 & Home)

- Klik tombol view (974,134) → popup kebuka di bawah tombol, rata kanan, dalam window. Bukti: `wine-fix1-popup.png` + crop `/tmp/popup-crop.png`.
- Isi popup: "Card" (ikon view-card) + "List" (ikon layout-list, turquoise, dot pasir — aktif default). Tooltip "Tampilan daftar".
- Klik List → popup nutup, mode tetap List (`wine-fix1-list-mode.png` identik S1 — memang diharapkan, List adalah default).
- Klik Card → mode ganti Card (bukti: ikon trigger jadi view-card di `wine-fix1-popup-esc.png`).
- Esc nutup popup ✅ (`wine-fix1-popup-esc.png`).
- **Catatan penamaan:** `wine-fix1-popup-card.png` identik byte-per-byte dengan `wine-fix1-popup.png` karena screenshot diambil SEBELUM klik Card (popup kebuka kedua kali, dot masih di List) — bukan bug app.

### Yang tidak bisa diuji di Wine

- **List-plus klik (menu/modal pilih playlist atau buat baru):** tidak ada track di Wine — **tidak bisa diuji**. Kode `Action::AddCurrent` ada; perilaku menu-nya masuk daftar verifikasi laptop.
- Hati aktif (liked), durasi asli (4:23 mock), timeline ber-peaks + gaya Gelombang: butuh lagu — tidak terbukti di Wine.

## Keterbatasan Wine (wajib jujur)

- **Home gagal muat** (Schannel/native-TLS tidak ada di Wine) → empty state "Mata airnya lagi kering" + error native-tls di status rail. **Isi Home (hero, kartu Card/List, Quick picks, judul seksi, 4 kolom visual) BELUM TERBUKTI di Wine** — jangan klaim "persis mock" untuk Home sampai verifikasi laptop.
- Tidak ada track → list-plus, hati aktif, timeline ber-peaks, durasi asli tidak terbukti.
- Artefak Wine: kotak putih kecil di pojok kiri atas screenshot (bukan bagian app; tidak ada di screenshot batch56).

## Daftar screenshot (`docs/batch56-fix1/`)

Semua 1312×801, klik XTest beneran. Log klik: `run-fix1.log`.

| File | Isi |
|---|---|
| `wine-fix1-s1.png` | S1: rail lebar + NP kebuka (default) |
| `wine-fix1-s2.png` | S2: NP ketutup, strip kanan `<` |
| `wine-fix1-s3.png` | S3: rail ciut + NP ketutup, dua strip |
| `wine-fix1-popup.png` | Popup Card/List kebuka (dot di List) |
| `wine-fix1-popup-card.png` | Identik byte-per-byte dengan popup.png (lihat catatan di atas) |
| `wine-fix1-popup-esc.png` | Sesudah Esc (popup nutup) + mode Card aktif (ikon trigger view-card) |
| `wine-fix1-list-mode.png` | Mode List aktif |
| `wine-fix1-mode-shuffle.png` | Mode Shuffle (turquoise + status) |
| `wine-fix1-mode-repeatall.png` | Mode Repeat All |
| `wine-fix1-mode-repeatone.png` | Mode Repeat One (repeat-1) |
| `wine-fix1-queue-expand.png` | Expanded queue Option B (header "Antrean", pill "‹ Kembali") |
| `wine-fix1-np-reopen.png` | NP nongol lagi sesudah klik tab kanan |
| `wine-fix1-rail-reopen.png` | Rail melebar sesudah klik tab kiri |
| `wine-fix1-backforward.png` | Crop: back/forward Lucide |
| `wine-fix1-gear.png` | Crop: gear Lucide settings (crop ulang, lebih lebar) |
| `wine-fix1-np-noqueue.png` | Crop: panel NP tanpa Queue/About |
| `wine-fix1-bottombar.png` | Crop: bottom bar satu baris |
| `wine-fix1-tab-right.png` | Crop: strip kanan setinggi penuh |
| `wine-fix1-tab-left.png` | Crop: strip kiri setinggi penuh |

## Yang masih perlu verifikasi laptop (fresh install via Main Chat)

1. **Perbaiki dulu tabrakan list-plus × `0:00`** (§6) — lalu verifikasi ulang bottom bar di laptop (1920×1080, lebar penuh).
2. Isi Home: hero, kartu Card/List, Quick picks, judul seksi, **4 kolom visual** (tes `home_0156_empat_kolom_semua_state` lolos di VM, tapi visual belum terbukti).
3. Lagu asli: klik list-plus → menu/modal pilih playlist atau buat baru (`Action::AddCurrent`); hati aktif; durasi asli (mock 4:23); timeline ber-peaks + gaya Gelombang/Garis-garis mengalir.
4. Klik back/forward dengan history (di Wine history kosong, panah disabled).
5. RAM jujur dari app terinstall (WorkingSet + Private, Task Manager) — belum bisa diukur dari VM.
6. Verdict Mr Wan atas 6 poin ini + tampilan Home persis mock 98/2.
7. Pastikan paket rilis membundel `WebView2Loader.dll` (exe `target/` mentah gagal start tanpanya).

---

## Fix 2 — tabrakan list-plus × `0:00` (2026-12-16 ~03:37–03:47 WIB)

Perbaikan atas bug §6 (label `0:00` menimpa ikon list-plus di bottom bar). Kerja VM saja, versi tetap 0.1.56, tanpa commit/install/publish/SSH laptop/sentuhan cursor.

### Penyebab

- `src/lib.rs` `nowbar_row_compute`: `seek_left = listplus + 36`.
- `src/app/draw.rs` ~5197: label waktu digambar di rect `(seek_left - 44 .. seek_left - 8)` — di window 1312 rect itu (366..402), sementara glyph list-plus 20px di cx 374 menempati ~364..384. Rect label mulai **18px di dalam glyph ikon**. Di lebar 1920 tabrakan yang sama (~18px).

### Perubahan (satu-satunya file kode: `src/lib.rs`)

Hitung dari tepi glyph, pakai token live kelipatan 4 (GAP = 12 di `src/app/mod.rs:46`):

- Tepi kanan glyph list-plus = `listplus_cx + 10` (ikon 20px, setengah 10).
- Label `0:00` mulai sesudah glyph + GAP 12 → `listplus + 22`.
- `seek_left` = label_kiri + 44 (lebar rect label) = **`listplus + 66`** (dulu `+ 36`, geser **+30px**).
- `draw.rs` **tidak diubah**: rect label + timeline sudah diturunkan dari `seek_left`, jadi ikut bergeser otomatis. Ikon, NP, tab chevron, dan perilaku lain tidak disentuh.

Angka lama → baru (window 1312, `text_w` 206):

| | Lama | Baru |
|---|---|---|
| `seek_left` | 410.0 | **440.0** |
| `seek_right` | 705.0 | 705.0 (tetap) |
| Rect label `0:00` | 366..402 | **396..432** |
| Glyph list-plus | ~364..384 | ~364..384 (tetap) |
| Gap label ↔ glyph | −18 (tumpang) | **+12** |
| Timeline | 295px | **265px** (≥ 48, aman) |

Lebar lain (dihitung + dites): 1920 → `seek_left` 454, label 410..446, glyph ~378..398, gap 12, timeline 859px. 1080 → `seek_left` 324 (dulu 294), timeline 189px. Di semua lebar uji 640..1920 timeline tetap ≥ 48px (loop pengorbanan `nowbar_row` tidak berubah; di lebar sempit aksi/waktu tetap dikorbankan berurutan seperti sebelumnya).

### Tes

- `cargo test --lib --tests`: **lib 100 passed + 1 ignored, helper 2 passed, core 42 passed — 0 failed** (sama persis hitungannya dengan verifikasi Fix 1).
- Tes yang diperbarui: `nowbar_row_satu_baris_urutan_mock` (`seek_left` 410 → 440; komentar timeline 295 → 265px), `nowbar_row_sempit_tidak_pernah_tumpang` (1080: 294 → 324; tambah assert eksak 1920: `seek_left` 454, `seek_right` 1313, heart/list-plus 344/388).
- **Assert anti-tabrakan baru** (menangkap persis bug ini, di kedua tes — 1312 eksak + loop semua lebar 640..1920 yang masih menampilkan aksi & waktu): `seek_left - 44.0 >= listplus_cx + 10.0 + 12.0` — tepi kiri rect label harus ≥ tepi kanan glyph + GAP 12. Dengan angka lama (410) assert ini gagal (366 ≥ 396 salah); dengan angka baru lolos (396 ≥ 396).

### Exe baru

- `target/x86_64-pc-windows-gnullvm/release/Oasis.exe` — **4.275.712 byte**, SHA-256 **`e6ec4e263e3c5c5987ddaa663b13f9a91b51e86325fb4d381f0b2ad528e9cb3e`** (lama `e8bc1a174176e1148617df2849887dfd475fdb444446241fa01cc91f00cdcdfe`, 4.286.976 byte). Versi Cargo tetap 0.1.56.
- Build: `cargo build --release --target x86_64-pc-windows-gnullvm` (PATH + `~/workspace/.tools/llvm-mingw/bin`; linker `x86_64-w64-mingw32-clang` tidak ada di PATH default VM — rebuild kedua dengan llvm-mingw 20250114 hasil identik: ukuran sama, tetap import `libunwind.dll`).
- **Temuan distribusi (baru, sekelas temuan WebView2Loader di atas):** exe hasil build ini mengimpor `libunwind.dll` (gnullvm) — tanpa DLL itu exe gagal start di Wine (exit 53, `c0000135`), padahal `WebView2Loader.dll` sudah ada di `system32`. Untuk bukti Wine, `libunwind.dll` dicopy dari `~/workspace/.tools/llvm-mingw/x86_64-w64-mingw32/bin/` ke `~/.wine/drive_c/windows/system32/` (tanpa menyentuh repo). **Paket rilis wajib membundel `libunwind.dll` di samping exe**, sama seperti `WebView2Loader.dll` — exe `target/` mentah tidak bisa jalan sendiri tanpanya. (Exe `dist-next55/` tidak mengimpor `libunwind.dll`; kenapa build ini mengimpornya belum ditelusuri — di luar lingkup Fix 2, tapi wajib dipastikan paket rilis jalan.)

### Bukti Wine (Xvfb, klik/metodologi sama seperti Fix 1)

- **1312×801** (`wine-fix1-bottombar-fixed.png` + crop zoom `wine-fix1-bottombar-fixed-crop.png`): hati, list-plus, `0:00`, thumb + timeline terlihat **terpisah jelas**. Peta piksel (y=750): hati x321–338, garis list-plus x366–381, stroke pertama `0:00` di **x396** (tepi kanan glyph 384 → gap 12), thumb timeline x434–445. Tidak ada lagi stroke teks di dalam glyph ikon.
- **1920×1080** (`wine-fix1-bottombar-fixed-1920.png` + `wine-fix1-bottombar-fixed-1920-crop.png`, Xvfb kedua 2000×1150): sama — hati, list-plus, `0:00` terpisah jelas; stroke pertama `0:00` di x407–410 vs glyph berakhir ~398 (gap ≥ 9, visual ~12; selisih 3px dari angka teori 410 adalah fringe AA/batas window, bukan tabrakan).
- Catatan: strip 1312 memperlihatkan sisa teks error Home di atas bar ("error …", native-tls Wine) — itu keterbatasan Wine yang sudah dicatat di Fix 1, bukan bagian bottom bar.

### Status

Bug tabrakan list-plus × `0:00` **terperbaiki dan terbukti di Wine pada 1312 dan 1920**. Yang tetap perlu verifikasi laptop (fresh install via Main Chat): tampilan bottom bar di 1920×1080 asli + klik list-plus → menu/modal playlist (butuh lagu, tidak bisa di Wine).
