# Music Player Bywan — aturan project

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
- Nama publik: Oasis (2026-12-10). Rename judul/exe/settings batch
  terpisah, jangan campur batch RAM.
- TLS Windows = Schannel (native-tls), jangan nyalakan lagi default
  ureq (rustls+aws-lc) di Windows. Codec symphonia seperlunya saja;
  opus/alac/adpcm/aiff/caf/mkv tidak didukung, jangan dijanjikan.
