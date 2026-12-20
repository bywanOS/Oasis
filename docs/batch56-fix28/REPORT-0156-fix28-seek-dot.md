# REPORT-0156-fix28-seek-dot — Garis seek balik jadi titik

- Perintah Mr Wan 2026-12-20 22:53 WIB: "klo untuk garis tetep titik aja cuy.." + screenshot player bar (garis pasir vertikal di 0:00).
- Branch `fix28-seek-dot`, dari fix27 HEAD `5a96c91`. Worktree `~/workspace/music-player-bywan-fix28-seek-dot`.
- Status: kode + build selesai, BELUM terbukti live. TIDAK ADA install, TIDAK ADA publish, TIDAK ADA push.

## 1. Yang diubah (revert fix24)

Titik playhead pra-fix24 digambar di SATU tempat, `draw_seek_style` — jadi satu perubahan di sana mengembalikan titik di semua gaya + semua pemanggil (player bar, fullscreen Now Playing, mini player, preview 4 gaya di menu Timeline seek). Tray flyout punya gambar seek sendiri (`draw_flyout` di `src/app/flyout.rs`), diubah terpisah.

### `src/app/draw.rs` — `draw_seek_style`
- Blok garis fix24 dibuang: `seek_line_x` + `rr(px-1, seek.top, px+1, seek.bottom)` pasir 2px setinggi area seek.
- Titik balik, nilai persis pra-fix24: lingkaran turquoise r7 + inti pasir r3,5 di tengah vertikal (`cy`):
  ```rust
  let px = oasis::seek_dot_x(seek.left, wdt, ratio);
  self.circle(px, cy, 7.0, &self.brush(color(TURQ().0, TURQ().1, TURQ().2, 1.0)));
  self.circle(px, cy, 3.5, &self.brush(color(SAND().0, SAND().1, SAND().2, 1.0)));
  ```
- Komentar gaya Garis dikembalikan ke pra-fix24: "sampai tengah thumb (thumb menutup ujung kapsul progress, tidak ada celah/nub)".
- Komentar slot player bar dikembalikan: "amplitudo maks ~17, thumb r7".
- Komentar hit fullscreen dikembalikan: "thumb r7 di cy by+7 + pita sampai by-10".

### `src/app/flyout.rs` — `draw_flyout` (tray)
- Blok garis fix24 dibuang, titik balik: `fly.circle(px, cy, 7.0, TURQ)` + `fly.circle(px, cy, 3.5, SAND)` di `seek_dot_x(seek.left, sw, ratio)`.
- Metode `TrayFlyout::circle` (FillEllipse) dikembalikan — fix24 menghapusnya — beserta import `D2D1_POINT_2F` + `D2D1_ELLIPSE` (satu baris, sesuai rustfmt).

### `src/locale.rs:579`
- `TimelineLineDesc` kembali: `("Garis lurus + titik pasir", "Straight line + sand dot")` — string Inggris pra-fix24 persis (dicek di worktree fix21, `locale.rs:579`).

### `src/lib.rs` — helper `seek_line_x` → `seek_dot_x`
- Helper DIPERTAHANKAN, dipakai untuk posisi x titik di kedua tempat gambar. Nama diubah jadi `seek_dot_x` supaya jujur (bukan garis lagi); satu-satunya pemakai adalah kedua titik itu.
- Perilaku: x = ujung progress, dijepit 1px dari tepi. Jujur: ini beda MAKS 1px dari pra-fix24 di ratio persis 0/1 (dulu x mentah `left + width*ratio`, titik r7 menggantung 7px keluar trek di ujung). Di semua posisi lain hasilnya identik. Jepitan ini sengaja dipertahankan supaya titik tidak keluar trek.
- Tes fix24 `seek_line_x_di_ujung_progress_dijepit_tepi` diganti namanya jadi `seek_dot_x_di_ujung_progress_dijepit_tepi` (assert sama persis, sekarang mengunci posisi x TITIK di ujung progress).

## 2. Yang TIDAK diubah
- Click/drag seek, hit rect, animasi, warna progres sebelum/sesudah posisi (terang vs redup) — semua tetap.
- Keputusan fix24 yang masih terbuka (garis 40px vs ~14px di tengah) sekarang MOOT — dia memilih titik.
- Tidak ada file lain yang disentuh. Fix27/fix26 worktree lain tidak disentuh.

## 3. Verifikasi sendiri (bukan cuma klaim)
- Build release gnullvm: exit 0 (3m 08s). Exe `target/x86_64-pc-windows-gnullvm/release/Oasis.exe` = **4.556.800 B, SHA-256 `59e7f42bd3d31cf6f3c9b7517ec9b46b79cff26e76b4e6d793c8e9c4f586dc60`** (diukur dari disk). Ukuran sama dengan fix27 (4.556.800 B), hash beda — wajar, kode berubah.
- Tes: lib **212 lulus / 0 gagal / 1 diabaikan** (sama seperti fix27; tes dot yang diganti namanya ikut lulus), helper updater **3 lulus**, core **40 lulus**. Semua self-run.
- `cargo fmt --check`: **120 diff** = baseline fix27 persis, nol diff baru. Satu diff baru sempat muncul di import flyout (saya tulis 2 baris) — diperbaiki jadi 1 baris seperti aslinya, hitungan kembali ke baseline. `cargo fmt` (rewrite) TIDAK dijalankan.
- Warning: bin 4 + lib 1, semua lama (baseline fix27: `SearchPill` dead code, `search_pill_w`/`fetched`, parens `mod.rs`, romanize unreachable pattern). Nol warning baru.
- Grep bukti: `seek_dot_x` di `draw.rs:3802` + `flyout.rs:589` + definisi `lib.rs:374` + tes `lib.rs:2756`; nol sisa `seek_line_x` / `garis pasir` di `src/` (yang tersisa hanya kata "fix24" di 3 komentar penjelas revert); teks menu `locale.rs:579` = titik pasir ID + EN.

## 4. Diff
- 4 file, +77/−52: `src/app/draw.rs`, `src/app/flyout.rs`, `src/lib.rs`, `src/locale.rs` (+ laporan ini).
- Commit: `fix28-seek-dot: garis seek balik jadi titik (exe 59e7f42b, lib 212/core 40)`.

## 5. Yang masih butuh Mr Wan
- Install + cek live (izin per-install terpisah): titik turquoise r7 + inti pasir r3,5 muncul lagi di player bar di semua posisi, teks menu Timeline seek kembali "Garis lurus + titik pasir", preview 4 gaya di menu ikut bertitik, tray flyout bertitik.
- Push fix28 butuh ACC terpisah sesudah terbukti live.
