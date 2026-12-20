# REPORT-0156 fix22-rounded-dropdown — kartu strip + dropdown dipadatkan

Tanggal: 2026-12-20 (VM saja — TIDAK install ke laptop, TIDAK publish, TIDAK push).
Branch: `fix22-rounded-dropdown` (dari fix20 HEAD `e5800b6`).
Permintaan Mr Wan 11:00 WIB (3 screenshot): "ini masih belum rounded
nih... terus dropdown-dropdown nya jangan over-over nggk perlu gini cuy.."

Status jujur: **kode + build jadi, BELUM terbukti live.** Render VM tidak
bisa menampilkan GUI Windows, jadi bukti berupa pengukuran piksel
screenshot + kode yang diubah + tes yang mengunci kontraknya. Verifikasi
live di laptop Mr Wan masih harus jalan (buka Jelajah > strip kategori,
scroll sampai kartu tersingkap di tepi; buka Pengaturan > Theme dan
Kualitas streaming).

## TUGAS 1 — Kartu masih belum rounded

### Screenshot yang diperiksa

`~/workspace/user/media_library/image/image-db5d3c14.png` (256×228):
dua kartu berdampingan — kiri merah (Asake), kanan ber-border kuning
(Arab, chevron ">" putih di tepinya), label "Arab" di bawah kartu kanan.

### Pengukuran piksel (Python/PIL, bukan kira-kira)

- Kartu kiri: x 0–~101, y 19–198. Kartu kanan: x ~113–238, y 19–198.
  Label "Arab" di y 211–220, rata kiri dengan kartu kanan. Kartu
  180px tinggi + label 28px di bawah = **strip kategori Browse**
  (`card = 180.0`, `category_card_h = card + 28`), bukan strip lagu
  Home (yang labelnya di DALAM kartu) dan bukan strip album artis
  (cover 120px).
- Sudut DALAM (menghadap kartu lain) SUDAH rounded: sudut kanan-atas
  kartu kiri melengkung mulus (tepi kanan merah bergerak 88 → 100
  selama y 19 → 32); sudut kiri-atas kartu kanan melengkung
  (pita kuning 123 → 114 selama y 19 → 27). Radius terukur ~9–10px
  skala screenshot ≈ 14px aplikasi = RADIUS. Jadi clip gambar/kartu
  sendiri TIDAK rusak.
- Sudut LUAR (di tepi viewport strip) MASIH KOTAK 90°: kartu kiri
  sudut kiri-atas (merah mulai x=2 di y=19, x=0 di y=20 — nyaris
  tanpa lengkung); kartu kanan sudut kanan-atas (isi kartu mencapai
  x=238 di SEMUA baris y=19–29, tepi vertikal lurus penuh).
  Kartu kanan terpotong tepi kanan viewport (chevron pill menempel
  di situ); kartu kiri terpotong tepi kiri viewport.

### Akar masalah

`oasis::peel_rects` (`src/lib.rs:2305`) mengembalikan rect kartu
**PENUH**, bukan rect yang kelihatan — kartu yang tersingkap di tepi
viewport punya sudut ASLI di luar layar. Clip kartu sendiri
(`push_rounded_clip(r, RADIUS)` di `draw_category_card`) membulatkan
sudut-sudut itu, yang tidak kelihatan. **Sudut yang kelihatan di tepi
viewport ditentukan oleh clip STRIP** — dan strip kategori Browse
masih memakai `PushAxisAlignedClip` (kotak). fix16 sudah mengubah 4
strip Home ke `push_rounded_clip(strip_r, RADIUS)` (laporan fix16
menyebut eksplisit strip lain TIDAK diubah); 2 strip singkap ini
yang ketinggalan:

1. Strip kategori Browse (`draw_search_local`, Jelajah) —
   `src/app/draw.rs:8867` (lama).
2. Strip album halaman artis (`draw_artist`) — `src/app/draw.rs:5901`
   (lama). Kelas cacat sama persis (kartu 120px + judul di bawah),
   diperbaiki sekalian; audit permukaan, bukan cuma titik yang
   ditunjuk.

Yang TIDAK diubah: clip vertikal lain (sidebar, `scroll_list`,
Now Playing, lirik) — bukan strip singkap, bukan bagian tugas ini.
Border kuning di kartu Arab BUKAN cacat: sudut-sudutnya terukur
rounded; itu bingkai kuning bawaan cover art Arab (atau outline
drag), bukan border yang digambar kartu.

### Yang diubah (radius 14 = RADIUS, sama seperti fix16 + Space)

| Situs | File:baris | Lama → Baru |
|---|---|---|
| Strip album artis, clip | `src/app/draw.rs:5910–5920` | `PushAxisAlignedClip(&strip_r, …)` → `app.push_rounded_clip(strip_r, RADIUS)` |
| Strip album artis, pop | `src/app/draw.rs:5991` | `PopAxisAlignedClip()` → `PopLayer()` (terjaga `if clipped`) |
| Strip kategori Browse, clip | `src/app/draw.rs:8880–8885` | `PushAxisAlignedClip(&strip_r, …)` → `let clipped = self.push_rounded_clip(strip_r, RADIUS)` |
| Strip kategori Browse, pop | `src/app/draw.rs:8920` | `PopAxisAlignedClip()` → `if clipped { PopLayer() }` |

`push_rounded_clip` mengembalikan false kalau geometri/layer gagal
dibuat — dalam hal itu tidak ada Pop yang nyasar (pola fix16 yang
sudah ada). Radius ikut `radius_factor` Settings seperti strip lain
(0,7/1,0/1,3), bukan angka baru.

### Tes yang mengunci

- `fix22_peel_rect_kartu_tepi_sudutnya_di_luar_layar`
  (`src/lib.rs`, mod tests): rect layout kartu tepi-kiri
  `(10, 100, 190, 280)` melewati tepi viewport kiri (100), dan kartu
  tepi-kanan `(880, 100, 1060, 280)` melewati tepi kanan (900) —
  kontrak bahwa sudut kartu di tepi ada di luar layar sehingga clip
  strip-lah yang menentukan sudut kelihatan.

### Yang BELUM bisa dibuktikan live

- Sudut kartu tersingkap di tepi viewport strip kategori Browse +
  strip album artis benar-benar membulat di layar (butuh buka
  Jelajah/hal. artis di laptop, scroll strip sampai kartu terpotong
  tepi, lihat sudutnya).
- Tidak ada regresi visual di strip lain (clip strip lain tidak
  disentuh; build + tes hijau).

## TUGAS 2 — Dropdown disederhanakan

### Screenshot yang diperiksa

- `image-f1452a9e.png`: dropdown "Kualitas streaming"
  (Hemat / Standar / Tinggi + deskripsi + centang).
- `image-2fe06618.png`: dropdown "Theme" (Biru teal Oasis /
  Gelap netral / Abu gelap netral / Pasir terang / Glass +
  deskripsi + centang).

Keduanya pakai pola yang sama persis (header 40px + baris dua-teks
48px + padding bawah 8, lebar 300). Menu lain dicek: timeline menu
punya baris 84px berisi **preview seek** (fungsional, bukan hiasan)
— TIDAK diubah; menu lain (detail, translate, more, output, sleep)
pakai tinggi baris lain (44/40/dinamis), bukan komponen yang sama —
TIDAK diubah. Jadi yang disederhanakan hanya Theme + Kualitas
streaming, sesuai screenshot.

### Sebelum vs sesudah (angka konkret)

| Ukuran | Lama | Baru |
|---|---|---|
| Lebar panel | 300 | 280 |
| Tinggi header | 40 (judul top+6..top+38) | 28 (judul top+4..top+24) |
| Tinggi baris | 48 | 36 |
| Judul baris (f13b) | top+3..top+26 (Theme) / top..top+28 (Kualitas) | top+4..top+20 (tengah ~12px) |
| Deskripsi baris | top+25/26..bawah | top+20..bawah-4 (tengah ~26px) |
| Padding bawah panel | 8 | 8 (tetap) |
| **Tinggi panel Theme (4 baris)** | **240** | **180 (−60, −25%)** |
| **Tinggi panel Kualitas (3 baris)** | **192** | **144 (−48, −25%)** |

Semua angka kelipatan 4 (skala spacing project). Isi TIDAK berubah:
pilihan, deskripsi, centang aktif, warna judul aktif (turquoise),
hover baris, radius panel (RADIUS_LG), auto-hide klik luar + Esc,
dan hit rect (ikut rect baris baru otomatis).

### Yang diubah (file:baris)

| Situs | File:baris |
|---|---|
| Helper `dropdown_panel_h(header, row_h, n, bottom_pad)` (pure) | `src/lib.rs` (sesudah `category_card_h`) |
| `draw_theme_menu`: panel 280, `dropdown_panel_h(28, 36, 4, 8)` | `src/app/draw.rs:3905–3909` |
| `draw_theme_menu`: header + baris 28/36, teks judul/deskripsi | `src/app/draw.rs:3912–3960` |
| `draw_quality_menu`: panel 280, `dropdown_panel_h(28, 36, 3, 8)` | `src/app/draw.rs:4004–4008` |
| `draw_quality_menu`: header + baris 28/36, teks judul/deskripsi | `src/app/draw.rs:4011–4058` |

### Tes yang mengunci

- `fix22_dropdown_panel_ringkas` (`src/lib.rs`, mod tests):
  `dropdown_panel_h(28, 36, 4, 8) = 180`,
  `dropdown_panel_h(28, 36, 3, 8) = 144`, plus angka lama
  (240/192) sebagai jangkar supaya tidak balik tanpa sengaja.

### Yang BELUM bisa dibuktikan live

- Tampilan panel baru di layar (teks tidak kepotong/clip di lebar
  280 — dihitung muat: deskripsi terpanjang "Kualitas rendah, hemat
  kuota" f12 ≈ 170px < lebar teks 230px; tapi tetap butuh lihat
  langsung), dan rasa "tidak over" menurut Mr Wan.

## Build + tes (VM, diukur dari file di disk)

- **Tes lib: 202 lulus / 0 gagal / 1 diabaikan** (fix20: 200 —
  +2 tes fix22 baru, keduanya lulus).
- **Tes helper updater (`--bin oasis-updater`): 3 lulus / 0 gagal.**
- **Tes core (`--test core`): 40 lulus / 0 gagal.**
- **Build release gnullvm:**
  `cargo build --release --target x86_64-pc-windows-gnullvm --bin Oasis`
  — jadi. Exe `target/x86_64-pc-windows-gnullvm/release/Oasis.exe`:
  **4.511.232 B**, SHA-256
  `5f4d5af97650fea9268c8f7da1f89315d74e48fa015e0c6f26bc81dea7d1ee13`
  (diukur dari file di disk sesudah build; build pertama sebelum
  restart runtime: 4.511.232 B, SHA
  `f2ded4756ab81879c462765def9caa0313e67854e03e6aec14902760d1e465ee`
  — ukuran sama, SHA beda karena build ulang sesudah `touch`
  lib.rs; isi sumber identik).
- Peringatan build: 4 (bin) + 1 (lib), semuanya pra-ada dan tidak
  terkait perubahan ini (`search_pill_w` tak terpakai, varian
  `SearchPill` tak terkonstruksi, `fetched` tak terbaca, tanda
  kurung berlebih, pola unreachable).
- `cargo fmt --check`: TIDAK dijalankan sebagai rewrite (dilarang
  tugas); check saja menunjukkan 117 hunk — jumlah SAMA dengan HEAD
  sebelum perubahan (pra-ada di repo), nol hunk baru dari baris
  yang diubah di ronde ini.
- Gangguan selama ronde: runtime restart di tengah build release
  pertama (sesi build hilang tanpa hasil, exe belum terbentuk) —
  build diulang dari awal dan selesai (4 mnt 29 dtk).

## File yang diubah

- `src/app/draw.rs` (80 baris berubah: clip 2 strip + 2 menu dropdown)
- `src/lib.rs` (45 baris baru: helper `dropdown_panel_h` + 2 tes fix22)
- `docs/batch56-fix22/REPORT-0156-fix22-rounded-dropdown.md` (laporan ini)

Tidak disentuh: worktree fix21, aplikasi yang jalan di laptop,
sidebar/play/hero CoverColor/peel/History/Library/cover/chevron/audio
(kecuali clip strip yang memang bagiannya), dan tidak ada
push/publish/install.

## Yang masih butuh Mr Wan (live)

1. Buka Jelajah → strip kategori, scroll sampai kartu tersingkap di
   tepi kiri/kanan — sudutnya harus membulat, bukan kotak.
2. Buka halaman artis → strip Albums, cek hal yang sama.
3. Buka Pengaturan → Theme dan Kualitas streaming — dropdown harus
   terasa lebih ringkas, dan teks tidak kepotong.
