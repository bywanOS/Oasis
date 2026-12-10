# Oasis (Music Player Bywan)

Music player Windows versi Bywan, pengganti Resona yang keukur 358 MB
WorkingSet / 676 MB private di laptop Mr Wan cuma buat muter lagu.
Dibangun Rust + Win32/Direct2D, jalur yang sama kayak Nomad.
Target RAM di bawah 80 MB pas muter lagu — target, bukan klaim;
angka aslinya diukur di laptop Mr Wan.

Nama publiknya **Oasis** (dipilih Mr Wan 2026-12-10, trio
Nomad–Caravan–Oasis). Rename judul window/nama exe/folder settings
belum dilakukan, itu batch terpisah; exe masih MusicPlayerBywan.exe.
Windows dulu.

## Cara jalanin

Jalankan `MusicPlayerBywan.exe`. Tidak perlu install, tidak ada WebView.

Build dari source (di VM Linux, cross-compile):

```
cargo test
cargo build --release --target x86_64-pc-windows-gnu --bin MusicPlayerBywan
```

Hasil: `target/x86_64-pc-windows-gnu/release/MusicPlayerBywan.exe`.

Probe innertube live (search + stream + lirik, tanpa GUI):

```
cargo run --bin probe-innertube -- "Raissa Anggiani Losing Us"
```

## Fitur

- **YouTube Music** tanpa WebView: search lewat innertube (WEB_REMIX),
  stream audio langsung lewat client ANDROID_VR/IOS/VISIONOS dengan
  visitorData, diputar streaming per chunk Range 256 KiB (tidak unduh
  utuh, seek jalan). Format diutamakan m4a/AAC itag 140 (decoder
  symphonia tidak bisa opus).
- **File lokal**: buka folder/file (dialog Windows), drag-drop,
  scan rekursif mp3/flac/ogg/wav/m4a/aac, metadata + cover tertanam.
  Opus tidak didukung (decoder symphonia tidak punya codec opus),
  alac/adpcm/aiff/caf/mkv juga dipangkas dari build demi RAM.
- Satu engine rodio + symphonia buat dua sumber.
- Antrean, next/prev, seek, volume, mute, shuffle, repeat off/all/one.
- **SMTC asli** didaftarkan ke jendela: judul/artis/album/cover/posisi
  kebaca overlay Windows, media keys, dan Nomad — tanpa baca player.json.
- Lirik LRCLIB sinkron per baris (baris aktif merah + pill), auto-scroll,
  fallback lirik polos.
- RAM dijaga: thumbnail diminta ukuran tampil (120/240), decode thumb
  80px/cover 160px, cache thumb LRU berbatas 36, satu HTTP agent
  bersama (pool idle dibatasi), sink audio lazy, redraw cuma saat ada
  perubahan, TLS Schannel bawaan Windows (bukan rustls+aws-lc),
  codec symphonia seperlunya. Angka terakhir di laptop (2026-12-10,
  batch 3 baseline, exe 2,89 MB): idle stabil WS 71,3 / Private
  81,3 MB, streaming Private 89,6–91,4 MB — target <80 MB BELUM
  tercapai dan prediksi 85–89 meleset; Schannel terbukti jalan di
  Windows (search 20 + stream). Akar sisa baseline audio/D2D/heap,
  bukan TLS. Detail: docs/laptop-batch3-2026-12-10.txt.
- Setting ringan di `%APPDATA%\MusicPlayerBywan\settings.json`:
  folder terakhir, volume, shuffle/repeat, antrean terakhir.

## Batasan jujur

- Innertube itu antarmuka privat YouTube Music, bukan API resmi.
  Bisa berubah sewaktu-waktu dan playback bisa putus sampai app diperbarui.
  Risiko yang sama kayak Resona dan semua client tidak resmi.
- Tanpa login: lagu yang butuh akun/umur/premium bisa ditolak YouTube.
- Playlist, library, like, dan radio belum ada. Ini MVP dua sumber.
- Belum ada installer/updater; exe portable saja dulu.

## Kredit

Lihat `CREDITS.md`.
