# Oasis 0.1.56 — fix batch 9b: pill slide chevron lebih disamarkan (spek §30)

- **Base:** batch 9, commit `bc6a37d` (exe `4d172877…`).
- **Branch:** `batch9` (worktree `~/workspace/music-player-bywan-fix7-w1`).
- **Pemicu:** Mr Wan, 2026-12-17 09:37 WIB: "pill chevron lebih disamarkan lagi cuy.."
- **Exe:** `5ce76a2c0cb9b57e9ce32d23beb251709e3b524288f37ce3d677cf5ef26b6c4e`, 4.341.760 B.
- **Updater (rebuild):** `4393909c372edbdc8c7af8e07491fef9f28ca7a4a55acf77c300864e10fece7c`, 445.440 B — ⚠️ **JANGAN install updater ini** (pakai updater laptop `34b5b7f3…` seperti pola batch 5+6/8/9).
- **Version resource (dari PE binary, bukan Cargo.toml):** FILEVERSION + PRODUCTVERSION `(0, 1, 56, 0)` = 0.1.56.0 (FileVersion DWORDs ketemu 3x di PE + `VS_VERSION_INFO` UTF-16 di offset 4331046).
- **Tes:** lib **145 passed + 1 ignored**, helper 2, core 26, **0 failed** (`docs/batch56-fix9b/run-fix9b.log`) — sama persis dengan baseline batch 9 (tidak ada tes yang dihapus/ditambah, hanya 2 assert di-angka-ulang).

## 1. Yang diubah — SATU item saja

**Pill yang dimaksud = SLIDE PILL strip** (chevron ">" di ujung strip lagu, 40px, `draw_slide_pill`) — BUKAN tab panel NP/rail (`TAB_SLOT_W` 22px, CARD 0.92, **tidak disentuh**).

Nilai diverifikasi dari kode sebelum diubah (`src/lib.rs`, `slide_pill_alpha`):

| Keadaan | Batch 8 → 9 (lama) | Batch 9b (baru) |
|---|---|---|
| Diam (rest) bg | 0,45 | **0,25** |
| Diam (rest) glyph | 0,75 | **0,60** |
| Hover bg / glyph | 0,75 / 1,0 | **tetap** 0,75 / 1,0 |
| Selama animasi strip (bg) | 0,25 | **tetap** 0,25 |

- **Perubahan (`src/lib.rs`, `slide_pill_alpha`):** cabang diam `(0.45, 0.75)` → `(0.25, 0.60)`; cabang hover tidak berubah. Satu-satunya call site (`src/app/draw.rs:1214`, `draw_slide_pill`) memakai fungsi ini — berlaku di SEMUA strip yang pakai slide pill (Home, playlist, Browse, album artis) karena fungsinya dipakai bersama. Tidak ada nilai pill lain yang di-hardcode di tempat lain (grep `0.45`/`0.75` di `src/` yang tersisa hanya flyout/gradasi/hero — bukan pill).
- **Efek samping yang dicatat jujur:** `slide_pill_anim_alpha` (fade selama animasi, bg → 0,25) sekarang dari keadaan diam menghasilkan `(0.25, 0.60)` — sama dengan diam, jadi pill tidak memudar lagi selama animasi kalau berangkat dari diam. Dari hover tetap memudar ke `(0.25, 0.33)`. Fungsinya sendiri tidak diubah (target bg 0,25 tetap seperti instruksi).

## 2. Bukti tes

- 2 assert pengunci di-angka-ulang (bukan dihapus): `slide_pill_alpha(false)` → `(0.25, 0.60)` di tes `slide_pill_rect` (lib.rs:1713) dan di tes `slide_pill_alpha_lebih_transparan_dan_fade_animasi` (lib.rs:2331, termasuk kasus animasi baru `slide_pill_anim_alpha(0.25, 0.60)` → `(0.25, 0.60)`). Assert hover `(0.75, 1.0)` tidak berubah di kedua tes.
- `cargo test --offline` penuh: **lib 145 passed + 1 ignored, helper 2, core 26, 0 failed** (`run-fix9b.log`).
- Build release: `cargo build --offline --release --target x86_64-pc-windows-gnullvm --bin Oasis --bin oasis-updater` (PATH += `~/workspace/.tools/llvm-mingw/bin`, resep `run-fix8.log`). 4 warnings bin Oasis + 1 lib — semua pre-existing (dead-code `search_pill_w`/`SearchPill`/`fetched`, parens, unreachable pattern), nol warning baru dari batch 9b.
- Diff: 1 file (`src/lib.rs`), +28/−22 — fungsi + 2 tes + komentar saja.

## 3. Catatan build (nondeterminisme)

Build pertama dari tree ini menghasilkan exe `6b7824fc…`; build ulang sesudah `touch src/lib.rs` (cek warning) menghasilkan `5ce76a2c…` — ukuran sama (4.341.760 B), sumber sama. Ini nondeterminisme rebuild yang sama seperti updater di batch 5/8/9 (kemungkinan timestamp PE dari linker). **Hash yang dilaporkan di atas (`5ce76a2c…`) adalah hash file yang ada di disk sekarang** — itulah yang harus dicocokkan sebelum install. Updater rebuild juga ikut berubah (`4393909c…` vs batch 9 `e0ac4b66…`) — tetap jangan dipakai, pakai updater laptop.

## 4. Honest gaps — BELUM terbukti, butuh laptop + mata Mr Wan

- Rasa "lebih samar" hanya bisa diputus Mr Wan live — angka alpha bukan bukti rasa; 0,25/0,60 bisa terasa terlalu samar sampai pill tidak ketemu (hover tetap 0,75/1,0 sebagai penolong).
- Tidak ada perubahan perilaku lain: ukuran pill (40px), posisi, durasi animasi 1400/700ms, snap, peek 64, cover center — semua tetap batch 9.

## 5. Paket install (siap, MENUNGGU ACC terpisah — JANGAN install sebelum ACC)

- `target/x86_64-pc-windows-gnullvm/release/Oasis.exe` — `5ce76a2c…`, 4.341.760 B.
- Updater LAPTOP `34b5b7f3…` (445.440 B, sudah di laptop — JANGAN ganti dengan rebuild `4393909c…`).
- `WebView2Loader.dll` `86545b66…` + `libunwind.dll` `4b8f8c16…` (92.160 B) — hash sama dengan laptop; tidak perlu ganti kalau sudah ada di sana.
