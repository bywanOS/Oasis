# Oasis 0.1.56 — fix batch 9: cover strip CENTER ke rect kelihatan (spek §27)

- **Base:** batch 8, commit `a2ca09c` (exe `7b172035…`).
- **Branch:** `batch9` (worktree `~/workspace/music-player-bywan-fix7-w1`).
- **Merge commit:** `b93a9ed` — gabungan `fix9-w1` (`31d7a5d`, geometri) + `fix9-w2` (`86d1ba1`, motion). Satu konflik merge di `src/app/draw.rs` (komentar saja, 3 hunk) diselesaikan koordinator; `lib.rs` + `mod.rs` merge bersih.
- **Pemicu:** Mr Wan, batch 8 "masih nggk kerasa" (2026-12-17 06:25 WIB). ACC install batch 9: "Gas batch 9 — cover tetap di tengah" (07:51 WIB).
- **Exe:** `4d172877614e1c1e0e87f7ffb6b8df5ebd6bee682ae1bddc9100c143c2b8b1e3`, 4.341.760 B.
- **Updater (rebuild):** `e0ac4b66c9bea5c19b499e411ca911057405c152b86f1a98dfc92ddafe1f6980`, 445.440 B — ⚠️ **JANGAN install updater ini** (lihat §6: pakai updater laptop `34b5b7f3…` seperti pola batch 5+6/8).
- **Version resource (dari PE binary, bukan Cargo.toml):** FILEVERSION + PRODUCTVERSION `(0, 1, 56, 0)` = 0.1.56.0, kedua exe.
- **DLL paket:** `WebView2Loader.dll` `86545b66…` (dist-next9) + `libunwind.dll` `4b8f8c16…`, 92.160 B (llvm-mingw x86_64) — keduanya SAMA dengan hash laptop yang sudah terverifikasi.
- **Tes:** lib **145 passed + 1 ignored**, helper 2, core 26, **0 failed** (`docs/batch56-fix9/run-fix9.log`). Baseline batch 8: lib 147 — turun 2 karena 2 tes snap dihapus (bukan regresi).
- **Mock:** `docs/batch56-fix9/strip-fix9-frames.png` (+ `gen-frames.py`) — skema geometri jujur, BUKAN screenshot.

## 1. Per item

### Item 1 — COVER CENTER_CROP ke rect kelihatan (INTI batch 9)
- **Akar:** build batch 8 menggambar cover nempel ke kartu (translate+clip, `cover = [card_left+shift, card_left+card_w+shift]`). Di video Resona, celah 108 px kartu 240 px nunjukin foto `[72..180]` — TENGAH foto (template-match err 9,0; prediksi translate+clip 132, center 66). Subjek tetap utuh di tengah celah.
- **Perbaikan (`peel_rects`, lib.rs:1293; call site draw.rs 1995/4175/7422):** cover digambar selebar kartu penuh, tengahnya di tengah rect kelihatan: `vis_left = max(card_left, view_left)`, `vis_right = min(card_left+card_w, view_right)`, `vis_center = (vis_left+vis_right)/2`, `cover = [vis_center − card_w/2, vis_center + card_w/2]`, di-clip ke rect kelihatan. Parameter `shift` dihapus dari signature. Kartu utuh → cover == rect kartu (identik perilaku lama).
- **Bukti:** tes baru `peel_rects_cover_center_di_rect_kelihatan` — (a) utuh: cover `[200, 380]` center 290; (b) setengah keluar kiri: vis 90, cover `[55, 235]` center 145; (c) setengah keluar kanan: vis 90, cover `[765, 945]` center 855; (d) celah 108/240 (kasus Resona §27): vis 108, cover `[-66, 174]` center 54. Semua assert `cover_center == vis_center`, lebar cover == `card_w`, alpha 1.0. Mock frame 4 menunjukkan jendela foto `[32..140]` (pusat 86) vs lama `[64..172]`.
- **Belum terbukti live:** cover benar-benar ter-center di celah saat drag/scroll di laptop; butuh mata Mr Wan.

### Item 2 — HAPUS parallax
- **Akar:** `strip_cover_parallax` (lib.rs:1271) menggeser cover ∓20 px di dalam kartu pas drag — cover ketinggalan gerak di dalam kotak, padahal Resona cover nempel 1:1 (kode sendiri sudah menulis "Resona tidak mengandalkan parallax"). Tersangka utama rasa "nggak kerasa".
- **Perbaikan:** fn dihapus + 4 call site draw.rs (1969, 4149, 4571, 7404) + blok `drag_dx` tak terpakai. Bonus: `shift` di strip album artis (draw.rs:4607, `cov = rect(cr.left + shift, …)`) → `cov = cr` (kalau tidak, tidak compile — referensi shift yang tidak ada di daftar brief). Komentar diperbarui (draw.rs 1931–1936, 4128–4134, 4556–4559, 7101–7105, 7380–7383; mod.rs:885).
- **Bukti:** grep `strip_cover_parallax` di `src/` = nol hasil (yang tersisa hanya kata "parallax" di komentar historis "parallax DIHAPUS"). `cargo test` hijau.
- **Belum terbukti live:** tidak ada sisa geser cover yang kelihatan saat drag.

### Item 3 — LABEL tanpa fade
- **Akar:** `peel_label_alpha` (lib.rs:1323) menghilangkan label di bawah 45% kelihatan — serpihan teks hilang. Di Resona label kepotong biasa, kiri, tanpa fade (frame t=1 dtk: "Biar Kita" kepotong tengah kata, terang penuh).
- **Perbaikan:** fn dihapus + call site draw.rs (2004, 4175, 7436); label digambar alpha 1.0 selalu, guard `if label_a > 0.0` dibuang. `draw_category_card` kehilangan param `shift` + `label_a` (signature kini `(r, cat, idx, alpha)`).
- **Periksa label rect (temuan worker):** rect layout label dari `peel_label_rects` SENGAJA tetap rect kartu penuh — DrawText me-layout dari tepi kiri rect, jadi memotong tepi kiri rect akan me-restart judul di tepi view (bukan memotong tengah kata seperti Resona). Potongan ke rect kelihatan sudah dikerjakan DrawText CLIP (mod.rs:3098, `D2D1_DRAW_TEXT_OPTIONS_CLIP`) + clip strip selevel (`PushAxisAlignedClip(strip_r)` = view, aktif selama loop) di ketiga site. Label tampak hanya di irisan keduanya, alpha 1.0.
- **Bukti:** grep `peel_label_alpha` di `src/` = nol hasil; tes label-alpha lama dihapus, diganti assert alpha 1.0 di tes center.
- **Belum terbukti live:** label kepotong tengah kata tanpa fade di kartu parsial; tidak ada tabrakan teks di celah sempit.

### Item 4 — HAPUS alpha tepi
- **Akar:** `strip_card_reveal` (lib.rs:1251) mengembalikan alpha `0.45 + 0.55*frac` — kartu tepi meredup sampai 0,45. Di video, kartu tepi Resona terang penuh.
- **Perbaikan:** kembalikan `(vis, 1.0)` selalu; `0.45 + 0.55*frac` dihapus. Call site lain (draw.rs 2199, 4588 — cuma pakai `vis_w`) tidak berubah.
- **Bukti:** tes `strip_peel_menyempit_tanpa_redup_di_tepi` (alpha 1.0 di semua posisi termasuk di luar view); tes `strip_card_reveal` lama (`(180.0, 1.0)`) tetap lulus.
- **Belum terbukti live:** kartu tepi terang penuh di layar.

### Item 5 — GERAK PELAN
- **Akar:** chevron 600 ms/kartu vs Resona ~1,4 dtk/kartu (2,3x lebih cepat — efek lewat sebelum kerasa); wheel 300 ms/notch.
- **Perbaikan:** `STRIP_ANIM_MS` 600 → **1400**; `STRIP_WHEEL_ANIM_MS` 300 → **700** (proporsional 2,33x). Timer 16 ms tidak diubah. Komentar diperbarui (lib.rs:1212, mod.rs:880–881, actions.rs:3438, 3757).
- **Bukti:** tes `strip_anim_ease_in_out_mendarat_pas` di-angka-ulang ke durasi 1400 (tengah 700 ms = setengah jarak, q1 350 ms = 6,25%, q3 1050 ms = 93,75%) + assert 1400/700; komentar kick timer R1 dihitung ulang (frame pertama sesudah tunggu 250 ms: dulu 29%/98% → sekarang ~2% chevron / ~18% wheel).
- **Belum terbukti live:** rasa 1,4 dtk/kartu — hanya Mr Wan yang bisa memutus; kalau masih terasa salah, buktikan dari video kenapa sebelum ubah lagi.

### Item 6 — TANPA SNAP
- **Akar:** batch 8 snap ke rest setengah-step (0/98/294/490/686/756) — Resona tanpa snap, berhenti di mana jari lepas (offset diam arbitrary di frame: parsial kiri 35–229 px).
- **Perbaikan:** hapus `strip_snap` (lib.rs:1109), `strip_rest_next` (1150), `strip_rest_prev` (1165) + helper privat `strip_rest_candidates` + tesnya. Chevron (actions.rs:2252/2258): target = `(scroll ∓ step).clamp(0.0, max)` — geser tepat 1 step dari posisi apa pun. `strip_drag_end` (actions.rs:3817): animasi snap dihapus — lepas drag = scroll berhenti di situ (sudah ikut jari di `strip_drag_to`, sudah dijepit `[0, max]` di `strip_set_scroll`); klik <6 px tidak berubah. Fling/momentum: TIDAK ADA — grep `velocity|fling|inertia|momentum` di `src/` = nol hasil; `strip_drag_to` set scroll langsung tanpa kecepatan.
- **Bukti:** grep `strip_snap|strip_rest_next|strip_rest_prev|strip_rest_candidates` di `src/` = hanya komentar penanda penghapusan; tes snap/rest dihapus (lib 147 → 145); sweep referensi "snap"/"rest" lain di `src/app/` selesai — yang tersisa hanya engine `snapshot()` (tidak terkait strip). Tidak ada snap hero/komponen lain.
- **Belum terbukti live:** berhentinya drag tanpa snap; chevron mendarat tepat ±1 step dari posisi arbitrary.

### Item 7 — PARSIAL UJUNG SUBSTANSIAL
- **Akar:** `STRIP_PEEK_W` 16 px — di rest ujung, kartu berikutnya cuma ngintip 16 px di belakang pill 40 px (praktis tidak kelihatan). Parsial Resona terukur 50–90 px di frame (§23/§27).
- **Perbaikan:** `STRIP_PEEK_W` 16 → **64** (di dalam kisaran 50–90 px; di ujung strip pun kartu berikutnya masih kelihatan 64 px, 24 px di antaranya di luar pill). Lebar kartu berubah: S1 184 → **172**, S2 254 → **242**, S3 282 → **270** (step 184/254/282); playlist 3-kolom 249,33 → **233,33** (step 245,33); max scroll S1 (8 lagu) 756 → **660**; S2 1016 → **940**; S3 1164 → **1052**.
- **Bukti:** tes `strip_peek_kartu_berikutnya_terpotong_16px` → `…_64px` (card 172, step 184, max 660, playlist 233,33); tes `strip_tanpa_snap_parsial_kedua_tepi_di_tengah_slide` (tengah slide chevron 0→184, scroll 92: kiri #1 80 px, kanan #5 156 px; akhir scroll 184: #6 masuk 64 px = peek).
- **Belum terbukti live:** apakah 64 px cukup terasa sebagai isyarat geser di ujung.

## 2. Yang TIDAK berubah (sengaja)
- Pill slide 40 px: bg 0,45 / glyph 0,75 diam, fade 0,25 selama animasi (batch 8).
- Step 184, gap 12, easeInOutCubic, timer kick 16 ms.
- Detail pages tetap vertikal (tidak disentuh). Strip kategori Browse (`draw_category_card`) TIDAK ikut CENTER_CROP — cover tetap nempel kartu (tanpa parallax); center-crop hanya strip lagu Home sesuai brief. (Lihat §5 butir 5.)
- `strip_drag_dx` kini hanya ditulis di `src/app/actions.rs` dan tidak dibaca lagi di `draw.rs` (field `pub`, tanpa warning) — kandidat bersih-bersih, dibiarkan karena di luar item 1–7.

## 3. Verifikasi koordinator (independen, bukan klaim worker)
- Kedua worktree worker diverifikasi sebelum integrasi: `fix9-w1` commit `31d7a5d` (tes lib 147/helper 2/core 26, 0 gagal — dijalankan sendiri); `fix9-w2` commit `86d1ba1` (tes lib 145/helper 2/core 26, 0 gagal — dijalankan sendiri). Nol hunk bersama: diff w1 tidak menyentuh `STRIP_ANIM_MS`/`STRIP_WHEEL_ANIM_MS`/`STRIP_PEEK_W`/`strip_snap`; diff w2 tidak menyentuh `peel_rects`/parallax/label-fade/`strip_card_reveal`.
- Merge `b93a9ed`: 4 file, +370/−454 vs `a2ca09c`. Satu konflik (komentar `draw.rs`, 3 hunk) diselesaikan koordinator — gabungan kedua kebenaran, tanpa menyebut parallax/fade sebagai perilaku aktif.
- `cargo test` penuh di tree hasil merge: **lib 145 + 1 ignored, helper 2, core 26, 0 failed** (`run-fix9.log`).
- Build release: `cargo build --offline --release --target x86_64-pc-windows-gnullvm --bin Oasis --bin oasis-updater` (PATH += `~/workspace/.tools/llvm-mingw/bin` — build pertama gagal karena linker `x86_64-w64-mingw32-clang` tidak ada di PATH; resep dari `run-fix8.log`). 4 warnings — semua pre-existing (romanize pola duplikat, `mut` lib.rs:33, `Duration` tak terpakai di oasis-updater, K256) — nol warning baru dari batch 9.
- Version resource dari PE binary: `(0, 1, 56, 0)` kedua exe.
- Mock `strip-fix9-frames.png` dibaca koordinator: frame 1–3 konsisten dengan angka tes (t=0: #5 peek 64, jendela foto `[54..118]`; t=700: #1 80 px, jendela `[46..126]`; t=1400: #6 peek 64); frame 4: garis pusat foto vs pusat celah segaris di BARU, selisih 64 px di LAMA.
- Wine: **TIDAK BISA dicoba** — `wine` tidak terinstall di VM ini (`timeout: failed to run command 'wine': No such file or directory`). Bukan gagal DXGI seperti batch 7/8 — render tidak pernah jalan. Jangan klaim hasil render apa pun.

## 4. PERUBAHAN PERILAKU — butuh ACC Mr Wan sebelum install
1. **Chevron 1400 ms per kartu** (dulu 600 ms) — semua strip: Home, playlist, Browse kategori, album artis (durasi dipakai bersama, lihat butir 9).
2. **Wheel 700 ms per notch** (dulu 300 ms).
3. **Tidak ada snap sama sekali** — lepas drag = berhenti di situ; tidak ada lagi posisi rest; chevron mendarat tepat ±1 step dari posisi apa pun (bukan dari rest ke rest).
4. **Kartu lebih kecil + peek lebih lebar** — S1 184→172, S2 254→242, S3 282→270; playlist 249,33→233,33; peek ujung 16→64 px; max scroll S1 756→660.
5. **Cover ter-center di celah** — subjek foto tetap di tengah bagian yang kelihatan (dulu foto nempel ke kartu + parallax ±20 px pas drag).
6. **Label tidak lagi fade** — judul kepotong tengah kata di kartu parsial (dulu hilang di bawah 45%).
7. **Kartu tepi terang penuh** — tidak ada lagi redup 0,45 di tepi.
8. **Tidak ada parallax** — cover tidak lagi bergeser di dalam kotak pas drag.
9. **Efek samping: chevron Browse kategori + album artis ikut 1400 ms** — `STRIP_ANIM_MS` dipakai bersama lewat `strip_anim_start`; jarak lompatnya tidak berubah (view−40), tapi durasinya ikut melambat. Kalau mau mereka tetap 600 ms, perlu durasi sendiri (belum dibuat — butuh keputusan).
10. **Strip kategori Browse TIDAK ikut center-crop** — cover di sana tetap nempel kartu (tanpa parallax). Kalau Mr Wan mau center di sana juga, itu batch berikutnya.

## 5. Honest gaps — BELUM terbukti, butuh laptop + mata Mr Wan
- Semua 7 item baru terbukti di unit test + hitungan geometri + mock. **Rasa slide** (apakah sekarang "kerasa" seperti Resona) hanya bisa diputus Mr Wan live — mock bukan bukti rasa.
- Durasi 1400 ms dari ukur video (~1,4 dtk/kartu, drag kontinyu) — chevron 1,4 dtk bisa terasa lambat kalau ekspektasinya beda; belum ada patokan live.
- Label clip tengah kata di celah sempit + tidak ada tabrakan teks — belum dilihat live.
- RAM saat muter <80 MB tetap belum diukur (bukan cakupan batch ini).
- `strip_drag_dx` field kini mati suri (ditulis, tidak dibaca) — bukan bug, tapi utang bersih-bersih kecil.
- Updater rebuild `e0ac4b66…` ≠ updater laptop `34b5b7f3…` (nondeterminisme rebuild, pola yang sama seperti batch 5/8) — install HARUS pakai updater laptop, bukan yang ini.

## 6. Paket install (siap, MENUNGGU ACC terpisah — JANGAN install sebelum ACC)
- `target/x86_64-pc-windows-gnullvm/release/Oasis.exe` — `4d172877…`, 4.341.760 B.
- Updater LAPTOP `34b5b7f3…` (445.440 B, sudah di laptop — JANGAN ganti dengan rebuild `e0ac4b66…`).
- `WebView2Loader.dll` `86545b66…` + `libunwind.dll` `4b8f8c16…` (92.160 B) — hash sama dengan laptop; tidak perlu ganti kalau sudah ada di sana.
