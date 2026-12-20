# REPORT-0156-fix27-playback-overlap — Betulin header PLAYBACK menumpuk deskripsi Timeline seek

- **Status jujur: kode + build jadi, BELUM terbukti live.** Tidak ada install, tidak ada publish, tidak ada push di ronde ini.
- **Branch:** `fix27-playback-overlap`, worktree `~/workspace/music-player-bywan-fix27-playback-overlap`, dari fix26 HEAD `df364bf`.
- **Perintah Mr Wan (19:34 WIB 2026-12-20, tap "Betulin overlap PLAYBACK dulu"):** betulin dulu sebelum push fix26.

## Masalah (terbukti live di ronde fix26, 12:47–13:23 WIB)

Header seksi "PLAYBACK" di Pengaturan digambar TEPAT DI ATAS teks deskripsi baris "Timeline seek" ("Gaya seek player bar + fullscreen, ada preview.") — dua-duanya jadi susah dibaca. Terbukti di 2 posisi scroll berbeda + zoom. Bukti: `~/workspace/oasis-fix26-zoom-playback-overlap.png` — di screenshot itu judul "PLAYBACK" (turquoise) menimpa teks deskripsi yang redup, dan tepi atas kartu PLAYBACK memotong dropdown "Gelombang" baris Timeline seek.

## Akar masalah — terbukti dari kode, bukan tebakan

Dugaan awal ("fix21 nambah baris Bahasa +60px tanpa geser header PLAYBACK") BENAR, dan mekanismenya tepatnya begini — satu angka yang hidup di DUA tempat, satu situs ketinggalan:

- Tiap seksi Pengaturan digambar `set_section(x, w, y, judul, rows)` — kartu setinggi `44 + rows*60 + 12`, baris pertama mulai `y + 44`. Sesudah seksi, pemanggil maju manual `y += 44.0 + N * 60.0 + 24.0`.
- Sebelum fix21, APPEARANCE punya 7 baris: `set_section(..., 7.0)` + `y += 44.0 + 7.0 * 60.0 + 24.0` — konsisten.
- fix21 (commit `a12d0b8`, diff lawan `e5800b6`) menambah baris Bahasa: `set_section` jadi `8.0`, `total_h` 3328 → 3388, komentar jadi "(8 baris)" — TAPI `y +=` sesudah APPEARANCE tetap `7.0`. Kartu APPEARANCE jadi 60px lebih tinggi dari langkah majunya.
- Hitungan posisi (koordinat isi scroll, jadi sama di posisi scroll mana pun — cocok dengan bukti live):
  - APPEARANCE mulai Y0. Baris Timeline seek (baris ke-8) di `Y0+44+7*60 = Y0+464`; deskripsinya di `Y0+494..Y0+514`.
  - PLAYBACK mulai `Y0+44+7*60+24 = Y0+488` (seharusnya `Y0+548`); judulnya di `Y0+500..Y0+528`.
  - Tumpang tindih `Y0+500..Y0+514` (14px) — persis yang kelihatan di screenshot. Kartu PLAYBACK juga menutup paruh bawah baris Timeline seek (`Y0+488..Y0+524`).

## Perbaikan

Bukan sekadar ganti 7.0 → 8.0 di satu baris (itu cuma mengulang pola yang sama — lain kali nambah baris, bisa ketinggalan lagi). Angka itu sekarang hidup di SATU tempat saja:

- `src/settings.rs`: fungsi murni baru `section_geom(y, rows) -> (row_y, next_y)` = `(y + 44.0, y + 44.0 + rows * 60.0 + 24.0)`, dengan komentar yang menjelaskan larangan hitung manual. Ditaruh di lib (bukan draw.rs) supaya tesnya ikut `cargo test --lib` — `src/app` cuma ada di binari Windows, tes di sana tidak jalan di VM.
- `src/app/draw.rs` `set_section` sekarang mengembalikan `(row_y, next_y)` dari `section_geom` (kartu digambar sampai `next_y - 12.0`, persis tinggi lama `44 + rows*60 + 12`).
- 12 situs panggil `set_section` di `draw_settings` dipecah jadi `(ry, next_y)`, dan 11 hitungan `y += 44.0 + N * 60.0 + 24.0` diganti `y = next_y`. Angka baris cuma muncul sekali per seksi (di argumen `set_section`) — advance tidak bisa meleset lagi.
- Bonus bersih-bersih: `ry += 120.0` di ujung seksi ACCOUNT dihapus — baris mati (ry sesudahnya tidak pernah dibaca; seksi berikut pakai `next_y`). Baris itu mati juga di fix26, tapi refactor ini yang memunculkan warning `unused_assignments`-nya. Perilaku tidak berubah.
- `total_h` TIDAK diubah: isi sesudah fix = 3324 + `rec_rows`*60, `total_h` = 3388 + `rec_rows`*60, sisa 64px — sama seperti sebelum fix21. About tetap bisa di-scroll penuh.

## Audit seksi lain di Pengaturan (cacat sekelas)

Semua 12 seksi diperiksa tiga angka: argumen `set_section`, jumlah baris yang benar-benar digambar, dan langkah maju. Hasil: **hanya APPEARANCE yang salah**. Yang lain sudah konsisten sebelum ronde ini (dan sekarang konsisten karena konstruksi):

| Seksi | `set_section` | Baris digambar | Keterangan |
|---|---|---|---|
| NOTIFICATIONS | 1.0 | 1 | SMTC |
| APPEARANCE | 8.0 | 8 | Theme, Bahasa, Rounded, segmented, HeroAuto, KeepScreen, ReduceMotion, TimelineSeek — **advance lama 7.0, ini bugnya** |
| PLAYBACK | 7.0 | 7 | Crossfade, slider Crossfade, Shuffle, Repeat, Autoplay, HideExplicit, HideVideo |
| AUDIO QUALITY | 5.0 | 5 | Streaming, Download, MV, Output, Volume |
| EQUALIZER | 1.0 | 1 | |
| CONTENT | 1.0 | 1 | |
| REKOMENDASI | rec_rows | rec_rows | |
| LYRICS | 8.0 | 8 | TranslateLang makan 2 baris (`ry += 120.0`), sudah dihitung |
| WINDOWS | 3.0 | 3 | |
| STORAGE | 2.0 | 2 | |
| ACCOUNT | 3.0 | 3 | baris update makan 2 baris (`ry += 120.0`), sudah dihitung |
| ABOUT | 3.0 | 3 | logo + 3 baris teks, muat di kartu (158 < 236) |

## Yang TIDAK diubah (sesuai perintah)

- fix21 (bahasa), fix22 (rounded/dropdown), fix23 (chevron gradasi), fix24 (seek line): tidak disentuh — kecuali `set_section`, yang dipakai semua seksi tapi geometrinya dipertahankan persis (kartu + judul + baris pertama di posisi yang sama untuk semua seksi yang sudah benar).
- Celah i18n fix21 ("Lokal" tidak diterjemahkan di mode English; header panel Now Playing tidak diterjemahkan di mode Indonesia): TIDAK dikerjakan — ronde terpisah.

## Verifikasi sendiri (bukan cuma klaim)

- **Tes — semua hijau:** lib **212 lulus / 0 gagal / 1 diabaikan** (fix26: 211 → +1 tes baru `settings::tests::settings_sections_do_not_overlap`), helper updater **3 lulus**, core **40 lulus**. Tes baru memeriksa ke-12 seksi: deskripsi baris terakhir harus berakhir sebelum judul seksi berikut mulai DAN tetap di dalam kartunya; plus angka kunci APPEARANCE 8 baris → seksi berikut di 548, bukan 488 (angka 7.0 lama bikin judul PLAYBACK mulai 500 < deskripsi 514). Tes ini sengaja di lib — kalau ditaruh di draw.rs (binari Windows), `cargo test` di VM tidak akan pernah menjalankannya.
- **Build release gnullvm: exit 0** (2m 22s; build pertama mati di tengah karena service restart, diulang dari awal sampai selesai). Exe `target/x86_64-pc-windows-gnullvm/release/Oasis.exe` = **4.556.800 B, SHA-256 `b84b0b40c6380c413185ba458af38b8a46d270e4a90f140abbfccd2c3a9be402`** (diukur dari disk). Ukuran sama dengan fix26 (4.556.800 B), hash beda.
- **Warning: 4 bin + 1 lib, semua lama** (sama persis dengan baseline fix26 yang di-build ulang buat perbandingan: `search_pill_w` dead code, `SearchPill` dead code, `fetched` unused_assignments, parens `mod.rs`, romanize unreachable pattern). Sempat muncul 1 warning baru (`ry` di ACCOUNT) — itu baris mati di atas, sudah dihapus, hitungan kembali ke baseline.
- **`cargo fmt --check`: 120 diff = hitungan fix26 persis** (dibandingkan hunk-per-hunk dengan baseline fix26: hanya geser nomor baris + isi 2 baris yang memang diubah ronde ini; nol hunk baru, nol diff di `settings.rs` dan di baris baru draw.rs). `cargo fmt` (rewrite) tidak dijalankan.
- **Diff ronde ini: 2 file, +94/−27** (`src/app/draw.rs` + `src/settings.rs`).

## Yang belum terverifikasi / butuh keputusan

1. **Belum terbukti live** — perlu ronde install + cek live (izin per-install terpisah): judul PLAYBACK tidak lagi menumpuk deskripsi Timeline seek di posisi scroll mana pun; regresi seksi lain (kartu + judul + baris tetap di tempatnya).
2. **Push:** fix27 butuh ACC terpisah sesudah terbukti live. Push fix26 tetap ditahan sampai overlap ini kelar + terbukti live (perintah Mr Wan 19:34 WIB).
