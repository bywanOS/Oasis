# REPORT-0156-fix23-chevron-gradient — Pill chevron digradasi transparan ke arah kartu

- **Keputusan desain (Mr Wan 2026-12-20 11:02 WIB, verbatim):** "untuk chevronnya yang ke arah card itu transparansinya 100% cuy, jadi nyatu gitu.. terus ke paling tepi baru agak gelap.."
- **Basis:** fix20 HEAD `e5800b6` (worktree `music-player-bywan-fix20-combined`, branch `fix20-combined`).
- **Branch + worktree baru:** `fix23-chevron-gradient` di `~/workspace/music-player-bywan-fix23-chevron-gradient`. Branch/worktree lain (fix15–fix22) tidak diubah.
- **Status jujur:** kode + build jadi, **BELUM terbukti live**. Tidak ada install, publish, atau push di ronde ini. Tampilan gradasi baru hanya terbukti lewat tes (termasuk simulasi piksel) — bukan screenshot aplikasi.

## Yang berubah

Keputusan lama yang masih terbuka (terima pill-hover 0,45/0,75 apa adanya vs redupin ke ~0,35/0,65) **DIGANTI** instruksi baru ini.

- **Gradasi horizontal di dalam latar pill** (dulu latar solid satu warna): sisi pill yang menghadap kartu **TRANSPARAN 100% (alpha 0)** — nyatu sama kartu, tidak ada latar kelihatan; ke arah tepi paling luar strip baru **AGAK GELAP**.
- **Nilai "agak gelap" yang dipakai di tepi luar:** warna gelap pill yang sama seperti sebelumnya, `(0,02 / 0,05 / 0,07)`, dengan alpha = alpha hover fix18 (`bg_a`): **0,25** pas mouse di atas strip, **0,45** pas mouse tepat di atas pill. Jadi gelap maksimalnya **TIDAK berubah** dari fix18 — cuma memudar ke 0 ke arah kartu. Bukan hitam pekat, dan bukan nilai alpha baru.
- **Arah gradasi (tergantung sisi pill):**
  - Pill kiri (di tepi kiri strip, kartu di kanannya): gelap di kiri → transparan di kanan.
  - Pill kanan (di tepi kanan strip, kartu di kirinya): transparan di kiri → gelap di kanan.
- **Glyph ">" tetap** seperti sekarang (Lucide chevron 28px, putih, alpha `ch_a` fix18).

## Di file/fungsi apa

- `src/lib.rs` — baru, pure:
  - `SLIDE_PILL_RGB: (f32, f32, f32) = (0.02, 0.05, 0.07)` — warna gelap latar pill (dulu literal di `draw.rs`, sekarang satu sumber).
  - `slide_pill_gradient_ends(left: bool, bg_a: f32) -> (f32, f32)` — mengembalikan (alpha tepi kiri, alpha tepi kanan): pill kiri → `(bg_a, 0.0)`, pill kanan → `(0.0, bg_a)`, `bg_a` di-clamp 0..1.
- `src/app/draw.rs` — `draw_slide_pill` (satu-satunya tempat gambar pill; 12 panggilan di 6 strip tetap sama): latar solid `self.rr(r, 24.0, brush(color(0.02, 0.05, 0.07, bg_a)))` diganti gradasi D2D asli lewat helper `grad_diag` yang sudah ada (dipakai juga kartu/hero):
  - `grad_diag(r, 24.0, (r.left, cy), (r.right, cy), &[(0.0, SLIDE_PILL_RGB, a_left), (1.0, SLIDE_PILL_RGB, a_right)])` — stop dari `slide_pill_gradient_ends(left, bg_a)`, radius 24 tetap.
- **TIDAK berubah:** `slide_pill_alpha` (fix18: di luar strip (0,0) sembunyi; di atas strip (0,25/0,60) pudar; di atas pill (0,45/0,75) naik sedikit), `slide_pill_anim_alpha` (fade animasi 1400 ms), perilaku klik (hit tetap didaftar walau pill tidak kelihatan — klik zona chevron tetap geser strip), bentuk pill (lebar 40, glyph 28, radius 24), durasi animasi 1400 ms, dan semua yang sudah dikonfirmasi fix (sidebar, play, hero CoverColor, peel, History/Library solid, cover, audio).

## Verifikasi (diukur sendiri, bukan klaim worker)

- **Tes `cargo test` (semua hijau):** lib **201 lulus / 0 gagal / 1 diabaikan** (200 fix20 + 1 baru fix23), helper updater **3 lulus**, core **40 lulus**, bin/probe/doc 0.
- **Tes baru** `slide_pill_gradient_transparan_ke_kartu_gelap_ke_tepi` (di `src/lib.rs`, mengunci nilai supaya tidak regresi diam-diam):
  - Ujung-ujung: pill kiri `(0,25 / 0,0)` dan `(0,45 / 0,0)`; pill kanan cermin `(0,0 / 0,25)` dan `(0,0 / 0,45)`; `bg_a` 0 → `(0,0)` di kedua sisi.
  - Ujung luar gradasi = alpha hover fix18 yang sama (diambil dari `slide_pill_alpha`, bukan nilai karangan) untuk kedua keadaan hover.
  - **Bukti piksel:** simulasi interpolasi linear D2D (dua stop + CLAMP) sepanjang lebar pill 40px, alpha diukur tiap piksel. Pill kiri bg 0,25: piksel tepi luar ~0,247, piksel tengah ~0,122 (≈ 0,125), piksel tepi kartu ~0,003 (< 0,02), menurun monoton ke arah kartu. Pill kanan bg 0,45: cermin — naik monoton, piksel tepi kartu < 0,02, piksel tepi luar ~0,444 (≈ 0,45). Catatan jujur: ini simulasi matematika stop gradasi yang sama dengan yang dikirim ke D2D — bukan tangkapan piksel layar aplikasi (tidak ada render D2D di VM).
- **Build release gnullvm:** `cargo build --release --target x86_64-pc-windows-gnullvm`, selesai 9m 36s, exit 0.
  - Exe: `target/x86_64-pc-windows-gnullvm/release/Oasis.exe`
  - **4.511.744 B, SHA-256 `b4485662e19fb0edb3bfdfcb435c1ef3bd782c6b69f3bb7d74b12483cc13b147`** (diukur dari file di disk; ukuran sama dengan fix20 4.511.744 B, hash beda — hash berubah tiap rebuild).
  - Warning: lib **1** (`unreachable pattern` di `src/romanize.rs:10`, pra-ada — file tidak disentuh ronde ini) + bin **4** (semuanya lama, yang terlihat di ekor output: `SearchPill` dead_code di `src/app/mod.rs` — pra-ada, sama seperti laporan fix20). Nol warning baru di file ronde ini.
- **`cargo fmt --check`:** 117 diff, **sama persis dengan baseline fix20** (per file identik: draw.rs 54, lib.rs 11, core 32, dst). Nol diff baru — satu diff baru sempat muncul dari baris baru lalu sudah dibetulkan sebelum build. `cargo fmt` (rewrite) TIDAK dijalankan, sesuai aturan.
- **Bukti kode di hasil (grep):** `slide_pill_gradient_ends` di `src/lib.rs:1188`; `SLIDE_PILL_RGB` di `src/lib.rs:1167`; `grad_diag(` di `draw_slide_pill` (`src/app/draw.rs`); 13 kemunculan `draw_slide_pill(` (definisi + 12 panggilan, sama seperti fix20); `slide_pill_alpha` dan `slide_pill_anim_alpha` tidak diubah.

## Commit

- `684a102` fix23-chevron-gradient: pill chevron digradasi transparan ke arah kartu (exe b4485662, lib 201/core 40)
- (laporan ini: commit ini — mengisi hash commit kode di atas)

## Yang masih butuh Mr Wan / ronde berikut

1. Install + cek live build ini (ronde terpisah): pill chevron nyatu sama kartu di sisi dalam (tidak ada latar kelihatan) dan agak gelap cuma di tepi paling luar; hover fix18 tetap (hilang di luar strip, pudar di atas strip, naik sedikit di atas pill); klik tetap geser strip.
2. Keputusan desain kalau sudah lihat live: gelap tepi luar 0,25/0,45 sudah pas, atau mau lebih gelap/lebih redup — nilai itu sekarang satu tempat (`slide_pill_gradient_ends` + `slide_pill_alpha`), gampang diubah.
3. Push fix15–fix20 sudah DIBUKA Mr Wan 11:19 WIB (publish fix20 jalan, fix21–fix24 tidak ikut) — fix23 ini **TIDAK** ikut push/publish itu; push fix23 nunggu ACC terpisah sesudah terbukti live.
