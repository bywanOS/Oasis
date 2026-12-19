# Tampungan revisi Oasis APK — 2026-12-11 (demo dulu, APK belum diubah)

Sumber: screenshot HP Mr Wan 15.04 WIB (`Screenshot_20261211_150403.jpg`) +
15.07 WIB (`Screenshot_20261211_150643.jpg`, hero) + koreksi menyusul.
Status: DIIMPLEMENTASIKAN APK v31 (Mr Wan 17.49 WIB "GASS"), manifest siap belum publish, vonis HP menunggu Mr Wan. Demo mock
gabungan: `preview-demo-hp-gabungan-mock.png` (mock, bukan screenshot APK;
demo lirik saja tetap di `preview-demo-lyrics-hp-mock.png`).

## 1. Lirik versi HP jangan popout polos kepotong
- Masalah di screenshot: popout lirik "It Will Rain" teks polos rata kiri, kepotong
  "...", tombol Tutup — bukan Now Playing/lirik fullscreen.
- Arah demo: HP portrait fullscreen Now Playing (cover/vinyl + ripple memudar,
  judul/artis, kartu lirik) dan halaman Lirik fullscreen.
- Baris lirik aktif center + middle panel (termasuk baris pertama/terakhir),
  highlight nempel teks, baris sekitar redup.
- Terjemahan: pill bahasa (Indonesia/English/Mati) + romanization (Aa) terpisah
  ikonnya; terjemahan tampil di bawah baris aktif.
- Search lirik: ikon search di header + bar "Cari lirik manual kalau kosong / salah"
  (kandidat dipilih, mapping kesimpan — sesuai v28).
- Timeline wave + waktu kiri/kanan, kontrol shuffle/prev/pause/next/repeat satu
  grup rata, back/forward page di topbar (v30) tetap ada di HP.
- Gap/padding rata satu token kiri=kanan atas=bawah, identitas Oasis biru-teal/
  turquoise/pasir, ikon universal tanpa label.

## 2. Ikon Profile vs Logout sama persis (bottom nav HP)
- Masalah: ikon Profile dan Logout identik, dobel makna.
- Arah demo: Profile = avatar/user (kepala + bahu), Logout = log-out
  pintu + panah keluar. Beda jelas, satu makna satu ikon.
- Audit sekalian bottom nav lain (Home/Explore/Library) jangan ada dobel.

## 3. Foto profil akun YouTube tidak tampil
- Masalah: cuma ikon generik + label "Akun YouTube", foto/nama akun asli tidak tampil.
- Arah demo: ambil nama + foto akun asli dari sesi login bila server menyediakan,
  foto crop lingkaran pas (1:1, tidak ellipse); fallback inisial nama kalau foto
  kosong/gagal dimuat. Nama/foto JANGAN dikarang — kalau server tidak menyediakan,
  tampil jujur apa adanya.
- Berlaku di semua permukaan akun (Profile, sidebar/topbar avatar, Settings akun).

## 4. Hero HP cover kecil di tengah, band kosong kiri-kanan
- Masalah di screenshot 15.07: cover "The End Of The World" kecil mengambang
  di tengah panel hero, band kosong besar kiri-kanan cover, panel datar.
- Arah demo: cover FULL-BLEED selebar hero di bagian atas (crop tengah,
  subjek utuh, tanpa distorsi, tanpa band), lalu fade cover ke panel —
  warna panel ikut cover, jangan ada seam (kata terkunci Mr Wan; fade
  smoothstep, alpha habis persis di warna panel posisi yang sama).
- Judul/artis di bawah fade, Putar (pasir) + Acak (outline turquoise) +
  ikon eye-off "Tidak tertarik" satu baris, dots carousel geometri stadium
  presisi (tinggi sama, aktif pill, gap satu token, tidak nabrak tombol).
- Gap/padding rata satu token kiri=kanan, back/forward + search + cast
  topbar tetap, bottom nav ikon Profile ≠ Logout (poin 2).

## 5. Pilihan tampilan lirik HP banyak mode (15.10 WIB)
- Kata Mr Wan: "Nampilin lirik bikin banyak pilihan cuy di hp, tampil 2 2 nya,
  tampil salah satu tapi gmpng pindahnya, terus tampil landscape kyk versi tablett"
- Demo: `preview-demo-lyrics-hp-3mode-mock.png` (mock, bukan screenshot APK).
- Koreksi Mr Wan 15.26 WIB: "Dropdown cuy jgn Pill begitu.." — pemilih mode
  BUKAN pill segmented. **Dropdown** di atas Now Playing: tombol
  label mode aktif + ikon chevron-down, ketuk membuka popout panel Oasis
  (rounded, stroke turquoise) berisi **Both / Cover / Lirik**,
  pilihan aktif bertanda check + highlight, pilihan kesimpan persisten.
  Popout auto-hide: klik di luar / Back / Esc nutup, satu popout saja
  dalam satu waktu (pola floating Oasis v12/v30).
- **A Both (portrait):** cover/vinyl + ripple atas, judul/artis, kartu lirik
  bawah (baris aktif center+middle, terjemahan di bawah baris aktif),
  timeline wave + kontrol satu grup rata.
- **B Satu-satu (portrait):** Cover penuh ATAU Lirik penuh; pindah gampang via
  swipe kiri-kanan ATAU dropdown, dots stadium nunjukin posisi,
  transisi slide mengikuti jari (bukan lompat). Mode Lirik tetap ada pill
  terjemahan + ikon search lirik manual.
- **C Landscape:** kayak versi tablet — cover/vinyl + judul + kontrol kiri,
  lirik kanan center+middle + pill terjemahan + timeline bawah lirik.
  Putar HP ke landscape = otomatis split Both; dropdown tetap ada buat
  override Cover/Lirik saja di landscape.
- Semua mode: baris aktif center + middle termasuk pertama/terakhir,
  highlight nempel teks, gap rata satu token, identitas biru-teal/turquoise/pasir.

## Catatan implementasi nanti (belum dikerjakan)
- Kerjakan sebagai batch APK berikutnya sesudah ACC demo dari Mr Wan.
- Verifikasi di HP portrait beneran (bukan cuma tablet), screenshot asli.

## 6. Explore HP kategori cuma kartu warna polos (15.14 WIB)
- Kata Mr Wan: "Ini juga cuma kartu warna doang cuy..?"
  (screenshot `Screenshot_20261211_151401.jpg`: grid 2 kolom kartu
  gradient warna + ikon + label, kosong datar).
- Fakta server (probe VM 2026-12-11): tombol kategori
  `musicNavigationButtonRenderer` cuma kirim judul + params +
  `leftStripeColor`, TIDAK ada thumbnail kategori. Cover asli harus
  diambil dari halaman kategori: cover playlist pertama di kategori
  itu. Probe 12 kategori screenshot semuanya dapat cover asli
  (Bepergian=Feel Good Hip Hop & R&B, Fokus=Lofi Loft,
  Gaming=Gaming Hits, Merasa senang=Indie Ceria, Olah Raga=Beast Mode
  Hip-Hop, Parti/Pesta=Turn Up Time, Romantis=Pop Sayang,
  Santai=Coffee Shop Blend, Sedih=Burn the Photos,
  Semangat!=Pump-Up Pop, Tidur=Musik Klasik Pengantar Tidur,
  Afrika=Owambe). Jangan karang cover/data.
- Demo: `preview-demo-explore-hp-mock.png` (mock, bukan screenshot
  APK; cover di mock = cover asli hasil probe di atas).
- Arah kartu hidup: cover playlist asli full-bleed kartu (crop tengah
  tanpa distorsi), gradient warna kategori server gelap bawah-kiri
  fade tanpa seam ke cover + tint kategori halus, pola gelombang
  resonansi Oasis alpha rendah pojok kanan-atas (bukan divider
  coretan), ikon Lucide kategori di chip glass kiri-atas, label putih
  bold bawah-kiri. Kartu lebih tinggi dari sekarang (demo ~196dp
  skala mock), gap/padding rata satu token, 2 kolom HP / 4 tablet.
- Implementasi nanti: fetch cover per kategori lazy + cache persisten
  (jangan fetch 40 kategori sekaligus di muka), kartu tampil
  gradient+gelombang+ikon+label dulu, cover fade-in pas datang;
  cover gagal/kosong = fallback gradient itu, bukan cover karangan.
  Audit sama permukaan kartu warna polos lain (chip mood Home tetap
  pill, bukan kartu).

## 7. Library HP buat apa + kartu rapet tanpa gap (15.23 WIB)
- Kata Mr Wan: "Ini library untuk apa cuy,..? Dan itu rapet banget
  lagi disukai sama downloaded..." (screenshot
  `Screenshot_20261211_151551.jpg`: chip Playlist/Album/Artis/Podcast,
  kartu Lagu Disukai + Downloaded nempel tanpa gap, "0 lagu" lalu
  ruang kosong besar sampai player bar).
- Jawaban fungsi yang harus kebaca dari UI-nya sendiri: Library =
  koleksi lu, gabungan lokal + akun YouTube. Isi berguna: playlist
  lokal + playlist akun (label sumber + hitungan lagu asli),
  Lagu Disukai, Downloaded (offline), Terakhir diputar/riwayat,
  filter Album/Artis/Podcast/File lokal yang isinya beneran dari
  kolam lagu/akun/file perangkat — bukan tab kosong.
- Demo: `preview-demo-library-hp-mock.png` (mock, bukan screenshot
  APK; angka di mock contoh, implementasi wajib hitungan asli).
  Kiri keadaan terisi, kanan keadaan kosong.
- Gap: kartu Lagu Disukai/Downloaded dipisah gap satu token
  (demo 24 skala mock), padding kiri=kanan=gap antar kartu,
  gap vertikal antar seksi token sama — DILARANG nempel/rapet.
- Empty state: logo gelombang Oasis transparan saja (tanpa
  background/ilustrasi), judul + teks natural, SATU CTA
  "+ Playlist baru" (anti-dobel), grup tengah — ruang kosong
  besar tanpa isi dilarang; kalau ada riwayat/disukai akun,
  tampilkan itu duluan sebelum empty state.
- Chip filter scroll horizontal normal (bukan peel), label utuh
  tidak kepotong di tengah kata tanpa affordance scroll.

## 8. Hero playlist detail HP cover kolase kecil tengah (16.12 WIB)
- Kata Mr Wan: "Ini juga cuy hero nya nggk full gini"
  (screenshot `Screenshot_20261211_161244.jpg`: playlist "sleep",
  cover kolase 2x2 kecil mengambang tengah, panel kosong besar
  kiri-kanan-atas, judul/meta/tombol di bawahnya).
- Demo: `preview-demo-playlist-hero-hp-mock.png` (mock, bukan
  screenshot APK; kolase dari screenshot Mr Wan).
- Arah: cover/kolase FULL-BLEED selebar hero di atas (crop tengah
  tanpa distorsi/band), fade cover ke panel — warna panel ikut
  cover, jangan ada seam (fade smoothstep alpha habis persis di
  warna panel posisi sama, sistem CoverColor v17). Label PLAYLIST,
  judul, meta pemilik/tahun/jumlah lagu/total durasi, Putar pasir +
  Acak outline turquoise di bawah fade, gap rata satu token.
- Pemilih List/Card BUKAN pill segmented (koreksi dropdown 15.26
  berlaku): dropdown label mode aktif + chevron, popout panel Oasis
  List/Card aktif bertanda check, auto-hide klik luar/Back/Esc,
  pilihan persisten (detail_view). Berlaku semua detail
  playlist/album/podcast/kategori/lokal.
- Audit sama hero detail lain di HP: album, podcast, kategori,
  playlist lokal/Lagu Disukai/Downloaded, halaman artis sempit.

## 9. Player bar APK ikut screenshot Resona + ikon lirik mik -> petik dua (2026-12-14, 04:32 + koreksi 04:39 WIB)
- Sumber: screenshot player bar Resona kiriman Mr Wan 04:32 WIB. KOREKSI 04:39 WIB:
  screenshot itu APK, BUKAN desktop — jadi dua item ini kerjaan APK (Java), bukan
  desktop. Desktop 0.1.54 SENGAJA TIDAK mengerjakannya: desktop tetap layout
  player bar-nya sendiri (dua baris 0.1.49) dan ikon liriknya sudah petik dua (")
  dari dulu. Jangan dipaksa sama persis.
- (a) Ikon LIRIK APK ganti mikrofon/karaoke (mic-vocal, APK v5) jadi PETIK DUA (")
  — sesuai yang Mr Wan bilang dari dulu. Berlaku player bar APK (dan audit
  fullscreen/mini/notifikasi: yang masih mik ikut ganti, satu makna satu ikon).
- (b) Layout player bar APK ikut screenshot, kiri -> kanan: prev | play besar |
  next | waktu | timeline titik-titik | waktu | ikon volume + slider |
  shuffle/repeat (DISATUKAN jadi satu tombol mode putar, cycling Off -> Shuffle ->
  Repeat All -> Repeat One, pola Nomad — dua-duanya aktif bakal bentrok) |
  queue | lirik (") | titik-tiga. Tanpa hati di bar ini (hati tetap di Now
  Playing + notifikasi). Satu baris, semua tengah vertikal sama.
- Status: BACKLOG, belum dikerjakan. Bukan bagian desktop 0.1.54.
