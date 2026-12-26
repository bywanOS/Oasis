<div align="center">

<img src="https://bywan.my.id/oasis/img/logo-oasis.png" alt="Logo Oasis — gelombang resonansi turquoise, ring gelombangnya huruf O Oasis" width="128">

# Oasis

**Open Audio Streaming & Internal Songs**

Pemutar musik ringan yang gw mengembangkan dengan Rust + Win32/Direct2D di
Windows — tanpa framework berat, tanpa WebView yang berjalan terus-menerus.

[![Windows](https://img.shields.io/badge/Windows-v0.1.57-0e7c86?style=flat-square)](https://github.com/bywanOS/Oasis/releases/latest)
![Android](https://img.shields.io/badge/Android-dalam%20pengembangan-0e7c86?style=flat-square)
![Rust](https://img.shields.io/badge/Rust-Win32%20%2F%20Direct2D-123c40?style=flat-square)
[![Halaman intro](https://img.shields.io/badge/bywan.my.id-oasis-123c40?style=flat-square)](https://bywan.my.id/oasis/)

[Unduh](#unduh) · [Tangkapan layar](#tangkapan-layar) · [Fitur](#fitur) ·
[Menjalankan](#menjalankan) · [Batasan](#batasan-yang-masih-gw-kerjakan) · [English](README.md)

</div>

---

## Latar belakang

Gw mengembangkan Oasis karena gw membutuhkan pemutar musik yang ringan.
Pemutar yang gw gunakan sebelumnya terukur **358 MB WorkingSet / 676 MB
private** di laptop gw hanya untuk memutar lagu — terlalu besar untuk
aplikasi dengan satu tugas itu.

Karena itu gw membangunnya sendiri. Target gw adalah **RAM di bawah 80 MB saat memutar lagu**. Itu target,
bukan klaim — angka terakhir yang gw ukur di laptop gw sendiri:
**Private 148,9 → 173,3 MB** saat berjalan (0.1.50). Angka itu masih di
atas target, dan gw masih mengejarnya.

Nama **Oasis** gw pilih pada 10 Desember 2026, bersama trio
Nomad–Caravan–Oasis. Kepanjangannya berasal dari kata-kata gw sendiri: **Open Audio Streaming &
Internal Songs**. Identitas visualnya Oasis sendiri — teal malam, turquoise,
pasir — bukan merah-hitam branding gw yang lain.

## Unduh

| Platform | Ambil di sini | Catatan |
|---|---|---|
| **Windows** | [Halaman release GitHub](https://github.com/bywanOS/Oasis/releases/latest) | Unduh dari release terbaru di halaman tersebut, bukan dari tautan exe lama yang beredar. Portable, tidak perlu instalasi. |
| **Android** | Sedang gw mengembangkan | Versi Android terbaru belum gw publikasikan, jadi gw belum menyediakan tautan unduhannya. |
| **Halaman intro** | [bywan.my.id/oasis](https://bywan.my.id/oasis/) | Versi singkatnya, pakai gambar. |

## Tangkapan layar

### Windows — tangkapan layar asli dari laptop gw

| Home | Browse |
|---|---|
| ![Home Windows — screenshot asli di laptop gw](https://bywan.my.id/oasis/img/desktop-home.png) | ![Browse Windows — screenshot asli di laptop gw](https://bywan.my.id/oasis/img/desktop-browse.png) |

![Flyout tray Windows — screenshot asli di laptop gw](https://bywan.my.id/oasis/img/desktop-flyout.png)

### Android

<img src="https://bywan.my.id/oasis/img/apk-home-mock.png" alt="Home Android — mock pratinjau, bukan screenshot perangkat" width="320">

*Mock pratinjau, bukan screenshot perangkat.*

### Video

Rekaman layar live dari laptop gw, 42 detik, 0.1.50: Home → putar lagu →
seek timeline → List/Card → geser kartu → sembunyiin/munculin Now Playing.

<video src="https://raw.githubusercontent.com/bywanOS/Oasis/main/docs/rec50.mp4" controls width="640"></video>

[Tonton rekaman 0.1.50](docs/rec50.mp4)

## Fitur

| | |
|---|---|
| **YouTube Music** | Pencarian dan streaming langsung, tetap berfungsi tanpa login. Login YouTube bersifat opsional: klik Login, jendela Google terbuka, masuk seperti biasa, selesai. Tanpa Client ID, tanpa Google Cloud. Mode tamu tetap berfitur penuh. Sesi login gw simpan terenkripsi (DPAPI) di laptop; logout menghapusnya. |
| **Lagu lokal** | Buka folder/file, drag-drop, mp3/flac/ogg/wav/m4a/aac plus metadata + cover. |
| **Lirik sinkron** | Per baris dengan auto-scroll, terjemahan (9 bahasa), dan pencarian lirik manual bila lirik tidak ditemukan. |
| **Home personal** | Kalau login (50 lagu + 11 playlist di akun gw), atau rekomendasi umum kalau mode tamu. |
| **List/Card** | Home dan halaman detail dapat berganti antara tampilan list (baris bernomor) dan grid kartu 1:1. Klik kartu untuk langsung memutar, tanpa ikon play yang menempel di kartu. |
| **Timeline seek 4 gaya** | Garis solid, Gelombang, Garis-garis, Gelombang mengalir. Waveform-nya dari puncak PCM asli, bukan karangan. |
| **Flyout tray** | Klik kiri ikon tray, muncul mini player di atas taskbar: cover, judul, timeline, repeat/prev/play/next/heart. |
| **Antrean** | Seret untuk mengurutkan ulang, repeat off/all/one, shuffle, Radio + autoplay kalau antrean habis, sleep timer. |
| **Download offline** | Lagu bisa diunduh dan diputar tanpa internet. |
| **SMTC asli** | Judul/artis/cover/posisi kebaca overlay Windows dan media keys. |
| **Link submit, Library + deep link** | Tempel tautan lagu dan lagu langsung terbuka; Library terstruktur, deep link berfungsi. |
| **Panel lirik per kata** | Lirik jalan per kata, plus Kinetic Wave Wall. |
| **In-app update** | Jalurnya tersedia di dalam aplikasi, tetapi belum pernah gw uji ujung ke ujung. |

## Menjalankan

Jalankan `Oasis.exe` (Windows) — tidak perlu instalasi.

Build dari source (cross-compile dari Linux):

```bash
cargo test
cargo build --release --target x86_64-pc-windows-gnu --bin Oasis
```

Hasilnya: `target/x86_64-pc-windows-gnu/release/Oasis.exe`.

## Batasan yang masih gw kerjakan

> [!NOTE]
> Yang belum berfungsi, gw sebutkan apa adanya — nomor versi menunjukkan
> terakhir kali batasan itu terlihat.

- **Innertube itu antarmuka privat YouTube Music**, bukan API resmi. Bisa
  berubah sewaktu-waktu dan playback bisa putus sampai app diperbarui.
- **RAM saat memutar lagu masih di atas target 80 MB** (terakhir Private
  148,9 → 173,3 MB di 0.1.50). Lagi gw kejar.
- **Mode Video/MV di desktop belum memutar video** — masih cover samar +
  status jujur. Di Android MV-nya jalan.
- Seek timeline di Windows sempat tidak aktif/muncul di beberapa layout —
  **sudah diperbaiki di 0.1.49**.
- Scroll panel Now Playing pakai wheel belum jalan (0.1.50).
- Pilih List di saklar List/Card belum ganti tampilan (0.1.50).
- Drag kartu diduga malah nge-play lagu, bukan cuma geser (0.1.50, masih
  dicek).
- Tanpa login, lagu yang butuh akun/umur/premium bisa ditolak YouTube.
- Stream kadang berhenti di sekitar 1:05. Penyebabnya masih gw telusuri.
- Dropdown sumber lirik di panel belum terbukti bener di semua kondisi.
- Update dari dalam app belum pernah gw tes ujung ke ujung.
- RAM belum gw ukur tuntas di versi live sekarang (0.1.57-fix58 di laptop
  gw). Angka 0.1.50 di atas itu pengukuran terakhir yang gw punya.

Soal Linux, jawaban gw sendiri saat ditanya:

> untuk saat ini belum ada bang, nextnya lah InsyaAllah accross platform, jujur ini juga masih banyak yang perlu dioptimalin...

## Kredit

Detailnya ada di [`CREDITS.md`](CREDITS.md).

<div align="center">

Bagian dari trio **Nomad–Caravan–Oasis** · [bywan.my.id](https://bywan.my.id)

</div>
