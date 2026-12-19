# REPORT — fix15-threshold: ambang sidebar (Search + "Your Library" hilang di 1180×760)

- Commit: `93fc84b` di branch `fix15-sidebar`, worktree `music-player-bywan-fix15-sidebar` (dari `51fc04c`).
- Status jujur: **FIX, TERBUKTI LIVE** di laptop Mr Wan (screenshot 1180×760 + maximized). Bukan klaim VM.
- TIDAK push, TIDAK publish, TIDAK sentuh GitHub. Setup baru hanya di laptop (staging), bukan release.

## 1. Vonis live sebelum fix (build 51fc04c)

- Maximized (1920×1032): sidebar = replika lengkap (Search + "Your Library" muncul).
- Normal 1180×760: kotak Search + header "Your Library" HILANG (bukti lama `oasis-fix15-shot4.png`).
- Yang lain sudah fix: brand di panel, toggle kiri, back/forward lingkaran, nav full-width, chip Library, footer kontekstual, "Antrean N" hilang, rail ciut 56px.

## 2. Akar masalah — diagnosis tugas DIREVISI

Diagnosis awal (salah): ambang 631 dihitung dari `panel_top=8` sementara `panel_bottom` sudah dikurangi titlebar (~40px), jadi harus dikoreksi -40 (ambang 591) atau pakai koordinat window.

Pemeriksaan kode membuktikan diagnosis itu salah, dan fix yang disarankan itu BERBAHAYA:

- Panel, anggaran, penjaga, dan tes semuanya SUDAH konsisten dalam koordinat konten (`draw()` geser transform `TITLEBAR_H=40`; `draw_sidebar(ch)`; `panel_bottom = ch - 100`; anggaran 631 dari `nav_top=52` dst. — semua koordinat konten).
- Anggaran 631 itu TEPAT untuk penjaga lama: baris Playlist berakhir 529, penjaga minta `529 <= group_top - 8 = (pb - 94) - 8`, jadi `pb >= 631`.
- Di jendela 760px, `panel_bottom` konten = 620 — kolom penuh memang 11px kurang. Compact yang menyembunyikan Search+header itu perilaku DESAIN, bukan salah koordinat.
- Kalau ambang digeser ke 591 (atau koordinat window), keputusan jadi "penuh" di pb=620 TAPI penjaga lama (`529 <= 518`) tetap MENYEMBUNYIKAN baris "+ Playlist" — user dapat Search+header tapi kehilangan baris Playlist. Itu regresi, bukan fix. (Juga: jendela 731–756px akan menimpa teks footer ke baris Playlist.)

Akar sebenarnya: anggaran memakai cadangan footer PENUH 94px (14px padding atas + 72px teks + 8px bawah) untuk penjaga, padahal footer tidak punya latar — yang terlihat cuma TEKS-nya di rect `[pb-80, pb-8]`. Padding atas 14px itu kosong, jadi baris Playlist cukup clear kotak teks 80px + gap 8px. Anggaran kelebihan 14px — tepat selisih yang bikin 760px jatuh ke compact.

## 3. Fix (commit 93fc84b, hanya ambang + penjaga — tidak ada yang lain)

- Konstanta baru `SIDEBAR_FOOTER_TEXT_BOX = 80.0` (lib.rs): kotak teks footer = reserve 94 − padding atas 14.
- `sidebar_compact`: penuh `>= 617` (dulu 631), compact pitch-48 `>= 520` (dulu 534), pitch-46 di bawah 520 (sesak di bawah 506, dulu 520). Ciut tidak berubah (448).
- `draw_sidebar`: `group_top` + syarat `show_status` pakai kotak teks 80, bukan cadangan 94. Rect teks footer tidak berubah (`pb - 94 + 14 = pb - 80`).
- Tes diperbarui + regresi `sidebar_compact(620, false) == penuh` (jendela 760px: `pb` konten = 760−140 = 620). Model tes tumpang ikut kotak teks 80; daftar `panel_bottom` diuji ditambah 506/617/620.
- Tidak diubah: ritme Space (nav 52, pitch 48, search 40, divider, header, chip), lebar rail, footer, status, Recents, mode Desktop/HP/Tab (tetap tidak dibuat), installer, APK, tema, player bar, strip, hero, NP.

## 4. Verifikasi VM (saya jalankan sendiri)

- Tes host target (`cargo test`): lib **185 lulus, 0 gagal, 1 diabaikan**; helper updater **3 lulus**; core **40 lulus**. (Tes lib gnullvm hanya bisa compile di VM — binary Windows tidak bisa jalan di Linux; yang dieksekusi di sini adalah tes host target, sama seperti verifikasi fix15.)
- Build release gnullvm: `Oasis.exe` **4.426.752 B, SHA-256 `e3c540a94dd019c0f801d6df871069f69ca188b998adbde5cd94fbfb8055b7b3`** (dari commit 93fc84b). 4 warning build, semuanya lama.
- `git diff`: 2 file, +61/−33 (`src/lib.rs`, `src/app/draw.rs`).

## 5. Installer (dibangun ulang dari exe baru, script 0.1.57 terbukti)

- Backup dulu: `Oasis-Setup-0.1.57-fix15-51fc04c.exe` (3.836.715 B, SHA `544D7CEA…`) + `payload\Oasis.exe.51fc04c.bak` (4.438.528 B, SHA `0813AFAC…`).
- Payload terverifikasi sebelum ISCC: exe baru `E3C540A9…`, updater TERVERIFIKASI `34B5B7F3…` (445.440 B), `WebView2Loader.dll` 160.880 B, `libunwind.dll` 92.160 B, `oasis.ico`.
- ISCC exit 0 ("Successful compile"): `Oasis-Setup-0.1.57-fix15-threshold.exe`, **3.834.987 B, SHA-256 `D7ABCC907C5F064C60701FFCFA4680FF677C934CEA5B8B2F079530C5C54B9E5E`**. Versi tetap 0.1.57.0. File release `Oasis-Setup-0.1.57.exe` (batch14, terpublish) TIDAK tersentuh — output ISCC pakai nama berbeda (`/F`).

## 6. Install ulang + verifikasi live di laptop

- Oasis lama (PID 23680) DIMATIKAN dulu sebelum install (pelajaran tes MSI). Setup `/VERYSILENT` exit 0.
- Ter-install: `C:\Program Files\BywanOS\Oasis\Oasis.exe` 4.426.752 B, hash `E3C540A9…` (cocok); 5 file payload lengkap; Add/Remove "Oasis 0.1.57" ada. Shortcut: TIDAK ADA (Start Menu/Desktop False) — script `.iss` memang tidak punya bagian `[Icons]`, sama seperti install fix15 sebelumnya; bukan kegagalan.
- Launch: `Start-Process` via SSH GAGAL (aplikasi keluar dalam 8 detik — sesi SSH bukan sesi interaktif); yang jalan adalah task `OasisLaunch` (sesi 1). PID baru **21940**, Responding True.
- RAM idle (tidak muter lagu): Private **124 MB**, WorkingSet 52,2 MB. Target <80 MB tetap belum tercapai (sama seperti sebelumnya; fix ini hanya gambar+teks, bukan RAM).

## 7. Verdict live per item

| Item | 1180×760 (shot1) | Maximized 1920×1032 (shot3-max) |
|---|---|---|
| Kotak Search | ✅ MUNCUL | ✅ MUNCUL |
| Header "Your Library" | ✅ MUNCUL | ✅ MUNCUL |
| Baris "+ Playlist" (tidak hilang) | ✅ ada | ✅ ada |
| Brand di panel, toggle kiri, back/forward lingkaran | ✅ | ✅ |
| Nav full-width, chip Library | ✅ | ✅ |
| Footer kontekstual ("Home: 53 lagu + 49 playlist…", angka asli — naik dari 48 karena data dimuat ulang) | ✅ | ✅ |
| "Antrean N" hilang | ✅ | ✅ |
| Rail ciut 56px | tidak dites live ronde ini (jalur kode ciut tidak diubah) | — |

Bukti: `~/workspace/oasis-fix15t-shot1.png` (1180×760), `~/workspace/oasis-fix15t-shot1-sidebar.png` (zoom sidebar), `~/workspace/oasis-fix15t-shot3-max.png` (1920×1032), `~/workspace/oasis-fix15t-shot4-restored.png` (sesudah restore).

## 8. Keadaan akhir laptop

- Oasis jalan PID 21940, window **1180×760 di (462,174), `maximized:false`, sidebar ngembang** (`layout_collapsed:false`, `layout_rail:176.0` di settings.json) — sama seperti sebelum tes. Hero auto-slide (Teh Hijau → Iqro') itu normal.
- Task `OasisMaximize` TIDAK berefek (window tetap 1180×760); yang bekerja `OasisMaximize2` (zoomed-after=True). Restore lewat `OasisRestore` OK.
- TIDAK push / publish / sentuh GitHub. Kalau fix, push tetap menunggu perintah Mr Wan.

## 9. Follow-up yang masih terbuka (bukan dari ronde ini)

- Teks footer "Lagu disukai butuh login Google dulu." dipakai verbatim dari Space walau pengguna sudah login.
- Di bawah panel_bottom 506 (terbuka) kolom tetap sesak — butuh sidebar bisa-scroll.
- RAM idle 124 MB Private, di atas target <80 MB (masalah lama, bukan dari fix ini).
