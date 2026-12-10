# Oasis — aturan project

- Receipts, Please mode KAWAL: bukti dulu, klaim belakangan.
  RAM/SMTC/GUI belum terverifikasi sampai diukur/dicoba di laptop Mr Wan.
- Stack dikunci: Rust + Win32/Direct2D. Bukan Slint/egui/Tauri/WebView.
- Target RAM < 80 MB pas muter lagu, diukur di laptop Mr Wan.
- Ikon Phosphor asli (assets/icons), ikon universal tanpa label terlihat,
  tooltip tetap ada. Satu makna satu ikon.
- Spacing satu skala kelipatan 4 (PAD/GAP di src/app/mod.rs).
- Jangan push/publish/install ke laptop tanpa ACC Mr Wan.
- Innertube antarmuka privat: error ditampilkan manusiawi, jangan karang berhasil.
- Status SMTC wajib didorong eksplisit tiap event play/pause (tombol app,
  media key, TryPause eksternal) + update berkala juga saat pause.
  Pemetaan state di src/playback.rs, dites unit.
- Thumbnail/cover: minta ukuran tampil, decode 80/160, cache LRU
  berbatas. Jangan fetch cover antrean restore sebelum dibutuhkan.
- Redraw tick cuma saat playing/loading/event/caret/drag; jangan
  invalidate membabi buta (heap churn).
- Nama publik: Oasis = Open Audio Streaming & Internal Songs
  (kata-kata Mr Wan sendiri, 2026-12-10). Rename total selesai
  batch 5: judul window, Oasis.exe, %APPDATA%\Oasis + migrasi dari
  MusicPlayerBywan (file lama jangan dihapus, settings baru jangan
  ditimpa migrasi).
- Identitas visual Oasis SENDIRI: teal malam/turquoise/pasir/hijau
  palem (token di src/app/mod.rs). DILARANG merah-hitam branding
  Bywan di UI/logo mana pun (koreksi keras Mr Wan 2026-12-10
  14:18 WIB). Logo FINAL pilihan Mr Wan 14:33 WIB: gelombang resonansi
  tidak beraturan tanpa daun, turquoise, titik pasir tengah
  (ring gelombang = O Oasis; opsi huruf O ditolak, versi aurora
  warna-warni ditolak). Aset
  assets/logo-oasis.png + assets/oasis.ico gampang diganti.
  Splash ilustrasi oasis ACC (assets/splash-oasis.jpg), tampil
  1,6 dtk pas buka/klik buat skip, bitmap dilepas sesudahnya.
- Stream: VISIONOS duluan + validasi URL lewat 1 MiB. URL
  ANDROID_VR/IOS 403 sesudah byte 1048576 (lagu kepotong, terbukti
  probe 3 lagu 2026-12-10). Stream putus di tengah BUKAN lagu habis:
  vonis di oasis::playback::track_end, jangan auto-next diam-diam.
- Home = rekomendasi umum tanpa login, jangan pura-pura personal.
  Dimuat lazy sesudah window tampil, thumb tetap cache berbatas.
- Login YouTube OPSIONAL batch 6 (terpasang laptop 2026-12-10 14:55 WIB, mode tamu + panel login tertes; login asli menunggu Client ID Mr Wan): OAuth device
  flow resmi, client ID/secret TV milik Mr Wan sendiri, password
  tidak pernah lewat Oasis, sesi DPAPI auth.bin, logout hapus sesi,
  guest tetap full, token ditolak = jatuh ke Home umum + status
  jujur. JANGAN cookie SAPISID/WebView login. Antrean: APK Oasis Android + in-app update dari versi pertama (cek
  versi, popup, unduh, verifikasi hash, installer). Inti
  innertube/lirik/playlist jangan diikat Windows.
- TLS Windows = Schannel (native-tls), jangan nyalakan lagi default
  ureq (rustls+aws-lc) di Windows. Codec symphonia seperlunya saja;
  opus/alac/adpcm/aiff/caf/mkv tidak didukung, jangan dijanjikan.
