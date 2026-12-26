<div align="center">

<img src="https://bywan.my.id/oasis/img/logo-oasis.png" alt="Logo Oasis — gelombang resonansi turquoise, ring gelombangnya huruf O Oasis" width="128">

# Oasis

**Open Audio Streaming & Internal Songs**

Music player yang gw bikin biar ringan — Rust + Win32/Direct2D di Windows,
tanpa framework berat, tanpa WebView yang nyala terus.

[![Windows](https://img.shields.io/badge/Windows-v0.1.57-0e7c86?style=flat-square)](https://github.com/bywanOS/Oasis/releases/latest)
![Android](https://img.shields.io/badge/Android-lagi%20gw%20kerjain-0e7c86?style=flat-square)
![Rust](https://img.shields.io/badge/Rust-Win32%20%2F%20Direct2D-123c40?style=flat-square)
[![Halaman intro](https://img.shields.io/badge/bywan.my.id-oasis-123c40?style=flat-square)](https://bywan.my.id/oasis/)

[Download](#download) · [Tampilan](#tampilan) · [Fitur](#yang-bisa-oasis-lakuin) ·
[Build](#cara-jalanin) · [Batasan jujur](#batasan-jujur) · [English](README.md)

</div>

---

## Kenapa Oasis dibuat

Gw bikin Oasis karena gw butuh music player yang ringan. Player yang gw
pakai sebelumnya keukur **358 MB WorkingSet / 676 MB private** di laptop gw
cuma buat muter lagu — kegedean buat app yang kerjaannya cuma itu.

Jadi gw bangun sendiri. Target gw **RAM di bawah 80 MB pas muter lagu**.
Itu target, bukan klaim — angka terakhir yang gw ukur di laptop gw sendiri:
**Private 148,9 → 173,3 MB** pas jalan (0.1.50). Masih di atas target, dan
gw masih ngejar itu.

Nama **Oasis** gw pilih 10 Desember 2026, bareng trio Nomad–Caravan–Oasis.
Kepanjangannya dari kata-kata gw sendiri: **Open Audio Streaming &
Internal Songs**. Identitas visualnya Oasis sendiri — teal malam, turquoise,
pasir — bukan merah-hitam branding gw yang lain.

## Download

| Platform | Ambil di sini | Catatan |
|---|---|---|
| **Windows** | [Halaman release GitHub](https://github.com/bywanOS/Oasis/releases/latest) | Ambil dari release paling baru di situ, jangan dari link exe lama yang beredar. Portable, nggak perlu install. |
| **Android** | Lagi gw kerjain | Versi Android barunya belum gw publish, jadi gw nggak akan ngasih link yang belum gw putusin sendiri. |
| **Halaman intro** | [bywan.my.id/oasis](https://bywan.my.id/oasis/) | Versi singkatnya, pakai gambar. |

## Tampilan

### Windows — screenshot asli di laptop gw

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

## Yang bisa Oasis lakuin

| | |
|---|---|
| **YouTube Music** | Search + streaming langsung, tanpa login pun jalan. Login YouTube itu opsional dan simpel kayak Resona: klik Login, jendela Google kebuka, login kayak biasa, beres. Tanpa Client ID, tanpa Google Cloud. Mode tamu tetap full fitur. Sesi login gw simpan terenkripsi (DPAPI) di laptop, logout langsung hapus. |
| **Lagu lokal** | Buka folder/file, drag-drop, mp3/flac/ogg/wav/m4a/aac plus metadata + cover. |
| **Lirik sinkron** | Per baris, auto-scroll, plus terjemahan (9 bahasa) dan cari lirik manual kalau liriknya nggak ketemu. |
| **Home personal** | Kalau login (50 lagu + 11 playlist di akun gw), atau rekomendasi umum kalau mode tamu. |
| **List/Card** | Home dan halaman detail bisa ganti tampilan list (baris bernomor) atau grid kartu kotak 1:1. Klik kartu langsung play, nggak ada ikon play nempel di kartu. |
| **Timeline seek 4 gaya** | Garis solid, Gelombang, Garis-garis, Gelombang mengalir. Waveform-nya dari puncak PCM asli, bukan karangan. |
| **Flyout tray** | Klik kiri ikon tray, muncul mini player di atas taskbar: cover, judul, timeline, repeat/prev/play/next/heart. |
| **Antrean** | Drag buat urut ulang, repeat off/all/one, shuffle, Radio + autoplay kalau antrean habis, sleep timer. |
| **Download offline** | Lagu bisa diunduh dan diputar tanpa internet. |
| **SMTC asli** | Judul/artis/cover/posisi kebaca overlay Windows dan media keys. |
| **Link submit, Library + deep link** | Tempel link lagu langsung kebuka, Library gw rapiin, deep link jalan. |
| **Panel lirik per kata** | Lirik jalan per kata, plus Kinetic Wave Wall. |
| **In-app update** | Ada jalurnya di dalam app, tapi jujur: belum pernah gw tes ujung ke ujung. |

## Cara jalanin

Jalanin `Oasis.exe` (Windows) — nggak perlu install.

Build dari source (cross-compile dari Linux):

```bash
cargo test
cargo build --release --target x86_64-pc-windows-gnu --bin Oasis
```

Hasilnya: `target/x86_64-pc-windows-gnu/release/Oasis.exe`.

## Batasan jujur

> [!NOTE]
> Yang belum jalan, disebut apa adanya — nomor versi itu terakhir kali
> batasannya kelihatan.

- **Innertube itu antarmuka privat YouTube Music**, bukan API resmi. Bisa
  berubah sewaktu-waktu dan playback bisa putus sampai app diperbarui.
- **RAM pas muter lagu masih di atas target 80 MB** (terakhir Private
  148,9 → 173,3 MB di 0.1.50). Lagi gw kejar.
- **Mode Video/MV di desktop belum memutar video** — masih cover samar +
  status jujur. Di Android MV-nya jalan.
- Seek timeline di Windows sempat nggak aktif/muncul di beberapa layout —
  **sudah diperbaiki di 0.1.49**.
- Scroll panel Now Playing pakai wheel belum jalan (0.1.50).
- Pilih List di saklar List/Card belum ganti tampilan (0.1.50).
- Drag kartu diduga malah nge-play lagu, bukan cuma geser (0.1.50, masih
  dicek).
- Tanpa login, lagu yang butuh akun/umur/premium bisa ditolak YouTube.
- Stream kadang berhenti di sekitar 1:05. Masih gw cari biangnya.
- Dropdown sumber lirik di panel belum terbukti bener di semua kondisi.
- Update dari dalam app belum pernah gw tes ujung ke ujung.
- RAM belum gw ukur tuntas di versi live sekarang (0.1.57-fix58 di laptop
  gw). Angka 0.1.50 di atas itu pengukuran terakhir yang gw punya.

Soal Linux, kata gw sendiri pas ditanya orang:

> untuk saat ini belum ada bang, nextnya lah InsyaAllah accross platform, jujur ini juga masih banyak yang perlu dioptimalin...

## Kredit

Lihat [`CREDITS.md`](CREDITS.md).

<div align="center">

Bagian dari trio **Nomad–Caravan–Oasis** · [bywan.my.id](https://bywan.my.id)

</div>
