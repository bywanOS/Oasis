# REPORT-0156-fix26-combined — Gabung fix21 + fix22 ke atas fix25 jadi satu build

- **Status jujur: kode + build jadi, BELUM terbukti live.** Tidak ada install, tidak ada publish, tidak ada push di ronde ini.
- **Branch:** `fix26-combined`, worktree `~/workspace/music-player-bywan-fix26-combined`, dari fix25 HEAD `9d61d65`.
- **Perintah Mr Wan (11:52 WIB, tap "Gabung semuanya jadi fix26"):** fix26 = fix21 (bahasa) + fix22 (rounded/dropdown) + fix23 (chevron gradasi) + fix24 (seek line).

## Kenapa digabung

fix21–fix24 adalah branch PARALEL dari fix20. Install satu branch sendirian menimpa branch lain yang sudah ter-install (terbukti: install fix24 sendirian akan menimpa fix23 yang barusan ter-install + terverifikasi live — worker install fix24 distop 11:50 WIB sebelum install apa pun). fix25 sudah menggabung fix23 + fix24; ronde ini menggabung fix21 + fix22 ke atasnya, jadi satu build berisi keempat fix.

## Merge

- `2ffbd63` — gabung fix21-language (HEAD `a12d0b8`), `--no-ff`.
- `c3cde0e` — gabung fix22-rounded-dropdown (HEAD `998db5a`), `--no-ff`.
- **Diff gabungan vs fix25 = +4506/−862, persis jumlah kedua branch** (fix21 +4206/−830, fix22 +300/−32) — tidak ada baris yang hilang. 11 file.

## Konflik: 2, keduanya di `src/app/draw.rs` — diselesaikan, tidak ada isi fix yang dibuang

1. **Deskripsi menu Timeline seek** (fix21 vs fix24). HEAD (fix25) punya string hardcoded fix24 `"Garis lurus + garis pasir"`; fix21 punya `self.tr(T::TimelineLineDesc)` — tapi `locale.rs` fix21 masih berisi teks LAMA `"Garis lurus + titik pasir"`. Kalau diambil mentah-mentah, teks menu fix24 mundur. Resolusi: ambil sisi fix21 (panggilan `tr()`), LALU perbarui `src/locale.rs:579` `TimelineLineDesc` jadi `("Garis lurus + garis pasir", "Straight line + sand line")` — teks fix24 dipertahankan di kedua bahasa.
2. **Header menu Theme** (fix21 vs fix22). HEAD punya `theme_names(self.ui_lang)` / `theme_descs(self.ui_lang)` + ukuran lama (panel 300, header 40, baris 48); fix22 punya `theme_names()` / `theme_descs()` tanpa argumen bahasa + ukuran ringkas. Resolusi: gabungkan — panggilan ber-bahasa fix21 (`theme_names(self.ui_lang)`, fungsi di `src/app/mod.rs:116/121`, param `Lang`) + ukuran ringkas fix22 (panel 280, `oasis::dropdown_panel_h(28.0, 36.0, 4.0, 8.0)`). Menu Kualitas auto-merge benar (opts terjemahan fix21 + ukuran ringkas fix22). Pitch baris Theme hasil gabung terverifikasi 36.0, identik dengan branch fix22.

## Verifikasi sendiri (bukan cuma klaim)

- **Tes — self-run, semua hijau:** lib **211 lulus / 0 gagal / 1 diabaikan** (200 fix20 + 1 fix23 + 1 fix24 + 7 fix21 + 2 fix22), helper updater **3 lulus**, core **40 lulus**. Tes baru terkonfirmasi nama-per-nama: fix21 7 (`fix21_footer_home_jamak_inggris`, `fix21_sidebar_foot_teks_inggris`, `fix21_helper_tr_ganti_placeholder_urut`, `fix21_label_bahasa_tidak_dikenal_jadi_indonesia`, `fix21_terjemahan_inggris_beda_dari_indonesia`, `fix21_tabel_lengkap_kedua_bahasa`, `ringkasan_bahasa_inggris`), fix22 2 (`fix22_peel_rect_kartu_tepi_sudutnya_di_luar_layar`, `fix22_dropdown_panel_ringkas`), fix23 1 (`slide_pill_gradient_transparan_ke_kartu_gelap_ke_tepi`), fix24 1 (`seek_line_x_di_ujung_progress_dijepit_tepi`).
- **Build release gnullvm: exit 0** (3m 14s). Exe `target/x86_64-pc-windows-gnullvm/release/Oasis.exe` = **4.556.800 B, SHA-256 `7876eb4336300d2ce409adf11bf7d395023a80f4cab174efbd7e1380c4c9d632`** (diukur dari disk). 4 warning build, semua lama (`SearchPill` dead code, unused_assignments).
- **Keempat isi ada di hasil gabung (grep):**
  - fix21: `ui_language` di `settings.rs:94/318`, `src/locale.rs` baru (79 KB, 500 pasangan kunci).
  - fix22: `push_rounded_clip(strip_r, RADIUS)` di 6 situs (4 fix16 + 2 fix22: strip album artis + strip kategori Browse), `dropdown_panel_h` di `src/lib.rs:1320`.
  - fix23: `slide_pill_gradient_ends` + `SLIDE_PILL_RGB` di `src/lib.rs:1204-1225`.
  - fix24: `seek_line_x` di `src/lib.rs:375`, dipakai `src/app/draw.rs:3803`.
- **`cargo fmt --check`: 120 diff = hitungan fix21 persis** (baseline fix20 117 + 3 pecahan hunk kode lama dari fix21). Nol diff baru ronde ini; tidak ada diff di dekat baris resolusi konflik (draw.rs 38xx–39xx, locale.rs 57x). `cargo fmt` (rewrite) tidak dijalankan.
- **Worktree lain tidak disentuh:** fix21 (`a12d0b8`), fix22 (`998db5a`), fix23 (`1086ff5`), fix24 (`5ca97c7`), fix25 (`9d61d65`) masing-masing di branch + worktree sendiri.

## Isi fix26 (ringkas — detail di laporan tiap fix)

- fix21: baris Bahasa di Pengaturan (APPEARANCE, sesudah Theme), dropdown Indonesia/English, default Indonesia, ganti bahasa tanpa restart, tersimpan `settings.json` (`ui_language`). Sistem i18n baru 458 kunci, 563 call site.
- fix22: clip strip kategori Browse + strip album halaman artis rounded radius 14; dropdown Theme 240→180, Kualitas 192→144 (−25%), isi tetap.
- fix23: pill chevron gradasi — sisi kartu transparan 100%, tepi luar agak gelap.
- fix24: titik playhead dibuang, garis vertikal pasir 2px di semua timeline seek.

## Yang belum terverifikasi / butuh keputusan

1. **Belum terbukti live** — perlu ronde install + cek live (izin per-install terpisah): Bahasa Inggris langsung ganti UI; sudut strip membulat di tepi; chevron gradasi; garis seek pasir; regresi (sidebar, play, Home/History/Library solid, cover, hero CoverColor).
2. **Push:** fix26 TIDAK ikut publish fix20 (hold push dicabut 11:19 WIB hanya untuk fix15–fix20). Push fix26 butuh ACC terpisah sesudah terbukti live.
3. Terjemahan Inggris fix21 belum dibaca penutur asli — kalau kaku, revisi kata, bukan kode.
