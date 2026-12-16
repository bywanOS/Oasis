# Tray flyout Oasis (Windows) — desain + feasibility

Pertanyaan Mr Wan (2026-12-13): "Nampilin notif yg di apk ke tray Oasis bisa cuy?
kyk ada cover dan timeline plus ikon-ikon player."

## Jawaban singkat
**Bisa — tapi bukan "notifikasi APK dipindah".** Yang bisa dibuat adalah **flyout
tray custom**: jendela mini Oasis yang muncul di atas tray saat ikon tray diklik,
isinya cover + judul/artis + timeline + kontrol player. Itu jendela app sendiri,
jadi tampilannya 100% Oasis.

## Tiga jalur — bedah jujur

### 1. SMTC (sudah ada, sudah jalan)
- Oasis sudah registrasi SMTC ke Windows (`SystemMediaTransportControls`).
- Yang tampil: overlay media bawaan Windows (Win+layar kunci / panel volume /
  overlay media) — cover, judul, artis, posisi, tombol prev/play/next.
- **Batas:** tampilannya dikontrol Windows, bukan Oasis. Warna, bentuk, dan
  tombolnya ikut tema Windows. Tidak bisa ditambah timeline custom, repeat,
  atau heart. Ini bukan "notif APK", ini media session Windows.
- **Verdict:** sudah ada, jangan diutak-atik. Flyout adalah pelengkap, bukan
  pengganti SMTC.

### 2. Tray tooltip (tidak cukup)
- `Shell_NotifyIcon` tooltip hanya teks satu-dua baris (judul — artis).
- Tidak ada gambar, tidak ada timeline, tidak ada tombol.
- **Verdict:** tidak bisa dipakai untuk yang Mr Wan minta.

### 3. Flyout custom dari tray icon (jalur yang direkomendasikan) ✅
- Klik kiri ikon tray Oasis → jendela mini frameless muncul di atas tray
  (posisi: kanan bawah, tepat di atas taskbar, dihitung dari tray icon rect).
- Isi: cover square + judul/artis + timeline Garis solid + waktu +
  kontrol repeat / prev / play / next / heart — persis mock di bawah.
- Klik di luar / Esc = tutup (aturan auto-hide yang sama seperti semua
  popout Oasis). Klik kanan tray = menu konteks lama (Buka / Keluar).
- Teknologi: jendela Win32/Direct2D yang sama seperti app — tanpa WebView,
  tanpa library baru. Data langsung dari state player yang sudah ada
  (judul/artis/cover/posisi/durasi/repeat/liked), jadi tidak ada sinkron
  baru yang bisa basi.
- **Batas jujur:**
  - Harus klik tray dulu — flyout tidak muncul sendiri tiap ganti lagu
    (kalau muncul sendiri = popout yang mengganggu ketikan, dilarang
    aturan 2026-12-10 17:09 WIB).
  - Bukan notifikasi Android: tidak ada RemoteViews, tidak nempel di
    Action Center. Kalau mau banner tiap ganti lagu, itu toast Windows
    (WinRT) — tampilannya dikontrol Windows juga, tanpa timeline interaktif.
  - Update posisi timeline butuh tick redraw saat flyout terbuka saja
    (jangan invalidate membabi buta — aturan AGENTS.md).

## Mock
File: `docs/preview-tray-flyout-mock.png` (900×560, MOCK — bukan screenshot app)
- Panel blue-teal `#09222C`, stroke turquoise, rounded 28.
- Cover square 120px kiri (logo gelombang sebagai placeholder cover).
- Judul 22 bold putih, artis 17, status "Oasis • Sedang memutar" turquoise.
- Timeline Garis solid 4px: progress turquoise penuh, thumb pasir bulat,
  waktu 1:27 / 4:18 kiri-kanan.
- Kontrol: repeat turquoise, prev, play besar turquoise, next, heart pasir.
- Taskbar di bawah mock sebagai konteks posisi (flyout di atas tray).

## Rekomendasi implementasi (belum dikerjakan — tanpa ACC jangan mulai)
1. Jendela flyout baru (Win32 popup, `WS_POPUP`, DWM rounded, topmost
   sementara) — reuse `draw.rs` komponen: cover rounded, seek Garis solid,
   kontrol Phosphor yang sudah ada.
2. Posisi dari tray icon rect (`Shell_NotifyIconGetRect`), fallback
   kanan-bawah work area; multi-monitor: monitor tempat tray berada.
3. State: buka/tutup di app state; klik luar (backdrop hit) + Esc tutup;
   satu floating saja (bentrok dengan queue/sleep/menu → tutup yang lain).
4. Interaksi: klik cover/judul = buka window utama; play/pause, prev/next,
   repeat cycle, heart toggle — semua aksi yang sama seperti player bar,
   langsung ke engine (bukan lewat SMTC).
5. Tick: redraw 250ms hanya saat flyout terbuka + playing; tutup = tick mati.
6. Tes: klik tray buka, klik luar tutup, Esc tutup, seek dari flyout,
   ganti lagu saat flyout terbuka, multi-monitor, taskbar atas/kiri.

## Yang TIDAK diubah
- SMTC tetap seperti sekarang. Kode app tidak diubah dalam tugas ini —
  hanya mock + dokumen ini. Tidak install, tidak publish.
