# BUILD-W1 — Drag feel antrean + playlist (video Nomad)

**Branch:** `fix11-w1` (dari `batch10-merge` = 0c63063) · **Worktree:**
`~/workspace/music-player-bywan-fix11-w1` · **Versi tetap 0.1.56**
**Referensi:** Talk [2162] #PROGRAMMING 2026-12-17 ~23:21 WIB, video Nomad
"NAV MODULES - DRAG TO REORDER" (`~/workspace/drag-video-2026-12-17.mp4`,
19,2 dtk, 342x400, 30fps) + 38 frame di `~/workspace/drag-video-frames/`.
**Log build lengkap:** `run-fix11-w1.log` (termasuk satu build Windows yang
GAGAL dulu — lihat §7).

## 1. Investigasi — video frame-per-frame (38 frame, 2 fps)

Semua 38 frame ditonton. f_037–f_038 BUKAN drag — screenshot chat Talk
(MSI Nomad 113+d, hash 55b3579f); video beralih ke chat di ~1,5 dtk terakhir.
Drag-nya sendiri f_001–f_036: 2–3 gesture, semuanya menyeret **Dashboard**,
berakhir kembali di #2.

| Frame | Yang terlihat |
|---|---|
| f_001 | Keadaan awal: 11 modul, semua toggle amber nyala, Dashboard #2. |
| f_002 | Kursor di grip ≡ Dashboard, belum ada outline. |
| f_003 | Mousedown: outline amber muncul di Dashboard (masih di slot #2). |
| f_004 | Drag ke bawah, Dashboard #5, garis putus DI ATAS baris (satu pitch di atas angka — lihat catatan lag garis). |
| f_005 | Dashboard #8, garis DI BAWAH baris (= tepi atas slot Islamic #9). |
| f_006 | Drag balik ke atas, Dashboard #4, garis di atas; Shelf tersembunyi di balik baris terangkat. |
| f_007 | Dashboard #3, garis di atas. |
| f_008 | Dashboard #8 lagi, garis di atas (menembus baris Health #7). |
| f_009 | Dashboard #4, garis di atas. |
| f_010 | Dashboard #2, garis di bawah (= tepi atas ToDo #3). |
| f_011 | Dashboard #1, garis di atas (tepi atas list). |
| f_012 | Dashboard #2, garis di bawah. |
| f_013 | Dashboard #10, TIDAK ADA garis kelihatan; System tersembunyi di balik baris. |
| f_014 | Dashboard hilang dari viewport (diduga drop di ujung #12, di bawah lipatan); garis putus di bawah Time #11 = batas akhir list. |
| f_015 | Gesture baru, Dashboard #7, garis di bawah; list sedikit ter-scroll (Time #12 mengintip). |
| f_016 | Dashboard #2, garis di bawah. |
| f_017 | Dashboard #1 di paling atas, menimpa teks header; garis di bawah (= tepi atas Home #2). |
| f_018 | Dashboard #4, garis di bawah. |
| f_019 | Dashboard #8, garis di bawah; Health tersembunyi di balik baris. |
| f_020 | Dashboard #3, garis di atas; Cuaca tersembunyi. |
| f_021 | Dashboard #1, TIDAK ADA garis (baris duduk pas di slotnya). |
| f_022 | Dashboard #2, garis di bawah; ToDo tersembunyi sebagian. |
| f_023 | Dashboard #2, garis di atas. |
| f_024 | Dashboard #1, tidak ada garis. |
| f_025 | Dashboard #4, garis di bawah. |
| f_026 | Dashboard #4, garis di atas; celah kosong di bawah baris (Shelf tersembunyi). |
| f_027–f_029 | Dashboard #2, garis di bawah (f_028 ≈ f_029, gerakan kecil). |
| f_030 | Dashboard #1, tidak ada garis. |
| f_031 | Dashboard #1, garis di atas (baris ditarik sedikit ke atas melewati slot). |
| f_032 | Dashboard #2, tidak ada garis (duduk pas di slot). |
| f_033 | LEPAS: Dashboard #2 tanpa outline/garis, kursor menjauh. |
| f_034–f_036 | Settled, Dashboard #2, urutan kembali seperti awal. |

**Sintesis feel (yang ditiru):**

1. **Baris terangkat** — outline amber rounded ~2px, bg sedikit lebih terang,
   digambar DI ATAS baris lain (menimpa tetangga), mengikuti kursor dengan
   grab offset tetap. Kontrol baris (ikon, #N, toggle) ikut sebagai satu unit.
2. **Garis putus-putus amber** — selebar baris (inset sama), di batas slot
   tujuan, update live. Kadang di atas, kadang di bawah baris terangkat —
   konsisten dengan "tepi atas slot tujuan" + baris visual yang tidak selalu
   pas di slotnya. **Anomali:** f_004 dan f_006 garisnya satu pitch DI ATAS
   angka yang ditampilkan baris. Penjelasan paling masuk akal: garis
   menganimasi/mengejar targetnya (lag) sementara angka ikut tengah baris.
   Implementasi W1 menyamakan garis + angka dari SATU target yang sama, jadi
   selisih itu tidak akan muncul di Oasis — perbedaan disengaja, perlu
   verdict live (§8).
3. **Garis hilang saat baris duduk pas di slotnya** (f_021, f_024, f_030,
   f_032) — konsisten dengan garis yang digambar DI BAWAH baris terangkat
   sehingga tertutup baris itu sendiri. W1 meniru persis: garis digambar
   dulu, baris terangkat sesudahnya.
4. **Nomor #N update live** mengikuti posisi drop yang akan terjadi,
   termasuk di baris terangkat.
5. **Baris lain bergeser membuka celah** satu pitch, tanpa lompat; baris yang
   slotnya ditempati visual baris terangkat tampak "tersembunyi" di baliknya.
6. **Toggle tetap amber/nyala** selama drag. **Drag mulai dari grip ≡ kiri.**
7. List sempat ter-scroll sedikit (f_015) — auto-scroll tepi TIDAK
   diimplementasi W1 (lihat §8).
8. Sedikit miring di beberapa frame (f_013/f_015/f_019) — kemungkinan besar
   artefak perspektif rekaman, BUKAN rotasi UI; tidak diimplementasi.

## 2. Investigasi — kode drag sekarang (batch 10) vs yang kurang

**Sudah ada (mekanisme, tidak diubah perilakunya):**

- `queue_drag` / `pl_drag` + `commit_drag` (`src/app/actions.rs`):
  pindah SEKALI pas lepas via `queue.move_to(from, to)` /
  `Playlist::move_track`, lalu `save_settings`.
- `update_drag_target`: tujuan dari posisi mouse + `drag_geom_queue`
  `(top, pitch, first_visible)` / `drag_geom_pl` `(top, ROW_H)`.
- Grip 6-titik: antrean di KIRI (zona `row.left..+28`, `draw.rs` ~draw_np_queue),
  playlist di KANAN (`song_row`, `slots.drag_cx`, zona `r.right-48..r.right-12`).
- Klik baris = play (`QueueJump` / `PlRow`); drag cuma mulai dari grip.
- Infra animasi: timer `TIMER_TICK` 250ms idle / 16ms selama animasi
  (hero/vinyl/strip, `tick()` di `actions.rs`); `self.drag.is_some()`
  sudah memicu `InvalidateRect` tiap tick; `WM_MOUSEMOVE` invalidate tiap
  gerakan. Dipakai ulang — tidak ada busy-loop, tidak ada timer baru.

**Yang kurang (feel) — semua dikerjakan W1:**

| # | Video | Kode batch 10 |
|---|---|---|
| a | Baris terangkat ikut kursor | Baris tetap di slotnya selama drag |
| b | Outline amber rounded | Tidak ada outline |
| c | Garis PUTUS-PUTUS amber di posisi drop | Garis TURQ SOLID 2px di atas baris tujuan (`draw.rs` indikator lama) — diganti |
| d | Baris lain geser halus membuka celah | Baris lain diam; cuma garis yang pindah |
| e | Target dari tengah baris | Target dari posisi kursor mentah (`floor((y-top)/row_h)`) |
| f | Redraw mulus selama drag | Timer tetap 250ms saat idle (4 fps) kalau tidak ada animasi lain; cuma mousemove yang invalidate |

## 3. Yang diubah

**Warna amber — pilihan yang dicatat:** outline + garis pakai token **`SAND()`**
(pasir Oasis), bukan konstanta baru. Di theme gelap SAND = (0.949, 0.753, 0.471)
= **#F2C078**, sekeluarga sama kuning/amber outline + toggle video Nomad
(~#F5B83D); di theme Pasir terang SAND lebih gelap (0.725, 0.478, 0.118)
supaya tetap kontras di bg terang. TURQ ditolak buat outline/garis — sudah
dipakai buat hover/penanda aktif (garis lama TURQ justru yang diganti).
Amber mentah #FBBF24 ditolak — konstanta baru di luar token, tidak ikut theme.

**`src/lib.rs` — 5 helper geometri murni + komentar (92 baris):**
`drag_target(center_y, list_top, pitch, first, count)` — target dari TENGAH
baris terangkat (berubah pas tengah melewati batas antar slot; diam = `from`);
`drag_row_shift(index, from, target, pitch)` — geser target baris non-drag
(±1 pitch buat baris di antara asal–tujuan, 0 buat yang lain);
`drag_drop_line_y(list_top, pitch, target)` — y garis = tepi atas slot tujuan
(di ujung akhir jatuh di bawah baris terakhir, kayak f_014);
`drag_lift_top(cursor_y, grab_dy, list_top, list_bottom, row_h)` — tepi atas
baris terangkat, dijepit boleh menjorok setengah baris (kayak f_017/f_031);
`drag_anim_step(current, target, dt_ms)` — dekati target eksponensial
(tau ~70ms → ~140ms ke ~85% jarak, sama kayak "drag row geser 140ms" APK v33),
jepret pas < 0,5px.

**`src/app/mod.rs` — state baru (18 baris):** `drag_grab_dy` (jarak kursor dari
tepi atas baris pas mousedown), `drag_lift_top`, `drag_row_cur: Vec<f32>`
(geser-y kini tiap baris), `drag_line_y: Option<f32>` (y kini garis drop),
`drag_anim_last: Option<Instant>`; init di konstruktor.

**`src/app/actions.rs` (+144 baris):**
- `drag_start(n, row_top)` (baru): catat grab offset + reset animasi; dipanggil
  dari arm `QueueDrag` / `PlDrag` di `on_action`.
- `update_drag_target` (ditulis ulang): target dari TENGAH baris terangkat
  (`center = y - grab_dy + pitch/2`), simpan `drag_lift_top` + snap awal
  `drag_line_y`. Perilaku lama (kursor mentah) dipertahankan buat grip yang
  dipegang di tengah; bedanya cuma kalau grip dipegang di tepi atas/bawah
  (dulu bisa meleset satu baris).
- `commit_drag`: reset state animasi (`drag_row_cur.clear()`,
  `drag_line_y = None`).
- `tick()`: blok animasi drag — `drag_row_cur` + `drag_line_y` mengejar
  target lewat `drag_anim_step`; `drag_animating` masuk kondisi timer 16ms
  (balik 250ms sesudah settle).
- `strip_drag_end`: guard — lepas drag strip di atas grip antrean/playlist
  JANGAN mulai drag reorder (sebelumnya `queue_drag`/`pl_drag` bisa nyangkut
  tanpa capture karena `app.drag` habis itu dibersihkan; baris terangkat bakal
  macet — sekarang grip di-exclude dari re-dispatch klik).

**`src/app/draw.rs` (+553/−~150 baris):**
- `drag_outline(r, rad)` (baru): rounded rect stroke SAND 2px.
- `dashed_line(x0, x1, y)` (baru): segmen 12px + jeda 8px, tebal 2px, SAND
  (manual per segmen, tanpa state stroke-style D2D baru).
- `draw_np_queue`: loop ditulis ulang — baris drag di-skip di slotnya,
  baris lain digambar dengan offset `drag_row_cur` (slot grid tetap buat
  `drag_geom_queue`); sesudah loop: garis putus-putus lalu baris terangkat
  (di atas semua). Indikator TURQ solid lama DIHAPUS.
- `draw_queue_row(i, t, row, pitch, cur, expanded, lifted)` (baru, ekstrak
  dari body loop lama — isi pikselnya sama persis): `lifted` = bg CARD 0.92
  + outline SAND, TANPA hit (klik tidak jalan selama drag), kontrol
  (cover, judul/artis, ×, grip) tetap digambar lengkap.
- `song_row(..., lifted: bool)` (param baru; 6 call site diupdate, 5 pakai
  `false`): sama — `lifted` = bg CARD 0.92 + outline, kontrol (+/×/grip/
  durasi) digambar sebagai ikon saja tanpa hit.
- `draw_playlist_detail` (cabang List): pola yang sama di dalam
  `scroll_list` (clip tetap) — baris drag di-skip, baris lain digeser,
  garis + baris terangkat digambar sesudah loop DI DALAM clip. Mode Card
  tidak berubah (tidak ada gagang di Card).

**`tests/core.rs` (+77 baris): 5 tes unit baru** `drag_target_*`,
`drag_row_shift_*`, `drag_drop_line_y_*`, `drag_lift_top_*`,
`drag_anim_step_*` (angka patokan video: list_top 100, pitch 60, 12 baris).

## 4. Hasil verifikasi

- `cargo test` (host, penuh, FINAL): **lib 146 passed + 1 ignored, helper 2
  passed, core 37 passed (32 lama + 5 baru), 0 failed.**
- `cargo check --target x86_64-pc-windows-gnu --bin Oasis`: **0 error**
  (4 warnings, semuanya pre-existing: `romanize.rs`, `mod.rs:2709`,
  `actions.rs:1469`, `mod.rs:63`).
- `cargo check --tests --target x86_64-pc-windows-gnu --bin Oasis`:
  **0 error.**
- `cargo fmt --check` pada 5 file yang diubah: **0 diff di baris-baris W1.**
  (Repo secara keseluruhan memang tidak rustfmt-clean — puluhan diff
  pre-existing di file lain; TIDAK disentuh, sesuai aturan jangan `cargo fmt`
  tanpa file list. Insiden batch 4 tidak terulang.)
- **Exe:** `target/x86_64-pc-windows-gnullvm/release/Oasis.exe`,
  **4.362.240 byte**, SHA-256
  `9cf98cf3c682e06b9ceca4ed1ee015da78b581de53250a3a1f41f19cfd0f25ab`.
  **Version resource (VS_FIXEDFILEINFO): FileVersion 0.1.56.0,
  ProductVersion 0.1.56.0.** Cargo version tetap `0.1.56`.
  (`oasis-updater.exe` ikut ter-build, 445.440 byte — tidak diubah.)

## 5. Bukti visual (mock, BUKAN screenshot)

Wine tidak ada di VM, exe Windows tidak bisa jalan di sini — jadi bukti
visualnya mock skema geometri (PIL, `preview-fix11-dragfeel.py`, geometri
disalin dari kode: pitch 52, baris 48, warna palet theme gelap, rumus
`drag_target`/`drag_row_shift`/`drag_drop_line_y`):

1. `mock-dragfeel-m1-tengah-drag-bawah.png` — Lagu B (from=1) → target=3:
   garis putus di y=236, C/D geser −52px, B terangkat outline SAND 2px
   menimpa baris E.
2. `mock-dragfeel-m2-tengah-drag-atas.png` — Lagu E (from=4) → target=1:
   garis putus di y=132, B/C/D geser +52px, E terangkat.
3. `mock-dragfeel-m3-sesudah-lepas.png` — sesudah lepas: A,C,D,B,E,F,
   tanpa outline/garis/geser (commit `move_to(1, 3)`).

Nama lagu A–F fiktif (placeholder mock). Mock membuktikan GEOMETRI,
bukan rasa gerak — rasa 60fps + tampilan asli tetap butuh laptop (§8).

## 6. Behavior changes yang butuh ACC Mr Wan

1. **Tampilan drag baru:** baris terangkat + outline amber + garis putus-putus
   amber (dulu: baris diam di slot + garis turquoise solid tipis).
2. **Target dari tengah baris** (dulu posisi kursor) — kalau grip dipegang di
   tepi atas/bawah, tujuan bisa geser satu baris dibanding perilaku lama.
3. **Baris lain bergeser halus** selama drag (dulu diam).
4. **Selama drag, kontrol baris terangkat tidak bisa diklik** (+/×/grip
   digambar tapi tanpa hit; dulu hit tetap terdaftar walau praktisnya tidak
   kepencet karena mouse capture).
5. **Timer 16ms selama animasi geser/garis** (dulu 250ms saat idle) — CPU naik
   sedikit HANYA selama drag/animasi, balik 250ms sesudah settle.
6. **Tidak ada perubahan** pada: klik baris = play, drag cuma dari grip,
   commit sekali pas lepas, simpan persisten, urutan shuffle/lagu yang
   diputar (`move_to` tidak disentuh).

## 7. Catatan jujur — build sempat gagal sekali

Build Windows pertama (di `run-fix11-w1.log`) GAGAL: `error: unexpected
closing delimiter` di `draw.rs` — edit header `song_row` menyisakan duplikat
6 baris blok `else if hov` yang lama (old_text berhenti di tengah blok).
Ketemu dari pesan compiler (menunjuk `draw.rs:10977` + `song_row` 1718),
dihapus, lalu `cargo check` + build ulang hijau. Tes host tidak menangkap
ini karena kode app tidak dikompilasi di host — pelajaran: `cargo check`
target Windows WAJIB jalan sebelum klaim selesai (sudah dijalankan di sini,
2x sesudah perbaikan + 1x final).

## 8. Yang BELUM terbukti live (butuh laptop Mr Wan)

- Tampilan asli outline/garis/geser di window beneran + rasa 60fps.
- Mode expand antrean (pitch 44) vs normal (52); antrean panjang (panel
  antrean tidak scroll — semua baris digambar, pre-existing).
- Playlist detail List mode (lifted row di dalam clip `scroll_list`).
- **Auto-scroll tepi TIDAK ADA:** drag ke luar viewport tidak menggeser list
  (video f_015 menunjukkan list Nomad sempat ter-scroll sedikit).
- Scroll wheel selama drag; theme Pasir terang (SAND lebih gelap).
- TIDAK di-install ke laptop, TIDAK di-push ke GitHub (sesuai tugas).

## 9. Pertanyaan terbuka (hanya Mr Wan yang tahu jawabannya)

1. **Nomor #N:** baris antrean Oasis TIDAK punya badge #N seperti video.
   JANGAN dikarang. Opsi A: tambah badge posisi #N di baris antrean (butuh
   ruang, ubah layout baris). Opsi B: tanpa nomor — urutan sudah kelihatan
   dari baris. Putusan di tangan Mr Wan.
2. **Warna amber:** SAND #F2C078 sudah sesuai selera, atau mau kuning yang
   lebih pekat kayak toggle Nomad (~#F5B83D)?
3. **Lag garis (f_004/f_006):** di Nomad, garis memang menganimasi terpisah
   dari angka (satu pitch di atas angka saat gerak cepat), atau itu artefak
   frame? W1 menyamakan garis + angka dari satu target.
4. **Auto-scroll tepi** saat drag ke ujung list — mau ditambah (W lanjutan)
   atau tidak perlu?
5. **Daftar lain:** feel yang sama perlu juga di daftar `song_row` lain
   (Search/Lokal/Detail/History)? Saat ini cuma antrean + playlist detail
   List — yang lain tidak punya grip, sengaja tidak diubah.
