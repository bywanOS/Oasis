# REPORT-0156-fix25-combined — Gabung fix23 + fix24 jadi satu build

- **Status jujur: kode + build jadi, BELUM terbukti live.** Tidak ada install, tidak ada publish, tidak ada push di ronde ini.
- **Branch:** `fix25-combined`, worktree `~/workspace/music-player-bywan-fix25-combined`, dari fix20 HEAD `e5800b6`.
- **Merge (keduanya `--no-ff`):** `3091f59` (fix23-chevron-gradient, HEAD `1086ff5`) + `3f4eb0e` (fix24-seek-line, HEAD `5ca97c7`).

## Kenapa digabung

fix23 dan fix24 adalah branch PARALEL dari fix20. Install fix24 sendirian akan MENIMPA fix23 yang barusan ter-install + terverifikasi live di laptop (chevron gradasi). Jadi keduanya digabung dulu jadi satu build, baru di-install (install butuh izin per-install terpisah).

**fix25 = fix23 + fix24 SAJA** — bukan gabungan semuanya. Gabungan semuanya (fix21 + fix22 + fix23 + fix24) = fix26, digabung sesudah fix25 kelar (disetujui Mr Wan 11:52 WIB, tugas terpisah).

## Konflik: NOL

Kedua merge auto-merge bersih (`ort` strategy), tanpa resolusi manual. Diff gabungan vs `e5800b6` = **+379/−44**, persis jumlah kedua branch (fix23 +190/−2, fix24 +189/−42). Tidak ada baris salah satu fix yang hilang.

| File | Perubahan |
|---|---|
| `src/lib.rs` | +141 (fix23: `slide_pill_gradient_ends` + `SLIDE_PILL_RGB`; fix24: `seek_line_x` + tes) |
| `src/app/draw.rs` | +69/−~ (fix23: gradasi `draw_slide_pill`; fix24: `draw_seek_style` garis pasir) |
| `src/app/flyout.rs` | −36/+ (fix24: garis pasir, hapus helper `circle` + import tak terpakai) |
| `docs/batch56-fix23/REPORT-0156-fix23-chevron-gradient.md` | laporan fix23 (51 baris) |
| `docs/batch56-fix24/REPORT-0156-fix24-seek-line.md` | laporan fix24 (126 baris) |

## Isi gabungan

**fix23 — chevron gradasi transparan** (keputusan Mr Wan 11:02 WIB): pill chevron digradasi horizontal — sisi menghadap kartu TRANSPARAN 100% (alpha 0, nyatu sama kartu), ke tepi luar agak gelap (warna pill `(0,02 / 0,05 / 0,07)`, alpha = alpha hover fix18 0,25/0,45). Arah dibalik per sisi. Hover fix18 + klik + bentuk pill (40/28/24) + animasi 1400 ms tidak berubah. Sudah ter-install + terverifikasi live di laptop sebelum digabung (ronde install fix23, 11:41–11:48 WIB).

**fix24 — playhead garis pasir tanpa titik** (permintaan Mr Wan 11:09 WIB): titik playhead dibuang, diganti garis vertikal PASIR 2px (SAND ≈ #F2C078) di semua timeline seek — player bar (slot 40px), fullscreen Now Playing (34px), mini player (24px), flyout tray, + preview 4 gaya di menu ("Garis lurus + garis pasir"). Klik/drag seek, hit rect, animasi tidak berubah.

## Verifikasi (dijalankan sendiri, bukan klaim worker)

- **Tes lib: 202 lulus / 0 gagal / 1 diabaikan** (200 fix20 + 1 tes baru fix23 + 1 tes baru fix24). Tes baru: `slide_pill_gradient_transparan_ke_kartu_gelap_ke_tepi` + `seek_line_x_di_ujung_progress_dijepit_tepi`.
- **Helper updater: 3 lulus. Core: 40 lulus.**
- **Build release gnullvm: exit 0** (3m 22s). Exe `target/x86_64-pc-windows-gnullvm/release/Oasis.exe` = **4.511.744 B, SHA-256 `0bbd690ba4fbf679dc3cee8cb238e047f33068077b76e0e9087a2f43a62c7e2c`** (diukur dari disk). 4 warning build, semua lama (`search_pill_w`/`SearchPill` dead code, unused_assignments).
- **Bukti kode di hasil gabung (grep):** `slide_pill_gradient_ends` (lib.rs:1202), `SLIDE_PILL_RGB` (lib.rs:1181), `grad_diag` di `draw_slide_pill` (draw.rs:1877), `seek_line_x` (lib.rs:374), `draw_seek_style` (draw.rs:3668), `"Garis lurus + garis pasir"` (draw.rs:3815).
- **`cargo fmt --check`: 117 diff = baseline fix20 persis, nol diff baru** (distribusi sama: draw.rs 54, core.rs 32, lib.rs 11, actions.rs 8, innertube.rs 7, nav.rs 3, artist_thumbs.rs 1, mod.rs 1). `cargo fmt` (rewrite) tidak dijalankan.
- **Worktree lain tidak disentuh:** fix21, fix22, fix23, fix24 masing-masing di branch + worktree sendiri; diff fix25 hanya di branch ini.

## Yang belum / butuh keputusan

1. **Install + cek live** (izin per-install terpisah): chevron gradasi + garis seek pasir tampil di build yang sama; klik/drag seek + klik chevron tetap jalan; regresi (sidebar, play, Home solid, History/Library solid, cover, hero CoverColor).
2. **Push fix25 butuh ACC terpisah** sesudah terbukti live.
3. **fix26 (berikutnya, sudah disetujui):** fix21 (bahasa) + fix22 (rounded/dropdown) digabung ke atas fix25 — tugas terpisah, jangan dicampur ke ronde ini.
