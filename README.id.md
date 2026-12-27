<div align="center">

<img src="https://bywan.my.id/oasis/img/logo-oasis.png" alt="Logo Oasis — gelombang resonansi turquoise, ring gelombangnya huruf O Oasis" width="128">

# Oasis

**Open Audio Streaming & Internal Songs**

Pemutar musik ringan berbasis Rust + Win32/Direct2D di Windows — tanpa
framework berat, tanpa WebView yang berjalan terus-menerus.

[![Windows](https://img.shields.io/badge/Windows-v0.1.57-0e7c86?style=flat-square)](https://github.com/bywanOS/Oasis/releases/latest)
![Android](https://img.shields.io/badge/Android-dalam%20pengembangan-0e7c86?style=flat-square)
![Rust](https://img.shields.io/badge/Rust-Win32%20%2F%20Direct2D-123c40?style=flat-square)
[![Halaman intro](https://img.shields.io/badge/bywan.my.id-oasis-123c40?style=flat-square)](https://bywan.my.id/oasis/)

[Unduh](#unduh) · [Tangkapan layar](#tangkapan-layar) · [Fitur](#fitur) ·
[Menjalankan](#menjalankan) · [Batasan](#batasan-saat-ini) · [English](README.md)

</div>

---

## Latar belakang

Oasis dikembangkan untuk satu alasan sederhana: pemutar musik seharusnya
ringan. Pemutar yang digunakan sebelumnya terukur **358 MB WorkingSet /
676 MB private** di laptop referensi hanya untuk memutar lagu — terlalu
besar untuk aplikasi dengan satu tugas tersebut.

Targetnya adalah **RAM di bawah 80 MB saat memutar lagu**. Itu target,
bukan klaim — pengukuran terakhir di laptop referensi menunjukkan
**Private 148,9 → 173,3 MB** saat berjalan (0.1.50). Angka tersebut masih
di atas target, dan optimasinya masih berjalan.

Nama **Oasis** dipilih pada 10 Desember 2026, bersama trio
Nomad–Caravan–Oasis. Kepanjangannya: **Open Audio Streaming & Internal
Songs**. Identitas visualnya khas Oasis — teal malam, turquoise, pasir —
berbeda dari branding merah-hitam yang digunakan di tempat lain.

## Unduh

| Platform | Ambil di sini | Catatan |
|---|---|---|
| **Windows** | [Halaman release GitHub](https://github.com/bywanOS/Oasis/releases/latest) | Unduh dari release terbaru di halaman tersebut, bukan dari tautan exe lama yang beredar. Portable, tidak perlu instalasi. |
| **Android** | Dalam pengembangan | Versi Android terbaru belum dipublikasikan, sehingga tautan unduhannya belum disediakan. |
| **Halaman intro** | [bywan.my.id/oasis](https://bywan.my.id/oasis/) | Versi singkatnya, pakai gambar. |

## Tangkapan layar

### Windows — tangkapan layar asli

| Home | Browse |
|---|---|
| ![Home Windows — tangkapan layar asli](https://bywan.my.id/oasis/img/desktop-home.png) | ![Browse Windows — tangkapan layar asli](https://bywan.my.id/oasis/img/desktop-browse.png) |

![Flyout tray Windows — tangkapan layar asli](https://bywan.my.id/oasis/img/desktop-flyout.png)

### Android

<img src="https://bywan.my.id/oasis/img/apk-home-mock.png" alt="Home Android — mock pratinjau, bukan screenshot perangkat" width="320">

*Mock pratinjau, bukan screenshot perangkat.*

### Video

Rekaman layar langsung, 42 detik, 0.1.50: Home → putar lagu →
seek timeline → List/Card → geser kartu → sembunyikan/tampilkan Now Playing.

<video src="https://raw.githubusercontent.com/bywanOS/Oasis/main/docs/rec50.mp4" controls width="640"></video>

[Tonton rekaman 0.1.50](docs/rec50.mp4)

## Fitur

| | |
|---|---|
| **YouTube Music** | Pencarian dan streaming langsung, tetap berfungsi tanpa login. Login YouTube bersifat opsional: klik Login, jendela Google terbuka, masuk seperti biasa, selesai. Tanpa Client ID, tanpa Google Cloud. Mode tamu tetap berfitur penuh. Sesi login tersimpan terenkripsi (DPAPI) di perangkat; logout menghapusnya. |
| **Lagu lokal** | Buka folder/file, drag-drop, mp3/flac/ogg/wav/m4a/aac plus metadata + cover. |
| **Lirik sinkron** | Per baris dengan auto-scroll, terjemahan (9 bahasa), dan pencarian lirik manual bila lirik tidak ditemukan. |
| **Home personal** | Terpersonalisasi saat login (50 lagu + 11 playlist pada akun referensi), atau rekomendasi umum pada mode tamu. |
| **List/Card** | Home dan halaman detail dapat berganti antara tampilan list (baris bernomor) dan grid kartu 1:1. Klik kartu untuk langsung memutar, tanpa ikon play yang menempel di kartu. |
| **Timeline seek 4 gaya** | Garis solid, Gelombang, Garis-garis, Gelombang mengalir. Waveform-nya dari puncak PCM asli, bukan karangan. |
| **Flyout tray** | Klik kiri ikon tray, muncul mini player di atas taskbar: cover, judul, timeline, repeat/prev/play/next/heart. |
| **Antrean** | Seret untuk mengurutkan ulang, repeat off/all/one, shuffle, Radio + autoplay kalau antrean habis, sleep timer. |
| **Download offline** | Lagu bisa diunduh dan diputar tanpa internet. |
| **SMTC asli** | Judul/artis/cover/posisi kebaca overlay Windows dan media keys. |
| **Link submit, Library + deep link** | Tempel tautan lagu dan lagu langsung terbuka; Library terstruktur, deep link berfungsi. |
| **Panel lirik per kata** | Lirik jalan per kata, plus Kinetic Wave Wall. |
| **In-app update** | Jalurnya tersedia di dalam aplikasi, tetapi belum pernah diuji ujung ke ujung. |

## Menjalankan

Jalankan `Oasis.exe` (Windows) — tidak perlu instalasi.

Build dari source (cross-compile dari Linux):

```bash
cargo test
cargo build --release --target x86_64-pc-windows-gnu --bin Oasis
```

Hasilnya: `target/x86_64-pc-windows-gnu/release/Oasis.exe`.

## Batasan saat ini

> [!NOTE]
> Batasan yang diketahui disebutkan apa adanya — nomor versi menunjukkan
> terakhir kali batasan tersebut terlihat.

- **Innertube itu antarmuka privat YouTube Music**, bukan API resmi. Bisa
  berubah sewaktu-waktu dan playback bisa putus sampai app diperbarui.
- **RAM saat memutar lagu masih di atas target 80 MB** (terakhir Private
  148,9 → 173,3 MB di 0.1.50). Optimasinya masih berjalan.
- **Mode Video/MV di desktop belum memutar video** — masih cover samar +
  status jujur. Di Android MV-nya jalan.
- Seek timeline di Windows sempat tidak aktif/muncul di beberapa layout —
  **sudah diperbaiki di 0.1.49**.
- Scroll panel Now Playing pakai wheel belum jalan (0.1.50).
- Pilih List di saklar List/Card belum ganti tampilan (0.1.50).
- Drag kartu diduga malah nge-play lagu, bukan cuma geser (0.1.50, masih
  dicek).
- Tanpa login, lagu yang butuh akun/umur/premium bisa ditolak YouTube.
- Stream kadang berhenti di sekitar 1:05. Penyebabnya masih ditelusuri.
- Dropdown sumber lirik di panel belum terbukti bener di semua kondisi.
- Update dari dalam aplikasi belum pernah diuji ujung ke ujung.
- RAM pada versi live saat ini (0.1.57-fix58) belum diukur secara tuntas.
  Angka 0.1.50 di atas adalah pengukuran terakhir yang tersedia.

Soal ketersediaan Linux, berikut jawaban pengembangnya secara verbatim:

> untuk saat ini belum ada bang, nextnya lah InsyaAllah accross platform, jujur ini juga masih banyak yang perlu dioptimalin...

## Kredit

Detailnya ada di [`CREDITS.md`](CREDITS.md).

<div align="center">

Bagian dari trio **Nomad–Caravan–Oasis** · [bywan.my.id](https://bywan.my.id)

</div>
