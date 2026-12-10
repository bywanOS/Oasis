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

## v2 (versionCode 2, 2026-12-11)
Adaptasi fitur referensi tablet Resona, layout Oasis sendiri:
Home speed dial (pin/riwayat/disukai) + chips mood + Featured + seksi
horizontal playlist/album/artis; Browse kategori mood/genre asli
innertube; Library filter Semua/Playlist/Album/Artis/Podcast/Di
perangkat + kartu Liked/Downloaded + artis lingkaran; player
fullscreen cover vinyl muter 360 + riak organik kiri, lirik kanan
(landscape), queue Up next drag reorder + menu + Clear; sleep timer
termasuk akhir lagu; menu lagu Start radio (50 lagu innertube next),
Putar berikutnya, antrean, playlist, Share, View artist/album, Lyric
preview, Download offline m4a ke files/downloads, Pin speed dial,
Details; cast = daftar route audio sistem (transfer Chromecast BELUM
bisa); notifikasi media; Settings theme/romanization/crossfade
fade-in/normalize/equalizer/autoplay/hide explicit/hide video/keep
screen/kualitas streaming+download/storage cache+unduhan/About
licenses/update. AI translator + mono BELUM bisa (ditandai jujur di
Settings, bukan tombol palsu). Probe live: radio 50 videoId, kategori
mood/genre, podcast MPSP + episode multi-row, kategori Santai.
Belum teruji di MatePad/emulator.
