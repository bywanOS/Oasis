# Oasis 0.1.56 — Laporan Fix Batch 3

- **Versi: 0.1.56 (tetap, tidak naik).** `Cargo.toml:3` `version = "0.1.56"`.
- **Metode: VM saja.** Tidak install, tidak publish, tidak SSH ke laptop, tidak sentuh cursor. `antislop active: during (session override).` Receipts, Please mode **KAWAL**: bukti dulu, klaim kemudian.
- **Build final:** `target/x86_64-pc-windows-gnullvm/release/Oasis.exe` — **4.294.144 byte**, SHA-256 `b568c1953fcd8153d0b5c8734cc4757e3a714470d3275e45be3ce40aed9a8ef2`.
- **Tes:** baseline lib **101 passed + 1 ignored**, helper **2 passed**, core **42 passed** → final lib **104 passed + 1 ignored**, helper **2 passed**, core **42 passed**, 0 failed. Tiga tes lib baru (tab strip, header lirik, baris cari lirik) + tes mask transport diperbarui.
- **Warning build:** hanya yang sudah ada sebelum batch 3 (unreachable pattern `src/romanize.rs`; parentheses `src/app/mod.rs:2304`; unused assignment `src/app/actions.rs:1152`; dead `search_pill_w` / `Action::SearchPill`). Bukan dari edit batch 3.
- **Working tree sudah kotor sebelum tugas ini** (banyak file Android/dokumen berubah di luar batch 3) — jangan anggap semua `git diff` sebagai batch 3. Yang diverifikasi sebagai batch 3: file di bawah + 9 mask berubah + 2 mask baru, dibuktikan lewat `icons-before.sha256` (hash 43 mask asli sebelum regenerasi).

## Ringkas per item

| # | Item | Status |
|---|------|--------|
| 1 | Gap strip tepi (tab NP + tab rail) | ✅ Diperbaiki; geometri DIP unit-test eksak; piksel Wine terukur (lihat catatan ±3px) |
| 2 | Audit ikon player bar + gear + hero | ✅ Transport kini Lucide stroke; temuan `_rect` pause diperbaiki; bukti piksel before/after |
| 3 | Hero "Tidak tertarik" eye-off | ✅ Terpasang; Wine tidak bisa menampilkan hero |
| 4a | "Lihat artis" menabrak "Recommended artists" | ✅ Akar: tooltip, bukan link; tooltip dibuang; sengaja TIDAK dibuat link header |
| 4b | Spacing header panel lirik | ✅ Helper layout + fallback ikon-only; Wine 272 + 340 terukur |
| 5 | Menu titik-tiga duplikat | ✅ Tinggal 3 baris; tinggi 148px; aksi bar tetap jalan |
| 6 | Gagang drag grip-vertical | ✅ Mask + kode; tidak ada bukti baris antrean di Wine |
| 7 | Foto artis rekomendasi | ❌ **Tidak diperbaiki — data tidak ada** (jujur, lihat §7) |
| 8 | "‹ Kembali" → arrow-left + "Kembali" | ✅ Queue + 4 pill navigasi; bukti Wine |

## Catatan pengukuran Wine (berlaku untuk SEMUA angka piksel di laporan ini)

Wine merasterisasi dengan offset ±3px terhadap geometri DIP aplikasi, sementara **ukuran** tetap eksak. Bukti:

- Jendela diminta 1312×801 lewat xdotool, Wine memberi outer 1318×807 di (-3,-3); app menyimpan `window: {x:-3, y:-3, w:1318, h:807}` di `settings.json` Wine.
- Tab NP lebar terukur **22px** (teori 22), menu **241×149px** (teori 240×148), panel nowbar kiri/kanan **8..1304** (teori 8..1304) — ukuran eksak, posisi bergeser ±3px.
- Akibatnya gap yang terukur di Wine adalah **13px (NP, 1312), 14px (NP, 1920), 19px (rail)** vs **16px teori DIP**. Nilai DIP-lah yang dijamin unit test; angka piksel final tetap butuh verifikasi live di laptop. Yang TIDAK diragukan secara visual: tab tidak lagi flush — ada celah jelas antara strip dan tepi panel (bandingkan fix batch 1 yang flush).

## 1 — Gap strip tepi (PAD 16)

### Verifikasi akar (bukan slide pill)

Kolom di dua crop Mr Wan adalah **tab strip**, bukan slide pill:

- `image-306cce8d.png` (60×674): kolom solid warna CARD di x≈48–59, terpotong tepi crop.
- `image-c14b9857.png` (61×672): kolom solid CARD x≈19–40, lebar tepat 22px.
- Tab strip digambar CARD alpha 0,92 setinggi penuh panel; slide pill warnanya nyaris hitam (`color(0.02, 0.05, 0.07, alpha)`) dan hanya setinggi strip/kartu. Jadi `slide_pill_rect` **sengaja TIDAK diubah** — mengubahnya akan meregress fix batch 2 (§8: pill setinggi kartu tetap berlaku).

Cacat sebelum perbaikan:

- Tab NP: `(w-30, 8, w-8, bottom)` — tepi kanan persis = tepi kanan panel konten (`w-8`) → flush.
- Tab rail ciut: strip 65..87 sementara panel konten mulai x=80 → tumpang 7px.
- Tab rail hidden: strip 8..30 sementara panel konten mulai x=16 → tumpang 14px, sisa ~2px ke konten pertama (x=32).

### Perubahan

- `src/lib.rs:429` — konstanta baru `TAB_STRIP_PAD = 16.0` (= token PAD di `src/app/mod.rs`).
- `src/lib.rs:421` — `np_tab_strip(w, ch, nowbar_h)` kini `(w-46, 8, w-24, ch-nowbar_h-16)`. Di 1312×801: `(1266, 8, 1288, 661)`; di 1920×1080: `(1874, 8, 1896, 940)`. Lebar tetap 22, tinggi tetap setinggi penuh panel. Gap ke tepi panel (`w-8`) tepat PAD 16.
- `src/lib.rs:441` — `rail_tab_strip` kontraknya berubah dari tengah divider `rcx` menjadi `content_left` (`main_x`): `(content_left-16-22, top, content_left-16, bottom)`. Rail ciut (`main_x=80`): `(42, top, 64, bottom)`; rail hidden (`main_x=46`): `(8, top, 30, bottom)`. Gap ke panel konten tepat PAD 16.
- `src/app/draw.rs` — `main_x` kini mengkhususkan rail hidden: `8+22+16 = 46`; `draw_dividers` menerima `main_x`; call site tab rail memakai `rail_tab_strip(main_x, …)`; chevron ciut kini di tengah strip itu sendiri, bukan tengah divider lama.

Trade-off jujur: saat NP hidden, tab NP kini menumpang area kanan panel konten selebar 22px (analog dengan overlay slide pill yang sudah diterima), tapi tepi kanannya inset PAD dari tepi panel, bukan flush. Lebar konten tidak dikecilkan.

### Bukti

- Tes `tab_strip_setinggi_penuh_bukan_pill` (`src/lib.rs:1435`) menegaskan NP di 1312 + 1920, rail ciut `(42, 8, 64, 661)`, rail hidden `(8, 8, 30, 661)`, lebar 22, tinggi 653, gap PAD eksak.
- Wine 1312 (`wine-fix3-s2.png`, `wine-fix3-tab-right.png`): kolom CARD **x 1269..1290** (teori DIP 1266..1288, +3 artefak), chevron `<` di x 1276..1283; panel kanan tepi 1304 → **gap terukur 13px**.
- Wine 1312 rail ciut (`wine-fix3-s3.png`, `wine-fix3-tab-left.png`): kolom CARD **x 39..60** (teori 42..64, −3 artefak), chevron `>` di x 46..53; panel konten mulai 80 → **gap terukur 19px**.
- Wine 1920 (`wine-fix3-1920-np-hidden.png`, `wine-fix3-1920-tab-right.png`): kolom CARD **x 1877..1898** (teori 1874..1896, +3 artefak); tepi panel kanan rect 1913 (piksel terakhir 1912) → **gap terukur 14px**.
- Klik tab berfungsi: `wine-fix3-rail-reopen.png` (rail terbuka lagi) dan `wine-fix3-np-reopen.png` (NP terbuka lagi).

## 2 — Audit ikon player bar + gear + hero

### Akar: transport bukan Phosphor, bukan gambar tangan — tapi mask "filled"

Semua ikon lewat `icon_btn`/`pill_btn` → `icon()` → `icon_mask(name)` → `assets/icons/icon-<nama>.alpha` (`src/app/mod.rs:985`). Generator lama sengaja merender play/pause/skip-back/skip-forward sebagai bentuk **isi penuh** (aturan lama "mock + APK v5 transport filled solid"), sementara shuffle/list-music/quote/volume/settings sudah stroke Lucide. Lucide `createLucideIcon` merender `fill="none"` stroke-width 2 — jadi transport lama memang tidak konsisten.

### Perubahan generator (`scripts/make-lucide-view-icons.py`)

- `play`: polygon isi → path stroke `M6 3 20 12 6 21Z`.
- `pause`: dua `rect-fill` → dua `rect` stroke `(14,4,4,16,rx1)` + `(6,4,4,16,rx1)`.
- `skip-back`: polygon isi → path stroke `M19 20 9 12 19 4Z` + garis `(5,19)-(5,5)`.
- `skip-forward`: polygon isi → path stroke `M5 4 15 12 5 20Z` + garis `(19,5)-(19,19)`.
- Baru: `eye-off`, `grip-vertical` (lihat §3, §6).
- Header/komentar: aturan filled-transport APK v5 **dibatalkan** untuk desktop atas koreksi Mr Wan 04:35 WIB. `heart-fill` tetap isi penuh — itu STATE disukai, bukan gaya dasar.

### Koreksi `_rect` (ditemukan saat audit contact sheet — penting)

Regenerasi pertama ternyata membuat mask **pause tetap SOLID**: baris piksel y=48 menunjukkan run tinta (24,40) tanpa slit. Penyebab: `PIL.ImageDraw.rounded_rectangle(outline=…, width=…)` menggambar outline **ke dalam** box; rect 4 unit lebar + stroke 2 unit dari tiap sisi = tertutup penuh.

Perbaikan `_rect` (pola sama seperti `_circle` yang sudah benar): box diperluas `STROKE/2` (= 1 unit) di tiap sisi, radius luar `rx+1` unit — sehingga outline dalam box persis menutup path−1..path+1, yaitu stroke tengah Lucide yang sebenarnya.

Dampak regenerasi ulang (dibandingkan `docs/batch56-fix3/icons-before.sha256`, hash 43 mask asli):

- **9 mask berubah** vs asli: play, pause, skip-back, skip-forward, layout-list, view-card, panel-collapse, panel-right-close, picture-in-picture-2.
- **34 mask identik** byte-per-byte.
- **2 mask baru:** eye-off, grip-vertical.
- Slit pause kini terukur: run tinta (20,27),(36,44) per bar di y=48; piksel slit (32,48)=0, (64,48)=0.

### Bbox (`--check` generator, alpha>40) + `icon_bbox` (`src/app/mod.rs:1072-1111`)

| Ikon | Bbox (x,y,w,h) | Gaya |
|---|---|---|
| play | (20, 8, 65, 81) | stroke |
| pause | (20, 12, 57, 73) | stroke (slit hollow) |
| skip-back | (16, 12, 65, 73) | stroke |
| skip-forward | (16, 12, 65, 73) | stroke |
| shuffle | (4, 4, 89, 89) | stroke |
| list-music | (8, 20, 81, 57) | stroke |
| quote | (8, 8, 81, 81) | stroke |
| volume-2 | (4, 11, 88, 74) | stroke |
| settings | (7, 4, 82, 89) | stroke |
| heart-outline | (4, 8, 89, 81) | stroke |
| heart-fill | — | fill (state disukai) |
| eye-off | (3, 4, 90, 89) | stroke |
| grip-vertical | (28, 12, 41, 73) | stroke |
| arrow-left | (16, 16, 65, 65) | stroke |
| layout-list / view-card / panel-collapse / panel-right-close | (8, 8, 81, 81) | stroke |
| picture-in-picture-2 | (4, 12, 89, 73) | stroke |

Sumber Lucide dibaca verbatim dari `~/workspace/ts-spaces/bywan-design/node_modules/lucide-react/dist/esm/icons/` (v0.469.0) — hanya dibaca sebagai referensi; proyek itu tidak dibangun/diubah. Geometri verbatim terverifikasi untuk play, pause, skip-back, skip-forward, shuffle, list-music, quote, volume-2 (termasuk kedua gelombang), settings (path + lingkaran `(12,12,r3)`), heart, eye-off, grip-vertical.

Gear titlebar sudah memakai `"settings"` nominal 20px (`src/app/draw.rs`) — sudah benar stroke Lucide, tidak diubah. Hero Play/Shuffle sudah memakai `"play"`/`"shuffle"` — ikut menjadi stroke lewat regenerasi mask. Tidak ditemukan play/pause/skip gambar tangan; `DrawLine` di titlebar adalah glyph chrome min/max/close, bukan transport.

### Bukti

- Tes `lucide_mask_transport_stroke_bukan_isi_penuh` (`src/lib.rs:1502`): membaca file mask via `include_bytes!` (karena `src/app/mod.rs` `#[cfg(windows)]`); menegaskan ukuran 9216 byte, bbox di atas, piksel tengah (48,48) kosong untuk play/skip-back/skip-forward, slit pause kosong di (32,48) dan (64,48), dan tengah `heart-fill` tetap penuh.
- **Before/after piksel bottom bar:**
  - Lama (`docs/batch56-fix1/wine-fix1-bottombar.png`): pusat segitiga play (830..835, 101) = tinta terang (244,238,230) — isi penuh.
  - Baru (`wine-fix3-bottombar.png` dan `wine-fix3-final-bottombar.png`, binary final): pusat segitiga play (138,53) dan (140,53) = PANEL (4,20,27) — **hollow**; tepi kanan (142,53) = tinta (244,238,230). Ink play hanya outline: bbox tinta x 127..144, y 42..65.
  - `wine-fix3-bottombar.png` (tampilan): skip-back/play/skip-forward kini outline, konsisten dengan shuffle/list-music/quote/speaker.
- `masks-fix3-contact.png`: 12 mask diperbesar (play, pause, skip-back, skip-forward, eye-off, grip-vertical, shuffle, list-music, quote, volume-2, settings, arrow-left) — semuanya outline stroke; pause kini jelas berlubang (slit gelap di tiap bar).
- Pause saat playback tidak bisa di-screenshot di Wine (tidak ada trek yang diputar) — bukti pause adalah mask + unit test, bukan piksel runtime.

## 3 — Hero "Tidak tertarik": eye-off

- Lucide `eye-off` ditambahkan ke generator dari 4 path verbatim lucide-react v0.469.0 (`M10.733 5.076…`, `M14.084 14.158…`, `M17.479 17.499…`, `m2 2 20 20`); mask `assets/icons/icon-eye-off.alpha` dibuat; bbox (3, 4, 90, 89); terdaftar di `icon_mask` (`src/app/mod.rs:1038`) dan `icon_bbox` (`src/app/mod.rs:1110`).
- `src/app/draw.rs:2557-2563`: hero pill berubah `pill_w(false, …)` → `pill_w(true, "Tidak tertarik")` dan `pill_btn(…, None, …)` → `pill_btn(…, Some("eye-off"), "Tidak tertarik", …)` — ukuran/optik ikon sama seperti pill Play/Shuffle di sebelahnya.
- Guard yang ada tetap: pill hanya digambar bila `notint.right < cov.left - 8.0`; karena pill kini 26px lebih lebar, ia bisa tersembunyi di state hero sempit, sama seperti pill lain.
- **Tidak terbukti piksel di Wine** (konten Home/hero tidak ke-load tanpa Schannel/TLS). Bukti: mask + wiring + unit test. Verifikasi live di laptop tetap diperlukan.

## 4a — "Lihat artis" menabrak "Recommended artists"

### Akar: tooltip, bukan link

Di kode **tidak ada link header "Lihat artis"**. Yang bertabrakan adalah **tooltip hover** dari hit kartu artis:

- Hit strip artis dulu memakai tooltip `Some("Lihat artis")`; `draw_tooltip` menggambar tooltip 32px di atas hit.
- Strip artis persis di bawah header 36px "Recommended artists" → kotak tooltip mendarat tepat di baris judul dan menutup awal "Recommended artists" ("Lihat artis mended artists").
- Bug yang sama ada di hit nama artis hero: tooltip "Lihat artis" di atas nama artis akan menimpa judul hero di atasnya.

### Perubahan (`src/app/draw.rs`)

- `draw.rs:1350-1359` (kartu artis): tooltip hit `Some("Lihat artis")` → `None`. Klik tetap buka halaman artis.
- `draw.rs:2533-2540` (nama artis hero): tooltip `Some("Lihat artis")` → `None`. Klik tetap buka halaman artis.
- **Penyimpangan sengaja dari pointer awal tugas** ("judul kiri + link kanan"): tidak ada link header yang dibuat, karena tidak ada tujuan "semua artis" — tiap artis dibuka dari lingkarannya sendiri. Membuat link tanpa tujuan adalah mengarang UI.
- Catatan: "Lihat artis" yang masih ada di `draw.rs:3794` adalah **baris menu konteks trek** (`TrackArtist`, ikon music) — menu yang sah, bukan tooltip yang bertabrakan.
- Tooltip lain seperti "Lihat isi playlist" mungkin punya masalah penempatan sistemik yang sama di atas header strip, tapi di luar cakupan batch ini — dicatat sebagai follow-up, bukan pekerjaan selesai.
- **Tidak terbukti piksel di Wine** (strip artis tidak ke-load). Bukti: geometri kode + penghapusan satu-satunya elemen yang bertabrakan. Verifikasi hover live di laptop tetap diperlukan.

## 4b — Spacing header panel lirik

### Cacat lama (terverifikasi)

Lebar panel lirik: NP terbuka **272px**, overlay saat NP hidden **340px**.

- Baris 1: judul "Lirik" kiri + pill "Cari lirik manual" + pill bahasa ("Mati") kanan. Lebar runtime tipikal: judul ≈34, pill manual ≈182, pill bahasa ≈76 → total ≈340. Di 272, pill manual mulai sekitar x−21 relatif panel (menjorok keluar tepi kiri); rect judul terbalik (kanan < kiri) sehingga — karena `text()` memakai `D2D1_DRAW_TEXT_OPTIONS_CLIP` — judul "Lirik" bisa hilang total. Di 340 kondisinya borderline, tergantung metrik font runtime.
- Baris 2: kotak cari + jumlah hasil + tombol prev/next; gap jumlah→tombol **0**, kotak→jumlah 4, kedua tombol 32px saling menempel.

### Perubahan

Helper murni baru `src/lib.rs:463-540`:

- `LyricsHeader` + `lyrics_header_layout(w, title_w, manual_w, pill_w)` (`lib.rs:470`): memakai lebar runtime terukur (`text_w`, `pill_w`, `translate_pill_w`). Bila pill "Cari lirik manual" penuh muat tanpa memotong judul → digambar seperti dulu; bila tidak muat → kontrol manual menjadi tombol ikon search 40×40 dengan tooltip "Cari lirik manual". Rect judul dihitung dari helper sehingga tidak bisa terbalik/terpotong pada lebar yang diuji. Pada lebar sintetis realistis (judul 34/manual 182/bahasa 76): lebar 340 → pill penuh pas; 272 → ikon-only; 220 → ikon-only dan judul tetap muat.
- `LyricsSearchRow` + `lyrics_search_row(w)` (`lib.rs:511`): semua gap = GAP 12; lebar jumlah tetap 48; tombol prev/next tetap 32px; tombol terakhir berakhir tepat di `w - PAD`. Geometri relatif: `next_right = w-16`, `next_left = w-48`, `prev_right = w-60`, `prev_left = w-92`, `count_right = w-104`, `count_left = w-152`, `box_right = w-164`. Kotak cari menjadi lebih sempit (terutama di 272), tapi spacing konsisten token dan tidak ada yang tumpang.
- `draw_lyrics` di `src/app/draw.rs` kini memakai kedua helper.
- Tes: `lyrics_header_layout_tidak_pernah_ke_clip` (`lib.rs:1461`), `lyrics_search_row_gap_satu_token` (`lib.rs:1485`).
- Tombol `↑`/`↓` tetap glyph teks — mengubahnya ke Lucide tidak diminta batch ini dan tidak dilakukan.

### Bukti Wine

- 272 (`wine-fix3-lyrics.png`, `wine-fix3-lyrics-header.png`): judul **"Lirik" terlihat** (tidak hilang/terpotong); kontrol manual berupa **tombol ikon search** (magnifier); pill "Mati" terlihat; kotak cari "C…" + tombol prev/next **terpisah jelas**.
- Overlay 340 (`wine-fix3-lyrics-overlay.png`, `wine-fix3-lyrics-overlay-header.png`): pill **"Cari lirik manual" penuh terlihat** (metrik font Wine membuatnya muat di 340); judul + "Mati" + kotak "Cari di lirik…" + prev/next terpisah.
- Ambang pill-penuh vs ikon-only bergantung metrik font runtime — angka Wine tidak boleh diklaim sebagai ambang Windows.
- Catatan Wine: glyph `↑`/`↓` tampil sebagai kotak kosong di Wine (font Wine tidak punya glyph itu); di Windows asli ia tampil sebagai panah. Ini artefak font Wine, bukan cacat kode.

## 5 — Menu titik-tiga: duplikat dihapus

`draw_more_menu` (`src/app/draw.rs:5480-5490`):

- Dihapus: `("plus", "Tambah ke playlist", Action::AddCurrent)` dan `("list-music", "Antrean", Action::QueueToggle)`.
- Tersisa, berurutan: 1) Sleep timer — `moon`, `Action::SleepMenu`; 2) Mini player — `picture-in-picture-2`, `Action::MiniToggle`; 3) Fullscreen — `maximize`, `Action::FullscreenToggle`.
- Tinggi menu otomatis `16 + 3×44 = 148` (dulu 236).
- Aksi player bar tetap utuh: list-plus tetap `Action::AddCurrent`, list-music tetap `Action::QueueToggle` (tidak disentuh).

Bukti Wine (`wine-fix3-menu.png`, `wine-fix3-menu-crop.png`): hanya tiga baris — Sleep timer, Mini player, Fullscreen. Border menu terukur x 1058..1299, y 555..704 = **241×149px** (teori 240×148, +3 offset artefak Wine, ukuran eksak).

## 6 — Gagang drag: Lucide grip-vertical

- Satu-satunya gagang gambar tangan di codebase: baris antrean di `src/app/draw.rs` — dulu dua persegi panjang isi membentuk "=".
- Pointer lama sekitar `draw.rs:5346` hanya komentar divider yang menyebut kata "grip" — tidak ada gagang kedua di sana. `song_row` tidak punya gagang drag.
- Lucide `grip-vertical` ditambahkan ke generator: 6 lingkaran r=1 di `(9,12)`, `(9,5)`, `(9,19)`, `(15,12)`, `(15,5)`, `(15,19)` — verbatim lucide-react v0.469.0. Mask `assets/icons/icon-grip-vertical.alpha` dibuat; bbox (28, 12, 41, 73); terdaftar di `icon_mask` (`src/app/mod.rs:1039`) dan `icon_bbox` (`src/app/mod.rs:1111`).
- `src/app/draw.rs:4806-4811`: dua bar diganti `self.icon("grip-vertical", row.left + 14.0, gy, 20.0, DIM 0.9 alpha)`. Zona hit drag tetap `row.left..row.left+28`, aksi `Action::QueueDrag(i)`. Cover mulai `row.left + 28`, jadi ikon 20px di tengah `+14` tidak menumpang cover.
- **Tidak terbukti piksel di Wine** (antrean kosong tanpa konten nyata → tidak ada baris). Bukti: mask + kode + unit test. Verifikasi baris antrean live di laptop tetap diperlukan.

## 7 — Foto artis rekomendasi: TIDAK ADA DATA (jujur)

Tidak ada perubahan kode. Fakta pipeline Home:

- `home_artists` adalah `Vec<String>` — nama saja.
- `home_artists_ranked` (`src/app/actions.rs`) menurunkan nama secara lokal dari lagu disukai (bobot 3), antrean (bobot 2), lagu rekomendasi Home (bobot 1); mengembalikan maksimal 8 nama, **tanpa browse ID atau URL thumbnail**.
- `parse_home` (`src/innertube.rs`) hanya menyimpan lagu (`musicResponsiveListItemRenderer`) dan playlist (`musicTwoRowItemRenderer`); `parse_playlist_card` eksplisit melewatkan browse ID non-`VL`, termasuk kartu artis `UC`.
- `ArtistPage` punya `cover_url`, tapi hanya sesudah fetch halaman artis per orang — foto itu sudah tampil di halaman artis itu sendiri.

Menampilkan foto asli di Home butuh fitur baru: resolve tiap nama turunan ke browse ID + fetch data/thumbnail artis untuk maksimal 8 artis, dengan biaya jaringan dan mode gagal baru. Itu bukan perubahan fix-batch dan **tidak boleh dipalsukan**. Lingkaran inisial tetap satu-satunya rendering Home yang jujur. Opsi batch mendatang (bila diminta): fetch thumbnail per artis dengan cache + fallback inisial saat gagal — sebut biayanya dulu sebelum dikerjakan.

## 8 — "‹ Kembali" → Lucide arrow-left + "Kembali"

### Pill antrean expand

`src/app/draw.rs:4755-4773`: state expand dulu menggambar teks `"‹ Kembali"` (karakter Unicode). Kini: ikon Lucide `arrow-left` 16px + teks `"Kembali"` (`f12c`), grup ikon + gap 6 + teks terukur di tengah pill 84px yang sudah ada. `"Penuh"` (bukan aksi kembali) tetap teks saja. Rect pill, aksi `Action::QueueExpand`, dan tooltip tidak berubah.

### Empat pill navigasi lain (bukan tiga)

Pointer tugas menyebut tiga `pill_btn(…, "skip-back", "Kembali")`; verifikasi kode menemukan **empat** — `draw_artist`, `draw_detail`, `draw_builder`, `draw_playlist_detail` — semuanya pill kembali navigasi. `skip-back` artinya trek sebelumnya dan bertentangan dengan konvensi back titlebar yang sudah ada (`arrow-left` untuk `NavBack`, §6). Keempatnya diubah `"skip-back"` → `"arrow-left"` (`src/app/draw.rs:2943, 3119, 3430, 3707`). Tidak ada perubahan layout — `pill_w(true, …)` sudah memperhitungkan ikon.

Sengaja TIDAK diubah: toggle ciut/expand antrean `▸`/`▾` (bukan tombol kembali); prev/next lirik `↑`/`↓` (tidak diminta batch ini); kalimat "Kembali ke pencarian lirik otomatis." (bukan tombol).

### Bukti Wine

`wine-fix3-queue-expand.png`, `wine-fix3-queue-header.png`: pill menampilkan **← Kembali** (panah stroke + teks), bukan `‹ Kembali`; ikon trash + X tetap ada; judul "Antrean" di atas, "Queue" + pill di bawah.

## File yang diubah (batch 3)

- `scripts/make-lucide-view-icons.py` — transport stroke; `eye-off` + `grip-vertical` baru; `_rect` stroke tengah; komentar aturan APK v5 dibatalkan.
- `assets/icons/` — 9 mask berubah vs asli (play, pause, skip-back, skip-forward, layout-list, view-card, panel-collapse, panel-right-close, picture-in-picture-2); 2 mask baru (eye-off, grip-vertical); 34 mask identik (bukti `docs/batch56-fix3/icons-before.sha256`).
- `src/app/mod.rs` — `icon_mask` (+2 nama), `icon_bbox` (play/skip/eye-off/grip + 6 entri rect).
- `src/lib.rs` — `TAB_STRIP_PAD`, `np_tab_strip`, `rail_tab_strip`, `LyricsHeader`/`lyrics_header_layout`, `LyricsSearchRow`/`lyrics_search_row`, 3 tes baru + tes mask diperbarui.
- `src/app/draw.rs` — `main_x` hidden, `draw_dividers(main_x)`, call site tab, hero eye-off, tooltip artis dibuang (2 tempat), `draw_lyrics` pakai helper, menu 3 baris, grip antrean, pill "Kembali" (queue + 4 navigasi).
- `docs/batch56-fix3/` — laporan ini, `run-fix3.log`, `icons-before.sha256`, `masks-fix3-contact.png`, 20 screenshot Wine.

## Yang belum terbukti / wajib verifikasi live di laptop

- Hero eye-off (§3), penghapusan tooltip artis (§4a), gagang grip baris antrean (§6): tidak ada piksel Wine — hanya mask/kode/unit test.
- Foto artis (§7): tidak ada data; bukan perbaikan.
- Ambang pill-penuh vs ikon-only header lirik (§4b) bergantung metrik font Windows — Wine hanya membuktikan mekanismenya.
- Angka piksel gap tab (§1): DIP 16px dijamin unit test; Wine mengukur 13–19px karena artefak rasterisasi (±3px) — angka piksel final di laptop.
- Yang tidak disentuh batch ini: RAM, playback nyata, Home asli, sapaan login, instalasi.

## Follow-up (bukan pekerjaan selesai)

- `AGENTS.md` masih menulis "Ikon Phosphor asli" padahal 0.1.56 memakai Lucide — baris basi, tidak diubah diam-diam di batch ini; perbaiki sebagai follow-up.
- Risiko sistemik penempatan tooltip: tooltip strip lain ("Lihat isi playlist" dsb.) digambar 32px di atas hit dan bisa menimpa header di atasnya — audit menyeluruh, bukan tambalan per tooltip.
- `↑`/`↓` lirik dan `▸`/`▾` antrean masih glyph teks — bila mau konsisten Lucide penuh, itu batch tersendiri.

## Antislop delivery gate

- Klaim geometri didukung unit test + pengukuran piksel (bukan asersi).
- Klaim ikon didukung mask file + audit verbatim Lucide + contact sheet + before/after piksel.
- Yang tidak bisa dibuktikan di Wine ditulis TIDAK TERBUKTI, bukan diklaim selesai.
- Tidak ada redesign: semua perubahan mengikuti aturan §6/§8 dan revisi Mr Wan 04:35 WIB (98/2).
- Tidak ada foto/ikon yang dikarang: §7 dilaporkan apa adanya.
