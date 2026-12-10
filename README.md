# Oasis — Open Audio Streaming & Internal Songs

Music player Windows, pengganti Resona yang keukur 358 MB
WorkingSet / 676 MB private di laptop Mr Wan cuma buat muter lagu.
Dibangun Rust + Win32/Direct2D, jalur yang sama kayak Nomad.
Target RAM di bawah 80 MB pas muter lagu — target, bukan klaim;
angka aslinya diukur di laptop Mr Wan.

Nama publiknya **Oasis** (dipilih Mr Wan 2026-12-10, trio
Nomad–Caravan–Oasis), kepanjangannya dari kata-katanya sendiri:
**Open Audio Streaming & Internal Songs**. Rename total selesai di
batch 5 (2026-12-10): judul window, exe `Oasis.exe`, folder settings
`%APPDATA%\Oasis` dengan migrasi otomatis dari folder lama
MusicPlayerBywan (playlist/antrean tidak hilang, file lama tidak
dihapus). Identitas visual Oasis sendiri — teal malam, turquoise,
pasir, hijau palem — bukan merah-hitam branding Bywan
(koreksi keras Mr Wan 2026-12-10). Logo gelombang resonansi
turquoise pilihan final Mr Wan (ring gelombang = O Oasis);
asetnya `assets/logo-oasis.png` + `assets/oasis.ico`,
satu file masing-masing, gampang diganti. Windows dulu; antrean
berikutnya APK
Android, dan APK-nya wajib
in-app update dari versi pertama (cek versi saat dibuka, popup
update, unduh APK, verifikasi hash, buka installer Android — pola
Bywan Agent/Caravan). Inti innertube/lirik/playlist dijaga tidak
terikat Windows supaya gampang dibagi ke APK nanti.

## Cara jalanin

Jalankan `Oasis.exe`. Tidak perlu install, tidak ada WebView.

Build dari source (di VM Linux, cross-compile):

```
cargo test
cargo build --release --target x86_64-pc-windows-gnu --bin Oasis
```

Hasil: `target/x86_64-pc-windows-gnu/release/Oasis.exe` (ikon +
version info disematkan build.rs lewat windres kalau tersedia).

Probe innertube live (search + stream + lirik, tanpa GUI):

```
cargo run --bin probe-innertube -- "Raissa Anggiani Losing Us"
```

## Fitur

- **Home** rekomendasi YouTube Music tanpa login (seksi umum kayak
  "Mix lagu" + playlist "Throwbacks", klik playlist buat lihat isi +
  putar semua). Ini rekomendasi umum, BUKAN personal. Home dimuat
  lazy sesudah window tampil.
- **Login YouTube opsional** (batch 6, belum terpasang di laptop):
  OAuth 2.0 device flow resmi Google. Mode tamu tetap full. Login
  membuka Home personal + playlist library + lagu disukai + riwayat
  bila token diterima YouTube Music. Sekali buat OAuth client ID
  tipe "TVs and Limited Input devices" di Google Cloud Console
  (YouTube Data API v3 aktif), tempel Client ID/secret di panel
  Login, klik Mulai login, masukkan kode di halaman resmi Google
  yang kebuka — password diisi sendiri di sana, Oasis tidak pernah
  melihatnya. Sesi disimpan DPAPI di `%APPDATA%\Oasis\auth.bin`,
  logout menghapusnya. Jujur: innertube privat dan token OAuth
  dilaporkan mulai ditolak YTM sejak Sep 2025; kalau ditolak, app
  jatuh kembali ke Home umum dan bilang apa adanya.
- **Playlist lokal**: buat playlist, tambah lagu dari Home/Cari/
  detail playlist/File Lokal pakai tombol +, hapus lagu, hapus
  playlist, putar playlist jadi antrean. Tersimpan di settings.
- **YouTube Music** tanpa WebView: search lewat innertube (WEB_REMIX),
  stream audio langsung dengan visitorData, diputar streaming per
  chunk Range 256 KiB (tidak unduh utuh, seek jalan). Client stream
  VISIONOS duluan: URL ANDROID_VR/IOS terbukti cuma bisa diambil
  1 MiB pertama lalu 403 (lagu kepotong di tengah, probe 2026-12-10
  3 lagu); URL divalidasi bisa lewat 1 MiB sebelum diterima, reader
  retry + refresh URL segar kalau server menolak di tengah lagu, dan
  stream putus tidak lagi dianggap lagu habis. Format diutamakan
  m4a/AAC itag 140 (decoder symphonia tidak bisa opus).
- **File lokal**: buka folder/file (dialog Windows), drag-drop,
  scan rekursif mp3/flac/ogg/wav/m4a/aac, metadata + cover tertanam.
  Opus tidak didukung (decoder symphonia tidak punya codec opus),
  alac/adpcm/aiff/caf/mkv juga dipangkas dari build demi RAM.
- Satu engine rodio + symphonia buat dua sumber.
- Antrean, next/prev, seek, volume, mute, shuffle, repeat off/all/one.
- **SMTC asli** didaftarkan ke jendela: judul/artis/album/cover/posisi
  kebaca overlay Windows, media keys, dan Nomad — tanpa baca player.json.
- Lirik LRCLIB sinkron per baris (baris aktif pasir + pill), auto-scroll,
  fallback lirik polos.
- RAM dijaga: thumbnail diminta ukuran tampil (120/240), decode thumb
  64px/cover 112px, cache thumb LRU berbatas 36, satu HTTP agent
  bersama (pool idle dibatasi), sink audio lazy dan dilepas sesudah
  lagu habis, redraw cuma saat ada perubahan, brush di-cache per
  warna (dulu dibuat ulang puluhan kali per frame), minimize melepas
  backbuffer render target + bitmap thumb/ikon, TLS Schannel bawaan
  Windows (bukan rustls+aws-lc), codec symphonia seperlunya. Angka
  terakhir di laptop (2026-12-10, batch 4): idle+Home Private
  85,8 MB, streaming Private 86,9–89,1 MB — target <80 MB BELUM
  tercapai. Lagu full + auto-next terbukti di batch 4. Detail:
  docs/laptop-batch4-2026-12-10.txt.
- Setting ringan di `%APPDATA%\Oasis\settings.json` (migrasi
  otomatis dari folder lama MusicPlayerBywan):
  folder terakhir, volume, shuffle/repeat, antrean terakhir, playlist.

## Batasan jujur

- Innertube itu antarmuka privat YouTube Music, bukan API resmi.
  Bisa berubah sewaktu-waktu dan playback bisa putus sampai app diperbarui.
  Risiko yang sama kayak Resona dan semua client tidak resmi.
- Tanpa login: lagu yang butuh akun/umur/premium bisa ditolak YouTube,
  dan rekomendasi Home cuma yang umum, bukan personal.
- Login belum terbukti di akun asli sampai dicoba sendiri; radio
  belum ada.
- Belum ada installer/updater; exe portable saja dulu.

## Kredit

Lihat `CREDITS.md`.
