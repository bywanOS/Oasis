# INVESTIGASI — Efek sliding/singkap (peel) "kureng" sesudah batch 7 — Oasis 0.1.56 fix batch 8

- Tanggal: 2026-12-17 (verdict Mr Wan 04:00 WIB, verbatim: *"kureng cuy, nggk ada efek ketika dislide tuh. paling samping paling mngecil lebarnya stelahnya kecil setelahnya nggk terlalu kecil dan paling kanan yang dislide utuh gtu cuy..."*)
- Repo: `~/workspace/music-player-bywan-fix7-w1`, commit **`71c36bb`** (batch 7, exe `b55eb081...`, live di laptop Mr Wan sejak 2026-12-17 03:27 WIB)
- Sifat: investigasi saja — **tidak ada kode yang diubah, tidak ada commit**.
- Yang dibaca: `src/lib.rs` (peel/strip), `src/app/draw.rs` (3 situs peel + `draw_song_strip`), `src/app/actions.rs` (driver animasi + semua jalur slide), `src/app/mod.rs` (WM_TIMER / wheel / drag / keyboard), spek `~/workspace/proactivity/oasis-home-fix-0156.md` §10/§12/§18–20, laporan batch 7 (`docs/batch56-fix7/INVESTIGASI.md`, `REPORT-0156-fix7.md`, `gen-frames.py`), video referensi Resona `~/workspace/user/media_library/video/7e/7e5b1e4ae8dcb4721bf90afa445391cf7679dbd5a478a2457873001d17c0346b.mp4` (23,72 dtk, 1280×832, 50 fps — frame diekstrak 1 fps + diukur programatik), screenshot live batch 7 `~/workspace/clipcut-merge-patch/oasis-batch7-home.png` (1312×801, diukur pikselnya).
- Skrip hitung (replikasi eksak rumus lib): `/tmp/resona/angka.py`; ukur video: `/tmp/resona/measure.py`, `measure2.py`, `speed.py`; ukur screenshot: `/tmp/resona/shot.py`.

## Ringkasan eksekutif

Batch 7 memperbaiki tiga hal yang benar (strip selalu ada, peek 48 px, animasi 600 ms easeInOut, chevron 1 kartu, wheel beranimasi) — tapi verdict Mr Wan tetap "kureng, nggk ada efek". Investigasi ini menemukan **lima akar yang saling menumpuk**, semuanya terukur dari kode + terbukti di screenshot live:

1. **Kartu masuk tidak pernah jadi celah.** Lebar minimum kartu yang masuk = **48 px** (27% dari kartu 176 px) — ia *mulai* dari 48 px saat diam dan hanya membesar. "Melebar dari celah" secara harfiah tidak pernah terjadi buat kartu masuk; celah tipis (0–20 px) cuma dilewati kartu yang *keluar*, itu pun cuma ~107 ms dari 600 ms.
2. **Timer 250 ms memakan animasi.** `tick()` cuma jalan dari `WM_TIMER`, dan timer idle = 250 ms; `strip_anim_start` tidak me-re-arm timer ke 16 ms. Akibatnya frame pertama animasi datang 0–250 ms terlambat — buat animasi wheel 300 ms/notch, frame pertama sudah melompat **29–98% jarak** (rata-rata 29%, worst-case 98% = praktis instan). Buat chevron/snap 600 ms, lompatan frame pertama 4–29%.
3. **Gradiennya satu anak tangga, bukan gradien.** Di posisi apa pun, yang menyempit cuma **SATU kartu per tepi**; kartu kedua dari tepi sudah lebar penuh 176 px. Urutan lebar dari tepi ke tengah saat diam: **48 → 176 → 176 → 176 → 176**. Tidak ada "setelahnya kecil, setelahnya nggak terlalu kecil" — lompatan antar kartu tetangga 128 px sekaligus.
4. **Pill menutupi 40 dari 48 px peek.** Pill chevron kanan (40 px, alpha 0,72, setinggi kartu, digambar DI ATAS strip) menutupi 83% celah peek. Yang kelihatan dari kartu berikutnya saat diam cuma **8 px** terang + 40 px bayangan redup (28%) di balik pill. Di screenshot live, peek terbaca sebagai "pill gelap", bukan "kartu berikutnya". Kartu masuk baru lepas sepenuhnya dari balik pill di scroll ≥ 168 px (89% gerakan, t ≈ 449 ms dari 600 ms).
5. **Diam itu asimetris.** Saat diam (snap), tepi kanan selalu peek 48 px, tepi kiri **flush 0 px** — kecuali di scroll maksimum (peek kiri 48 px). Resona saat diam menunjukkan kartu parsial di **kedua** tepi. Di Oasis, efek "singkap" cuma ada di kanan saat diam.

Ditambah dua temuan jalur: **chevron Browse/kategori + album artis masih lompat ~4 kartu/klik** (R3-c batch 7 tidak sampai ke sana, `actions.rs:2586-2603`), dan **tidak ada jalur keyboard** buat strip (←/→ = ganti lagu).

**Yang BUKAN akar (hipotesis diperiksa, gugur):** narrowing TIDAK satu sisi — `strip_card_reveal` simetris kiri-kanan (terbukti: tengah slide kiri 82 px + kanan 142 px bersamaan); vis/fade/label TIDAK absen di kartu masuk — alpha 0,60→1,00 + label fade diterapkan simetris; snap TIDAK langsung — snap dianimasikan 600 ms (yang lompat itu frame pertamanya, karena akar #2); angka mock batch 7 **TERVERIFIK persis** (tengah slide #1 = 82 px, #5 = 142 px).

---

## 1. Geometri dasar (S1 default, window 1312×801, rail 176 + NP 272)

Dari `draw_home` (`draw.rs:3678`) + `strip_card_w` (`lib.rs:1101-1104`):

| Parameter | S1 (rail 176, NP buka) | S2 (NP tutup) | S3 (rail ciut 64) |
|---|---|---|---|
| Lebar konten `w` | 832 | 1112 | 1224 |
| View strip (`w − PAD×2`) | 800 | 1080 | 1192 |
| Kolom (`card_cols`) | 4 | 4 | 4 |
| `card_w` = `strip_card_w(view, 4)` | **176** | **246** | **274** |
| Step (`card_w + GAP`) | 188 | 258 | 286 |
| Total 8 lagu / max scroll | 1492 / **692** | — | — |
| Playlist 3 kolom: `card_w` / step | **238,67** / 250,67 | — | — |

Rumus peek: `(view − 48 − 12 − (cols−1)×12) / cols` — 48 px peek + 1 gap sebelum kartu berikutnya. Verifikasi: `strip_card_w(800,4) = 176`, `strip_card_w(1080,4) = 246`, `strip_card_w(1192,4) = 274` — cocok dengan laporan batch 7.

**Catatan jujur soal screenshot live:** di `oasis-batch7-home.png` yang terukur justru **3 kartu penuh** (kartu ≈ 199 px, step ≈ 211 px), bukan 4 — karena saat capture rail lebih lebar dari default 176 (konten w ≈ 712 px → 3 kolom, `strip_card_w(680,3) = 198,67`). Mekanismenya identik (peek 48 px, pill 40 px, sliver 8 px), cuma jumlah kolomnya beda. Jadi angka S1 di laporan ini adalah geometri *default*; geometri *live saat capture* = 3 kolom. Keduanya dihitung di bawah, dan kesimpulannya sama.

---

## 2. Tabel lebar kartu per posisi — Mix lagu, S1 (card 176, step 188, view 800)

Kolom: `#i, left (px, koordinat strip), vis (lebar kelihatan px), alpha, label_a`. Dihitung dari `strip_card_reveal` (`lib.rs:1150-1167`) + `peel_label_alpha` (`lib.rs:1222-1236`).

### 2.1 Posisi DIAM (snap ke batas kartu)

| scroll | Kartu-kartu yang tergambar (vis px) |
|---|---|
| 0 | #1 176 (1,00/1,00), #2 176, #3 176, #4 176, **#5 48 (0,60/0,00)** |
| 188 | #2 176, #3 176, #4 176, #5 176, **#6 48 (0,60/0,00)** |
| 376 | #3 176, #4 176, #5 176, #6 176, **#7 48 (0,60/0,00)** |
| 564 | #4 176, #5 176, #6 176, #7 176, **#8 48 (0,60/0,00)** |
| 692 (max) | **#4 48 (0,60/0,00)**, #5 176, #6 176, #7 176, #8 176 |

Bacaan: di **semua** posisi diam hasil snap, yang parsial cuma SATU kartu (48 px, alpha 0,60, label hilang) — selalu di kanan, kecuali di max scroll (parsial di kiri). Tepi kiri flush 0 px di 4 dari 5 posisi diam. **Tidak ada posisi diam dengan kartu parsial di kedua tepi.**

### 2.2 TENGAH slide chevron (scroll 0 → 188, 600 ms easeInOutCubic)

| t | scroll | #1 keluar | #2–#4 | #5 masuk |
|---|---|---|---|---|
| 0 ms | 0 | 176 | 176 | **48** (0,60) |
| 150 ms | 11,8 | 164 | 176 | 60 (0,64) |
| 250 ms | 54,4 | 122 | 176 | 102 (0,77) |
| **300 ms** | **94** | **82 (0,71/0,01)** | 176 | **142 (0,89/1,00)** |
| 350 ms | 133,6 | 42 | 176 | **176** (penuh) |
| 450 ms | 176,2 | **0** (keluar) | 176 | 176 |
| 600 ms | 188 | — | 176 | 176, #6 masuk 48 |

**Verifikasi mock batch 7: COCOK PERSIS.** `gen-frames.py` mengklaim tengah slide (t=300 ms, scroll 94) kartu #1 = 82 px dan #5 = 142 px — hitungan ulang dari `strip_anim_pos` + `strip_card_reveal` menghasilkan angka yang sama persis (82,0 / 142,0). Mock tidak salah; yang salah adalah asumsi bahwa angka-angka itu cukup untuk terasa.

### 2.3 Wheel per notch (60 px, TANPA snap — posisi diam bukan batas kartu)

| scroll | Kiri | Tengah | Kanan |
|---|---|---|---|
| 0 | #1 176 | #2–#4 176 | #5 48 |
| 60 | **#1 116 (0,81/0,64)** | #2–#4 176 | **#5 108 (0,79/0,45)** |
| 120 | **#1 56 (0,62/0,00)** | #2–#4 176 | **#5 168 (0,98/1,00)** |
| 180 | #2 176 | #3–#5 176 | #6 40 (0,57/0,00) |

Ini satu-satunya jalur yang meninggalkan posisi diam dengan kartu parsial di **kedua** tepi (scroll 60: kiri 116 + kanan 108; scroll 120: kiri 56 + kanan 168) — karena wheel tidak snap. Begitu chevron ditekan atau drag dilepas, snap mengembalikan ke tabel 2.1 (kiri flush).

### 2.4 Playlist strip S1 (card 238,67, step 250,67) — pola sama

| scroll | Kartu |
|---|---|
| 0 | #1–#3 238,67 penuh, **#4 48 (0,56/0,00)** |
| 125,3 (tengah) | **#1 113,4 (0,71/0,01)**, #2–#3 238,67, **#4 173,3 (0,85/0,89)** |
| 250,7 | #2–#4 238,67 penuh, #5 48 |

### 2.5 Gradien tepi → tengah (bukti "terlalu dangkal")

Lebar vis berurutan dari tepi ke tengah:

| Keadaan | Dari kanan | Dari kiri |
|---|---|---|
| Diam (scroll 0) | **48, 176, 176, 176, 176** | 176, 176, 176, 176, 48 |
| Tengah slide (scroll 94) | **142, 176, 176, 176, 82** | **82, 176, 176, 176, 142** |
| Wheel 1 notch (scroll 60) | 108, 176, 176, 176, 116 | 116, 176, 176, 176, 108 |

Di semua keadaan, penyempitan **jatuh dalam satu langkah**: kartu tepi 48/82/142 px, kartu berikutnya langsung 176 px penuh (lompatan 34–128 px antar kartu tetangga). Tidak ada kartu kedua/ketiga yang "kecil" lalu "nggak terlalu kecil" — yang ada cuma **satu anak tangga lalu datar**. Inilah yang dimaksud verdict "gradien terlalu dangkal": secara matematis bukan gradien sama sekali, melainkan satu diskontinuitas di tepi.

---

## 3. Akar #1 — Kartu masuk tidak pernah jadi celah (lantai 48 px)

Mekanisme peel (`peel_rects`, `lib.rs:1192-1221`) **bukan** fungsi yang menyempitkan kartu — ia mengembalikan rect layout penuh + mengukur irisan dengan viewport (`strip_card_reveal`, `lib.rs:1150-1167`). "Menyempit" = efek samping clip viewport. Konsekuensinya:

- **Kartu masuk** (kanan): vis minimum = `STRIP_PEEK_W` = **48 px** (`lib.rs:1099`), yaitu lebarnya saat diam. Selama satu slide chevron ia cuma membesar 48 → 176 px, dan mencapai penuh di scroll 128 (t = 342 ms). **Ia tidak pernah melewati keadaan celah tipis (0–20 px).** "Melebar dari celah" tidak pernah terjadi buat kartu masuk.
- **Kartu keluar** (kiri): vis 176 → 0, tapi zona celahnya singkat: vis < 48 px cuma selama t ≈ 342–449 ms (**~107 ms**), vis < 20 px cuma t ≈ 391–449 ms (**~58 ms**), lalu hilang total di t = 449 ms — padahal animasi jalan sampai 600 ms.
- **150 ms terakhir animasi chevron (t = 450–600 ms) = translasi murni**: tidak ada satu pun kartu yang parsial; semua kartu penuh, cuma bergeser. Separuh akhir animasi tidak mengandung efek peel sama sekali.

Perbandingan dengan Resona (§6): kartu masuk Resona melewati celah ~10 px (terukur di frame t≈7 dtk, kartu "Tidur…" baru ~10 px di tepi kanan) dan menghabiskan >1 dtk untuk tumbuh 0 → penuh. Di Oasis, "celah" terdangkal yang pernah dialami kartu masuk adalah 48 px — 27% dari lebar kartu, bukan celah.

---

## 4. Akar #2 — Kuantisasi timer 250 ms: animasi wheel praktis instan, chevron lompat di frame pertama

Rantai driver animasi:

1. Klik chevron / wheel / lepas drag → `strip_anim_start[_dur]` (`actions.rs:3745-3761`) — cuma mengisi `self.strip_anim = Some((kind, from, target, Instant::now()))` + `strip_anim_dur_ms`. **Tidak ada `SetTimer(16)` dan tidak ada `InvalidateRect` di sini.**
2. `tick()` (`actions.rs:4035-4049`) yang memajukan scroll via `strip_anim_pos` **hanya dipanggil dari `WM_TIMER`** (`mod.rs:2879-2882` — satu-satunya pemanggil `app.tick()` di seluruh kode).
3. Timer idle = **250 ms** (`SetTimer(hwnd, TIMER_TICK, 250, None)`, `mod.rs:1932`). Baru di dalam `tick()` timer di-re-arm ke 16 ms kalau `strip_animating` (`actions.rs:4098-4118`).

Jadi setiap animasi strip yang dimulai dari keadaan idle menunggu **0–250 ms** (rata-rata 125 ms, acak tergantung fase klik terhadap fase timer) sebelum frame pertamanya — dan `elapsed` dihitung dari `Instant` saat klik, jadi frame pertama langsung melompat ke posisi yang sesuai dengan waktu yang sudah berlalu:

| Animasi | Dead time | Scroll di frame pertama | Lompatan frame pertama |
|---|---|---|---|
| Chevron / snap 600 ms (target 188 px) | 0 ms | 0,0 px | 0% |
| | 125 ms (rata-rata) | 6,8 px | 3,6% |
| | 250 ms (worst-case) | **54,4 px** | **28,9%** |
| Wheel 300 ms/notch (target 60 px) | 0 ms | 0,0 px | 0% |
| | 125 ms (rata-rata) | 17,4 px | **28,9%** |
| | 250 ms (worst-case) | **58,9 px** | **98,1%** |

- **Wheel adalah korban terparah.** Satu notch wheel (60 px, 300 ms) pada worst-case selesai **98% dalam satu frame** — mata melihat lompatan, bukan gerakan. Pada rata-rata pun 29% jarak ditempuh dalam satu frame pertama, menyisakan ~175 ms gerakan yang terlihat. Notch-not
...[truncated 11023 chars]