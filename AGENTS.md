# Oasis — aturan project

- Receipts, Please mode KAWAL: bukti dulu, klaim belakangan.
  RAM/SMTC/GUI belum terverifikasi sampai diukur/dicoba di laptop Mr Wan.
- Stack dikunci: Rust + Win32/Direct2D. Bukan Slint/egui/Tauri.
  WebView2 hanya jendela login sesaat (gas Mr Wan 15:07 WIB),
  tidak pernah nyala menetap.
- Target RAM < 80 MB pas muter lagu, diukur di laptop Mr Wan.
- Ikon Lucide asli (assets/icons), ikon universal tanpa label terlihat,
  tooltip tetap ada. Satu makna satu ikon.
- Spacing satu skala kelipatan 4 (PAD/GAP di src/app/mod.rs).
- Jangan push/publish/install ke laptop tanpa ACC Mr Wan.
- Innertube antarmuka privat: error ditampilkan manusiawi, jangan karang berhasil.
- Status SMTC wajib didorong eksplisit tiap event play/pause (tombol app,
  media key, TryPause eksternal) + update berkala juga saat pause.
  Pemetaan state di src/playback.rs, dites unit.
- Thumbnail/cover bertingkat ukuran tampil (fix burem Mr Wan
  15:36 WIB): baris lagu fetch 160/decode 96 cap 36, kartu
  playlist+Featured fetch 544/decode 384 cap 15, Now Playing
  decode 384. Cache LRU berbatas, ukur RAM tiap naik ukuran.
  Jangan fetch cover antrean restore sebelum dibutuhkan.
- Redraw tick cuma saat playing/loading/event/caret/drag; jangan
  invalidate membabi buta (heap churn).
- Nama publik: Oasis = Open Audio Streaming & Internal Songs
  (kata-kata Mr Wan sendiri, 2026-12-10). Rename total selesai
  batch 5: judul window, Oasis.exe, %APPDATA%\Oasis + migrasi dari
  MusicPlayerBywan (file lama jangan dihapus, settings baru jangan
  ditimpa migrasi).
- Identitas visual Oasis SENDIRI: teal malam/turquoise/pasir/hijau
  palem (token di src/app/mod.rs). DILARANG merah-hitam branding
  Bywan di UI/logo mana pun (koreksi keras Mr Wan 2026-12-10
  14:18 WIB). Logo FINAL pilihan Mr Wan 14:33 WIB: gelombang resonansi
  tidak beraturan tanpa daun, turquoise, titik pasir tengah
  (ring gelombang = O Oasis; opsi huruf O ditolak, versi aurora
  warna-warni ditolak). Aset
  assets/logo-oasis.png + assets/oasis.ico gampang diganti.
  Splash ilustrasi oasis ACC (assets/splash-oasis.jpg), tampil
  1,6 dtk pas buka/klik buat skip, bitmap dilepas sesudahnya.
- Stream: VISIONOS duluan + validasi URL lewat 1 MiB. URL
  ANDROID_VR/IOS 403 sesudah byte 1048576 (lagu kepotong, terbukti
  probe 3 lagu 2026-12-10). Stream putus di tengah BUKAN lagu habis:
  vonis di oasis::playback::track_end, jangan auto-next diam-diam.
- Home = rekomendasi umum tanpa login, jangan pura-pura personal.
  Dimuat lazy sesudah window tampil, thumb tetap cache berbatas.
- Login YouTube OPSIONAL SIMPEL kayak Resona (gas Mr Wan
  2026-12-10 15:07 WIB, menggantikan OAuth Client ID batch 6
  yang dinilai ribet): klik Login YouTube -> jendela login
  Google (WebView2 HANYA selama jendela login, tutup = mati,
  WebView2Loader.dll dibundel di samping exe) -> cookie sesi
  DPAPI auth.bin, logout hapus sesi + profil webview-login.
  TANPA Client ID/Google Cloud Console. Cadangan kalau Google
  nolak tertanam: browser biasa + tempel cookie. Guest tetap
  full, sesi ditolak = Home umum + status jujur.
- Frameless + dark (revisi Mr Wan 15:09 WIB): window tanpa
  frame putih Windows, titlebar custom menyatu UI (logo
  gelombang + Oasis, min/max/close sendiri ikon universal
  tanpa label, drag/resize jalan), palet teal lebih dark,
  ikon logo gelombang wajib tampil sidebar/titlebar/taskbar/exe
  (class icon + WM_SETICON dari resource ID 1). Antrean: APK
  Oasis Android + in-app update dari versi pertama (cek
  versi, popup, unduh, verifikasi hash, installer). Inti
  innertube/lirik/playlist jangan diikat Windows.
- TLS Windows = Schannel (native-tls), jangan nyalakan lagi default
  ureq (rustls+aws-lc) di Windows. Codec symphonia seperlunya saja;
  opus/alac/adpcm/aiff/caf/mkv tidak didukung, jangan dijanjikan.
- Divider gelombang DILARANG (Mr Wan 16:20 WIB "ini apaan dah"):
  motif gelombang cukup logo/seek/hover halus, jangan garis
  coretan divider sapaan/hero/rail/nowbar/kartu. Empty state
  pakai logo gelombang Oasis SAJA transparan tanpa background
  (16:53 WIB, ilustrasi splash ber-bg ditolak) ukuran pas di
  atas judul + teks natural + tombol aksi jelas, grup tengah,
  gap rata (ring+not generik juga ditolak 16:21 WIB). Gap sisi per sisi
  RP-111: padding tombol/pill/kartu/panel kiri=kanan
  atas=bawah satu token, ukur geometri screenshot.
- Palet BIRU TEAL (Mr Wan 16:28 WIB): latar hitam-biru teal
  gelap #01090C/#04141B/#09222C, aksen turquoise, pasir tetap;
  bukan hijau gelap, bukan biru malam penuh. Splash/logo satu
  keluarga. Rounded wajib kelihatan: sudut window DWM round,
  panel radius 16 + garis tepi, kartu 16, player bar 20.
- Lebar layout diatur DRAG PEMBATAS PANEL langsung (Mr Wan
  16:52 WIB, pill/panel slider Atur layout DIBUANG): drag
  garis rail|konten (144-280, drag jauh kiri = ciut) dan
  konten|Now Playing (220-420), hover terang, kursor
  resize, klik dua kali reset 176/272, tersimpan settings.
  Ukuran kartu grid dari lebar konten saja. Rail expand/collapse
  (16:29-16:30): ciut 64px ikon UMUM doang TANPA label
  terlihat sama sekali (tooltip saja, status/antrean teks
  disembunyikan), lebar ikon+label sebaris, toggle chevron,
  keadaan kesimpan.
- Tombol/pill: grup ikon+teks tengah matematis lewat
  pill_btn (pad kiri=kanan, gap ikon-teks 8, tinggi sama);
  jangan gambar tombol ikon+teks manual lagi.
- Kerja laptop SENYAP TOTAL (16:30 WIB, risih cmd): launch
  GUI exe LANGSUNG via schtasks sesi 1 tanpa perantara
  console; helper tes sesi 1 pakai pythonw.exe (GUI
  subsystem) langsung, BUKAN powershell/cmd wrapper
  (16:58 WIB masih muncul powershell). Klik tes via
  PostMessage + screenshot PrintWindow, jangan rebut
  foreground/klik buta, buktikan daftar proses
  conhost/powershell/cmd SessionId 1 sebelum=sesudah.
- Tombol dobel DILARANG (Mr Wan 17:05 WIB, 2 Login dalam
  1 page): Login/Logout SATU di rail bawah saja, titlebar
  tanpa pill akun; CTA empty state jangan mengulang
  kontrol yang sudah ada di page/rail yang sama; dua
  entri rail jangan beraksi identik (+ Playlist = buat
  + fokus nama, Library = buka tab).
- Radius satu skala lebih rounded (Mr Wan 17:51 WIB, lama
  terlalu kecil): RADIUS_SM 12 / RADIUS 20 kartu-baris-tombol /
  RADIUS_LG 28 panel-hero-player-modal. Ikon exe rounded 25%
  bg biru-teal sangat gelap #07232E->#01090C, padding rata,
  ukuran <=48 cincin disederhanakan; regenerasi
  scripts/make-icon.py dari assets/logo-wave.png.
- Hero Pilihan Mata Air = carousel (Mr Wan 17:54 WIB): 5 lagu
  pertama rekomendasi Home asli, auto-slide 5 dtk jeda hover,
  dot klik + swipe drag, Play/Shuffle ikut item aktif, cover
  kanan fade gradasi semi-transparan gelap menyatu panel;
  gradasi sama ke kartu grid/playlist/baris lagu (17:55).
- Settings dari gear rail ikon universal TANPA label (17:55):
  tampilan rounded (faktor 0,7/1,0/1,3), layout reset, audio
  volume/shuffle/repeat, lirik auto-scroll, akun login/logout,
  close-to-tray, About versi+ekspansi+kredit. Semua persisten
  settings.json (radius_factor/close_to_tray/hero_auto/
  lyrics_auto), kontrol wajib beneran jalan.
- Lirik TENGAH dua arah (Mr Wan 17:58-18:00 WIB): teks rata
  tengah horizontal DAN baris aktif middle vertikal tepat
  tengah tinggi area lirik, ruang atas-bawah seimbang;
  scroll negatif diizinkan (ruang kosong atas secukupnya)
  supaya baris pertama/terakhir juga bisa tengah. Search di
  dalam lirik: kotak cari + hitungan hasil + prev/next +
  Enter/Shift+Enter/panah, Ctrl+F buka+fokus, highlight
  semua hasil turquoise, hasil dituju tepi pekat, lompat =
  baris ke tengah; auto-scroll aktif jeda selama nyari.
  Klik baris sinkron = seek ke waktu baris itu.
- Gradasi DIAGONAL multi-arah (Mr Wan 17:59 WIB, jangan
  atas-bawah doang): brush D2D asli grad_diag (linear
  diagonal multi-stop) + glow_corner (radial sudut).
  Hero cover fade kiri-bawah->kanan-atas + glow turquoise
  kanan-atas + gelap diagonal kiri-bawah; kartu playlist
  gelap kiri-bawah->terang kanan-atas + glow pasir;
  baris lagu/grid/Settings grad_card diagonal + glow.
  Strip grad_h/grad_v lama dibuang.
- Grup kanan player bar satu grup terukur (18:01-18:02):
  tepi kanan PAD (= cover kiri), box ikon 36, gap 8 satu
  token, slider volume 96, semua tengah vertikal cy sama
  kontrol tengah. Ikon lirik quotes DIPERTAHANKAN (ACC
  18:02) ukuran optik 20 SAMA kayak ikon bar lain (fix
  batch 5 ITEM 9, Mr Wan 14:09 WIB: dulu 24, kelihatan
  lebih besar dari shuffle/list-music/speaker; klaim lama
  "optik 23, glyph 80x59" SALAH — mask Lucide quote
  terukur 81x81, sama penuh kayak ikon lain, jadi 24
  cuma bikin 20% lebih besar).
- Play/seek anti-ngebug (Mr Wan 18:06 WIB): drag timeline =
  preview posisi saja, seek beneran SEKALI pas mouse dilepas
  (seek_commit); engine meng-coalesce Seek/Volume basi. Semua
  seek lewat seek_to + clamp_seek (ekor 0,75 dtk, jangan seek
  persis ujung). Replay/ganti lagu: play_gen naik, StreamReady
  generasi lama dibuang walau lagu sama, lagu lama distop
  langsung, seek/pause pas loading jadi pending. Engine:
  Player BARU tiap lagu (stop+append lama bisa macet di
  sleep_until_end), last_pos ikut target seek, error seek
  dicatat bukan ditelan. Range reader: stats eof/error reset
  pas seek balik + fetch pulih, respons wajib 206
  Content-Range start persis.
- Posisi window PERSISTEN (Mr Wan 19:24 WIB, muncul kiri atas
  sesudah reboot): rect normal + maximized kesimpan settings
  (window) saat move/resize (debounce tick 600ms + EXITSIZEMOVE
  + close + QUERYENDSESSION), dipulihkan saat buka divalidasi
  work area monitor yang ada (resolve_window_placement di
  settings.rs, dites unit): masih kelihatan = jepit masuk work
  area, monitor hilang = center monitor cursor/utama, belum ada
  data = center ukuran default. Minimized jangan dicatat.
  Tray buka lagi jangan un-maximize. WM_DPICHANGED terapkan
  rect saran sistem.
- Grup bawah rail (19:25 WIB): Pengaturan baris nav penuh
  ikon+label pola nav atas (44/pad 8/ikon +28/label +46/pitch
  50) langsung di atas Login satu grup menempel bawah panel;
  gear melayang sendirian dilarang. Ciut ikon saja tanpa label.
  Window pendek: status antrean teks dilepas, grup utuh.
- Hero carousel smooth (19:29 WIB): slide 450ms easeInOutCubic
  + crossfade alpha (teks lama/baru tidak overlap full), timer
  tick 16ms selama animasi lalu balik 250ms. Label
  PILIHAN MATA AIR DIHAPUS. Cover hero KOTAK UTUH setinggi
  penuh hero di sisi kanan, full atas-bawah bukan melebar
  (koreksi 19:55 WIB: full-bleed selebar hero ke-crop, salah),
  sisi kiri cover fade gradasi diagonal ke panel. DILARANG
  stretch bitmap kotak ke rect gepeng; semua cover
  (baris/grid/kartu/Now Playing/nowbar) lewat cover_fill.
- Radius skala TURUN satu tingkat (Mr Wan 20:02 WIB, rounded
  kelebihan): RADIUS_SM 8 / RADIUS 14 / RADIUS_LG 18, faktor
  Settings tetap pengali. Search bar TENGAH window lebar
  640 kontras turquoise (20:01), Ctrl+K tetap, disembunyikan
  di Jelajah (kotak cari page sendiri, anti-dobel). Grup
  kanan player bar gap VISUAL satu token 16 (quotes|16|
  speaker|16|slider 96|16|tepi), pusat vertikal bar; grup
  kiri wadah halus padding rata (20:03-20:04). Highlight
  lirik pill memeluk teks padding 16 kiri=kanan tengah
  panel + opsi Settings Stabilo/Huruf kontras/Mati persisten
  (20:11). Penanda aktif SATU saja: pill bg + ikon/teks
  turquoise, titik pasir dobel DILARANG (20:12, RP-114).
- Cover WAJIB clip rounded mengikuti wadah (Mr Wan 20:19
  WIB, cover kotak tajam nempel kartu rounded): semua cover
  lewat cover_rounded, inner = outer - padding (baris lagu
  14-8=6, grid Home inset 6 inner 8, kartu playlist 14-8=6,
  Now Playing RADIUS, player bar RADIUS_SM; hero flush
  di-clip radius hero). Placeholder + gradasi cover radius
  sama persis dengan clip-nya.
- Fitur adaptasi Resona gaya Oasis (Mr Wan 20:28 WIB, layout
  JANGAN plek ketiplek): fullscreen Now Playing overlay
  sewindow cover vinyl lingkaran + cincin resonansi + lirik
  gede center-middle + seek/kontrol/volume, Esc keluar;
  player bar ikon like (playlist lokal "Lagu Disukai"
  persisten) / tambah playlist / queue panel / sleep timer
  (pause beneran pas habis) / mini player 460x168 (rect
  normal dipulihkan, rect mini tidak masuk settings) /
  fullscreen / lirik / volume; Now Playing Next + Open
  queue + Credits HANYA data asli track (audience/plays/
  tanggal tidak ada, jangan karang); Library filter
  Semua/Playlist/Album/Artis dari kolam lagu asli (playlist
  lokal + file lokal + disukai akun), kartu Liked hitungan
  asli, Downloads 0 jujur (download offline BELUM ada,
  tombol palsu dilarang), artis lingkaran inisial.
  Search tengah sudah jalan. Tinggi baris lirik variabel
  (wrap 2-3 baris tinggi dobel, pill tidak motong teks).
- Batch 18-22 (Mr Wan 21:04-21:33 WIB): fullscreen vinyl
  rotasi KONTINU 360 derajat 60 deg/dtk pas playing, titik
  pasir orbit; pause berhenti PERSIS di sudut itu (bukan
  spin-down/balik 0); riak gelombang resonansi TIDAK
  beraturan organik ala logo (sinus bertumpuk), bukan
  lingkaran sempurna, mengembang memudar berurutan; timer
  33ms hanya fullscreen+playing, reduced motion Windows
  diam. D2D1MakeRotateMatrix angle DERAJAT bukan radian.
  Ikon satu Phosphor fill, ukuran optik normalisasi bbox,
  satu makna satu ikon (queue=list-bullets,
  Library=library, mini=squares-four,
  fullscreen=arrow-square-out, hand-drawn dilarang).
  Player bar kiri TANPA bg wadah bersarang, cover pad 16;
  grup volume ikon+slider satu unit gap visual 8, pitch ke
  lirik 32 sama ikon lain (ukur visual bukan kotak).
  Sudut window rounded region RADIUS_LG x faktor (DWM saja
  bocor kotak di WS_POPUP), maximized kotak penuh.
- Batch 24-28 (21:45-22:39 WIB): teks "Mata air lagumu
  hari ini" DIHAPUS, hero naik. Auto-slide TIDAK dijeda
  hover (akar slide tidak kelihatan: mouse parkir di hero
  menahan selamanya + Home ke-scroll hero di luar viewport);
  jeda hanya drag. Fade hero patokan gambar Someone To
  Stay: gradasi lebar dominan horizontal, alpha panel ~0,97
  di tepi kiri cover semua tinggi, larut tanpa garis.
  Cover Now Playing FLUID ikut lebar panel (cap 248 dibuang),
  batas anggaran tinggi, tengah kalau kena batas. Player
  bar kanan INTI saja (hati/lirik/titik-tiga/volume pitch
  44), sekunder ke menu titik-tiga berlabel. Hati outline
  belum disukai, fill pasir penuh disukai, toggle Lagu
  Disukai persisten.
- Dropdown/popout/panel melayang AUTO-HIDE (Mr Wan 23:03 WIB):
  menu titik-tiga, sleep, queue, tambah playlist, panel login
  wajib nutup klik luar + Esc, jangan stay. Pola: backdrop
  sewindow hit nutup + panel Noop swallow (klik dalam jangan
  ikut nutup) lewat draw::floating; Esc nutup semua floating
  sekali (fullscreen hanya kalau tidak ada floating); klik
  kanan luar + WM_ACTIVATEAPP inactive juga nutup. Satu
  floating saja dalam satu waktu. Settings tidak punya
  dropdown (segmented/toggle inline), tooltip bukan panel.
  Build WAJIB gnullvm llvm-mingw + crt-static (batch 29:
  build gnu toolchain-mingw crash c0000005 di laptop).
- Batch 30 (Mr Wan 2026-12-11 00:12 WIB): SINGLE-INSTANCE
  mutex Local\OasisSingleInstance; launch kedua kirim pesan
  terdaftar OasisShowExisting ke window lama (fokus/restore
  tray/minimize) lalu keluar, tidak proses/window baru.
  Settings Audio ada picker Output suara: default sistem +
  device WASAPI nyata (cpal output_devices, id persisten
  settings audio_output), panel floating auto-hide. Player
  lagu nempel mixer sendiri persisten (SharedSource), ganti
  output cuma ganti sink device di ujung, lagu tidak
  restart; device pilihan hilang = fallback default +
  status jujur, pilihan tidak dihapus diam-diam.
- APK v2 (2026-12-11, referensi video Resona tablet): adaptasi fitur
  layout Oasis sendiri, jangan plek ketiplek/aset Resona. Speed dial,
  chips mood, Browse kategori, Library filter + podcast, fullscreen
  vinyl muter + lirik kanan, queue drag, sleep akhir lagu, radio 50,
  download offline, pin, cast route sistem saja (Chromecast belum),
  Settings lengkap; AI translator + mono belum bisa ditandai jujur.
  versionCode naik tiap rilis agar in-app update jalan.
- APK v3 redesign total (Mr Wan 2026-12-11 00:40-00:41 WIB,
  screenshot v2 "jelek bgt", UI/UX ikutin struktur/interaksi
  referensi video Resona, identitas Oasis): rail kiri ikon+label
  ringkas, search pill tengah tanpa tombol Cari, login avatar
  kecil satu entri, hero carousel cover kotak full atas-bawah
  kanan fade kiri tanpa garis + Play/Acak pill proporsional,
  kartu rounded cover utuh fade, ikon Phosphor asli tanpa emoji,
  player bar floating kontrol tengah grup rapat kanan
  heart/lirik/menu/volume. DILARANG nav tombol teks raksasa,
  tombol pasir selebar panel, panel datar semua sama.
- APK v4 (2026-12-11 00:46-00:48 WIB, force close + belum bisa
  setel musik + slide nyingkap): akar crash startForegroundService
  tanpa startForeground() dalam ~5 dtk (baru pas lagu jalan) =
  Android bunuh proses; sekarang goForeground() langsung di
  onCreate/onStartCommand tipe mediaPlayback, izin notifikasi
  diminta, crash handler nulis crash.log + dialog pas buka lagi.
  Playback: kandidat format/client berurutan (VISIONOS 140 m4a
  fragmented DASH kadang ditolak MediaPlayer -> opus 251 -> 139
  -> client lain), gagal semua = unduh cache + putar lokal, error
  jujur di status/bar/toast, resume/pause/seek anti-IllegalState.
  Slide NYINGKAP ala referensi Resona: baris horizontal item fokus
  membesar 1,06 item samping mengecil 0,86+alpha+turun, cover
  parallax dalam clip, ikut drag per piksel; hero drag-follow
  scale/alpha/parallax cover-teks beda laju, lepas/auto/dot =
  transisi keluar-masuk membesar, bukan geser datar/lompat.
- APK v5 ikon modern (Mr Wan 2026-12-11 00:50 WIB): SATU set Lucide
  stroke rounded (vector drawable native, stroke 2/24 round cap/join,
  transport play/pause/skip + heart disukai filled solid), ganti
  Phosphor fill PNG lama total. Ukuran optik token 16/18/22/26, box
  sentuh 44 pitch 44, aktif turquoise/disukai pasir fill/nonaktif
  redup/primer TEXT, universal tanpa label (tooltip+content desc),
  tidak universal berlabel (antrean/sleep/radio fullscreen).
  Satu makna satu ikon: cast != volume, radio != compass Browse,
  login = circle-user, lirik = mic-vocal, drag = grip-vertical.
  Menu lagu/queue/sleep/cast + baris Settings + chip mood/library
  berikon; notifikasi pakai ikon sendiri bukan android.R lama.
  Logo/app icon tetap gelombang Oasis. Generator
  android/tools/make-icons.py, matrix android/docs/icon-matrix-v5.png.
- APK v6-v7 (Mr Wan 2026-12-11 01:20 WIB, video slide + notif +
  screenshot sempit): slide NYINGKAP beneran dari frame video —
  lebar layout kartu berubah mengikuti jari (masuk melebar dari
  celah, keluar menyempit, tengah penuh, tinggi/gap tetap), cover
  lebar tetap terpotong wadah jadi terungkap bukan gepeng/scale;
  hero lapisan sekarang menyempit jadi celah, berikutnya
  terungkap melebar sisi lawan + parallax. Notifikasi kartu
  custom RemoteViews collapsed+expanded: warna dari cover,
  artis besar kanan fade, judul/artis + repeat/prev/play/next/
  heart kiri (repeat+like beneran jalan), MediaSession tetap;
  ROM bisa menimpa tampilan media, jujur. Breakpoint sempit
  <700dp: rail dibuang -> bottom nav ikon+label, topbar
  logo+search+cast, hero tumpuk cover atas teks bawah judul
  2 baris Play pill horizontal, kartu 168dp, player bar mini
  (tanpa prev/lirik/volume), ganti breakpoint = recreate.
- APK v8 (Mr Wan 2026-12-11 01:24 WIB, referensi UI Musa): sidebar
  lebar 236dp logo+Oasis, Home/Explore/Library/Profile ikon Lucide+
  label sebaris, Playlists list cover kecil+nama+jumlah lagu+plus
  (klik buka, tahan hapus selain Lagu Disukai), Settings+Login bawah.
  Halaman artis (menu View artist / Library artis / nama artis hero+
  Now Playing): hero cover raksasa nama tipografi besar bawah + chip
  audiens bulanan + Putar/Acak, panel kanan search+profil+About
  (More/Less)+Top Songs Shuffle/Radio+baris kompak, Albums strip
  bawah + seksi lain. Data NYATA innertube artistPage
  (musicImmersiveHeaderRenderer/description shelf/shelf/carousel):
  subscriber/audiens/views/About hanya kalau server kirim, jangan
  karang plays/followers. Player bar tipis transparan satu baris:
  cover+judul kiri, prev/play/next+waktu+seek tengah,
  volume/shuffle/repeat/queue/lirik/menu kanan; sempit seek tipis
  atas + mini. Profile: akun/statistik asli/riwayat. Topbar search
  kanan 420dp. Preview docs/preview-v8-mock.png = mock, bukan tablet.
- APK v9 (Mr Wan 2026-12-11 01:32 WIB): cover lagu/album/playlist
  KOTAK 1:1 utuh rasio asli FIT_CENTER, DILARANG 4:3/landscape
  (kartu 208x141 v7/v8 ditolak "gajelas"), clip rounded, fade bawah
  + judul/artis di atas fade, slide nyingkap tetap (wadah
  menyempit/melebar, gambar lebar tetap terungkap). Hero sempit cover
  kotak 196dp tengah, hero lebar kotak setinggi hero; hero artis
  imersif + avatar lingkaran boleh crop. Sidebar APK 3 keadaan
  kesimpan sidebar_mode: lebar 236 / ikon doang 76 tanpa label /
  sembunyi total; toggle chevron, pegangan tepi kiri klik/hover/
  swipe kanan munculin lagi, konten melebar responsif.
- APK v10 (Mr Wan 2026-12-11 01:40 WIB): ikon play di card DIBUANG
  (klik card = play). Error -31/-38: NuPlayer/MediaPlayer MatePad
  menolak fragmented DASH YouTube (ftypdash+moof, probe URL sehat
  Range 206 lewat 1 MiB VISIONOS/IOS) + INVALID_OPERATION sesudah
  error state. Stream sekarang decoder sendiri PcmEngine
  (MediaExtractor+MediaCodec+AudioTrack, bypass NuPlayer):
  URL langsung -> gagal unduh cache -> decoder lokal -> kandidat
  format/client berikutnya; error akhir nyebut tahap+itag.
  File lokal tetap MediaPlayer + flag mpError anti -38.
  Notifikasi: bitmap bg rasio layout asli (stretch beda rasio =
  sudut ellipse, ditolak), radius seragam 54px, cover kotak
  rounded radius sama, timeline progress + posisi/durasi update
  1 dtk selama playing.
- APK v11 (Mr Wan 2026-12-11 01:47 WIB, audit menyeluruh sekali
  jalan): notifikasi radius SATU token 24dp di root layout
  (notif_card + clipToOutline), bitmap bg/fade/cover TANPA rounded
  sendiri (bitmap rounded di-stretch fitXY = sudut kiri ellipse/
  tidak pas, ditolak); bg solid warna cover biar fade tidak seam,
  fade selebar cover, cover kotak fit-center tepi kiri lurus,
  padding 16 gap 8, kontrol box/pitch 44 glyph 24 (play 28),
  timeline drawable rounded 4dp + waktu kiri-kanan expanded,
  collapsed inset 16/16 bawah 8. Fullscreen: lirik aktif tepat
  center+middle termasuk baris pertama/terakhir via spacer
  header/footer setengah tinggi list + baris tetap 56dp +
  smoothScroll offset (h-56)/2; panel kosong ada teks tengah;
  seek waktu posisi kiri durasi kanan; kontrol box 48 pitch rata
  play 64; vinyl ukuran dari sisa tinggi nyata; padding 24 rata.
  Vinyl pacing dari audio nyata PcmEngine: energi RMS + BPM
  estimasi onset PCM (median inter-onset, fold 60-180, bpm=0 =
  belum cukup onset jangan karang); rotasi 0,5xBPM derajat/detik
  clamp 24-96, tanpa BPM dari energi, speed dihaluskan, pause
  melambat berhenti di sudut; riak ikut pacing. File lokal
  MediaPlayer tidak ada akses PCM = pacing default energi 0.
  Logo gelombang direnggangin: cincin selang-seling 13->7 +
  titik pasir tetap, regenerasi ico/tray/logo-oasis/launcher
  mipmap/logo_wave sidebar+notif dari scripts/make-icon.py.
- APK v12 (Mr Wan 2026-12-11 01:55 WIB, v11 keep stopping +
  popout abu-abu raksasa): akar crash layout notifikasi expanded
  v11 memakai <Space> yang DILARANG RemoteViews (kelas di luar
  whitelist Frame/Linear/Relative/Grid/Text/Image/Button/
  ProgressBar/Chronometer) -> inflate notifikasi gagal di
  SystemUI, foreground notification tidak sah, proses dibunuh
  berulang. Layout notifikasi HANYA kelas whitelist, spacer =
  LinearLayout weight. Semua popout/dialog/menu APK lewat SATU
  OasisDialog: panel blue-teal rounded 24 stroke turquoise,
  lebar pas isi maks 420dp, header menu lagu cover kotak 56 +
  judul/artis, row pitch 48 padding 16 gap ikon 14 hover/pressed
  turquoise, tombol pill pasir/outline, klik luar + Back/Esc
  nutup. DILARANG AlertDialog tema abu-abu bawaan Android di
  mana pun (termasuk Updater). Antrean popout melayang backdrop
  redup klik luar nutup, panel rounded 24 inset 24.
- APK v13 (Mr Wan 2026-12-11 02:04 WIB): fade WAJIB smoothstep
  multi-stop (SmoothFade) di atas warna solid yang persis sama —
  GradientDrawable linear di atas gradasi diagonal = garis seam
  vertikal di tepi fade (hero/card/artis/notif diaudit semua).
  Notifikasi rounded dari nine-patch bg (sudut tetap px, tengah
  stretch) + cover rounded kanan di bitmap ukuran persis; root
  RemoteViews TANPA clipToOutline/background shape (diabaikan host
  HarmonyOS = rigid semua sisi, v12). Play responsif: VISIONOS
  tanpa validasi Range/search pemanasan serial, cache kandidat
  30 mnt + prefetch lagu berikutnya, audio lama stop seketika pas
  klik, spinner loading di tombol play, lirik/cover paralel,
  bitmap notifikasi di-cache (ticker tidak blok main thread),
  onPrepared PCM pas bunyi pertama.
- APK v14 (Mr Wan 2026-12-11 02:06 WIB, Home sepi cuma 2 baris,
  ikuti Resona): FEmusic_home tamu memang cuma Mix + Playlist
  trending (probe), Home kaya dari Explore + Charts server asli
  (album terbaru, Trending, episode, tangga lagu, genre, album/
  artis teratas) via Innertube.homeRich, seksi kosong/palsu
  dilarang, gagal halaman dilewati jujur. Urutan: sapaan, mood
  chips, hero featured, speed dial (pin/riwayat/disukai asli),
  quick picks grid rapat 3 kolom landscape/1 sempit, lalu seksi
  horizontal kartu kotak 164/140 peel slide, artis avatar
  lingkaran klik halaman artis. Item responsive tanpa videoId
  (album/artis teratas) jadi kartu browseEndpoint MPRE/UC.
- APK v15 (Mr Wan 2026-12-11 02:10 WIB): timeline seek bisa diatur
  Settings (timeline_style persisten, default Gelombang): Garis /
  Gelombang waveform simetris / Garis-garis bars bawah, berlaku
  player bar + fullscreen + notifikasi (bitmap, display saja).
  Waveform dari puncak PCM NYATA 160 bucket (PcmEngine.peaks,
  analyzePcm): streaming terisi progresif pas ter-decode, file
  lokal/cache scan penuh scanPeaks diam-diam, di-cache per lagu
  cacheDir wave-*.txt. Bucket belum ter-decode = datar redup,
  DILARANG pola waveform karangan. Drag SeekView = preview posisi
  + waktu langsung, seek sekali pas lepas.
- APK v16 (Mr Wan 2026-12-11 02:13 WIB, referensi pita wave
  berlapis): gaya timeline keempat Gelombang mengalir (default
  baru, timeline_style persisten Garis/Gelombang/Garis-garis/
  Gelombang mengalir): 4 pita transparan biru/violet tipis/teal/
  turquoise simetris, amplitudo envelope puncak PCM nyata
  dihaluskan + dinormalisasi, fase mengalir ikut pacing BPM/
  energi, terlewat terang sisa redup, drag preview seek sekali
  pas lepas. Player bar + fullscreen SeekView animasi 66ms pas
  playing, notifikasi bitmap fase dari posisi (ticker 1 dtk).
- APK v17 (Mr Wan 2026-12-11 02:25 WIB, hero Teh Hijau): panel hero
  WAJIB menyesuaikan warna cover kayak notifikasi — satu sistem
  CoverColor (rata-rata sampel, sat/value dijepit) buat hero Home,
  halaman artis, notifikasi. Panel gradasi gelap sisi teks -> warna
  cover sisi cover; fade selebar cover PERSIS alpha 1 di tepi cover
  larut smoothstep ke warna gradasi panel di posisi global yang
  sama (SmoothFade.setGrad) = tanpa seam. DILARANG panel PANEL tetap
  + fade lebih lebar dari cover (alpha ~0,5 di tepi = garis seam).
  Warna per URL di-cache, bitmap baru datang = animasi warna 450ms,
  transisi antar slide lewat lapisan nyingkap berwarna masing-masing.
- APK v18 (Mr Wan 2026-12-11 02:36 WIB, titik carousel anomali):
  indikator titik hero geometri stadium presisi — tinggi SEMUA 8dp,
  nonaktif 8x8, aktif 24x8 radius 4, gap 8 satu token tanpa margin
  ujung, wadah sentuh 24dp titik tengah vertikal garis tengah sejajar.
  DILARANG oval ellipse 18x7. Pindah slide lebar+warna titik
  beranimasi 320ms dari indeks lama (heroDotFrom), tinggi/radius tetap.
- APK v19 (Mr Wan 2026-12-11 03:22 WIB, crash ClassCastException
  HeaderViewListAdapter cannot cast ArrayAdapter di updateActiveLyric):
  ListView dengan addHeaderView/addFooterView membungkus adapter jadi
  HeaderViewListAdapter, getAdapter() BUKAN adapter asli. Adapter lirik
  disimpan di field lyricAdapter (BaseAdapter) dan notify lewat situ;
  DILARANG cast getAdapter() ke ArrayAdapter/BaseAdapter di mana pun.
- APK v20 (Mr Wan 2026-12-11 03:27 WIB, playback Negoro Angin error
  berurutan 251/139/250 + popout Timeline tanpa preview): akar
  playback DUA lapis — (1) AAC YouTube fragmented DASH ditolak
  MediaExtractor MatePad, (2) unduhan cache fallback GET polos tanpa
  Range ditolak googlevideo 403 (probe VM 2026-12-11: GET polos 403,
  Range 206), jadi fallback tidak pernah sampai decoder lokal.
  Fix: demuxer fMP4 sendiri di PcmEngine (parse moov mp4a/esds ASC +
  sidx, segmen moof/trun diunduh Range progresif producer-consumer,
  sample AAC ke MediaCodec, seek lompat segmen; file lokal fMP4 jalur
  sama, extractor bawaan tinggal webm/opus + lokal non-fragmented).
  Terbukti di VM atas file asli Negoro Angin itag 140: 13.460 sample,
  pts monoton, durasi 312,502 dtk persis ffprobe. Kandidat AAC dulu
  140/139 baru opus 251/250/249, filter kualitas semua format +
  cadangan lewat-cap. Unduhan cache/offline Range per chunk + retry +
  verifikasi utuh. Error teknis (itag/kode) DILARANG tampil ke user:
  status manusiawi "lagi coba cara lain…/belum bisa diputar…",
  detail ke playback.log. Popout pilihan Settings wajib preview +
  tanda aktif: Timeline seek preview mini animasi 4 gaya (SeekView
  preview, sapuan posisi), Theme swatch warna, kualitas deskripsi +
  centang, sleep timer centang pilihan aktif, tambah playlist ikon.
- APK v21 (Mr Wan 2026-12-11 03:35 WIB, hero Amnesia cover 16:9
  band atas/bawah + dangdut muncul): cover hero WAJIB full
  atas-bawah panel — CENTER_CROP kotak persegi setinggi hero
  (lebar) / kotak sempit, crop tengah tanpa distorsi; FIT_CENTER
  di kotak persegi = band panel, dilarang buat hero. Audit sama:
  hero artis sudah CENTER_CROP, cover notifikasi squareCover
  crop tengah (max scale, bukan fit). Kartu grid tetap FIT_CENTER
  utuh (aturan v9, bukan hero). Rekomendasi Home = server
  YouTube Music (personal kalau login cookie, umum/tamu kalau
  tidak; homeRich FEmusic_home+Explore+Charts) — Oasis tidak
  bisa mengubah server, jadi kontrol lokal persisten: tombol
  eye-off "Tidak tertarik" di hero + menu lagu (sembunyikan lagu
  ini / jangan tampilkan artis ini di Home), filter hanya
  permukaan Home (hero/quick picks/speed dial/seksi Home/kartu
  artis Home), search/Library/halaman artis tetap tampil,
  batalkan di Settings > Rekomendasi > Lagu & artis
  disembunyikan (daftar + tampilkan semua lagi). Jangan karang
  filter genre server yang tidak ada datanya.
- APK v22 (Mr Wan 2026-12-11 03:37 WIB, lagu tiba-tiba stop +
  play ngulang dari awal): akar dua lapis — (1) satu segmen
  stream gagal (jaringan/403 URL basi/respons kepotong) sesudah
  3x retry 300ms membunuh producer fMP4 = EOS prematur/stop,
  fetchRange tidak memvalidasi panjang; (2) semua jalur pulih
  (cache fallback, kandidat berikutnya, resume sesudah
  pcmFailed/mpError) mulai dari 0, posisi tidak pernah disimpan.
  Fix: fetchRange resume parsial byte yang sudah dapat +
  validasi panjang persis + retry backoff 0,5/1/2/4/8/8 dtk,
  seek membatalkan fetch segmen lama; antrean sample 240->480
  (~11 dtk) + buffer AudioTrack 128KB anti-underrun. Service
  menyimpan lastPosMs (ticker checkpoint 10 dtk + pause/seek/
  error/completion ke playback.log, rotasi 256KB); error/EOS
  prematur (posisi < durasi-4 dtk)/stall posisi beku 20 dtk
  (3 dtk tampil buffering) = auto-recover maks 3x backoff
  1/2/4 dtk: kandidat stream SEGAR (URL basi penyebab 403
  tengah lagu) mulai PERSIS di lastPosMs via PcmEngine.start
  startMs (producer lompat segmen, bukan putar dari 0 lalu
  seek). Resume sesudah gagal/thread decoder mati =
  playCurrentAt(lastPosMs), DILARANG playCurrent() dari awal
  di jalur pulih; playCurrent() hanya lagu baru. Audio focus
  LOSS_TRANSIENT pause + GAIN resume posisi sama. Ganti
  kandidat/cache fallback juga mempertahankan posisi.
- APK v23 (Mr Wan 2026-12-11 03:40 WIB, stop setelah 1 menit pas
  + hero Pundhutna wajah kanan mepet tepi): akar deterministik
  RANTAI — visitorData hanya ditangkap dari search, main dari Home
  visitor=null -> VISIONOS/IOS LOGIN_REQUIRED -> jatuh ANDROID_VR
  yang URL-nya mentok 1 MiB; validasi lama probe 1 byte di
  1048576 LOLOS 206 (menipu). Segmen sidx itag 140 ~10 dtk:
  segmen 6 mulai 59,87 dtk offset 970940 melintasi 1 MiB -> 403
  -> antrean habis -> stop ~60 dtk persis (probe VM Negoro Angin:
  VISIONOS+visitor segmen 6 206, ANDROID_VR 403, tanpa visitor
  VISIONOS LOGIN_REQUIRED). Fix: captureVisitor dari SEMUA respons
  (search/home/browse/player) + pemanasan visitor sekali sebelum
  player kalau null; validasi lewat 1 MiB range segmen 64 KiB
  mulai 1048576 buat SEMUA client termasuk VISIONOS, URL mentok
  cuma cadangan; recover WAJIB streamCandidates(force=true)
  bypass cache 30 mnt (URL mentok yang sama stop di titik sama);
  fetchRange HTTP 403 gagal cepat tanpa retry 6x. Hero: kotak
  cover lebar melebar ikut rasio asli maks 1,6x tinggi (full
  height, tanpa band) + FocalImageView biasX 0,72 (crop geser
  kanan, subjek kanan utuh); hero artis bias 0,5; sempit kotak
  196 focal kanan juga.
- APK v24 (Mr Wan 2026-12-11 03:47 WIB, avatar artis teratas
  ellipse lonjong "ini bukan lingkaran"): akar applyReveal peel
  mengubah lebar cover artis jadi selebar sel (164) sementara
  tinggi tetap diameter (136), rounded-rect radius 68 = ellipse.
  Avatar WAJIB CircleBox: wadah persegi 1:1, clip+bg lingkaran
  diameter min(w,h) tepat tengah (peel menyempit = diameter
  mengecil, tidak pernah gepeng), gambar FocalImageView
  biasX 0,5 biasY 0,38 center-crop jaga wajah, DILARANG
  coverBox radius setengah buat avatar. Audit lingkaran lain:
  login 34, play 46/64, inisial Library 72 (label rata tengah
  lebar tetap), swatch Theme 26, Profile 84, avatar halaman
  artis 58 CircleBox, vinyl drawCircle r=min(cx,cy) — semua
  persegi 1:1.
- APK v25 (Mr Wan 2026-12-11 03:52 WIB, video slide chips mood
  numpuk + hero teks overlap): akar chips Home/Library dan
  lingkaran artis Library ikut revealRow peel kartu — lebar layout
  disquash 26% bikin ikon+teks pill wrap/numpuk ("Gaming" patah).
  Peel HANYA buat kartu cover kotak (squareCard/albumCard, tag
  cover+teks). Chips/filter/avatar-inisial WAJIB plainRow scroll
  normal: lebar konten + gap tetap, terpotong tepi apa adanya.
  Label pill singleLine. Hero setHeroReveal: kurva alpha teks lama
  dan baru TIDAK boleh tumpang tindih — teks lama padam total di
  reveal 32% lebar, teks baru baru masuk mulai 42% sampai 75%;
  satu teks aktif selama transisi.
- APK v26 (Mr Wan 2026-12-11 03:58 WIB, video playlist orang
  "Sleep": halaman detail cuma satu baris slide kartu, bawahnya
  kosong): halaman detail playlist/album/podcast/kategori +
  playlist lokal DILARANG renderSections horizontal satu baris.
  Wajib header cover kotak/judul/subtitle-pemilik/jumlah lagu+
  total durasi/deskripsi server (Innertube.browseDetail parse
  header renderer) + Putar/Acak, toggle List/Card persisten
  (detail_view), List = baris biasa bernomor cover judul artis
  durasi menu, Card = grid multi-baris responsif kolom ikut
  lebar konten (detailCols, gap 12), kartu kotak 1:1. Seksi
  terkait di bawah juga vertikal list/grid, bukan slide.
  Audit sama: album (MPRE) + podcast (MPSP) jalur detail yang
  sama, halaman artis Albums grid + seksi lain vertikal,
  playlist lokal sidebar/Lagu Disukai/Downloaded header+toggle
  yang sama. Kategori (FE) header + seksi vertikal list/grid.
- APK v27 (Mr Wan 2026-12-11 05:50 WIB, ikon drag 6 titik tidak
  berfungsi): akar handler queue rebuildQueue() di tengah
  ACTION_MOVE menghancurkan view gagang penerima sentuhan ->
  gesture dibatalkan + ScrollView intercept. Drag reorder SATU
  mekanisme attachDragHandle buat antrean + list playlist lokal
  (termasuk Lagu Disukai/Downloaded): tahan/seret gagang aktif,
  parent dilarang intercept, baris ikut jari translationY, baris
  lain bergeser membuka celah slot tujuan (indikator), auto-scroll
  tepi ScrollView, data+view dipindah SEKALI pas lepas, DILARANG
  rebuild daftar di tengah drag dan DILARANG bringToFront di
  LinearLayout (mengurut ulang anak). Urutan antrean persisten
  Store.saveQueue + dipulihkan pause pas service lahir; urutan
  playlist lokal disimpan ke map playlists/downloads. List server/
  search/artist tanpa gagang (tidak bisa diurut ulang persisten,
  jangan kasih handle palsu).
- APK v28 (Mr Wan 2026-12-11 06:48 WIB, terjemahan lirik belum bisa
  aktif + search kalau lirik tidak tersedia): terjemahan BENERAN
  Translate.java layanan gratis tanpa key — utama endpoint publik
  Google Translate client=gtx (probe VM 2026-12-11 multiline utuh +
  deteksi bahasa sumber), cadangan MyMemory per baris (probe kena
  429 kuota, hanya fallback). Antarmuka tidak resmi, gagal = toast
  jujur, DILARANG fake. Chunk 30 baris/1400 char, jumlah baris hasil
  wajib sama (beda = ulang per baris) biar sinkron waktu tidak geser.
  Toggle pill bahasa di header lirik Now Playing (Mati/Indonesia/
  English/Melayu/Arab/Jepang/Korea/Spanyol/Prancis/Jerman) +
  Settings Lirik (toggle lyric_translate + select bahasa + hapus
  cache); baris terjemahan turquoise di bawah asli, tinggi baris
  56->80 ikut lyricRowH (spacer/center menyesuaikan), cache per
  lagu+bahasa+hash isi maks 24 di Store. Lirik kosong: panel kosong
  ada tombol Cari lirik manual + ikon search header selalu ada;
  dialog judul/artis prefill, kandidat LRCLIB (judul/artis/album/
  durasi/Sinkron-Polos/preview), ketuk = mapping id kesimpan per lagu
  (Store.lyricMapping, fetch berikutnya /api/get/{id}), bisa dihapus
  balik otomatis. Romanization audit: NFD diakritik saja tidak
  mengubah aksara non-Latin, sekarang ICU Any-Latin; Latin-ASCII
  API 29+ fallback NFD, ikon type terpisah dari languages.
- APK v29 (Mr Wan 2026-12-11 06:51 WIB, wave lingkaran vinyl
  "bukan memudar malah cuma getar doang"): akar ring lama 3 ring
  PERMANEN di radius tetap (r+10/24/38dp) yang cuma geser 10dp
  siklus lalu snap balik + alpha tidak pernah habis = terbaca
  getar/jitter, bukan gelombang memudar. Ripple fullscreen vinyl
  WAJIB siklus hidup beneran: tiap gelombang lahir di tepi vinyl
  (r+3dp), radius membesar MONOTON ease-out sampai tepi wadah
  (min(cx,cy)-3dp), alpha naik cepat 8% awal lalu memudar
  smoothstep sampai 0 persis pas umur habis lalu dibuang, stroke
  menipis 2,5->1dp. Gelombang baru lahir ikut pacing lagu: ada
  BPM estimasi onset = tiap ketukan 60000/BPM, belum ada =
  interval energi RMS 900->600ms; umur ~2,6 ketukan dijepit
  1400-2600ms, kekuatan alpha dari energi nyata dijepit.
  Wobble organik TETAP per gelombang (seed), amplitudo mengecil
  pas membesar, DILARANG wobble/radius bergetar di tempat.
  Pause = tidak ada kelahiran baru, gelombang yang sudah lahir
  menyelesaikan pudarnya (tick tetap 50ms selama hasRipples),
  play lagi gelombang lahir seketika.
- APK v30 (Mr Wan 2026-12-11 14:59 WIB, "nggk ada back forward
  page di apk"): history navigasi beneran kayak browser — stack
  Route (tab/search/browse detail/artis/playlist lokal/tracks
  radio+artis Library tanpa id) di MainActivity, tombol chevron
  back/forward universal tanpa label di topbar semua page
  (lingkaran CARD 44 sama cast, disabled alpha 0,35 jujur),
  navigasi baru memotong forward, rute sama persis tidak didobel
  (klik ulang = refresh), maks 60 rute. Tombol Back Android:
  queue -> Now Playing -> history -> baru keluar. Semua rute masuk
  WAJIB lewat navigate()/navigateTab() (nav rail/bottom, sidebar
  playlist, Library Liked/Downloaded, Settings/Profile jump,
  doSearch, openBrowse, openArtist, startRadio); render() polos
  hanya refresh halaman aktif, jangan push. apply* async wajib cek
  navGen biar hasil halaman yang sudah ditinggal (back pas loading)
  tidak menimpa halaman sekarang. Radio/artis-lokal simpan tracks
  di Route, back/forward TIDAK memutar ulang. Playlist lokal
  apply ambil lagu segar dari Store. Topbar sempit logo dibuang
  demi ruang back/forward+search+cast.
- APK v31 (Mr Wan 2026-12-11 17:49 WIB "GASS", 8 tampungan HP
  android/docs/tampungan-revisi-2026-12-11.md diimplementasikan):
  lirik HP fullscreen Now Playing mode Both/Cover/Lirik DROPDOWN
  (bukan pill, label Both bukan Berdua) persisten np_mode + swipe
  Cover<->Lirik + dots stadium + landscape Both split kayak tablet
  dropdown override; menu Lihat lirik + ikon lirik bar sempit masuk
  fullscreen mode Lirik (popout polos kepotong DIBUANG), romanization
  ikon type terpisah pill terjemahan. Ikon Profile=user beda
  Logout=log-out/Login=log-in bottom nav+sidebar. Nama+foto akun
  asli Innertube.account account_menu sesi login, cache prefs
  account_name/photo, Profile/sidebar/Settings, fallback inisial,
  jangan karang, logout hapus cache akun. Hero HP + hero detail
  playlist/album/podcast/kategori/lokal sempit FULL-BLEED selebar
  hero 250dp crop tengah, fade cover ke panel warna panel ikut
  cover jangan ada seam (SmoothFade+CoverColor mode vertikal),
  List/Card DROPDOWN persisten detail_view. Explore kategori cover
  playlist pertama halaman kategori asli lazy sekuensial 1 thread +
  cache persisten catcover_*, gradient kategori fallback jujur,
  kartu 150/128dp chip ikon glass. Library subtitle koleksi
  lokal+akun, playlist akun dari Home personal, Terakhir diputar,
  kartu Disukai/Downloaded gap 12 satu token tidak nempel, empty
  wave logo + satu CTA Playlist baru. Manifest v31 siap di
  android/dist/update.json TIDAK publish tanpa ACC. Belum teruji HP
  Mr Wan (foto akun tergantung respons account_menu server).
- APK v32 (Mr Wan 2026-12-11 20:20-20:25 WIB, "nampilin video clip
  bisa MV" + koreksi MV SAMAR background, bukan mode dominan):
  dropdown mode Now Playing Both/Cover/Lirik/Video (mode lama tidak
  diganti). Video = layout Both vinyl+lirik fullscreen + MV resmi
  layer belakang TextureView alpha 0,38 + blur RenderEffect API31+
  (di bawah itu dim saja) + overlay dim gradasi, panel lirik semi
  transparan, lyric/vinyl tetap depan terbaca. MV dicari
  Innertube.findMusicVideo: search filter Video, HANYA
  MUSIC_VIDEO_TYPE_OMV, cocok ketat judul inti+artis+durasi
  selisih <=45 dtk, tolak sped-up/live/karaoke/lyric/cover/remix
  dll; tidak ketemu/gagal = status jujur di bawah, layout tetap.
  Stream AVC 480/720 Settings video_quality (VP9/AV1 dihindari,
  risiko software decode), VISIONOS + validasi lewat 1 MiB.
  VideoEngine demuxer fMP4 sendiri avc1/avcC+sidx+trun composition
  offset -> MediaCodec AVC -> Surface, sinkron jam audio PcmEngine
  via Clock delta (durasi MV bisa beda intro/outro), seek audio
  besar = video lompat delta sama, pause = frame ditahan, frame
  telat >0,5 dtk dibuang. NP ditutup/app background = video stop
  audio lanjut, balik app restart video. Ganti lagu = cari MV baru.
  Manifest v32 siap TIDAK publish tanpa ACC. Belum teruji device
  (decode fMP4 video + blur MatePad/HP).
- Motion Receipts RP-124 + Emil (2026-12-12, APK v33): token
  EASE_OUT cubic-bezier(0.23,1,0.32,1) masuk/respons, EASE_IN_OUT
  (0.77,0,0.175,1) gerak di layar; DILARANG easing default Android/
  DecelerateInterpolator karangan buat animasi baru. UI <300ms:
  press scale 0.97+alpha 120ms lepas 160ms, render page 240ms
  naik 12dp, sidebar 240ms, dots hero 240ms, hero reveal 300ms
  snap-back 200ms, drag row geser 140ms, cover kategori fade-in
  240ms, scroll lirik aktif 280ms center+middle tetap. Pengecualian
  morph warna panel ikut cover 360ms ease-in-out (fade cover ke
  panel, warna panel ikut cover, jangan ada seam — SmoothFade
  smoothstep alpha 1 tepi cover tidak diubah). Vinyl/ripple:
  redraw sendiri postInvalidateDelayed(16) ~60fps hanya pas
  playing/speed>0,5/hasRipples (dulu ikut tick utama 50ms=20fps
  patah-patah), tick utama 100ms playing/500ms diam buat seek.
  Ripple lahir tepi vinyl membesar ease-out 1-(1-age)^2 alpha
  smoothstep habis, umur 1400-2600ms ikut BPM/energi (v29 dikunci).
  Klaim mulus WAJIB video app asli di device Mr Wan; screenshot/
  mock bukan bukti gerak. Manifest v33 siap TIDAK publish tanpa ACC.
  Belum teruji device (rasa press/vinyl 60fps/baterai).
- APK v40 (Mr Wan 2026-12-13, screenshot sidebar): Home rapat ke atas —
  ruang kosong di atas Home 46dp -> 16dp (padding atas rail 20->8,
  margin bawah brand 26->8; brand logo+Oasis+toggle 44dp tetap, tepi
  atas -> Home 90dp -> 60dp, lebar + ciut). Ikon Logout WAJIB Lucide
  log-out (pintu + panah keluar, stroke 2 round) di sidebar bawah +
  bottom nav + Settings — diverifikasi di APK build (aapt2 dump xmltree
  ic_logout: pintu M9 21H5... + panah M16,17 L21,12 L16,7 + M21,12 L9,12);
  headset HANYA buat audio/musik, jangan pernah buat login/logout.
  Akar headset di screenshot: DESKTOP draw.rs:715,721 tombol
  Login/Logout rail pakai icon "headphones" (bug desktop, sesi lain);
  screenshot juga ketahuan desktop dari teks "Antrean 22" (APK tidak
  menggambar itu di rail). APK sendiri bersih: nol pemakaian ikon
  headphones di android/ (satu-satunya kata "headphones" adalah komentar
  larangan v0.1.40), semua jalur logout/login sudah "logout"/"login", regenerasi
  make-icons.py 74 ikon nol diff. Manifest v40 siap di
  android/dist/update.json TIDAK publish tanpa ACC. Belum teruji device
  (tampilan nyata + in-app update 39->40 + paritas desktop).
- APK v41 (Mr Wan 2026-12-13, screenshot timeline + tambahan repeat-one):
  Garis WAJIB SOLID kontinu — SeekView style 0 sekarang SATU
  round-rect track + SATU round-rect progress (fill, tebal sama
  4dp, radius 2dp), progress TURQ penuh, thumb SAND bulat 6dp
  (8dp drag); dua drawLine lama + paint shared tanpa reset adalah
  akar yang diduga bikin Garis terbaca putus-putus. Progress Garis
  notifikasi ikut turquoise (#3ED6C5, dulu pasir). Repeat-one =
  ikon sendiri ic_repeat_one (Lucide repeat-1: panah + angka "1"
  polos M11 10h1v4 di tengah, TANPA lingkaran/badge di sekitar
  angka 1 — nol path circle di drawable, aturan dicatat di
  make-icons.py + doc batch41); berlaku player bar + fullscreen +
  notifikasi, repeat 0/1 tetap ic_repeat. Audit 4 gaya: hanya
  Garis-garis yang boleh berbilah. Manifest v41 siap di
  android/dist/update.json TIDAK publish tanpa ACC. Belum teruji
  device (tampilan nyata Garis solid + repeat-one + update 39->41).
- Desktop batch 31 (Mr Wan 2026-12-12 03:13 WIB, terapkan APK
  v31-33 ke desktop tetap layout desktop): hero panel ikut
  CoverColor dominan cover + fade selebar cover alpha 1 tepi
  (fade cover ke panel, warna panel ikut cover, jangan ada
  seam), dots stadium 24x8 gap 8, foto akun asli account_menu
  di rail ciut (fallback ikon), fullscreen dropdown mode
  Both/Cover/Lirik/Video persisten np_mode (Video desktop:
  latar cover samar + status jujur, MV decode Media Foundation
  BELUM, jangan klaim MV jalan), detail List/Card DROPDOWN
  persisten detail_view + grid kartu kotak, Library subtitle
  koleksi lokal+akun gap satu token, Jelajah kartu kategori
  cover playlist Home asli + gradient (klik cari mood),
  motion Emil hero 300ms + vinyl tick 16ms. Build VM saja,
  install laptop nunggu ACC (restart motong lagu).
- Desktop batch 32 (2026-12-12, celah batch 31 ditutup):
  terjemahan lirik APK v28 diport desktop (src/translate.rs:
  gtx utama + MyMemory fallback per baris, chunk 30/1400,
  jumlah baris wajib sama, 9 bahasa sama APK, Mati default,
  settings lyric_translate/lyric_translate_lang, cache
  persisten lyric-translations.json samping settings maks 24
  LRU per lagu+bahasa+hash isi, baris turquoise di bawah
  asli sejajar waktu panel+fullscreen center+middle tetap,
  pill bahasa header lirik + fullscreen menu floating
  auto-hide, Settings toggle+bahasa segmented+hapus cache,
  status loading/aktif/gagal/sudah-bahasa-tujuan jujur).
  Audit dropdown: menu mode fullscreen + List/Card batch 31
  belum backdrop auto-hide, sekarang floating klik luar/Esc/
  klik kanan/Alt-Tab sama pola lain. Paket dist wajib
  WebView2Loader.dll di samping exe (import langsung, tanpa
  dll app tidak jalan): dist-next31 dilengkapi, dist-next32
  exe+dll. MV decode samar desktop TETAP BELUM (Media
  Foundation belum dikerjakan, jangan klaim). Build VM saja,
  install batch 31+32 sekali jalan nunggu ACC Mr Wan biar
  lagu tidak kepotong dua kali; RAM/verdict belum.
- APK v42 (Mr Wan 2026-12-13, screenshot nav aktif + posisi toggle):
  penanda aktif nav TANPA blok besar — dulu item aktif digambar
  rounded(CARD,16) selebar baris = kotak/balon teal besar ("nggk enak
  banget lihatnya"); sekarang aktif cukup ikon + teks TURQ + tebal,
  tanpa background (label aktif TEXT -> TURQ). Berlaku sidebar lebar/
  ciut + bottom nav sempit, semua theme (TURQ ada di ketiganya). Baris
  playlist sidebar yang tadinya tanpa penanda aktif kini ringan juga:
  nama TURQ+tebal mode lebar, garis tepi TURQ 1dp di thumb mode ciut
  (field curLocal, di-set renderLocalPlaylist, dibersihkan applyRoute
  rute bukan-local). Toggle mode ciut SEBARIS logo di baris atas
  (logo 32dp + toggle ringkas 24dp ikon 18 = 56dp pas, dulu brand
  VERTIKAL toggle baris sendiri di bawah logo); mode lebar sudah
  sebaris, tidak berubah. Trade-off: target sentuh toggle ciut
  44x36 -> 24x40dp (lebar 24dp, di bawah standar 44) — perluasan
  masih bisa lewat seret tepi. Manifest v42 siap di
  android/dist/update.json TIDAK publish tanpa ACC. Belum teruji device
  (tampilan nyata tanpa blok + toggle ciut disentuh + update 39->42).
- Desktop 0.1.42 (Mr Wan 2026-12-13, screenshot timeline +
  tambahan repeat-one): Garis WAJIB SOLID — SATU kapsul utuh
  tebal 4px radius setengah tebal persis, TIDAK ikut
  radius_factor; sisa turquoise 0.20, terlewat turquoise
  penuh sampai tengah thumb. Gelombang mengalir (DEFAULT)
  4 pita di-stroke polyline utuh, bukan 90 titik (titik
  berjarak itu yang terbaca putus-putus). Audit 4 gaya:
  hanya Garis-garis yang boleh berbatang. Repeat-one = ikon
  sendiri repeat-once Phosphor (angka "1" polos di tengah,
  TANPA lingkaran; mask assets/icons/icon-repeat-once.alpha,
  generator scripts/make-repeat-one-icon.py, --check
  validasi vs mask repeat lama); player bar + fullscreen,
  Off/All tetap repeat. Build VM gnullvm + crt-static,
  dist-next42, lib 48 + core 33 lulus, mock
  docs/preview-v0142-timeline-garis.png. TIDAK install,
  TIDAK publish. Belum teruji laptop (tampilan asli Garis/
  pita/repeat-one + klik cycle).
- Desktop 0.1.43 (Mr Wan 2026-12-13, screenshot nav aktif +
  posisi toggle — batch sama dengan APK v42): nav aktif TANPA
  blok besar (dulu pill TURQ 0.20 selebar baris = kotak/balon
  teal membulat, "nggk enak banget lihatnya") — sekarang cukup
  ikon + teks turquoise, tanpa isi; hover tetap 0.07 hanya pas
  tidak aktif. Berlaku rail lebar/ciut + Pengaturan, semua
  theme; menggantikan aturan lama "pill bg + ikon/teks turquoise"
  (20:12) khusus penanda aktif nav/menu. Disukai/Lokal/Playlist
  akhirnya punya penanda aktif (dulu nol): Disukai aktif = detail
  lagu disukai dibuka (Home ikut nonaktif, SATU penanda saja);
  Lokal = tab Local; Playlist = tab Playlist; lebar = label
  turquoise, ciut = outline tipis 1.5px menempel chip/ikon
  (outline_rr, bukan blok); chip identitas warna tetap. Unduh
  TIDAK PERNAH aktif (tidak ada halaman, klik cuma status 0 lagu);
  Login = aksi bukan halaman, tanpa penanda aktif. Menu opsi
  List/Card, terjemahan, mode fullscreen: sama — centang pasir +
  label turquoise, blok 0.20 dibuang. TIDAK diubah (bukan penanda
  nav): segmented/chip Settings + filter Library + builder
  (pill kecil menempel isi, bukan blok baris), penanda lagu
  diputar (song_row/queue 0.14/0.16 — semantik lain). Toggle ◧/◨
  PINDAH ke baris titlebar sebaris logo Oasis (logo kiri, toggle
  kanan menempel tepi kanan rail, satu baris rapat, semua mode):
  dulu lebar di baris Home, ciut baris sendiri di bawah logo;
  nav_y kini 16.0 lebar DAN ciut (oasis::sidebar_nav_top, ciut
  naik 32px); pas ciut teks "Oasis" titlebar disembunyikan
  (toggle 39-65 ketimpa teks); rect toggle satu sumber
  oasis::sidebar_toggle_rect (cx dijepit ke kiri search pill di
  window sempit), WM_NCHITTEST HTCLIENT di rect itu (klik toggle
  bukan drag window); sembunyi total tetap edge handle tepi kiri
  satu-satunya cara buka. Build VM gnullvm llvm-mingw +
  crt-static (RUSTFLAGS -C target-feature=+crt-static -C
  link-arg=-lunwind, llvm-mingw di PATH), dist-next43, lib 49 +
  core 34 lulus, mock docs/preview-v0143-nav-aktif-toggle.png
  (4 sel sebelum/sesudah lebar+ciut, verifikasi piksel 3 theme).
  TIDAK install, TIDAK publish. Belum teruji laptop (tampilan
  asli tanpa blok + toggle disentuh di titlebar + klik toggle
  bukan drag + nav ciut naik 32px + Disukai/Lokal/Playlist aktif).
- Desktop 0.1.44 (Mr Wan 2026-12-13, gabung dua 0.1.43 + flyout
  tray): MERGE — kedua cabang 0.1.43 (divider-hilang hash
  310096aa terinstall di laptop, nav-tanpa-blok hash d4e0432f
  di dist-next43) ternyata SUDAH sama-sama ada di tree kerja
  (audit: draw_dividers 0 garis, stroke panel + player bar
  dibuang, sisa DrawLine cuma 3 glyph titlebar, Garis kapsul
  4px, repeat-once, Home y=16, sign-out, toggle titlebar,
  nav tanpa blok) — tidak ada kode divider yang hilang,
  merge = naik versi + tambah flyout. Flyout tray
  (src/app/flyout.rs, desain docs/tray-flyout-feasibility):
  klik kiri tray = jendela mini 400x232 WS_POPUP topmost di
  atas taskbar (Shell_NotifyIconGetRect, fallback kanan-bawah
  work area, multi-monitor; taskbar atas jatuh ke bawah ikon),
  cover 112 + judul/artis/status, timeline SELALU Garis solid
  kapsul 4px, kontrol repeat/prev/play besar/next/heart
  langsung ke engine (Action sama kayak player bar), klik
  cover/judul = buka window utama, klik kanan tray = menu
  lama, klik luar/Esc = tutup, SATU floating saja, TIDAK
  muncul sendiri tiap ganti lagu, tick 250ms cuma pas terbuka
  + playing/dirty, SMTC tidak disentuh. Klik dua kali tray =
  pintasan lama buka window utama (ada kilas flyout dulu).
  Geometri murni di lib.rs (tray_flyout_rect/layout, dites
  unit). Build VM gnullvm + crt-static, dist-next44,
  Oasis.exe 3.988.480 byte SHA
  2b81713e61a7901082fbfcc374b9230e0cc62debfce997177b7c5a10f57312aa,
  "Versi 0.1.44" + FILEVERSION 0.1.44.0, lib 52 + core 36
  lulus, mock docs/preview-v0144-tray-flyout.png (MOCK,
  verifikasi piksel: Garis kontinu, play TURQ, cover isi,
  celah cover|teks PANEL murni, repeat-once tanpa lingkaran).
  TIDAK install, TIDAK publish. Belum teruji laptop
  (tampilan asli flyout + klik tray + klik luar/Esc + seek
  flyout + ganti lagu saat terbuka + multi-monitor + taskbar
  atas/kiri/kanan + RAM; klik kiri tray tidak lagi langsung
  buka window utama).
- Desktop 0.1.45 (Mr Wan 2026-12-13 15:56 WIB, "Gas lanjut,
  ACC build di repo Oasis cuy" — in-app update desktop):
  manifest TERPISAH https://bywan.my.id/oasis/update-desktop.json
  (format sama kayak android/dist/update.json, versionCode
  INTEGER — jangan pernah banding string versionName,
  "0.1.9" vs "0.1.10" jebakan, dites unit). Modul baru
  src/updater.rs (parse_manifest/is_newer/verify_sha256
  pakai crate sha2 kecil, fetch + download_verified lewat
  oasis::http_agent() ureq + Schannel/native-tls, rustls
  tetap mati; pending.json + update-result.json di
  %APPDATA%\Oasis\updates). Cek manual tombol "Check for
  updates" di Settings (Action::CheckUpdate) + otomatis
  sekali per sesi (tick 3); hasil via Msg channel, bukan
  blokir UI. Popup pola draw::floating (backdrop + klik
  luar/Esc tutup), BUKAN dialog abu-abu Windows: versi
  terinstall vs live, notes, "Update sekarang" + "Nanti",
  peringatan musik berhenti sebentar. Unduh ke updates/:
  Oasis.exe + WebView2Loader.dll (HANYA kalau hash berubah)
  + oasis-updater.exe; SHA-256 diverifikasi sebelum lanjut,
  hash salah = batal + file dihapus + status jujur. Pasang
  saat restart via helper src/bin/oasis-updater.rs (bin
  kedua, windows_subsystem windows, tanpa console, hanya
  Win32 + std; SHA-256 implementasi tangan dites vektor
  "abc"): app tulis pending.json (exe baru + SHA + PID) ->
  luncurkan helper detached -> app keluar (quit=true +
  WM_CLOSE) -> helper tunggu PID mati maks 30 dtk, ganti
  loader DULUAN lalu exe atomik (lama -> .bak dulu, gagal =
  pulihkan dari .bak), tulis update-result.json, jalankan
  lagi Oasis.exe, helper keluar. Helper TIDAK ganti dirinya
  sendiri (terkunci selagi jalan): helper baru dipasang app
  pas start berikutnya (install_staged_helper). Start app
  baca update-result.json SEKALI: berhasil -> "Diupdate ke
  0.1.x", gagal -> jujur + exe lama tetap jalan, file hasil
  dihapus. Settings ganti teks "Updater desktop belum ada"
  dengan status nyata (versi terinstall, cek terakhir WIB,
  hasil terakhir, tombol jalan; persisten settings.json
  update_last_check/update_last_result). Build VM gnullvm +
  crt-static, dist-next45 (Oasis.exe 4.033.536 byte SHA
  1b1200ad9e8fb7fb1f79346f89945bcb24f7456fe42471c61cfba4d9eb5184b9,
  oasis-updater.exe 456.704 byte SHA
  487fa0a16d99155470b379b7441c49c9a9ededf7dd17514ebe0f4365ded7e0f0,
  WebView2Loader.dll sama kayak 0.1.44, update-desktop.json
  contoh hash/size sudah cocok — diverifikasi tes sekali
  jalan lalu dihapus), lib 60 + core 38 + helper 2 lulus.
  TIDAK install, TIDAK publish manifest, TIDAK push git.
  Belum teruji laptop (cek manual + otomatis, popup, unduh,
  restart-pasangan end-to-end, hasil sesudah update, RAM;
  musik BERHENTI pas update dipasang — by design).
- Desktop 0.1.46 (Mr Wan 2026-12-13 17:13 WIB, screenshot Home
  desktop "cuma list doang"): toggle List/Card Home + hapus ikon
  play di kartu. SATU pilihan persisten detail_view (0 List,
  1 Card) di settings.json — dipakai Home (quick picks + seksi)
  DAN detail playlist/album + playlist lokal (dulu detail lokal
  punya dropdown tapi SELALU render List, itu bug yang diperbaiki
  di sini). Dropdown yang sama kayak detail batch 31 di kanan
  baris sapaan Home (104x40, label List/Card + panah turquoise),
  panel auto-hide klik luar + Esc + klik kanan + Alt-Tab lewat
  draw::floating + close_floating yang sudah ada; ganti pilihan
  simpan settings + reset scroll (Action::DetailView lama).
  List = baris lama utuh (grid 2 kolom 56px + quick picks baris
  + seksi baris, tombol + tetap ada). Card = grid multi-baris
  kartu kotak 1:1 lewat song_card baru (cover inset 8 rounded 6,
  fade diagonal bawah, judul/artis di atas fade, lagu sedang
  diputar tint turquoise kayak baris): kolom ikut lebar konten
  rumus lib card_cols/card_w/card_grid_h (kartu min 180, gap 12,
  min 2 maks 5 kolom; contoh panel 800 -> 4 kolom kartu 183).
  Hero + chips mood + seksi playlist TIDAK berubah di kedua mode
  (playlist memang sudah grid kartu). Hapus ikon play di kartu
  (APK v10, klik kartu = play): lingkaran pasir + glyph play
  dibuang dari kartu playlist Home + kartu playlist YouTube
  Library, judul dilebarkan penuh (cov.right-52 -> -12);
  audit semua card Home/detail/Explore/Library: Explore kategori
  + album/artis Library + Liked/Downloads tidak punya ikon play
  (cuma ikon identitas heart/download). YANG SENGAJA TETAP ADA
  (bukan kartu): transport play/pause player bar + fullscreen +
  mini, pill Play hero + "Putar semua" + "Putar" Builder, tombol
  play baris playlist lokal Library (PlPlay — klik barisnya
  membuka detail, tombol itu satu-satunya cara putar tanpa buka).
  Di Card, tombol + (AddMenu) tidak ada — klik kartu langsung
  play, sesuai APK v10. Build VM gnullvm + crt-static,
  dist-next46 (Oasis.exe 4.036.608 byte SHA
  0f2bd8d7477709fe22a397c17157c7c3b99950e0fec380aa41f3e4f07c751cbd,
  oasis-updater.exe 456.704 byte SHA
  1c2a6478c0de2e8a3cc26cba209ecd36ecd0b51509a90f8ca1d98f27a1002ecc,
  WebView2Loader.dll 160.880 byte SHA
  86545b66cdb0603bc26b626fb9ad610cb6e71f28d468f5ea66df23b03dda96d5
  sama kayak 0.1.44/45), lib 61 + core 39 + helper 2 lulus,
  mock docs/preview-v0146-home-list-card.png (List vs Card,
  verifikasi piksel: kartu 1:1, nol piksel pasir di zona play
  lama, baris List 56px). TIDAK install, TIDAK publish,
  TIDAK push git. Belum teruji laptop (tampilan asli List/Card
  Home + detail lokal, dropdown auto-hide, persistensi sesudah
  restart, RAM).
- Desktop 0.1.47 (2026-12-13, gap APK->desktop + revisi struktur
  Resona; doc docs/batch47-desktop-apk-parity-resona-2026-12-13.txt,
  mock docs/preview-v0147-resona-home.png): dibangun di ATAS 0.1.46,
  List/Card + hapus play tidak ditulis ulang. Gap selesai: search
  bar pindah ke konten Home/Jelajah (input beneran y 72..116 +
  tombol Cari, pill titlebar dibuang, Ctrl+K); foto akun
  sidebar/Settings (fallback inisial); cover kategori Explore
  asli server kartu 1:1; back/forward history (src/nav.rs, maks
  60, potong forward); drag 6-titik antrean + playlist lokal
  persisten; Tidak tertarik + undo Settings > REKOMENDASI;
  cari lirik manual LRCLIB + mapping per lagu; halaman artis
  server; Radio + autoplay habis antrean; download offline +
  verifikasi SHA/ukuran + halaman Downloaded. Resona: sapaan
  Inggris "Good afternoon, Alwan" + 7 chips mood Inggris; kartu
  Featured 212px playlist pertama SERVER (bukan judul karangan);
  sidebar Home/Browse/Library/History + Your Library + Recents;
  panel Now Playing About artis server (stats/bio hanya kalau
  server kirim); Browse strip/grid + Show all; Settings 11
  seksi (NOTIFICATIONS/APPEARANCE/PLAYBACK/AUDIO QUALITY/
  EQUALIZER/CONTENT/LYRICS/WINDOWS/STORAGE/ACCOUNT/ABOUT) +
  dropdown Theme/Streaming + slider Crossfade 0-12 dtk
  (default 1.2 = perilaku lama); slide pill gelap 36x72 di
  semua strip horizontal — DEFAULT redup (bg 0.28, chevron
  0.55), HOVER terang (0.85/1.0). MV decode Media Foundation
  TETAP BELUM; slide pill APK BELUM (kerja sesi APK). Build VM
  gnullvm + crt-static, dist-next47 (Oasis.exe 4.149.760 byte
  SHA f25c09efa9a3461f57059d3271cf5c18f7b77ad47dbb82a047a3b9ff4c9d597d,
  oasis-updater.exe 456.704 byte SHA
  47497fd58afffdf6e3dfbb70a1cd5e6aa931b2269acc06c9f1a190fca35e6042,
  WebView2Loader.dll sama), lib 74 + core 43 lulus.
  Bug build Windows diperbaiki: FeaturedPlay/FeaturedShuffle
  duplikat di enum, nav chevron tuple->rect, fetch_thumb_urls
  jadi pub, aksi kartu Featured dipisah jadi FeatCardPlay/
  FeatCardShuffle (hero tetap FeaturedPlay). TIDAK install,
  TIDAK publish, TIDAK push git. Belum teruji laptop.
- Desktop 0.1.48 (Mr Wan 2026-12-13 19:19 WIB, screenshot
  cacat): slide pill seksi horizontal NEMPEL di tepi kiri/
  kanan slider (helper lib slide_pill_rect, tanpa inset 4px,
  tengah vertikal terhadap tinggi COVER strip — Album artis
  dulu tengah cover+label 160, sekarang cover 120), ukuran
  tetap 36x72, default kelihatan (bg 0.60, chevron 0.85,
  chevron +-7/+-12 stroke 3.0) + hover terang (0.92/1.0);
  tetap REDUP dibanding hover (aturan 17:42) — default 0.28
  lama di atas foto nyaris tak terlihat, itu yang dibaca
  "tombolnya kecil banget". Label kategori Browse DI BAWAH
  kartu (CATEGORY_LABEL_H 28, cover kotak 1:1 utuh, grad atas
  cover dibuang) — menutup tumpang "Romantis"/"Sweetheart
  Pop" dkk. Grid Card Home: terukur di screenshot kartu ke-5
  berakhir tepat content-PAD (bukan bug geometri, "kepotong"
  itu tepi crop screenshot) — dikunci regression test
  grid_card_home_tidak_terpotong_tepi_kanan (lebar 900..1920).
  Build VM gnullvm + crt-static (llvm-mingw di PATH), dist-next48
  (Oasis.exe 4.149.760 byte SHA
  c2ebb9bb51ec6a5dfb1ccd2ff77163e9b51b431a0977f0b4dc86a6a4ab70d361,
  helper SHA d97f751394103d8499cf44a42efb7a4fed89b7088f048ef401f3078aa4b7d64a),
  lib 77 + core 43 + updater 2 lulus, mock
  docs/preview-v0148-slide-label-grid.png 5 cek piksel lolos.
  TIDAK install, TIDAK publish, TIDAK push git. Belum teruji
  laptop. Repo khusus bywanOS/Oasis BELUM ADA (publish ke
  folder oasis/ bywanOS/Bywan) — pertanyaan Mr Wan 19:19 WIB
  diteruskan ke parent.
- Desktop 0.1.48 TERINSTALL live 2026-12-13 19:38 WIB (PID 18036 sesi 1,
  hash C2EBB9BB...70D361 cocok): slide pill nempel tepi + nyala hover
  TERBUKTI, label kategori Browse di bawah kartu TERBUKTI, List/Card
  TERBUKTI (List baris 2 kolom, balik Card, detail_view kembali 1),
  Garis solid TERBUKTI (lalu dikembalikan ke Gelombang style 1),
  flyout tray TERBUKTI (Garis solid + kontrol), updater live baca
  "Sudah terbaru (0.1.48 / 48, live 0.1.48 / 48)". RAM WS 45,2 /
  Private 129,2 MB (dijeda) — masih di atas target <80 MB.
  INSIDEN: klik saya ke Pengaturan mendarat di pill Logout — auth.bin
  TERHAPUS, login YouTube putus, Home jadi mode tamu; login ulang
  butuh Google sign-in Mr Wan sendiri. Laporan lengkap
  docs/batch48-desktop-install-2026-12-13.txt.
- Desktop 0.1.50 (Mr Wan 2026-12-13 21:44 + 21:51 + 21:53 WIB,
  daftar + screenshot panah Resona + screenshot Queue Resona):
  dibangun di ATAS 0.1.49 (seek 0.1.49 tidak diubah). Toggle
  sidebar setengah persegi ◧/◨ DIGANTI PANAH kayak Resona —
  ‹ = terbuka (klik hide/ciutkan), › = ciut/sembunyi (klik
  show/buka); FAINT: glyph TURQ alpha 0,35, hover 0,85 + wash
  0,08, tanpa disc (edge handle buka sidebar tetap terang
  0,9/1,0 — satu-satunya cara buka). Arah dihitung
  sidebar_toggle_arrow, geometri chevron_points (lib, dites
  unit — regresi: rumus lokal pernah terbalik, ketahuan di
  mock). Panel Now Playing BISA DISCROLL vertikal (isi geser
  -np_scroll dalam clip, header tetap, scrollbar visual,
  wheel di atas panel = scroll panel); tombol hide ‹ di
  header, pas hide tab › di tengah tepi kanan; cover selebar
  isi panel penuh (np_cover_w, tanpa cap tinggi) — panel
  dilebarin = cover membesar. Pengaturan + Login PINDAH ke
  titlebar kanan atas (2 sel 46px sebelum Min: gear 20px
  hover 0,16 + login foto 28px / ikon pintu+panah); sidebar
  bawah tinggal teks status 80px. Login tetap SATU entri
  (aturan 17:05 WIB "jangan dobel" dipatuhi — cuma pindah
  lokasi per perintah 21:44 yang lebih baru; aturan lama
  "Login SATU di rail bawah, titlebar tanpa pill akun"
  DIGANTI perintah ini). Divider GARIS polos 1px DIM 0,30 di
  atas "Your Library" (+12px anggaran) — BUKAN motif
  gelombang (larangan 16:20 WIB tetap). Antrean PINDAH ke
  dalam panel kanan (Queue inline sesudah Next, sebelum
  Credits): header Queue + trash (hapus semua kecuali yang
  diputar) + toggle ciut/bentang + close ×; baris grip "="
  + cover 36 + judul/artis + hapus ×, lagu diputar highlight
  TURQ 0,16; popout draw_queue_panel DIHAPUS. Window sempit
  overlay 340px + backdrop klik-luar tutup. Slide pill
  DIBESARIN 48x96 (radius 24, chevron +-10/+-18 stroke 3,5,
  bg 0,72/0,90 hover 0,95/1,0) — MENGGANTIKAN kunci 36x72
  0.1.48. Card Home (playlist seksi jadi SATU baris strip,
  dulu grid vertikal) / Browse kategori / Artis album bisa
  di-drag/swipe kayak APK: ikut jari, snap animasi 300ms
  easeOutCubic, peel fade 0,45->1,0 + parallax cover ±16
  dalam clip (terungkap, bukan gepeng), klik |dx|<6 tetap
  jalan. Dropdown List/Card: hover wash 0,10 + posisi dari
  lebar pill "Putar semua" ASLI (bukan asumsi 148px) — akar
  "ikon preview tidak berfungsi": dropdown lama menimpa
  tombol Putar semua. Build VM gnullvm + crt-static,
  dist-next50 (Oasis.exe 4.160.000 byte SHA
  78fd12a35df7f752cd2b91ee7d55fe168adaaeb69443a734dda597e9593fce77,
  helper SHA b4362c663fa3dd10eb0c3eeef3f91168ea3934660b8b29125f837216efce6116,
  WebView2Loader.dll sama kayak 0.1.49), lib 93 + core 43 +
  updater 2 lulus, mock docs/preview-v0150-desktop.png 6 cek
  piksel lolos. TIDAK install, TIDAK publish, TIDAK push git.
  Belum teruji laptop (tampilan/klik/RAM/update 49->50/rasa
  drag). Laporan docs/batch50-desktop-2026-12-13.txt.
- Desktop 0.1.51 (Mr Wan 2026-12-14 00:37 WIB, marah: dari 0.1.50
  yang bener CUMA divider + gear kanan atas + right card
  responsif, sisanya ANCUR): perbaikan regresi 0.1.50, build VM
  saja, TIDAK install/publish/push. (1) Antrean inline CIUT
  DEFAULT (queue_collapsed init true) — 0.1.50 membuka 20 baris
  penuh, cover 287 + antrean mendorong Credits/About jauh ke
  bawah (isi ~1875px di viewport ~650px); sekarang layar pertama
  kembali cover+judul+Next+header Queue, Credits mengintip.
  (2) Label "Next in queue" dipangkas sampai pill.left-8 —
  0.1.50 pill "Open queue" menimpa teks pas panel sempit
  (bukti crop railhide50.png). (3) Judul NP panel <300px: ikon
  heart/tambah/share pindah ke baris artis, judul selebar penuh
  — "Negoro Angin" kepotong "Negor…" di 0.1.50 (bukti crop
  railhide50.png). (4) Tombol hide panel hit 44x44 (dulu 28x28;
  klik verifikasi 0.1.50 di (1273,69) meleset 3px dari tepi hit).
  (5) Cover baris antrean fallback thumbs_big lalu cover_bmp
  lagu diputar — 0.1.50 baris antrean cuma thumbs kecil, lagu
  diputar tampil ikon nada padahal cover besarnya ada
  (npwide50.png). (6) Kartu LAGU Home jadi STRIP horizontal
  (StripKind::HomeSongs: grid pertama id 1000, quick picks 1001,
  seksi lain si; draw_song_strip di draw.rs, scroll/geom map
  sendiri home_songs_scroll/geom) — drag/swipe kayak APK, peel +
  parallax + snap 300ms + pill 48x96; List tetap baris; total_h
  = card_w+GAP per strip (WAJIB sama dengan y digambar).
  0.1.50 cuma men-strip-kan playlist di bawah lipatan, kartu
  lagu yang dilihat tetap grid diam (verifikasi 0.1.50 malah
  drag kartu lagu = klik = play, lagu restart — itu perilaku
  grid, bukan bug strip). DIPERTAHANKAN dari 0.1.50 (ACC Mr
  Wan): divider garis Your Library, gear+Login titlebar kanan
  atas, cover panel responsif ikut lebar panel (np_cover_w
  tanpa cap), seek 0.1.49, slide pill 48x96, Queue inline,
  dropdown List/Card. TIDAK diubah (kode benar, verifikasi
  0.1.50 salah ukur): wheel scroll panel (oasis-wheel.py kirim
  koordinat CLIENT sebagai lparam WM_MOUSEWHEEL padahal harus
  SCREEN — ScreenToClient menggeser x +1671, wheel mendarat di
  list konten bukan panel; mouse asli kirim screen coords,
  jalan) + pilih List di dropdown (klik verifikasi meleset
  ~25px di atas baris List + 150px di x awal). Toggle sidebar
  TETAP faint alpha 0,35 (perintah eksplisit 21:44 "samar,
  minim contrast", tes unit g0<0,5) — bukan regresi. Build VM
  gnullvm + crt-static (llvm-mingw ~/workspace/.tools/llvm-mingw
  di PATH + RUSTFLAGS -lunwind +crt-static), dist-next51
  (Oasis.exe 4.173.824 byte SHA
  427b287639ef53ddef16df665765ced9cbed342b821af8145c8bc3aba010cd4e,
  helper SHA c9fafe23e0a7db02b42bd4b426e7be6141a20c7eb7e10b3191aa3cb995ce2e33,
  WebView2Loader.dll sama kayak 0.1.44-50), lib 93 + core 43 +
  updater 2 lulus (tes versi updater diperbarui 0.1.51/51),
  warning build 4 lama (romanize, parens, fetched, SearchPill),
  strings "Versi 0.1.51" ada, nol "0.1.50", mock
  docs/preview-v0151-desktop.png 6 cek piksel lolos (panel A+B
  pakai crop ASLI railhide50.png). Belum teruji laptop
  (tampilan/klik strip/scroll/RAM/update 50->51). Laporan
  docs/batch51-desktop-2026-12-14.txt.
- Desktop 0.1.52 (Mr Wan 2026-12-14 02:20-02:32 WIB, 7 batch
  sekaligus, build VM saja, TIDAK install/publish/push): (0) QUEUE
  NIMPA CARD NP — akar: QueueToggle/np_scroll_to_queue auto-scroll
  lompat 472px (= tinggi kartu NP, panel 326 cover 294) mendorong
  cover+judul+Next keluar clip + pill "Open queue" toggle padahal
  queue_open default true (klik pertama malah nutup). Fix:
  Action::QueueOpen selalu buka+expand tanpa lompat; QueueToggle
  tetap toggle tanpa lompat; np_scroll_to_queue + np_queue_y
  dihapus; invarian lib np_queue_top(cov)==np_card_bottom(cov),
  kasus live 472,0; antrean seksi DI BAWAH kartu NP, scroll
  manual. (1) SLIDE: pill 48x96 -> 40x80 (36x72 pernah "MASIH
  kekecilan"); trackpad WM_MOUSEHWHEEL + Shift+wheel di semua
  strip (strip_rects koordinat window, strip_at, strip_wheel_h
  cur+delta/2); efek scroll kayak APK lib strip_edge_scale: penuh
  (1,0, 0) / setengah (0,93, 2,8) / hilang (0,86, 5,6) + fade,
  label ikut kartu mengecil, hit tetap penuh. (2) COVER FULL-BLEED
  sampai tepi kartu (song_card cover = rect kartu radius RADIUS,
  dulu inset 8 radius 6; strip lagu/playlist sama; BrowseCat +
  ArtistAlbums sudah full-bleed). (3) HOME ARTIS: strip artis
  bulat O84 + nama, tinggi 112, step 96, klik = halaman artis;
  urutan hero/chips/grid/quick picks/Featured/Disematkan/
  Recommended artists/seksi lain; total_h = y digambar persis.
  (4) RESONA: Recommended artists skor disukai x3 + antrean x2 +
  rekomendasi x1, top 8 stable, inisial TURQ (foto artis TIDAK
  ada di data Home, jangan karang URL); impor playlist dari link
  (tombol + Your Library: New playlist + Import; parse YouTube
  list= / Spotify /playlist/; YouTube diimpor VL+id, Spotify
  DITOLAK jujur); menu lagu 11 aksi (Play next sisip sesudah
  lagu diputar via Queue::insert_next dites unit, Add to queue,
  Radio, Like, Pin to Home persisten settings, Download, Lihat
  artis, Go to album = SEARCH bukan halaman album, Copy link
  music.youtube.com/watch?v= via copy_text GlobalAlloc, Tidak
  tertarik, Jangan tampilkan artis ini; picker playlist DI ATAS
  menu adalah "Add to playlist"; panel scrollable kalau tinggi;
  ikon Phosphor yang ada saja, push-pin/disc tidak ada mask =
  label membawa makna). (5) MENU PLAYLIST: Download (antre
  satu-per-satu, rantai DownloadDone), Add to playlist (mode
  bulk + hitungan), Add songs (ke Jelajah + panduan, bukan
  halaman palsu), Edit details (lokal saja -> panel rename),
  Copy link (server playlist?list= tanpa VL, lokal jujur),
  Delete playlist (lokal saja); dibuka titik-tiga header detail/
  playlist-detail (dots-three 36px, judul -44px) + klik kanan
  sidebar. (6) CHEVRON back/forward titlebar polyline size 14
  stroke 3,0 (bukan glyph font ‹ ›); disc CARD 26px, hover TURQ
  0,18, disabled 0,35, history maks 60. Toggle sidebar alpha
  0,35 -> 0,55 (sesi paralel, Mr Wan 02:19 WIB "toggle gini nya
  mana..?"; tetap samar bukan kontras penuh). Tes lib 98 + core
  43 + updater 2 lulus; build gnullvm 1m00s, 4 warning lama;
  3 error awal diperbaiki (GlobalFree di Foundation, HANDLE
  isize, Detail tidak Clone). dist-next52 (exe 4.217.856 SHA
  c1532ca6…75eac, helper 90279bdd…6ff8, loader sama) — sempat
  dikemas sesi paralel hanya-toggle, dikemas ulang sesi ini
  build lengkap + manifest baru. Mock
  docs/batch52/preview-52-mock.png (MOCK, bukan device).
  Laporan docs/batch52-desktop-2026-12-14.txt. BATAS JUJUR:
  impor Spotify belum; Add songs = search+ panduan; Go to album
  = search; artis = inisial bukan foto; semua item baru belum
  teruji live (menunggu ACC install); RAM masih >80 MB target.
- Desktop 0.1.53 (Mr Wan 2026-12-14 04:14 + 04:15 WIB, build VM
  saja, TIDAK install/publish/push): chevron ‹ › 0.1.50-0.1.52
  DIBUANG TOTAL ("ikon-ikon sampah", ◧◨ mana..????). Toggle
  BALIK ke ◧◨: sidebar ◧ terbuka / ◨ ciut-sembunyi, tab
  hide/show NP ◨ hide / ◧ show, pill slide kiri ◧ kanan ◨
  (20 di pill 40x80), edge handle ◨ terang 0,9/1,0; alpha
  toggle tetap 0,55 (samar tapi kelihatan). Geometri pure lib:
  sidebar_toggle_half_filled + half_square_fill_rect +
  draw.rs::half_square (isi setengah + outline stroke 1,5);
  SidebarArrow/sidebar_toggle_arrow/chevron_points/chevron()
  dihapus, tes diganti. Back/forward titlebar = panah TIPIS
  ← → persis screenshot 02:32 WIB (shaft + kepala, stroke
  2,0, size 14; lib thin_arrow_points + draw.rs::thin_arrow),
  BUKAN chevron. Login DIHAPUS dari titlebar kanan atas —
  Login cuma di Settings > Account (tombol sudah ada sejak
  0.1.47, jangan dobel); titlebar kanan [gear][Min][Max]
  [Close], titlebar_account_rects() satu rect gear,
  WM_NCHITTEST x > w-46*4. Teks empty-state Riwayat diarahkan
  ke Pengaturan > Account. Tes lib 99 + updater 2 + core 43
  lolos; build gnullvm llvm-mingw (PATH
  ~/workspace/.tools/llvm-mingw/bin) + crt-static 1m48s;
  dist-next53 exe SHA 447c2a01…dfbe04, helper 9278d54c…1e9c8,
  update-desktop.json versionCode 53. Mock
  docs/batch53/preview-v0153-toggle.png 6/6 cek piksel.
  Belum teruji live; RAM masih >80 MB target.
- Desktop 0.1.54 (Mr Wan 2026-12-14 04:28 + 04:29 + 04:32 WIB,
  koreksi 04:39 WIB, build VM saja, TIDAK install/publish/push):
  dibangun DI ATAS 0.1.53, dist-next53 UTUH. (1) Shuffle+Repeat
  DISATUKAN jadi SATU tombol mode putar (pola Nomad): PlayMode
  Off->Shuffle->Repeat All->Repeat One (src/queue.rs +
  Action::PlayMode + handler mode-aware; Settings toggle/Ganti +
  hero/Acak + restore startup lewat set_play_mode, field lama
  disinkronkan); tombol mode di player bar cx+112 (tempat Repeat
  lama). Fullscreen/mini/flyout tetap dua tombol terpisah tapi
  mode-aware (tidak bisa bentrok) — satu tombol di sana follow-up.
  (2) Play TANPA lingkaran: nowbar icon_btn 48/ikon 30 INK,
  fullscreen 56/32, mini 42/26, flyout ctrl_btn 52/30. (3) Back/
  forward titlebar = PILL gelap 44x28 + panah tipis (lib
  nav_btn_rects, dites unit), bukan disc r13. (4) Tab expand panel
  NP = panah ‹ di pill vertikal gelap (lib expand_chevron_points,
  dites unit); ◧◨ tetap cuma buat toggle sidebar + hide header NP.
  (5) ScrollCraft ganti strip_edge_scale di 5 strip (lagu,
  playlist, kategori, album artis, artis): skala + turun + redup
  dari jarak pusat (zona datar 55%, tepi 0,82 + turun 12 + redup
  x0,65). AKAR SEBENARNYA 0.1.52: strip_card_reveal kembalikan
  lebar px, call site oper sebagai frac 0..1 -> jepit 1,0 ->
  skala selalu 1,0, efek TIDAK PERNAH jalan; tes unit lolos karena
  tidak lewat wiring call site. (6) Antrean: celah Next->Queue
  16->24 (y += 108 + content_h 108, selaras invarian lib
  np_queue_top cov+186) + seksi Queue dibungkus KARTU sendiri
  (CARD 0,65, isi inset 8px) + lazy fetch thumb baris antrean
  (akar ♪ baris 2-7 di 0.1.52: thumb cuma di-fetch buat lagu Home
  cap 24). (7) KOREKSI 04:39 WIB: screenshot player bar Resona itu
  APK — layout satu baris + nowbar_row_layout yang sempat ditulis
  DIBALIK ke layout desktop dua baris 0.1.49; ikon lirik desktop
  TIDAK diubah (sudah petik dua); dua item screenshot jadi backlog
  APK terpisah android/docs/tampungan-revisi-2026-12-11.md §9.
  Tes lib 101 + core 43 + updater 2 lulus; build gnullvm 4m07s;
  dist-next54 exe SHA f375a13a…502e1 (4.218.368 byte), helper
  9892aba1…703e2, loader sama, update-desktop.json versionCode 54.
  Mock docs/batch54/preview-v0154.png 12/12 cek piksel (6 panel).
  Belum teruji live; RAM masih >80 MB target.
