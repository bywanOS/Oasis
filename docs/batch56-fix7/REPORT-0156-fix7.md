# LAPORAN — Oasis 0.1.56 fix batch 7: efek sliding/singkap "belum kerasa"

- Tanggal: 2026-12-17 (revisi Mr Wan 02:52 WIB: *"efek sliding nya belum cuy efek-efek sliding singkap gitu belum ada, belum kerasa"*)
- Repo: `~/workspace/music-player-bywan-fix7-w1`, branch **fix7-w1**, base **fix6-w1 commit `d5c5500`** (batch 6)
- Versi tetap **0.1.56** (tidak naik). VM SAJA — tidak install / publish / SSH ke laptop.
- Investigasi yang dipakai: `docs/batch56-fix7/INVESTIGASI.md` (disalin utuh dari repo utama, tidak diubah) + spek `~/workspace/proactivity/oasis-home-fix-0156.md` §18 + §12 item A.
- Aturan 98/2 dipatuhi: layout tidak di-redesign, cuma efek gerak. Konten/artis/library TIDAK disentuh (item parkir).

## 1. Ringkasan — apa yang diubah

Paket rekomendasi investigasi §5 diterapkan **ketiganya** (R1-a + R2-a + R3 paket):

| # | Rekomendasi | Inti perubahan |
|---|---|---|
| R1-a | Seksi lagu Home selalu strip | `draw_home` tidak lagi bercabang `detail_view` buat seksi lagu: Mix lagu, Quick picks, Disematkan, lagu seksi lain selalu `draw_song_strip` |
| R2-a | Peek permanen ~48 px | `strip_card_w()` baru di lib: kartu strip dihitung dari lebar efektif `view − PEEK − GAP`, jadi kartu berikutnya selalu terpotong **48 px persis** di tepi kanan saat diam |
| R3-a | Durasi animasi | `STRIP_ANIM_MS` 300 → **600 ms** |
| R3-b | Easing | `strip_anim_pos` easeOutCubic → **easeInOutCubic** (50% jarak di ~50% waktu) |
| R3-c | Chevron 1 kartu | `StripLeft`/`StripRight`: step `(view − 40)` (~4 kartu) → **`step` dari `strip_geom`** (1 kartu) |
| R3-d | Wheel beranimasi + wheel biasa di atas strip | `strip_wheel_h` tidak lagi `strip_set_scroll` langsung — animasi 300 ms/notch + retarget; `WM_MOUSEWHEEL` cek `strip_at` dulu, wheel biasa di atas strip geser strip |
| — | Penguat sekunder (opsional, dilakukan) | Parallax cover `strip_cover_parallax` ±16 → **±20 px** (hanya saat drag) |
| — | TIDAK dikerjakan | R3-e keyboard (butuh ACC); rotasi/skala/kemiringan kartu (investigasi §4: Resona juga tidak punya); R1-b ubah default `settings.rs:300` (DITOLAK, butuh ACC) |

## 2. Tabel parameter lama → baru (file:fungsi + nilai)

| File:fungsi | Lama | Baru |
|---|---|---|
| `src/lib.rs`: `STRIP_ANIM_MS` | 300 | **600** |
| `src/lib.rs`: `strip_anim_pos` | easeOutCubic `1−(1−t)³` — 70% jarak di 100 ms pertama | **easeInOutCubic** `t<0.5 ? 4t³ : 1−(−2t+2)³/2` — 50% jarak di 50% waktu |
| `src/lib.rs`: `STRIP_WHEEL_ANIM_MS` (baru) | — (wheel lompat instan 0 ms) | **300** ms per notch |
| `src/lib.rs`: `STRIP_PEEK_W` (baru) + `strip_card_w(view, cols)` | — (kartu dari `card_w`: 4×191+3×12 = 800 = view persis) | **48.0**; `strip_card_w(800, 4) = 176`, step 188 |
| `src/lib.rs`: `strip_cover_parallax` | clamp ±16 | clamp **±20** |
| `src/app/actions.rs`: `StripLeft`/`StripRight` | `step = (view − 40).max(step)` ≈ 760 px ≈ 4 kartu/klik | `step` dari `strip_geom` = **1 kartu** (188 px di S1) |
| `src/app/actions.rs`: `strip_wheel_h` | `strip_set_scroll(cur + delta/2)` langsung | `strip_anim_start_dur(kind, base + delta/2, STRIP_WHEEL_ANIM_MS)`; `base` = target animasi lama kalau masih jalan (retarget), kalau tidak = scroll sekarang |
| `src/app/actions.rs`: `strip_anim_start` | durasi implisit 300 (konstanta di tick) | delegasi ke `strip_anim_start_dur(kind, target, STRIP_ANIM_MS)`; durasi per-animasi di field baru `strip_anim_dur_ms` |
| `src/app/actions.rs`: `tick` (animasi strip) | `el >= STRIP_ANIM_MS`, `strip_anim_pos(..., STRIP_ANIM_MS)` | `el >= self.strip_anim_dur_ms`, `strip_anim_pos(..., dur)` — tick 16 ms selama animasi tetap ikut pola yang sudah ada (AGENTS.md repo), tidak ada invalidate tambahan |
| `src/app/mod.rs`: `WM_MOUSEWHEEL` | Shift → strip; kalau tidak → scroll halaman (`list_scroll`/`np_scroll`) | **`strip_at(x, y)` dicek DULU**: kursor di atas strip → wheel biasa geser strip; Shift tetap alias; kursor di luar strip → scroll halaman seperti dulu |
| `src/app/mod.rs`: field `App` baru | — | `strip_anim_dur_ms: u128` (init `STRIP_ANIM_MS`) |
| `src/app/draw.rs`: `draw_home` — `card_w` lagu | `oasis::card_w(w, card_cols)` = 191 (S1) | `oasis::strip_card_w(w − PAD*2, card_cols)` = **176** (S1; S2 ~246, S3 ~274) |
| `src/app/draw.rs`: `draw_home` — `pcard_w` playlist | `(w − PAD*2 − (cols−1)*GAP)/cols` = 258,67 (S1, 3 kolom) | `oasis::strip_card_w(w − PAD*2, pcols)` = **238,67** |
| `src/app/draw.rs`: `draw_home` — cabang `detail_view` | Mix lagu / Quick picks / Disematkan / lagu seksi: Card → strip, List → grid/baris | **Selalu strip**; cabang List + variabel `card_mode`/`grid_rows` dihapus; `total_h` selalu pakai tinggi strip (rumus `total_h` = rumus gambar, tidak ada drift) |

### Catatan rumus peek (R2-a) — kenapa persis 48 px

Tugas menyebut "hitung `card_w` dari lebar efektif `view − PEEK`". Rumus mentah
`(view − PEEK − (cols−1)*GAP)/cols` memberi kartu 180 dan celah kelihatan cuma
36 px (satu GAP ikut kemakan sebelum kartu berikutnya). Supaya yang **kelihatan**
persis PEEK, `strip_card_w` memakai lebar isi efektif `view − PEEK − GAP`
(PEEK buat kartu terpotong + satu GAP sebelum kartu itu), lalu dibagi rata:
`(800 − 48 − 12 − 3×12)/4 = 176`; 4 kartu menempati 0..740, kartu ke-5 mulai di
752, kelihatan `800 − 752 = 48 px`. Tes unit `strip_peek_kartu_berikutnya_terpotong_48px`
mengunci angka ini (termasuk playlist 3 kolom: kartu 238,67, kartu ke-4 juga
kelihatan 48 px).

### Konsistensi snap/max/scroll (R2-a)

`max = total − view` tidak berubah rumusnya, jadi kartu terakhir tetap bisa
dicapai dan berakhir persis di tepi kanan tanpa ruang kosong mati (tes:
8 lagu, total 1492, max 692, kartu terakhir berakhir di 800,0). Snap tetap ke
batas kartu (`strip_snap`). Peek kiri saat `scroll > 0` hanya ada **selama
gerakan** (posisi snap selalu flush kiri — konsekuensi snap ke batas kartu,
bukan bug); peek kanan permanen di semua posisi diam.

## 3. PERUBAHAN PERILAKU YANG WAJIB DIKETAHUI (R1-a)

1. **Tombol toggle Card/List di baris cari Home TIDAK LAGI mengubah tampilan
   seksi lagu Home.** Sesudah batch 7, Mix lagu / Quick picks / Disematkan /
   lagu seksi lain selalu strip di kedua mode. Toggle-nya TIDAK dihapus dan
   tetap jalan — tapi sekarang cuma berpengaruh di **halaman detail/playlist**
   (tempat `detail_view` memang dirancang). Ikon tombol tetap menunjukkan mode
   aktif (Card/List), dan setting `detail_view` tetap persisten; default
   `settings.rs:300` (`detail_view: 0`, List) **tidak** diubah.
2. **Tombol "+" (AddMenu) di baris lagu Home hilang.** Tombol itu cuma ada di
   tampilan List; di strip, klik kartu langsung play (pola APK v10). Tambah ke
   playlist tetap bisa lewat menu lagu di halaman detail / player bar
   (list-plus). Ini konsekuensi langsung R1-a, bukan keputusan terpisah —
   kalau Mr Wan minta "+" balik di Home, itu butuh desain baru (bukan
   kembalikan grid).
3. **Wheel biasa di atas strip tidak lagi scroll halaman.** Kursor di atas
   strip horizontal + wheel = geser strip itu (animasi 300 ms/notch). Ini
   perubahan konvensi yang diminta R3-d; di luar strip, wheel tetap scroll
   halaman seperti dulu. Shift+wheel tetap jalan sebagai alias.
4. **Chevron pill sekarang 1 kartu per klik** (dulu ~4 kartu). Pill lebih
   sering dipakai — itu yang diinginkan supaya gerakan terbaca.
5. **Tinggi seksi lagu Home berubah di mode List**: Mix lagu yang dulu grid
   2×4 (tinggi 256 px) sekarang strip 1 baris (176+12 = 188 px); Quick picks
   yang dulu N baris sekarang 1 strip. Total tinggi halaman menyusut —
   `total_h` ikut rumus strip, jadi scroll tidak kepotong.

## 4. Bukti visual (mock frame-by-frame — geometri nyata, bukan karangan)

- Generator: `docs/batch56-fix7/gen-frames.py` (Python, menghitung dari
  fungsi lib: `strip_card_w`, `strip_card_reveal`, `peel_label_alpha`,
  `easeInOutCubic`).
- Hasil: `docs/batch56-fix7/strip-fix7-frames.svg` +
  `docs/batch56-fix7/strip-fix7-frames.png` (1240×1620).
- Isi (state S1, window 1312×801, view strip 208..1008):
  - **Frame 1 — t=0 ms** (awal gerakan chevron, scroll 0): kartu #1–#4 penuh
    (176 px, alpha 1,00, label penuh); kartu #5 vis 48 px, alpha 0,60, label
    hilang (frac 0,27 < 0,45).
  - **Frame 2 — t=300 ms** (tengah, scroll 94 = 50% jarak):
    kartu #1 menyempit jadi 82 px (alpha 0,71, label ~0); kartu #5 melebar
    jadi 142 px (alpha 0,89, label penuh) — kartu tepi sempat tinggal di zona
    singkap, bukan kedipan.
  - **Frame 3 — t=600 ms** (akhir, scroll 188 = 1 kartu): kartu #1 keluar,
    kartu #2–#5 penuh, kartu #6 masuk dari celah vis 48 px (alpha 0,60).
  - **Frame 4 — posisi DIAM** (scroll 0, tanpa disentuh): 4 kartu penuh +
    kartu #5 terpotong 48 px — peek permanen kelihatan.
  - **Frame 5 — List lama vs baru**: grid 2×4 (394×56 per baris, statis)
    vs strip 1 baris (kartu 176×176, bisa drag/wheel/chevron).
  - Shift cover = 0 di semua frame chevron (parallax ±20 cuma saat drag —
    jujur, bukan karangan).
  - Jujur: mock ini **skema geometri** (posisi/vis/alpha/label dihitung dari
    fungsi lib), BUKAN screenshot aplikasi — cover asli, font, dan warna
    cover tidak digambar.

### Render Wine — JUJUR GAGAL, seperti diperkirakan tugas

- `wine target/.../Oasis.exe` (prefix `~/.wine` yang sudah ada): exe jalan
  sampai `src/app/mod.rs:1491` lalu panic `render target: Error { code:
  HRESULT(0x887A0004) }` (DXGI_ERROR_UNSUPPORTED — tidak ada device D3D di
  Wine/headless). **Tidak ada frame Home yang bisa diambil dari Wine.**
- Prefix Wine baru gagal dibuat karena `/tmp` penuh 100% saat itu (tmpfs
  512M) — prefix percobaan saya (`/tmp/wine-fix7`, 125M) sudah dihapus.
- Jadi klaim gerak di sini bersandar pada: tes unit geometri/easing +
  mock frame-by-frame + build hijau — BUKAN render aplikasi.

## 5. Tes + build

- Perintah: `cargo test --offline` (log: `docs/batch56-fix7/run-fix7.log`).
- Hasil: **lib 144 passed + 1 ignored, helper 2, core 26, 0 gagal.**
  Baseline batch 6: lib 143 — net +1 (tes lama `strip_anim_ease_out_mendarat_pas`
  diganti `strip_anim_ease_in_out_mendarat_pas`; tes baru
  `strip_peek_kartu_berikutnya_terpotong_48px`).
- Tes baru/mutakhir:
  - `strip_anim_ease_in_out_mendarat_pas`: 600 ms, t=0 di `from`, t≥dur
    persis `to`, tengah 300 ms = 96,0 persis (50% jarak), simetri 25% → 12
    (6,25%) dan 75% → 180 (93,75%); asersi `STRIP_ANIM_MS == 600` dan
    `STRIP_WHEEL_ANIM_MS == 300`.
  - `strip_peek_kartu_berikutnya_terpotong_48px`: `strip_card_w(800,4)=176`,
    kartu ke-5 vis 48 px; kartu terakhir tercapai (max 692, berakhir di
    800,0, tanpa ruang mati); snap tetap ke batas kartu; playlist 3 kolom
    juga vis 48 px.
  - `strip_peel_menyempit_dan_meredup_di_tepi`: parallax ±20 (dulu ±16).
- Warning build: 1 lib (`romanize.rs` unreachable pattern) + 4 bin
  (`mod.rs:2662` parens, `actions.rs:1344` fetched, `search_pill_w`/
  `SearchPill` dead code) — **semuanya pre-existing**, bukan dari file batch 7.
- Build: `cargo build --offline --release --target x86_64-pc-windows-gnullvm`
  (PATH += `~/workspace/.tools/llvm-mingw/bin` — linker
  `x86_64-w64-mingw32-clang` tidak ada di PATH default VM ini; toolchain
  llvm-mingw yang sama dipakai batch 5/6).
  - Exe: `target/x86_64-pc-windows-gnullvm/release/Oasis.exe`,
    **4.343.808 byte** (batch 6: 4.345.856 — menyusut 2.048 byte karena
    cabang grid List dihapus).
  - SHA-256 final: **`b55eb08182a52f7d0a67d0a61f1bab8d8a01793469ccdf07959e10394654ac6d`**
  - Version resource terverifikasi dari biner (bukan cuma `.rc`):
    `VS_FIXEDFILEINFO` = **0.1.56.0** (`dwFileVersionMS=0x00000001`,
    `dwFileVersionLS=0x00380000`); `FileDescription` hadir.
  - **Catatan non-determinisme**: rebuild ulang (tanpa perubahan sumber,
    cuma `touch draw.rs` buat cek warning) menghasilkan hash BERBEDA
    (`397cbfa6…` → `a45ab257…` → `b55eb081…`) dengan ukuran sama persis — build tidak
    deterministik, sama seperti temuan batch 5 (updater). Hash yang berlaku
    adalah yang terakhir ini; koordinator harap verifikasi ulang dari tree
    ini.

### Insiden tes (bukan regresi)

Satu run `cargo test` sempat 6 gagal (tes cache `auth`/`artist_thumbs`/
`downloads`/`peaks`/`translate`) dengan `No space left on device (os error
28)` karena `/tmp` penuh 100% (tmpfs 512M). Sesudah menghapus prefix Wine
percobaan saya, run ulang hijau penuh. File 192M milik sesi lirik di `/tmp`
(`lyrics-engines.bundle`, `lyrics-chunks`) **tidak disentuh**.

## 6. Yang JUJUR belum terbukti live

- **Semuanya soal rasa**: apakah efeknya sekarang "kerasa" buat Mr Wan —
  hanya dia yang bisa memutuskan, dari laptopnya. Yang bisa dibuktikan di VM
  baru geometri + durasi + easing (tes unit + mock).
- Screenshot Home posisi diam (peek 48 px kelihatan), rekaman geser chevron
  1 kartu (600 ms), wheel di atas strip, dan drag + parallax ±20 — semuanya
  butuh install + verifikasi live di laptop (di luar tugas VM ini).
- Perubahan perilaku §3 (toggle Card/List di Home tidak lagi mengubah seksi
  lagu; tombol "+" hilang di Home; wheel di atas strip tidak scroll halaman)
  belum dilihat/disetujui Mr Wan — perlu disampaikan eksplisit saat install.
- RAM while-playing <80 MB tetap belum diukur (di luar batch ini).
- Tick 16 ms selama animasi strip sudah ikut pola hero yang ada
  (`actions.rs` tick); tidak ada invalidate tambahan — tapi beban CPU/frame
  nyata tetap belum diukur live.

## 7. File yang diubah (worktree fix7-w1, base d5c5500)

- `src/lib.rs` (+112/−21): `STRIP_PEEK_W` + `strip_card_w`, `STRIP_ANIM_MS`
  600, `STRIP_WHEEL_ANIM_MS` 300, `strip_anim_pos` easeInOutCubic,
  `strip_cover_parallax` ±20, tes diperbarui + 1 tes baru.
- `src/app/actions.rs` (+45/−17): `StripLeft`/`StripRight` 1 kartu,
  `strip_anim_start_dur` + field durasi, `strip_wheel_h` animasi + retarget,
  tick pakai durasi per-animasi, komentar durasi.
- `src/app/mod.rs` (+15/−5): field `strip_anim_dur_ms`, `WM_MOUSEWHEEL` cek
  `strip_at` dulu.
- `src/app/draw.rs` (+73/−118): `draw_home` selalu strip (R1-a) + `strip_card_w`
  (R2-a) buat lagu & playlist, `total_h` strip-only; komentar durasi.
- `docs/batch56-fix7/`: `INVESTIGASI.md` (salinan, tidak diubah),
  `REPORT-0156-fix7.md` (laporan ini), `run-fix7.log`,
  `gen-frames.py`, `strip-fix7-frames.svg`, `strip-fix7-frames.png`.
- Diff total: 4 file sumber, +247/−162. Tidak ada file sesi lirik yang
  disentuh (`src/lyrics.rs`, `tests/core.rs` 45-test), tidak ada stash,
  tidak ada `cargo fmt`, tidak ada push/publish/install/SSH.
