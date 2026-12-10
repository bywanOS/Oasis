# Oasis Android

APK v1 (versionCode 1), package id.bywan.oasis, minSdk 26, target 34.
Build: ./build.sh (aapt2+javac+d8+zipalign+apksigner, toolchain Caravan).
Hasil: dist/Oasis.apk signed oasis.keystore (JANGAN hilang, update wajib
key sama). Password keystore ada di build.sh.

In-app update dari v1: cek https://bywan.my.id/oasis/update.json saat
buka + manual di Settings, popup, unduh apkUrl, verifikasi sha256,
installer Android. Manifest/APK BELUM dipublish — publish nunggu ACC
Mr Wan. Template manifest siap di dist/update.json; tiap rilis naikkan
versionCode di AndroidManifest + update.json, isi sha256 APK baru.

Isi: Home rekomendasi (personal sesudah login), cari, streaming m4a
VISIONOS + validasi 1 MiB, antrean, lirik LRCLIB center-middle,
playlist lokal + Lagu Disukai, file lokal MediaStore, background
playback foreground service + notifikasi media + MediaSession,
login YouTube WebView cookie SAPISID terenkripsi AndroidKeyStore
(Google bisa menolak login WebView; guest tetap full).

Belum teruji di MatePad/emulator: install, playback nyata, login.
