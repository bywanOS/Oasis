# REPORT — Fix Batch 2 Oasis 0.1.56 (revisi Mr Wan 04:23–04:24 WIB)

- **Versi:** 0.1.56 (tetap, tidak naik)
- **Repo:** `~/workspace/music-player-bywan` (working tree, tidak ada commit baru)
- **Tanggal:** 2026-12-16 ~04:25–04:35 WIB
- **Metode:** VM saja. `cargo test` + exe Windows di Wine (Xvfb :99, window 1312×801, klik XTest beneran).
  **Tidak ada install/publish, tidak ada SSH laptop, tidak ada sentuhan cursor.**
- **Acuan:** `~/workspace/proactivity/oasis-home-fix-0156.md` §8 (revisi 04:23–04:24 WIB) + §6 (aturan
  tab chevron expand — sudah dikerjakan, tidak diutak-atik), `docs/batch56-fix1/REPORT-0156-fix1.md`
  + `run-fix1.log` (harness dipakai ulang: build gnullvm, screenshot Wine, xdotool resize).
- **antislop active: DURING (session override).** Arah desain dari Mr Wan (98/2), ikon tetap Lucide asli,
  tidak ada redesign, tidak ada klaim tanpa bukti.

## Ringkasan verdict

| # | Fix | Verdict |
|---|---|---|
| 1 | Pill chevron scroll setinggi penuh card, SEMUA strip | ✅ COCOK (geometri unit test eksak + audit 5/5 call site; piksel Wine TIDAK terukur — lihat §4) |
| 2 | Version resource 0.1.56.0 | ✅ TERBUKTI (dibaca dari exe hasil build, signature `0xFEEF04BD`) |
| 3 | Sapaan mode tamu tanpa nama "Alwan" | ✅ TERBUKTI (screenshot Wine before/after + unit test) |

## 1. FIX 1 — Pill chevron scroll setinggi penuh card

### Audit strip (semua `StripKind`, semua pemakaian `slide_pill` di `src/`)

Grep `slide_pill` di `src/` menemukan tepat **5 call site** `draw_slide_pill`, semuanya lewat
`slide_pill_rect` — tidak ada strip lain yang pakai mekanisme pill sendiri. Hero carousel tidak punya
pill slide (dots + drag + auto-slide saja, terbukti dari grep kosong). Quick picks mode Card dan
"Disematkan" memakai `draw_song_strip` yang sama (id 1001/1002), jadi ikut tertutup.

| # | Strip (call site) | Tinggi kartu/strip penuh | `strip_h` sebelum | `strip_h` sesudah | Pill sebelum | Pill sesudah |
|---|---|---|---|---|---|---|
| 1 | Song strip — Mix lagu, Quick picks Card, Disematkan, seksi lagu (`draw_song_strip`, draw.rs:1270-1271) | `card_w` (cover full-bleed, judul/artis overlay di dalam cover) | `card_w` | `card_w` (tidak berubah) | 40×80, tengah | **40 × `card_w` penuh** |
| 2 | Recommended artists (`draw_artist_strip`, draw.rs:1350-1351) | 112 (lingkaran 84 + nama 28) | `d` = 84 | **`card_h` = 112** | 40×80, tengah | **40 × 112 penuh** |
| 3 | Strip playlist seksi Home (`draw.rs:2829-2830`) | `card_h` = `card_w` (cover kotak + teks fade di dalam) | `card_h` | `card_h` (tidak berubah) | 40×80, tengah | **40 × `card_h` penuh** |
| 4 | Album halaman artis (`draw.rs:3071-3072`) | 160 (cover 120 + label 40 di bawah cover; `strip_r` y+44..y+204) | 120.0 | **160.0** | 40×80, tengah | **40 × 160 penuh** |
| 5 | Kategori Browse (`draw.rs:4381-4382`) | `category_card_h(card)` = cover + label 28 | `card` | **`category_card_h(card)`** | 40×80, tengah | **40 × (cover+28) penuh** |

Dua call site sudah melewatkan tinggi penuh (no. 1 dan 3) — yang berubah di sana hanya rumus di dalam
`slide_pill_rect`, bukan argumennya. Tiga call site melewatkan tinggi cover saja (no. 2, 4, 5) dan
sudah diperbaiki ke tinggi kartu penuh termasuk label di bawah cover. Aturan lama "tengah terhadap
cover, bukan cover+label" (komentar 0.1.48 di ArtistAlbums) sudah dicabut dan diganti komentar baru.

### Perubahan kode

- `src/lib.rs:522-530` — doc comment `SLIDE_PILL_W` diperbarui (riwayat 36×72 → 48×96 → 40×80 →
  full-height 0.1.56); **`SLIDE_PILL_H` (80.0) DIHAPUS** (grep sesudah edit: nol pemakaian tersisa).
- `src/lib.rs:542-566` — `slide_pill_rect`: `y0 = strip_top`, `y1 = strip_top + strip_h`
  (dulu `y0 = strip_top + (strip_h - 80) / 2`, tinggi 80). Lebar tetap 40. Doc comment baru menegaskan
  `strip_h` wajib tinggi penuh kartu/strip.
- `src/app/draw.rs:744-751, 756-772` — doc comment + komentar `draw_slide_pill` diperbarui
  (bukan 40×80 lagi, tinggi dari `r`). **Ikon tidak diubah** (Lucide chevron-left/right 28px, tetap di
  tengah vertikal pill); **radius 24.0 tidak diubah** (D2D meng-clamp ke setengah lebar 40 → 20 efektif).
- `src/app/draw.rs:1350-1351` — artist strip: `d` → `card_h` (112).
- `src/app/draw.rs:3065-3072` — ArtistAlbums: `120.0` → `160.0`, top tetap `y + 44.0`.
- `src/app/draw.rs:4375-4382` — BrowseCat: `card` → `oasis::category_card_h(card)`.
- **TIDAK DISENTUH:** `np_tab_strip` / `rail_tab_strip` (`src/lib.rs:417-429`) dan gambar chevron
  tab di `draw.rs:506, 5308, 5337` — masih setinggi penuh panel/rail seperti verifikasi fix batch 1,
  tesnya (`tab_strip_setinggi_penuh_bukan_pill`) tetap lolos di suite yang sama.

### Tes

- Tes lama `slide_pill_nempel_tepi_strip_tengah_vertikal` diganti `slide_pill_setinggi_penuh_strip`
  (`src/lib.rs:1143`): asersi baru — pill top == strip_top, bottom == strip_top+strip_h, lebar 40,
  untuk tinggi strip 180, 160 (album), 112 (artis), 208 (kategori cover 180 + label 28).
- Hasil: `cargo test --lib --tests` → **lib 101 passed + 1 ignored, helper 2 passed, core 42 passed —
  0 failed** (baseline sebelum fix: lib 100 + 1 ignored, helper 2, core 42 — naik 1 karena tes sapaan
  baru, lihat §3; tes pill yang diganti tetap 1 tes). Kedua tes baru dijalankan terpisah dan lolos:
  `slide_pill_setinggi_penuh_strip ... ok`, `sapaan_tamu_tanpa_nama_login_pakai_nama_depan ... ok`.

## 2. FIX 2 — Version resource 0.1.56.0

- `assets/oasis.rc:7-8`: `FILEVERSION 0,1,55,0` → `0,1,56,0`, `PRODUCTVERSION 0,1,55,0` → `0,1,56,0`.
  Tidak ada string versi lain yang diubah; `Cargo.toml` sudah 0.1.56.
- **Bukti (dibaca dari exe, bukan dari .rc):** parser `/tmp/vercheck.py` — cari kunci UTF-16
  `VS_VERSION_INFO`, lalu baca `VS_FIXEDFILEINFO` (signature `0xFEEF04BD`, `wValueLength` 52),
  `FileVersionMS/LS` + `ProductVersionMS/LS`.
  - Exe SEBELUM fix (hash `e6ec4e26…`, kontrol): `FileVersion: 0.1.55.0`, `ProductVersion: 0.1.55.0`
    — bug terkonfirmasi di exe lama dengan parser yang sama.
  - Exe SESUDAH fix (hash `39c0bdae…`): **`FileVersion: 0.1.56.0`, `ProductVersion: 0.1.56.0`**,
    `sig=0xfeef04bd`, `wLength=500`, `wValueLength=52`.
  - Catatan: `wrestool`/`pefile` tidak ada di VM (sudah dicek); pencarian mentah signature gagal di
    percobaan pertama karena pola byte salah ketik (`bd04efbe` vs benar `bd04effe` = LE `0xFEEF04BD`) —
    parser final memakai kunci `VS_VERSION_INFO` + assert signature, jadi tidak bergantung pada tebakan
    offset.

## 3. FIX 3 — Sapaan mode tamu tanpa nama "Alwan"

- Penyebab (terkonfirmasi): `src/app/draw.rs` lama — fallback tamu di-hardcode `"Alwan"` (2 kemunculan
  `"Alwan"` di seluruh `src/`, keduanya di baris itu). Sesudah fix, grep `"Alwan"` di `src/` hanya
  tersisa data uji di unit test (`"Alwan Faiq"` sebagai input nama akun) — bukan fallback.
- Perubahan:
  - `src/lib.rs:574-584` — helper murni baru `greeting_first_name(account_name: Option<&str>) ->
    Option<String>`: `None`/kosong/hanya-spasi → `None` (tamu); login → `Some(nama depan)`.
    Tidak ada lagi fallback ke nama karangan.
  - `src/app/draw.rs:2207-2225` — sapaan memakai helper: tamu → `"{greet}"` saja, login →
    `"{greet}, {nama depan}"`. Komentar basi "tamu = Alwan" diperbarui. Subtitle `home_mode`
    ("Rekomendasi umum · mode tamu — login buat yang personal") **tidak diubah**.
- Tes: `sapaan_tamu_tanpa_nama_login_pakai_nama_depan` (`src/lib.rs:1177`) — `None` → `None`,
  `""` → `None`, `"   "` → `None`, `"Alwan Faiq"` → `Some("Alwan")`, `"Bywan"` → `Some("Bywan")`. Lolos.
- **Bukti visual Wine** (1312×801, settings segar = mode tamu):
  - Sebelum: `wine-fix2-s1-before.png` + crop `wine-fix2-greeting-before.png` — **"Good evening, Alwan"**,
    subtitle sudah benar.
  - Sesudah: `wine-fix2-s1-after.png` + crop `wine-fix2-greeting-after.png` — **"Good evening"** saja,
    subtitle tidak berubah.
  - Mode login TIDAK terverifikasi visual di Wine (harness tidak bisa mensimulasikan auth) — mode login
    terbukti lewat jalur kode + unit test saja (jujur, lihat "Belum terbukti").

## 4. Exe baru

- Build: `cargo build --release --target x86_64-pc-windows-gnullvm`
  (PATH + `~/.cargo/bin` + `~/workspace/.tools/llvm-mingw/bin`, sama seperti fix batch 1).
- `target/x86_64-pc-windows-gnullvm/release/Oasis.exe` — **4.275.200 byte**,
  SHA-256 **`39c0bdaebea0e8b1115c0f26c1600ccb13c4adff78a0ed94c67c0c0007428f84`**
  (sebelum: 4.275.712 byte, `e6ec4e263e3c5c5987ddaa663b13f9a91b51e86325fb4d381f0b2ad528e9cb3e`).
- Versi Cargo tetap 0.1.56. Warning build: 4 warning bin (pra-ada, termasuk `unused import Duration`
  di `oasis-updater.rs` yang sudah dicatat di fix batch 1) — tidak ada warning baru dari fix ini.
- Catatan distribusi (dari fix batch 1, masih berlaku): exe `target/` mentah butuh `WebView2Loader.dll`
  + `libunwind.dll` di samping exe (keduanya sudah ada di `~/.wine/drive_c/windows/system32/` buat
  bukti Wine); paket rilis wajib membundel keduanya.

## 5. Screenshot Wine

Semua 1312×801, Xvfb :99, settings segar tiap run, jendela dipindah ke (0,0) + resize sesudah klik
Restore (metodologi fix batch 1). Log: `run-fix2.log`.

| File | Isi |
|---|---|
| `wine-fix2-s1-before.png` | S1 sebelum fix: "Good evening, Alwan", Home empty state |
| `wine-fix2-greeting-before.png` | Crop sapaan sebelum (diperbesar 2×) |
| `wine-fix2-s1-after.png` | S1 sesudah fix: "Good evening", subtitle sama |
| `wine-fix2-greeting-after.png` | Crop sapaan sesudah (diperbesar 2×) |

## 6. Belum terbukti (jujur)

- **Tinggi pill per strip dari piksel TIDAK terukur di Wine.** Home tidak ke-load konten asli di Wine
  (tanpa Schannel/TLS → empty state "Mata airnya lagi kering", sama seperti fix batch 1) — tidak satu
  pun strip (Mix lagu, artis, album, kategori) tampil, jadi tidak ada pill yang bisa diukur dari
  piksel sebelum/sesudah. Bukti FIX 1 adalah: (a) unit test geometri eksak `slide_pill_rect` untuk
  keempat bentuk tinggi strip (180/160/112/208), (b) audit kode 5/5 call site yang membuktikan
  `strip_h` yang dilewatkan = tinggi penuh strip (`strip_r`) di tiap situs. **Tampilan pill
  setinggi card di layar laptop + klik geser kiri/kanan tiap strip masih wajib verifikasi live.**
- **Mode login** (sapaan "{greet}, {nama depan akun}") hanya lewat jalur kode + unit test — tidak ada
  screenshot login di Wine.
- **Radius pill 24.0** tidak diubah karena D2D meng-clamp ke setengah lebar; tampilan sudut pill
  setinggi penuh (mis. 160–200px) belum dilihat di piksel — kalau di laptop ternyata aneh, itu
  temuan baru, bukan regresi (radius sama seperti sebelum fix).
- **Konten Home asli, klik live di laptop, RAM** — tidak terbukti di Wine (sama seperti fix batch 1).
  Tidak ada klaim "persis mock".

## 7. Antislop Delivery Gate (ringkas, mode DURING)

- R-35 PASS: build release jalan, `cargo test` hijau (101+2+42), exe baru dijalankan di Wine dan
  di-screenshot sebelum/sesudah; tidak ada klaim tanpa bukti jalan.
- R-36/R-17/R-18 PASS: tidak ada angka, testimoni, atau klaim performa yang dikarang; semua angka di
  laporan ini dari tool (`cargo test`, `sha256sum`, parser version resource, screenshot).
- R-37 PASS: arah dari desain Mr Wan (§8 revisi 04:23–04:24 WIB) + aturan 98/2; bukan hasil tanpa arah.
- R-04 PASS: ikon tetap Lucide asli (`chevron-left`/`chevron-right` 28px), tidak ada ikon digambar ulang.
- R-26 PASS: tidak ada kontrol baru yang mati — pill tetap memanggil `Action::StripLeft/Right` yang
  sama, sapaan hanya mengubah teks.

## Yang masih perlu verifikasi laptop (fresh install via Main Chat)

1. Tampilan pill setinggi penuh card di tiap strip (Mix lagu, Quick picks Card, Disematkan, Recommended
   artists, strip playlist seksi, Album artis, kategori Browse) + klik geser kiri/kanan.
2. Sapaan mode login ("Good evening, {nama depan akun}") dengan akun asli.
3. Version resource 0.1.56.0 di exe terinstall (klik kanan → Properties → Details) + RAM jujur.
4. Sisa verifikasi fix batch 1 yang masih terbuka (isi Home, klik list-plus, dsb).
