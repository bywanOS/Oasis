# BUILD-W4 — Batch 10: Render seksi baru Home + klik per kind

Worker W4, 2026-12-17. Worktree `~/workspace/music-player-bywan-fix10-w4`,
branch `fix10-w4`, base `f07358d`. Batas file dipatuhi: hanya
`src/app/draw.rs`, `src/app/actions.rs`, `src/app/mod.rs`.
`model.rs` / `innertube.rs` / call site Home TIDAK disentuh.

## 1. Status jujur (baca dulu)

**Worktree W4 ini BELUM bisa kompilasi penuh.** Penyebabnya satu-satunya:
model W3 belum merge — `CardKind`, `PlaylistCard.kind`/`video_id`, dan
`HomeSection.artists` belum ada di `src/model.rs` worktree ini. Bukan bug
kode W4: semua 16 error kompilasi adalah field/varian yang hilang itu
(§7). **Jangan klaim tes hijau sebelum merge W3.**

Bukti kode W4 benar *dengan kontrak W3*: simulasi merge sekali-pakai
(§8) — `cargo check` target Windows 0 error, `cargo check --tests`
0 error, `cargo test --lib` 145 lulus, harness logika dispatch 10/10
lulus. Simulasi itu throwaway, bukan pengganti merge.

## 2. File yang diubah

| File | Perubahan |
|---|---|
| `src/app/mod.rs` | `Action::HomeArtistCard(usize, usize)`; `StripKind::HomeSecArtists(usize)`; field `home_sec_artists_scroll` + `home_sec_artists_geom` (HashMap per seksi) + init |
| `src/app/draw.rs` | `draw_section_artist_strip` (baru); pemanggilan di loop seksi generik; `total_h` + tinggi baris artis per seksi |
| `src/app/actions.rs` | `HomeCardTarget` + `home_card_target` + `video_track_artist` (murni, dites); `play_home_video`; dispatch ulang `Action::HomeCard`; handler `Action::HomeArtistCard`; filter `featured_playlist()`; arm strip `HomeSecArtists` di `strip_scroll`/`strip_geom`/`strip_set_scroll`; 2 tes unit baru |

`git diff --stat`: 3 file, 372 insertions, 10 deletions. Tidak ada file lain
yang berubah (`git status` bersih selain 3 file ini + report ini).

## 3. Render: baris lingkaran artis seksi

`draw_section_artist_strip` (`src/app/draw.rs:2294`) — cerminan
`draw_artist_strip` yang sudah ada (pola baris artis Home), bukan pola
baru:

- Lingkaran 84 px, tinggi baris 112 px (84 + nama 28), step 96 px.
- Clip axis-aligned ke rect strip; `strip_card_reveal` + `scrollcraft`
  tepi (skala/turun/redup) — sama kayak baris artis lama.
- Pill slide kiri/kanan setinggi kartu (40 px, `slide_pill_rect`),
  drag strip (`Action::StripDrag`), `strip_rects` buat Shift+wheel /
  trackpad — lewat plumbing generik batch 9: chevron 1 kartu/klik,
  animasi 1400 ms (`strip_anim_start`), **tanpa snap**.
- Scroll/geometri per seksi (`StripKind::HomeSecArtists(si)`,
  map `home_sec_artists_scroll`/`home_sec_artists_geom`).
  `StripKind::HomeArtists` TIDAK dipakai ulang — itu milik baris turunan
  "Recommended artists"; `HomeSec(si)` juga tidak — seksi yang sama bisa
  punya strip playlist sendiri.
- Dipanggil dari loop seksi generik `draw_home` sesudah strip lagu dan
  strip playlist, hanya bila `section.artists` tidak kosong.
- `total_h` ditambah `112.0 + GAP + GAP` per seksi ber-artis (rumus sama
  kayak baris "Recommended artists"), jadi scroll bawah tidak kepotong.

Foto artis — keputusan yang dicatat (bukan diam-diam):

- **Utama: `card.cover_url`** (foto eksak dari server, `avatar_url_sized`
  160, cache `thumbs`/`thumbs_big`, fetch bila belum ada — pola
  `artist_photo`). Alasan: resolve by-name bisa salah orang dan butuh
  request search ekstra, padahal server sudah mengirim foto persis kartu
  itu.
- **Fallback: `artist_photo(nama)`** (cache `artist_thumbs`) bila
  `cover_url` kosong — mis. kartu dari parser lama.
- **Terakhir: huruf inisial** (pola lama).
- Brief menyebut "thumbnail dari cache `artist_thumbs`": cache itu tetap
  dipakai sebagai fallback; yang utama adalah cover kartu karena lebih
  eksak. Kalau koordinator mau 100% `artist_thumbs`, satu baris bisa
  dibalik — laporkan saja.

Seksi lain (Trending lagu, Throwbacks/VL, Tangga lagu video, Genre,
Album & single terbaru, Album teratas, Video musik terbaru) TIDAK butuh
renderer baru: loop generik yang sudah ada sudah me-render
`section.songs` lewat `draw_song_strip` dan `section.playlists` lewat
strip kartu batch 9 (center-crop, tanpa snap, 1400 ms, peek 64 px).
Satu-satunya render path yang hilang adalah `section.artists` — itu
yang ditambah di sini.

Urutan seksi: W4 me-render `home_sections` apa adanya, sesuai urutan
datanya. Urutan kontrak INVESTIGASI.md §7 (Mix, Throwbacks, Trending,
Album & single terbaru, Artis teratas, Album teratas, Episode populer,
Tangga lagu video, Genre, Video musik terbaru) dipenuhi di sisi
fetch/merge oleh W3 (`order_rich_sections` di BUILD-W3.md) — bukan
di draw. W4 TIDAK mengurut ulang berdasarkan string judul.

## 4. Klik per kind — HARUS nyata, tidak ada kartu mati

Dispatch murni `home_card_target` (`src/app/actions.rs:85`):

| kind | Aksi |
|---|---|
| `Playlist` | Detail via jalur lama (`Route::Detail` + `open_detail_by_browse`) |
| `Album` | Detail via jalur lama yang SAMA; status ditimpa jadi "Membuka album {title}…" (helper lama hardcode "Membuka playlist …") |
| `Artist` | `open_artist_by_id(card.browse_id, card.title)` — UC eksak, tanpa cari by-name |
| `Video` + `video_id` ada | Putar langsung (`play_home_video`: Track dari kartu, `Source::YouTube { video_id }`, `queue.set(vec![track], 0)` + `play_current()`) |
| `Video` tanpa `video_id` | TIDAK diklik-mati: status jujur `"<judul>" tidak bisa diputar (server tidak kirim id videonya).` |

Artis dari subtitle kartu video: bagian pertama sebelum `•`
(`video_track_artist`, pola sama kayak `parse_item`:
"Artis • Album • 3:57" → artis). Durasi Track video = 0.0 (belum
diketahui) — dikoreksi `Msg::StreamReady` pas stream jalan, sama kayak
lagu lain yang durasinya belum diketahui.

`Action::HomeArtistCard(si, i)` (baru, `src/app/actions.rs:2934`):
klik lingkaran di baris artis seksi → `open_artist_by_id` dengan UC
browse_id kartu. Konsisten dengan `ArtistCard` lama (tidak push rute
nav baru; halaman artis berperilaku overlay seperti yang sudah ada).

**Album MPRE — TERBUKTI, bukan blocker.** Probe tamu langsung
(2026-12-17, kriteria persis `parse_search`: `playlistItemData.videoId`
+ judul kolom pertama non-kosong):

- `MPREb_KYyoq6qEQvd` ("Valhalla Reckoning"): HTTP 200, **8 lagu**
  parseable (mis. `Odo9FCZfhtc` — "ODIN'S TRAP MUSIC").
- `MPREb_cRJe0ueLkdo` ("Wake the eagle"): HTTP 200, **10 lagu**
  parseable (mis. `rG1o7Qk9IzQ` — "Bad News For The Bad Guys").

Jadi `open_detail_by_browse` → `playlist_tracks` → `parse_search`
mengembalikan lagu untuk album MPRE. Yang terbukti di sini baru
parsing browse tamu, BUKAN klik live penuh di desktop sesudah merge
(§10).

**Episode podcast:** W3 mem-parse "Episode populer" jadi `Track` di
`section.songs` (`parse_episode_track`), bukan kartu — jadi episode
diputar lewat strip lagu yang sudah ada (`HomeSong`), dengan durasi
asli (mis. 3720 dtk) dan artis = nama acara. Lihat juga §6 soal
tidak adanya varian `Episode`.

**Featured guard.** `featured_playlist()` (`src/app/actions.rs:724`)
sekarang HANYA mengembalikan `Playlist`/`Album`. Alasan: sebelum
batch 10 semua kartu adalah playlist, jadi Featured aman; sesudah
batch 10, kalau kartu pertama sebuah seksi adalah Video/Episode/Artist,
tombol Play/Shuffle Featured akan salah membuka detail playlist.
Video tetap bisa diputar dari strip-nya sendiri.

## 5. Mood chips — hardcoded, DIBIARKAN

`src/app/draw.rs:4106` — 7 chip hardcoded, TIDAK pakai `categories()`:

```rust
("Feel good", "feel good happy"), ("Relax", "relax chill"),
("Commute", "commute road trip"), ("Energize", "energize morning"),
("Sad", "sad songs"), ("Romance", "romantic songs"), ("Party", "party")
```

`categories()` ada (`src/innertube.rs:590`), dimuat lewat
`load_categories` dan dipakai halaman Explore — bukan chip Home.
Sesuai tugas: chip Home dibiarkan apa adanya, TIDAK dibangun chip
kategori sekarang. Dicatat di sini supaya tidak dikira lupa.

## 6. Deviasi kontrak yang ditemukan: `Episode` tidak ada di model W3

Brief W4 menyebut kontrak `CardKind { Playlist, Album, Artist, Video,
Episode }` (5 varian). **Model W3 yang benar-benar ditulis
(`fix10-w3`, belum commit, dibaca 2026-12-17) hanya punya 4 varian:**

```rust
pub enum CardKind { #[default] Playlist, Album, Artist, Video }
```

Alasan W3 (BUILD-W3.md): episode podcast diparse jadi Track di
`section.songs`, bukan kartu — jadi varian `Episode` tidak dibutuhkan.
W4 mengikuti **model W3 yang nyata**, bukan brief: dispatch hanya
mengenal 4 varian, dan episode tetap bisa diputar lewat strip lagu.
Keputusan ini didokumentasikan juga sebagai komentar di
`home_card_target` (`src/app/actions.rs:70-84`).

Konsekuensi: kalau koordinator memutuskan `Episode` harus jadi varian
kartu tersendiri, W3 harus menambahkannya — dispatch W4 tinggal
tambah satu pola `| CardKind::Episode` di arm `Video`. Selama itu
belum diputuskan, merge W4+W3 **tidak** terhalang deviasi ini.

## 7. Status compile/tes — worktree W4 (asli, tanpa W3)

Perintah: `cargo check --target x86_64-pc-windows-gnu --bin Oasis`
(target Windows — `cargo test --lib` saja TIDAK mengkompilasi
`src/app/` sama sekali, jadi tidak cukup).

Hasil: **16 error, semuanya karena model W3 belum ada** — tidak satu
pun dari logika W4:

| Error | Jumlah | Arti |
|---|---|---|
| E0433 `cannot find CardKind in model` | 7 | `CardKind` belum ada |
| E0609 `no field artists on HomeSection` | 4 | `artists` belum ada |
| E0609 `no field video_id on PlaylistCard` | 1 | `video_id` belum ada |
| E0609 `no field kind on PlaylistCard` / `&PlaylistCard` / `&&PlaylistCard` | 3 | `kind` belum ada |
| E0034 `multiple cloned found` | 1 | turunan dari `artists` yang hilang (tipe tak diketahui) |

2 warning yang muncul adalah pra-ada (`romanize.rs` unreachable pattern,
`mod.rs:2691` parens, `actions.rs:1433` `fetched`) — bukan dari kode W4.

`cargo test --lib` (host, TIDAK mencakup kode app): **145 passed,
0 failed, 1 ignored** — sama seperti base; tidak membuktikan apa pun
tentang kode W4.

## 8. Simulasi merge sekali-pakai (bukti kode W4 benar dengan kontrak W3)

Lokasi: `~/workspace/oasis-w4-sim/` — salinan worktree W4 + SATU
perubahan kontrak: `src/model.rs` disalin verbatim dari W3
(`CardKind` 4 varian, `kind`, `video_id`, `artists`, `key()`).
Tempat sampah, JANGAN di-merge; hapus sesudah merge nyata.

Perubahan sim-only tambahan (mekanis, di sim saja, BUKAN di worktree
W4): 3 literal `PlaylistCard` di `src/innertube.rs` sim ditambah
`kind` + `video_id` (VL → `Playlist`, MPRE → `Album`), dan 2 literal
`HomeSection` ditambah `artists: Vec::new()`. Ini pekerjaan merger/
W3 saat merge nyata — W3 sendiri sudah mengubah `innertube.rs` di
worktree-nya, jadi literal di sana kemungkinan sudah beres.

Hasil sim (kode W4 final, sesudah perbaikan fmt §9):

- `cargo check --target x86_64-pc-windows-gnu --bin Oasis`: **Finished,
  0 error** (4 warning pra-ada).
- `cargo check --tests --target x86_64-pc-windows-gnu --bin Oasis`:
  **Finished, 0 error** — 2 tes unit baru ikut terkompilasi.
- `cargo test --lib`: **145 passed, 0 failed, 1 ignored.**

**Tes unit baru TIDAK bisa dieksekusi di VM ini**: tes itu ada di crate
bin (target Windows); binari tes Windows tidak bisa jalan di Linux dan
Wine tidak terinstall. Yang terbukti di sini baru kompilasinya.
Sebagai bukti eksekusi logika (bukan pengganti tes unit): harness
sekali-pakai `/tmp/w4-harness/` menyalin VERBATIM fungsi murni
`home_card_target` + `video_track_artist` dari `actions.rs` (baris
60–102, via `sed`) + tipe model minimal peniru kontrak W3, lalu
menjalankan 10 asersi yang sama dengan tes unit — **10/10 LULUS**
(`harness: 10 asersi dispatch + artis LULUS`). Harness ini membuktikan
logikanya benar; eksekusi tes unit yang sebenarnya menunggu
Windows/CI.

Tes unit baru (`src/app/actions.rs`, `#[cfg(test)] mod tests` —
pertama di bawah `src/app/`):

- `home_card_target_per_kind`: Playlist→Detail, Album→Detail,
  Artist→ArtistPage, Video+id→PlayVideo, Video tanpa id→Unplayable,
  Video id kosong/whitespace→Unplayable.
- `video_track_artist_ambil_bagian_pertama`: "Artis • 3:24"→"Artis",
  "Artis"→"Artis", ""→"", "  Artis  • Album "→"Artis".

## 9. Catatan lain

- `cargo fmt` TIDAK pernah dijalankan di tree ini (insiden batch 4).
  Yang dijalankan hanya `rustfmt --check` pada 3 file yang diubah, dan
  perbaikan fmt dilakukan manual HANYA pada baris W4 (total_h satu
  baris, arm match, 3 assert). Sisa diff `rustfmt --check` adalah
  pra-ada di luar wilayah W4 (repo ini memang tidak rustfmt-clean:
  149 baris >100 karakter) — sengaja dibiarkan.
- `CardKind` W3 TIDAK `Copy` (derive `Clone, Debug, Default,
  PartialEq`) — kode W4 memakai `match &card.kind` dan
  `matches!(&card.kind, …)` supaya tetap kompilasi apa pun derive-nya.
- Tidak ada instalasi ke laptop. Tidak ada perubahan versi, manifest,
  atau updater.

## 10. Blocker

1. **Merge W3 belum ada.** Model W3 masih uncommitted di
   `~/workspace/music-player-bywan-fix10-w3` (status: `M model.rs`,
   `M innertube.rs`, `M actions.rs`, `M lib.rs`, `M tests/core.rs`,
   `?? BUILD-W3.md` + fixtures). Sampai merge itu mendarat, worktree
   W4 tidak kompilasi — itu kondisi yang diharapkan, bukan kerusakan.
2. **Keputusan `Episode` (§6)** menunggu konfirmasi koordinator — tapi
   TIDAK menghalangi merge (W4 sudah mengikuti model W3 yang nyata).

## 11. Yang belum terbukti (sesudah merge + install)

- Render baris "Artis teratas" di Home live (lingkaran, foto, nama,
  scroll, pill) — baru terbukti kompilasi + logika.
- Klik live tiap kind di laptop Mr Wan: Playlist/Album detail,
  Artist UC, Video play. Bukti MPRE (§4) baru level parsing browse.
- Pemutaran episode podcast via strip lagu (durasi/artis dari W3)
  belum dibuktikan live.
- Rasa slide baris artis (1400 ms, tanpa snap) belum dinilai Mr Wan.
- RAM / perilaku antrean sesudah ganti antrean oleh `play_home_video`
  belum diukur.
- Eksekusi 2 tes unit baru menunggu Windows/CI (baru kompilasi +
  harness logika, §8).
