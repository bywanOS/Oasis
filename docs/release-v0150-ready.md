# GitHub Release v0.1.50 — siap dibuat (belum bisa dari VM)

**Alasan belum jadi:** GitHub MCP di VM ini tidak menyediakan tool `create_release`
(dikonfirmasi error server), dan `gh` CLI belum login. Release harus dibuat lewat
browser GitHub (parent agent) di: https://github.com/bywanOS/Oasis/releases/new
Tag: `v0.1.50` — Target: `main` — Title: `Oasis 0.1.50`

## File lampiran (asset) + SHA-256 — semua sudah terverifikasi

| File | Sumber | Ukuran | SHA-256 |
|---|---|---|---|
| Oasis.exe | dist-next50/Oasis.exe (0.1.50) | 4.160.000 byte | `78fd12a35df7f752cd2b91ee7d55fe168adaaeb69443a734dda597e9593fce77` |
| oasis-updater.exe | dist-next50/oasis-updater.exe | 456.704 byte | `b4362c663fa3dd10eb0c3eeef3f91168ea3934660b8b29125f837216efce6116` |
| WebView2Loader.dll | dist-next50/WebView2Loader.dll | 160.880 byte | `86545b66cdb0603bc26b626fb9ad610cb6e71f28d468f5ea66df23b03dda96d5` |
| Oasis.apk | android/dist/Oasis.apk (v0.1.44) | 449.380 byte | `43486251442946f1abc8d7e7d6d4196010cbd6dbe40a68f8f2abe14f85c8e170` |

File-file ini ada di VM: `~/workspace/music-player-bywan/dist-next50/` dan
`~/workspace/music-player-bywan/android/dist/Oasis.apk`.
Hash di atas SUDAH dicocokkan dengan file yang dilayani web
(https://bywan.my.id/oasis/Oasis.exe dan Oasis.apk — hash sama persis).
Installer script sudah di repo (installer/oasis.iss, commit e4bf297c, per-user
tanpa admin) — tidak perlu dilampirkan ulang, cukup disebut di deskripsi.
Exe installer (.exe hasil Inno Setup) BELUM ada — belum ke-build (Wine 32-bit
keblokir di VM); jangan lampirkan.

## Deskripsi release (paste ke body)

```
## Oasis 0.1.50 — Desktop Windows + APK v0.1.44

Desktop 0.1.50 (terinstall + terverifikasi live di laptop 2026-12-14):
- Toggle sidebar panah redup, panel Now Playing bisa di-scroll + cover ikut membesar
- Antrean pindah ke dalam panel kanan — popout antrean dibuang
- Pengaturan + Login di titlebar kanan atas; slide pill 48×96 ala Resona
- Kartu Home/Browse/Artis bisa di-drag horizontal dengan peel + snap 300ms
- Dropdown List/Card diperbaiki (klik Putar semua tidak lagi mendarat di dropdown)

APK v0.1.44 (Android): toggle List/Card di Home, nol ikon play di card,
timeline Garis solid, repeat-one "1" tanpa lingkaran, nav aktif tanpa blok.

### File
- Oasis.exe — desktop Windows 0.1.50, portable (WebView2Loader.dll wajib di samping exe)
- oasis-updater.exe + WebView2Loader.dll — pendamping exe di atas
- Oasis.apk — Android v0.1.44
- Installer: script Inno Setup per-user (tanpa admin) ada di repo `installer/oasis.iss`;
  file exe installer menyusul setelah ke-build di Windows.

### SHA-256
- Oasis.exe: 78fd12a35df7f752cd2b91ee7d55fe168adaaeb69443a734dda597e9593fce77
- oasis-updater.exe: b4362c663fa3dd10eb0c3eeef3f91168ea3934660b8b29125f837216efce6116
- WebView2Loader.dll: 86545b66cdb0603bc26b626fb9ad610cb6e71f28d468f5ea66df23b03dda96d5
- Oasis.apk: 43486251442946f1abc8d7e7d6d4196010cbd6dbe40a68f8f2abe14f85c8e170

### Jujur soal batas
- Exe belum code-signed — Windows SmartScreen bisa memberi peringatan.
  Cek hash di atas sebelum menjalankan.
- RAM desktop saat memutar masih di atas target 80 MB (terakhir 148,9 → 173,3 MB
  Private di 0.1.50) — masih dioptimasi.
- Mode Video (MV) desktop belum memutar video.
```

## Yang sudah selesai di tugas ini
- Verifikasi hash: file web = file repo 0.1.50 / APK v0.1.44 (cocok persis).
- Web bywan.my.id/oasis sudah diubah + ter-push (commit ba48434c di bywanOS/Bywan):
  4 tombol download mengarah ke https://github.com/bywanOS/Oasis/releases/tag/v0.1.50,
  label Desktop 0.1.50 (dulu 0.1.47), APK tetap v0.1.44, plus catatan SmartScreen.
  ⚠️ Tombol-tombol itu akan 404 sampai release v0.1.50 dibuat — buat release-nya
  segera setelah membaca laporan ini.
- README repo bywanOS/Oasis sudah menyebut Desktop 0.1.50 (tidak diubah).

## Yang belum bisa
- Release GitHub v0.1.50 itu sendiri (butuh browser — lihat atas).
- Code-sign exe (tidak ada sertifikat).
- Installer exe (belum ke-build; script sudah di repo).
- 0.1.54/0.1.55 TIDAK dipakai di sini: 0.1.54 belum dipublish, 0.1.55 belum
  terverifikasi live (SSH laptop mati).
