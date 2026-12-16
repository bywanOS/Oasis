# Fix batch 5 ITEM 7 — Efek singkap/peel belum kelihatan (worker fix5-w5)

Repo: `music-player-bywan-fix5-w5`, branch `fix5-w5`. Versi tetap 0.1.56.
Spek: `proactivity/oasis-home-fix-0156.md` §10 + §13 item 7 + §12 (klaim batch 4).

## 1. Perbandingan frame: video revisi (live batch 4) vs video referensi Resona

Video revisi: `video/35/35875c20….mp4` (936×288, 12,77 dtk, strip "Mix lagu" geser 0–12 dtk).
Video referensi: `video/7e/7e5b1e4a….mp4` (1280×832, 23,72 dtk, strip "New albums for you").

Pengukuran tepi vertikal (frame 4 fps, 0–12 dtk): pitch kartu live KONSTAN
229–230 px di semua frame (f_001 `[233, 462, 691, 920]` → f_010
`[100, 330, 559, 788]` → f_022 `[163, 392, 621, 850]`). Kartu menerjemah
kaku (rigid) + terpotong viewport — pitch tidak pernah mengecil di tepi.
Resona sama persis: pitch konstan ~245 px (r_005 → r_006 geser −85 px kaku).
Jadi mekanisme gerak live SUDAH sama dengan referensi; yang beda adalah
penyajian kartu tepi:

| Aspek | Resona (referensi) | Oasis live (batch 4) |
|---|---|---|
| Label | DI BAWAH cover (baris sendiri) | DI ATAS cover bawah (di atas gradasi) |
| Label di celah | serpihan bersih ("o'", "elita") | serpihan ("ijau", "alam", "Teh Hijau") di atas cover |
| Label vs teks cover | tidak mungkin tabrakan | TABRAKAN: "Terbelah Jadi Dua"+"JADI DUA", "Jeyma Monica"+"MA MONICA", "Yang Terdalam"+"Taman Langit" (f_022, rev_0, rev_8) |
| Overlay di kartu tepi | tidak ada | pill slide "<" / ">" menimpa kartu tepi + labelnya (item 4, bukan item ini) |
| Alpha kartu tepi | penuh (celah tetap terang) | meredup ke 0,45 (spesifikasi: "alpha turun" — dipertahankan) |

Bukti frame (di folder ini): `fix5-w5-rev-t02-midscroll.png`,
`fix5-w5-rev-t08-rest.png`, `fix5-w5-rev-f010-sliver.png`,
`fix5-w5-ref-t02-sliver.png`, `fix5-w5-ref-t06-sliver.png`.

## 2. Temuan investigasi kode

### (a) Jalur "Mix lagu": BENAR lewat `peel_rects` — bukan jalur scroll lama

- "Mix lagu" = seksi pertama Home (`first.title`, 20 lagu, `innertube.rs:466`).
- Digambar `draw_song_strip(..., id 1000, ...)` (`src/app/draw.rs:3827`,
  mode Card `detail_view == 1`) → `peel_rects` (`draw.rs:1860`).
- 3 situs pemakai `peel_rects`: `draw_song_strip` (Mix lagu + semua seksi
  lagu Home), strip playlist seksi (`draw.rs:4046`), strip kategori Browse
  (`draw.rs:7285` → `draw_category_card`).
- ScrollCraft (skala 0,82 + turun 12 px) SUDAH dicabut di strip ini sejak
  batch 4 — tidak ada lagi jalur scroll lama di strip lagu.

### (b) Clip: cover ter-clip ke kartu, label ter-clip ke rect-nya — TAPI label tetap tampil di celah

- Cover: `push_rounded_clip(r)` + `cover_rounded` (clip ganda ke rect kartu)
  — cover tidak bisa keluar kartu. `cover_rounded` (`draw.rs:201`) dan
  `push_rounded_clip` (`draw.rs:211`) terverifikasi.
- Label: `App::text` (`src/app/mod.rs:3062`) pakai `DrawText` +
  `D2D1_DRAW_TEXT_OPTIONS_CLIP` — teks TIDAK PERNAH keluar dari layout
  rect-nya (`r.left+12 .. r.right-12`). Jadi label tidak menabrak kartu
  tetangga; yang ditabrak adalah teks cover DI DALAM kartu yang sama.
- Celah yang hilang: (1) label tetap digambar walau kartu tinggal celah
  20–90 px — serpihan teks di atas cover; (2) gradasi diagonal saja
  meninggalkan kanan-bawah terlalu terang (stop 0,30–0,10 di kanan),
  persis tempat teks cover ("JADI DUA", "MA MONICA") berada.

### (c) Rect kartu: DISJOINT — tidak ada overlap kartu-vs-kartu

- Layout: `cx0 = x + PAD + i*(card_w + GAP) - scroll` — pitch tetap
  `card_w + GAP`; rect kartu penuh `peel_rects` tidak di-scale.
- Video: gap 13 px bersih antar kartu di semua frame; tidak ada satu pun
  frame di mana dua kartu tumpang tindih.
- "Overlap" yang terlihat di video = pill "<" / ">" di atas kartu tepi
  (item 4, chevron z-index — BUKAN item ini, tidak disentuh) + label vs
  teks cover di dalam kartu yang sama (diperbaiki di sini).

## 3. Perbaikan (98/2 — desain tidak berubah, cuma matematika)

`src/lib.rs` (baru, pure + unit test):
- `peel_label_alpha(vis_w, card_w)` — label 0 saat kartu <45% kelihatan,
  penuh di ≥80%, smoothstep di antaranya (pola APK v25: teks hero padam
  di reveal 32%, masuk dari 42%).
- `peel_label_rects(card)` — rect judul/artis di dalam rect kartu; dipakai
  `draw_song_strip` + strip playlist (sebelumnya inline, geometri sama).

`src/app/draw.rs` (3 situs peel):
- Label dikali `label_a`, tidak digambar sama sekali saat `label_a == 0`
  (celah = cover saja, bersih).
- Scrim bawah zona label 56 px (`grad_diag` vertikal, stops
  0,70/0,22/0,00 × alpha) sesudah gradasi diagonal — menutupi teks cover
  di bawah label; label jadi satu-satunya teks terbaca. Gradasi diagonal
  tetap (desain tidak berubah).
- `draw_category_card` terima `label_a` (grid "show all" passing 1,0);
  label kategori di bawah cover jadi tidak butuh scrim.

Tes baru (`src/lib.rs`, `#[cfg(test)]`):
- `peel_label_alpha_hilang_di_celah_muncul_di_kartu_penuh`
- `peel_strip_rects_disjoint_gap_tetap` (6 kartu × 6 posisi scroll)
- `peel_label_rects_di_dalam_kartu` (judul di atas artis, di dalam kartu)

## 4. Bukti visual

- `fix5-w5-mock-before-after.png` — contact sheet 5 posisi scroll
  (0/60/115/180/229 px) × before/after, matematika sama dengan kode.
- `fix5-w5-mock-before-s115.png` / `fix5-w5-mock-after-s115.png` —
  scroll 115 px: BEFORE label "Shape of My" + "Backstreet Boy" di celah
  kanan dan "JADI DUA"/"Taman Langit" tabrakan label; AFTER label celah
  hilang, teks cover redup, label jadi satu-satunya teks.
- Mock = simulasi PIL (bukan render Direct2D): cover warna datar + teks
  cover karangan; gradasi/scrim/alpha dihitung dengan rumus yang sama
  dengan `lib.rs`/`draw.rs`.

## 5. Yang JUJUR belum terbukti (butuh live di laptop Mr Wan)

- Peel live di laptop (0.1.56 + batch 5 terinstall): gerakan drag per
  piksel, snap 300 ms, parallax cover ±16, scrim + label fade di layar
  nyata — semua di atas baru terbukti di unit test + mock.
- Pill "<" / ">" masih menimpa kartu tepi di video — itu item 4, bukan
  item ini; sesudah item 4 mendarat, celah tepi harus dicek ulang.
- Alpha lantai 0,45 kartu tepi TIDAK diubah (sesuai spek "alpha turun");
  kalau celah masih terasa redup di live, itu keputusan terpisah.
