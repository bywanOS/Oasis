# Credits

## Ikon
- Phosphor Icons (fill), MIT — https://phosphoricons.com
  Mask alpha 96x96 di `assets/icons/` disalin apa adanya dari Nomad
  (`~/workspace/nomad-win32/assets/`), yang asalnya raster Phosphor fill
  + ikon original Mr Wan. Satu keluarga ikon, tidak digambar ulang.
  Ikon dipakai (29, semua Phosphor fill, ukuran optik
  dinormalisasi dari bbox glyph): play, pause, skip-back,
  skip-forward, shuffle, repeat, speaker-high, speaker-slash,
  magnifying-glass, folder-open, music-notes, list-bullets
  (queue), library (Library/playlist), quotes, plus,
  headphones, x, home, trash, check, compass,
  clock-counter-clockwise, heart, download-simple,
  share-network, gear, moon, arrow-square-out (fullscreen),
  squares-four (mini).

## Pola kode
- featherplay (MIT, https://github.com/candygoogy/featherplay):
  pola client innertube buat stream langsung tanpa WebView jadi acuan
  riset; kode di sini ditulis ulang, bukan salinan.
- Nomad (project Mr Wan sendiri): pola window Win32/Direct2D, hit-test,
  async channel, decode cover WIC, LRCLIB, dialog PowerShell STA.
- ytm-rs (GPL-3.0): hanya patokan angka RAM dari README-nya,
  tidak ada kode yang disalin.

## Library
- rodio + symphonia (playback/decode), lofty (metadata),
  ureq + native-tls/Schannel di Windows (HTTP/TLS; rustls cuma buat
  probe non-Windows), windows crate (Win32/WinRT/SMTC),
  serde/serde_json. Lisensi masing-masing MIT/Apache-2.0/MPL-2.0
  (symphonia MPL-2.0).

## Layanan
- YouTube Music lewat innertube (antarmuka privat, tidak resmi).
- LRCLIB (https://lrclib.net) buat lirik.

## Logo
- Logo Oasis sementara (gelombang resonansi tidak beraturan tanpa
  daun, turquoise, titik pasir), generate 2026-12-10, dipilih
  final Mr Wan (opsi huruf O + aurora warna-warni ditolak). Splash ilustrasi oasis flat lofi
  (assets/splash-oasis.jpg) ACC Mr Wan 2026-12-10. Aset:
  `assets/logo-oasis.png` (UI) + `assets/oasis.ico` (exe). Logo v1
  merah-hitam dibuang, tidak dipakai.
