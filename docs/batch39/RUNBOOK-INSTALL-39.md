# Oasis 0.1.39 — RUNBOOK install senyap (siap jalan, SSH sempat ke-block)
2026-12-13 ~06:30 WIB. Status: PAKET SIAP, LAPTOP ONLINE (port 22 tembus
lewat tunnel proxy — curl GET ke 100.121.88.3:22 dibalas empty reply =
TCP connect OK, SSH server nutup karena bukan protokol SSH), TAPI ssh/scp
GAGAL karena proxy CONNECT ditolak: HTTP 403
`{"detail":"This request was denied because it is not permitted during
background preparation.","error":"background_preparation_unavailable"}`.
Dicoba 3x (06:21, ~06:24, ~06:27 WIB) tetap 403. JALANKAN RUNBOOK INI
DARI CHAT FOREGROUND (bukan subagent background) — batch 38 jam 06:14
berhasil dari foreground dengan rute yang sama.

## Rute SSH (terbukti batch 38)
ssh -i ~/.ssh/id_ed25519 -o ProxyCommand="python3 ~/workspace/nomad-win32/proxyconnect.py %h %p" -o ConnectTimeout=20 -o BatchMode=yes ALWAN@100.121.88.3 "<cmd>"
scp pakai -o ProxyCommand= yang sama. Proxy tunnel port 3130 (proxyconnect.py
sudah pakai 3130). Tailscale: faiq = 100.121.88.3 (tailscale status OK).

## Paket VM (terverifikasi, JANGAN rebuild)
- ~/workspace/music-player-bywan/dist-next39/Oasis.exe 3.947.008 byte
  SHA-256 ca4e4e6978978531cfc54b962fa70c5f845a95045a8c45ecce705ca617076605
- ~/workspace/music-player-bywan/dist-next39/WebView2Loader.dll 160.880 byte
  SHA-256 86545b66cdb0603bc26b626fb9ad610cb6e71f28d468f5ea66df23b03dda96d5
- Catatan: docs/batch39-desktop-half-square-2026-12-13.txt
- Helper (sudah dibuat, docs/batch39/): oasis-shot.py, oasis-click.py,
  oasis-drag.py, oasis-ram.py — semua pythonw, PostMessage/PrintWindow,
  tanpa cursor fisik.

## Keadaan laptop sebelum install (dari batch 38, 06:14 WIB)
- Oasis 0.1.38 PID 30576 sesi 1, exe hash 9dead541...,
  auth.bin e0b05642... (JANGAN BERUBAH), settings.json ee96b6e6...
  (boleh berubah wajar), conhost sesi 1: 20100/27620/31124.
- Lagu jalan: "3 Hours of Chill Lofi Music..." antrean 22, posisi jalan.
- Lokasi app (cek dulu, kemungkinan): %APPDATA%\Oasis\Oasis.exe
  — VERIFIKASI dengan: Get-Process Oasis | Select Id,SessionId,Path
  + (Get-FileHash $path).Hash. Kalau path beda, sesuaikan.

## Langkah install (ikuti batch 38 persis)
1. Cek proses + hash + auth.bin + settings.json + conhost sesi 1:
   `Get-Process Oasis | Format-List Id,SessionId,Path,StartTime`
   `Get-FileHash "$env:APPDATA\Oasis\Oasis.exe" -Algorithm SHA256`
   `Get-FileHash "$env:APPDATA\Oasis\auth.bin" -Algorithm SHA256`
   `Get-FileHash "$env:APPDATA\Oasis\settings.json" -Algorithm SHA256`
   `Get-Process conhost | Where SessionId -eq 1 | Select Id`
   Kalau hash exe sudah ca4e4e69... = SUDAH 0.1.39, JANGAN install ulang,
   langsung ke verifikasi langkah 5.
2. Staging: scp dist-next39/Oasis.exe -> C:\Users\ALWAN\Oasis.exe.new39,
   WebView2Loader.dll -> ...dll.new39; cek hash staging di laptop cocok VM.
   scp juga helper: oasis-shot.py oasis-click.py oasis-drag.py oasis-ram.py
   -> C:\Users\ALWAN\ (nama sama).
3. taskkill /F /PID <pid38>; pastikan proses mati (Get-Process Oasis kosong).
4. Backup: copy Oasis.exe -> Oasis.exe.bak-batch38-pre39,
   WebView2Loader.dll -> WebView2Loader.dll.bak-batch38-pre39.
   Move .new39 -> Oasis.exe + WebView2Loader.dll; cek hash terinstall cocok.
5. Launch GUI langsung via schtasks sesi 1 (task BARU tiap run — /Run pada
   task ONCE yang sudah jalan = no-op):
   `schtasks /Create /TN OasisLaunch39 /TR "\"C:\Users\ALWAN\AppData\Roaming\Oasis\Oasis.exe\"" /SC ONCE /ST <HH:MM+1mnt> /IT /F`
   (sesuaikan path dengan Path proses langkah 1). Tunggu ~10 dtk.
   `schtasks /Delete /TN OasisLaunch39 /F` sesudah jalan.
   Cek proses baru sesi 1 + hash exe tetap ca4e4e69...
6. Screenshot Home (task BARU tiap shot):
   `schtasks /Create /TN OasisShot39a /TR "pythonw.exe C:\Users\ALWAN\oasis-shot.py C:\Users\ALWAN\oasis-shot39-home.bmp" /SC ONCE /ST <+1mnt> /IT /F`
   lalu scp .bmp ke VM, convert ke PNG, baca. Harus ada
   "Selamat pagi, Alwan Faiq" + "Home personal · Alwan Faiq".
   auth.bin hash HARUS tetap e0b05642...
7. Geometri toggle (UKUR dari screenshot, jangan kira-kira):
   - Toggle: tcx = 8 + rail_w - 20, tcy = 24 (rail default 176 -> x=164,y=24).
     Hit rect +-14. Keadaan lebar: glyph ◧ (kiri isi). Klik -> ciut 64px.
   - Pembatas rail: rcx = 12 + rail_w (176 -> 188), cy = (8 + (H-84-16))/2
     (window 1312x801 batch38 -> cy ~354). Hit +-10. Klik = toggle juga.
   - Sembunyi: drag pembatas dari (188,~354) ke x jauh kiri (mis. x=20)
     -> want<44 -> sembunyi total; edge handle ◨ di cx=12 tepi kiri
     (klik ~ (12,354)) buat buka lagi. rail_w() = 0/64/layout_rail.
   - Tiap state: klik/drag via oasis-click.py / oasis-drag.py (task schtasks
     BARU tiap aksi, pythonw), screenshot sesudah tiap state.
   - Urutan uji: Home lebar -> klik toggle -> ciut (◨) -> klik toggle ->
     lebar (◧) -> drag pembatas jauh kiri -> sembunyi -> klik edge handle
     (12,cy) -> balik keadaan semula. Screenshot: home39.png,
     collapsed39.png, wide39.png, hidden39.png, reopened39.png.
8. RAM saat lagu jalan (task baru, pythonw oasis-ram.py <pid>):
   `pythonw.exe C:\Users\ALWAN\oasis-ram.py <pid-baru>` -> WorkingSet +
   Private. Target Private <80 MB — laporkan apa adanya.
9. Bersihkan: hapus semua schtasks Oasis*39 + file staging/helper/.bmp
   di laptop. App dibiarkan jalan + lagu tetap jalan.
10. Simpan screenshot PNG + log ke docs/batch39/ + tulis
    docs/batch39-desktop-install-2026-12-13.txt (format batch 38).
    Laporan akhir ke Mr Wan: progress [98%], versi+hash singkat, bukti
    screenshot, RAM, login utuh, senyap+cursor, yang belum teruji.

## Yang SUDAH disiapkan sesi ini (tidak perlu ulang)
- Helper docs/batch39/*.py (shot/click/drag/ram) — pola batch 38.
- Geometri toggle/pembatas dari sumber draw.rs (di atas).
- JANGAN sentuh cursor fisik; klik PostMessage, screenshot PrintWindow.
- SENYAP: conhost/powershell/cmd sesi 1 sebelum vs sesudah harus identik
  (kecuali conhost sshd-session transien dari perintah SSH sendiri).
