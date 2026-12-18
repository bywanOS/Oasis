# Oasis 0.1.56 fix batch 11 — REPORT-0156-fix11

**Perintah Mr Wan (2026-12-18 18:42 WIB, chat Oasis UI/UX):** "jadiin icon-iconnya itu animated lucide dong, terus effect draggingnya kyk yang gw kirim di talk.."

**Branch:** `batch11` (dari `batch10-merge` 0c63063) · **Worktree merge:**
`~/workspace/music-player-bywan-fix11-merge` · **Versi tetap 0.1.56** (tidak naik)
**Koordinator:** batch ini (merge W1+W2, verifikasi independen)
**Commits:** `1de88f7` (W1 drag feel) + `cf7b5d8` (W2 animated icons), merge
`cd69124` + `441574d` · **Diff vs batch 10:** 17 file, +4226/−314

> **Status:** build VM selesai, tes lulus, exe + SHA + version resource
> terverifikasi independen oleh koordinator. **BELUM TERBUKTI LIVE:** tidak
> ada satu pun animasi/drag baru yang pernah dilihat atau dicoba di laptop
> Mr Wan — Wine tidak ada di VM, semua bukti visual adalah mock skema
> geometri (bukan screenshot). Rasa gerak + timing + CPU/RAM HANYA bisa
> diputuskan sesudah install.

---

## 1. Yang dibangun

### 1a. Drag feel seperti video Talk (W1 — `BUILD-W1.md`)

Referensi: Talk [2162] #PROGRAMMING 2026-12-17 ~23:21 WIB, video Nomad
"NAV MODULES - DRAG TO REORDER" (`~/workspace/drag-video-2026-12-17.mp4`,
19,2 dtk + 38 frame di `~/workspace/drag-video-frames/`). W1 menonton
semua 38 frame dan menabelkannya (f_037–f_038 ternyata screenshot chat
Talk, bukan drag). Mekanisme reorder SUDAH ADA sejak batch 10
(`queue_drag`/`pl_drag` + `commit_drag` + `move_to`) — yang dibangun
adalah FEEL-nya, di antrean (queue, normal + expand) dan playlist
detail List:

1. **Baris terangkat** mengikuti kursor (grab offset tetap), digambar di
   atas baris lain, bg CARD 0.92 + **outline amber SAND 2px** (token
   `SAND()` = #F2C078 di theme gelap; TURQ ditolak karena sudah dipakai
   hover/aktif; amber mentah #FBBF24 ditolak karena konstanta baru di
   luar token).
2. **Garis putus-putus amber** (segmen 12px/jeda 8px, tebal 2px) di tepi
   atas slot tujuan, update live; digambar DI BAWAH baris terangkat
   sehingga tertutup saat baris duduk pas di slotnya — sama seperti
   video (f_021/f_024/f_030/f_032).
3. **Baris lain geser halus** ±1 pitch membuka celah (animasi
   eksponensial tau ~70ms di `tick()`, timer 16ms hanya selama animasi,
   balik 250ms sesudah settle — memakai infra tick yang ada).
4. **Target dari TENGAH baris terangkat** (dulu posisi kursor mentah).
5. Grip tetap satu-satunya pemicu drag; klik baris = play tidak berubah;
   kontrol baris (+/×/grip/durasi) ikut sebagai satu unit tanpa hit
   selama drag. Bonus: guard di `strip_drag_end` — lepas drag strip di
   atas grip tidak lagi memulai reorder yang nyangkut.
6. Helper geometri murni di `src/lib.rs` (`drag_target`,
   `drag_row_shift`, `drag_drop_line_y`, `drag_lift_top`,
   `drag_anim_step`) + 5 tes unit baru.
7. Garis TURQ SOLID lama dihapus. Mode Card tidak berubah (tidak ada
   gagang di Card).

**Perbedaan disengaja vs video (butuh verdict live):** di f_004/f_006
garis Nomad tampak satu pitch DI ATAS angka yang ditampilkan baris
(diduga garis menganimasi/lag mengejar target). W1 menyamakan garis +
angka dari SATU target yang sama, jadi selisih itu tidak akan muncul
di Oasis. Kemiringan baris di beberapa frame dinilai artefak perspektif
rekaman, tidak diimplementasi. **Auto-scroll tepi TIDAK diimplementasi**
(video f_015 menunjukkan list sempat ter-scroll).

### 1b. Animated Lucide icons (W2 — `BUILD-W2.md`)

Investigasi W2: 47 mask di `icon_mask` (`src/app/mod.rs:1158`), raster
96×96 verbatim lucide-react v0.469.0; SOLID cuma play/pause/skip
(batch 5); sisanya stroke. **Tidak ada sistem animasi ikon sebelumnya**
— terverifikasi via grep. Sistem baru (durasi 220–300ms, easing
`ease_in_out_cubic` yang sama dengan strip, timer 16ms hanya selama
animasi):

1. **Play↔pause morph 250ms** (nowbar + fullscreen + mini, satu slot):
   crossfade + jepit-X dari DUA mask Lucide SOLID verbatim. Jujur
   dicatat: mask itu raster, jadi interpolasi path vektor tidak mungkin
   tanpa membawa data path ke biner.
2. **Heart pop 300ms** (nowbar + header NP): scale 1→1,3→1, glyph
   outline↔fill pasir bertukar di puncak; key lagu ikut supaya ganti
   lagu tidak memicu pop.
3. **Mode-cycle flip 220ms** (Off→Shuffle→Repeat All→Repeat One):
   menciut ke 0,55 di tengah, tukar ikon di tengah. Fullscreen tetap
   dua tombol terpisah (statis) — kliknya tetap memicu flip tombol
   nowbar.
4. **Nav aktif pop 250ms** (peak 1,18): penanda aktif tetap ikon+teks
   TURQ tanpa blok (aturan 0.1.43).
5. Pemicu: handler klik (latensi 0) + edge-detect di `tick()` untuk
   perubahan non-klik (SMTC, engine snapshot, sleep timer, go_back).
   `icon_animating()` masuk kondisi timer 16ms + invalidate.
6. Helper murni di `src/lib.rs` (`icon_anim_t`, `ease_in_out_cubic`,
   `icon_morph`, `icon_pop`, `icon_flip`) + 5 tes unit baru.
7. **Reduced motion — ADA tapi berlubang (temuan + perbaikan):**
   `App.reduced_motion` dari `SPI_GETCLIENTAREAANIMATION` dulu cuma
   dibaca di dalam `if self.fullscreen`, jadi di window normal tidak
   pernah diperbarui. W2 perbaiki: dibaca setiap tick. **Tidak ada
   setting "Kurangi animasi" di `settings.rs`** — tidak dibuat UI baru;
   gerbang tunggalnya `App::icon_anim_enabled()`. Reduced motion = base
   langsung di-set ke tujuan (state akhir tetap benar, tanpa gerak).
8. Yang TIDAK dianimasikan (sengaja): flyout tray (renderer + timer
   sendiri), pill Play hero, tombol shuffle/repeat terpisah di
   fullscreen. Tidak ada animasi looping — tidak ada ikon yang bergerak
   sendiri tanpa interaksi.

---

## 2. Merge (koordinator)

- W1 merge bersih (`cd69124`).
- W2 merge: **1 konflik** di `src/app/actions.rs` — kondisi timer 16ms:
  HEAD (W1) punya `drag_animating`, fix11-w2 punya `icon_animating`.
  Diselesaikan koordinator dengan menggabungkan keduanya:
  `hero_animating || vinyl_animating || strip_animating ||
  drag_animating || icon_animating` (keduanya terverifikasi ada di
  file: `drag_animating` actions.rs:4481, `icon_animating` :4602).
  `draw.rs`, `mod.rs`, `lib.rs` auto-merge tanpa konflik.
- Merge commit `441574d`. Repo utama, `stash@{0}`, worktree lain, dan
  `lyrics-engines` tidak disentuh.

## 3. Verifikasi independen (koordinator, di tree merge)

**Tes (host, `cargo test --offline`, log `run-fix11-merge-test.log`):**

```
lib:      151 passed; 0 failed; 1 ignored   (batch 10: 146 — +5 W2)
helper:     2 passed; 0 failed
core:      37 passed; 0 failed              (batch 10: 32 — +5 W1)
TOTAL:    190 passed; 0 failed
```

**Build release Windows (gnullvm, log `run-fix11-merge-build.log`):**
exit 0, 3m 00s.

- **Oasis.exe:** 4.365.824 byte, SHA-256
  `320622018b40c832c89ad2f9e2f0d3406a445efc6c5aba9ea0aeeed850a51644`
- **oasis-updater.exe (rebuild, tidak diubah):** 445.440 byte, SHA-256
  `97b4e8d115c843eb3f63b2f8d77d88e75d3f8f780bd0fa347220b6c179c000f7`
  — hash beda dari laptop (`34b5b7f3…`) karena rebuild nondeterminism
  (pola lama); **JANGAN install updater ini — laptop `34b5b7f3…` tetap
  berlaku.**
- **Version resource (VS_FIXEDFILEINFO, dibaca koordinator dari PE
  dengan parser sendiri `~/workspace/pe-version.py`):**
  FileVersion **0.1.56.0**, ProductVersion **0.1.56.0** (exe + updater).
  `assets/oasis.rc:7-8` tetap 0,1,56,0; Cargo.toml 0.1.56.
- **Warnings: 5, semuanya pre-existing, 0 baru** — `romanize.rs:10`
  (unreachable pattern), `mod.rs:2757` (parentheses),
  `actions.rs:1469` (fetched tidak dibaca), `mod.rs:63`
  (`search_pill_w` tidak dipakai), `mod.rs:296` (`SearchPill` tidak
  dikonstruksi). Tidak ada warning di kode baru W1/W2.
- `cargo fmt` tidak dijalankan (tanpa --check) — insiden batch 4
  tidak terulang.

**Bukti visual (mock, BUKAN screenshot — Wine tidak ada di VM):**
koordinator membaca langsung 2 mock dan memeriksa daftar file:

- W1 (`preview-fix11-dragfeel.py`): `mock-dragfeel-m1/m2/m3` —
  m1: Lagu B (from=1) → target=3, garis putus SAND di y=236, C/D
  geser −52px, B terangkat outline SAND 2px menimpa E. m2: ke atas.
  m3: sesudah lepas, urutan A,C,D,B,E,F, tanpa outline/garis/geser.
  Nama lagu A–F fiktif (placeholder mock).
- W2 (`make-preview-w2.py`, dari mask Lucide asli + rumus yang sama
  dengan `src/lib.rs`, 8/8 cek piksel lulus): `preview-w2-play-morph`
  (t=0/100/200/300ms — segitiga menyempit + memudar, dua bar muncul),
  `preview-w2-heart-pop` (puncak 1,26 di tengah), `preview-w2-mode-flip`
  (menciut ke 0,61 di tengah), `preview-w2-nav-pop` (puncak 1,16).
  Mock terbaca sebagai perubahan bentuk, bukan ganti gambar mendadak.

**Kejujuran build worker (dicatat, bukan disembunyikan):** W1 sempat
gagal sekali build Windows (duplikat 6 baris di `draw.rs`, ketemu dari
pesan compiler, diperbaiki); W2 sempat gagal sekali (E0382 `queue`
dipakai sesudah move, diperbaiki dengan membaca `play_mode()` sebelum
struct literal). Keduanya build ulang hijau dan tercatat di laporan
masing-masing.

## 4. BEHAVIOR CHANGES yang butuh ACC Mr Wan sebelum install

### Drag feel (W1)
1. Tampilan drag baru: baris terangkat + outline amber + garis
   putus-putus amber (dulu: baris diam di slot + garis turquoise
   solid tipis).
2. Target dari tengah baris (dulu posisi kursor) — kalau grip dipegang
   di tepi atas/bawah, tujuan bisa geser satu baris dibanding perilaku
   lama.
3. Baris lain bergeser halus selama drag (dulu diam).
4. Selama drag, kontrol baris terangkat tidak bisa diklik (+/×/grip
   digambar tapi tanpa hit).
5. Timer 16ms selama animasi geser/garis (dulu 250ms saat idle) — CPU
   naik sedikit HANYA selama drag/animasi, balik 250ms sesudah settle.
6. Tidak berubah: klik baris = play, drag cuma dari grip, commit
   sekali pas lepas, simpan persisten, `move_to` tidak disentuh.

### Animated icons (W2)
7. Play/pause sekarang morph 250ms di nowbar, fullscreen, dan mini
   player — bukan ganti instan. Berlaku juga untuk SMTC/media key dan
   auto-lanjut.
8. Hati like sekarang pop 300ms (1,3x) di nowbar + header Now Playing,
   glyph bertukar di puncak.
9. Tombol mode putar sekarang flip 220ms (menciut ke 0,55 di tengah).
10. Ikon nav yang baru aktif sekarang pop 250ms (1,18x). Penanda aktif
    tetap ikon+teks TURQ tanpa blok.
11. Reduced motion Windows sekarang dibaca setiap tick, bukan cuma pas
    fullscreen — di laptop yang mematikan animasi Windows, vinyl/riak
    DAN semua animasi ikon di atas diam total (state akhir tetap
    benar). Ini perbaikan bug kecil.
12. Tidak ada yang berubah kalau tidak ada interaksi: tidak ada animasi
    looping, tidak ada ikon yang bergerak sendiri.

## 5. Yang BELUM terbukti live (butuh laptop Mr Wan)

- Semua animasi + drag feel di atas: tampilan asli, rasa 60fps,
  timing nyata, CPU/RAM selama animasi — mock = geometri + rumus,
  bukan render Direct2D.
- Drag: mode expand antrean (pitch 44) vs normal (52); playlist
  detail List di dalam clip; theme Pasir terang (SAND lebih gelap);
  auto-scroll tepi TIDAK ADA; scroll wheel selama drag.
- Ikon: jalur SMTC / media key / auto-next (edge-detect sudah ditulis,
  belum pernah dipicu beneran); reduced motion di laptop Mr Wan
  (setting Windows-nya menyala/mati?); flyout tray + tombol fullscreen
  terpisah sengaja belum dianimasikan.
- RAM/CPU: tidak ada klaim — animasi cuma 220–300ms per interaksi +
  2x `DrawBitmap` per frame morph (bitmap cache dipakai ulang, bukan
  rasterisasi ulang), tapi tidak ada pengukuran live.
- **TIDAK di-install ke laptop, TIDAK rebuild installer, TIDAK push
  GitHub** (sesuai tugas).

## 6. Pertanyaan terbuka (hanya Mr Wan yang tahu jawabannya)

1. **Nomor #N:** baris antrean Oasis TIDAK punya badge #N seperti
   video. Opsi A: tambah badge posisi #N (butuh ruang, ubah layout
   baris). Opsi B: tanpa nomor — urutan sudah kelihatan dari baris.
2. **Warna amber:** SAND #F2C078 sudah sesuai selera, atau mau kuning
   yang lebih pekat kayak toggle Nomad (~#F5B83D)?
3. **Lag garis (f_004/f_006):** di Nomad, garis memang menganimasi
   terpisah dari angka (satu pitch di atas angka saat gerak cepat),
   atau itu artefak frame? W1 menyamakan garis + angka dari satu
   target.
4. **Auto-scroll tepi** saat drag ke ujung list — mau ditambah (batch
   lanjutan) atau tidak perlu?
5. **Daftar lain:** feel yang sama perlu juga di daftar `song_row`
   lain (Search/Lokal/Detail/History)? Saat ini cuma antrean +
   playlist detail List.
6. **Rasa morph 250ms** — pas, atau mau lebih cepat/lambat, atau
   squeeze lebih dalam dari 0,6 di tengah?
7. **Pop hati 1,3x** — lebay atau kurang? (Nav pop sengaja lebih
   kecil, 1,18x.)
8. **Toggle "Kurangi animasi" di Settings** — mau ditambah sebagai
   setting Oasis sendiri (selain setting Windows), atau cukup gerbang
   Windows yang sudah ada? Kalau mau, di seksi mana + labelnya apa?
9. **Flyout tray** mau dianimasikan juga (pekerjaan terpisah)?
10. **Tombol shuffle/repeat terpisah di fullscreen** mau ikut flip?
11. **Ikon lain yang mau dianimasikan?** Mis. mute (volume-x ↔
    volume-2), atau ikon download pas antrean selesai.

## 7. File

- Laporan ini: `docs/batch56-fix11/REPORT-0156-fix11.md`
- W1: `docs/batch56-fix11/BUILD-W1.md`, `mock-dragfeel-m1/m2/m3.png`,
  `preview-fix11-dragfeel.py`, `run-fix11-w1.log`
- W2: `docs/batch56-fix11/BUILD-W2.md`, `preview-w2-play-morph.png`,
  `preview-w2-heart-pop.png`, `preview-w2-mode-flip.png`,
  `preview-w2-nav-pop.png`, `make-preview-w2.py`
- Merge: `docs/batch56-fix11/run-fix11-merge-test.log`,
  `run-fix11-merge-build.log`
- Worktree: `~/workspace/music-player-bywan-fix11-merge`, branch
  `batch11` (HEAD `441574d` + laporan ini)
