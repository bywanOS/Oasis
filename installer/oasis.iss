; ============================================================================
; Oasis — Inno Setup installer script
; App   : Oasis 0.1.56 (Open Audio Streaming & Internal Songs)
; Build : release-0156 (exe SHA-256 274820ba...2a0fb6, cocok catatan release v0.1.56)
;         (file di release-0156, hash terverifikasi)
; Dibuat: 2026-12-15 (sesi Oasis) — JANGAN ganti versi di sini tanpa build baru
; Rebuild: buka file ini di Inno Setup Compiler (ISCC.exe) lalu Compile,
;          atau:  ISCC.exe oasis.iss
;          Output: installer/Oasis-Setup-0.1.56.exe
;
; CATATAN PENTING (jangan dihapus):
; - Install PER-USER tanpa admin (keputusan Mr Wan 2026-12-15 22:31 WIB).
;   Folder: {localappdata}\Programs\Oasis. In-app updater Oasis menukar
;   exe di folder install lewat helper oasis-updater.exe yang jalan TANPA
;   elevasi — di folder per-user ini updater BISA menulis, jadi update
;   in-app tetap jalan. (Program Files butuh admin dan updater akan gagal
;   menulis di sana — itu sebabnya Mr Wan memilih per-user.)
; - Lokasi install live terakhir E:\01. TITIPAN ALWAN\Oasis (Oasis
;   di-uninstall dari laptop 2026-12-16 00:44 WIB) — installer ini
;   TIDAK memindahkan install lama otomatis; user pilih folder di wizard
;   (bisa tetap di situ atau pindah ke per-user default).
; - Installer ini TIDAK menghapus file lain di folder tujuan: file .bak
;   updater (Oasis.exe.bak, .bak-batch53-pre54, dsb.) dan settings di
;   %APPDATA%\Oasis (settings.json, auth.bin, cache) DIBIARKAN apa adanya.
;   Uninstall hanya menghapus file yang diinstall script ini.
; - Kalau Oasis sedang jalan saat install, Inno menutupnya dulu
;   (CloseApplications) supaya exe bisa ditimpa.
; ============================================================================

#define MyAppName "Oasis"
#define MyAppVersion "0.1.56"
#define MyAppVersionCode 56
#define MyAppPublisher "Bywan"
#define MyAppURL "https://bywan.my.id/oasis/"
#define MyAppExeName "Oasis.exe"
#define MySrcDir "..\src"

[Setup]
; --- Identitas ---
AppId={{F50E74D1-2EF1-4BDF-BAE4-67A896C9D7F3}
; ^ GUID baru yang digenerate khusus installer ini (uuidgen 2026-12-15).
; WAJIB tetap sama di semua versi berikutnya — ini yang dikenali
; Windows sebagai "aplikasi yang sama" untuk upgrade/uninstall.
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}
VersionInfoVersion=0.1.56.0
VersionInfoDescription=Oasis 0.1.56 Setup
VersionInfoCopyright=Bywan
; --- Ikon ---
; oasis.ico = logo resmi Oasis (7 cincin turquoise + dot pasir, dari
; artboard 50 project Inkscape; 256/48/32/16, ukuran kecil disederhanakan
; 2-3 cincin biar kebaca di Explorer). Dipakai file installer ini,
; uninstaller, ikon Add/Remove Programs, dan shortcut Start/Desktop.
SetupIconFile=oasis.ico

; --- Lokasi install ---
; Per-user tanpa admin (keputusan Mr Wan 2026-12-15 22:31 WIB).
; Default: %LOCALAPPDATA%\Programs\Oasis. User bisa ganti di wizard.
DefaultDirName={localappdata}\Programs\{#MyAppName}
DefaultGroupName={#MyAppName}
; Tanpa admin: updater in-app bisa menulis di folder ini.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog

; --- Wizard ---
WizardStyle=modern
DisableProgramGroupPage=no
AllowNoIcons=yes
; Biarkan user memilih folder + Start menu + shortcut desktop di wizard.

; --- Output ---
OutputDir=installer
OutputBaseFilename=Oasis-Setup-{#MyAppVersion}
Compression=lzma2/ultra64
SolidCompression=yes
; (LZMAUseSeparateProcesses tidak dipakai: diabaikan compiler 64-bit Inno 7.)

; --- Perilaku ---
; Tutup Oasis yang sedang jalan supaya exe bisa ditimpa (restart lagu
; sebentar; installer memberi tahu user di wizard).
CloseApplications=yes
RestartApplications=no
; Jangan pernah menimpa file user di folder tujuan selain file app ini.
; (Inno secara default tidak menghapus file yang tidak dikenalnya.)
UninstallDisplayIcon={app}\oasis.ico
UninstallDisplayName={#MyAppName} {#MyAppVersion}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
; Indonesian.isl TIDAK ikut bawaan Inno Setup — file ini (terjemahan
; komunitas, issrc Unofficial, 6.5.0+) harus ada di samping oasis.iss.
; Kalau file hilang, build gagal "Couldn't open include file".
Name: "indonesian"; MessagesFile: "Indonesian.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "startmenuicon"; Description: "Buat shortcut di Start menu"; GroupDescription: "{cm:AdditionalIcons}"
; (Tanpa Flags: task default-nya tercentang. "checked" BUKAN flag valid
; di [Tasks] — ISCC menolaknya "unknown flag". "unchecked" yang valid.)

[Files]
; --- File app 0.1.56 (release-0156, hash terverifikasi) ---
Source: "{#MySrcDir}\Oasis.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#MySrcDir}\oasis-updater.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#MySrcDir}\WebView2Loader.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#MySrcDir}\libunwind.dll"; DestDir: "{app}"; Flags: ignoreversion
; oasis.ico ikut diinstall supaya shortcut Start/Desktop + Add/Remove
; Programs menampilkan logo (Oasis.exe sendiri belum punya ikon embed).
Source: "oasis.ico"; DestDir: "{app}"; Flags: ignoreversion
; update-desktop.json TIDAK ikut diinstall: itu manifest server
; (https://bywan.my.id/oasis/update-desktop.json), bukan file app.

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\oasis.ico"; Tasks: startmenuicon
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"; Tasks: startmenuicon
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\oasis.ico"; Tasks: desktopicon

[Run]
; (Parameter di [Run] adalah Filename, bukan Name — "Name" ditolak ISCC.)
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent unchecked
