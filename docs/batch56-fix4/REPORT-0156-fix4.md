# Oasis 0.1.56 — Laporan Fix Batch 4

- **Versi: 0.1.56 (tetap, tidak naik).** `Cargo.toml:3` `version = "0.1.56"`.
- **Metode: VM saja.** Tidak install, tidak publish, tidak SSH ke laptop, tidak sentuh cursor. `antislop active: during (session override).` Receipts, Please mode **KAWAL**: bukti dulu, klaim kemudian.
- **Koordinator memverifikasi independen sebelum lapor** (pola batch 2): tes + build + hash + version resource dijalankan ulang sendiri oleh koordinator; klaim worker yang tidak cocok dikoreksi di §7, bukan diteruskan mentah.
- **Build final (koordinator, sesudah semua worker + 2 edit integrasi):** `target/x86_64-pc-windows-gnullvm/release/Oasis.exe` — **4.329.984 byte**, SHA-256 `f27d5f986f2733ad0d3a363f58c54aebdfc3526efba84697fd04c31a6f4a63ef`. `oasis-updater.exe` ikut ter-build 445.440 byte.
- **Version resource (dibaca koordinator dari biner, bukan dari .rc):** FileVersion **0.1.56.0**, ProductVersion **0.1.56.0** (sig `0xfeef04bd` di offset 4319304).
- **Tes (koordinator, `cargo test --lib --tests`, sesudah semua edit):** lib **121 passed + 1 ignored** (probe live GTX, sudah ignored sebelumnya), helper (oasis-updater) **2 passed**, core **42 passed** — **0 failed**. Baseline batch 3: lib 104+1, helper 2, core 42. Kenaikan lib +17 = 1 peel (A) + 10 peaks (B, `src/peaks.rs`) + 3 header/daftar artis (D) + 3 tooltip (C).
- **Warning build:** 4 warning, semuanya pre-existing (bukan dari edit batch 4): `Duration` tak terpakai di `oasis-updater.rs`, pola unreachable `src/romanize.rs`, parentheses `src/app/mod.rs`, assignment tak terpakai `src/app/actions.rs`, dead `search_pill_w` / `Action::SearchPill`.
- **Nomor baris di laporan ini = tree akhir pasca-integrasi** (pasca-`cargo fmt`, lihat §6). Jangan pakai nomor baris laporan batch 1–3 sebagai anchor lagi.

## Ringkas per item

| # | Item | Status |
|---|------|--------|
| A | Efek slide nyingkap / peel | ✅ Geometri terbukti (unit test + mock piksel); rasa live belum terbukti |
| B | Peaks streaming progresif | ✅ Tap + cache + fallback terbukti (unit test + simulasi); live streaming belum terbukti |
| C | AGENTS.md basi, audit tooltip, glyph → Lucide | ✅ Selesai; 2 tooltip artis diselesaikan koordinator di integrasi |
| D | Link header "Lihat artis" + halaman daftar | ✅ Wiring + geometri terbukti; render live belum terbukti |

## 1 — ITEM A: efek slide nyingkap / peel

### Audit dulu (bukan bikin dari nol)

Video referensi `7e5b1e4…46b.mp4`, strip "New albums for you", frame tengah-drag vs diam: kartu tepi cuma menyempit **lebar** (celah ~60px), **tinggi semua kartu sama**, gap tetap, judul terpotong di tepi. **Drift desktop:** 3 strip kotak Home memakai ScrollCraft 0.1.54 (skala seragam 0,82 + turun 12px di tepi) — itu mengecilkan tinggi juga dan cover ikut mengecil (di-scale), bertentangan dengan APK v6 + spek §10. Yang sudah benar dan dipertahankan: width reveal via axis clip strip, fade alpha 0,45→1,0, parallax cover ±16, snap 300ms easeOutCubic, drag per piksel, wheel kontinu, chevron — semua penggerak mengubah satu nilai scroll yang sama. Tidak ada baris "Mix" terpisah di desktop Home — strip Mix di video = strip lagu pertama (`draw_song_strip` id 1000).

### Perubahan

- `src/lib.rs:976` — `peel_rects()` baru (murni): kembalian (rect kartu, rect cover, lebar kelihatan, alpha). Rect kartu = rect layout penuh (tidak di-scale, tidak turun); cover selebar kartu penuh + shift parallax (terungkap, bukan gepeng).
- `src/lib.rs:1918` — tes unit `peel_rects_lebar_tepi_vs_tengah_tinggi_gap_tetap_cover_clip`: tengah penuh (vis 180, alpha 1,0); setengah keluar kiri (rect tetap 180×180, vis 90, alpha 0,725, cover tetap 180px + shift −12); celah kanan 20px; di luar (vis 0, alpha 0,45); gap tetap 192px.
- `src/app/draw.rs` — ScrollCraft dicabut, diganti `peel_rects`, di 3 situs: `draw_song_strip` (semua strip lagu Home: grid pertama, quick picks, seksi lagu), strip playlist HomeSec, strip kategori Browse (`draw_category_card` dipanggil dengan rect layout penuh; label + hit ikut rect penuh). Card/cover/teks/gradasi di rect layout penuh; hit tetap selebar kartu penuh.
- Sengaja TIDAK diubah: avatar artis lingkaran (scrollcraft tetap — diameter mengecil itu benar per APK v24); album artis halaman detail (scrollcraft tetap — di luar cakupan; drift yang sama, dicatat); chips mood/filter, baris lirik, halaman detail vertikal, `draw_seek_style`, tooltip/glyph lirik/antrean, `AGENTS.md`.

### Bukti (dilihat koordinator)

- `mock-fix4-peel.png` (8 panel SEBELUM vs SESUDAH × scroll 0/60/120/192, rumus sama dengan `lib.rs`): SEBELUM kartu tepi mengecil dua dimensi + turun; SESUDAH kartu tepi tinggi penuh 180, hanya lebar menyempit dari tepi, cover tetap 180 + shift parallax. Cek piksel mock: PASS 4/4 (`run-mock-fix4.log`).
- Wine before/after (`wine-fix4-peel-before.png` vs `wine-fix4-peel-after.png`): keduanya empty state yang sama ("Mata airnya lagi kering", error native-tls −2146762480), layout identik, tidak ada regresi, tidak crash. **Strip tidak tampil di Wine — efek peel tidak bisa dibuktikan dari Wine.**
- Tes peel lolos eksplisit di suite akhir (lib 121).

### Yang belum terbukti

Efek peel di konten Home asli (drag langsung di strip lagu/playlist/kategori, klik chevron, wheel) dan rasa animasi snap 300ms di mata — butuh laptop Mr Wan.

## 2 — ITEM B: peaks streaming progresif

### Akar (terkonfirmasi di kode)

`compute_peaks` hanya file lokal; stream YouTube tidak pernah dihitung. Jalur decode stream: `Cmd::PlayStream` → `HttpRangeReader` → `rodio::Decoder` → `player.append(src)`. Decoder adalah `rodio::Source` (Item f32) dan `Player::try_seek` memanggil try_seek sumber terluar — jadi tap bisa dipasang tanpa mengubah jalur decode. `Player::stop()` cuma set flag (rodio 0.23), tidak drop sumber.

### Perubahan

- `src/peaks.rs` (BARU, lib): `SharedPeaks` (sums/counts mentah + seq, normalisasi bagi max sejauh ini, bucket kosong = 0.0), `PeaksAccum` (RMS 160 bucket, satu matematika dengan `compute_peaks` lokal), `TapDriver` (flush tiap 8192 sampel ~85 ms; flush akhir pas decoder habis/seek/drop), cache `wave-cache.json` di samping settings.json (pola `translate.rs`, LRU 24, kunci `yt:<video_id>`), `has_data()`. 10 unit test.
- `src/lib.rs`: `pub mod peaks;`.
- `src/app/engine.rs`: `EngineState.peaks: Arc<Mutex<SharedPeaks>>`; `Cmd::PlayStream.peaks_seed`; `PeaksTap<S>` (~70 baris, murni forward next/try_seek/span/channels/rate/duration + Drop flush) membungkus decoder HANYA buat stream; `cur_peaks` + `save_stream_peaks()` dipanggil di PlayLocal/PlayStream/Stop/drop-sink (tap lama ter-flush pas Player lama di-drop di `fresh_player`). Seek/crossfade/output device tidak disentuh.
- `src/app/actions.rs`: `play_current_at` muat cache + set `self.peaks` + stash seed; `StreamReady` teruskan seed ke engine; `tick` menelan `snap.peaks` kalau seq berubah (stream saja; lokal tetap via `Msg::Peaks`); `compute_peaks` direfactor pakai `PeaksAccum` (matematika identik).
- `src/app/mod.rs`: field `peaks_seed`, `last_peaks_seq` + init.
- `src/app/draw.rs:2356` — `draw_seek_style`: fallback (lihat bawah).

### Keputusan fallback (peaks kosong)

**Semua gaya waveform (1/2/3) jatuh ke Garis solid (style 0) kalau peaks kosong** (belum ada data PCM terukur). Alasan: garis titik-titik 72 batang 2px dan pita 0.04 sama-sama menyiratkan gelombang yang tidak ada datanya; Garis solid adalah representasi netral "belum ada data", konsisten dengan gaya 0 yang sudah ada. Begitu SATU bucket saja terisi data nyata, waveform tampil (bucket belum ter-decode tetap datar redup: 2px di gaya 1/2, 0.04 di gaya 3 — sesuai APK v15). Preview menu tidak ikut fallback (itu contoh berlabel, bukan data). Diputuskan di kode via `oasis::peaks::has_data()`, dites unit (`fallback_peaks_kosong`, `src/peaks.rs:463`).

### Bukti (dilihat koordinator)

- 10 tes peaks baru lolos di suite akhir: tanpa-data datar; akumulasi progresif (8 dtk → 80/160 bucket, sisanya 0); seek melompat (gap kosong di tengah); seed cache lanjut mengisi; flush berkala + akhir; seek pindah bucket; seq; tolak durasi tak dikenal; fallback kosong; cache roundtrip + LRU.
- `cargo check --target x86_64-pc-windows-gnullvm` lolos (hanya warning pra-ada).
- Simulasi PIL (`mock-fix4-peaks.py`, rumus SAMA persis dengan `draw_seek_style`, warna theme 0, rasio 0:32/4:49; peaks progresif = RMS NYATA dari PCM sintetis 48 kHz, 40/160 bucket): `wine-fix4-peaks-sim-fallback.png` — SEBELUM batang 2px vs SESUDAH Garis solid + zoom 3x (koordinator lihat langsung); `wine-fix4-peaks-sim-progressive.png` — gaya 1/3: waveform nyata 25% kiri, datar redup kanan. Nama pakai prefix `wine-fix4-peaks-*` dengan `-sim-` karena ini simulasi PIL, BUKAN screenshot Wine.
- Kode fallback + tap diverifikasi koordinator lewat grep (`PeaksTap`/`SharedPeaks` di `engine.rs`, `has_data()` di `draw.rs:2356`, `wave-cache.json` di `peaks.rs`).

### Yang belum terbukti (butuh laptop + lagu streaming nyata)

Peaks progresif live (tap terisi bertahap, `wave-cache.json` terbentuk + dipakai ulang, seek tidak merusak bucket, auto-recover lanjut dari cache); timeline live gaya Gelombang/Garis-garis/Gelombang mengalir menampilkan gelombang nyata; tidak ada regresi playback (seek/crossfade/pindah output) — tap cuma meneruskan, tapi belum dibuktikan dengan audio nyata.

## 3 — ITEM C: AGENTS.md, audit tooltip, glyph → Lucide

### Perubahan

- `AGENTS.md:9` — aturan hidup "Ikon Phosphor asli (assets/icons)…" → **"Ikon Lucide asli (assets/icons)…"**. Semua penyebutan Phosphor/Lucide lain di-grep dan dibiarkan sebagai sejarah (batch 18–22, APK v3, APK v5, 0.1.42 repeat-once, 0.1.52 menu). `scripts/make-repeat-one-icon.py` dicatat mati (mask `icon-repeat-once.alpha` sudah tidak ada; Lucide `repeat-1` menggantikannya di 0.1.56) — tidak diubah.
- `src/lib.rs:598` — helper murni baru `tooltip_place(hit_top, hit_bottom, tip_w, mouse_x, win_w, win_h, titlebar_h) -> (x, y, below)`: tinggi tooltip 24px, x tengah-mouse dijepit 4px dari tepi window; di atas hit `y = hit_top - titlebar_h - 32`; kalau `y < titlebar_h + 32` (masuk titlebar + 32px zona header) → balik ke bawah `y = hit_bottom + 8` kalau muat (`y+24 <= win_h - 4`), kalau tidak muat balik ke atas dijepit `y >= 4`. 3 unit test baru (`lib.rs:2091, 2108, 2131`).
- `src/app/draw.rs:10457-10463` — `draw_tooltip` sekarang memanggil `oasis::tooltip_place(...)` dengan `self.w/self.h/TITLEBAR_H`.
- `src/app/draw.rs:4092` — tooltip `Action::HomeCard` "Lihat isi playlist" → `None` (strip satu baris di bawah judul section; pola batch 3).
- Mask baru (generator `scripts/make-lucide-view-icons.py:310,314`; sumber verbatim lucide-react v0.469.0 `chevron-up` `m18 15-6-6-6 6`, `chevron-down` `m6 9 6 6 6-6`): `assets/icons/icon-chevron-up.alpha` + `assets/icons/icon-chevron-down.alpha` (9216 B, bbox `(20, 32, 57, 33)`); terdaftar di `icon_mask` (`mod.rs:1156-1157`) dan `icon_bbox` (`mod.rs:1225-1226`).
- Glyph teks → ikon Lucide di `draw.rs` (grep koordinator sesudah edit: **nol** `"\u{25be}"`, `"\u{25b8}"`, `"↑"`, `"↓"` tersisa): lirik prev/next `↑`/`↓` → `chevron-up`/`chevron-down` 18 INK 0.95; toggle ciut/expand antrean `▸`/`▾` → `chevron-right`/`chevron-down` 18 TURQ; Settings Theme/Timeline/Quality `▾` → `chevron-down` 16 TURQ; pill Terjemahan `▾` → `chevron-down` 16 TURQ; dropdown Mode tampilan fullscreen `▾` → `chevron-down` 16 TURQ. `chev_down` geometris (segitiga terisi, bukan glyph font) tetap dipakai detail-view dropdown — bukan tofu, tidak diubah.

### Audit tooltip — daftar + verdict

Kriteria: tooltip yang menimpa **teks header/judul persisten** = cacat; yang menutupi baris/kartu/input biasa sejenis = perilaku tooltip standar, dipertahankan.

**FLIP ke bawah (sekarang `tooltip_place`):** rail toggle "Ciutkan rail" · back/forward "Kembali"/"Maju" (di bawah masih bisa menyentuh ~10px atas sapaan Home di scroll 0 — minor tercatat) · gear "Pengaturan" · strip NP "Tampilkan Now Playing" · tombol hide NP "Sembunyikan Now Playing" · divider rail/NP · Home search box "Cari (Ctrl+K)", tombol cari "Cari", dropdown "Tampilan daftar" · Jelajah "Cari" · "Buka folder"/"Tambah file" · dropdown List/Card detail/library "Tampilan daftar" · ikon "Cari lirik manual" · pill "Terjemahan lirik" · search lirik "Cari di lirik (Ctrl+F)", clear, prev "Hasil sebelumnya", next "Hasil berikutnya" · dropdown "Mode tampilan" fullscreen · tombol X fullscreen "Keluar fullscreen (Esc)" · tombol "Tutup" mini player.

**TETAP di atas:** rail Search · baris recent rail "Putar lagu ini" · "Playlist baru / impor playlist" · drag-handle playlist · dropdown Settings · Liked Songs/Downloads · grid kartu playlist YT + baris playlist lokal "Lihat isi playlist" (multi-baris; hanya baris pertama bisa menyentuh header) · baris album/artis library · pill "Open queue" · header antrean (tutup/hapus) · baris antrean/drag/hapus · baris lirik "Lompat ke baris ini" · kontrol like/add/share NP · semua kontrol player bar, transport fullscreen, dan mini player.

**DIHAPUS:** Home playlist-card strip "Lihat isi playlist" (satu baris di bawah judul; semua kartu menimpa judul — pola batch 3).

### Bukti (dilihat koordinator)

- `wine-fix4-small-lyrics-272.png` dilihat koordinator langsung: header lirik 272 "Lirik" terlihat, ikon cari manual, pill "Mati" + chevron-down, tombol prev/next **chevron-up/down Lucide tajam, bukan kotak tofu**; sapaan "Good morning" tanpa nama (fix batch 2 bertahan); transport bar outline stroke Lucide.
- 10 screenshot Wine prefix `wine-fix4-small-*.png`: `tooltip-gear.png` ("Pengaturan" di bawah titlebar, flip terbukti), `tooltip-search.png` ("Cari" di bawah baris cari), `lyrics-tooltip-prev.png` ("Hasil sebelumnya" di bawah tombol prev), `lyrics-340.png`, `settings.png`, `fullscreen.png`, `queue-expanded.png`, `base-1312.png`, `base-1000.png`.
- Catatan: tooltip di-render di bawah transform konten +40y (`draw.rs` `M32: TITLEBAR_H`, `draw_tooltip` dipanggil sebelum reset identity). Posisi layar = rect + 40; logika flip dihitung dalam koordinat hit yang sama seperti rumus lama, jadi verdict tetap benar.
- **Temuan: toggle antrean itu dead branch di Option B saat ini** — `draw_np_queue` hanya dipanggil saat `expanded = true`, sedangkan toggle hanya digambar `if !expanded`. Penggantian chevron-nya sudah benar di kode, tapi kontrolnya **tidak pernah tampil** — dibuktikan screenshot `queue-expanded.png`. `Action::QueueCollapse` masih ada di `actions.rs` tapi tidak terjangkau lewat jalur ini. Jangan klaim toggle itu terverifikasi visual.

### Yang belum terbukti live

Perilaku di laptop (render font/mask nyata, RAM, klik nyata); tooltip yang hanya dihitung dari geometri (bukan di-hover di Wine) kecuali gear, search Home, dan prev lirik yang di-screenshot; Quality dropdown Settings (di bawah lipatan; pola kode identik dengan Theme/Timeline yang sudah terbukti); toggle antrean tidak bisa diverifikasi visual sampai ada state yang menampilkannya.

## 4 — ITEM D: link header "Lihat artis" + halaman daftar

### Penyelidikan (sebelum bangun)

Klik lingkaran = `Action::ArtistCard(i)` (`src/app/actions.rs:2733`) → `home_artists.get(i)` → `open_artist_by_name(name)`. **Nama saja, tanpa browse ID**: `open_artist_by_name` cari dulu browseId lewat `artist_search`, baru `artist_page`, lalu `nav.push(Route::Artist)`. `home_artists: Vec<String>` saja (maks 8 nama via `top_artists_by_score(items, 8)`), tanpa thumbnail/browse ID. Jadi daftar = tepat isi `home_artists`, tanpa data karangan. Baris daftar memakai `ArtistCard(i)` yang **sama persis** seperti lingkaran.

### Perubahan

- `src/lib.rs:763` — `artists_header_rects(x, w, y, title_w, link_w)` (murni, dites unit): judul kiri di `x+PAD`, link kanan nempel `x+w-PAD`, judul dijepit di `link_left - GAP` (teks DirectWrite ter-clip rect-nya, jadi judul panjang tidak bisa menimpa link). Tinggi baris 32. Tes: `lib.rs:2060` (konten 832 = window 1312, dan 1440 = window 1920; gap ≥ 12, link nempel tepi kanan isi), `lib.rs:2080` (judul 700px tetap dijepit, link utuh).
- `src/nav.rs:30,47` — `Route::AllArtists` (unit, tanpa payload: daftar dibaca live dari `home_artists`), label `"Semua artis"`; +1 unit test history (`nav.rs:190`: push AllArtists, klik ulang tidak dobel, back = Home, forward = daftar).
- `src/app/mod.rs:436` — `Action::AllArtists`; `:1050,1842` field `all_artists_open: bool` + init `false`.
- `src/app/actions.rs:255,298` — `apply_route`: reset flag di semua rute + arm `Route::AllArtists` (tab Home, flag true; back/forward membuka lagi daftarnya); `:2733` `Action::AllArtists`: flag true, `list_scroll = 0`, `nav.push(Route::AllArtists)`; `:1462,1595` `TabHome` + fallback `DetailBack` membersihkan flag.
- `src/app/draw.rs:3978` — header seksi artis: lebar judul/link **diukur runtime** (`text_w`, f15b/f13b), rect dari `artists_header_rects`; judul tetap ink, link teks turquoise + underline 1px pas hover, `hit(link_r, Action::AllArtists, None)` — tooltip None sengaja (tooltip di atas hit adalah akar tabrakan batch 3). Tinggi total Home tidak berubah (header tetap 36px).
- `src/app/draw.rs:2256` — `draw_main`: `all_artists_open` → `draw_all_artists` (sesudah cek `artist_page`/`artist_loading`, supaya klik baris tetap tampilkan loading halaman artis).
- `src/app/draw.rs:4566` — `draw_all_artists`: back pill "Kembali" (`arrow-left`, `DetailBack`, pola `draw_artist`), judul "Semua artis", subjudul `"{n} artis rekomendasi"` (hitungan nyata), baris `ROW_H` 56 pola baris artis Library (lingkaran r20 + inisial turquoise + nama f13b), klik baris = `ArtistCard(i)`, tooltip "Buka halaman artis" (lihat §5: koordinator ubah jadi None di integrasi). Tanpa hitungan lagu per artis (datanya tidak ada). Empty state jujur kalau `home_artists` kosong.
- Catatan: `src/nav.rs` berstatus untracked di git (`??`) — file itu sudah dibuat worker sebelumnya dan belum pernah di-commit.

### Bukti

- Unit test hijau di suite akhir (3 tes D: 2 geometri header + 1 history nav).
- `cargo check --target x86_64-pc-windows-gnullvm` bersih (hanya 4 warning pra-ada).
- Wine (`wine-fix4-artists-home-wine.png`): app jalan dan render; Home empty state "Mata airnya lagi kering" (native-tls −2146762480). Strip artis + link memang tidak tampil di Wine.
- Simulasi PIL (dilabeli jelas di dalam gambar, rumus sama dengan kode + token theme 0 + data sintetis Tulus/Hindia/Nadin Amizah): `wine-fix4-artists-header-sim.png` (gap 540px di konten 832; lebar teks DejaVu, bukan Segoe UI), `wine-fix4-artists-list-sim.png` (halaman daftar).

### Yang belum terbukti live

Header + halaman daftar belum pernah terlihat di render nyata (Wine maupun laptop): di Wine, `draw_home` early-return empty state saat `home_sections` kosong, sebelum `home_artists` dihitung — seeding playlist "Lagu Disukai" pun tidak bisa memunculkan strip di Wine. Lebar teks runtime (`text_w` Segoe UI di Windows) belum diukur live — fungsi geometri menerima lebar terukur sebagai input, dan test memakai batas-atas longgar; kalau Segoe UI nyata lebih lebar pun judul tetap dijepit (test judul 700px). Klik link → daftar → klik baris → halaman artis belum diklik live di mana pun; perlu verifikasi di laptop sesudah install.

## 5 — Edit integrasi koordinator (di luar 4 worker)

1. **Tooltip `Action::ArtistAlbum` → `None`** (`draw.rs`, strip album artis): hit `y+44..y+204`, tooltip 32px di atas hit mendarat di `y+12..y+36`, menimpa header "Albums" (`y..y+32`) — strip satu baris, pola batch 3. Temuan ini dicatat worker C sebagai "area worker D, mohon diteruskan" — D sudah selesai saat catatan itu tiba, jadi koordinator yang mengeksekusinya.
2. **Tooltip baris daftar `draw_all_artists` → `None`** (`draw.rs:4641`): baris pertama di `list_top = 144`, tooltip-nya mendarat `~112..136`, menimpa subjudul `"{n} artis rekomendasi"` (`110..130`). Alasan sama.
- Kedua edit masuk build final + suite akhir di atas (lib 121 tetap hijau sesudah edit).

## 6 — INSIDEN: `cargo fmt` memformat ulang seluruh `src/` (~05:13 WIB)

Worker A menjalankan `cargo fmt -- src/app/draw.rs` bermaksud cek format satu file; perintah itu ternyata memformat semua file `.rs` di `src/` (mtime serentak 22:13:17 UTC). `draw.rs` 6031 → ~10475 baris, `lib.rs` 1782 → ~2057 baris (sesudah fmt + semua edit batch 4). Perubahan whitespace-only (rustfmt default): tes tetap hijau, build Windows OK — tapi diff vs HEAD membengkak dan **nomor baris laporan batch 1–3 tidak lagi berlaku sebagai anchor**. Pemulihan dicoba worker A dan gagal: scan 1843 blob git (`git fsck --lost-found`) — tidak ada blob berisi `draw.rs` versi kerja; tidak ada backup file di VM; `cargo fmt` tidak reversibel. "Un-format" heuristik tidak dicoba (hasil takkan sama persis dan berisiko merusak kode). Tree saat ini = hasil fmt + edit batch 4, semua fungsional. Semua worker batch 4 sudah diperingatkan dan bekerja di atas tree terformat. **Jangan jalankan `cargo fmt` tanpa `--check` + daftar file eksplisit di repo ini.**

## 7 — Koreksi koordinator atas klaim worker (jangan pakai angka lama)

- **Hash exe gnu worker B SALAH:** dilaporkan `acfa716c…` (4.318.208 B); file di disk saat diperiksa koordinator `c18295ac…` (4.322.304 B) — kemungkinan ter-build ulang sesudah ia mengukur. Hash yang berlaku = build final koordinator di atas (`f27d5f98…`, 4.329.984 B, gnullvm).
- **"Linker gnullvm tidak ada" (worker B) SALAH:** `x86_64-w64-mingw32-clang` ada di `~/workspace/.tools/llvm-mingw/bin/`; build gagal di env worker B karena PATH tidak memuatnya. Koordinator + worker A/C/D semua build gnullvm dengan `PATH += ~/workspace/.tools/llvm-mingw/bin`. `.cargo/config.toml` repo hanya mengatur linker target gnu (`x86_64-w64-mingw32-gcc`).
- **"Wine tidak tersedia" (worker B) SALAH sebagian:** `/usr/bin/wine` ada; `wine --version` mengeluh wine32/multiarch belum aktif, tapi Wine64 + Xvfb jalan — worker A/C/D semuanya menghasilkan screenshot Wine (Xvfb :96–:99). Klaim itu kemungkinan dari container/env berbeda.
- **Hitungan tes:** worker B melaporkan lib 115 (10 tes peaks di `peaks.rs` — terverifikasi 10 `#[test]`), worker A melaporkan lib 118 di akhir gilirannya, worker D dan C masing-masing melaporkan lib 121 di akhir gilirannya (keduanya benar pada waktunya — D +3, lalu C +3 sesudahnya, dengan tumpang-tindih jam build). **Angka akhir yang dijamin koordinator: lib 121 + 1 ignored, helper 2, core 42, 0 failed** (dijalankan ulang koordinator sesudah semua edit).
- **Hash build per-worker bukan final:** A `a112a99d…`, C `391e3f40…` (keduanya 4.329.984 B, isi berbeda karena dikompilasi di titik berbeda) — keduanya kedaluwarsa; yang berlaku hanya `f27d5f98…` di atas.

## File yang diubah (batch 4, vs tree kerja batch 3)

- `src/lib.rs` — `peel_rects` + tes (A), `tooltip_place` + 3 tes (C), `artists_header_rects` + 2 tes (D), `pub mod peaks` (B).
- `src/peaks.rs` (BARU) — `SharedPeaks`, `PeaksAccum`, `TapDriver`, cache `wave-cache.json`, `has_data()`, 10 tes (B).
- `src/app/draw.rs` — peel di 3 situs strip (A), fallback peaks-kosong di `draw_seek_style` (B), `draw_tooltip` pakai `tooltip_place` + hapus tooltip "Lihat isi playlist" + glyph → chevron (C), header artis + `draw_all_artists` (D), hapus tooltip `ArtistAlbum` + baris daftar artis (koordinator).
- `src/app/engine.rs` — `PeaksTap`, `peaks_seed`, `cur_peaks`/`save_stream_peaks` (B).
- `src/app/actions.rs` — muat cache peaks + seed + `tick` (B); `Route::AllArtists` + `Action::AllArtists` (D).
- `src/app/mod.rs` — `peaks_seed`/`last_peaks_seq` (B); `Action::AllArtists`, `all_artists_open` (D); `icon_mask`/`icon_bbox` chevron-up/down (C).
- `src/nav.rs` — `Route::AllArtists` + tes history (D; file untracked).
- `src/app/smtc.rs` dan file `src/` lain — hanya whitespace dari insiden `cargo fmt` (§6).
- `AGENTS.md:9` — "Ikon Phosphor asli" → "Ikon Lucide asli" (C).
- `scripts/make-lucide-view-icons.py` — generator `chevron-up`/`chevron-down` (C).
- `assets/icons/` — 2 mask baru `icon-chevron-up.alpha`, `icon-chevron-down.alpha` (C).
- `docs/batch56-fix4/` — laporan ini + 24 file bukti (lihat bawah).

## File bukti di `docs/batch56-fix4/`

- Laporan ini: `REPORT-0156-fix4.md`
- Peel (A): `mock-fix4-peel.py`, `mock-fix4-peel.png`, `wine-fix4-peel-before.png`, `wine-fix4-peel-after.png`, `run-fix4.log`, `run-mock-fix4.log`
- Peaks (B): `mock-fix4-peaks.py`, `wine-fix4-peaks-sim-fallback.png`, `wine-fix4-peaks-sim-progressive.png`, `wine-fix4-peaks-run.log`
- Artis (D): `wine-fix4-artists-home-wine.png`, `wine-fix4-artists-header-sim.png`, `wine-fix4-artists-list-sim.png`
- Kecil (C): `wine-fix4-small-base-1312.png`, `wine-fix4-small-base-1000.png`, `wine-fix4-small-tooltip-gear.png`, `wine-fix4-small-tooltip-search.png`, `wine-fix4-small-lyrics-tooltip-prev.png`, `wine-fix4-small-lyrics-272.png`, `wine-fix4-small-lyrics-340.png`, `wine-fix4-small-settings.png`, `wine-fix4-small-fullscreen.png`, `wine-fix4-small-queue-expanded.png`

## Yang belum terbukti / wajib verifikasi live di laptop

- Efek peel di konten Home asli (drag strip lagu/playlist/kategori, chevron, wheel) + rasa snap 300ms.
- Peaks progresif live (tap terisi bertahap, `wave-cache.json` terbentuk + dipakai ulang, seek tidak merusak bucket); timeline live gaya 1/2/3 menampilkan gelombang nyata; tidak ada regresi playback.
- Header "Lihat artis" + halaman "Semua artis" + klik baris → halaman artis; lebar teks Segoe UI runtime.
- Tooltip flip di hover nyata (hanya gear/search Home/prev lirik yang di-screenshot di Wine); toggle antrean tidak bisa diverifikasi visual sampai ada state yang menampilkannya (dead branch Option B).
- RAM pas muter lagu, S1/S2/S3, dan instalasi — bukan cakupan batch ini.

## Langkah berikut (bukan bagian tugas ini)

Fresh install exe hash `f27d5f98…` via Main Chat (atau `lap.sh` — per update `TOOLS.md` 05:45 WIB SSH kini jalan dari side chat juga lewat `lap.sh`; direct port 22 tetap ter-block) + verifikasi live di laptop sesuai daftar di atas. Jangan publish release tanpa ACC Mr Wan. Exe + `WebView2Loader.dll` + `libunwind.dll` + `oasis-updater.exe` (445.440 B, ter-build 22:54) wajib satu paket seperti install 0.1.56 sebelumnya.

## Antislop delivery gate

- Klaim geometri didukung unit test + pengukuran piksel/mock (bukan asersi).
- Klaim ikon didukung mask file + audit verbatim Lucide + screenshot Wine.
- Klaim peaks didukung tap di jalur decode nyata + unit test akumulasi progresif + simulasi rumus identik — bukan pola karangan.
- Yang tidak bisa dibuktikan di Wine ditulis TIDAK TERBUKTI, bukan diklaim selesai.
- Tidak ada redesign: semua perubahan mengikuti spek §6/§8/§9/§10/§11 dan revisi Mr Wan (98/2).
- Tidak ada foto/ikon/data yang dikarang: §7 batch 3 (artis tanpa foto) tetap berlaku; daftar artis = `home_artists` yang sudah ada.
