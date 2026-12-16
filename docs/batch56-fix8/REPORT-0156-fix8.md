# LAPORAN — Oasis 0.1.56 fix batch 8: efek peel/singkap + pill chevron lebih transparan

- Tanggal kerja: 2026-12-17 (verdict Mr Wan 04:00 WIB + revisi tambahan 04:15 WIB)
- Repo/worktree: `~/workspace/music-player-bywan-fix7-w1`, base commit **`71c36bb`** (batch 7)
- Version tetap **0.1.56** (tidak naik). **TIDAK ADA commit** — semua perubahan uncommitted, untuk diverifikasi koordinator.
- Verdict Mr Wan 2026-12-17 04:00 WIB (verbatim): *"kureng cuy, nggk ada efek ketika dislide tuh. paling samping paling mngecil lebarnya stelahnya kecil setelahnya nggk terlalu kecil dan paling kanan yang dislide utuh gtu cuy..."*
- Revisi tambahan Mr Wan 2026-12-17 04:15 WIB (verbatim): *"terus chevron sama pillnya dibuat lebih transparan lagi cuy..."*

## 1. Verifikasi klaim investigasi ke kode (sebelum mengubah apa pun)

Semua klaim yang dipakai sudah dicek ke kode — tidak ada yang ditelan mentah:

| Klaim investigasi | Hasil verifikasi |
|---|---|
| Timer idle 250 ms (`mod.rs:1932`) | **BENAR.** `SetTimer(hwnd, TIMER_TICK, 250, None)` saat init. |
| `strip_anim_start[_dur]` tidak me-re-arm timer (`actions.rs:3745-3761`) | **BENAR.** Cuma isi `strip_anim` + `strip_anim_dur_ms`; tidak ada `SetTimer`/`InvalidateRect`. |
| `tick()` satu-satunya pemanggil animasi, re-arm 16 ms baru di dalam `tick()` (`actions.rs:4098-4118`) | **BENAR.** `tick()` dipanggil dari `WM_TIMER` (`mod.rs:2879-2882`); di dalam `tick()`, `SetTimer(..., 16)` kalau `strip_animating`, dan `InvalidateRect` kalau ada animasi. |
| Pill chevron 40 px, alpha 0,72, di atas strip | **BENAR.** `SLIDE_PILL_W = 40.0`, `slide_pill_alpha(false) = (0.72, 0.90)`, hover `(0.95, 1.0)` (`lib.rs:864-870`, tes `lib.rs:1695`). Pill digambar DI ATAS strip lewat `draw_slide_pill` (`draw.rs:1189`), `slide_pill_rect` nempel tepi tanpa inset. |
| Lantai kartu masuk 48 px (`STRIP_PEEK_W`, `lib.rs:1099`) | **BENAR.** `STRIP_PEEK_W = 48.0`; `strip_card_w(800,4) = 176`, step 188, max 692 (tes batch 7 lolos persis). |
| Mock batch 7: tengah slide #1 = 82 px, #5 = 142 px | **BENAR, terverifikasi ulang.** Hitung ulang dari `strip_anim_pos` + `strip_card_reveal` menghasilkan angka yang sama persis (INVESTIGASI §2.2). |
| Diam asimetris (kiri flush 0, kanan peek 48) | **BENAR.** Snap batch 7 = kelipatan step; di semua rest kiri flush kecuali max scroll. |
| Gradien satu anak tangga (48 → 176 → 176 → 176 → 176) | **BENAR.** `peel_rects` cuma mengiris viewport; kartu kedua dari tepi selalu penuh. |

**Koreksi / catatan atas bahan investigasi:**

1. **`INVESTIGASI.md` terpotong di baris 139** — file berakhir di tengah kalimat §4 ("Notch-not..."); rincian §5+ (akar #3/#4/#5 detail + rekomendasi R1–R6 tertulis) tidak ada di file. Yang dipakai: ringkasan eksekutif + §1–§4 yang lengkap, plus verifikasi mandiri akar #3/#4/#5 ke kode (tabel di atas). Rekomendasi R1/R2/R4/R5 diambil dari brief tugas (yang merujuk investigasi itu).
2. **Angka R4 di brief (rest 94 px, kiri ~82 px, kanan ~142 px) adalah geometri BATCH 7** (card 176, step 188, half-step 94). Sesudah R2 (card 184, step 196), rest yang benar adalah **98 px, kiri 86 px, kanan 114 px** — dihitung ulang dari `strip_card_w`, bukan hardcode. Lihat §3.
3. **Koreksi identifikasi "pill chevron" di revisi 04:15 WIB (penting):** brief menafsirkan yang dimaksud Mr Wan sebagai *"tab chevron … sliver CARD selebar TAB_SLOT_W (22px)"*. Verifikasi ke kode + screenshot live batch 7 (`~/workspace/clipcut-merge-patch/oasis-batch7-home.png`) membuktikan tafsir itu **salah sasaran**:
   - `TAB_SLOT_W = 22.0` (`lib.rs:558`) adalah slot tab **panel Now Playing / rail** (`np_tab_strip`, `rail_tab_strip`) — tab CARD 0.92 + glyph chevron-left 18 px di tepi window (`draw.rs:816-840`), hanya tampil saat panel NP tersembunyi. Di screenshot live batch 7, panel NP TERBUKA, jadi tab ini tidak tampil sama sekali.
   - Yang tampil di tepi kanan strip "Mix lagu" di screenshot itu adalah **slide pill 40 px** (`draw_slide_pill`, bg gelap 0,72 + glyph ">" putih 28 px, setinggi kartu) — itulah "chevron sama pillnya" yang dia lihat dan minta dibuat lebih transparan.
   - **Keputusan: yang diubah HANYA slide pill (40 px).** Tab NP 22 px (CARD 0.92, glyph 0.95) TIDAK disentuh. Kalau ternyata Mr Wan maksudnya tab NP, itu butuh kata dia — dicatat sebagai pertanyaan terbuka (§7). Pill lain ("Tidak tertarik", pill back/forward titlebar, dll.) juga TIDAK disentuh.

## 2. Yang diubah

### R1 — Kick timer saat animasi strip dimulai (prasyarat, wajib)

`src/app/actions.rs` — `strip_anim_start_dur()` (dipakai semua jalur: chevron, wheel, snap lepas-drag, BrowseCat, ArtistAlbums):

- **Lama:** cuma `self.strip_anim = Some(...)` — frame pertama menunggu WM_TIMER berikutnya, 0–250 ms (timer idle 250 ms). Wheel 300 ms/notch worst-case lompat **98,1%** di frame pertama; chevron 600 ms worst-case **28,9%**.
- **Baru:** sesudah `strip_anim` diisi, langsung `SetTimer(self.hwnd, TIMER_TICK, 16, None)` + `InvalidateRect(self.hwnd, None, false)` — pola yang sama kayak hero (tick 16 ms selama animasi, balik 250 ms sesudahnya di `tick()`).
- **Angka frame pertama sesudah kick (dihitung dari `strip_anim_pos`, easeInOutCubic):** chevron 600 ms → 0,015 px (~0% dari 196 px); wheel 300 ms → 0,036 px (~0% dari 60 px). Tanpa kick worst-case: chevron 56,7 px, wheel 58,9 px.
- Jujur: angka 16 ms adalah interval timer yang diminta, bukan pengukuran live — frame pertama *nyata* di laptop belum terukur (lihat §6).

### R2 — Lantai celah tipis 48 px → 16 px

`src/lib.rs` — `STRIP_PEEK_W`: **48.0 → 16.0**. `strip_card_w` tidak berubah rumusnya, jadi semua strip ikut hitung ulang:

| Geometri | Batch 7 | Batch 8 |
|---|---|---|
| S1 (view 800, 4 kol): card / step / max (8 lagu) | 176 / 188 / 692 | **184 / 196 / 756** |
| S2 (view 1080, 4 kol): card / step | 246 / 258 | **254 / 266** |
| S3 (view 1192, 4 kol): card / step | 274 / 286 | **282 / 294** |
| Playlist 3 kol (view 800): card / step | 238,67 / 250,67 | **249,33 / 261,33** |

Kartu masuk sekarang HARUS mulai dari celah 16 px dan melebar; kartu keluar menyempit jadi celah 16 px. Tinggi/gap kartu TETAP (98/2 + Resona — tidak disentuh).

### R4 — Simetri diam: rest offset setengah-step

`src/lib.rs` — `strip_snap()` ditulis ulang + 2 fungsi baru `strip_rest_next()` / `strip_rest_prev()` (+ helper internal `strip_rest_candidates()`):

- **Lama:** snap = kelipatan step (0, 188, 376, 564, 692) — diam kiri flush, kanan peek 48.
- **Baru:** kandidat rest = **0, lalu half-step + k·step selama < max, lalu max**. S1: **0, 98, 294, 490, 686, 756**. Seri tepat di tengah dua rest = rest yang lebih kecil.
- `src/app/actions.rs` — `Action::StripLeft` / `StripRight`: target bukan lagi `scroll ∓ step` buta, melainkan `strip_rest_prev/next(scroll, step, max)` — dari posisi apa pun (diam, habis wheel, habis drag) chevron mendarat di rest. `strip_drag_end` otomatis ikut (pakai `strip_snap` yang sama).
- **Angka diam baru (S1, scroll 98):** kiri #1 **86 px** (alpha 0,71, label ~0), kanan #5 **114 px** (alpha 0,79, label 0,48) — parsial di KEDUA tepi. Batch 7: kiri flush 0, kanan 48.
- **Angka tengah slide chevron 98 → 294 (t=300 ms, scroll 196):** kartu masuk #6 baru **16 px** (alpha 0,50, label 0), kartu keluar #1 sudah **0 px** (hilang). Batch 7 di titik ini: #1 82 px / #5 142 px, dan 150 ms terakhir = translasi murni. **Batch 8: tidak ada lagi ekor translasi murni** — di tiap momen ada kartu parsial di salah satu tepi; akhir slide (scroll 294) simetris lagi (#2 86 px / #6 114 px).
- Ujung strip tetap wajar: rest 0 = kiri flush (tidak ada kartu sebelumnya), rest max 756 = kanan flush + kiri 16 px.

### R5 — Pill chevron fade ke alpha ~0,25 SELAMA animasi

`src/lib.rs` — fungsi baru `slide_pill_anim_alpha(bg_a, ch_a)`: bg → **0,25**, glyph ikut diskala rasio yang sama (`0,25 / bg_dasar`). `src/app/draw.rs` — `draw_slide_pill()` menerapkan fade ini kalau strip itu sedang beranimasi (`self.strip_anim` cocok dengan kind dari action-nya; dipetakan dari `StripLeft/Right`, `BrowseCatLeft/Right`, `ArtistAlbumsLeft/Right`). Hit tetap terdaftar selama animasi (klik tetap jalan, cuma visual yang memudar).

### Revisi 04:15 WIB — Pill + chevron lebih transparan (diam + hover)

`src/lib.rs` — `slide_pill_alpha()`:

| State | Batch 7 | Batch 8 |
|---|---|---|
| Default (bg, glyph) | (0,72, 0,90) | **(0,45, 0,75)** |
| Hover (bg, glyph) | (0,95, 1,0) | **(0,75, 1,0)** |
| Selama animasi (R5) | — (tidak ada) | bg **0,25**, glyph 0,42 (dari default) / 0,33 (dari hover) |

Alasan angka: bg 0,45 masih cukup gelap untuk terbaca sebagai kontrol di atas cover, glyph 0,75 tetap terbaca, hover tetap terang (glyph 1,0) supaya momen interaksi tidak redup. Lebar pill TETAP 40 px, layout TIDAK berubah (pill tetap overlay di tepi strip, bukan slot layout — slot layout 22 px itu tab NP, lihat §1 butir 3). Berlaku SEMUA pill slide (lagu, playlist, artis, kategori, album artis) — satu fungsi, satu aturan. Konsisten dengan R5: alpha dasar baru 0,45 × fade animasi → 0,25 (bukan dua fade yang menumpuk).

### Yang TIDAK diubah (sesuai brief)

- R3 gradien spasial multi-kartu (0,45× → 0,70× → 0,88× → 1,00×): **tidak dibangun** — efek baru di luar referensi Resona + bertentangan spek §10 batch 4; butuh pilihan eksplisit Mr Wan (lihat §7).
- R6 chevron Browse/kategori + album artis 1 kartu/klik: **tidak dibangun** — permukaan lain; yang mereka dapat cuma kick timer R1 (gratis, lewat `strip_anim_start_dur` yang sama) tanpa perubahan step (BrowseCat tetap `view-40`, ArtistAlbums tetap `view-40`, ~4 kartu/klik) — dicatat sebagai follow-up (§7).
- Perilaku ACC batch 7: toggle Card/List Home, tombol "+" hilang, wheel di atas strip geser strip, chevron 1 kartu/klik — **tidak disentuh** (chevron tetap 1 rest ≈ 1 kartu per klik; yang berubah cuma targetnya rest-aware). Keyboard ←/→ tetap ganti lagu.
- Tinggi/gap kartu tetap; `src/lyrics.rs`, `stash@{0}`, worktree fix5-*/fix6-w1/fix7-w1 tidak disentuh; tidak ada `cargo fmt`; tidak ada commit/push/install/SSH/publish.

## 3. Tegangan pill 40 px vs peek 16 px — keputusan + trade-off (jujur)

Tegangan seperti di brief: di posisi diam, pill 40 px akan menutupi SELURUH peek 16 px, sehingga isyarat "strip bisa digeser" hilang. Solusi yang diimplementasikan = **kombinasi (a) + transparansi pill**:

1. **(a) Pisahkan peek diam dari lantai animasi.** Peek diam di rest tengah BUKAN 16 px — rest offset setengah-step (R4) bikin kartu parsial kanan **~114 px** saat diam, pill cuma menutupi 40 px, sisa **74 px kelihatan terang** melewati pill. Lantai 16 px (R2) hanya jadi lantai SAAT BERGERAK (tengah slide, kartu masuk 16 px) + di rest ujung (scroll 0 / max).
2. **Pill lebih transparan (revisi 04:15 WIB).** Di rest ujung (scroll 0 / max 756), peek 16 px memang sepenuhnya di belakang pill — tapi pill baru bg **0,45** (bukan 0,72) tembus pandang, jadi sliver 16 px tetap samar kelihatan menembus pill; dan pill sendiri (dengan chevron ">") adalah isyarat gesernya di ujung itu.
3. **R5:** selama animasi pill memudar ke bg 0,25, jadi kartu yang tumbuh dari celah 16 px tidak tertutup pill di momen paling penting.

**Trade-off yang dicatat (butuh ACC saat install, lihat §5):** tampilan diam BERUBAH — kartu tidak lagi flush di tepi kiri saat diam (kecuali rest 0), dan kartu lebih lebar (176 → 184 di S1). Ini perubahan perilaku yang disengaja (R4), bukan efek samping. Di rest ujung, isyarat peek 16 px memang lebih lemah dari peek 48 px batch 7 — ditukar dengan celah yang jauh lebih terasa saat bergerak + simetri diam. Kalau Mr Wan merasa ujung strip jadi "mati", opsi cadangannya: pill menyempit saat diam — TIDAK dibangun dulu, nunggu verdict live.

## 4. Bukti visual

`docs/batch56-fix8/strip-fix8-frames.png` (1440×2060, 338.912 B) + `strip-fix8-frames.svg` — generator: `docs/batch56-fix8/gen-frames.py` (angka dihitung dari fungsi lib, bukan karangan).

- **Frame 1 — Diam baru (scroll 98):** #1 86 px / #2–#4 penuh 184 / #5 114 px — parsial kedua tepi; pill kiri+kanan (baru, 0,45).
- **Frame 2 — Diam batch 7 (pembanding, scroll 0, card 176):** #1–#4 penuh, #5 48 px; pill lama 0,72 menutupi 40 dari 48 px (cuma 8 px terang).
- **Frame 3 — t=0 ms (scroll 98):** awal slide, pill fade 0,25.
- **Frame 4 — t=300 ms (scroll 196):** #6 masuk dari celah **16 px**, #1 sudah keluar; batch 7 di titik ini #1 82 px / #5 142 px.
- **Frame 5 — t=600 ms (scroll 294):** rest baru simetris (#2 86 px / #6 114 px).
- **Frame 6 — Pill lama vs baru vs animasi:** (0,72/0,90) vs (0,45/0,75) vs (0,25/0,42) di atas kartu #5 114 px.
- **Jujur: mock ini skema geometri, BUKAN screenshot aplikasi** — cover asli, font, dan warna cover tidak digambar. Perbandingan berdampingan batch 7 vs batch 8 ada di frame 2 vs frame 1/4 (82/142 px batch 7 vs 16 px batch 8 di tengah slide).

### Render Wine — JUJUR GAGAL, sama seperti batch 7

`timeout 60 wine target/x86_64-pc-windows-gnullvm/release/Oasis.exe` (prefix `~/.wine` yang sudah ada): exe jalan sampai `src/app/mod.rs:1492` lalu panic `render target: Error { code: HRESULT(0x887A0004) }` (DXGI_ERROR_UNSUPPORTED — tidak ada device D3D / tidak ada X display di Wine headless). **Tidak ada frame Home yang bisa diambil dari Wine.** Log: `/tmp/wine-fix8.log` (di VM ini). Klaim gerak bersandar pada tes unit + mock + build hijau, BUKAN render aplikasi.

## 5. Tes + build

Perintah: `cargo test --offline` (log lengkap: `docs/batch56-fix8/run-fix8.log`).

| Suite | Batch 7 | Batch 8 |
|---|---|---|
| lib | 144 passed + 1 ignored | **147 passed + 1 ignored** |
| helper (oasis-updater) | 2 | **2** |
| core (`tests/core.rs`) | 26 | **26** |
| **Total gagal** | 0 | **0** |

Tes baru (3): `strip_rest_next_prev_chevron_mendarat_di_rest`, `strip_diam_simetri_kedua_tepi_parsial` (rest 98 → kiri 86/kanan 114; tengah slide #6 16 px; akhir slide simetris), `slide_pill_alpha_lebih_transparan_dan_fade_animasi`. Tes dimutakhirkan: `strip_snap_ke_batas_kartu` (rest setengah-step + seri → rest kecil), `strip_peek_kartu_berikutnya_terpotong_48px` → `..._16px` (card 184, step 196, max 756), assert `slide_pill_alpha` di tes `slide_pill_rect`. 4 warning build pra-ada (romanize unreachable pattern, parens `mod.rs:2663`, `fetched` tak terbaca, `search_pill_w`/`SearchPill` dead code) — bukan dari perubahan ini.

**Build:** `cargo build --offline --release --target x86_64-pc-windows-gnullvm` (gnullvm, seperti batch 7).

- Exe: `target/x86_64-pc-windows-gnullvm/release/Oasis.exe`, **4.344.320 B**
- SHA-256: **`7b17203537dd43f88e3551624e97304b4229ab9b2f0acd8f55a46adda5ab065c`**
- Version resource terverifikasi di exe: `VS_FIXEDFILEINFO` ada, FileVersionMS/LS = 0.1 / 56.0 → **0.1.56.0** (`assets/oasis.rc` tidak diubah).
- **Catatan hash (penting):** tiap kali cargo me-link ulang sumber yang SAMA, hash berubah (`97f77140...` → `c3366734...` → `7b172035...` untuk tiga link berurutan) karena PE TimeDateStamp. Hash di atas = artefak di disk saat ini; koordinator harap verifikasi via version resource + rebuild, bukan kesamaan hash antar-link.
- **Updater: sumber TIDAK disentuh, tapi binernya ikut ter-link ulang** oleh cargo (lib berubah) sehingga hash-nya berubah dari build batch 7 — **JANGAN ikutkan `oasis-updater.exe` hasil build ini saat install; pakai updater yang sudah terinstall di laptop (34b5b7f3…).** Hanya `Oasis.exe` yang dibawa.

## 6. JUJUR: apa yang belum terbukti live

- **Rasa geser/singkap hanya bisa diputus Mr Wan live di laptop.** Semua angka di atas adalah geometri + easing yang dites unit — bukan bukti mata. Yang belum terbukti: apakah celah 16 px + rest simetris + kick 16 ms sudah terasa sebagai "nyingkap" buat dia, atau masih "kureng".
- **Kick timer 16 ms belum terukur live.** Kode memanggil `SetTimer(16)` + `InvalidateRect` di `strip_anim_start_dur` (bukan asumsi — dibaca di kode), tapi latensi frame pertama yang sebenarnya di laptop (WM_TIMER 16 ms vs jitter) belum diukur.
- **Keterbacaan pill baru (bg 0,45 / glyph 0,75) di atas cover asli belum terbukti.** Mock memakai placeholder; cover foto asli yang ramai bisa bikin glyph 0,75 kurang terbaca — hover (glyph 1,0) menolong, tapi verdict tetap di tangan dia.
- **Tidak ada render aplikasi** (Wine gagal DXGI 0x887A0004, §4). Tidak ada screenshot live batch 8.
- **RAM / perilaku lain tidak diukur ulang** — perubahan ini murni geometri + timer + alpha; tidak ada alasan RAM berubah, tapi tidak diklaim.

## 7. Perubahan perilaku yang butuh ACC Mr Wan saat install

1. **Posisi diam berubah (R4):** diam sekarang menunjukkan kartu parsial di kedua tepi (kiri ~86 px, kanan ~114 px di S1), bukan kiri flush + kanan peek 48 px. Kartu lebih lebar: 176 → 184 px (S1), 246 → 254 (S2), 274 → 282 (S3); playlist 3-kolom 238,67 → 249,33 px. Snap/rest: 0/188/376/564/692 → **0/98/294/490/686/756**.
2. **Chevron dari posisi bukan-rest mendarat di rest (bukan scroll ± step):** sesudah wheel/drag, lompatan chevron bisa lebih pendek/panjang dari satu kartu (mis. dari scroll 158 → kanan 294 = 136 px, kiri 98 = 60 px). Chevron pertama dari awal (scroll 0 → 98) cuma 98 px, bukan 196 px.
3. **Pill + chevron lebih transparan (revisi 04:15 WIB):** default bg 0,72 → 0,45, glyph 0,90 → 0,75; hover bg 0,95 → 0,75 (glyph tetap 1,0); selama animasi bg → 0,25. Berlaku semua strip (lagu, playlist, artis, kategori, album artis).
4. **Peek di ujung strip melemah (trade-off §3):** di rest 0 / max, peek cuma 16 px dan sepenuhnya di belakang pill (samar kelihatan karena pill 0,45). Isyarat geser di ujung = pill itu sendiri.

## 8. Pertanyaan terbuka (parkir — JANGAN dibangun diam-diam)

1. **R3 — gradien spasial multi-kartu** (tepi 0,45× → 0,70× → 0,88× → 1,00×): efek baru di luar referensi Resona + bertentangan spek §10 batch 4. Butuh pilihan eksplisit Mr Wan. Ini satu-satunya cara harfiah memenuhi "setelahnya kecil, setelahnya nggak terlalu kecil" — batch 8 ini menjawabnya lewat celah + simetri, bukan gradien.
2. **R6 — chevron Browse/kategori + album artis 1 kartu/klik:** masih lompat ~4 kartu/klik (`actions.rs:2586-2603`, step `view-40`). Permukaan lain, di luar masalah ini.
3. **Tab NP 22 px (TAB_SLOT_W):** kalau yang dimaksud Mr Wan di revisi 04:15 WIB ternyata tab NP/rail (CARD 0.92, glyph 0.95), bukan slide pill — butuh kata dia; tab itu TIDAK diubah di batch ini (lihat §1 butir 3).
4. **Opsi cadangan tegangan ujung:** pill menyempit saat diam di rest ujung — tidak dibangun, nunggu verdict live batch 8.

## 9. File yang diubah (uncommitted)

| File | Perubahan |
|---|---|
| `src/lib.rs` | `STRIP_PEEK_W` 48→16; `strip_snap` rest setengah-step + `strip_rest_next/prev` baru; `slide_pill_alpha` (0,45/0,75 + 0,75/1,0) + `slide_pill_anim_alpha` baru; 3 tes baru + 3 tes dimutakhirkan; komentar diperbarui |
| `src/app/actions.rs` | `strip_anim_start_dur`: kick `SetTimer(16)` + `InvalidateRect` (R1); `StripLeft/Right`: target rest-aware (R4); komentar `strip_drag_end` |
| `src/app/draw.rs` | `draw_slide_pill`: fade animasi R5 + alpha baru; komentar card S1/S2/S3 + peek playlist |
| `docs/batch56-fix8/gen-frames.py` | Generator mock baru (6 frame, S1 batch 8 vs batch 7) |
| `docs/batch56-fix8/strip-fix8-frames.svg` / `.png` | Mock (1440×2060, PNG 338.912 B) |
| `docs/batch56-fix8/run-fix8.log` | Log tes + build + hash + Wine |
| `docs/batch56-fix8/REPORT-0156-fix8.md` | Laporan ini (INVESTIGASI.md sudah ada dari sesi investigasi) |

`git status`: `M src/app/actions.rs`, `M src/app/draw.rs`, `M src/lib.rs`, `?? docs/batch56-fix8/`. **Tidak ada commit.**
