# INVESTIGASI — Efek sliding/singkap (peel) "belum kerasa" — Oasis 0.1.56 fix batch 7

- Tanggal: 2026-12-17 (revisi Mr Wan 02:52 WIB: *"efek sliding nya belum cuy efek-efek sliding singkap gitu belum ada, belum kerasa"*)
- Repo: `~/workspace/music-player-bywan`, branch **fix6-w1** (commit `d5c5500`)
- Sifat: investigasi saja — **tidak ada kode yang diubah** dalam tugas ini.
- Catatan cabang: working tree saat investigasi masih di `batch5-base`; semua nomor baris di laporan ini diambil dari isi **fix6-w1** (`git show fix6-w1:<file>`), bukan dari working tree. Diff `batch5-base` → `fix6-w1` untuk `src/lib.rs` / `src/app/draw.rs` / `src/app/actions.rs` hanya menyentuh navigasi back (nav.rs + `DetailBack`), **kode peel/strip identik** di kedua branch — jadi temuan berlaku untuk build live batch 5+6.
- Bukti visual:
  - Screenshot live terbaru: `~/workspace/clipcut-merge-patch/oasis-batch56-home.png` (install batch 5+6, 2026-12-16 21:41 WIB, window 1312×801, PID 50060)
  - Video referensi Resona: `~/workspace/user/media_library/video/7e/7e5b1e4ae8dcb4721bf90afa445391cf7679dbd5a478a2457873001d17c0346b.mp4` (23,72 dtk, 1280×832, 50 fps)
  - Video Mr Wan sendiri (bukti batch 5 item 7, pra-batch-5): `~/workspace/user/media_library/video/35/35875c204781d55529dd884a9c2c76b6e8fb7bcd84662889a3a312fa3e2e9100.mp4` (12,77 dtk)

## Ringkasan eksekutif

Tiga temuan awal koordinator **semuanya TERKONFIRMASI** (§3), tapi ada satu temuan yang lebih besar dan mendahului ketiganya:

> **Di mode yang dibuka aplikasi (List — default), "Mix lagu" bukan strip sama sekali. Ia grid statis 2 kolom × 4 baris.** Tidak ada yang bisa digeser, tidak ada chevron, tidak ada peel. Seksi yang paling mungkin dia geser — Mix lagu, seksi pertama, paling atas, paling besar — memang tidak punya efek sliding untuk dirasakan.

Bahkan kalau dia pindah ke mode Card (seperti di videonya sendiri sebelum batch 5), peel tetap hampir tidak terlihat karena dua sebab geometri + satu sebab waktu: (1) kartu selalu mendarat tepat di batas kartu dan N kartu penuh mengisi view secara persis, jadi **di posisi diam tidak ada satu pun kartu setengah kelihatan di tepi**; (2) satu klik chevron melompat ~4 kartu dalam 300 ms dengan easeOutCubic yang menyelesaikan 70% jarak dalam 100 ms pertama — mata hanya melihat lompatan, bukan singkapan; (3) wheel biasa menggulir halaman vertikal, Shift+wheel satu-satunya jalur wheel dan tanpa petunjuk visual apa pun.

Perbandingan frame-demi-frame dengan video Resona membuktikan **"rasa" peel itu bukan soal rotasi/skala kartu** — kartu tepi Resona juga tidak berotasi, tidak miring, tidak menyusut; tinggi penuh, cuma terpotong viewport. Yang membuat Resona terasa: **gerakannya lambat dan kontinu (~1 kartu per 1,4 dtk), dan kartu terpotong selalu terlihat di kedua tepi bahkan saat diam**. Oasis punya kebalikannya di kedua sumbu itu: cepat + diskret, dan diam = kartu penuh semua.

---

## 1. Peta seksi Home di lebar 1312

### 1.1 Geometri konten di window 1312×801 (state S1 — rail lebar + NP kebuka, seperti screenshot live)

Dari `draw_main` (`src/app/draw.rs:699-710`, fix6) + `src/lib.rs:567-595`:

| Elemen | Hitungan | Nilai |
|---|---|---|
| Rail lebar | `layout_rail` (default 176) | 8..184 |
| `main_x` konten | `content_main_x` = 8 + 176 + 8 | **192** |
| Panel NP | `layout_now` 272 + 8 | 280 (1024..1304) |
| Lebar konten `w` (yang masuk `draw_home`) | 1304 − 192 − 280 | **832** |
| Area gambar konten | `top`=128 s.d. `bottom` = 801 − 84 − 16 | y 128..701 (tinggi 573) |
| `card_cols(832, 180, 4)` / `card_w` (`src/lib.rs:815-824`) | inner 800 → 4 kolom | **card_w = 191** |
| Grid List "Mix lagu" | `col_w` = (832 − 32 − 12) / 2 | 394; 4 baris × 64 px |

### 1.2 Urutan seksi Home (dari `draw_home`, `src/app/draw.rs:3440`, alur y dari atas)

| # | Seksi | Render di List (default) | Render di Card (`detail_view==1`) | Peel aktif? |
|---|---|---|---|---|
| 1 | Sapaan + mode ("Good evening" / "Rekomendasi umum · mode tamu") | teks | teks | — |
| 2 | Baris cari + tombol view (ikon `layout-list` = mode aktif List) | input | input | — |
| 3 | Hero carousel (5 lagu, 196 px, auto-slide 5 dtk, anim 300 ms easeInOut) | panel + cover kanan | sama | Bukan strip; efeknya slide+crossfade sendiri (`draw.rs:3760-3790`) |
| 4 | Chips mood (7 chip, 44 px) | baris chip, **terpotong** kalau tidak muat (`if cx + cw > x+w-PAD break`, `draw.rs:3930`) | sama | **Tidak** — tidak bisa di-scroll sama sekali |
| 5 | **"Mix lagu"** (judul seksi pertama server, 36 px) + 8 lagu pertama | **GRID 2 kolom × 4 baris** (`draw.rs:4019-4056`: baris 56 px, cover 44 + judul/artis) | **STRIP horizontal** `draw_song_strip` id 1000, kartu 191×191 (`draw.rs:4007-4014`) | **List: TIDAK ADA. Card: YA** (`peel_rects`, `draw.rs:1972`) |
| 6 | Quick picks (judul 40 px + lagu ke-9 dst, maks 10) | baris bernomor `song_row` (`draw.rs:4015-4024`) | **STRIP** id 1001 | List: tidak. Card: ya |
| 7 | Featured (kartu playlist pertama server, 212 px) | kartu besar statis | sama | Tidak — kartu tunggal, tidak digeser |
| 8 | Disematkan (hanya kalau ada lagu di-pin) | baris `song_row` | **STRIP** id 1002 (`draw.rs:4073-4080`) | List: tidak. Card: ya |
| 9 | Recommended artists (judul + link "Lihat artis", strip 112 px) | lingkaran 84 + nama | sama | **Tidak pakai peel** — pakai ScrollCraft (`draw.rs:2146-2220`): diameter mengecil + turun + redup berdasar jarak dari tengah viewport (`src/lib.rs:1228-1245`). Sesuai spek §10 (avatar dikecualikan dari peel) |
| 10 | Seksi lain (per seksi server): lagu + playlist | lagu = baris vertikal `song_row`; **playlist = STRIP horizontal SATU baris** (`draw.rs:4155-4290`, `StripKind::HomeSec`) | lagu = strip; playlist = strip (sama) | **Playlist: YA di kedua mode** (`peel_rects`, `draw.rs:4189`). Lagu: hanya Card |

### 1.3 "Mix lagu" di 1312 itu strip atau grid? — GRID (di keadaan live)

Bukti berlapis:

1. **Screenshot live** `oasis-batch56-home.png`: di bawah judul "Mix lagu" ada 8 kartu baris — Negoro Angin, Teh Hijau, Dunia Yang Nanti, All I Want for Christmas Is You, Jangan Paksa Rindu, Yang Terdalam, Bila Kau Tak Disampingku, Terbelah Jadi Dua — tersusun **2 kolom × 4 baris**, tanpa chevron `<`/`>` di tepi, tanpa kartu terpotong. Tombol view di baris cari menampilkan ikon `layout-list`.
2. **Kode**: `draw_home` bercabang di `detail_view` (`draw.rs:4007`): `if app.detail_view == 1 { draw_song_strip… } else { grid 2 kolom }`. Dan `detail_view == 1` adalah **Card**, `0` adalah **List**.
3. **Default = List**: `src/settings.rs:300` — `detail_view: 0` pada `Settings::default()`; dimuat di `src/app/mod.rs:1794` (`detail_view: settings.detail_view.min(1)`). Spek §2 juga mencatat default List. `detail_view` persisten di settings, jadi mode di screenshot adalah mode yang memang tersimpan/terbuka di laptopnya — List.
4. **Video Mr Wan sendiri** (bukti batch 5 item 7, direkam sebelum 14:01 WIB 16 Des): di situ Mix lagu **adalah strip Card** — chevron `<`/`>` setinggi kartu kelihatan di kedua tepi, 4 kartu + selipan kartu ke-5 di tepi kanan. Jadi dia **pernah** menggeser Mix lagu dalam mode Card. Tetapi keadaan live yang terfoto sesudah install batch 5+6 adalah List — dan keluhan 02:52 WIB datang sesudah install itu.

### 1.4 Seksi apa yang sebenarnya dia geser saat bilang "belum kerasa"?

Paling mungkin **"Mix lagu"**, dengan dua skenario yang keduanya bermuara ke kesimpulan yang sama:

- **Skenario A — dia di List (keadaan live saat ini):** yang dia coba geser adalah grid Mix lagu. Drag mouse di atas grid tidak menggerakkan apa-apa (tidak ada hit `StripDrag` yang didaftar — grid hanya mendaftarkan hit `HomeSong` per baris, `draw.rs:4019-4056`); wheel menggulir halaman; Shift+wheel diam (`strip_at` tidak menemukan strip di titik itu, `src/app/actions.rs:3416-3426`). Efeknya bukan "kurang terasa" — **secara harfiah tidak ada**.
- **Skenario B — dia pindah ke Card untuk mencoba (seperti di videonya):** strip memang bergerak, tapi peel-nya hampir tak terlihat karena §2 + §3 butir b/c di bawah (snap ke batas kartu, nol kartu terpotong saat diam, lompatan 760 px / 300 ms).

Seksi lain yang mungkin dia maksud jauh lebih kecil kemungkinannya: strip playlist seksi lain ada di bawah lipatan (perlu scroll halaman dulu), Quick picks juga di bawah lipatan, strip artis memang bukan peel (ScrollCraft, dan spek mengecualikannya). Hero bukan "strip" yang digeser manual — auto-slide 5 dtk. Jadi **Mix lagu adalah tersangkanya**, dan akar #1 (§5) adalah mode List.

---

## 2. Tabel jalur geser — apakah strip bergerak, apakah animasi per-frame, berapa lama peel terlihat

Berlaku untuk strip yang **benar-benar ada** (mode Card untuk strip lagu; kedua mode untuk strip playlist; strip artis; strip kategori Browse — bukan Home). Di List, baris "Mix lagu / Quick picks / lagu seksi" **tidak punya jalur geser sama sekali**.

| Jalur geser | Strip bergerak? | Animasi per-frame (interpolasi) atau lompat? | Durasi | Berapa lama state peel terlihat mata? | Bukti kode (fix6) |
|---|---|---|---|---|---|
| **Drag mouse** (tekan + seret di atas strip) | **Ya, 1:1 per piksel** — `strip_set_scroll(start_scroll − dx)` tiap `WM_MOUSEMOVE` | Per-frame kontinu selama jari menekan (redraw tiap mousemove via `InvalidateRect`); **bukan animasi waktu** — posisi = posisi jari | Selama drag berlangsung (detik, tergantung pengguna) | **Satu-satunya jalur di mana peel kelihatan lama** — kartu tepi menyempit/melebar mengikuti jari, parallax cover ±16 px ikut `drag_dx` | `mod.rs:2428-2438` (`WM_MOUSEMOVE` → `drag_to`); `actions.rs:3068-3076` (`drag_to` → `strip_drag_to`); `actions.rs:3739-3747` (`strip_drag_to`); `actions.rs:2237-2243` (`StripDrag` mulai, batalkan anim); `lib.rs:1123-1129` (`strip_cover_parallax`: `(−drag_dx×0,12)`, clamp ±16) |
| **Lepas drag** | Ya — snap ke kartu utuh terdekat | **Animasi 300 ms, easeOutCubic**, tick 16 ms (~60 fps) selama animasi | **300 ms** | ~300 ms, tapi 70% jarak ditempuh dalam 100 ms pertama (lihat §3c) | `actions.rs:3749-3781` (`strip_drag_end` → `strip_snap` → `strip_anim_start`); `actions.rs:3728-3738`; `lib.rs:1075-1084` (`strip_snap`); `lib.rs:1085` (`STRIP_ANIM_MS = 300`); `lib.rs:1090-1099` (`strip_anim_pos`, easeOutCubic); `actions.rs:4011-4022` (tick majukan anim) |
| **Shift+wheel** (wheel vertikal + Shift) | **Ya, kalau kursor tepat di atas strip** — dan **hanya jalur wheel yang menggerakkan strip** | **Lompat langsung** — `strip_set_scroll` dipanggil sekali per notch, tanpa `strip_anim_start`, tanpa interpolasi | 0 ms (instan, 1 frame) | **~0 ms** — tidak ada fase antara; kartu tepi langsung di posisi snap-nya (atau di posisi antara yang statis) | `actions.rs:3428-3435` (`strip_wheel_h`: `strip_set_scroll(kind, cur + delta/2.0)`); `mod.rs:2580-2584` (Shift → `strip_wheel_h`); `actions.rs:3416-3426` (`strip_at` dari `strip_rects`) |
| **Trackpad / tilt-wheel** (`WM_MOUSEHWHEEL`) | Ya, sama seperti Shift+wheel | **Lompat langsung**, sama | 0 ms | ~0 ms | `mod.rs:2612-2630` → `strip_wheel_h` yang sama |
| **Wheel biasa** (tanpa Shift) | **TIDAK — strip diam.** Wheel menggulir **halaman vertikal** (`list_scroll`) | — | — | 0 ms (tidak pernah) | `mod.rs:2571-2611` (`WM_MOUSEWHEEL`: Shift → strip; kalau tidak → `list_scroll -= delta/2.0`, atau `np_scroll` kalau di atas panel NP) |
| **Chevron kiri/kanan** (pill `>`/`<` setinggi kartu) | Ya | **Animasi 300 ms, easeOutCubic**, tick 16 ms | **300 ms** | ~300 ms, 70% dalam 100 ms pertama; **lompatan satu klik = `view − 40` ≈ 760 px ≈ 4 kartu** | `actions.rs:2244-2250` (`StripLeft`/`StripRight`: `step = (view − 40).max(step)`, `strip_anim_start`); `draw.rs:2104-2117` (pill digambar hanya `if max > 0.0`, hanya arah yang masih bisa jalan); `lib.rs:883-896` (`slide_pill_rect`, setinggi strip, lebar 40) |
| **Keyboard ← / →** | **TIDAK** | — | — | 0 ms | `mod.rs:2773-2776`: `VK_RIGHT` → `next_track(false)`, `VK_LEFT` → `prev_track()` — **ganti lagu, bukan geser strip**. Tidak ada jalur keyboard untuk strip di mana pun |

Catatan tambahan untuk tabel di atas:

- **Chevron tidak selalu ada**: pill hanya digambar kalau `max > 0` (`draw.rs:2104`), dan hanya satu arah yang masih bisa jalan (kiri hanya kalau `scroll > 0`, kanan hanya kalau `scroll < max`, `draw.rs:2110-2116`). Di posisi awal (`scroll = 0`) hanya pill `>` kanan yang tampil.
- **Drag di List = klik lagu**: karena grid List tidak mendaftarkan `StripDrag`, mousedown di atas baris lagu langsung mengenai hit `HomeSong` (play). Jadi "coba drag Mix lagu" di List bukan cuma diam — ia malah memutar lagu.
- **Timer**: tick dipercepat ke 16 ms hanya selama `strip_animating` (`actions.rs:4055-4072`); di luar itu 250 ms. Jadi animasi 300 ms memang jalan ~60 fps — masalahnya bukan frame rate, melainkan durasi + jarak + easing (§3c).
- **Parallax hanya saat drag**: `shift = strip_cover_parallax(drag_dx)` (`draw.rs:1939-1944`, `4161-4163`, `7418-7422`); `drag_dx` di-nol-kan di luar drag (`strip_drag_dx = 0.0` saat lepas, `actions.rs:3757`). Jadi **chevron dan wheel tidak punya parallax sama sekali** — cover tidak bergeser relatif terhadap kartu di dua jalur itu; satu-satunya yang berubah adalah posisi kartu terhadap viewport.

---

## 3. Verifikasi 3 temuan awal (dengan nomor baris + kutipan kode)

Semua nomor baris = branch **fix6-w1**. (Tugas menyebut `strip_wheel_h` di `actions.rs:3423` — di fix6 nomor persisnya **3428**; selisih 5 baris dari edit batch 6 di sekitar `go_back`. Isinya sama.)

### 3a. `strip_wheel_h` = Shift+wheel; wheel biasa scroll halaman vertikal, strip TIDAK geser — ✅ TERKONFIRMASI

`src/app/actions.rs:3428-3435`:

```rust
pub fn strip_wheel_h(&mut self, delta: f32, x: f32, y: f32) {
    if let Some(kind) = self.strip_at(x, y) {
        let cur = self.strip_scroll(kind);
        self.strip_set_scroll(kind, cur + delta / 2.0);
    }
}
```

Pintu masuknya hanya dua — keduanya mensyaratkan Shift atau pesan horizontal:

`src/app/mod.rs:2571-2611` (`WM_MOUSEWHEEL`):

```rust
// v0.1.52: Shift+wheel = scroll horizontal
// (konvensi Windows) — strip di bawah kursor
// yang digeser, bukan list vertikal.
if (wparam.0 & 4) != 0 {
    app.strip_wheel_h(delta, x, y);
} else if ...
    app.list_scroll = (app.list_scroll - delta / 2.0).max(0.0);
```

`src/app/mod.rs:2612-2630` (`WM_MOUSEHWHEEL` — trackpad/tilt): langsung `app.strip_wheel_h(delta, x, y)`.

Tiga hal yang memperburuk temuan ini:

1. **Tidak ada petunjuk visual.** Tidak ada teks, tooltip, atau isyarat di UI bahwa Shift+wheel menggeser strip. Satu-satunya isyarat "bisa digeser" adalah pill chevron — yang hanya muncul di mode Card, hanya kalau `max > 0`, dan hanya di strip yang sedang terlihat.
2. **Satu notch = 60 px, lompat instan.** `delta` wheel standar = 120 → `delta / 2.0` = 60 px per notch, `strip_set_scroll` langsung tanpa animasi (`actions.rs:3432`). Tidak ada `strip_anim_start` di jalur ini.
3. **Harus tepat di atas strip.** `strip_at` (`actions.rs:3416-3426`) mencari di `strip_rects` — rect yang dicatat tiap draw (`draw.rs:2094-2102`, `4256`, `7474`). Kursor 1 px di luar strip (mis. di atas judul seksi atau di celah antar-seksi) → Shift+wheel tidak berbuat apa-apa. Dan di mode List, Mix lagu **tidak pernah** masuk `strip_rects`, jadi Shift+wheel di atas Mix lagu pun diam.

### 3b. `peel_rects` mengembalikan rect kartu LEBAR PENUH; penyempitan hanya lewat CLIP + fade + shift cover ±16 — kartu tidak pernah berubah bentuk — ✅ TERKONFIRMASI

`src/lib.rs:1145-1173`:

```rust
pub fn peel_rects(
    card_left: f32, card_top: f32, card_w: f32,
    view_left: f32, view_right: f32, shift: f32,
) -> ((f32, f32, f32, f32), (f32, f32, f32, f32), f32, f32) {
    let (vis, alpha) = strip_card_reveal(card_left, card_w, view_left, view_right);
    (
        (card_left, card_top, card_left + card_w, card_top + card_w),   // rect kartu = LEBAR PENUH
        (card_left + shift, card_top, card_left + card_w + shift, card_top + card_w), // cover penuh + shift
        vis, alpha,
    )
}
```

Dan `strip_card_reveal` (`src/lib.rs:1106-1122`) hanya menghitung irisan dengan viewport:

```rust
let vis = (card_left + card_w).min(view_right) - card_left.max(view_left);
let vis = vis.clamp(0.0, card_w);
let frac = if card_w > 0.0 { vis / card_w } else { 0.0 };
(vis, 0.45 + 0.55 * frac)
```

Yang terjadi di call site (`draw.rs:1971-1972`, `4189`, `7449` — tiga situs peel):

- **Rect kartu digambar penuh** (`let r = rect(rt.0, rt.1, rt.2, rt.3)`), lalu **clip strip** (`PushAxisAlignedClip` ke `strip_r`, `draw.rs:1946-1956`) yang memotong kelebihannya di tepi viewport. Kartu tidak di-scale, tidak di-skew, tidak dirotasi — tidak ada `rotate`/`skew` di jalur peel mana pun (satu-satunya `Rotate` di `draw.rs:10013` adalah komentar di fungsi lain, bukan peel).
- **Cover digambar selebar kartu penuh + `shift`**, lalu terpotong clip kartu (`push_rounded_clip(r, RADIUS)`, `draw.rs:2009`). `shift` berasal dari `strip_cover_parallax` (`src/lib.rs:1123-1129`): `(-drag_dx * 0.12).clamp(-16.0, 16.0)` — **maksimal 16 px, dan hanya saat drag**.
- **Satu-satunya perubahan bentuk yang "dilihat" mata adalah lebar irisan + alpha** (0,45 di celah 0 px → 1,0 saat penuh) + label yang memudar (`peel_label_alpha`, `src/lib.rs:1175-1187`: 0 di bawah 45% kelihatan, penuh di 80%, smoothstep di antaranya) + scrim bawah 56 px (batch 5 item 7).

Dengan kata lain: secara matematis `peel_rects` **bukan** fungsi yang "menyempitkan kartu" — ia fungsi yang mengembalikan rect penuh + mengukur berapa yang kelihatan. "Menyempit" adalah efek samping dari clip viewport. Ini sesuai spek §10 ("lebar kelihatan dipotong clip strip"), tapi konsekuensinya: **kalau kartu tidak sedang melintasi tepi viewport, tidak ada efek sama sekali** — kartu tengah 100% identik diam atau bergerak. Satu-satunya kartu yang "ber-peel" adalah kartu yang sedang keluar/masuk di tepi, dan itu pun hanya selebar irisannya.

### 3c. Animasi cuma 300 ms; sesudah snap, yang tersisa cuma kartu tepi ter-clip statis — ✅ TERKONFIRMASI, dengan tambahan yang lebih tajam: di posisi diam TIDAK ADA kartu tepi ter-clip sama sekali

`src/lib.rs:1085`:

```rust
pub const STRIP_ANIM_MS: u128 = 300;
```

`src/lib.rs:1090-1099` (easing):

```rust
pub fn strip_anim_pos(from: f32, to: f32, elapsed_ms: u128, dur_ms: u128) -> f32 {
    if dur_ms == 0 || elapsed_ms >= dur_ms { return to; }
    let t = elapsed_ms as f32 / dur_ms as f32;
    from + (to - from) * (1.0 - (1.0 - t).powi(3))   // easeOutCubic
}
```

Tick (`src/app/actions.rs:4011-4022`):

```rust
if let Some((kind, from, to, start)) = self.strip_anim {
    let el = start.elapsed().as_millis();
    if el >= oasis::STRIP_ANIM_MS {
        self.strip_set_scroll(kind, to);
        self.strip_anim = None;
    } else {
        self.strip_set_scroll(kind, oasis::strip_anim_pos(from, to, el, oasis::STRIP_ANIM_MS));
        strip_animating = true;
    }
}
```

**Profil easeOutCubic — 300 ms itu jauh lebih singkat dari yang tertulis:**

| t (dari 300 ms) | Kemajuan jarak |
|---|---|
| 30 ms (t=0,1) | 27,1% |
| 100 ms (t=0,33) | **70,4%** |
| 150 ms (t=0,5) | 87,5% |
| 200 ms (t=0,67) | 96,3% |
| 300 ms | 100% |

Untuk lompatan chevron 760 px: **~535 px ditempuh dalam 100 ms pertama** (~5.350 px/dtk sesaat). Mata manusia tidak sempat membaca "kartu menyempit dari celah" — yang terbaca adalah lompatan. Bandingkan dengan durasi persepsi: efek "singkap" butuh kartu tepi menghabiskan waktu yang cukup lama di zona sempit (lebar kelihatan 0→191 px). Di animasi ini zona itu dilewati dalam puluhan milidetik.

**Dan sesudah snap, yang tersisa bukan "kartu tepi ter-clip statis" — melainkan TIDAK ADA kartu ter-clip.** Ini temuan tambahan dari investigasi (bukan di temuan awal):

- Snap membulatkan scroll ke kelipatan `step` (`strip_snap`, `src/lib.rs:1075-1084`: `((scroll / step).round() * step).clamp(0, max)`).
- `card_w` dihitung dari lebar view sehingga **sejumlah bulat kartu mengisi view secara persis**:
  - Strip lagu Card @ w=832: 4 kartu × 191 + 3 gap × 12 = **800 = view persis**. Scroll 0 → kartu ke-4 berakhir tepat di x = view. Scroll 203/406/609/812 → sama persis, kartu pertama mulai tepat di x = view kiri.
  - Strip playlist @ w=832: 3 kartu × 258,67 + 2 gap × 12 = **800 = view persis**. Sama.
- Akibatnya di **setiap posisi diam**, `vis` tiap kartu adalah 1,0 (penuh, alpha 1,0, label penuh) atau 0 (di luar viewport, di-skip). **Tidak ada kartu dengan vis 0 < frac < 1.** Peel — yang definisinya adalah kartu yang *sebagian* kelihatan — secara konstruksi **tidak pernah ada dalam keadaan diam**. Ia hanya ada selama 300 ms animasi atau selama jari menekan drag.

---

## 4. Perbandingan dengan video referensi Resona

Metode: ekstrak frame 1 fps dari video 23,72 dtk (1280×832), ukur posisi kartu strip "New albums for you" di frame t≈0 dtk vs t≈7 dtk (frame 640 px: kartu ≈ 95 px ≈ 190 px full-res, gap ≈ 5 px ≈ 10 px full-res).

### 4.1 Yang terukur di video Resona

| Aspek | Resona (terukur) | Oasis sekarang | Selisih |
|---|---|---|---|
| **Kecepatan geser** | Kartu "Selasa" (pohon) bergeser dari x≈510 ke x≈45 (skala 640) dalam 7 dtk → **~66 px/dtk @640 ≈ ~133 px/dtk full-res** | Chevron: 760 px / 300 ms ≈ **2.533 px/dtk**; wheel: lompat instan 60 px/notch | Resona ~**19× lebih lambat** dari chevron Oasis |
| **Waktu per kartu** | **~1,4 dtk per satu lebar kartu** (190 px ÷ 133 px/dtk) | Chevron: 1 kartu ≈ 75 ms; snap 300 ms untuk 4 kartu | Kartu tepi Resona menghabiskan **~1,4 dtk** di zona singkap; Oasis ~puluhan ms |
| **Jarak per gerakan** | Satu sapuan kontinu ~5 kartu dalam ~7 dtk, tanpa henti di tengah | Satu klik = 4 kartu lalu berhenti mati (snap); satu notch wheel = 60 px lalu berhenti | Resona: jauh + kontinu. Oasis: jauh + diskret |
| **Kartu terpotong saat DIAM** | **Selalu ada di kedua tepi**: frame t=0 — kartu kiri terpotong tengah kata ("qro'" dari judul), kartu kanan terpotong ("Se..." + sebagian cover); frame t=7 — sama, kedua tepi terpotong | **Tidak pernah ada** (§3c): N kartu penuh mengisi view persis; vis selalu 1 atau 0 | Ini isyarat visual "strip ini bisa digeser" + zona peel yang permanen — Oasis tidak punya |
| **Bentuk kartu tepi** | **Tidak berotasi, tidak miring, tidak menyusut.** Tinggi penuh, sama persis dengan kartu tengah; hanya lebarnya terpotong viewport. Gap antar kartu tetap | Sama persis: tinggi penuh, lebar terpotong clip | **SAMA — deformasi kartu BUKAN pembeda.** Jangan kejar rotasi/skala sebagai perbaikan utama |
| **Label kartu** | Di **bawah** cover (judul + tahun "2026" di bawah kartu), bukan overlay di atas cover. Label ikut terpotong bersama kartu saat kartu jadi celah | Overlay di atas cover (bawah kartu) + scrim 56 px + `peel_label_alpha` (hilang <45%) | Beda penempatan, tapi bukan akar "tidak kerasa" — label Oasis justru sudah ditangani batch 5 item 7 |
| **Easing / karakter gerak** | Tampak **linear/konstan** (sapuan drag pelan, kecepatan stabil selama detik) | easeOutCubic front-loaded (70% dalam 100 ms pertama) + snap diskret | Resona: mata bisa mengikuti satu kartu dari masuk sampai keluar. Oasis: mata kehilangan kartu di tengah lompatan |
| **Celah (gap) tepi** | Kartu masuk **dari celah di tepi viewport** — celah itu sendiri tidak digambar, tapi kartu yang muncul dari 0 px melebar terlihat jelas karena gerakannya lambat | Mekanisme sama (clip viewport), tapi terlalu cepat untuk dibaca | Mekanisme sama, **durasi** yang beda |
| **Arah** | Geser kiri (kartu baru masuk dari kanan), lalu di akhir video berbalik ke kanan | Sama (drag dua arah, chevron dua arah) | Sama |

### 4.2 Kesimpulan perbandingan

Yang membuat efek Resona **TERASA** bukanlah satu trik visual, melainkan tiga kondisi yang semuanya absen di Oasis:

1. **Waktu tinggal di zona peel lama** — tiap kartu menghabiskan ~1,4 dtk untuk melintasi tepi; mata sempat melihat kartu "melebar dari celah" dan "menyempit jadi celah" sebagai proses, bukan sebagai kedipan.
2. **Peek permanen** — kartu terpotong selalu kelihatan di kedua tepi, jadi efek singkap itu *keadaan*, bukan hanya *transisi*. Pengguna tahu strip bisa digeser sebelum menyentuhnya.
3. **Gerakan kontinu, bukan lompatan diskret** — tidak ada snap ke batas kartu yang memotong gerakan; kecepatan stabil dan lambat.

Yang **tidak** membedakan: rotasi, kemiringan, skala, tinggi kartu, gap, dan arah geser — semua itu sama antara Resona dan Oasis. Perbaikan batch 7 yang mengejar "kartu miring/berotasi" akan **menyimpang dari referensi** (dan dari spek §10 yang justru menegaskan kartu tepi tingginya sama persis).

Catatan jujur: video Resona adalah rekaman layar yang kemungkinan menunjukkan drag manual yang pelan (bukan animasi otomatis aplikasi) — jadi "133 px/dtk" adalah kecepatan tangan perekam, bukan konstanta desain Resona. Tetapi justru itu intinya: **efeknya terasa karena penggunanya menggerakkan strip secara perlahan dan kontinu** — dan Oasis hari ini tidak memberi jalur yang memungkinkan itu kecuali drag mouse yang ditekan terus, yang sesudah dilepas langsung di-snap 300 ms.

---

## 5. Ranking akar penyebab "belum kerasa" + rekomendasi perbaikan

### Akar #1 — Mode default List: Mix lagu adalah grid statis, bukan strip

- **Bukti:** `src/settings.rs:300` (`detail_view: 0`); `draw.rs:4007-4014` vs `4019-4056` (Card → `draw_song_strip`, List → grid 2 kolom); screenshot live 21:41 WIB (grid 2×4, ikon `layout-list` aktif, tanpa chevron); §1.3. Di List, tidak ada hit `StripDrag`, tidak ada entri `strip_rects` untuk Mix lagu — drag, Shift+wheel, dan chevron semuanya tidak ada / tidak berfungsi di seksi itu.
- **Kenapa ini #1:** ini satu-satunya akar yang membuat efek **nol secara harfiah**, bukan "kurang". Seksi yang dia geser (Mix lagu — pertama, paling atas, paling besar, yang dia rekam di videonya) adalah seksi yang justru tidak bisa digeser dalam mode yang dibuka aplikasi. Dua akar lain hanya menjelaskan kenapa efeknya lemah *di Card*; akar ini menjelaskan kenapa efeknya *tidak ada* di keadaan live.
- **Rekomendasi (pilih satu, jangan ketiganya):**
  - **R1-a (disarankan):** seksi lagu Home selalu strip, lepas dari `detail_view`. Di `draw_home` (`draw.rs:4007-4014`, `4015-4024`, `4143-4154`), panggil `draw_song_strip` tanpa syarat `detail_view == 1` untuk seksi pertama + Quick picks + lagu seksi lain; `detail_view` List tinggal mengatur halaman detail (tempat ia memang dirancang). Ini memperbaiki akar tanpa mengubah default global.
  - **R1-b (alternatif):** ubah default `detail_view` 0 → 1 di `src/settings.rs:300`. Lebih kecil, tapi mengubah juga halaman detail/playlist (yang hari ini List) — perlu ACC Mr Wan karena itu perubahan perilaku di luar Home.
  - **R1-c (minimal):** kalau List dipertahankan untuk lagu, beri grid List affordance geser horizontal juga (mustahil tanpa mengubahnya jadi strip — jadi R1-c pada praktiknya = R1-a).

### Akar #2 — Geometri rest: snap + kartu-penuh-mengisi-view membuat peel tidak pernah ada saat diam

- **Bukti:** `strip_snap` (`lib.rs:1075-1084`) + `card_w` dari view (`lib.rs:815-824`) → 4×191+3×12 = 800 = view (strip lagu); 3×258,67+2×12 = 800 = view (strip playlist). Di tiap posisi diam, `vis` kartu = 1 atau 0 (`strip_card_reveal`, `lib.rs:1106-1122`). §3c.
- **Kenapa ini #2:** bahkan di Card — bahkan sesudah R1 diperbaiki — pengguna yang membuka Home melihat 4 kartu penuh yang rapi dan **tidak ada isyarat visual** bahwa strip bisa digeser (kecuali pill `>` yang redup). Peel hanya eksis selama gerakan. Di Resona, peek di tepi adalah keadaan permanen (§4.1).
- **Rekomendasi:**
  - **R2-a (disarankan):** sisakan **peek permanen ~48–64 px** kartu berikutnya di tepi kanan (dan kartu sebelumnya di tepi kiri saat `scroll > 0`). Caranya di `draw_song_strip` (`draw.rs:1918-1936`) dan strip playlist (`draw.rs:4155-4166`): hitung `card_w` dari lebar efektif `view − PEEK` (atau kurangi `view` yang dipakai untuk `total`/`max`), sehingga di posisi diam kartu terakhir selalu terpotong ~48–64 px. Nilai PEEK diuji 48 dulu (cukup untuk terbaca sebagai "ada kartu lagi", tidak terlalu memakan tempat).
  - **R2-b:** ubah target snap supaya berhenti **setengah kartu** dari batas (snap ke `step × n + step/2` saat belum di ujung) — lebih invasif, mengubah perilaku klik kartu; R2-a lebih aman.
  - Verifikasi: screenshot Home Card sesudah perbaikan — di posisi diam harus kelihatan kartu terpotong di tepi kanan (dan kiri kalau sudah digeser).

### Akar #3 — Gerakan terlalu cepat, diskret, dan front-loaded; jalur non-drag tanpa animasi

- **Bukti:** `STRIP_ANIM_MS = 300` (`lib.rs:1085`); easeOutCubic 70% dalam 100 ms pertama (`lib.rs:1090-1099`, tabel §3c); chevron `step = view − 40 ≈ 760 px ≈ 4 kartu` per klik (`actions.rs:2244-2250`); `strip_wheel_h` set langsung tanpa animasi (`actions.rs:3428-3435`); keyboard ←/→ = ganti lagu (`mod.rs:2773-2776`).
- **Kenapa ini #3:** jalur drag sebenarnya sudah benar (1:1 per piksel, peel kelihatan selama drag) — tapi semua jalur lain memotong pengalaman: lepas drag langsung snap 300 ms; chevron melompat 4 kartu; wheel melompat 60 px tanpa animasi. Peel butuh waktu tinggal di zona sempit; ketiga jalur ini memberinya puluhan milidetik.
- **Rekomendasi (paket, terapkan bersama — satu parameter saja tidak cukup):**
  - **R3-a — durasi:** `STRIP_ANIM_MS` 300 → **600 ms** di `src/lib.rs:1085`. (800 ms boleh dipertimbangkan kalau 600 masih terasa cepat; jangan di bawah 500 ms — di bawah itu tetap terbaca lompatan.)
  - **R3-b — easing:** `strip_anim_pos` (`src/lib.rs:1090-1099`) dari easeOutCubic ke **easeInOutCubic** (atau easeOutQuart yang lebih merata): `t<0.5 ? 4t³ : 1−(−2t+2)³/2`. Targetnya: 50% jarak ditempuh di ~50% waktu (hari ini 70% jarak di 33% waktu). Tes unit di `src/lib.rs:2176-2188` (`strip_anim_ease_out_mendarat_pas`) harus ikut diperbarui — jangan biarkan tes lama memaksa easing lama.
  - **R3-c — jarak chevron:** `StripLeft`/`StripRight` (`src/app/actions.rs:2244-2250`): `step = (view − 40).max(step)` → **`step` = 1 kartu** (atau 2 kartu). Satu klik = satu kartu masuk dari celah = gerakan yang matanya bisa ikuti. (Catatan: `view − 40` hari ini ≈ 4 kartu; memotong ke 1 kartu sekaligus membuat pill lebih sering dipakai — itu yang diinginkan untuk efek yang terasa.)
  - **R3-d — wheel beranimasi + wheel biasa di atas strip:** `strip_wheel_h` (`src/app/actions.rs:3428-3435`) jangan `strip_set_scroll` langsung — kumpulkan delta lalu `strip_anim_start` ke target (atau animasi 250–300 ms per notch, batalkan anim lama kalau notch baru datang). Dan di `WM_MOUSEWHEEL` (`src/app/mod.rs:2571-2611`): cek `strip_at(x, y)` **dulu** — kalau kursor di atas strip, wheel biasa (tanpa Shift) geser strip, bukan halaman. Shift tetap didukung sebagai alias. Ini satu-satunya rekomendasi yang mengubah konvensi (wheel di atas strip tidak lagi scroll halaman) — tapi justru itu perilaku yang diharapkan pengguna saat kursornya di atas strip, dan Resona berperilaku demikian.
  - **R3-e — keyboard (opsional, prioritas rendah):** ←/→ saat ini ganti lagu; jangan rebut. Kalau mau, tambah Alt+←/→ untuk geser strip — tapi tanyakan dulu, jangan karang binding baru tanpa ACC.

### Bukan akar (jangan dikerjakan sebagai perbaikan utama)

- **Rotasi / kemiringan / skala kartu tepi.** Video Resona membuktikan kartu tepinya tidak berotasi/miring/menyusut (§4.1). ScrollCraft lama (skala 0,82 + turun 12 px) justru sudah dicabut dari strip lagu di batch 4 karena menyimpang dari video. Menghidupkannya lagi = mengulang kesalahan yang sama.
- **Parallax cover ±16 px.** Sudah ada, hanya saat drag (`lib.rs:1123-1129`). Membesarkannya (mis. ±28) boleh sebagai penguat sekunder, tapi bukan akar — chevron/wheel tidak punya parallax sama sekali, dan Resona tidak mengandalkan parallax.
- **Hero auto-slide.** Efek terpisah (300 ms easeInOut, 5 dtk). Keluhan ini tentang strip lagu, bukan hero.
- **Konten sedikit / artis sedikit / library sedikit.** Parkir atas perintah Mr Wan (spek §18 butir 2) — bukan tugas batch 7.

---

## 6. Yang masih perlu diverifikasi live (bukan oleh investigasi ini)

1. **Mode Mr Wan saat mengeluh 02:52 WIB** — List atau Card? Laporan ini membuktikan kedua skenario bermuara ke kesimpulan yang sama, tapi kepastian mode menentukan apakah R1-a atau R1-b yang diambil. Tanyakan / cek `settings.json` di laptop (`detail_view`) sebelum coding.
2. **Judul + isi seksi Home di bawah lipatan** (Quick picks, seksi lain, jumlah playlist per seksi) — screenshot live hanya menunjukkan bagian atas; peta §1.2 untuk seksi 6–10 berasal dari kode, bukan dari bukti visual.
3. **Apakah strip playlist seksi lain (yang peel-nya aktif di kedua mode) terasa olehnya?** Kalau dia sudah mencoba strip itu dan tetap bilang "belum kerasa", maka akar #2 + #3 adalah penjelas utamanya dan R1 saja tidak cukup. Kalau dia belum pernah scroll sampai ke sana, akar #1 mendominasi.
4. Semua rekomendasi di §5 butuh **verifikasi live sesudah implementasi**: screenshot Home Card posisi diam (harus ada kartu terpotong di tepi), rekaman geser chevron 1 kartu (600 ms, easeInOut), dan verdict Mr Wan sendiri — klaim "terasa" hanya bisa diputuskan oleh dia.

## Lampiran — file yang dibaca

- `src/lib.rs` (fix6-w1): `strip_snap` :1075, `STRIP_ANIM_MS` :1085, `strip_anim_pos` :1090, `strip_card_reveal` :1106, `strip_cover_parallax` :1123, `peel_rects` :1145, `peel_label_alpha` :1175, `peel_label_rects` :1189, `scrollcraft` :1228, `card_cols`/`card_w` :815, `slide_pill_rect` :883, `SLIDE_PILL_W` :859, `np_tab_content_right` :567, `content_main_x` :581.
- `src/app/actions.rs` (fix6-w1): `StripLeft`/`StripRight` :2244, `drag_to` :3068, `strip_scroll`/`strip_geom`/`strip_set_scroll` :3364–3414, `strip_at` :3416, `strip_wheel_h` :3428, `strip_anim_start` :3728, `strip_drag_to` :3739, `strip_drag_end` :3749, tick anim strip :4011.
- `src/app/draw.rs` (fix6-w1): `draw_main` geometri :699–710, `draw_slide_pill` :1189, `draw_song_strip` :1918 (+`peel_rects` :1972, `strip_rects` :2094, pill :2104), `draw_artist_strip` :2146, `draw_home` :3440 (cabang Card/List :4007–4024, Quick picks :3999, Featured :4026, Disematkan :4068, artis :4085, seksi lain + strip playlist :4143–4290), strip kategori Browse :7417–7480.
- `src/app/mod.rs` (fix6-w1): `PAD`/`GAP`/`NOWBAR_H`/`TITLEBAR_H`/`ROW_H` :52–66, `WM_MOUSEMOVE` :2428, `WM_LBUTTONDOWN` :2439, `WM_LBUTTONUP` :2517, `WM_MOUSEWHEEL` :2571, `WM_MOUSEHWHEEL` :2612, `WM_KEYDOWN` ←/→ :2773–2776, `detail_view` load :1794; `src/settings.rs:300` (default `detail_view: 0`).
- Spek: `~/workspace/proactivity/oasis-home-fix-0156.md` §10 (peel), §12 (batch 4), §13 item 7 (batch 5 — video Mix lagu + label tabrakan), §18 (batch 7).
