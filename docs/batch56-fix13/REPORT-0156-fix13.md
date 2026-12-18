# REPORT-0156-fix13 — Batch 13: animasi Lucide ASLI (lucide-animated.com) + fix header Lirik (0.1.57)

**Tanggal:** 2026-12-19 · **Base:** batch12 `8ba0798` · **Branch:** `batch13`
**Worktree merge:** `~/workspace/music-player-bywan-fix13-merge`
**Status:** BUILD + REPORT SAJA — belum install ke laptop, belum rebuild installer,
belum push GitHub, belum publish/update manifest. **Setup 0.1.57 yang sudah
dibangun (2021E7B0…, berisi exe batch 12) SUPERSEDED oleh batch ini** — installer
harus di-rebuild dengan exe batch 13 sesudah Mr Wan ACC behavior changes di §4.

## 0. Ringkasan eksekutif

Batch 13 = dua ACC Mr Wan 2026-12-19 01:14–01:19 WIB: (1) animasi Lucide ASLI dari
situs lucide-animated.com (bukan karangan batch 11), (2) fix header Lirik yang
dobel "Cari lirik". Install 0.1.57 di-SKIP — batch 13 langsung menggantikan,
satu install nanti via Setup 0.1.57 yang di-rebuild.

| Item | Hasil |
|---|---|
| 1a. Investigasi ikon (W1) | 47 ikon Oasis; 25 dengan definisi situs, 21 tanpa definisi |
| 1b. Hover micro-animation (W2) | 10 ikut situs 1:1, 1 sebagian, 6 adaptasi (berlabel), 23 diamkan / batch 11 tetap |
| 2. Header Lirik (W3) | Pill "Cari lirik manual" jadi ikon search 40×40 selalu |

**Exe (saya build + verifikasi sendiri di merge tree):**
`Oasis.exe` **4.420.096 B, SHA-256
`a108eea8777d9a5419104fd0a02a10128f4d8bda9f7e71fe4c5768b14cf15db1`**,
FileVersion/ProductVersion **0.1.57.0** (diparese dari `VS_FIXEDFILEINFO` di PE).
`oasis-updater.exe` **446.976 B, SHA-256
`f87b491b688ee71b499fd32dc9ba2d46c8f31c825f693a951b587e73e1f82a78`**
— rebuild, JANGAN install via swap; helper ikut Setup (lihat §9).
Versi TETAP 0.1.57 (tidak ada bump di batch ini).

**Tes (saya jalankan sendiri di merge tree, `cargo test --offline`):**
**lib 181 lulus + 1 ignored, helper 3, core 40, 0 gagal.**
Baseline batch 12: lib 172/3/40. Rekonsiliasi: lib +9 (W2 +8 tes hover,
W3 +1 tes header) — dicek silang dengan angka worker (W2 lib 180,
W3 lib 173), tidak ada tes hilang di merge.
Build release gnullvm exit 0 (3m 00s), **0 warning baru** — 5 warning
pre-existing batch 12 (`romanize.rs:10`, `mod.rs:2765/63/296`,
`actions.rs:1492`), bukan dari kode batch 13.

**Merge:** W1 `d9460cf` → `ac2b4d9`, W3 `db628c0` → `2a06008`,
W2 `bfed001` → `1e70eed` — ketiganya merge bersih, **nol konflik**.
Diff vs base: 12 file, +2963/−138. `cargo fmt` tidak pernah dijalankan
tanpa `--check` (W2 memperbaiki 8 hunk kode baru manual via `rustfmt --check`
file eksplisit; W3 membiarkan drift pre-existing di luar wilayahnya).

**Yang BELUM terbukti (jujur, berlaku untuk SEMUA item):** tidak satu pun
perilaku baru yang terlihat live — Wine tidak ada di VM, jadi tidak ada
render, tidak ada hover, tidak ada klik yang terbukti di layar. Yang
terbukti di VM: kompilasi Windows + logika murni via unit test + mock
berlabel MOCK (W2, 2 contact sheet, matematika cerminan 1:1 dari
`src/lib.rs`). Rasa/tampilan hanya bisa diputuskan sesudah install
di laptop Mr Wan.

---

## 1. Investigasi ikon lucide-animated (W1)

**Commit:** `d9460cf` (branch `fix13-w1`) · **Report:**
`docs/batch56-fix13/ICON-INVESTIGATION.md` (268 baris)

Situs: https://lucide-animated.com/ — 350+ ikon React + Motion, lisensi MIT
(repo `pqoqubbw/icons`), copy-paste ready. Semua animasi trigger hover
(mouse enter → "animate", leave → "normal"); ukuran default 28.

Metode (bukan tebakan): enumerasi dari `icon_mask()` di `src/app/mod.rs`
(47 entri, cocok 1:1 dengan 47 file `assets/icons/icon-*.alpha`) +
pemakaian di `draw.rs`/`flyout.rs`/`queue.rs`/`lib.rs`. Setiap ikon
di-fetch registry JSON-nya (`/r/{nama-kebab}.json`) lewat browser;
404 dicatat TIDAK ADA, lalu diverifikasi silang lewat indeks resmi
situs (`llms-full.txt`, 469 ikon) dengan `browser.find` per nama —
jadi TIDAK ADA berarti tidak ada di daftar 469, bukan gagal fetch.

| | Jumlah |
|---|---|
| Total ikon Oasis | 47 |
| ADA di situs, slug persis | 22 |
| TIDAK ADA slug persis | 25 |
| — dari 25 itu: ADA nama lain (glyph sama, Lucide rename) | 3 (`house`→`home`, `log-in`→`login`, `log-out`→`logout`) |
| — dari 25 itu: terkait tapi glyph beda | 1 (situs punya `volume`, toggle mute↔gelombang, bukan `volume-2`) |
| Tanpa definisi apa pun di situs | **21** |

Definisi situs yang bisa dipakai langsung / diadaptasi: **25 dari 47**.
Pola situs: durasi favorit 0.5 dtk, spring berulang stiffness 250/damping 25
dan 260/20. Temuan kunci: **TIDAK ADA definisi transisi state di situs**
— play cuma wiggle hover (TIDAK ada morph play→pause); heart cuma scale
pulse (TIDAK ada toggle outline↔fill); shuffle/repeat/repeat-1 tidak ada
sama sekali. Satu-satunya pola state-swap adalah `volume`
(AnimatePresence X↔gelombang) — glyph-nya beda dari Oasis `volume-2`.
`mic-vocal` TIDAK dipakai di Oasis desktop (grep nol). `view-card` dan
`panel-collapse` adalah ikon CUSTOM (bukan Lucide) — memang tidak akan ada
di situs. Definisi animasi disalin verbatim (trigger, keyframe, durasi,
stiffness/damping) ke dokumen W1; kode situs TIDAK dicopy mentah.

**Bukti kode:** dokumen W1 + tabel lengkap per ikon di `§1` dokumen itu.

---

## 2. Hover micro-animation Lucide asli (W2)

**Commit:** `bfed001` (branch `fix13-w2`) · **Report:**
`docs/batch56-fix13/BUILD-W2.md`

Definisi situs diterjemahkan ke transform whole-mask Direct2D
(rotate/translate/scale/opacity) di atas mask raster yang sudah ada.
Trigger = hover: masuk → animasi jalan, keluar → kembali normal.
Dua keluarga, persis pola situs: **keyframe** (jalan sekali, lalu diam)
dan **spring** (menuju target lalu TAHAN selama hover). Semua angka situs
hidup sebagai fungsi MURNI di `src/lib.rs` (bisa dites unit tanpa
window/Direct2D); state hover di `App`; gambar di `draw.rs` — pola yang
sama kayak animasi klik batch 11.

### 2a. Ikut situs 1:1 (10 ikon)

| Ikon | Definisi situs (verbatim W1) |
|---|---|
| play | Wiggle x `[0,-1,2,0]` + rot `[0,-10,0,0]`, 500 ms, times `[0,0.2,0.5,1]` |
| heart | Scale `[1,1.08,1]`, 450 ms, repeat 2 (= 3 putaran, 1350 ms) |
| settings | Rot 180 spring (stiffness 50, damping 10), menetap 921 ms |
| search | x `[0,0,-3,0]`, y `[0,-4,0,0]`, 1000 ms (bounce 0.3 situs TIDAK terwakili) |
| chevron-down/up/left/right | `[0,±2,0]`, 500 ms, times `[0,0.4,1]` |
| plus | Rot 180 spring (100, 15), menetap 614 ms |
| moon | Rot `[0,-10,10,-5,5,0]`, 1200 ms, easeInOut |
| folder-open | Rot `[0,-8,6,-4,0]`, 600 ms, easeInOut |
| compass | Rot 360 spring (120, 15), menetap 614 ms |

### 2b. Ikut sebagian (1) + adaptasi whole-mask (6, berlabel ADAPTASI)

- **check (sebagian):** pop scale 0.5→1 + fade 0→1, 400 ms; bagian draw
  `pathLength` situs tidak bisa di mask.
- **download (adaptasi):** geser y +2 spring (200, 10); baki ikut turun —
  tidak sama persis dengan situs (situs: panah saja turun, baki statis).
- **arrow-left/right (adaptasi):** geser x `[0,±3,0]`, 400 ms; batang
  tidak memendek kayak morph situs.
- **log-in/log-out (adaptasi):** geser x `[0,±3,0]`, 400 ms; pintu ikut
  geser. Definisi + tes ADA, tapi TIDAK ADA permukaan live (tombol
  Login/Logout desktop adalah pill teks) — hover aktif otomatis kalau
  UI nanti menggambar ikon itu.
- **maximize (adaptasi):** scale 1,08 spring (250, 25), tahan 368 ms,
  ganti empat sudut menyebar.

### 2c. Hubungan dengan batch 11 — TIDAK ada transisi state yang diganti

Situs tidak punya definisi transisi state, jadi animasi KLIK batch 11
TETAP semua: morph play↔pause 250 ms, pop heart 300 ms + tukar glyph di
puncak, flip mode/nav 220/250 ms. Aturan gabung: klik MENANG atas hover
(selama morph/pop jalan, hover tidak menumpang — dua transform sekaligus
= goyang dobel); sesudah selesai, hover boleh jalan. Pengecualian:
hover compass MENUMPANG di atas pop nav (skala dikali) karena pop nav
cuma jalan pas tab berganti sementara hover jalan kapan saja — keduanya
tidak pernah bentrok visual (pop = skala, hover compass = rotasi).
Play hover HANYA pas glyph "play" yang tampil; tombol transport diam
pas menampilkan "pause" (stagger dua rect situs tidak portabel).
Shuffle/repeat/repeat-1/volume-x: pertahankan batch 11, tanpa hover
(tidak ada di situs).

### 2d. Diamkan (23 ikon, tanpa definisi / tidak portabel)

pause, x, history, eye-off, house, grip-vertical (sengaja diam — handle
drag; animasi hover berisiko mengganggu affordance drag), skip-back/forward,
library, music, share, trash-2, ellipsis, list-music, list-plus, quote,
picture-in-picture-2, layout-list, panel-right-close, view-card,
panel-collapse (custom), volume-2 (tidak ada desain swap tanpa ACC).
Alasan per ikon di BUILD-W2.md §4d–4e (pause = stagger dua rect;
x/history/eye-off/house = `pathLength`/multi-poros; grip = stagger
per-dot; sisanya = tidak ada di situs, 404 + tidak ada di indeks 469).

**Bukti kode:** `src/lib.rs:1569-1800` (`HoverXform`, `hover_keyframes`,
`hover_spring`, `hover_spring_settle_ms`, `icon_hover_duration_ms`,
`is_spring_hover`, `icon_hover_xform` + 8 tes baru);
`src/app/mod.rs:948` (field `App.icon_hover`, kunci per INSTANS tombol);
`src/app/actions.rs:4241-4295` (`icon_hover_xform_for`,
`icon_hover_animating`, `icon_hover_prune`, wiring `tick()` timer 16 ms
selama hover jalan); `src/app/draw.rs:630-674` (`icon_at_rot`,
`icon_hover_at`) + 49 situs pemanggil.
**Mock (MOCK, bukan render):** `mock-hover-keyframes.png` (8 ikon × 3–4
waktu) + `mock-hover-springs.png` (5 ikon × 3 waktu) — mask alpha asli,
matematika Python cerminan 1:1 dari `src/lib.rs`; nilai label diverifikasi
melawan fungsi itu (mis. settings t=300 → rot 137,1°; t=600 → 187,6°
overshoot; compass t=300 → 363,7°).

**Celah jujur (W2 §7):**
- Keluar hover = **snap**, bukan spring-back (situs menganimasikan balik
  lewat spring yang sama). Dampak kecil — rotate 180°/360° nyaris tak
  kelihatan karena glyph simetris; translate ±2–3px dan scale 1,08 cuma
  lompat 2px kalau mouse pergi TEPAT di tengah animasi (0,4–0,9 dtk).
- Easing keyframe = linear (asumsi; W1 tidak menyebut easing kecuali
  moon/folder-open easeInOut dan check easeInOutCubic).
- Search `bounce: 0.3` tidak terwakili — lompatan search sedikit lebih
  kaku dari situs.
- Heart `repeat: 2` dibaca 3 putaran (1,35 dtk, semantik Motion); kalau
  maksud situs 2 putaran total (0,9 dtk), durasi kepanjangan 450 ms.
- Waktu menetap spring = amplop 1% turunan (`ln(100)/(ζω)`:
  921/614/368 ms) — bukan angka situs. Overshoot ikut (settings lewat
  180° sampai ~187,6° di t=600 ms).
- Check di baris aktif = hilang sesaat lalu tumbuh lagi pas di-hover
  (sesuai definisi situs, tapi bisa terbaca kedip).
- Flyout tray TIDAK ikut (jendela terpisah, `ctrl_btn` sendiri — butuh
  state hover terpisah per jendela).
- Geser px absolut verbatim (2px di ikon 16px relatif lebih besar dari
  2px di ikon 28px situs); opsi skala proporsional `size/28` kalau di
  laptop terasa kebesaran di ikon kecil.

---

## 3. Fix header Lirik (W3)

**Commit:** `db628c0` (branch `fix13-w3`) · **Report:**
`docs/batch56-fix13/BUILD-W3.md`

Masalah (screenshot Mr Wan 2026-12-19 01:17 WIB): dobel "Cari lirik" —
pill "Cari lirik manual" (baris 1, ikon search + teks) di atas input
"Cari di lirik…" (baris 2, ikon search + placeholder), ikon + kata sama,
bertumpuk. Fix: kontrol manual baris 1 sekarang SELALU tombol ikon
search 40×40 — jalur `manual_icon_only` yang dulu cuma dipakai pas panel
sempit diperluas ke semua lebar; pill teks penuh dihapus. Tooltip
"Cari lirik manual" tetap; input "Cari di lirik…" baris 2 tetap jadi
satu-satunya kotak cari penuh. Aksi tombol tetap
`Action::LyricSearchManual` (buka dialog kandidat); geometri baris 2
(`lyrics_search_row`) tidak disentuh.

**Bukti kode:** `src/lib.rs:704-744` — `lyrics_header_layout(w, pill_w)`
(signature lama `(w, title_w, manual_w, pill_w)` dipangkas; selalu
`manual_icon_only: true`, rect ikon 40×40); `src/app/draw.rs:9155-9182`
— cabang `if/else` pill dihapus, `icon_btn` yang sama persis tanpa
syarat (search 20.0, tooltip sama); tes `src/lib.rs:2398-2431`
diperbarui + tes baru `lyrics_header_manual_selalu_ikon_bukan_pill_teks`
(kunci regresi RP-123, panel lebar 420 tetap ikon).
**Sengaja TIDAK diubah:** tombol CTA empty-state "Cari lirik manual"
(`draw.rs:9342`) — permukaan lain, satu-satunya jalan masuk cari manual
saat lirik kosong; judul dialog (`draw.rs:7350`); baris 2 search.
**Celah jujur:** render visual TIDAK terbukti (Wine tidak ada);
panel tersempit + pill bahasa panjang tetap menyempitkan ruang judul
(rumus diwarisi cabang ikon-only lama, pre-existing, di luar scope).

---

## 4. DAFTAR BEHAVIOR CHANGES (butuh ACC sebelum install)

1. **Hover micro-animation di 17 ikon** (10 ikut situs 1:1 + 1 sebagian +
   6 adaptasi): play wiggle, heart pulse 1.08, settings putar 180°,
   search lompat, chevron ±2px, plus putar 180°, moon goyang,
   folder-open miring, compass putar 360°, check pop, download/
   arrow/log-in/log-out/maximize adaptasi. Trigger = hover; animasi
   klik batch 11 TIDAK berubah.
2. **Keluar hover = snap** (kembali normal seketika), bukan spring-back
   kayak situs.
3. **Heart hover = 3 putaran (1,35 dtk)** — bacaan `repeat: 2` sebagai
   2 pengulangan sesudah putaran pertama.
4. **Check di baris aktif menghilang sesaat lalu tumbuh lagi** pas
   di-hover (pop situs) — bisa terbaca kedip.
5. **Header Lirik: pill "Cari lirik manual" jadi ikon search 40×40
   selalu**; input "Cari di lirik…" jadi satu-satunya kotak cari penuh.
6. **Ikon di flyout tray tetap statis** (heart/skip di jendela tray
   tidak ikut hover).
7. **Versi tetap 0.1.57** (tidak ada bump di batch ini).

## 5. Yang TIDAK berubah

- Animasi klik batch 11 (morph play↔pause, pop heart, flip mode/nav)
  — semuanya tetap; tidak ada transisi state yang diganti.
- 23 ikon yang didiamkan (daftar §2d) — tanpa hover baru, tanpa
  perubahan visual maupun perilaku.
- Kode header Lirik selain baris 1 (baris 2 search, hitungan, prev/next,
  Ctrl+F, CTA empty-state, judul dialog) — tidak disentuh.
- Urutan Home, mode fullscreen, format settings/riwayat, perilaku
  putar/audio, alur update (runas + relaunch explorer.exe batch 12).
- APK tidak disentuh (masih v0.1.44); `.iss` tidak disentuh; manifest
  `update-desktop.json` tidak disentuh.

## 6. Pertanyaan terbuka (untuk Mr Wan)

1. **Volume mute toggle** — pola swap dua glyph + fade ber-delay dari
   situs `volume` bisa dicontoh POLANYA buat `volume-2` ↔ `volume-x`,
   tapi itu desain baru Oasis, bukan adopsi definisi. Perlu ACC
   terpisah sebelum dibangun.
2. **Snap vs spring-back pas keluar hover** — terima snap, atau bangun
   animasi "leave"?
3. **Check di baris aktif** — pertahankan pop situs, atau diamkan check
   supaya tidak kedip?
4. **Heart repeat** — 3 putaran (1,35 dtk) atau 2 putaran (0,9 dtk)?
5. **Grip-vertical** — tetap diamkan, atau pulse whole-mask 1 dtk?
6. **log-in/log-out** — tombol Login/Logout tetap pill teks, atau
   digambar ikonnya (baru hover-nya kelihatan)?
7. **Find-bar on-demand** — kotak "Cari di lirik…" cuma muncul pas
   Ctrl+F (header default cuma judul + ikon manual + pill bahasa)?
   Kalau ya, itu batch terpisah.
8. **CTA empty-state "Cari lirik manual"** — boleh tetap berlabel teks?
9. **Verifikasi live** — rasa hover (mulus/tidak, timer 16 ms),
   header Lirik sesudah ikonisasi, RAM saat muter <80 MB — semuanya
   butuh laptop Mr Wan.

## 7. Bukti verifikasi koordinator (bukan klaim worker mentah)

- Merge W1/W2/W3 ke `batch13` bersih, nol konflik; HEAD merge `1e70eed`.
- `cargo test --offline` di merge tree: lib 181 + 1 ignored, helper 3,
  core 40, 0 gagal (log `run-fix13-merge-test.log`).
- `cargo build --offline --release --target x86_64-pc-windows-gnullvm
  --bin Oasis --bin oasis-updater` exit 0 (log
  `run-fix13-merge-build.log`, 3m 00s).
- Exe + SHA + version resource 0.1.57.0 diverifikasi dari file hasil
  build (bukan dari laporan worker): `Oasis.exe` 4.420.096 B SHA
  `a108eea8…`, helper 446.976 B SHA `f87b491b…`; `VS_FIXEDFILEINFO`
  diparese dari PE: FileVersion (0,1,57,0), ProductVersion (0,1,57,0).
  Catatan jujur: exe merge 512 B LEBIH KECIL dari build worker W2/W3
  (4.420.608 B) — isi terbukti sama lewat tes (181 = 172+8+1, termasuk
  8 tes hover + 1 tes header baru) + grep (49 situs `icon_hover_at`,
  `manual_icon_only: true`, 0 `pill_btn` "Cari lirik manual");
  selisih hampir pasti variansi link/align PE, bukan kode hilang.
  SHA antar build dari source yang sama juga berubah (PE timestamp —
  sudah dicatat W2).
- Grep bukti di merge tree: `icon_hover_at` 49 situs (`draw.rs`);
  `icon_hover_xform` ada (`lib.rs:1729`); definisi play/heart/settings
  verbatim di kode (wiggle x/rot, scale 1.08, spring 50/10);
  `manual_icon_only: true` (`lib.rs:736`); `pill_btn` +
  "Cari lirik manual" = 0 (sisa 5 kemunculan string itu: judul dialog,
  tooltip, CTA empty-state — bukan pill header).
- Mock W2 dibaca langsung: `mock-hover-keyframes.png` (8 ikon × 3–4
  waktu) + `mock-hover-springs.png` (5 ikon × 3 waktu) — label MOCK
  jelas, label waktu/nilai terbaca, transformasi kelihatan
  (play miring t=100, heart membesar t=225, settings putar t=300/600,
  compass t=300 rot ~364).
- 0 warning baru (5 warning pre-existing, lokasi di luar kode batch 13).
- Dokumen W1 dibaca langsung (§1 + tabel): 47 ikon, definisi verbatim,
  verifikasi silang via indeks 469 ikon situs.
- Laporan worker dibaca langsung: BUILD-W2.md (§1–9) + BUILD-W3.md
  (§0–6) — klaim angka tes/build/grep di dalamnya cocok dengan
  pengecekan saya di merge tree, kecuali nomor baris `lib.rs`
  (W2 menulis `icon_hover_xform` di 1735 — di merge tree 1729,
  geser karena merge W3; fungsinya sama).

## 8. Langkah berikut (bukan bagian batch ini)

1. Mr Wan ACC behavior changes §4 (+ jawab pertanyaan §6 yang mau dijawab
   sekarang; sisanya bisa batch berikut).
2. **Rebuild Setup 0.1.57 dengan exe batch 13** (exe `a108eea8…` +
   helper `f87b491b…` dari tree merge ini) ke Program Files — Setup
   0.1.57 yang sudah ada (2021E7B0…, exe batch 12) SUPERSEDED, jangan
   di-double-klik.
3. Mr Wan double-klik Setup baru → verifikasi jalan dari
   `C:\Program Files\BywanOS\Oasis\` (versi 0.1.57, hover + header
   Lirik baru) → baru bersih-bersih install lama (E: + AppData).
4. Verifikasi live di laptop: rasa hover tiap ikon, header Lirik,
   skenario UAC terima/tolak + cek Oasis tidak jalan sebagai admin
   sesudah update, RAM saat muter <80 MB (target belum terukur).
5. Rilis: publish/update manifest `update-desktop.json` (versionCode 57) —
   sesudah install 0.1.57 terverifikasi live.
