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

## v3 (versionCode 3, 2026-12-11)
Redesign total UI dari screenshot MatePad Mr Wan ("jelek bgt") +
koreksi UI/UX ikutin struktur/interaksi referensi video Resona,
identitas Oasis tetap: rail kiri 92dp logo wave jelas + nav
ikon+label ringkas (Home/Browse/Library, Settings + login avatar
bawah, satu entri login), topbar search pill tengah tanpa tombol
Cari + ikon output Phosphor (emoji satelit dibuang), greeting,
hero carousel 5 lagu auto-slide 5 dtk + swipe + dots, cover kotak
full atas-bawah kanan fade kiri selebar cover+90dp tanpa garis,
Play/Acak pill proporsional, speed dial + chips mood outline
ringkas, seksi horizontal kartu 148 rounded 16 cover utuh fade
bawah + play pasir kecil + Putar semua di header seksi, Browse
kartu gradasi diagonal, Library chips pill + kartu ikon, baris
lagu panel rounded cover clip 12, player bar floating rounded
seek+ waktu di atas, cover+judul kiri, prev/play pasir/next tengah
grup rapat, kanan heart outline/fill, lirik quotes, titik-tiga,
volume ikon+slider; fullscreen/queue/Settings/menu ikut sistem
sama, ikon Phosphor asli (assets/icons alpha -> drawable-nodpi),
universal tanpa label, gap satu token 8/12/16/20. Preview
docs/preview-v3-mock.png = MOCK render geometri baru, bukan
screenshot tablet. Belum teruji di MatePad.
