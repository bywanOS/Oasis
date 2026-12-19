# Laporan fix17 — History/Library solid + cover hero/strip ke-load andal

- **Branch:** `fix17-solid-cover` (dari HEAD fix16 `72a119b`), worktree `~/workspace/music-player-bywan-fix17-solid-cover`
- **Tanggal kerja:** 2026-12-20 (sesi VM, pagi WIB)
- **Perintah:** Mr Wan 2026-12-20 06:22 WIB (sesudah cek live fix16 sendiri) + info tambahan 06:50 WIB (kaitan cover dengan investigasi audio yang baru kelar)
- **Status jujur semua item: kode + build jadi, BELUM terbukti live.** Tidak ada screenshot live dari VM. Exe hanya dibangun di worktree, TIDAK di-install, TIDAK di-publish, TIDAK di-push (push fix15+fix16 masih DITAHAN atas perintah Mr Wan 05:28 WIB).
- **Build Windows:** `cargo build --release --target x86_64-pc-windows-gnullvm --bin Oasis` — jadi. Exe **4.488.192 B**, SHA-256 **8005193e3a2575ebfc5f75805105cdd3abf15d6210faaa4ddc04b2fef6b2725e** (di `target/x86_64-pc-windows-gnullvm/release/Oasis.exe`, di worktree saja; diukur sendiri dari file di disk sesudah rebuild terakhir).
- **Tes:** lib **192 lulus, 0 gagal, 1 diabaikan** (dari 188 fix16 → +4 tes baru fix17); core **40 lulus, 0 gagal**.
- **Format:** `rustfmt --check` file yang diubah — kode baru fix17 bersih. Sisa 149 hunk ada di kode LAMA yang tidak disentuh (mis. `innertube.rs`, `artist_thumbs.rs`, `nav.rs`) — drift versi rustfmt yang sudah ada sebelum fix17. `cargo fmt` TIDAK dijalankan (akan mengaduk seluruh repo).
- **Daftar revisi Mr Wan yang dikerjakan (disebut lagi, sesuai permintaan):** (1) ikon aktif History dan Library harus SOLID (menjawab pertanyaan terbuka fix16); (2) cover hero + strip Mix lagu + Quick picks SERING tidak tampil (placeholder not musik), padahal cover Now Playing + player bar muncul. Info tambahan: cover dan audio kemungkinan satu sumber jaringan (investigasi audio 06:49 WIB) — dipertimbangkan di diagnosis Item 2, tapi perbaikan audio sendiri (prefetch dkk) adalah ronde TERPISAH, bukan bagian ronde ini.

---

## Item 1 — History & Library SOLID (keputusan Mr Wan)

**Space dicek dulu:** Space (artifact oasis-ui, `~/workspace/ts-spaces/oasis-ui/index.html` baris 34–37) merender ikon aktif History/Library sebagai OUTLINE (stroke 2.7/3.1), bukan filled. Mr Wan memutuskan solid — **keputusannya menang atas Space**, tidak meniru Space di item ini.

**Fakta awal:** `draw_sidebar` (`src/app/draw.rs` ~2095) SUDAH memetakan `"history" => "history-solid"`, `"library" => "library-solid"` saat aktif (turq + scale 1.12 dari fix15/16) — tapi mask-nya cuma outline ditebalkan. Jadi pekerjaan ronde ini = bikin mask-nya terisi beneran + lib-chip.

**Apa yang diubah**

- `scripts/make-lucide-view-icons.py` — docstring fix17; `STROKE_W` sekarang cuma `{"history-solid": 2.0}` (= lebar cutout jarum; library-solid tidak pakai stroke lagi); ikon baru/diubah:
  - `history-solid` = cakram terisi `[("disc", 12, 12, 9)]` (pola compass-solid) + cutout jarum `("path", "M12 7v5l4 2")` stroke 2.0. Panah melingkar TIDAK di-cutout (posisinya di luar cakram, cuma bikin coak — didokumentasikan).
  - `library-solid` = 4 batang buku terisi lebar 3,5 unit ikut garis Lucide: rect-fill (2.25,4,3.5,16,0), (6.25,8,3.5,12,0), (10.25,6,3.5,14,0) + polygon miring `"17.68 5.52 21.68 19.52 18.32 20.48 14.32 6.48"` (garis 16,6→20,20 offset tegak lurus 1,75). Celah antar batang 0,5 unit.
  - `download-solid` (baru, lib-chip) = fill-path tray Lucide verbatim `"M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"` + rect-fill (11,3,2,12,1) + polygon `"7 10 12 15 17 10"` (panah digabung ke siluet; panah TIDAK bisa cutout karena di atas tray kosong).
  - `folder-open-solid` (baru, lib-chip) = fill-path path Lucide folder-open verbatim.
- Mask diregenerasi (`python3 scripts/make-lucide-view-icons.py`): **hanya 4 file berubah** — `icon-history-solid.alpha` + `icon-library-solid.alpha` (diubah), `icon-download-solid.alpha` + `icon-folder-open-solid.alpha` (baru). Rasterizer deterministik, tidak ada diff spurious. House/compass-solid tidak berubah.
- `src/app/mod.rs` — `icon_mask` +2 entri (download-solid, folder-open-solid) + komentar fix17; `icon_bbox` history/library diperbarui +2 entri baru.
- `src/app/draw.rs` — komentar stale di nav solid diperbarui (fix17, keputusan Mr Wan menang atas Space); baris lib-chip: `mask` = heart-fill/download-solid/folder-open-solid saat aktif, spec hover tetap nama asli (animasi pulse/y+2/goyang ikut spec). Warna ikon tetap gelap di chip tinted, label turq sudah dari dulu.
- `src/lib.rs` — tes lama `fix16_sidebar_solid_mask_terisi_dan_cutout_kosong` diperbarui (bbox baru + asersi terisi/cutout history+library; asersi "outline ditebalkan" lama diganti) + tes baru `fix17_lib_chip_solid_mask_terisi` (bbox + piksel download/folder).

**INTERPRETASI yang wajib dinyatakan eksplisit (supaya bisa dikoreksi):** "Item Library di chip berwarna" diartikan sebagai baris seksi "Your Library" (Liked songs/Downloads/Lokal, chip berwarna 26×26 tint TURQ/PALM/SAND, ikon 15px gelap `on_fill_c(tint)`). Fix17: label turq (sudah ada) + ikon SOLID. Chip bg TIDAK diubah.

**Bukti ukur (bbox alpha>40):** history-solid (12,12,73,73), library-solid (9,16,78,66) [tinggi 66 karena batang miring turun ke y=20,48], download-solid (12,12,73,73), folder-open-solid (8,12,80,69). **Cek piksel (numpy, semua lolos):** library y=48: batang x16/32/48/70=255, celah x24/40/60=0; history cakram (48,20)/(20,48)/(76,48)=255, jarum (48,36)=0; download shaft/kepala/tray=255; folder tengah/tab=255, luar (88,48)=0. ASCII render keempat mask juga dicek visual di terminal — terbaca benar (cakram+slot jarum, 4 batang, tray+panah, folder+tab; folder ada slot horizontal ringan = bukaan folder, wajar di 15px).

---

## Item 2 — Cover hero + strip sering tidak tampil

### Diagnosis akar — terbukti dari kode (bukan tebakan)

**A. Hero + strip lagu TIDAK PERNAH minta cover sendiri.** `draw_song_strip` (Mix lagu, Quick picks, grid, Disematkan, Dengarkan lagi, semua strip seksi) dan hero Home cuma menggambar placeholder not musik pas cache miss — tidak ada `thumb_fetching` insert / fetch. Satu-satunya sumber = batch sekali jalan `fetch_home_thumbs` pas Home dimuat. Sekali fetch gagal/timeout/dipotong/ter-evict = placeholder selamanya sampai Home dimuat ulang. Cover NP/player bar pakai jalur BEDA (`Msg::Cover`, di-fetch tiap ganti lagu + retry) — itu sebabnya NP selalu muncul sementara Home tidak. Ini asimetri intinya.

**B. Batch-nya sendiri memotong item.** `fetch_thumbs_for` `.take(24)` dari semua lagu Home gabungan (53 lagu) → lagu di luar 24 pertama tidak pernah dapat thumb kecil. Daftar cover besar: kartu playlist (49) dimasukkan dulu, hero 5 di BELAKANG, lalu `fetch_thumb_urls` `.take(24)` → cover besar hero TIDAK PERNAH diminta (hero cuma dapat thumb kecil 160). `thumbs_big` cap 15 vs 24 insert per batch → 9 cover besar pertama ter-evict oleh batch-nya sendiri; kartu playlist seksi (`draw.rs` ~5435) juga tidak minta ulang → placeholder permanen.

**C. Batch sekuensial 1 thread.** `fetch_thumb_urls` spawn SATU thread yang fetch 24 URL satu-satu, tiap fetch connect timeout 8 dtk + per-read 20 dtk (`http_agent` di `lib.rs`), retry 1x → satu URL mati bisa menahan antrean ~56 dtk; beberapa URL lambat = batch macet menit-menitan, semua cover di belakangnya placeholder selama itu.

**D. Gagal = permanen buat jalur hero/strip.** `Msg::Thumb` melepas kunci dari `thumb_fetching` pas gagal dan tidak meng-cache kegagalan (bagus buat retry), tapi tidak ada yang retry di jalur hero/strip.

Quick picks "gelap kosong" di screenshot = kartu terpotong viewport (zona label di bawah lipatan), covernya memang placeholder — bukan bug terpisah.

### Seberapa jauh akarnya jaringan vs cache? (bukti kode + bukti investigasi audio)

Investigasi audio (laporan `docs/batch56-fix17/REPORT-audio-stutter-investigasi.md`, 06:49 WIB) membuktikan jaringan ke Google memang sedang bermasalah di jendela waktu yang sama: log `error.log` 06:17:45 + 06:17:50 `stream gagal diambil: ANDROID_VR: LOGIN_REQUIRED (Sign in to confirm you're not a bot)` — `stream_url()` gagal di SEMUA client (VISIONOS → IOS → ANDROID_VR), artinya YouTube sedang bot-wall; lalu 06:22 semua kartu Mix + hero jadi placeholder di screenshot Mr Wan. Latensi terukur dari laptop 06:45 (curl, sekali ukur): youtubei 0,59 dtk, youtube.com 2,41 dtk, google.com 1,69 dtk, i.ytimg.com 0,38 dtk — lambat untuk Google. Cover (`yt3.googleusercontent.com` / `i.ytimg.com`) + stream (`googlevideo.com`) + API (`youtubei.googleapis.com`) semuanya dari Google dan berbagi agent yang sama (`src/lib.rs` `http_agent`, pool idle 4 total / 2 per host).

**Vonis: cache/request (A–D) adalah akar UTAMA, jaringan adalah pemicu/pemberat — bukan dua penjelasan yang bersaing, melainkan dua lapis yang sama-sama harus ditutup.** Alasannya:

1. **Jaringan saja tidak bisa menjelaskan gejala.** Di jaringan yang sama dan waktu yang sama, cover NP/player bar KE-LOAD (jalur `Msg::Cover` + retry), dan `i.ytimg.com` masih bisa dijangkau 0,38 dtk pas 06:45. Kalau CDN-nya mati total, NP juga placeholder. Yang membedakan hanyalah jalurnya: NP minta ulang, Home tidak.
2. **Bot-wall tidak memblokir cover secara langsung.** `LOGIN_REQUIRED` datang dari API player Innertube (`stream_url()`, butuh visitor/auth). Fetch cover adalah GET polos ke CDN — tidak pakai auth Innertube — jadi bot-wall API tidak menutup CDN. Yang bot-wall lakukan ke cover adalah lewat jalur tidak langsung: jaringan lambat → fetch batch (C) macet/timeout → karena tidak ada retry (D), placeholder jadi permanen.
3. **Pool koneksi bersama BUKAN sumber starvation.** Cap `max_idle_connections(4)` / `max_idle_connections_per_host(2)` hanya membatasi koneksi IDLE yang disimpan, bukan jumlah koneksi bersamaan — tidak ada batas konkurensi di config agent. Cover juga beda host dari stream (`yt3`/`i.ytimg` vs `googlevideo.com`), jadi pool per-host tidak bertabrakan. Yang dibagi cover + stream hanyalah jalur jaringan ke Google — dan itu sudah cukup jadi pemberat pas Google lambat.
4. **Karena itu perbaikan harus dua lapis — dan fix17 mengerjakan keduanya:** (i) tutup bug request/cache supaya cover yang ADA benar-benar diminta dan tidak hilang karena eviksi/pemotongan; (ii) bikin jalur itu tahan jaringan lambat/bot-wall: gagal sesaat = retry (bukan permanen), gagal permanen (404/410) = jangan dihantam ulang.

### Perbaikan yang dikerjakan

- `src/lib.rs` — helper murni baru + tes: `home_big_thumb_order(hero, playlists)` (:1852, hero di depan), `THUMB_RETRY_SECS = 10` (:1868), `thumb_retry_due(last_try, now)` (:1873), `thumb_http_not_found(status)` (:1888, 404/410 = cover memang tidak ada; 403/429/5xx = transient).
- `src/app/actions.rs` — `fetch_home_thumbs` pakai `home_big_thumb_order` (hero 5 di depan playlist — take(24) tidak bisa lagi memotong hero); helper baru `request_thumb(key, url, big)` (:5563) — throttle coba-ulang 10 dtk per kunci (tanpa throttle, draw tiap frame = spawn thread tiap frame buat kunci gagal, banjir thread pas offline); `Msg::Thumb` menghapus jadwal throttle pas bitmap sukses (eviksi nanti boleh fetch langsung); `Action::ClearCache` juga membersihkan `thumb_retry_at` + `thumb_dead`.
- `src/app/actions.rs` — **bedakan gagal sesaat vs cover memang tidak ada (info tambahan 06:50 WIB):** `FetchStatus` baru (`Ok`/`NotFound`/`Failed`) + `fetch_bytes_status(url, cap)` — `ureq::Error::StatusCode(404|410)` (ureq 3.6.0, `http_status_as_error` default true, terverifikasi di source registry) = `NotFound`, sisanya = `Failed`; `fetch_bytes` lama jadi wrapper (perilaku buat pemanggil NP/stream tidak berubah). `fetch_thumb_urls` coba ulang 1x HANYA kalau bukan `NotFound` (hemat thread + request pas bot-wall). `Msg::Thumb` membawa `not_found: bool` (definisi di `src/app/mod.rs` :637).
- `src/app/mod.rs` — field baru `thumb_dead: HashSet<String>` (:1297, pola `artist_thumb_dead` yang sudah ada) + init (:2143). `request_thumb` skip kunci mati; `fetch_thumb_urls` juga memfilter kunci mati dari batch; sukses fetch menghapus cap mati (URL yang sama bisa hidup lagi); `load_home` (:953) + `ClearCache` membersihkan `thumb_dead` (Home baru = URL baru).
- `src/app/mod.rs` — field baru `thumb_retry_at: HashMap<String, Instant>` (:1286) + init.
- `src/app/draw.rs` — lazy fetch di 3 situs baru — hero (tier besar 544), `draw_song_strip` (tier kecil 160, sama kayak batch), kartu playlist seksi (tier besar 544) — semua lewat `request_thumb`. Plus 7 situs lama dimigrasi ke `request_thumb` (throttle seragam, nilai key/url/big persis sama): `artist_photo` (~399), strip artis (~3327), kartu Featured (~5254), hero halaman artis (~5675), kartu album (~5891), cover kategori Explore (~8493), baris antrean (~9832). Verifikasi grep: tidak ada lagi `fetch_thumb_urls(vec!` di `draw.rs`; sisa `thumb_fetching` di `actions.rs` cuma Msg::Thumb remove + request_thumb + prune fetch_thumb_urls (legit).
- **Cap cache TIDAK diubah** (thumbs 36, thumbs_big 15 tetap) — eviksi sekarang self-heal lewat lazy fetch. RAM: tidak ada kenaikan cap; bitmap besar 384²×4 ≈ 0,56 MB, kecil 96²×4 ≈ 36 KB; thread transient 1 per cover yang tampil & kosong, maks ~1 per kunci per 10 dtk.
- **Kode audio TIDAK disentuh** (bukan bagian ronde ini): `engine.rs`, `range_reader.rs`, `innertube.rs` `stream_url` tidak ada di diff. Perbaikan audio (prefetch + buffer thread latar, refresh URL di luar jalur audio, logging jeda/underrun) = ronde terpisah, nunggu dia bilang gas.

**Tes baru (`src/lib.rs`):** `fix17_hero_duluan_di_antrean_cover_besar` (49 playlist + 5 hero → hero posisi 0–4, take(24) tetap memuat 5 hero), `fix17_throttle_coba_ulang_cover_10_detik` (None=boleh, 9 dtk=belum, 10 dtk=boleh), `fix17_cover_404_dan_410_mati_sesi_bukan_transient` (404/410 mati, 403/429/500/200 tetap retry).

**Yang masih butuh tes live (tidak bisa dibuktikan di VM):** cover hero + strip muncul sesudah install (terutama pas jaringan lagi lambat — bandingkan dengan perilaku lama: dulu placeholder nempel selamanya, sekarang harus ke-load paling lambat ~10 dtk sesudah jaringan pulih); perilaku pas jaringan putus total (placeholder tetap, tapi tidak ada banjir thread — tidak bisa diukur dari VM); cover kartu yang URL-nya memang 404 (harus tetap placeholder tenang, tanpa retry tiap 10 dtk — hanya bisa dipastikan dengan URL mati sungguhan).

---

## Insiden saat build (dilaporkan jujur)

Build Windows pertama GAGAL di linker: `error: linker 'x86_64-w64-mingw32-clang' not found` (semua crate ter-compile, gagal pas link). Penyebab: toolchain llvm-mingw yang dulu dipakai buat build fix16 sudah tidak ada di VM ini (file di luar `~` hilang pas VM diganti) — `/usr/local/bin/clang` (Ubuntu clang 23) ada tapi tanpa sysroot mingw, jadi link gagal di `-lunwind`.

Perbaikan (setup toolchain, BUKAN ubah repo): llvm-mingw **20261104** UCRT diunduh dari GitHub releases, SHA-256 terverifikasi (`91938040…370926`, 80,2 MB), diekstrak persisten ke `~/workspace/llvm-mingw/` (clang 23.1.5, `x86_64-w64-mingw32-clang` + sysroot `libunwind.a` lengkap), dan symlink `~/.cargo/bin/x86_64-w64-mingw32-clang` diarahkan ke sana supaya build `cargo` polos jalan lagi di semua sesi. Build pertama yang lolos link sempat memakai shim sementara (`libgcc_eh.a` dari mingw-gcc disalin jadi `libunwind.a`, exe 4.497.920 B) — exe itu DIBUANG, lalu rebuild penuh dengan llvm-mingw asli; exe yang dikutip di laporan ini adalah hasil llvm-mingw (4.488.192 B, SHA `8005193e…`). Tidak ada warning BARU dari kode fix17 (4 warning bin semuanya lama: `search_pill_w`/`SearchPill` dll).

---

## File yang berubah (diff vs `72a119b`)

| File | Perubahan |
|---|---|
| `src/lib.rs` | `home_big_thumb_order` + `THUMB_RETRY_SECS`/`thumb_retry_due` + `thumb_http_not_found` + 4 tes baru fix17 (236 baris stat) |
| `src/app/actions.rs` | `request_thumb` + `fetch_bytes_status`/`FetchStatus` + `Msg::Thumb.not_found` + `thumb_dead` + `load_home`/`ClearCache` + `fetch_home_thumbs` hero-duluan (151 baris stat) |
| `src/app/draw.rs` | Lazy fetch hero/strip/kartu playlist + migrasi 7 situs lama ke `request_thumb` + nav solid + lib-chip solid (153 baris stat) |
| `src/app/mod.rs` | `thumb_dead` + `thumb_retry_at`, `Msg::Thumb.not_found`, mask/bbox solid baru (39 baris stat) |
| `scripts/make-lucide-view-icons.py` | Mask solid history/library/download/folder-open + `STROKE_W`/`CUTOUTS` (77 baris stat) |
| `assets/icons/icon-history-solid.alpha`, `icon-library-solid.alpha` | Mask diregenerasi (terisi beneran) |
| `assets/icons/icon-download-solid.alpha`, `icon-folder-open-solid.alpha` | Mask baru (lib-chip) |

Total: 7 file diubah + 2 file baru (mask). `git diff --stat`: 571 insertions, 85 deletions.

## Yang masih butuh Mr Wan (BELUM terbukti live)

1. Lihat langsung di laptop: nav History/Library solid (apakah sudah sesuai yang dia mau) + ikon lib-chip solid (Liked/Downloads/Lokal) + cover hero/strip ke-load (terutama pas jaringan lagi lambat).
2. Putuskan interpretasi lib-chip di atas — kalau yang dia maksud "chip berwarna" itu bukan baris Your Library, bilang mana.
3. Putuskan radius peel 14 vs 16 (masih belum dijawab dari fix16).
4. Push fix15+fix16+fix17 ke GitHub masih DITAHAN — butuh perintah dia sesudah fix17 dikonfirmasi live.
5. Tes live cover (lihat "Yang masih butuh tes live" di Item 2) + kapan audio macet terjadi (buat ronde audio terpisah — sudah ditanya, belum dijawab).
