# BUILD-W3 — Batch 13: header Lirik, pill "Cari lirik manual" jadi ikon saja

**Worker:** W3 · **Branch:** `fix13-w3` · **Base:** batch12 HEAD `8ba0798`
**Worktree:** `~/workspace/music-player-bywan-fix13-w3` (main repo, stash@{0},
worktree lain, dan branch lyrics-engines tidak disentuh)
**Mode:** Receipts, Please KAWAL — bukti dulu, klaim belakangan.
**Versi:** tetap 0.1.57 (tidak ada bump versi di batch ini).
**Tanggal:** 2026-12-19.

## 0. Ringkasan

Screenshot Mr Wan 2026-12-19 01:17 WIB: header Lirik dobel "Cari lirik" —
pill "Cari lirik manual" (baris 1, ikon search + teks) di atas input
"Cari di lirik…" (baris 2, ikon search + placeholder), ikon + kata sama,
bertumpuk. Fix: kontrol manual baris 1 sekarang SELALU tombol ikon search
40×40 — jalur `manual_icon_only` yang dulu cuma dipakai pas panel sempit
diperluas ke semua lebar; pill teks penuh dihapus. Tooltip
"Cari lirik manual" tetap. Input "Cari di lirik…" baris 2 tetap jadi
satu-satunya kotak cari penuh. Tidak ada perubahan perilaku lain:
aksi tombol tetap `Action::LyricSearchManual` (buka dialog kandidat),
geometri baris 2 (`lyrics_search_row`) tidak disentuh.

## 1. Perubahan

### (a) Helper selalu ikon-only — `src/lib.rs:704-744`

- `lyrics_header_layout(w, title_w, manual_w, pill_w)` → **`lyrics_header_layout(w, pill_w)`**
  (`src/lib.rs:730`). Cabang pill penuh dihapus; helper selalu mengembalikan
  `manual_icon_only: true` dengan `manual_left`/`manual_right` = rect ikon
  40×40 dan `title_right = manual_left - 8.0`. Dua parameter yang sudah
  tidak dipakai (`title_w`, `manual_w`) dihapus dari signature — tidak ada
  input mati yang tersisa. Satu-satunya call site diperbarui
  (`src/app/draw.rs:9170`).
- Struct `LyricsHeader` (`src/lib.rs:723-728`) tidak berubah bentuk:
  field `manual_icon_only` dipertahankan sebagai kontrak (selalu true),
  dibuktikan tes unit — bukan dibaca lagi oleh cabang gambar di draw.rs
  (lihat (b)).
- Dok helper diperbarui: alasan fix13 + tanggal + efek (kotak baris 2 jadi
  satu-satunya kotak cari penuh).

### (b) Draw header tanpa cabang pill — `src/app/draw.rs:9155-9182`

- `draw_lyrics`: baris `let title_w` + `let manual_w = self.pill_w(true,
  "Cari lirik manual")` dihapus; `if lay.manual_icon_only { icon_btn… }
  else { pill_btn(manual, Some("search"), "Cari lirik manual", …) }`
  diganti pemanggilan `icon_btn` yang sama persis tanpa syarat
  (`src/app/draw.rs:9171-9180`): tengah ikon
  `(lay.manual_left + lay.manual_right) / 2.0`, y 30.0, box 40.0,
  ikon Lucide `"search"` 20.0, `Action::LyricSearchManual`,
  tooltip `"Cari lirik manual"`. Komentar diperbarui dengan alasan fix13.
- Tidak ada `pill_btn` "Cari lirik manual" lagi di mana pun (bukti grep §2).
- Judul "Lirik" tetap digambar ke `lay.title_right` (`src/app/draw.rs:9183`
  dst, tidak berubah); baris 2 search (`lyrics_search_row`, kotak
  "Cari di lirik…", hitungan, prev/next) tidak disentuh.

### (c) Tes diperbarui + kunci regresi — `src/lib.rs:2398-2431`

- `lyrics_header_layout_tidak_pernah_ke_clip` (`src/lib.rs:2398`):
  diperbarui ke signature baru; sekarang mengunci `manual_icon_only`
  true + lebar ikon 40 + `title_right - 16.0 >= 34.0` (judul "Lirik"
  ~34px) + `title_right = manual_left - 8.0` di SEMUA lebar
  220 / 272 / 340 / 420. Asert lama `!full.manual_icon_only` di 340
  dihapus dengan sengaja — asert itu justru perilaku yang diperbaiki
  (pill penuh di panel lebar).
- Tes baru `lyrics_header_manual_selalu_ikon_bukan_pill_teks`
  (`src/lib.rs:2417`): panel LEBAR 420 (dulu pill teks penuh ~182px)
  tetap ikon 40×40; kalau ada yang mengembalikan cabang pill penuh,
  tes ini merah (RP-123).

## 2. Bukti

### Tes (`cargo test --offline`, log `run-fix13-w3-test.log`, exit 0)

| Suite | Hasil | Baseline batch 12 |
|---|---|---|
| lib | **173 passed, 0 failed, 1 ignored** | 172 + 1 ignored |
| helper (`oasis-updater`) | **3 passed, 0 failed** | 3 |
| core (`tests/core.rs`) | **40 passed, 0 failed** | 40 |
| doc | 0 passed, 0 failed | 0 |
| **TOTAL** | **216 passed, 0 failed** | 215 |

Lib +1 = tes baru fix13; tes lama yang diperbarui tetap 1 tes (bukan
dihapus). Kedua tes header lulus:
`contrast_tests::lyrics_header_layout_tidak_pernah_ke_clip ... ok`,
`contrast_tests::lyrics_header_manual_selalu_ikon_bukan_pill_teks ... ok`.

### Build release Windows (gnullvm, log `run-fix13-w3-build.log`)

Perintah: `cargo build --offline --release --target x86_64-pc-windows-gnullvm`,
`RUSTFLAGS="-C target-feature=+crt-static -C link-arg=-lunwind"`.
Exit 0, `Finished release in 3m 04s`.

- `target/x86_64-pc-windows-gnullvm/release/Oasis.exe` —
  **4.420.608 B**, SHA-256
  `69ea8b71d21cf622118e0b78238a7558cfba3fc8d0da7a40ed8612fca0fb3ab5`
- `target/x86_64-pc-windows-gnullvm/release/oasis-updater.exe` —
  **458.240 B**, SHA-256
  `c863cf02b6f6f5c0c412e99c1539908501fe9ada5564193f0b0bfcc672230d81`
- Warning build: 1 lib + 4 bin — SEMUANYA pre-existing, tidak ada di
  baris yang saya ubah: `romanize.rs:10` unreachable pattern,
  `app/mod.rs:2765` parens, `app/actions.rs:1492` `fetched` tidak dibaca,
  `app/mod.rs:63` `search_pill_w` mati, `app/mod.rs:296` varian
  `SearchPill` mati. Tidak ada warning baru dari perubahan ini.

### Grep bukti

- `manual_icon_only` selalu true: `src/lib.rs:736`
  (`manual_icon_only: true`), ditegaskan tes `src/lib.rs:2408` (semua
  lebar) dan `src/lib.rs:2425` (panel lebar 420).
- Tidak ada lagi pill teks manual: `grep -rn "pill_btn" src/app/draw.rs |
  grep -i "cari lirik"` → kosong; `grep -B4 LyricSearchManual
  src/app/draw.rs | grep -c pill_btn` → **0**. Satu-satunya
  `LyricSearchManual` di draw.rs sekarang: `icon_btn` header
  (`src/app/draw.rs:9178`) + tombol CTA empty-state (§3).
- `cargo fmt --check` TIDAK dijalankan sebagai format (aturan tugas:
  tanpa `--check` + daftar file eksplisit dilarang; dan repo sudah punya
  drift fmt pre-existing di banyak file — `rustfmt --check` melaporkan
  diff di `artist_thumbs.rs`, `innertube.rs`, `nav.rs`, `lib.rs:88/103/
  2324/2508/…`, `draw.rs:262/1414/…/8026`). Hunk-hunk itu TIDAK ada yang
  menyentuh baris yang saya ubah (lib.rs ~704-744 & ~2398-2431;
  draw.rs ~9155-9182 — hunk terdekat lib.rs:2324 berhenti sebelum 2398,
  draw.rs:8026 jauh sebelum 9155). Jadi: format wilayah saya bersih,
  drift di luar wilayah saya dibiarkan apa adanya.

## 3. Yang sengaja TIDAK diubah (bukan scope)

- **Tombol CTA empty-state "Cari lirik manual"** (`src/app/draw.rs:9342`,
  `empty_msg(..., Some(("Cari lirik manual", Action::LyricSearchManual)))`):
  tetap ada. Itu permukaan lain — tombol berlabel di empty state saat
  lirik kosong, satu-satunya jalan masuk cari manual dari keadaan itu —
  bukan kontrol dobel di header. Menghapusnya akan menghilangkan akses
  cari manual saat lirik kosong.
- **Judul dialog "Cari lirik manual"** (`src/app/draw.rs:7350`): teks judul
  dialog kandidat, bukan pill — tetap.
- **Tooltip "Cari lirik manual"** di `icon_btn` header: tetap (spesifikasi).
- **Baris 2 search** (`lyrics_search_row`, kotak "Cari di lirik…",
  hitungan, prev/next, Ctrl+F): tidak disentuh.
- **Find-bar on-demand** (kotak cari cuma muncul pas Ctrl+F): TIDAK
  dibangun — lihat §5 pertanyaan terbuka.

## 4. Celah jujur (belum terbukti)

1. **Render visual TIDAK terbukti.** Wine TIDAK ada di VM ini, jadi tidak
   ada screenshot hasil build; klaim "tidak dobel lagi" dibuktikan
   geometri + tes unit, bukan render. Bukti akhir tetap screenshot live
   di laptop Mr Wan (build ini BELUM di-install — sesuai tugas).
   Tidak ada mock dibuat: mock tidak menambah bukti di atas angka
   geometri helper yang sudah dites.
2. **Panel tersempit + pill bahasa panjang.** Rumus ikon
   (`manual_right = w - 16 - pill_w - 8`, ikon 40) diwarisi dari cabang
   ikon-only lama tanpa perubahan; untuk `pill_w` jauh di atas 76
   ("Mati") di panel 220, ruang judul menyempit — perilaku ini
   pre-existing, bukan diperkenalkan fix13, dan di luar scope.
   Nilai terukur: di 220 + pill 76, `title_right - 16 = 54` ≥ judul 34.
3. **Lebar ikon vs pill bahasa.** Jarak ikon→pill bahasa tetap gap 8
   (satu token), sama seperti sebelum fix13 di panel sempit; tidak ada
   perubahan spacing lain. Spacing kelipatan 4 terpenuhi (40/8/16).

## 5. Pertanyaan terbuka (untuk koordinator / Mr Wan)

1. **Find-bar on-demand — TIDAK dibangun di batch ini (sesuai scope).**
   Opsi yang sempat terpikir tapi tidak dikerjakan: kotak "Cari di
   lirik…" hanya muncul saat Ctrl+F ditekan (atau saat ikon search baris
   2 diklik), header lirik default-nya cuma judul + ikon manual + pill
   bahasa. Perlu keputusan Mr Wan: apakah baris 2 yang selalu tampil
   ini memang mau dihilangkan, atau cukup ikonisasi pill baris 1 seperti
   batch ini? Kalau diputuskan ya, itu batch terpisah — menyentuh
   `lyrics_search_row`, fokus Ctrl+F, dan state tampil/sembunyi.
2. **Apakah CTA empty-state "Cari lirik manual" (§3) boleh tetap
   berlabel teks?** Menurut saya ya (satu-satunya jalan masuk saat lirik
   kosong, bukan dobel di header) — tapi kalau Mr Wan menilai itu juga
   dobel, perlu diputuskan bentuknya (mis. tombol tetap berlabel karena
   empty state butuh CTA jelas, atau jadi ikon + teks beda).

## 6. Tes "Buktinya Mana?" (RP-24)

| Klaim | Bukti |
|---|---|
| Pill teks "Cari lirik manual" di header hilang | `git diff src/app/draw.rs` (§1b); grep pill_btn + LyricSearchManual = 0 (§2) |
| Kontrol manual selalu ikon search 40×40 | `src/lib.rs:736` selalu true; tes 220/272/340/420 lulus (§2) |
| Tooltip tetap | `src/app/draw.rs:9179` string tooltip tidak berubah |
| Kotak "Cari di lirik…" tetap satu-satunya kotak cari penuh | baris 2 tidak disentuh (`git diff` tidak menyentuh `lyrics_search_row`/kotak) |
| Tes penuh hijau | `run-fix13-w3-test.log`: 216 passed, 0 failed (§2) |
| Build release jalan | `run-fix13-w3-build.log` exit 0; exe 4.420.608 B, SHA-256 di §2 |
| Render live / tampilan akhir | BELUM — Wine tidak ada di VM; butuh screenshot laptop Mr Wan (§4.1) |
| Find-bar on-demand | TIDAK DIBANGUN — pertanyaan terbuka (§5.1) |
