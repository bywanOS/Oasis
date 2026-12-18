# BUILD-W3 — Batch 12: fix UAC update in-app (pendekatan A)

**Worker:** W3 · **Branch:** `fix12-w3` · **Base:** batch11 HEAD `df13875`
**Worktree:** `~/workspace/music-player-bywan-fix12-w3` (main repo tidak disentuh)
**Acuan:** `~/workspace/oasis-uac-investigation.md` §4A (implementasi persis butir 1–3)
**Mode:** Receipts, Please KAWAL — bukti dulu, klaim belakangan.
**Versi:** tetap 0.1.56 (bump ke 0.1.57 dikerjakan koordinator saat merge).
**Tanggal:** 2026-12-18.

## 0. Ringkasan

Update in-app dari Program Files selama ini pasti gagal dengan jujur
(`swap_file` ditolak Access denied) karena helper diluncurkan tanpa
elevasi. Batch ini meluncurkan helper terelevasi via UAC (`runas`),
menjalankan lagi Oasis TANPA elevasi sesudah update, dan mendokumentasikan
bahwa helper dipatok ke versi installer. Tidak ada perubahan `.iss`,
tidak ada publish manifest, tidak ada install ke laptop, tidak ada push.

## 1. Perubahan per butir

### (a) Helper diluncurkan terelevasi via `runas` — `ShellExecuteExW`

- `src/updater.rs:312` — `pub const UAC_CANCELLED: u32 = 1223`
  (`ERROR_CANCELLED`: user menekan "No"/"Batal" di prompt UAC).
- `src/updater.rs:318-337` — `pub enum ElevatedLaunchError { Cancelled, Failed(u32) }`
  + `message()`: `Cancelled` → persis `"Update dibatalkan di prompt UAC"`;
  `Failed(kode)` → `"Update batal: helper gagal diluncurkan (kode Windows {kode})"`.
  Pesan batal-UAC sengaja TIDAK mengandung kata "gagal" sebagai kesalahan app.
- `src/updater.rs:339-346` — `pub fn classify_elevated_launch_error(code: u32)` (murni):
  1223 → `Cancelled`, kode lain → `Failed(kode)`.
- `src/updater.rs:356-392` — `#[cfg(windows)] pub fn launch_elevated_helper(helper, pending_path)`:
  `SHELLEXECUTEINFOW` dengan `lpVerb = "runas"`, `lpFile` = path helper,
  `lpParameters` = path `pending.json`, `nShow = 0` (SW_HIDE, helper tanpa
  console), `fMask = SEE_MASK_NOCLOSEPROCESS`; gagal → `GetLastError()`
  dipetakan lewat classifier; handle proses helper ditutup segera
  (kita tidak menunggu helper). Stub `#[cfg(not(windows))]` di
  `:400-406` mengembalikan `Failed(0)` (host tes VM Linux).
- `src/app/actions.rs:1138-1176` — `apply_update`: spawn lama
  `Command::new(&helper).arg(&pending_path).spawn()` (:1160-1167 lama)
  DIGANTI `oasis::updater::launch_elevated_helper(&helper, &pending_path)`.
  Urutan dipertahankan: `save_settings()` + `quit = true` + `PostMessageW(WM_CLOSE)`
  HANYA sesudah launch OK; `Err(e)` → `self.status = e.message()`, app
  JANGAN keluar. Dok komentar fungsi diperbarui (:1133-1137).
- `Cargo.toml:71-74` — fitur `Win32_System_Registry` ditambahkan ke crate
  `windows` 0.57 yang SUDAH ADA (bukan dependensi baru): struct
  `SHELLEXECUTEINFOW` butuh fitur itu karena field `hkeyClass: HKEY`.
  Tanpa ini, `ShellExecuteExW` tidak bisa dipakai dari windows 0.57.

### (b) Helper yang terelevasi menjalankan lagi Oasis TANPA elevasi

- **Pilihan: jalur pragmatis `explorer.exe <path Oasis.exe>`** (bukan
  token explorer + `CreateProcessAsUser`). Alasan: helper sengaja dibuat
  tanpa crate oasis / tanpa Win32 (std saja); cara benar butuh Win32 penuh
  di helper dan mengubah arsitektur kecil itu. Explorer jalan
  medium-integrity, jadi anak prosesnya tidak mewarisi token admin helper.
- `src/bin/oasis-updater.rs:302-304` — `fn relaunch_command(exe_path) -> (String, Vec<String>)`
  (murni, tanpa cfg): `("explorer.exe", [exe_path])`. Path berisi spasi
  tetap SATU argumen.
- `src/bin/oasis-updater.rs:411-417` — pemakaian: `Command::new(&exe_path).spawn()`
  lama (:382 lama) DIGANTI `Command::new("explorer.exe").arg(&exe_path).spawn()`.
  Dok modul langkah 5 diperbarui (:18-22) + dok fungsi (:283-301).
- Kelemahan jujur (didokumentasikan di kode): bergantung pada Explorer yang
  jalan (selalu ada di sesi desktop normal); kalau `explorer.exe` gagal
  diluncurkan, Oasis tidak jalan lagi otomatis — tapi `update-result.json`
  sudah tertulis sukses, jadi user tinggal buka Oasis dari shortcut.

### (c) `install_staged_helper` dibiarkan + komentar dokumentasi

- `src/updater.rs:505` (`install_staged_helper`) — KODE TIDAK DIUBAH.
- Komentar dokumentasi ditambahkan di atas fungsi: helper DIPATOK ke versi
  installer; di Program Files `fs::write` ke samping exe ditolak buat proses
  tanpa elevasi, jadi fungsi ini gagal diam-diam (`Err(_) => None`) dan helper
  baru TIDAK PERNAH terpasang lewat jalur in-app — helper baru hanya masuk
  lewat Setup installer (yang jalan terelevasi). Ini keputusan sadar, BUKAN
  bug. Peringatan eksplisit: JANGAN "memperbaiki" ini dengan meluncurkan helper
  kedua yang terelevasi tiap start-up (prompt UAC tiap buka app bukan perilaku
  yang dimau).
- Dok modul `src/updater.rs:14-19` diperbarui: pengecualian aturan
  "semua fungsi di sini murni / tanpa Win32" untuk `launch_elevated_helper`.

## 2. Bukti

### Tes (`cargo test --offline`, log `run-fix12-w3-test.log`)

| Suite | Hasil | Baseline batch 11 |
|---|---|---|
| lib | **152 passed, 0 failed, 1 ignored** | 151 + 1 ignored |
| helper (`oasis-updater`) | **3 passed, 0 failed** | 2 |
| core (`tests/core.rs`) | **37 passed, 0 failed** | 37 |
| doc | 0 passed, 0 failed | 0 |
| **TOTAL** | **192 passed, 0 failed** | 190 |

Tes baru (2, keduanya lulus, keduanya jalan di host VM Linux karena murni):
- `updater::tests::uac_batal_peta_1223_dan_pesan_jujur` (`src/updater.rs`, tes):
  1223 → `Cancelled`, 5/0 → `Failed`, pesan persis, pesan batal-UAC tidak
  mengandung "gagal".
- `tests::relaunch_tanpa_elevasi_lewat_explorer` (`src/bin/oasis-updater.rs`, tes):
  program = `explorer.exe`, argumen = path Oasis.exe utuh (spasi tetap satu
  argumen), program BUKAN path exe-nya langsung.

### Build release Windows (gnullvm, log `run-fix12-w3-build.log`)

Perintah (AGENTS.md repo): `cargo build --offline --release --target
x86_64-pc-windows-gnullvm`, `RUSTFLAGS="-C target-feature=+crt-static -C link-arg=-lunwind"`.
Exit 0, `Finished release in 5m 00s`.

- `target/x86_64-pc-windows-gnullvm/release/Oasis.exe` —
  **4.378.112 B**, SHA-256 `12761fb677648c68cebaac3b41210c8595530840336fca9ccc7053ea55b47218`
- `target/x86_64-pc-windows-gnullvm/release/oasis-updater.exe` —
  **458.240 B**, SHA-256 `2b4c75689ad77b6200b873d7a70b90a7c56441373a85285e09b84559c0cc9884`
- Baseline batch 11: exe SHA `32062201…` (ukuran tidak dicatat di laporan W3
  sebagai pembanding byte; exe ini 4.378.112 B).

### Grep bukti

- `"runas"` ada: `src/updater.rs:374` (`lpVerb`), `src/app/actions.rs:1133,1165`
  (komentar).
- Spawn lama di `apply_update` sudah diganti: `grep "Command::new(&helper)"`
  di `src/app/actions.rs` = TIDAK ADA hasil.
- Relaunch tanpa elevasi ada di updater: `src/bin/oasis-updater.rs:303`
  (`explorer.exe`), `:411-417` (pemakaian). Satu-satunya sisa kemunculan
  `Command::new(&exe_path)` adalah di KOMENTAR dok `relaunch_command`
  (:285), yang menjelaskan kenapa pola lama dilarang — bukan kode.
- `.iss` tidak disentuh, versi tetap 0.1.56, `git status` hanya menunjukkan
  4 file diubah (`Cargo.toml`, `src/app/actions.rs`,
  `src/bin/oasis-updater.rs`, `src/updater.rs`) + folder laporan ini.

### Format

`rustfmt --check --edition 2021` pada `src/updater.rs` +
`src/bin/oasis-updater.rs`: BERSIH sesudah merapikan baris baru saya.
`src/app/actions.rs` masih punya diff pre-existing (mis. `:606`, `:2422`)
— TIDAK disentuh, sesuai aturan (W2: diff pre-existing bukan urusan worker).
`cargo fmt` tanpa `--check` TIDAK pernah dijalankan.

### Warning build

Build release menghasilkan 1 warning lib (`romanize.rs:10`, unreachable
pattern) + 4 warning bin (`mod.rs:2757`, `actions.rs:1475`, `mod.rs:63`,
`mod.rs:296`) — SEMUANYA pre-existing, tidak satu pun dari kode baru W3
(sudah ada di laporan BUILD-W2).

## 3. Celah jujur — apa yang TIDAK bisa dibuktikan di VM

Wine TIDAK ada di VM; tidak ada satu pun perilaku runtime Windows yang
dijalankan di sini. Yang belum terbukti live dan HARUS dites di laptop
Mr Wan sebelum rilis 0.1.57:

1. Prompt UAC benar-benar muncul sekali saat klik "Update sekarang"
   (dan HANYA sekali — bukan tiap start).
2. User menekan "No" di UAC → status persis "Update dibatalkan di prompt
   UAC" dan app TETAP JALAN (tidak keluar, lagu tidak berhenti).
3. User menekan "Yes" → helper terelevasi berhasil menimpa `Oasis.exe`
   di `C:\Program Files\BywanOS\Oasis` (inilah yang selama ini gagal).
4. Sesudah update, Oasis yang jalan lagi TIDAK BERJALAN sebagai admin
   (cek Task Manager: tidak ada "Elevated: Yes" / UAC virtualization;
   drag-drop file dari Explorer non-admin ke Oasis tetap jalan).
   Ini poin yang PALING rawan salah — `explorer.exe` sebagai perantara
   adalah pola standar, tapi belum pernah dieksekusi di mesin nyata
   dalam repo ini.
5. `install_staged_helper` tetap gagal diam-diam di Program Files dan
   helper lama tetap dipakai in-app sampai Setup berikutnya (perilaku
   yang disengaja, butuh konfirmasi bahwa tidak ada status menyesatkan
   yang muncul karenanya).

Yang SUDAH terbukti di VM: kompilasi Windows (gnullvm) bersih, seluruh
logika murni (pemetaan 1223, pesan status, perintah relaunch) dites unit,
dan tidak ada regresi tes (192 lulus, 0 gagal).

## 4. BEHAVIOR CHANGES

1. **Klik "Update sekarang" kini memunculkan prompt UAC** (sekali per
   update). Sebelumnya: tidak ada prompt, helper jalan tanpa elevasi dan
   update gagal diam-diam-dengan-jujur di Program Files.
2. **Tolak UAC = status baru** `"Update dibatalkan di prompt UAC"`,
   app tetap jalan, lagu tetap muter. Sebelumnya tidak ada jalur ini
   (tidak ada prompt sama sekali).
3. **Gagal luncurkan helper lain** = status baru
   `"Update batal: helper gagal diluncurkan (kode Windows {kode})"`
   (dulu: `"Update batal: helper gagal diluncurkan: {io error}"`).
4. **Sesudah update sukses, Oasis diluncurkan lagi lewat `explorer.exe`**
   (bukan spawn langsung dari helper). Secara kasat mata sama — bedanya
   hanya token/integrity proses: tidak lagi admin.
5. **Tidak ada perubahan perilaku lain.** Cek manifest, unduh, verifikasi
   hash, `pending.json`, `swap_file` atomik, `update-result.json`,
   `install_staged_helper` — semuanya tidak berubah. Helper tetap dipatok
   ke versi installer (lihat §1c).

## 5. Pertanyaan terbuka

1. **Verifikasi live (paling penting):** butir 1–5 di §3 — siapa yang
   menjalankan skenario UAC terima/tolak + cek admin di laptop, dan kapan?
   Sampai itu jalan, perbaikan ini berstatus "terbukti kompilasi + unit,
   belum terbukti live".
2. **Relaunch via `explorer.exe` vs `CreateProcessAsUser`:** apakah
   `explorer.exe` diterima sebagai solusi permanen, atau koordinator mau
   cara benar (token explorer + `CreateProcessAsUser`) di batch berikut?
   Cara benar butuh Win32 di helper (mengubah arsitektur "helper = std saja").
3. **User non-admin:** tanpa kredensial admin, update in-app tidak bisa
   jalan sama sekali (prompt UAC tidak bisa dilewati) — harus pakai Setup.
   Bukan masalah buat laptop Mr Wan (ia admin), tapi dicatat buat pengguna
   umum nanti. Apakah Settings perlu menjelaskan ini saat update gagal
   karena 1223 berulang?
4. **`ShellExecuteExW` gagal dengan kode selain 1223** (mis. helper
   dihapus antara cek `exists()` dan launch): status menampilkan kode
   Windows mentah — cukup jujur, tapi apakah perlu pemetaan manusiawi
   untuk kode umum (2 = file tidak ada, 5 = akses ditolak)?
