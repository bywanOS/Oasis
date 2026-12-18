# ICON-INVESTIGATION — Animasi ikon lucide-animated untuk batch 13 Oasis

- Repo: `music-player-bywan-fix12-merge`, branch `batch12`, HEAD `8ba0798`
- Worktree investigasi: `~/workspace/music-player-bywan-fix13-w1`, branch `fix13-w1`
- Tanggal: 2026-12-19 WIB
- Status: INVESTIGASI SAJA — tidak ada kode `src/` yang diubah.

## Ringkasan angka

| | Jumlah |
|---|---|
| Total ikon yang dipakai Oasis | **47** |
| ADA di situs dengan slug persis | **22** |
| TIDAK ADA dengan slug persis | **25** |
| Dari 25 itu: ADA dengan nama lain (glyph sama, Lucide rename) | 3 (`house`→`home`, `log-in`→`login`, `log-out`→`logout`) |
| Dari 25 itu: terkait tapi glyph berbeda | 1 (`volume-2` → situs punya `volume`, glyph toggle mute↔waves, bukan volume-2) |
| Tanpa definisi apa pun di situs | **21** |

Jadi definisi situs yang bisa dipakai langsung / diadaptasi: **25 dari 47**.
Tanpa definisi sama sekali: **21 dari 47** (termasuk seluruh transport
`shuffle`/`repeat`/`repeat-1`/`skip-back`/`skip-forward` dan `volume-x`).

## Metode

1. Enumerasi dari sumber kebenaran: `icon_mask()` di `src/app/mod.rs`
   (47 entri, cocok 1:1 dengan 47 file `assets/icons/icon-*.alpha`) +
   pemakaian di `src/app/draw.rs`, `src/app/flyout.rs`, `src/queue.rs`,
   `src/lib.rs` (`auth_icon`).
2. Setiap ikon di-fetch registry JSON-nya di
   `https://lucide-animated.com/r/{nama-kebab}.json` lewat browser
   (2026-12-19). 404 dicatat sebagai TIDAK ADA.
3. Verifikasi silang semua 404 lewat indeks resmi situs,
   `https://lucide-animated.com/llms-full.txt` ("Icons (469 total)",
   di-crawl 2026-12-18 18:21 UTC) dengan `browser.find` per nama —
   jadi TIDAK ADA bukan tebakan, melainkan tidak ada di daftar 469 ikon.
   Nama alternatif yang ketemu di indeks (bukan tebakan) ikut di-fetch
   JSON-nya: `volume`, `login`, `logout`, `home`.
4. Angka animasi disalin verbatim dari file registry (bukan parafrase).
   Kode situs TIDAK dicopy mentah — definisi diterjemahkan ke
   transformasi Direct2D (lihat §4).

Catatan situs (dari homepage + `llms-full.txt`):
- Lisensi **MIT** (`https://github.com/pqoqubbw/icons/blob/main/LICENSE`),
  repo `https://github.com/pqoqubbw/icons`, author `@pqoqubbw`.
- React + TypeScript + **Motion** (dulu Framer Motion), berbasis ikon Lucide.
- "Each icon is a React component that animates on hover."
  Default `size = 28`. Semua ikon mengekspos `startAnimation` /
  `stopAnimation` lewat ref, tapi perilaku default = **hover**.
- Instalasi: `npx shadcn@latest add "https://lucide-animated.com/r/{icon-name}.json"`.

## 1. Tabel cakupan lengkap per ikon Oasis

Kolom "Portabel" = apakah animasi situs bisa 1:1 jadi transformasi
mask Direct2D (rotate/translate/scale/opacity whole-mask, sesuai
`icon_at()` batch 11: `sx`/`sy` + `opacity` terhadap pusat bbox).
"TIDAK 1:1" = situs menganimasikan sub-path / properti path
(`pathLength`, `pathOffset`, morph `d`) yang tidak ada di mask tunggal
96×96 — hanya bisa didekati (kolom rekomendasi menyebut pendekatannya).

### 1a. ADA — slug persis (22)

| Ikon | Dipakai di mana (Oasis) | Definisi animasi situs (verbatim) | Portabel | Rekomendasi |
|---|---|---|---|---|
| `play` | Tombol transport play/pause (`draw.rs` play↔pause); pill "Play" (Home, artis, playlist); menu konteks; tombol play playlist; mini player | Hover. Polygon wiggle: `x: [0, -1, 2, 0]`, `rotate: [0, -10, 0, 0]`, `transition: { duration: 0.5, times: [0, 0.2, 0.5, 1], stiffness: 260, damping: 20 }` | YA — transform saja | Ikut situs: wiggle hover 0.5 dtk. Catatan: batch 11 sudah punya animasi klik play 250 ms (`ICON_ANIM_PLAY_MS`) — jangan dobel; pilih salah satu trigger (klik sudah ada, hover situs = tambahan). Situs TIDAK punya morph play→pause. |
| `pause` | Transport saat sedang memutar (pasangan `play`) | Hover. Dua rect stagger: kiri `y: [0, 2, 0, 0]`, kanan `y: [0, 0, 2, 0]`; `transition: { times: [0, 0.2, 0.5, 1], duration: 0.5, stiffness: 260, damping: 20 }` | TIDAK 1:1 — dua rect bergerak bergantian, mask tunggal tidak bisa | Pertahankan batch 11 / diamkan. Pendekatan whole-mask (geser y seluruh ikon) tidak sama dengan stagger situs. |
| `heart` | "Liked songs" (sidebar); tombol like; menu konteks like | Hover. Seluruh SVG scale: `normal: { scale: 1 }`, `animate: { scale: [1, 1.08, 1] }`, `transition: { duration: 0.45, repeat: 2 }` | YA — scale saja | Ikut situs untuk hover (scale 1→1.08, 0.45 dtk, repeat 2). Batch 11 sudah punya animasi klik heart 300 ms — gabungkan: klik = batch 11, hover = situs. Situs TIDAK punya definisi toggle isi (outline↔fill). |
| `settings` | Tombol Settings (`draw.rs:1255`) | Hover. Seluruh SVG `rotate: 0` → `rotate: 180`, `transition: { type: "spring", stiffness: 50, damping: 10 }` | YA — rotate saja | Ikut situs: putar 180° spring (stiffness 50, damping 10). |
| `search` | Kolom search sidebar; halaman search; search lirik | Hover. Seluruh SVG `x: [0, 0, -3, 0]`, `y: [0, -4, 0, 0]`, `transition: { duration: 1, bounce: 0.3 }` | YA — translate saja | Ikut situs: lompat kecil (−3, −4) 1 dtk. |
| `chevron-down` | Dropdown Settings/tema/quality; toggle antrean | Hover. Path `y: [0, 2, 0]`, `DEFAULT_TRANSITION: { times: [0, 0.4, 1], duration: 0.5 }` | YA — translate saja | Ikut situs: turun 2px, 0.5 dtk. |
| `chevron-up` | Lirik prev/next (hasil sebelumnya) | Hover. Path `y: [0, -2, 0]`, `DEFAULT_TRANSITION: { times: [0, 0.4, 1], duration: 0.5 }` | YA — translate saja | Ikut situs: naik 2px, 0.5 dtk. |
| `chevron-left` | Carousel prev; navigasi kembali | Hover. Path `x: [0, -2, 0]`, `DEFAULT_TRANSITION: { times: [0, 0.4, 1], duration: 0.5 }` | YA — translate saja | Ikut situs: kiri 2px, 0.5 dtk. |
| `chevron-right` | Carousel next; expand | Hover. Path `x: [0, 2, 0]`, `DEFAULT_TRANSITION: { times: [0, 0.4, 1], duration: 0.5 }` | YA — translate saja | Ikut situs: kanan 2px, 0.5 dtk. |
| `plus` | Tombol tambah (playlist, antrean, lagu, folder lokal, "New playlist") | Hover. Seluruh SVG `rotate: 0` → `rotate: 180`, `transition: { type: "spring", stiffness: 100, damping: 15 }` | YA — rotate saja | Ikut situs: putar 180° spring (stiffness 100, damping 15). |
| `x` | Close/dismiss (dialog, panel, chip); menu "Tidak tertarik" | Hover. Dua path digambar ulang: `normal: { opacity: 1, pathLength: 1 }`, `animate: { opacity: [0, 1], pathLength: [0, 1] }`; path kedua `transition: { delay: 0.2 }` | TIDAK 1:1 — `pathLength` tidak ada di mask | Diamkan / pendekatan: fade opacity whole-mask saja (tanpa draw). Jangan klaim "ikut situs". |
| `check` | State terpilih (menu, setting, lirik); centang menu | Hover. `normal: { opacity: 1, pathLength: 1, scale: 1, transition: { duration: 0.3, opacity: { duration: 0.1 } } }`, `animate: { opacity: [0, 1], pathLength: [0, 1], scale: [0.5, 1], transition: { duration: 0.4, opacity: { duration: 0.1 } } }` | SEBAGIAN — `pathLength` tidak bisa; `scale` [0.5, 1] + `opacity` [0, 1] bisa | Ikut sebagian: pop scale 0.5→1 + fade 0.4 dtk; bagian draw (`pathLength`) tidak bisa. |
| `history` | Tab nav History | Hover, tiga sub-path beda: panah grup `rotate: "0deg"` → `"-50deg"`, `ARROW_TRANSITION: { type: "spring", stiffness: 250, damping: 25 }`; jarum jam `rotate: -360`, `HAND_TRANSITION: { duration: 0.6, ease: [0.4, 0, 0.2, 1] }`, `originX: "0%"`, `originY: "100%"`; jarum menit `rotate: -45`, `MINUTE_HAND_TRANSITION: { duration: 0.5, ease: "easeInOut" }`, `originX: "0%"`, `originY: "0%"` | TIDAK 1:1 — tiga rotasi beda poros dalam satu mask | Diamkan. Whole-mask rotate akan memutar lingkaran jam juga — bukan animasi situs. |
| `moon` | Sleep timer (menu + indikator) | Hover. Seluruh SVG `rotate: [0, -10, 10, -5, 5, 0]`, `SVG_TRANSITION: { duration: 1.2, ease: "easeInOut" }` | YA — rotate saja | Ikut situs: goyang rotate 1.2 dtk. |
| `download` | "Downloads" (sidebar); tombol/menu download lagu & playlist | Hover. Grup panah saja `y: 0` → `y: 2`, `transition: { type: "spring", stiffness: 200, damping: 10, mass: 1 }`; baki (tray) statis | TIDAK 1:1 — hanya panah yang turun, baki diam | Pendekatan: geser y +2 whole-mask (baki ikut turun — tidak sama persis) atau diamkan. |
| `compass` | Tab nav Browse | Hover. Jarum polygon saja `rotate: 0` → `rotate: 360`, `transition: { type: "spring", stiffness: 120, damping: 15 }`; lingkaran statis | TIDAK 1:1 secara strict, tapi PRAKTIS SAMA — lingkaran luar simetris putar, jadi rotate whole-mask 360° terlihat identik (kecuali rendering stroke) | Ikut situs: putar 360° spring (stiffness 120, damping 15). Satu-satunya "tidak 1:1" yang aman diadaptasi. |
| `folder-open` | "Lokal" (sidebar); folder lokal | Hover. Path `rotate: [0, -8, 6, -4, 0]`, `transition: { ease: "easeInOut", rotate: { duration: 0.6 } }`, `transformOrigin: "12px 12px"` | YA — rotate saja | Ikut situs: goyang rotate 0.6 dtk. |
| `arrow-left` | Navigasi kembali / pagination / breadcrumb | Hover. Kepala panah `translateX: [0, 3, 0]`; batang MORPH `d: ["M19 12H5", "M19 12H10", "M19 12H5"]`; `transition: { duration: 0.4 }` | TIDAK 1:1 — morph `d` batang tidak bisa di mask | Pendekatan: translateX whole-mask [0, 3, 0] 0.4 dtk (kepala+batang ikut geser — batang tidak memendek seperti situs) atau diamkan. |
| `arrow-right` | Navigasi maju / pagination | Hover. Batang MORPH `d: ["M5 12h14", "M5 12h9", "M5 12h14"]`; kepala panah `translateX: [0, -3, 0]`; `transition: { duration: 0.4 }` | TIDAK 1:1 — morph `d` batang tidak bisa di mask | Sama seperti `arrow-left` (cermin). |
| `maximize` | Toggle tampilan / jendela (`draw.rs:797, 9892`) | Hover. Empat sudut translate keluar: `(-2px, -2px)`, `(2px, -2px)`, `(-2px, 2px)`, `(2px, 2px)`; `DEFAULT_TRANSITION: { type: "spring", stiffness: 250, damping: 25 }` | TIDAK 1:1 — empat sudut menyebar, mask tunggal tidak bisa | Pendekatan: scale whole-mask ~1.08 (menyebar seragam) atau diamkan. |
| `eye-off` | Pill hero "Tidak tertarik" | Hover. Garis coret saja digambar: `normal: { pathLength: 1, opacity: 1, pathOffset: 0 }`, `animate: { pathLength: [0, 2], opacity: [0, 1], pathOffset: [0, 2], transition: { duration: 0.6 } }`; mata statis | TIDAK 1:1 — `pathLength`/`pathOffset` tidak ada di mask | Diamkan / pendekatan: fade opacity whole-mask 0.6 dtk. |
| `grip-vertical` | Gagang drag antrean (`draw.rs:8882`) | Hover — animasi jalan sekali lalu kembali normal (bukan hover-hold). 6 dot: per-dot `opacity: [1, 0.4, 1]`, `scale: [1, 0.85, 1]`; `delay = row * 0.15 + col * (ROWS * 0.15 - 0.2)` dengan `ROWS = 3`; `transition: { delay, duration: 1, ease: "easeInOut" }`; `normal: { opacity: 1, scale: 1, transition: { duration: 0.25, ease: "easeOut" } }` | TIDAK 1:1 — stagger per-dot tidak bisa di mask | Pendekatan: pulse opacity/scale whole-mask 1 dtk, atau diamkan (grip adalah handle drag — animasi hover berisiko mengganggu affordance drag). |

### 1b. TIDAK ADA — slug persis, tapi ADA dengan nama lain (3 + 1 terkait)

| Ikon Oasis | Slug situs yang ADA | Definisi animasi situs (verbatim) | Catatan glyph | Portabel | Rekomendasi |
|---|---|---|---|---|---|
| `house` | `home` | Hover. Pintu saja digambar: `normal: { pathLength: 1, opacity: 1 }`, `animate: { opacity: [0, 1], pathLength: [0, 1] }`; `DEFAULT_TRANSITION: { duration: 0.6, opacity: { duration: 0.2 } }`; atap statis | Glyph sama — Lucide rename `house`→`home` | TIDAK 1:1 — hanya pintu yang di-draw | Diamkan / pendekatan fade whole-mask. |
| `log-in` | `login` | Hover. Panah+batang saja: `animate: { x: -2, translateX: [0, 3, 0], transition: { duration: 0.4 } }`; bingkai pintu statis | Glyph sama — Lucide rename `log-in`→`login` (komponen tetap `LogInIcon`) | TIDAK 1:1 — hanya panah yang geser, pintu diam | Pendekatan: translateX whole-mask [0, 3, 0] 0.4 dtk (pintu ikut geser) atau diamkan. |
| `log-out` | `logout` | Hover. Panah+batang saja: `animate: { x: 2, translateX: [0, -3, 0], transition: { duration: 0.4 } }`; bingkai pintu statis | Glyph sama — Lucide rename `log-out`→`logout` | TIDAK 1:1 — sama seperti `login` (cermin) | Sama seperti `login`. |
| `volume-2` | `volume` (GLYPH BERBEDA) | Hover = TOGGLE STATE (bukan wiggle): `AnimatePresence mode="wait"` — saat hover, dua arc gelombang muncul `opacity: 0` → `opacity: 1` (`delay: 0.1` / `delay: 0.2`); saat tidak hover, dua garis X (mute) digambar `pathLength: [0, 1]`, `opacity: [0, 1]` (`delay: 0.1` / `delay: 0.2`). `startAnimation` = `setIsHovered(true)`, `stopAnimation` = `setIsHovered(false)` | GLYPH BERBEDA: situs `volume` = speaker + X (mute) ↔ speaker + gelombang; Oasis `volume-2` = speaker + 2 arc tetap. Jangan samakan. | TIDAK 1:1 — butuh dua mask (mute vs bersuara) + swap opacity | JANGAN pakai definisi `volume` untuk `volume-2`. Satu-satunya definisi transisi state di situs yang relevan dengan Oasis adalah pola ini (swap dua glyph + fade ber-delay), tapi butuh mask `volume-x` sebagai pasangan — itu keputusan desain batch 13, bukan "ikut situs". |

### 1c. TIDAK ADA — tanpa definisi apa pun di situs (21)

Terverifikasi tidak ada di `llms-full.txt` (469 ikon) DAN 404 di `/r/*.json`:

| Ikon | Dipakai di mana (Oasis) | Bukti ketiadaan | Rekomendasi |
|---|---|---|---|
| `shuffle` | Tombol mode putar (`PlayMode::icon`, `queue.rs`); pill "Shuffle" | 404 `/r/shuffle.json`; tidak ada entri `shuffle` di `llms-full.txt` | Pertahankan batch 11 (animasi klik mode 220 ms). Tidak ada rujukan situs. |
| `repeat` | Tombol mode putar (`Repeat::icon`, `PlayMode::icon`); mode Off/All | 404 `/r/repeat.json`; kata "repeat" hanya muncul sebagai keyword di `redo`, `redo-dot`, `undo-dot` — bukan ikon repeat | Pertahankan batch 11. |
| `repeat-1` | Mode Repeat One (angka "1" polos, Phosphor — bukan Lucide; `src/app/mod.rs`) | 404 `/r/repeat-1.json`; tidak ada entri di indeks | Pertahankan batch 11. |
| `volume-x` | State mute (player + mini player) | 404 `/r/volume-x.json`; indeks hanya punya `volume` | Pertahankan batch 11 / diamkan. |
| `skip-back` | Transport prev; mini player; tray flyout | 404 `/r/skip-back.json`; tidak ada di indeks | Diamkan. (Tidak ada alternatif slug di indeks; `rewind` tidak diverifikasi sebagai pengganti — jangan nebak.) |
| `skip-forward` | Transport next; mini player; tray flyout | 404 `/r/skip-forward.json`; tidak ada di indeks | Diamkan. |
| `library` | Tab nav Library; fallback cover playlist | 404 `/r/library.json`; kata "library" hanya di teks prosa indeks | Diamkan. |
| `music` | Fallback cover art (banyak tempat); menu "Lihat artis" | 404 `/r/music.json`; "music" hanya keyword di `disc-3`, `drum`, `hand-metal`, `volume` | Diamkan. |
| `share` | Menu "Copy link" (lagu & playlist) | 404 `/r/share.json`; "share" hanya keyword di `external-link`, `upload` | Diamkan. |
| `trash-2` | Delete playlist/lagu | 404 `/r/trash-2.json`; "trash" hanya keyword di `shredder` | Diamkan. |
| `ellipsis` | Menu overflow (···) | 404 `/r/ellipsis.json`; tidak ada di indeks | Diamkan. |
| `list-music` | Toggle antrean (queue) | 404 `/r/list-music.json`; tidak ada entri `list-` apa pun di indeks | Diamkan. |
| `list-plus` | Menu "Add to queue" | 404 `/r/list-plus.json`; sama — tidak ada entri `list-` | Diamkan. |
| `quote` | Lirik (ikon kutip) | 404 `/r/quote.json`; tidak ada di indeks | Diamkan. |
| `picture-in-picture-2` | Toggle mini player | 404 `/r/picture-in-picture-2.json`; tidak ada `picture-in-picture` di indeks | Diamkan. |
| `layout-list` | Toggle tampilan List (pasangan `view-card`) | 404 `/r/layout-list.json`; tidak ada di indeks | Diamkan. |
| `panel-right-close` | Tutup panel antrean/lirik | 404 `/r/panel-right-close.json`; indeks hanya punya `panel-left-close`, `panel-left-open`, `panel-right-open` — close kanan tidak ada | Diamkan. (Jangan pakai `panel-right-open` — itu state berlawanan.) |
| `view-card` | Toggle tampilan Card (pasangan `layout-list`) | 404 `/r/view-card.json`; tidak ada entri `view-` di indeks | Diamkan. Ikon ini CUSTOM persis mock `OASIS-REFIX.svg`, bukan Lucide (`src/app/mod.rs`). |
| `panel-collapse` | Collapse sidebar | 404 `/r/panel-collapse.json`; tidak ada di indeks | Diamkan. Ikon ini CUSTOM persis mock, bukan Lucide. |
| `heart-outline` | State like OFF (pasangan `heart-fill`) | 404 `/r/heart-outline.json`; indeks hanya punya `heart` (+ `folder-heart`, `hand-heart`, `heart-handshake`, `heart-pulse`) | Pertahankan batch 11 (swap outline↔fill + animasi klik heart 300 ms). |
| `heart-fill` | State like ON | 404 `/r/heart-fill.json`; sama seperti di atas | Pertahankan batch 11. |

### 1d. Bukan ikon Oasis — klarifikasi

- `mic-vocal`: **TIDAK DIPAKAI** di Oasis. `grep -r mic-vocal src/ assets/` =
  nol hasil. Satu-satunya "mic" di kode adalah nama variabel lokal
  `let mic = if i == 0 { "view-card" } else { "layout-list" }`
  (`draw.rs:4827`) — itu toggle tampilan, bukan ikon mic. Jangan
  investigasi / implementasi `mic-vocal` untuk batch 13.

## 2. Pola umum animasi situs

Dari 26 definisi yang berhasil di-fetch (22 slug persis + 4 nama lain):

1. **Trigger = hover (mouse enter), kembali normal saat mouse leave.**
   Semua 26 memakai pola yang sama: `onMouseEnter` → `controls.start("animate")`,
   `onMouseLeave` → `controls.start("normal")`. TIDAK ADA satu pun yang
   trigger-nya klik, dan TIDAK ADA yang loop terus-menerus (kecuali
   `grip-vertical` yang jalan sekali lalu balik normal, dan `heart`
   dengan `repeat: 2`).
2. **Dua keluarga besar:**
   - **Transform whole-icon** (12 dari 26): `play`, `heart`, `settings`,
     `search`, 4× `chevron`, `plus`, `moon`, `folder-open`, `compass`
     (jarum saja, tapi praktis sama), `home`/`login`/`logout` sebagian.
     Ini keluarga yang portabel ke mask Direct2D.
   - **Path-level** (14 dari 26): `pathLength`/`pathOffset` draw
     (`x`, `check`, `eye-off`, `home`, `volume`), morph `d`
     (`arrow-left`, `arrow-right`), stagger per-subpath
     (`pause`, `history`, `download`, `maximize`, `grip-vertical`,
     `login`/`logout`). Ini TIDAK portabel 1:1 ke mask tunggal.
3. **Angka yang berulang (house style situs):**
   - Durasi favorit **0.5 dtk** (play, pause, 4× chevron) dan **0.4 dtk**
     (check-animate, arrow-left/right, login/logout).
   - Keyframe 3 titik `[0, ±2, 0]` untuk chevron/download; 4 titik
     `[0, -1, 2, 0]` / `[0, 0, -3, 0]` untuk play/search.
   - Spring yang berulang: `stiffness: 250, damping: 25`
     (history panah, maximize), `stiffness: 260, damping: 20`
     (play, pause), `stiffness: 100, damping: 15` (plus),
     `stiffness: 50, damping: 10` (settings),
     `stiffness: 120, damping: 15` (compass),
     `stiffness: 200, damping: 10, mass: 1` (download).
   - `ease: "easeInOut"` untuk moon (1.2 dtk) dan folder-open (0.6 dtk);
     `ease: [0.4, 0, 0.2, 1]` untuk jarum jam history (0.6 dtk).
4. **Tidak ada definisi transisi state.** Yang dicek:
   - `play` = wiggle hover saja; `pause` = stagger hover saja.
     TIDAK ADA morph play→pause.
   - `heart` = scale pulse hover saja. TIDAK ADA definisi
     outline→fill / toggle like.
   - `shuffle` / `repeat` / `repeat-1` = TIDAK ADA di situs sama sekali.
   - Satu-satunya pola state-swap di situs adalah `volume`
     (AnimatePresence `mode="wait"`: X ↔ gelombang, fade ber-delay
     0.1/0.2) — dan glyph-nya berbeda dari Oasis `volume-2`.
5. **Implikasi untuk Oasis:** situs menganimasikan SVG per-subpath
   (React + Motion bisa memegang tiap `<path>`/`<rect>`/`<circle>`).
   Oasis memakai **satu mask alpha 96×96 per ikon** (`icon_at()`),
   jadi hanya transform whole-mask (rotate/translate/scale/opacity)
   yang portabel 1:1. Animasi path-level butuh mask terpisah per
   sub-path — di luar cakupan batch 13 kecuali diputuskan lain.

## 3. Baseline batch 11 (yang sudah ada — jangan dirusak)

Dari `src/lib.rs:1469-1472` + `src/app/draw.rs`:

| Konstanta | Nilai | Dipakai |
|---|---|---|
| `ICON_ANIM_PLAY_MS` | 250 | Animasi klik tombol play/pause |
| `ICON_ANIM_HEART_MS` | 300 | Animasi klik tombol like |
| `ICON_ANIM_MODE_MS` | 220 | Animasi klik tombol mode putar |
| `ICON_ANIM_NAV_MS` | 250 | Animasi klik tab navigasi |

Semua trigger-nya **klik**, bukan hover. Rekomendasi di tabel §1
("ikut situs") berarti **tambah** animasi hover situs di samping
animasi klik batch 11 — bukan ganti. Untuk `play`/`heart` perlu
diputuskan: apakah hover + klik boleh jalan bersamaan, atau hover
hanya saat tidak ada animasi klik berjalan.

## 4. Rekomendasi per ikon untuk implementasi (batch 13)

**Ikut situs (portabel 1:1, hover, 10 ikon):**
`play` (wiggle 0.5 dtk), `heart` (scale 1→1.08, 0.45 dtk, repeat 2),
`settings` (rotate 180° spring 50/10), `search` (translate −3/−4,
1 dtk, bounce 0.3), `chevron-down`/`chevron-up`/`chevron-left`/
`chevron-right` (±2px, 0.5 dtk, times [0, 0.4, 1]), `plus`
(rotate 180° spring 100/15), `moon` (rotate [0, −10, 10, −5, 5, 0],
1.2 dtk easeInOut), `folder-open` (rotate [0, −8, 6, −4, 0], 0.6 dtk),
`compass` (rotate 360° spring 120/15 — praktis identik meski strict-nya
per-subpath).

**Ikut sebagian (bagian transform-nya saja, 1 ikon):**
`check` — scale [0.5, 1] + opacity [0, 1], 0.4 dtk; bagian
`pathLength` draw tidak bisa.

**Pendekatan whole-mask (tidak sama persis dengan situs, beri label
"adaptasi" di laporan — jangan klaim "ikut situs", 7 ikon):**
`download` (geser y +2), `arrow-left`/`arrow-right` (translateX ±3,
0.4 dtk; batang tidak memendek), `login`/`logout` (translateX ±3,
0.4 dtk; pintu ikut geser), `maximize` (scale ~1.08 ganti empat sudut
menyebar), `grip-vertical` (pulse opacity/scale whole-mask 1 dtk —
atau diamkan, lihat catatan drag).

**Pertahankan batch 11 (tidak ada rujukan situs, 7 ikon):**
`shuffle`, `repeat`, `repeat-1`, `volume-x`, `heart-outline`,
`heart-fill` — plus `play`/`heart` sisi klik-nya tetap batch 11.

**Diamkan (tidak ada definisi situs + bukan prioritas, 14 ikon):**
`pause`, `x`, `history`, `eye-off`, `skip-back`, `skip-forward`,
`library`, `music`, `share`, `trash-2`, `ellipsis`, `list-music`,
`list-plus`, `quote`, `picture-in-picture-2`, `layout-list`,
`panel-right-close`, `view-card`, `panel-collapse`, `home`
(= `house` — hanya pintu yang di-draw di situs).
Catatan: `view-card` dan `panel-collapse` itu CUSTOM (bukan Lucide),
jadi memang tidak akan pernah ada di situs.

**Keputusan desain (bukan "ikut situs", perlu ACC terpisah):**
`volume-2` ↔ `volume-x` (mute toggle). Pola swap dua glyph +
fade ber-delay 0.1/0.2 dari situs `volume` bisa dicontoh polanya,
tapi glyph situs berbeda — implementasi ini = desain baru Oasis,
bukan adopsi definisi situs.

## 5. Lisensi & atribusi

- Situs: MIT License, repo `pqoqubbw/icons`.
  Definisi di dokumen ini **diterjemahkan** (angka + perilaku) ke
  transformasi Direct2D, bukan copy-paste kode React/Motion.
  Tidak ada file `.tsx` situs yang disalin ke repo.
- Jika batch 13 memakai angka-angka di atas, cukup cantumkan atribusi
  satu baris di dokumen batch (mis. "animasi hover diadaptasi dari
  lucide-animated, MIT") — tidak ada kewajiban lain dari lisensi MIT
  selain menyertakan notice lisensi bila mendistribusikan ulang kode
  mereka (tidak dilakukan di sini).

## Lampiran: daftar fetch

Semua fetch 2026-12-19 lewat browser (bukan curl). Hasil per slug:

- ADA (22): play, pause, heart, settings, search, chevron-down,
  chevron-up, chevron-left, chevron-right, plus, x, check, history,
  moon, download, compass, folder-open, arrow-left, arrow-right,
  maximize, eye-off, grip-vertical.
- ADA nama lain (4): volume, login, logout, home.
- TIDAK ADA / 404 (25): shuffle, repeat, repeat-1, volume-2, volume-x,
  skip-back, skip-forward, house, library, music, share, trash-2,
  ellipsis, list-music, list-plus, quote, log-in, log-out,
  picture-in-picture-2, layout-list, panel-right-close, view-card,
  panel-collapse, heart-outline, heart-fill.
- Indeks verifikasi: `https://lucide-animated.com/llms-full.txt`
  ("Icons (469 total)"), dicek per nama dengan `browser.find`.
