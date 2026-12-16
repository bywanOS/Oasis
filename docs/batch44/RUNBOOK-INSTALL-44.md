# RUNBOOK — Install Oasis desktop 0.1.44 di laptop Mr Wan
2026-12-13. Build 0.1.44 SUDAH JADI di VM (dist-next44, lihat
docs/batch44-desktop-2026-12-13.txt). Dokumen ini HANYA buat sesi
foreground nanti — JANGAN install dari background (diblokir) dan
JANGAN install tanpa gas Mr Wan (install memotong lagu yang lagi
jalan + laptop-on window sudah lewat ~10:00 WIB).

## 0. Prasyarat (cek dulu, jangan loncat)
- [ ] Laptop Mr Wan NYALA + SSH bisa (coba docs/batch42/ssh.sh
      "echo ok" — kalau "Connection timed out during banner
      exchange" seperti 15:17 WIB 2026-12-13, STOP, jangan
      paksa; laptop tidak diklaim mati, penyebab outage tidak
      diketahui dari VM).
- [ ] Sesi ini FOREGROUND (chat utama), bukan background.
- [ ] Gas Mr Wan buat install (lagu kepotong sekali — install
      0.1.43 butuh kill proses; jangan diam-diam).
- [ ] Paket VM JANGAN rebuild: pakai dist-next44 apa adanya
      (rebuild = hash beda = verifikasi gagal).

## 1. Paket (VM, hash acuan)
- dist-next44/Oasis.exe 3.988.480 byte
  SHA-256 2b81713e61a7901082fbfcc374b9230e0cc62debfce997177b7c5a10f57312aa
- dist-next44/WebView2Loader.dll 160.880 byte
  SHA-256 86545b66cdb0603bc26b626fb9ad610cb6e71f28d468f5ea66df23b03dda96d5
  (dll sama seperti dist-next40/42/43)
- Helper: docs/batch42/ssh.sh + scp.sh (SSH via proxyconnect),
  docs/batch42/oasis-shot.py (screenshot PrintWindow),
  docs/batch42/oasis-act.py (klik PostMessage),
  docs/batch42/oasis-ram.py (RAM WorkingSet + Private).
  Salin ke docs/batch44/ kalau diubah buat batch ini — jangan
  timpa helper batch lama.

## 2. Keadaan sebelum install (catat, bandingkan sesudah)
- [ ] Oasis yang jalan: PID + Path (harusnya
      C:\Users\Pongo\Oasis\Oasis.exe) + hash exe terinstall
      (0.1.43 yang terinstall = 310096aa... — divider-hilang;
      kalau hash-nya d4e0432f... itu build nav-tanpa-blok yang
      TIDAK terinstall, cuma di dist-next43 VM).
- [ ] auth.bin hash (harus TIDAK BERUBAH sesudah install;
      terakhir e0b05642... — JANGAN sentuh login/auth.bin).
- [ ] settings.json hash (boleh berubah wajar karena pemakaian).
- [ ] conhost sesi 1 sebelum install (daftar PID) — sesudah
      install harus SAMA (tidak ada console baru).
- [ ] Lagu yang lagi jalan + posisi + antrean (buat cek sesudah).

## 3. Install (senyap total — AGENTS.md 16:30 WIB)
1. Staging: scp Oasis.exe + WebView2Loader.dll ke
   C:\Users\Pongo\Oasis.exe.new44 + WebView2Loader.dll.new44
   (bukan ke dalam folder Oasis dulu — pola batch 39/40/43).
   Cek hash staging = hash VM persis. Beda = STOP, jangan lanjut.
2. taskkill /F PID lama -> proses mati. (Remote shell cmd:
   `;` bukan pemisah — pisah per panggilan ssh, powershell
   -Command "..." utuh.)
3. Backup di C:\Users\Pongo\Oasis\:
   Oasis.exe.bak-batch43-pre44 + WebView2Loader.dll.bak-batch43-pre44.
4. Move .new44 -> Oasis.exe + WebView2Loader.dll di folder Oasis.
   Cek hash terinstall = hash VM persis.
5. Launch GUI LANGSUNG via schtasks /IT (task BARU OasisLaunch44,
   ST = jam install, hapus sesudah jalan). JANGAN lewat .bat/cmd/
   powershell wrapper — itu memunculkan console (risih).
   Verifikasi: proses baru sesi 1, Responding True, hash tetap
   2b81713e..., start ~menit install.
6. Hapus task OasisLaunch44 sesudah jalan.

## 4. Verifikasi (screenshot ASLI PrintWindow, bukan mock)
Pakai oasis-shot.py (tanpa klik) + oasis-act.py (klik PostMessage
— jangan rebut foreground / klik buta / gerakkan cursor fisik
Mr Wan). Simpan shot di docs/batch44/.
- [ ] home44.png — Home tampil, "Versi 0.1.44" di About/Settings,
      hero jalan, antrean utuh.
- [ ] Divider hilang: scan piksel kolom batas konten|Now Playing,
      batas rail, tepi atas player bar — NOL piksel turquoise
      (bandingkan crop-divider-0142.png vs crop-divider-0143.png
      di docs/batch42/).
- [ ] Nav tanpa blok: item aktif cuma ikon+teks turquoise (lebar
      + ciut); toggle SATU di titlebar sebaris logo; klik toggle
      = ciut/lebar, BUKAN drag window.
- [ ] Flyout tray (BARU — uji semua, ini inti 0.1.44):
  - [ ] Klik kiri ikon tray -> flyout muncul di atas taskbar
        (cover + judul/artis + timeline + kontrol).
  - [ ] Klik kanan tray -> menu lama (Buka Oasis / Keluar).
  - [ ] Klik dua kali tray -> buka window utama (catatan:
        ada kilas flyout dulu sepersekian detik — LBUTTONUP
        jalan sebelum DBLCLK; itu perilaku yang diketahui,
        bukan bug install).
  - [ ] Klik cover/judul di flyout -> buka window utama.
  - [ ] Klik luar / Esc -> flyout tutup.
  - [ ] Play/pause, prev/next, repeat cycle, heart dari flyout
        jalan; flyout tetap terbuka + ikut segar.
  - [ ] Seek dari flyout: drag = preview, commit pas lepas.
  - [ ] Ganti lagu saat flyout terbuka: judul/cover ganti,
        flyout TIDAK pop-up sendiri (cuma klik tray yang buka).
  - [ ] Buka queue/menu lain -> flyout tutup (satu floating saja).
  - [ ] Taskbar posisi lain / multi-monitor kalau sempat.
- [ ] Repeat-one cycle: klik repeat Off -> All (turquoise) ->
      One (ikon repeat-once "1" polos) -> Off. (Belum teruji
      sejak 0.1.42 — klik di 0.1.43 MELESET di x~746, tombol
      aslinya x~767; ukur posisi dari screenshot dulu.)
- [ ] Timeline Garis solid (Settings > Timeline > Garis):
      SATU kapsul kontinu, bukan putus-putus.
- [ ] Drag tepi resize/snap rail + Now Playing (hati-hati
      anomali batch 40: drag synthetic bisa ikut klik item di
      bawah koordinat — pakai titik awal jauh dari kartu).
- [ ] RAM lagu jalan: oasis-ram.py — WorkingSet + Private
      (target <80 MB; catat dua angka jujur).
- [ ] auth.bin hash sesudah install = sebelum install.
- [ ] conhost sesi 1 sesudah install = sebelum install.

## 5. Rollback (kalau install gagal / app tidak jalan)
1. taskkill proses baru.
2. Move .bak-batch43-pre44 balik -> Oasis.exe +
   WebView2Loader.dll (cek hash = 310096aa...).
3. Launch lagi via schtasks /IT (task OasisLaunch44rb, hapus
   sesudah jalan).
4. Lapor ke Mr Wan + catat di docs/batch44-desktop-2026-12-13.txt
   (tambah bagian ROLLBACK) — jangan klaim 0.1.44 jalan.

## 6. Bersih-bersih (jangan lupa — tertunda sejak batch 43)
- Helper + .bmp di C:\Users\Pongo\ masih ada dari batch 42/43
  (oasis-shot.py, oasis-act.py, oasis-ram.py, *.bmp) — hapus
  sesudah semua uji selesai, konfirmasi conhost bersih.
- Task schtasks yang dibuat sesi ini SUDAH dihapus semua
  (OasisLaunch44 + task shot/act kalau ada).
- Update docs/batch44-desktop-2026-12-13.txt dengan hasil
  verifikasi laptop (tambah tanggal/jam + screenshot).
