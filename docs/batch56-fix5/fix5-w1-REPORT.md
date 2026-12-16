# Oasis 0.1.56 fix batch 5 — ITEM 1 + ITEM 4 (worker fix5-w1)

Repo: `music-player-bywan-fix5-w1`, branch `fix5-w1`. Versi tetap 0.1.56.
VM saja — tidak install / publish / SSH.

## Yang diperbaiki

Chevron tab NP (kanan) + rail (kiri) sekarang **sliver CARD di slot
layout sendiri** — bukan pill/overlay di atas konten. Kiri dan kanan
disamakan: slot 22px setinggi penuh panel + gap `TAB_STRIP_PAD` 16 di
kedua sisi, konten clip ke areanya sendiri.

## ITEM 1 — Numpuk: chevron `<` di atas teks About/Wikipedia

### Akar masalah (dibuktikan dari kode, bukan tebak)

`draw()` (`src/app/draw.rs`) menghitung konten saat NP tersembunyi
sebagai `list_w = w - main_x - 0 - 8`, jadi panel konten berakhir di
`w-8`. Tab NP (`np_tab_strip` = `w-46..w-24`) digambar **sesudah**
`draw_main`, di DALAM panel konten, tanpa clip apa pun. Halaman artis
(`draw_artist`) menggambar deskripsi sampai `tx1 = x + w - PAD` =
`w-24` — tepat selebar tab. Jadi teks jalan di bawah tab 22px:
`image-89ce4e88.png` (teks "…Wikipedia…" ketimpa `<`).

### Perbaikan

- `oasis::np_tab_content_right(w)` (baru, `src/lib.rs`): konten
  berakhir di `w-62` (= tepi window 8 + gap 16 + tab 22 + gap 16).
  Tab tetap di tempatnya — konten yang mengalah, bukan tab digeser.
- `draw()` memakai `content_right` itu saat `w >= 1080 && np_hidden`;
  panel konten (bg) ikut menyempit ke `w-62`.
- `draw_main` di-clip axis-aligned ke rect panel konten saat slot tab
  ada, jadi konten tidak bisa bocor ke bawah tab walau ada gambar yang
  sampai tepi panel.

### Audit chevron lain

- **Rail tersembunyi** (`main_x` 46, tab 8..30, gap 16): sudah slot
  sendiri sejak batch 3 — tidak berubah, dites.
- **Rail lebar**: tanpa tab — tidak berubah.
- **`>` di bawah `<` pada `image-89ce4e88.png`**: BUKAN tab panel —
  itu pill slide strip (`slide_pill_rect`, 40px, setinggi penuh kartu,
  nempel di tepi kanan strip halaman artis). Pill slide adalah kontrol
  scroll strip, wilayah ITEM 7 (peel) — tidak diubah di sini supaya
  tidak tabrakan dengan worker peel. Dilaporkan ke koordinator, bukan
  diperbaiki diam-diam.

## ITEM 4 — Z-index chevron jadi card menyempit

### Akar masalah

Rail ciut: `main_x` dulu `8 + 64 + 8 = 80`, tab dari
`rail_tab_strip(80)` = `42..64`. Panel rail sendiri `8..72` dan ikon
rail berpusat di `x = 8 + 64/2 = 40` (glyph 20px → span 30..50).
Tab 42..64 duduk DI DALAM panel rail dan menimpa ikon 8px — persis
yang kelihatan di `image-b71ff214.png` (ikon rail kepotong tab `>`).
Tab digambar sesudah sidebar (`draw_dividers`), jadi selalu menang.

### Perbaikan

- `oasis::content_main_x(hidden, collapsed, rail_w)` (baru):
  rail ciut → `main_x = 126` (= 8 + 64 + 16 + 22 + 16).
  `rail_tab_strip(126)` otomatis = `88..110`: panel rail 8..72 |
  gap 16 | tab 88..110 | gap 16 | konten 126. Ikon 30..50 utuh
  (38px sebelum tab). Kiri/kanan simetris dengan NP.
- `draw_sidebar` di-clip ke panel rail saat ciut.
- Warna tab tetap CARD (`CARD()` 0.92, sudah sliver CARD sejak batch
  4) — yang diperbaiki adalah **posisinya jadi slot layout**, bukan
  warnanya. Tinggi tetap penuh panel (8..661 di window 1312x761),
  chevron Lucide 18px di tengah vertikal, tidak berubah.

## File:fungsi yang diubah

| File | Perubahan |
|---|---|
| `src/lib.rs` | `TAB_SLOT_W` (22.0, baru); `np_tab_content_right()` (baru); `content_main_x()` (baru); tes `tab_sliver_slot_layout_sendiri_bukan_overlay` (baru) |
| `src/app/draw.rs` | `draw()`: `main_x` via `content_main_x`, `content_right`/`list_w` via `np_tab_content_right`, clip `draw_sidebar` (ciut) + clip `draw_main` (slot NP ada); komentar tab NP + cabang rail ciut di `draw_dividers` diperbarui |
| `docs/batch56-fix5/fix5-w1-mock-before-after.png` | Mock/simulasi before-after (PIL, skala 1:1, w=1312) |
| `docs/batch56-fix5/fix5-w1-mock.py` | Generator mock di atas |
| `docs/batch56-fix5/fix5-w1-REPORT.md` | Laporan ini |

Tidak diubah: `np_tab_strip` / `rail_tab_strip` (nilai rect tab sama
persis — tes lama `tab_strip_setinggi_penuh_bukan_pill` tetap hijau),
`slide_pill_rect` (ITEM 7), versi (0.1.56), `cargo fmt` TIDAK dijalankan.

## Tes yang dijalankan + hasil

- Baseline (diukur sendiri via `git stash`, HEAD batch 4):
  lib **121 passed + 1 ignored**, helper (updater) **2 passed**,
  core **26 passed**, 0 gagal.
  Catatan: brief tugas menyebut core 42 — di repo ini suite
  `tests/core.rs` isinya 26 tes, sebelum dan sesudah sama; tidak ada
  regresi. Angka 42 tidak bisa direproduksi di worktree ini.
- Sesudah fix, `cargo test` (penuh): lib **122 passed + 1 ignored**
  (+1 tes baru), helper **2 passed**, core **26 passed**, 0 gagal.
  Tes baru `tab_sliver_slot_layout_sendiri_bukan_overlay` lolos
  (dijalankan terpisah juga: 1 passed).
- `cargo check --target x86_64-pc-windows-gnullvm`: **lolos, exit 0**
  (`Finished dev profile` 6m 26s). 4 warning bin + 1 warning lib,
  semuanya pre-existing di file yang tidak saya sentuh
  (`romanize.rs`, `mod.rs`, `actions.rs`) — nol warning baru dari
  `lib.rs` / `draw.rs`.
- Satu warning pre-existing `unused import: std::time::Duration`
  (bukan dari file yang saya sentuh; sudah ada di baseline).

## Geometri sesudah fix (w=1312, ch=761, panel 8..661)

| Keadaan | Tab | Konten | Gap |
|---|---|---|---|
| NP tersembunyi | 1266..1288, tinggi 653 | berakhir 1250 (teks maks 1234) | 16 \| 16 |
| Rail ciut 64 | 88..110, tinggi 653 | mulai 126 (ikon 30..50 utuh) | 16 \| 16 |
| Rail sembunyi | 8..30, tinggi 653 | mulai 46 | 8 tepi \| 16 |
| Rail lebar 176 | — (tanpa tab) | mulai 192 | — |

## Yang JUJUR belum terbukti live

- **Tampilan nyata di laptop Mr Wan**: belum — VM saja, tidak ada
  install. Wine tidak bisa memuat konten Home asli (tanpa
  Schannel/TLS → empty state), dan binary baru belum dibangun
  (koordinator yang build final; tidak ada build release di worktree
  ini). Bukti visual = mock geometri + unit test di atas.
- **Screenshot Wine**: tidak ada untuk fix ini (tidak ada exe baru
  yang bisa dijalankan; exe lama di `dist*` adalah build batch
  sebelumnya dan hanya akan menunjukkan bug lama).
- **Klik tab / drag divider dari keadaan baru**: logika hit + drag
  tidak berubah (hit `DividerRail`/`NpToggle` sama, drag pakai posisi
  mouse, bukan asumsi `main_x` lama) — tapi perilaku klik/drag nyata
  tetap butuh verifikasi live sesudah install.
- **RAM / perilaku Home asli / strip `>` bawah**: di luar cakupan
  (butuh install + data server asli).
