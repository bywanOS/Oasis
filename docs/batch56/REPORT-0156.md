# Oasis 0.1.56 — Laporan implementasi Home persis mock OASIS-REFIX.svg

Status: SELESAI di VM (kode + build + tes + screenshot Wine). BELUM install/publish — install live (fresh install, Oasis sudah di-uninstall dari laptop 2026-12-16 00:44 WIB) via Main Chat.

- Versi: 0.1.55 → **0.1.56** (`Cargo.toml`, `version_code_from_name` otomatis 56).
- Exe Windows (gnullvm, crt-static): `target/x86_64-pc-windows-gnullvm/release/Oasis.exe`
  - 4.280.832 byte, SHA-256 `a86018be04c6efb577e7ea3d95dd32c9a57d0965d5e6b3767d8df1eb7fe969ea`
  - Build kedua (final, sudah termasuk fix ▾ + panel popup CARD).
- Tes: `cargo test --lib --tests` → lib **102 passed** + 1 ignored (probe live GTX, sudah ignored sebelumnya), helper 2, core 43 — **0 failed**.
- Build warnings: 4, semuanya pra-ada (romanize unreachable, parens mod.rs, `fetched` actions.rs, `search_pill_w`/`SearchPill` dead code dari 0.1.46) — bukan dari batch ini.

## Bukti (docs/batch56/)

Screenshot Wine/Xvfb 1312x801, klik XTest beneran (bukan mock):
- `wine-0156-s1.png` — S1 (rail lebar + NP kebuka)
- `wine-0156-s2.png` — S2 (rail lebar + NP ketutup, pill ‹ di tepi kanan)
- `wine-0156-s3.png` — S3 (rail ciut icon-only + NP ketutup, pill › di tepi rail)
- `wine-0156-popup.png` — popup Card/List kebuka (panel CARD, titik pasir di List)
- `wine-0156-card-mode.png` — sesudah klik Card (ikon trigger jadi view-card)
- `wine-0156-list-mode.png` — sesudah klik List (ikon trigger balik layout-list)
- `wine-0156-popup-esc.png` — Esc nutup popup (terverifikasi)

Mock geometri (PIL, rumus SAMA dengan draw.rs — BUKAN screenshot live):
- `mock-0156-s1-card.png`, `mock-0156-s2-card.png`, `mock-0156-s3-card.png`, `mock-0156-s1-list.png`
- Generator: `mock-0156.py`. Alasan mock: Wine tidak bisa muat data Home (Schannel/native-TLS tidak ada) — keterbatasan Wine, bukan bug app. Home di Wine selalu empty state "Mata airnya lagi kering" + error native-tls jujur di status.

## Per-item: cocok vs belum

| # | Item mock | Hasil |
|---|-----------|-------|
| 1 | S1/S2/S3, konten melebar saat rail ciut / NP ketutup, hero ikut lebar konten | COCOK (Wine S1/S2/S3; hero ikut lebar — terverifikasi di mock + kode, isi hero tidak kelihatan di Wine karena data Home gagal muat) |
| 2 | Toggle Card/List pindah ke sebelah search: [input][tombol pasir][tombol view ▾] | COCOK (Wine S1/S2/S3) |
| 3 | SATU `detail_view` persisten (default List), popup di dalam window, bawah tombol, rata kanan, auto-hide klik luar + Esc | COCOK — popup kebuka/ketutup lewat klik beneran; Esc terverifikasi; klik luar = pola `floating()` yang sama (backdrop hit) |
| 4 | LaguCard ikut `detail_view`; Card = grid kartu kotak 1:1; List = baris lagu | COCOK sebagian — trigger + mode switch terverifikasi (ikon berubah Card↔List, setting tersimpan); ISI kartu/baris TIDAK terverifikasi di Wine (data Home gagal muat). Geometri kartu dibuktikan unit test + mock. Verifikasi isi butuh laptop |
| 5 | Chevron ciut sebaris logo; chevron `>` di tepi rail pas ciut; chevron `<` di tepi kanan pas NP ketutup | COCOK (Wine S2/S3 + crop zoom per ikon) |
| 6 | LaguCard tetap 4 kolom di window 1312, kartu fluid | COCOK — unit test `home_0156_empat_kolom_semua_state`: konten 832→191, 1112→261, 1224→289; mock sama |
| 7 | Judul seksi pertama di atas strip | COCOK di kode + mock (judul server, 36px, bukan "LaguCard"); TIDAK kelihatan di Wine (data gagal muat) |
| 8 | Quick picks tetap 1 baris; player bar tidak berubah | COCOK di kode (tidak disentuh); player bar kelihatan sama di semua screenshot Wine |
| 9 | Footer versi dari build (0.1.56), sapaan "Alwan" dari akun | COCOK — greeting "Good evening, Alwan" (tamu = Alwan) di semua screenshot; footer versi ikut `CARGO_PKG_VERSION` |
| 10 | Token live (rail 176/64, NP 272, PAD/GAP kelipatan 4) | COCOK — tidak ada token diubah |

## Ikon — Lucide asli vs custom (perintah Mr Wan: sementara Lucide, yang rapih)

Generator: `scripts/make-lucide-view-icons.py` (stroke 2/24, round cap + round join, supersample 4x + box-average, format mask 96x96 seperti mask lain). Sumber node Lucide verbatim dari lucide-react v0.469.0 lokal.

Lucide ASLI:
- `chevron-left` — `m15 18-6-6 6-6` → tab NP `<`, pill slide kiri
- `chevron-right` — `m9 18 6-6-6-6` → pill rail `>`, pill slide kanan
- `layout-list` — 2 rect 7x7 + 4 garis → ikon List (trigger + baris popup List)
- `panel-right-close` — rect 18x18 rx2 + garis x=15 + chevron → tombol hide header Now Playing

CUSTOM persis mock (BUKAN Lucide — tidak ketemu di lucide-react v0.469.0, jangan diklaim Lucide):
- `view-card` — 2 rect 7x7 atas + garis `M3 18H21` + panah `m18 21 3,-3 -3,-3` → ikon Card (trigger + baris popup Card)
- `panel-collapse` — rect 18x18 rx2 + garis x=15 + chevron-left (10,15)-(7,12)-(10,9) → toggle ciut titlebar (bagian chevron-nya geometri Lucide)

Lainnya:
- `▾` trigger: BUKAN teks U+25BE — font Wine tidak punya glyph itu (di screenshot jadi kotak kosong tofu; di Windows Segoe UI sebenarnya tampil, tapi bentuknya ikut font). Diganti segitiga terisi geometri (`chev_down`, `draw.rs`) di trigger Home + dropdown detail — sama persis di Wine dan Windows. ▾ teks lain di app (queue collapse dll) TIDAK diubah — di luar batch, pra-ada.
- `icon-list.alpha` (Lucide `list` 3 titik + 3 garis) DIHAPUS — ikon List mock adalah `layout-list`, bukan `list`.
- Bbox terukur (alpha>40, `--check`): chevron-left/right (32,20,33,57), layout-list (12,12,77,73), view-card (8,12,81,77), panel-collapse (12,8,73,81), panel-right-close (12,8,73,81). Chevron 4.5x9 grid-24 mock → mask 33x57 (optik dinormalisasi sistem `icon()` 0.84×size — dicek visual di Wine, tidak kelihatan kebesaran).

## Chevron yang diganti ke Lucide (perintah Mr Wan)

- Tab buka Now Playing `<`: polyline `expand_chevron_points` → `chevron-left` 18px. Fungsi + tes unitnya DIHAPUS (`src/lib.rs`).
- Pill `>` tepi rail pas ciut: BARU (dulu tidak ada) → `chevron-right` 18px.
- Pill slide LaguCard `>` / `<`: `half_square` → `chevron-left`/`chevron-right` 28px (bentuk pill 40x80 tetap).
- Toggle ciut titlebar: `half_square` → `panel-collapse` (custom mock) 18px.
- Hide header Now Playing: `half_square` → `panel-right-close` 18px.
- TIDAK disentuh: back/forward (panah tipis, sudah ACC — bukan chevron), edge handle rail sembunyi (masih `half_square`, mock tidak mencakup state sembunyi).

## File yang diubah (batch 0.1.56 saja)

- `Cargo.toml` — versi 0.1.56
- `src/updater.rs` — tes versi 0.1.56 / kode 56
- `src/lib.rs` — hapus `expand_chevron_points` + tesnya; tambah tes `home_0156_empat_kolom_semua_state`
- `src/app/mod.rs` — `icon_mask`/`icon_bbox` 6 ikon baru; NCHITTEST toggle digate `!layout_collapsed`
- `src/app/draw.rs` — view button Home; popup (120px, titik pasir, ikon 18px, panel CARD); judul seksi pertama + `total_h`; cap 4 kolom Home; toggle panel-collapse (cuma pas lebar); pill rail `>`; chevron NP `<`; panel-right-close; chevron slide pill; helper `chev_down`
- `scripts/make-lucide-view-icons.py` — generator 6 ikon (rewrite; ada bug parser multi-pair `M` yang ketahuan dari bbox chevron, sudah diperbaiki + terverifikasi)
- `assets/icons/icon-{chevron-left,chevron-right,layout-list,view-card,panel-collapse,panel-right-close}.alpha` — baru
- `assets/icons/icon-list.alpha` — dihapus
- `docs/batch56/` — bukti + mock + laporan ini

## Penyimpangan yang dilaporkan jujur

1. **Strip tepi mock → pill.** Mock menggambar strip tipis setinggi penuh di tepi rail/NP. App cuma punya margin 8px — strip literal akan menabrak sudut rounded panel. Diadaptasi ke pill 22x88 yang sudah dipakai tab NP (posisi chevron tetap tengah tepi yang bersangkutan).
2. **`view-card` + `panel-collapse` custom dari mock**, bukan nama Lucide standar. Kalau Mr Wan nanti menemukan nama Lucide-nya di set yang lebih baru, ganti nama saja — geometrinya sudah persis mock.
3. **Panel popup = CARD(), bukan PANEL().** Panel PANEL() di atas panel konten PANEL() tidak kelihatan tepinya (screenshot pertama: baris melayang tanpa wadah). Diubah ke CARD() mengikuti pola tooltip (elemen melayang pakai CARD biar kebaca), tanpa stroke (aturan 0.1.43). Menu lain (sleep/more/output) masih PANEL() — di luar batch.
4. **Judul seksi pertama = judul server**, bukan "LaguCard" (itu label kerja mock, bukan copy user).
5. **Isi Home (hero, kartu, Quick picks, baris List) TIDAK terverifikasi live di Wine** — data Home gagal muat di Wine (Schannel). Yang terverifikasi: chrome, state, popup, mode switch, ikon, geometri (unit test + mock). Verifikasi isi + 4 kolom visual + judul seksi butuh laptop (fresh install 0.1.56 via Main Chat).
6. **Detail-page popup** berbagi panel yang sama (satu `draw_detail_menu`) — trigger detail cuma ganti ▾ teks → segitiga; panel + logika sama. Verifikasi visual di halaman detail butuh data/laptop (tidak bisa di Wine).
7. `sidebar_toggle_half_filled` (lib.rs) sekarang tidak dipakai draw code lagi (toggle cuma digambar pas lebar) — dibiarkan sebagai API publik + tesnya, bukan dihapus.
8. Build warnings 4 (pra-ada, lihat atas). Tidak ada warning baru dari batch ini.
