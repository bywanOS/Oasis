# Installer Oasis Desktop (Inno Setup)

## Yang ini
- **App:** Oasis 0.1.54 (build `dist-next54`, terverifikasi live di laptop 2026-12-14)
- **Script:** `oasis.iss` (Inno Setup 6.5.3, sumber terbuka, bisa di-rebuild)
- **Output:** `installer/Oasis-Setup-0.1.54.exe`
- **Isi installer:** `Oasis.exe` + `oasis-updater.exe` + `WebView2Loader.dll`
  (semua dari `dist-next54`, hash dicek saat build)

## Cara install (user)
1. Jalankan `Oasis-Setup-0.1.54.exe` (butuh admin — install ke Program Files).
2. Wizard: pilih folder install (default `C:\Program Files\Oasis`), pilih
   shortcut Start menu (default nyala) + Desktop (default mati), Install.
3. Kalau Oasis sedang jalan, installer minta tutup dulu (lagu berhenti
   sebentar), lalu lanjut. Selesai → centang "Jalankan Oasis" kalau mau
   langsung buka.
4. Uninstall: Start menu → Oasis → Uninstall, atau Settings → Apps.

## Yang TIDAK disentuh installer
- File `.bak` updater di folder install (`Oasis.exe.bak`, `.bak-batch53-pre54`,
  dsb.) — dibiarkan apa adanya, tidak dihapus.
- Settings + sesi + cache di `%APPDATA%\Oasis` (`settings.json`, `auth.bin`,
  `updates/`) — tidak disentuh sama sekali.
- Uninstall hanya menghapus file yang diinstall script ini.

## Rebuild installer (developer)
```bat
:: Di Windows, dari folder repo (butuh Inno Setup 6.x terinstall):
ISCC.exe installer\oasis.iss
:: Output: installer\Oasis-Setup-0.1.54.exe
```
Naik versi: ganti `#define MyAppVersion` + `VersionInfoVersion` di `oasis.iss`,
arahkan `#define MySrcDir` ke `dist-nextXX` yang baru, rebuild.
**AppId GUID di `[Setup]` WAJIB tetap sama** — itu identitas aplikasi untuk
upgrade/uninstall Windows.

## Peringatan jujur — Program Files vs in-app updater
Default install = `C:\Program Files\Oasis` (admin). Tapi in-app updater Oasis
(`oasis-updater.exe`) menukar exe di folder install sambil jalan TANPA elevasi
UAC. Di Program Files, updater tidak bisa menulis tanpa admin → update in-app
kemungkinan GAGAL sesudah install lewat installer ini, dan user harus update
lewat installer baru.
- Kalau mau updater tetap jalan tanpa UAC: install per-user, mis.
  `DefaultDirName={localappdata}\Programs\Oasis` + `PrivilegesRequired=lowest`
  di `oasis.iss` — tapi itu mengubah lokasi install live (sekarang
  `C:\Users\Pongo\Oasis`) dan butuh keputusan Mr Wan.
- Sampai diputuskan, installer ini tetap Program Files (standar Windows),
  dengan catatan ini.

## Status build (2026-12-15, JUJUR)
- Script `.iss` lengkap + terverifikasi strukturnya (106 baris, AppId GUID
  `F50E74D1-2EF1-4BDF-BAE4-67A896C9D7F3`, hash 3 file dist-next54 cocok manifest).
- **Exe installer BELUM ke-build di VM.** Yang dicoba dan gagal:
  1. Inno Setup 7.1.1 x64 di Wine 9.0: installer menolak — log-nya
     "Machine types supported by system: x64" lalu abort. Akar: Inno 7 x64
     menuntut WoW64 (`paX86`), tapi prefix Wine 9.0 tidak punya syswow64
     karena loader Wine 32-bit mati kena SIGSYS ("Bad system call") —
     seccomp VM memblokir eksekusi 32-bit.
  2. Inno Setup 6.5.3 (32-bit): tidak bisa jalan sama sekali (alasan sama).
  3. innoextract 1.9: tidak mendukung format Inno 6.3+/7 ("setup loader
     revision 2"); 7z hanya mengekstrak sertifikat + blob `[0]`, bukan
     file compiler.
  4. Wine 10.0 amd64-wow64 (Kron4ek): prefix baru dibuat, syswow64 tetap
     kosong (0 file) — wineboot tidak menyelesaikan sisi 32-bit; lalu
     runtime restart menghapus `/opt/wine10` + semua unduhan `/tmp`.
- **Cara build yang benar (manual, di Windows):**
  ```
  ISCC.exe installer\oasis.iss
  ```
  Butuh Inno Setup 6.5+ terinstall di Windows (atau laptop Mr Wan). Output:
  `installer\Oasis-Setup-0.1.54.exe`. Verifikasi sesudah build: jalankan
  installer di laptop, cek shortcut Start menu + Desktop, cek uninstaller,
  cek `%APPDATA%\Oasis` + file `.bak` tidak tersentuh.
- Installer BELUM dites install di laptop Mr Wan (SSH mati saat build).
  JANGAN klaim sudah terinstall.
