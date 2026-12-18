# BUILD-W2 — Animasi hover Lucide asli, batch 13 Oasis (desktop)

- Worktree: `~/workspace/music-player-bywan-fix13-w2`, branch `fix13-w2`
- Base: batch 12 HEAD `8ba0798` (`music-player-bywan-fix12-merge`)
- Sumber definisi SATU-SATUNYA: `ICON-INVESTIGATION.md` (W1, commit
  `d9460cf`, branch `fix13-w1`) — disalin verbatim ke folder ini
  supaya batch 13 punya satu folder bukti yang utuh.
- Status: IMPLEMENTASI + BUILD SAJA. Tidak install ke laptop, tidak
  rebuild installer, tidak push GitHub. Kode header Lirik tidak
  disentuh (tugas W3 paralel).
- Atribusi lisensi: animasi hover diadaptasi dari **lucide-animated**
  (repo `pqoqubbw/icons`, lisensi **MIT**) — definisi diterjemahkan
  (angka + perilaku) ke transformasi Direct2D, bukan copy-paste kode
  React/Motion. Tidak ada file `.tsx` situs yang disalin ke repo.

## 1. Ringkasan

Hover micro-animation mengikuti definisi situs per ikon — keyframe,
durasi, dan spring PERSIS dari dokumen W1 (angka disalin, bukan
dikarang). Trigger = hover: mouse masuk → animasi jalan sekali (atau
menuju target + tahan, buat spring), mouse keluar → kembali normal.

| | Jumlah |
|---|---|
| Total ikon Oasis | 47 |
| Ikut situs 1:1 (hover) | 10 — play, heart, settings, search, 4× chevron, plus, moon, folder-open, compass |
| Ikut sebagian (bagian transform saja) | 1 — check |
| Adaptasi whole-mask (berlabel ADAPTASI, bukan "ikut situs") | 6 — download, arrow-left, arrow-right, log-in, log-out, maximize |
| Pertahankan batch 11 (klik), tanpa hover baru | 7 — shuffle, repeat, repeat-1, volume-x, heart-outline, heart-fill (+ play/heart sisi klik) |
| Diamkan (tanpa definisi / tidak portabel) | 23 — pause, x, history, eye-off, house, grip-vertical, skip-back, skip-forward, library, music, share, trash-2, ellipsis, list-music, list-plus, quote, picture-in-picture-2, layout-list, panel-right-close, view-card, panel-collapse, volume-2, + log-in/log-out tanpa permukaan (lihat §5) |

Dua keluarga, persis pola situs:

- **KEYFRAME** — jalan SEKALI selama durasi situs lalu kembali
  identitas: play, heart, search, 4× chevron, moon, folder-open,
  check, arrow-left/right, log-in/log-out. Mouse masih di atas
  sesudah selesai = diam (situs tidak loop, kecuali heart repeat 2).
- **SPRING** — menuju target lalu TAHAN selama hover: settings 180°,
  plus 180°, compass 360°, maximize scale 1,08, download y+2.
  Keluar hover = kembali normal SEKETIKA (snap — penyederhanaan
  jujur, lihat §7).

## 2. Arsitektur (di mana kodenya)

Semua angka situs hidup sebagai fungsi MURNI di `src/lib.rs` (bisa
dites unit tanpa window/Direct2D), state hover di `App`, gambar di
`draw.rs` — pola yang sama kayak animasi klik batch 11.

### 2a. Fungsi murni — `src/lib.rs`

| Fungsi | Baris | Isi |
|---|---|---|
| `HoverXform` (+ `IDENTITY`, `is_identity`) | 1569 | Satu frame hover: `dx`, `dy` (px), `rot_deg` (derajat, searah jarum jam, terhadap pusat bbox), `scale`, `opacity` |
| `hover_keyframes(times, values, t, ease_in_out)` | 1598 | Interpolasi antar keyframe; `ease_in_out` = tiap segmen easeInOutCubic (dipakai kalau situs menyebut ease "easeInOut": moon, folder-open); kalau tidak disebut = linear (asumsi yang didokumentasikan, §7) |
| `hover_spring(t_sec, stiffness, damping, mass)` | 1626 | Pegas underdamped ANALITIK 0→1 (solusi eksak, bukan integrasi numerik): `x(t) = 1 − e^(−ζωt)·(cos(ωd·t) + ζ/√(1−ζ²)·sin(ωd·t))`. Overshoot ikut ζ — itu perilaku spring situs, bukan bug. ζ≥1 = fallback `1 − e^(−ωt)` |
| `hover_spring_settle_ms(stiffness, damping, mass)` | 1650 | Waktu sampai pegas menetap dalam 1% dari target: `t = ln(100)/(ζω)`, dijepit [100, 3000] ms. Hasil hitung: settings 921, plus 614, compass 614, maximize 368, download 921 |
| `icon_hover_duration_ms(name)` | 1671 | Durasi hover per ikon; `None` = tidak ada definisi. Heart = 450×3 = 1350 (repeat 2 Motion = 2× ulang sesudah putaran pertama) |
| `is_spring_hover(name)` | 1695 | Pembeda keluarga spring vs keyframe |
| `icon_hover_xform(name, elapsed_ms, hovered)` | 1735 | Transform pada satu waktu; `None` = identitas / tidak ada animasi / keyframe selesai. Spring: `Some(target)` selama `hovered`, `None` kalau sudah tidak hovered |

Angka per ikon (verbatim W1 — situs size 28, px absolut, TIDAK
di-skala ke ukuran ikon Oasis):

- play: x `[0,-1,2,0]`, rot `[0,-10,0,0]`, 500 ms, times `[0,0.2,0.5,1]`.
- heart: scale `[1,1.08,1]`, 450 ms, repeat 2 (= 3 putaran).
- settings: rot 180 spring (stiffness 50, damping 10).
- search: x `[0,0,-3,0]`, y `[0,-4,0,0]`, 1000 ms (bounce 0.3 situs
  TIDAK terwakili — celah, §7).
- chevron-down/up/left/right: `[0,±2,0]`, 500 ms, times `[0,0.4,1]`.
- plus: rot 180 spring (100, 15).
- moon: rot `[0,-10,10,-5,5,0]`, 1200 ms, easeInOut.
- folder-open: rot `[0,-8,6,-4,0]`, 600 ms, easeInOut.
- compass: rot 360 spring (120, 15) — lingkaran luar simetris
  putar, jadi whole-mask praktis identik.
- check (SEBAGIAN): scale `[0.5,1]` + opacity `[0,1]`, 400 ms;
  bagian draw `pathLength` situs tidak bisa.
- download (ADAPTASI): y +2 spring (200, 10, mass 1); baki ikut
  turun — tidak sama persis dengan situs.
- arrow-left (ADAPTASI): x `[0,3,0]`, 400 ms; batang tidak
  memendek kayak morph situs. arrow-right cermin `[0,-3,0]`.
- log-in (ADAPTASI, situs "login"): x `[0,3,0]`, 400 ms; pintu
  ikut geser. log-out cermin `[0,-3,0]`.
- maximize (ADAPTASI): scale 1,08 spring (250, 25) ganti empat
  sudut menyebar.

### 2b. State — `src/app/mod.rs`, `src/app/actions.rs`

- Field `App.icon_hover: Vec<((&'static str, i32, i32), Instant)>`
  (`mod.rs:948`, init `mod.rs:1863`). Kunci per INSTANS tombol
  (nama spesifikasi, pusat x, pusat y — dibulatkan ke px), BUKAN
  per nama ikon: "search" di sidebar dan di kotak cari Home punya
  entri sendiri. Resize/scroll = kunci berubah = animasi mulai
  ulang dari 0 (restart, bukan bug).
- `icon_hover_xform_for(name, cx, cy, hovered)` (`actions.rs:4241`):
  mouse baru masuk → catat `Instant::now()`; masih hover → lanjut
  dari start yang sama (jangan re-start tiap frame); keluar →
  entri dihapus, ikon kembali normal. Reduced motion
  (`icon_anim_enabled`, gerbang yang sama kayak batch 11) =
  identitas tanpa entri. Ikon tanpa definisi = identitas tanpa
  entri (tidak ada overhead map buat 21 ikon diam itu).
- `icon_hover_animating()` (`actions.rs:4275`) + `icon_hover_prune()`
  (`actions.rs:4295`, grace 2 dtk sesudah durasi — entri yang
  ikonnya sudah tidak digambar lagi, mis. menu ditutup).
- `tick()` (`actions.rs:4728-4729`): prune + timer 16 ms selama ada
  hover yang masih jalan (pola hero/strip/vinyl/batch 11);
  selesai → balik 250 ms, idle tetap hemat. WM_MOUSEMOVE sudah
  invalidate tiap gerak mouse, jadi frame pertama hover tidak
  menunggu tick.

### 2c. Gambar — `src/app/draw.rs`

- `icon_at_rot(...)` (`draw.rs:630`): `icon_at` + rotasi whole-mask
  terhadap pusat bbox. Transform DIBANGUN dari transform yang
  sedang aktif (`GetTransform`): rotasi diterapkan DALAM ruang
  konten dulu, lalu transform aktif (geser titlebar / mini /
  fullscreen) — jadi benar di semua jalur draw. Transform aktif
  DIPULIHKAN sesudah gambar. `rot_deg` 0 = langsung `icon_at`
  (tanpa `SetTransform` — nol overhead buat ikon diam).
  `D2D1MakeRotateMatrix` angle = DERAJAT (sama kayak vinyl).
- `icon_hover_at(spec, name, cx, cy, size, c, sx, sy, opacity, hovered)`
  (`draw.rs:674`): `spec` = nama spesifikasi (biasanya = `name`,
  kecuali heart: spec `"heart"`, mask `"heart-fill"` /
  `"heart-outline"`). `hovered` dihitung pemanggil (`hov` buat
  konten, `hov_raw` buat titlebar). Transform hover DITAMBAH ke
  skala/opacity dasar — pop klik batch 11 (nav_scale, icon_pop)
  tetap jalan, hover menumpang di atasnya. Ikon tanpa definisi =
  `icon_at` biasa, nol perubahan visual maupun perilaku.
- Total 49 situs pemanggil `icon_hover_at` di `draw.rs` (helper
  pusat + situs langsung, §4).

## 3. Keputusan batch 11 vs situs (per ikon yang punya keduanya)

Situs TIDAK punya definisi transisi STATE apa pun (W1 §2.4) — jadi
tidak ada satu pun transisi state yang diganti. Yang ditambah
adalah animasi HOVER di samping animasi KLIK batch 11:

| Ikon | Klik (batch 11, TETAP) | Hover (situs, BARU) | Aturan gabung |
|---|---|---|---|
| play | Morph play↔pause 250 ms (`ICON_ANIM_PLAY_MS`) | Wiggle 500 ms, HANYA pas glyph "play" yang tampil | Klik MENANG: selama morph jalan, hover tidak menumpang (dua transform sekaligus = goyang dobel). Sesudah morph selesai, hover boleh jalan |
| pause (pasangan play) | Morph yang sama | TIDAK ADA (stagger dua rect situs tidak portabel) | Tombol transport diam pas menampilkan "pause" |
| heart / heart-fill / heart-outline | Pop 300 ms + tukar glyph di puncak (`ICON_ANIM_HEART_MS`) | Pulse scale 1→1.08, 450 ms ×3 | Klik MENANG, sama kayak play. Spec "heart" berlaku buat kedua glyph (situs tidak punya definisi toggle isi outline↔fill) |
| shuffle / repeat / repeat-1 | Flip mode 220 ms (`ICON_ANIM_MODE_MS`) | TIDAK ADA di situs | Pertahankan batch 11, diam soal hover |
| volume-x / volume-2 | (tidak ada animasi klik khusus) | TIDAK ADA (situs "volume" glyph-nya beda) | Diamkan — lihat §6 pertanyaan 1 |
| nav (Home/Browse/Library/History) | Pop nav 250 ms (`ICON_ANIM_NAV_MS`) | Compass putar 360 spring; house/library/history diam | Hover MENUMPANG di atas pop nav (skala dikali: `nav_scale × hover_scale`) — bukan klik-menang, karena pop nav cuma jalan pas tab BERGANTI, sementara hover jalan kapan saja; keduanya tidak pernah bentrok secara visual (pop = skala, hover compass = rotasi) |
| mode (icon_btn_mode) | Flip 220 ms | TIDAK ADA | Tidak disentuh |

## 4. Tabel per ikon — definisi, implementasi, keputusan

"File:baris" menunjuk situs pemanggil `icon_hover_at` / helper yang
mewariskannya. Helper pusat: `icon_btn` (semua tombol ikon polos),
`icon_btn_play`, `icon_btn_heart`, `pill_btn`, `glyph_btn` (→
`icon_btn`). Ikon yang cuma lewat helper pusat TIDAK diulang per
situs di tabel — cukup baris helpernya.

### 4a. Ikut situs 1:1 (10 ikon)

| Ikon | Definisi situs (W1) | Implementasi |
|---|---|---|
| play | Wiggle x `[0,-1,2,0]` + rot `[0,-10,0,0]`, 500 ms, times `[0,0.2,0.5,1]` | `lib.rs:1735` (cabang play) + `draw.rs` `icon_btn_play` (else-branch, glyph "play") + `icon_btn` + `pill_btn` (pill "Play"/"Putar semua") + menu lagu (`draw_detail_menu` acts loop) |
| heart | Scale `[1,1.08,1]`, 450 ms, repeat 2 (= 3 putaran, 1350 ms) | `lib.rs:1735` (cabang heart) + `draw.rs` `icon_btn_heart` (else-branch, spec "heart" buat heart-fill/heart-outline) + nav baris Library + kartu Liked + menu lagu |
| settings | Rot 180 spring (50, 10), menetap 921 ms | `lib.rs:1735` + `draw.rs` titlebar gear (hov_raw, koordinat window) |
| search | x `[0,0,-3,0]`, y `[0,-4,0,0]`, 1000 ms | `lib.rs:1735` + `draw.rs` `icon_btn` + kotak cari sidebar + kotak cari Home + tombol "Cari" (2 situs) + kotak cari Lokal + kotak cari lirik + pill "Cari lirik manual" (via `pill_btn`) |
| chevron-down | y `[0,2,0]`, 500 ms, times `[0,0.4,1]` | `lib.rs:1735` + `draw.rs` `icon_btn` + pill slide strip + dropdown Settings (Theme/Timeline/Quality) + dropdown terjemahan + dropdown mode fullscreen + header antrean + lirik next |
| chevron-up | y `[0,-2,0]`, 500 ms | `lib.rs:1735` + lirik prev |
| chevron-left | x `[0,-2,0]`, 500 ms | `lib.rs:1735` + pill slide strip + strip tab NP |
| chevron-right | x `[0,2,0]`, 500 ms | `lib.rs:1735` + pill slide strip + toggle ciut antrean + 2× strip tab rail |
| plus | Rot 180 spring (100, 15), menetap 614 ms | `lib.rs:1735` + `draw.rs` `icon_btn` + baris "Playlist" sidebar (ciut + lebar) + "Playlist baru" (add menu) + menu "+ Library" + menu playlist + tombol "Tambah file" Lokal + tombol "+" baris antrean (cabang tidak-lifted, via `icon_btn`) |
| moon | Rot `[0,-10,10,-5,5,0]`, 1200 ms, easeInOut | `lib.rs:1735` + panel sleep timer + menu "Sleep timer" |
| folder-open | Rot `[0,-8,6,-4,0]`, 600 ms, easeInOut | `lib.rs:1735` + baris "Lokal" Library + kotak folder Lokal + tombol "Buka folder" |
| compass | Rot 360 spring (120, 15), menetap 614 ms | `lib.rs:1735` + nav "Browse" (ciut + lebar, menumpang `nav_scale`) |

### 4b. Ikut sebagian (1 ikon)

| Ikon | Definisi situs | Yang diimplementasikan | Yang TIDAK bisa |
|---|---|---|---|
| check | Scale `[0.5,1]` + opacity `[0,1]` + `pathLength` draw, 400 ms | Pop scale 0.5→1 + fade 0→1, 400 ms, easeInOutCubic | Bagian draw `pathLength` (mask tunggal tidak punya path). Label di kode: "SEBAGIAN situs" di tiap situs |

Situs check: menu timeline, menu theme, menu quality, baris
Settings, menu terjemahan, menu output audio, dropdown mode NP,
pill "Simpan" (via `pill_btn`).

### 4c. Adaptasi whole-mask (6 ikon — BUKAN "ikut situs")

| Ikon | Definisi situs | Adaptasi Oasis | Alasan / perbedaan |
|---|---|---|---|
| download | Panah saja y 0→2 spring (200, 10, mass 1); baki statis | Geser y +2 whole-mask (spring sama, tahan 921 ms) | Baki ikut turun 2px — tidak sama persis. Alternatif "diamkan" ditolak: geser 2px sehalus ini tidak merusak makna ikon; dilabel ADAPTASI di kode + laporan |
| arrow-left | Kepala `translateX [0,3,0]` + batang MORPH `d` memendek, 400 ms | Geser x `[0,3,0]` whole-mask, 400 ms | Batang tidak memendek (morph `d` tidak bisa di mask). Dipakai: nav kembali titlebar, pill "Kembali" (builder/playlist/fullscreen) |
| arrow-right | Cermin arrow-left (`translateX [0,-3,0]`) | Geser x `[0,-3,0]` whole-mask, 400 ms | Sama kayak arrow-left. Dipakai: nav maju titlebar |
| log-in | Panah+batang `[0,3,0]`, 400 ms; pintu statis (situs "login") | Geser x `[0,3,0]` whole-mask, 400 ms | Pintu ikut geser. Implementasi + tes ADA di `lib.rs`, tapi TIDAK ADA permukaan live: tombol Login/Logout desktop adalah pill TEKS (Settings > Account, `draw.rs` ACCOUNT) — lihat §5 |
| log-out | Cermin login (`[0,-3,0]`, situs "logout") | Geser x `[0,-3,0]` whole-mask, 400 ms | Sama kayak log-in |
| maximize | Empat sudut translate keluar (±2px), spring (250, 25) | Scale 1,08 spring (250, 25), tahan 368 ms | Menyebar seragam ganti empat sudut menyebar. Dipakai: tombol fullscreen via `glyph_btn` → `icon_btn` (player bar, mini, fullscreen) |

### 4d. Pertahankan batch 11 / diamkan — tanpa definisi situs (21 ikon)

| Ikon | Bukti ketiadaan (W1) | Keputusan |
|---|---|---|
| shuffle | 404 `/r/shuffle.json`; tidak ada di indeks 469 | Pertahankan batch 11 (flip klik mode 220 ms). Tanpa hover |
| repeat | 404; "repeat" cuma keyword di `redo`/`undo-dot` | Pertahankan batch 11. Tanpa hover |
| repeat-1 | 404; tidak ada di indeks | Pertahankan batch 11 (ikon repeat-1 sendiri). Tanpa hover |
| volume-x | 404; indeks cuma punya `volume` | Diamkan. Tanpa hover |
| heart-outline | 404; indeks cuma punya `heart` | Pertahankan batch 11 (pop klik + tukar glyph). Hover pulse ikut spec "heart" (§3) |
| heart-fill | 404; sama | Sama kayak heart-outline |
| skip-back | 404; tidak ada di indeks | Diamkan. `rewind` tidak diverifikasi sebagai pengganti — jangan nebak |
| skip-forward | 404; tidak ada di indeks | Diamkan |
| library | 404; "library" cuma di teks prosa indeks | Diamkan (nav + menu "Add to playlist") |
| music | 404; "music" cuma keyword | Diamkan (fallback cover, menu "Lihat artis") |
| share | 404; "share" cuma keyword di `external-link`/`upload` | Diamkan |
| trash-2 | 404; "trash" cuma keyword di `shredder` | Diamkan |
| ellipsis | 404; tidak ada di indeks | Diamkan |
| list-music | 404; tidak ada entri `list-` di indeks | Diamkan |
| list-plus | 404; sama | Diamkan |
| quote | 404; tidak ada di indeks | Diamkan |
| picture-in-picture-2 | 404; tidak ada `picture-in-picture` di indeks | Diamkan (tombol mini player) |
| layout-list | 404; tidak ada di indeks | Diamkan |
| panel-right-close | 404; indeks cuma punya `panel-left-close`, `panel-left-open`, `panel-right-open` | Diamkan. Jangan pakai `panel-right-open` — itu state berlawanan |
| view-card | 404; tidak ada entri `view-` | Diamkan. CUSTOM persis mock `OASIS-REFIX.svg`, bukan Lucide |
| panel-collapse | 404; tidak ada di indeks | Diamkan. CUSTOM persis mock, bukan Lucide |

### 4e. Tidak portabel 1:1 — diamkan (6 ikon)

| Ikon | Definisi situs | Alasan diam (bukan adaptasi) |
|---|---|---|
| pause | Dua rect stagger y bergantian, 500 ms | Pendekatan whole-mask (geser y seluruh ikon) tidak sama dengan stagger situs — dan akan bentrok dengan morph klik play↔pause batch 11 yang sudah jalan di tombol yang sama |
| x | Dua path di-draw ulang (`pathLength` [0,1], delay 0,2) | `pathLength` tidak ada di mask; fade whole-mask bukan draw — jangan klaim "ikut situs" |
| history | Tiga rotasi beda poros (panah −50° spring, jarum jam −360°, jarum menit −45°) | Whole-mask rotate akan memutar lingkaran jam juga — bukan animasi situs |
| eye-off | Garis coret saja di-draw (`pathLength` [0,2], 600 ms); mata statis | `pathLength`/`pathOffset` tidak ada di mask |
| house (= `home` situs) | Pintu saja di-draw (`pathLength` [0,1], 600 ms); atap statis | Hanya pintu yang di-draw — tidak portabel |
| grip-vertical | 6 dot stagger opacity/scale per-dot, 1 dtk | Stagger per-dot tidak bisa di mask; DAN grip adalah handle drag — animasi hover berisiko mengganggu affordance drag. Diputuskan diamkan (bukan pulse) |

## 5. Yang sengaja TIDAK disentuh / tidak ter-cover

- **Kode header Lirik** — tugas W3 paralel; nol sentuhan (grep:
  tidak ada perubahan di luar `src/lib.rs`, `src/app/mod.rs`,
  `src/app/actions.rs`, `src/app/draw.rs` + folder docs ini).
- **Ikon custom** `view-card`, `panel-collapse` — bukan Lucide,
  diamkan (§4d).
- **`mic-vocal`** — tidak dipakai di Oasis (W1 §1d); tidak
  diimplementasikan.
- **Flyout tray** (`src/app/flyout.rs`, jendela terpisah) — tombol
  heart/skip di sana pakai `ctrl_btn` sendiri, bukan helper draw
  utama; hover TIDAK di-wire ke sana. Butuh state hover terpisah
  per jendela — di luar cakupan batch ini, dicatat sebagai celah
  (§7).
- **Plus baris antrean saat drag (`lifted`)** — `draw.rs` satu-satunya
  `self.icon("plus")` yang tersisa: baris sedang terangkat, kontrol
  sengaja inert (tanpa hit) selama drag. Menganimasikan kontrol
  inert = menyesatkan — sengaja tidak di-wire.
- **log-in / log-out tanpa permukaan live** — definisi + tes ada di
  `lib.rs`, tapi desktop tidak pernah menggambar mask itu: tombol
  Login/Logout adalah pill teks di Settings > Account, dan
  `auth_icon()` (lib.rs:357) tidak dipakai jalur draw mana pun.
  Hover akan aktif otomatis kalau UI nanti menggambar ikon itu
  (mis. `pill_btn` dengan `Some("log-in")`). Bukan bug — dicatat
  supaya tidak dikira "sudah kelihatan di login".
- **volume-2 ↔ volume-x** — tidak ada desain swap (butuh dua mask +
  fade ber-delay, pola situs `volume` tapi glyph beda). Bukan
  "ikut situs". Lihat §6 pertanyaan 1.

## 6. Bukti tes / build

### Tes — `cargo test` (worktree fix13-w2, 2026-12-19)

| Target | Baseline batch 12 | Sesudah W2 | Keterangan |
|---|---|---|---|
| lib | 172 lulus + 1 ignored | **180 lulus + 1 ignored** | +8 tes hover baru |
| helper | 3 lulus | 3 lulus | tidak berubah |
| core (`tests/core.rs`) | 40 lulus | 40 lulus | tidak berubah |
| **Gagal** | 0 | **0** | |

8 tes baru (`src/lib.rs`, modul `contrast_tests`):

- `hover_spring_mulai_0_menetap_1_dan_waktu_menetap` — spring
  0→1 + waktu menetap hitung (921/614/614/368/921) + overshoot
  download ~30% di puncak pertama.
- `hover_keyframes_play_wiggle_verbatim_w1` — play x/rot di
  t=100/250 ms + kembali normal di 500 ms.
- `hover_chevron_empat_arah_dua_px` — ±2px di t=200 ms, kembali
  di 500 ms.
- `hover_heart_tiga_putaran_scale_108` — scale 1,08 di tengah
  tiap putaran (3×), selesai 1350 ms.
- `hover_spring_settings_180_tahan_selama_hover` — rot ≈180 di
  921 ms, TAHAN di 5000 ms kalau masih hovered, None kalau tidak.
- `hover_search_moon_folder_check_verbatim_w1` — search
  (−1,5, −2) di 500 ms; moon rot +2,5 di 600 ms; folder-open
  rot +6 di 300 ms; check scale/opacity 0,5→1.
- `hover_adaptasi_terlabel_bukan_klaim_situs` — download y≈2 di
  921 ms; arrow/log-in/log-out ±3 di 200 ms; maximize scale
  1,08 di 368 ms; compass rot ≈360 di 614 ms.
- `hover_tanpa_definisi_tidak_ada_animasi` — 28 nama (pause, x,
  history, eye-off, house, grip-vertical, shuffle, repeat,
  repeat-1, volume-2, volume-x, skip-back/forward, library,
  music, share, trash-2, ellipsis, list-music, list-plus, quote,
  picture-in-picture-2, layout-list, panel-right-close,
  view-card, panel-collapse, heart-outline, heart-fill) =
  `None` semua.

### Build — release gnullvm

- Perintah: `cargo build --release --target x86_64-pc-windows-gnullvm --bin Oasis`
- Hasil: `target/x86_64-pc-windows-gnullvm/release/Oasis.exe`,
  4.420.608 byte, SHA-256
  `54c4c45af8061120d67dafa53dffbd1780f2aadea60f9ac66bf9f5b330390b2e`
  (waktu build pertama 2 mnt 53 dtk). Catatan jujur: dua build
  berurutan dari source yang sama menghasilkan SHA berbeda —
  PE header Windows menyimpan timestamp build; ukuran byte
  identik (4.420.608). Jadi SHA di atas = build terakhir,
  bukan sidik jari source.
- Warning: 5 (1 lib + 4 bin), SEMUANYA pre-existing batch 12
  (`romanize.rs:10` unreachable pattern, `mod.rs:2776`
  parentheses, `actions.rs:1492` assigned-never-read,
  `mod.rs:63` `search_pill_w` never used, `mod.rs:296`
  `SearchPill` never constructed) — nol warning dari kode baru.
- `rustfmt --check` (4 file eksplisit, tanpa `cargo fmt`):
  8 hunk di kode baru diperbaiki MANUAL (bukan `cargo fmt` —
  aturan: jangan fmt tanpa `--check` + daftar file eksplisit;
  `rustfmt` pada crate root ikut menelan seluruh module tree).
  Sisa hunk = drift fmt pre-existing di luar diff saya
  (dicek via `git diff`: tidak satu pun menyentuh baris baru
  saya).

### Grep bukti (definisi + trigger terpasang)

- `icon_hover_xform` / `icon_hover_duration_ms` di `src/lib.rs`
  (17 ikon bernama, 28 nama = None).
- 49 situs pemanggil `icon_hover_at` di `src/app/draw.rs`
  (grep `-c`).
- Trigger hover: tiap situs meneruskan `self.hov(r)` /
  `self.hov_raw(r)` (titlebar) sebagai argumen `hovered`.
- Satu-satunya `self.icon("plus")` yang tersisa di `draw.rs`
  adalah cabang drag-lifted (§5) — semua situs ikon beranimasi
  lain sudah lewat `icon_hover_at`.
- `git diff --stat`: 4 file, +1093/−63
  (`src/lib.rs` +485, `src/app/draw.rs` +569/−63,
  `src/app/actions.rs` +91, `src/app/mod.rs` +11) +
  folder `docs/batch56-fix13/` baru (laporan ini, salinan
  `ICON-INVESTIGATION.md`, 2 mock PNG, generator mock).

### Mock frame (bukan render asli)

Wine TIDAK ada di VM — tidak ada klaim hasil render Direct2D.
Bukti visual berupa 2 contact sheet MOCK di folder ini
(generator `make-hover-mock.py`, bisa diulang):

- `mock-hover-keyframes.png` (806×1312) — play, heart, search,
  chevron-down, moon, folder-open, check, arrow-left, masing-masing
  3–4 waktu animasi.
- `mock-hover-springs.png` (806×862) — settings, plus, compass,
  download, maximize, masing-masing 3 waktu (tengah + menetap).

Keduanya berlabel MOCK di gambarnya. Mask alpha ASLI
`assets/icons/icon-*.alpha` (96×96), matematika Python-nya
cerminan 1:1 dari `src/lib.rs` (keyframe + spring analitik +
durasi yang sama — nilai label diverifikasi melawan fungsi
itu, mis. settings t=300 → rot 137,1°; t=600 → 187,6°
overshoot; compass t=300 → 363,7°). Penyajian: ikon dirender
4× (112px dari 28px situs); geser dx/dy ikut diskala 4× supaya
proporsional dan kelihatan (di app, 2px pada ikon 20px = 10%;
di mock, 8px pada 112px = 7% — sama kayak situs 2px/28px);
derajat putar dan skala TIDAK diskala (sama persis dengan
kode). Garis salib tipis = pusat bbox (pusat rotasi).

## 7. Celah jujur (yang belum terbukti / disederhanakan)

1. **Tidak ada bukti render live.** Animasi belum pernah
   terlihat di layar — Wine tidak ada di VM, tidak install ke
   laptop (sesuai tugas). Mock membuktikan MATEMATIKA
   transformnya, bukan gambar Direct2D-nya. Yang butuh
   verifikasi Mr Wan di laptop: wiggle play, pulse heart,
   putar gear, goyang moon, dan apakah timer 16 ms terasa
   mulus / tidak menambah churn redraw.
2. **Keluar hover = snap, bukan spring-back.** Situs
   menganimasikan balik ke normal lewat spring yang sama;
   Oasis langsung kembali identitas. Dampak nyata: kecil —
   rotate 180°/360° (settings/plus/compass) nyaris tak
   kelihatan karena glyph simetris; translate ±2–3px dan scale
   1,08 cuma lompat 2px kalau mouse pergi TEPAT di tengah
   animasi (animasi cuma 0,4–0,9 dtk, jadi jarang). Kalau mau
   setia penuh, perlu state "leaving" + spring balik — itu
   keputusan lanjutan, bukan bagian batch ini.
3. **Easing keyframe = linear (asumsi).** Dokumen W1 tidak
   menyebut easing buat play/chevron/search/arrow/log-in-out —
   saya pakai linear antar keyframe dan mendokumentasikannya
   sebagai asumsi. Moon/folder-open pakai easeInOutCubic
   (disebut situs). Check pakai easeInOutCubic (asumsi juga).
4. **Search `bounce: 0.3` tidak terwakili.** Parameter bounce
   situs tidak punya padanan di evaluator keyframe saya —
   search jalan linear. Dampak: lompatan search sedikit lebih
   kaku dari situs.
5. **Heart `repeat: 2` = 3 putaran (1,35 dtk).** Ini semantik
   Motion (repeat N = N pengulangan sesudah putaran pertama).
   Kalau yang dimaksud situs adalah 2 putaran total (0,9 dtk),
   durasi saya kepanjangan 450 ms — perlu konfirmasi dari
   perilaku situs, bukan dari dokumen (dokumen cuma menulis
   `repeat: 2`).
6. **Waktu menetap spring = amplop 1% (turunan).** Situs tidak
   menyebut durasi buat spring — saya turunkan dari
   `ln(100)/(ζω)`. Nilai 921/614/368 ms adalah definisi kerja
   saya, bukan angka situs. Overshoot ikut: settings lewat
   180° sampai ~187,6° di t=600 ms sebelum menetap (terlihat
   di mock) — itu perilaku spring yang benar, tapi gear 180°
   nyaris simetris jadi putarannya tetap halus-halus saja.
7. **Check di baris aktif = hilang sesaat.** Check cuma
   digambar kalau barisnya AKTIF; hover di baris aktif
   menjalankan pop dari scale 0,5 + opacity 0 — centang
   menghilang lalu tumbuh lagi (sesuai definisi situs, tapi
   bisa terbaca kedip). Kalau mengganggu, opsinya: check
   tidak ikut hover (diamkan) — perlu putusan.
8. **Flyout tray tidak ikut.** Tombol heart/skip di jendela
   tray tetap statis (§5).
9. **Kunci hover = (nama, cx, cy) dibulatkan.** Resize/scroll
   mengubah kunci → animasi restart dari 0. Dua instans di
   posisi yang sama persis tidak mungkin (itu tombol yang sama).
10. **Ukuran geser absolut (px verbatim).** 2px di ikon 16px
    (search sidebar) relatif lebih besar dari 2px di ikon
    28px situs. Saya pilih verbatim sesuai perintah ("salin
    angkanya, jangan karang") — kalau di laptop terasa
    kebesaran di ikon kecil, opsinya skala proporsional
    `size/28`.

## 8. Pertanyaan terbuka (perlu putusan, bukan saya yang karang)

1. **Volume mute toggle** — pola swap dua glyph + fade
   ber-delay 0.1/0.2 dari situs `volume` (satu-satunya pola
   transisi state di situs) bisa dicontoh POLANYA buat
   `volume-2` ↔ `volume-x`, tapi itu desain baru Oasis, bukan
   adopsi definisi. Perlu ACC terpisah sebelum dibangun.
2. **Snap vs spring-back pas keluar hover** (§7.2) — terima
   snap, atau bangun animasi "leave"?
3. **Check di baris aktif** (§7.7) — pertahankan pop situs,
   atau diamkan check supaya tidak kedip?
4. **Heart repeat** (§7.5) — 3 putaran (1,35 dtk) atau
   2 putaran (0,9 dtk)?
5. **Grip-vertical** — tetap diamkan, atau pulse whole-mask
   1 dtk (W1 memberi opsi pulse)? Saya putuskan diamkan karena
   handle drag; kalau mau pulse, itu satu baris.
6. **log-in/log-out** — tombol Login/Logout tetap pill teks,
   atau digambar ikonnya (baru hover-nya kelihatan)?

## 9. Perubahan file

- `src/lib.rs` — `HoverXform`, `hover_keyframes`,
  `hover_spring`, `hover_spring_settle_ms`,
  `icon_hover_duration_ms`, `is_spring_hover`,
  `icon_hover_xform` + 8 tes unit.
- `src/app/mod.rs` — field `App.icon_hover` + init.
- `src/app/actions.rs` — `icon_hover_xform_for`,
  `icon_hover_animating`, `icon_hover_prune`, wiring `tick()`.
- `src/app/draw.rs` — `icon_at_rot`, `icon_hover_at`,
  wiring 49 situs (helper pusat + situs langsung).
- `docs/batch56-fix13/BUILD-W2.md` (laporan ini),
  `ICON-INVESTIGATION.md` (salinan W1),
  `mock-hover-keyframes.png`, `mock-hover-springs.png`,
  `make-hover-mock.py` (generator mock, bisa diulang).

Tidak disentuh: main repo, `stash@{0}`, worktree lain, branch
`lyrics-engines`, kode header Lirik, installer, GitHub.
