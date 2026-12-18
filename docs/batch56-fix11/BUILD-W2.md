# Oasis 0.1.56 fix batch 11 — W2: ANIMATED LUCIDE ICONS

- **Branch:** `fix11-w2` (dari `batch10-merge` 0c63063, batch 10 = 0.1.56)
- **Worktree:** `~/workspace/music-player-bywan-fix11-w2`
- **Tanggal:** 2026-12-18 WIB
- **Perintah Mr Wan (2026-12-18 18:42 WIB):** "jadiin icon-iconnya itu animated lucide dong.."
- **Versi tetap:** 0.1.56 (tidak naik)

> **Status:** build VM selesai, tes lulus, mock frame lulus cek piksel.
> **BELUM TERBUKTI LIVE:** semua animasi di bawah ini belum pernah
> dilihat/diklik di laptop Mr Wan — Wine tidak ada di VM, mock
> hanyalah geometri dari mask asli + rumus yang sama. Rasa gerak
> (apakah morph terbaca, apakah pop tidak lebay) HANYA bisa
> diputuskan Mr Wan sesudah install + coba langsung.

---

## 1. Temuan investigasi

### 1.1 Di mana & bagaimana ikon digambar

- **Mask Lucide asli — `src/app/mod.rs:1158` `icon_mask(name)`.**
  47 mask `assets/icons/icon-*.alpha` (96x96 byte alpha, `include_bytes!`),
  diraster dari lucide-react v0.469.0 oleh
  `scripts/make-lucide-view-icons.py`. Pengecualian (BUKAN Lucide,
  jangan diklaim Lucide): `repeat-1` (Phosphor, angka "1" polos),
  `log-in`/`log-out` (Phosphor), `view-card` + `panel-collapse`
  (CUSTOM persis mock OASIS-REFIX.svg).
- **SOLID (isi penuh) vs stroke:** cuma transport yang SOLID —
  `play`, `pause`, `skip-back`, `skip-forward` (fix batch 5 ITEM 6).
  Sisanya stroke Lucide (stroke 2/24, round cap/join). Morph
  play<->pause berarti morph dua mask SOLID.
- **Gambar — `src/app/draw.rs:472` `icon()` (sekarang `icon_at`).**
  Mask ditint warna -> box-average downscale ke `px = size*3`
  (dijepit 24..96) -> bitmap Direct2D, cache 40 entri
  (key `nama:px:rgba`). Normalisasi optik via `icon_bbox(name)`:
  dimensi bbox terbesar -> `0,84*size`, pusat bbox tepat di
  `(cx,cy)` (audit Mr Wan 21:07 WIB).
- **Tombol — `draw.rs` `icon_btn()`:** hover wash TURQ 0,14 + ikon
  + hit + tooltip. Semua tombol transport/nowbar lewat sini.
- **Situs pemakaian (yang dianimasikan W2):**
  | Ikon | Situs | Ukuran box/ikon |
  |---|---|---|
  | play/pause | nowbar `draw_nowbar` (row.play_cx) | 48/28 |
  | play/pause | fullscreen `draw_fullscreen` (ccx) | 56/32 |
  | play/pause | mini `draw_mini` (ccx) | 42/26 |
  | heart | nowbar (row.heart_cx) + header NP `draw_now_playing` (2 varian lebar/sempit) | 40/21, 36/20 |
  | mode-cycle | nowbar (row.mode_cx) | 36/20 |
  | nav | rail `draw_sidebar` (house/compass/library/history) | ikon 20 |
- **Tidak dianimasikan (sengaja, lihat §5):** tray flyout
  (`src/app/flyout.rs:344` punya `icon()` sendiri + play/pause +
  heart), pill Play hero (`pill_btn`, bukan tombol toggle),
  ikon chip "Your Library", ikon menu konteks, tombol
  shuffle/repeat TERPISAH di fullscreen.

### 1.2 Sistem animasi yang sudah ada (bukan asumsi)

- **Strip slide:** `strip_anim: Option<(StripKind, f32, f32, Instant)>`
  + `strip_anim_start[_dur]` (`src/app/actions.rs`), posisi dari
  `oasis::strip_anim_pos` = **easeInOutCubic** (`src/lib.rs:1219`),
  `STRIP_ANIM_MS = 1400`, `STRIP_WHEEL_ANIM_MS = 700`.
- **Hero carousel:** `hero_prev` + `hero_anim`, slide 300ms.
- **Vinyl fullscreen:** rotasi kontinu 60 deg/dtk pas playing +
  riak resonansi; tick 33ms.
- **Tick/redraw (AGENTS.md repo + `actions.rs::tick`):** timer 16ms
  HANYA selama ada animasi (hero/vinyl/strip — sekarang + ikon),
  selebihnya 250ms; `InvalidateRect` cuma saat
  playing/loading/event SMTC/caret/drag/splash/hero/vinyl/strip
  (+ ikon sekarang). Sesudah klik apa pun, wndproc invalidate
  langsung (`mod.rs` ~2516). Kick animasi dari idle WAJIB
  `SetTimer 16ms + InvalidateRect` langsung (pola
  `strip_anim_start_dur` batch 8 R1) — kalau tidak, frame pertama
  menunggu 0-250ms.
- **TIDAK ADA sistem animasi ikon sebelumnya** — diverifikasi grep
  `anim`/`lerp`/`ease` di `src/`: semua hasil animasi yang ada
  adalah strip/hero/vinyl di atas. Ikon selalu digambar statis.

### 1.3 Reduced motion — ADA, tapi berlubang (temuan)

- **Tidak ada setting "Kurangi animasi" di `src/settings.rs`.**
  Diverifikasi: `Settings` tidak punya field itu, tidak ada UI-nya.
  Sesuai tugas, W2 TIDAK bikin UI settings baru.
- **Yang ada:** `App.reduced_motion: bool` (`src/app/mod.rs:957`,
  init `false`), dibaca dari Windows `SPI_GETCLIENTAREAANIMATION`,
  dipakai vinyl + riak (`actions.rs`, `draw.rs:10104/10136`).
- **Lubangnya:** pembacaan SPI itu dulu cuma di dalam
  `if self.fullscreen` di `tick()` — di window normal
  `reduced_motion` TIDAK PERNAH diperbarui (tetap `false` dari
  init), jadi gerbang animasi ikon tidak akan pernah menutup di
  luar fullscreen. **W2 memperbaikinya:** SPI dibaca setiap tick
  (satu panggilan per 250ms idle, murah).
- **Gerbang tunggal animasi ikon:** `App::icon_anim_enabled()`
  = `!self.reduced_motion` (`src/app/actions.rs`). Semua pemicu
  lewat sini; kalau nanti Mr Wan minta toggle "Kurangi animasi",
  sambungnya DI SINI (satu fungsi), bukan di tiap pemicu.
  Reduced motion = base langsung di-set ke tujuan (state akhir
  tetap benar, tanpa gerak). Item terbuka, lihat §6.

### 1.4 Kenapa morph BUKAN interpolasi path vektor (jujur)

Mask ikon di biner adalah **RASTER 96x96**, bukan path SVG —
interpolasi vertex path Lucide tidak mungkin tanpa membawa data
path ke biner (perubahan besar, di luar scope W2). Morph W2 =
**crossfade + jepit horizontal (squeeze) dari DUA mask Lucide
verbatim**: ikon lama menyempit + memudar, ikon baru melebar +
muncul. Di tengah (t=0,5) keduanya setengah alpha + lebar 0,6 —
terbaca sebagai perubahan bentuk, bukan ganti gambar mendadak.
Tidak ada ikon yang digambar ulang dengan shape — path/mask
Lucide tetap verbatim.

---

## 2. Yang diubah

### 2.1 Helper murni + unit test — `src/lib.rs`

Di samping `strip_anim_pos` (fungsi strip yang sudah terbukti
TIDAK disentuh):

| Fungsi | Arti |
|---|---|
| `icon_anim_t(elapsed, dur) -> f32` | progress 0..1, dijepit (dur 0 = 1,0) |
| `ease_in_out_cubic(t) -> f32` | kurva yang sama dengan strip (50% jarak di ~50% waktu) |
| `icon_morph(t) -> (a_dari, a_ke, sx_dari, sx_ke)` | morph play<->pause: crossfade + squeeze-X (t=0: (1,0,1,0,2); t=0,5: (0,5,0,5,0,6,0,6); t=1: (0,1,0,2,1)); alpha selalu berjumlah 1 (tidak ada kedip gelap) |
| `icon_pop(t, peak) -> (scale, show_to)` | pop 1 -> 1+peak -> 1 (sinus, puncak TEPAT di tengah); `show_to` = sudah lewat tengah — di titik puncak itulah glyph bertukar |
| `icon_flip(t) -> (scale, show_to)` | flip mode: menciut ke 0,55 di tengah lalu membesar; ikon bertukar di tengah (beda arah dari pop yang MEMBESAR) |

Durasi (konstanta): `ICON_ANIM_PLAY_MS = 250`, `ICON_ANIM_HEART_MS = 300`,
`ICON_ANIM_MODE_MS = 220`, `ICON_ANIM_NAV_MS = 250` — semua ≤300ms
(token motion Emil).

**Unit test (5 baru, di `mod contrast_tests`):**
`icon_anim_t_dijepit_0_sampai_1`,
`icon_anim_ease_in_out_cubic_simetris`,
`icon_morph_play_pause_crossfade_squeeze`,
`icon_pop_hati_puncak_di_tengah_tukar_glyph`,
`icon_flip_mode_menciut_dulu_baru_tukar`.
Satu pelajaran saat nulis tes: `assert_eq!` pada float gagal
(`0.19999999 != 0.2`) — semua asersi float sekarang pakai
toleransi `< 0.001`.

### 2.2 State + pemicu — `src/app/mod.rs`, `src/app/actions.rs`

**Field baru di `App` (di samping `strip_anim`):**
`icon_play_anim: Option<(bool, Instant)>` + `icon_play_base: bool`;
`icon_heart_anim: Option<(String, bool, Instant)>` + `icon_heart_base: Option<(String, bool)>`
(key lagu ikut supaya ganti lagu TIDAK memicu pop);
`icon_mode_anim: Option<(PlayMode, Instant)>` + `icon_mode_base: PlayMode`;
`icon_nav_anim: Option<(Tab, Instant)>` + `icon_nav_base: Tab`.
Init: `icon_mode_base` = mode hasil restore settings
(`queue.play_mode()`, dibaca SEBELUM `queue` dipindah ke struct —
kalau tidak, tick pertama memicu flip palsu); sisanya
`false`/`None`/`Tab::Home`.

**Pemicu (`actions.rs`, di samping `strip_anim_start`):**
`icon_anim_enabled()` (gerbang tunggal),
`icon_anim_play(to)`, `icon_anim_heart(key, to_liked)`,
`icon_anim_mode(to)`, `icon_anim_nav(to)`, `icon_animating()`,
`icon_anim_expire()`, `icon_anim_edge_detect()`.
Aturan pemicu: no-op kalau slot sudah jalan (pemicu pertama
menang — tick me-reconcile sesudah selesai), no-op kalau tujuan
sama dengan base, reduced motion = base langsung di-set. Kick
selalu `SetTimer 16ms + InvalidateRect` langsung (pola batch 8 R1).

**Pemicu klik (latensi 0, tanpa menunggu tick):**
- `toggle_play()` — dua cabang (`loading` + normal) memanggil
  `icon_anim_play(self.playing)`.
- `toggle_like_track()` — sesudah mutasi, kalau lagu yang
  di-toggle = lagu sekarang, `icon_anim_heart(key, liked_baru)`.
  Dipakai `LikeCurrent` + `TrackLike` (menu lagu) — satu tempat.
- Handler `PlayMode` / `Shuffle` / `Repeat` — sesudah
  `set_play_mode(next)`, `icon_anim_mode(next)`.
- Handler `TabHome` / `TabYt` / `TabPlaylist` /
  `TabPlaylistCreate` / `TabHistory` — `icon_anim_nav(self.tab)`.

**Edge-detect di `tick()` (perubahan BUKAN dari klik):**
`icon_anim_expire()` + `icon_anim_edge_detect()` sebelum hitung
timer/invalidate. Menangkap: SMTC/media key, snapshot engine,
sleep timer habis, `go_back`/restore nav, ganti lagu.
`self.playing` ditulis di ~15 tempat (engine, SMTC, snapshot,
sleep) — tanpa edge-detect, perubahan dari jalur itu mengubah
ikon diam-diam tanpa animasi.
`icon_animating()` masuk kondisi timer 16ms + invalidate,
sejajar hero/vinyl/strip.

**Perbaikan reduced motion di `tick()`:** pembacaan
`SPI_GETCLIENTAREAANIMATION` keluar dari `if self.fullscreen` —
sekarang dibaca setiap tick (lihat §1.3).

### 2.3 Gambar — `src/app/draw.rs`

- **`icon_at(name, cx, cy, size, c, sx, sy, opacity)` (baru):**
  `icon()` sekarang memanggilnya dengan (1, 1, 1) — perilaku lama
  TIDAK berubah. Skala diterapkan terhadap pusat bbox (ikon
  membesar/menciut dari tengahnya, bukan bergeser). Opacity lewat
  argumen `DrawBitmap`, BUKAN dibakar ke warna — kalau dibakar,
  tiap nilai alpha bikin entri cache bitmap baru dan 15 frame
  animasi menendang 30 entri cache lain keluar (cache cuma 40).
- **`icon_btn_bg()` (baru):** wash hover + rect tombol, diekstrak
  dari `icon_btn` supaya tombol beranimasi memakai wash + hit
  yang SAMA PERSIS. `icon_btn` sendiri perilakunya identik.
- **`icon_btn_play()`:** morph `icon_morph` selama 250ms; di luar
  animasi = `icon_btn` biasa. Dipakai nowbar + fullscreen + mini
  (SATU slot animasi, tiga permukaan — state `playing` sama).
- **`icon_btn_heart()`:** pop `icon_pop` peak 0,30 (1 -> 1,3 ->
  1), glyph bertukar di puncak (outline INK <-> fill pasir);
  animasi cuma jalan kalau key slot = lagu sekarang. Dipakai
  nowbar + 2 situs header NP. Di luar animasi = `icon_btn` biasa.
- **`icon_btn_mode()`:** flip `icon_flip` selama 220ms, ikon lama
  = `icon_mode_base`, ikon baru = tujuan. Warna ikut mode SEKARANG
  (TURQ/DIM) — warna tidak dianimasikan, bentuknya yang bergerak.
  Catatan: Off dan Repeat All SAMA-SAMA ikon "repeat"
  (`PlayMode::icon`) — flip tetap jalan karena warnanya berubah
  (DIM -> TURQ) + skala bergerak.
- **Nav rail (`draw_sidebar`):** ikon tab yang baru aktif di-pop
  `icon_pop` peak 0,18 via `icon_at`; penanda aktif tetap
  ikon+teks TURQ tanpa blok (aturan 0.1.43).

### 2.4 Yang TIDAK diubah (sengaja)

- Mask `.alpha` + `icon_mask` + `icon_bbox`: tidak disentuh.
- `strip_anim_pos`, hero, vinyl: tidak disentuh.
- `settings.rs`: tidak ada field/setting baru (lihat §1.3).
- Flyout tray (`flyout.rs`): ikonnya tetap statis — renderer +
  timer sendiri (250ms cuma pas terbuka + playing/dirty);
  menganimasikannya = pekerjaan terpisah, lihat §6.
- Tombol shuffle/repeat TERPISAH di fullscreen: tetap statis
  (kliknya tetap memicu flip tombol mode di nowbar lewat handler
  yang sama — ikon fullscreen-nya sendiri tidak bergerak).
- Versi: tetap 0.1.56.

---

## 3. Hasil tes

Perintah: `cargo test --offline` (VM, sebelum build release).

```
lib:      151 passed; 0 failed; 1 ignored   (sebelum W2: 146 — 5 tes baru)
helper:     2 passed; 0 failed
core:      32 passed; 0 failed
doc:        0 passed; 0 failed
TOTAL:    185 passed; 0 failed
```

Satu kegagalan sempat muncul saat pengembangan (tes
`icon_morph` pakai `assert_eq!` float) — diperbaiki jadi
toleransi `< 0.001`, bukan dengan mengubah rumus.

**Format:** `rustfmt --check --edition 2021` pada file yang
disentuh (`src/lib.rs`, `src/app/{mod,actions,draw}.rs`).
Catatan: repo ini TIDAK rustfmt-clean secara keseluruhan
(diff pre-existing di `artist_thumbs.rs`, `innertube.rs`,
`nav.rs`, `actions.rs:606/2374/2382/3525/3609/4407/5019`,
`draw.rs:228/1380/1961/2188/4058/4106`,
`lib.rs:87/102/2114/2287/2519/2628/2870`) — W2 hanya
merapikan 6 baris kode BARU-nya sendiri yang kena diff
(`icon_flip`, `icon_btn_play` fullscreen, `icon_anim_nav`,
nav `icon_at`/`icon_anim_t`); diff pre-existing TIDAK disentuh,
dan `cargo fmt` (tanpa --check) TIDAK pernah dijalankan.

**Warning build:** 2 warning lama di `src/bin/oasis-updater.rs`
(unused import + `Sha256`/`K256` tidak terpakai) + 2 warning lama
di lib (`romanize.rs`, `lib.rs:33`) — semuanya pre-existing,
bukan dari W2.

## 4. Hasil build

Perintah (AGENTS.md repo — gnullvm llvm-mingw + crt-static):

```
export PATH="$HOME/.cargo/bin:$HOME/workspace/.tools/llvm-mingw/bin:$PATH"
export RUSTFLAGS="-C target-feature=+crt-static -C link-arg=-lunwind"
cargo build --offline --release --target x86_64-pc-windows-gnullvm
```

- **Hasil: exit 0, `Finished release in 2m 43s`.**
- Build pertama GAGAL (`error[E0382]`: `queue` dipakai sesudah
  dipindah ke struct di `mod.rs:1825`) — diperbaiki dengan membaca
  `queue.play_mode()` SEBELUM struct literal (`init_mode`), lalu
  build ulang sampai lolos. Bukan kegagalan tersembunyi: error
  compiler, bukan perilaku runtime.
- **Oasis.exe:** 4.371.968 byte,
  SHA-256 `d30d4e8af6a8dec87a25070e6b56a1d44a3ccc87af9b40121493c3685bed722e`
- **oasis-updater.exe (helper, tidak diubah W2):** 456.704 byte,
  SHA-256 `0baad9b4aa8ea323ea7478e560cfeb99628854fe9b407f634897b7c9438f5c03`
- **Version resource (VS_FIXEDFILEINFO, dibaca dari biner):**
  FileVersion 0.1.56.0, ProductVersion 0.1.56.0.
  Strings "Versi 0.1.56" ada di biner.
- **WebView2Loader.dll:** tidak dibangun W2 (bukan output cargo);
  paket dist (`dist-next*`) BUKAN bagian tugas W2 — diserahkan
  ke merge.
- **Tidak install ke laptop, tidak push GitHub** (sesuai tugas).

## 5. Bukti visual (mock, BUKAN screenshot)

Wine tidak ada di VM — frame digambar dari **mask Lucide ASLI**
(`assets/icons/*.alpha`) dengan **rumus yang sama persis** kayak
`src/lib.rs` + normalisasi bbox yang sama kayak `draw.rs::icon_at`,
oleh `docs/batch56-fix11/make-preview-w2.py`. Yang dibuktikan:
geometri + alpha + timing tiap frame — BUKAN render Direct2D
(interpolasi bitmap D2D vs PIL bisa beda 1-2px di tepi).
Skrip juga menegaskan rumus Python = tes unit Rust, plus 8 cek
piksel (frame awal vs tengah vs akhir benar-benar berubah, dan
frame akhir nav kembali ke skala 1).

| File | Isi |
|---|---|
| `docs/batch56-fix11/preview-w2-play-morph.png` | play -> pause, 250ms, t=0/100/200/300ms — segitiga menyempit + memudar, dua bar muncul + melebar |
| `docs/batch56-fix11/preview-w2-heart-pop.png` | outline -> fill pasir, 300ms, t=0/100/200/300ms — membesar ke 1,26 di tengah, tukar glyph di puncak |
| `docs/batch56-fix11/preview-w2-mode-flip.png` | repeat -> shuffle, 220ms, t=0/73/147/220ms — menciut ke 0,61 di tengah, tukar di tengah |
| `docs/batch56-fix11/preview-w2-nav-pop.png` | house TURQ, 250ms, t=0/83/167/250ms — membesar ke 1,16, kembali ke 1,00 |

Hasil skrip: `cek rumus (cermin tes unit Rust): LULUS`, 8/8 cek
piksel LULUS. Mock sudah dilihat langsung (visual): morph
terbaca sebagai perubahan bentuk (bukan ganti gambar mendadak),
pop hati kelihatan (bukan halus tak kasat mata), flip mode
kelihatan menciutnya. Satu perbaikan saat QC visual: label nilai
play/pause sempat kepotong di tepi kanan sheet — dipisah jadi
dua baris, lalu di-render ulang.

## 6. BEHAVIOR CHANGES yang butuh ACC Mr Wan

Semua di bawah ini adalah perubahan perilaku yang kelihatan —
bukan refactor dalam:

1. **Play/pause sekarang morph (250ms)** di nowbar, fullscreen,
   dan mini player — segitiga <-> dua bar lewat crossfade +
   jepit-X, bukan ganti instan. Klik play/pause, SMTC/media key,
   dan auto-lanjut tetap memicu morph yang sama.
2. **Hati like sekarang pop (300ms)** di nowbar + header Now
   Playing — membesar ke 1,3x lalu kembali, glyph outline <->
   fill pasir bertukar di puncak. Berlaku untuk klik hati maupun
   "Add to Liked songs" dari menu lagu (selama lagunya = lagu
   yang sedang diputar).
3. **Tombol mode putar sekarang flip (220ms)** — menciut ke 0,55
   di tengah lalu membesar dengan ikon baru (Off -> Shuffle ->
   Repeat All -> Repeat One). Berlaku juga saat mode diubah dari
   fullscreen (tombol shuffle/repeat di sana) atau Settings —
   tombol nowbar-nya yang ber-flip.
4. **Ikon nav yang baru aktif sekarang pop (250ms)** — membesar
   ke 1,18x lalu kembali. Penanda aktif tetap ikon+teks TURQ
   tanpa blok (aturan 0.1.43 tidak berubah).
5. **Reduced motion Windows sekarang dibaca setiap tick, bukan
   cuma pas fullscreen** — di laptop yang mematikan animasi
   Windows, vinyl/riak DAN semua animasi ikon di atas diam total
   (state akhir tetap benar). Ini perbaikan bug kecil, bukan
   fitur baru.
6. **Tidak ada yang berubah kalau tidak ada interaksi:** tidak
   ada animasi looping, tidak ada ikon yang bergerak sendiri.
   Idle tetap 250ms tick; timer 16ms cuma selama 220-300ms
   animasi berjalan.

## 7. Apa yang BELUM terbukti live

- **Semua animasi di atas belum pernah dilihat di laptop.**
  Mock = geometri + rumus, bukan render Direct2D, bukan rasa
  gerak 60fps, bukan timing nyata di mesin Mr Wan. Yang hanya
  bisa diputuskan sesudah install: apakah morph terbaca atau
  malah terasa "ngaret", apakah pop 1,3x lebay atau pas, apakah
  flip mode tidak bikin pusing, apakah timer 16ms + invalidate
  selama animasi tidak menaikkan CPU/RAM secara terasa.
- **Reduced motion di laptop Mr Wan belum dites** (apakah
  setting Windows-nya menyala/mati, dan apakah animasi benar
  diam saat mati).
- **Jalur SMTC / media key / auto-next:** pemicu animasi lewat
  edge-detect di tick sudah ditulis, tapi belum pernah dipicu
  beneran dari keyboard media / overlay Windows.
- **Flyout tray + tombol fullscreen terpisah:** sengaja belum
  dianimasikan (lihat §2.4) — bukan lupa, tapi scope.
- **RAM/CPU:** tidak ada klaim — animasi cuma 220-300ms per
  interaksi + 2x `DrawBitmap` per frame morph (bukan rasterisasi
  ulang — bitmap cache dipakai ulang), tapi tidak ada pengukuran
  live.

## 8. Pertanyaan terbuka (hanya Mr Wan yang tahu jawabannya)

1. **Rasa morph play<->pause:** sesudah install, apakah morph
   250ms ini terasa pas, atau mau lebih cepat (mis. 180ms) /
   lebih lambat? Atau mau morph yang lebih "menekuk" (squeeze
   lebih dalam dari 0,6 di tengah)?
2. **Pop hati 1,3x:** kelewat lebay atau kurang? (Nav pop sengaja
   lebih kecil, 1,18x.)
3. **Toggle "Kurangi animasi" di Settings:** mau ditambah sebagai
   setting Oasis sendiri (selain setting Windows), atau cukup
   gerbang Windows yang sudah ada? Kalau mau, di seksi Settings
   mana + labelnya apa?
4. **Flyout tray:** ikon play/pause + hati di flyout mau
   dianimasikan juga (pekerjaan terpisah — renderer + timer
   sendiri), atau biarin statis?
5. **Tombol shuffle/repeat terpisah di fullscreen:** mau ikut
   flip kayak tombol mode nowbar, atau biarin statis (tugas
   0.1.54 sudah mencatat "satu tombol di sana follow-up")?
6. **Ikon lain yang mau dianimasikan?** Mis. volume-x <->
   volume-2 pas mute, atau ikon download pas antrean selesai —
   W2 sengaja tidak menambahkan di luar 4 kandidat tugas karena
   tidak ada state/perintah yang jelas; kalau ada yang mau,
   sebutkan ikon + momennya.
