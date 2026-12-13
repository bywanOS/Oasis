# Oasis — Open Audio Streaming & Internal Songs

> Baca dalam Bahasa Inggris: [README.md](README.md)

![Oasis](https://bywan.my.id/oasis/img/logo-oasis.png)

Gw bikin Oasis karena gw butuh music player yang ringan. Player yang gw pakai
sebelumnya keukur 358 MB WorkingSet / 676 MB private di laptop gw cuma buat
muter lagu — kegedean buat app yang kerjaannya cuma itu. Jadi gw bangun
sendiri: Rust + Win32/Direct2D, tanpa framework berat, tanpa WebView yang
nyala terus. Target gw RAM di bawah 80 MB pas muter lagu. Itu target, bukan
klaim — angka terakhir yang gw ukur di laptop gw sendiri: Private 148,9 → 173,3 MB
pas jalan (0.1.50). Masih di atas target, dan gw masih ngejar itu.

Nama **Oasis** gw pilih 10 Desember 2026, bareng trio Nomad–Caravan–Oasis.
Kepanjangannya dari kata-kata gw sendiri: **Open Audio Streaming &
Internal Songs**. Identitas visualnya Oasis sendiri — teal malam, turquoise,
pasir — bukan merah-hitam branding gw yang lain. Logonya gelombang resonansi
turquoise, ring gelombang itu huruf O-nya Oasis.

## Tampilan

### Windows

![Home Windows — screenshot asli di laptop gw](https://bywan.my.id/oasis/img/desktop-home.png)

![Browse Windows — screenshot asli di laptop gw](https://bywan.my.id/oasis/img/desktop-browse.png)

![Flyout tray Windows — screenshot asli di laptop gw](https://bywan.my.id/oasis/img/desktop-flyout.png)

### Android

![Home Android — mock pratinjau, bukan screenshot perangkat](https://bywan.my.id/oasis/img/apk-home-mock.png)

### Video

Rekaman layar live dari laptop gw, 42 detik, 0.1.50: Home → putar lagu →
seek timeline → List/Card → geser kartu → sembunyiin/munculin Now Playing.

<video src="https://raw.githubusercontent.com/bywanOS/Oasis/main/docs/rec50.mp4" controls width="640"></video>

[Tonton rekaman 0.1.50](docs/rec50.mp4)

## Download

- **Windows:** [Oasis.exe v0.1.50](https://bywan.my.id/oasis/Oasis.exe) —
  portable, nggak perlu install. `WebView2Loader.dll` harus ada di samping
  exe (cuma dipakai pas jendela login, abis itu mati). Update berikutnya
  bisa langsung dari dalam app (Settings → Check for updates).
- **Android:** [Oasis.apk v0.1.44](https://bywan.my.id/oasis/Oasis.apk) —
  in-app update dari versi pertama.
- **Halaman intro:** [bywan.my.id/oasis](https://bywan.my.id/oasis/)

## Yang bisa Oasis lakuin

- **YouTube Music** — search + streaming langsung, tanpa login pun jalan.
  Login YouTube itu opsional dan simpel kayak Resona: klik Login, jendela
  Google kebuka, login kayak biasa, beres. Tanpa Client ID, tanpa Google
  Cloud. Mode tamu tetap full fitur. Sesi login gw simpan terenkripsi
  (DPAPI) di laptop, logout langsung hapus.
- **Lagu lokal** — buka folder/file, drag-drop, mp3/flac/ogg/wav/m4a/aac
  plus metadata + cover.
- **Lirik sinkron** per baris, auto-scroll, plus terjemahan (9 bahasa) dan
  cari lirik manual kalau liriknya nggak ketemu.
- **Home personal** kalau login (50 lagu + 11 playlist di akun gw), atau
  rekomendasi umum kalau mode tamu.
- **List/Card** — Home dan halaman detail bisa ganti tampilan list
  (baris bernomor) atau grid kartu kotak 1:1. Klik kartu langsung play,
  nggak ada ikon play nempel di kartu.
- **Timeline seek 4 gaya** — Garis solid, Gelombang, Garis-garis,
  Gelombang mengalir. Waveform-nya dari puncak PCM asli, bukan karangan.
- **Flyout tray** — klik kiri ikon tray, muncul mini player di atas
  taskbar: cover, judul, timeline, repeat/prev/play/next/heart.
- **Antrean** — drag buat urut ulang, repeat off/all/one, shuffle,
  Radio + autoplay kalau antrean habis, sleep timer.
- **Download offline** — lagu bisa diunduh dan diputar tanpa internet.
- **SMTC asli** — judul/artis/cover/posisi kebaca overlay Windows dan
  media keys.
- **In-app update** — Windows dan Android sama-sama bisa update dari
  dalam app, versi dibandingin pakai versionCode, hash diverifikasi
  sebelum dipasang.

## Cara jalanin

Jalanin `Oasis.exe` (Windows) — nggak perlu install.

Build dari source (cross-compile dari Linux):

```
cargo test
cargo build --release --target x86_64-pc-windows-gnu --bin Oasis
```

Hasilnya: `target/x86_64-pc-windows-gnu/release/Oasis.exe`.

## Batasan jujur

- Innertube itu antarmuka privat YouTube Music, bukan API resmi. Bisa
  berubah sewaktu-waktu dan playback bisa putus sampai app diperbarui.
- RAM pas muter lagu masih di atas target 80 MB (terakhir Private 148,9 → 173,3 MB
  di 0.1.50). Lagi gw kejar.
- Mode Video/MV di desktop belum memutar video — masih cover samar
  + status jujur. Di Android MV-nya jalan.
- Seek timeline di Windows sempat nggak aktif/muncul di beberapa layout
  — sudah diperbaiki di 0.1.49.
- Scroll panel Now Playing pakai wheel belum jalan (0.1.50).
- Pilih List di saklar List/Card belum ganti tampilan (0.1.50).
- Drag kartu diduga malah nge-play lagu, bukan cuma geser (0.1.50,
  masih dicek).
- Tanpa login, lagu yang butuh akun/umur/premium bisa ditolak YouTube.

## Kredit

Lihat `CREDITS.md`.
