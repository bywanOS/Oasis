# Oasis 0.1.56 — fix batch 6: pill "← Kembali" artis/detail PINDAH ke window back

- **Keputusan:** Mr Wan, 2026-12-16 19:46 WIB (spek `oasis-home-fix-0156.md` §14).
- **Versi:** tetap 0.1.56 (tidak naik).
- **Worktree:** `~/workspace/music-player-bywan-fix6-w1`, dari commit batch 5
  `15c10f3` (branch `batch5-base`), branch kerja `fix6-w1`.
- **Ruang lingkup:** SATU item saja — tidak ada perubahan lain. VM saja;
  tidak install, tidak publish, tidak SSH ke laptop.
- **Aturan 98/2:** diikuti — perilaku fallback disalin persis, layout hanya
  reflow header (konten naik / judul geser), tidak ada redesign.

## 1. Fallback pill lama (yang dipindah) — kutipan persis dari base `15c10f3`

`src/app/actions.rs:1636-1648` (`Action::DetailBack`, v0.1.46):

```rust
Action::DetailBack => {
    // v0.1.46: tombol kembali = history back (kalau
    // ada); kalau tidak ada, tutup detail saja.
    if self.nav.can_back() {
        self.go_back();
    } else {
        self.detail = None;
        self.artist_page = None;
        self.all_artists_open = false;
        self.list_scroll = 0.0;
    }
}
```

Pemakai `DetailBack` di base: handler di atas + `draw_artist`
(`draw.rs:4402`) + `draw_detail` (`draw.rs:4815`) + definisi varian
(`mod.rs:221`). Sesudah batch 6: **nol pemakai di kode** (grep
`DetailBack` di `src/`/`tests/` hanya sisa dua komentar historis yang
menyebut namanya — di `nav.rs` dan `actions.rs` — bukan pemakaian).

## 2. Yang diubah (file:fungsi)

| # | File:fungsi | Perubahan |
|---|---|---|
| 1 | `src/nav.rs:126-166` — `BackStep`, `overlay_open()`, `back_step()`, `can_go_back()` | Logika murni baru, SATU tempat, dites unit. `BackStep::{History, CloseOverlay, Noop}`. `back_step(can_back, overlay)`: history menang atas overlay; tanpa history + overlay = `CloseOverlay`; tanpa keduanya = `Noop`. `can_go_back = can_back \|\| overlay`. |
| 2 | `src/app/actions.rs:319-335` — `App::overlay_open()`, `App::can_go_back()` | Delegasi tipis ke `oasis::nav` (tiga flag `App` yang sama dipakai `draw_main`: `detail.is_some()`, `artist_page.is_some()`, `all_artists_open`). |
| 3 | `src/app/actions.rs:335-360` — `App::go_back()` | Dulu: `if let Some(route) = nav.back() { apply_route(route) }` (history kosong = diam). Sekarang: `match back_step(...)` — `History` = mundur seperti biasa; `CloseOverlay` = **4 baris fallback lama, sama persis, tidak lebih tidak kurang** (`detail = None; artist_page = None; all_artists_open = false; list_scroll = 0.0`); `Noop` = tetap diam. `Action::NavBack` otomatis ikut (handlernya cuma `self.go_back()`). |
| 4 | `src/app/actions.rs` — handler `Action::DetailBack` | **Dihapus** (tidak ada lagi pemakai). |
| 5 | `src/app/mod.rs:221` — enum `Action` | Varian `DetailBack` **dihapus**. |
| 6 | `src/app/draw.rs:1010` — titlebar back pill | Enable dari `self.nav.can_back()` → `self.can_go_back()`. Tooltip "Kembali" tetap; disabled tetap alpha 0,35. Forward (`can_forward`) tidak disentuh. |
| 7 | `src/app/draw.rs:4399-4410` — `draw_artist` | Pill `← Kembali` dihapus; `top` 72.0 → **14.0** (hero + nama + stats + deskripsi + tombol + `list_top` semua relatif ke `top`, jadi ikut naik 58px — pola batch 5 `draw_all_artists`). Komentar penjelas batch 6 ditambahkan. |
| 8 | `src/app/draw.rs:4809-4831` — `draw_detail` | Pill `← Kembali` dihapus; judul dari `back.right + 12.0` → **`x + PAD`**. "Putar semua" / dropdown List-Card / menu ⋮ dihitung dari kanan — **tidak digeser** (tepi kanan judul tetap `x + w - PAD - pw2 - 8.0 - 104.0 - 8.0 - 36.0 - 8.0`). Gradasi cover (58..66) dan `top = 72.0` daftar lagu tetap. Komentar penjelas batch 6 ditambahkan. |
| 9 | `src/app/draw.rs:2380` — komentar `draw_main` | "Kembali = history back" → "Kembali = window back (history, atau tutup overlay kalau history kosong — fix batch 6)". Komentar basi diperbarui, bukan kode. |

Total diff: 4 file, +171 / −40 (termasuk 5 tes baru + komentar).

## 3. Tes

`cargo test --offline` (Linux VM; `src/app` `cfg(windows)` jadi logika
`App` dites lewat fungsi murni `oasis::nav` — `App` sendiri tidak bisa
dibangun di Linux, lihat §6):

| Suite | Baseline batch 5 | Sesudah batch 6 |
|---|---|---|
| lib | 138 passed, 1 ignored | **143 passed, 1 ignored** (+5 tes baru) |
| helper (updater) | 2 passed | 2 passed |
| core (`tests/core.rs`) | 26 passed | 26 passed |
| doc-tests | 0 | 0 |
| **Gagal** | 0 | **0** |

Tes baru (`src/nav.rs`, semua lulus):

- (a) `back6_history_ada_mundur_biasa` — history ada → `History`, overlay
  tidak mengubah itu (history menang).
- (b) `back6_history_kosong_artis_terbuka_tutup_overlay` — `overlay_open`
  benar untuk `artist_page` saja; `back_step(false, true) =
  CloseOverlay`; `can_go_back(false, true) = true`.
- (c) `back6_history_kosong_detail_terbuka_tutup_overlay` — `overlay_open`
  benar untuk `detail` saja dan `all_artists_open` saja;
  `back_step(false, true) = CloseOverlay`.
- (d) `back6_history_kosong_tanpa_overlay_noop` — `back_step(false, false)
  = Noop`; `can_go_back(false, false) = false` (Home polos, window back
  tetap disabled).
- (e) `back6_window_back_aktif_kalau_history_atau_overlay` — semua
  kombinasi `can_back × overlay` untuk kondisi enable.

Perintah: `cargo test --offline` (satu warning `write_result`/`json_escape`
di `src/bin/oasis-updater.rs` sudah ada di baseline, bukan dari batch 6).

## 4. Build release gnullvm

- Perintah: `cargo build --offline --release --target x86_64-pc-windows-gnullvm`
  (5 mnt 33 dtk; 1 warning lib `romanize.rs` unreachable pattern +
  4 warning bin — semuanya pre-existing, tidak ada warning dari file
  batch 6).
- Exe: `target/x86_64-pc-windows-gnullvm/release/Oasis.exe`
  (di worktree fix6-w1; `target/` gitignored, tidak ikut commit).
- Ukuran: **4.345.856 byte**.
- SHA-256: **`65d517d89d0487e51f051eda29dff3ad180faab290e449420f4cc47ca6092201`**
  (batch 5: `48f0905c…` — beda, sesuai perubahan kode).
- Version resource — **terverifikasi dari biner, bukan cuma dari `.rc`**:
  `VS_FIXEDFILEINFO` di exe = **0.1.56.0**
  (`dwFileVersionMS=0x00000001`, `dwFileVersionLS=0x00380000`);
  string `FileDescription` / `ProductName` / `OriginalFilename` /
  `InternalName` + "Oasis - Open Audio Streaming & Internal Songs"
  (UTF-16LE) ada di `.rsrc`. Sumber: `assets/oasis.rc`
  (`FILEVERSION 0,1,56,0`, tidak diubah).

## 5. Mock/simulasi layout header (pengganti screenshot — Wine tidak bisa load Home)

`docs/batch56-fix6/mock-header-fix6.svg` (generator:
`mock-header-fix6.py`) — skema geometri dari konstanta + rect di
`draw.rs`, **bukan screenshot app**. Angka (PAD=16):

| Permukaan | Sebelum | Sesudah |
|---|---|---|
| `draw_artist` hero cover | top=72 (y 72–232) | **top=14 (y 14–174), naik 58** |
| `draw_artist` nama artis | y 76–112 | y 18–54 |
| `draw_artist` tombol Putar/Acak/Radio | y 200–240 | y 142–182 |
| `draw_artist` `list_top` ("Lagu Teratas") | 256 | **198** |
| `draw_detail` judul | x = `back.right+12` | **x = `x+PAD` = 16** |
| `draw_detail` kanan (Putar semua/dropdown/menu ⋮) | dari kanan | **tidak bergeser** (tepi kanan judul tetap) |
| `draw_detail` daftar lagu | top=72 | top=72, tetap |

Lebar pill `bw`/`pw2` di skema ilustratif (diukur runtime dari font
via `pill_w`) — yang diuji adalah posisi y/x dari konstanta kode.

## 6. Audit lengkap pill "Kembali" in-page (grep `Kembali` di `draw.rs`)

| # | Lokasi | Aksi | Keputusan batch 6 |
|---|---|---|---|
| 1 | Titlebar `draw.rs:1013` — pill arrow-left | `Action::NavBack`, tooltip "Kembali" | **WINDOW BACK — dipertahankan + diperkuat** (enable `can_go_back()`, §2 no. 6). |
| 2 | `draw_artist` `draw.rs:~4390` | `Action::DetailBack` | **DIHAPUS** (§2 no. 7). |
| 3 | `draw_detail` `draw.rs:~4801` | `Action::DetailBack` | **DIHAPUS** (§2 no. 8). |
| 4 | `draw_all_artists` `draw.rs:~4718` | — (sudah bersih batch 5) | Sudah bersih ✓, tidak disentuh. |
| 5 | `draw_playlist_detail` `draw.rs:5535` — pill "Kembali" | `Action::PlBack` (`actions.rs:1819`: `pl_open = None; list_scroll = 0.0`) — tutup playlist lokal | **DIPERTAHANKAN, tidak dihapus** — menutup state lokal `pl_open`, bukan navigasi history; window back tidak tahu state ini. |
| 6 | `draw_builder` `draw.rs:6062` — pill "Kembali" | `Action::BuilderBack` (`actions.rs:1827`: `builder_open = false; list_scroll = 0.0`) — tutup wizard | **DIPERTAHANKAN, tidak dihapus** — menutup wizard builder, bukan navigasi history. |
| 7 | Queue expand `draw.rs:~8182` — pill "‹ Kembali" | `Action::QueueExpand`, tooltip "Kembali ke Now Playing (Esc)" — tutup antrean expand | **DIPERTAHANKAN, tidak dihapus** — menutup mode expand antrean (Esc juga bisa), bukan navigasi halaman. |
| 8 | `draw.rs:6890` — teks tooltip | "Kembali ke pencarian lirik otomatis." | Bukan pill — teks tooltip lirik, tidak disentuh. |

Tidak ada pill "Kembali" lain yang kelewat: sisa kemunculan kata
"Kembali" di `draw.rs` hanyalah komentar (termasuk "pill DIHAPUS" di
no. 2–4), kata "Kembalian" (return value, doc comment — bukan UI),
dan baris di atas. `grep DetailBack` di `src/`/`tests/` = nol pemakaian
kode.

## 7. Catatan jujur — apa yang BELUM terbukti live (baca sebelum install)

1. **Tidak ada bukti visual app asli.** Wine tidak bisa load Home asli;
   yang terbukti: unit test lib (5 tes baru, §3), cross-compile release
   gnullvm berhasil (§4), dan mock geometri skematik (§5). Klik window
   back di laptop + tampilan header artis/detail sesudah reflow **belum
   diuji live** — perlu Mr Wan / sesi laptop.
2. **Wiring `App::go_back` / `can_go_back` / draw hanya terbukti compile**
   (target Windows), bukan runtime — `App` tidak bisa dites di Linux VM.
   Logika keputusannya sama persis dengan yang dites di `oasis::nav`
   (delegasi satu baris), tapi eksekusi 4 baris fallback di dalam
   `go_back` sendiri belum pernah jalan di mana pun.
3. **Fallback hampir tidak pernah kena di jalur UI normal — dan itu fakta
   kode, bukan asumsi.** Yang saya verifikasi dengan membaca pemanggil:
   hampir semua jalan masuk overlay **nge-push history dulu**
   (`ArtistDone` push `Route::Artist`; `HomeCard`/`FeatCard` push
   `Route::Detail` sebelum load; `AllArtists` push; `LikedSongs`/
   `Downloads` push `Route::LocalDetail`). Jadi di jalur normal, sesudah
   overlay tampil `can_back()` sudah true dan window back sudah aktif
   sebelum batch 6 — fallback hanya jadi jaring pengaman buat jalan
   masuk tanpa push (mis. `Action::ArtistAlbum`: detail di atas halaman
   artis tanpa push baru; refresh `open_downloads_detail`; pemanggil
   baru di masa depan). Keputusan tetap dilaksanakan persis seperti
   spek (fallback pindah verbatim + window back aktif saat fallback
   berlaku), tapi koordinator jangan klaim ke Mr Wan bahwa dulu window
   back "selalu disabled" tiap buka artis/detail — yang benar: dulu
   pill in-page-lah yang menutupi kasus tanpa-history itu.
4. **Perilaku saat history ADA dan detail menimpa halaman artis tidak
   berubah:** `back_step` memprioritaskan history, jadi back dari detail
   album → `apply_route` rute sebelumnya (yang membersihkan overlay).
   Sama kayak sebelum batch 6.
5. **Tidak ada perubahan di luar item ini:** versi, ikon, RAM, stream,
   dan file sesi lain (`src/lyrics.rs`, `.gitignore`, `README.md`,
   `android/*`, `stash@{0}`) tidak disentuh. `cargo fmt` tidak dijalankan.

---

## 8. Verifikasi koordinator (independen, 2026-12-16 20:0x WIB)

Koordinator memverifikasi sendiri, bukan meneruskan klaim worker mentah:

- **Tes (dijalankan ulang koordinator di worktree bersih `3a984dd`):** lib **143 passed + 1 ignored** (5 tes `back6_*` semua ok), helper 2, core 26, **0 gagal** — sama dengan log worker.
- **Exe:** SHA-256 dihitung ulang koordinator = **`65d517d89d0487e51f051eda29dff3ad180faab290e449420f4cc47ca6092201`**, 4.345.856 byte; `cargo build --release` ulang: cargo menyatakan artefak fresh terhadap tree bersih ini (tidak ada perubahan sumber sejak build worker). Version resource dibaca ulang koordinator dari biner: FileVersion/ProductVersion **0.1.56.0**.
- **Kode (dibaca diff-nya):** `go_back()` match `BackStep` dengan 4 baris fallback sama persis; `DetailBack` nol pemakaian kode (tinggal 2 komentar historis); `draw_artist` top 72→14; `draw_detail` judul `back.right+12` → `x+PAD`, kanan tidak digeser; window back `can_go_back()` di `draw.rs:1010`. Audit pill Kembali dikonfirmasi lewat grep: tersisa window back + PlBack + BuilderBack + Queue "‹ Kembali" + tooltip lirik.
- **Repo bersama:** tree utama tidak disentuh; `stash@{0}` utuh; worktree fix5-* tidak dihapus. Log worker dipindah ke `docs/batch56-fix6/run-fix6.log` (semula di root worktree).
- **Catatan koordinator:** klaim worker §7 poin 3 diterima — fallback hampir tidak pernah kena di jalur UI normal (hampir semua jalan masuk overlay nge-push history dulu); jangan klaim ke Mr Wan bahwa dulu window back "selalu disabled" tiap buka artis/detail.
