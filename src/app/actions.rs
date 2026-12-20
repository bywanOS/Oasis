use super::*;
use oasis::locale::{tr, T};
use std::io::Read;

/// Unduh semua file update desktop ke %APPDATA%\Oasis\updates
/// + verifikasi SHA-256 tiap file (v0.1.45). Dijalankan di
/// worker thread (bukan UI). Hash/ukuran salah = Err, file
/// rusak dihapus `download_verified`, update batal.
/// - Oasis.exe: selalu.
/// - WebView2Loader.dll: HANYA kalau hash-nya berubah dari
///   yang di samping exe sekarang (atau belum ada).
/// - oasis-updater.exe: ikut diunduh kalau manifest menyebut;
///   dipasang app pas start berikutnya (helper tidak bisa
///   menimpa dirinya sendiri selagi jalan).
fn download_update_files(
    manifest: &oasis::updater::DesktopManifest,
) -> Result<oasis::updater::PendingUpdate, String> {
    use oasis::updater;
    let dir = updater::updates_dir();
    let new_exe = dir.join("Oasis.exe");
    updater::download_verified(&manifest.exe_url, &new_exe, &manifest.sha256, manifest.size)?;
    let mut loader_new = None;
    let mut loader_target = None;
    if let (Some(url), Some(sha)) = (&manifest.loader_url, &manifest.loader_sha256) {
        if let Some(exe_dir) = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        {
            let target = exe_dir.join("WebView2Loader.dll");
            let cur = updater::sha256_file(&target).unwrap_or_default();
            if cur != sha.trim().to_lowercase() {
                let dest = dir.join("WebView2Loader.dll");
                updater::download_verified(url, &dest, sha, manifest.loader_size.unwrap_or(0))?;
                loader_new = Some(dest.to_string_lossy().into_owned());
                loader_target = Some(target.to_string_lossy().into_owned());
            }
        }
    }
    if let (Some(url), Some(sha)) = (&manifest.helper_url, &manifest.helper_sha256) {
        let dest = dir.join("oasis-updater.exe");
        updater::download_verified(url, &dest, sha, manifest.helper_size.unwrap_or(0))?;
    }
    let exe_path = std::env::current_exe().map_err(|e| format!("exe sendiri tidak ketemu: {e}"))?;
    Ok(oasis::updater::PendingUpdate {
        pid: std::process::id(),
        exe_path: exe_path.to_string_lossy().into_owned(),
        new_exe: new_exe.to_string_lossy().into_owned(),
        sha256: manifest.sha256.clone(),
        version_name: manifest.version_name.clone(),
        loader_new,
        loader_target,
    })
}

/// Target klik kartu Home per kind (batch 10, W4 — kontrak
/// model W3: `CardKind` + `PlaylistCard.kind`/`video_id`).
/// Murni (tanpa self) supaya bisa dites unit.
///
/// CATATAN KONTRAK: brief W4 menyebut 5 varian termasuk
/// `Episode`, tapi model W3 yang benar-benar ditulis
/// (fix10-w3, belum commit) hanya punya 4 varian —
/// `Playlist, Album, Artist, Video`. Episode podcast
/// ("Episode populer") oleh W3 diparse jadi Track di
/// `section.songs` (parse_episode_track), BUKAN kartu —
/// jadi episode sudah bisa diputar lewat strip lagu yang
/// ada (HomeSong), tanpa varian Episode. Kode ini mengikuti
/// model W3 yang nyata; kalau koordinator mau varian
/// Episode terpisah, W3 harus menambahkannya dan dispatch
/// di sini tinggal tambah satu pola `| CardKind::Episode`.
#[derive(Clone, Debug, PartialEq)]
pub enum HomeCardTarget {
    /// Buka halaman detail via jalur detail yang ada
    /// (open_detail_by_browse -> playlist_tracks).
    Detail,
    /// Buka halaman artis via UC browse_id.
    ArtistPage,
    /// Putar langsung via video_id.
    PlayVideo(String),
    /// Video/Episode tanpa video_id: tidak ada yang bisa
    /// dilakukan — pemanggil JANGAN kirim kartu mati,
    /// tampilkan status jujur.
    Unplayable,
}

/// Keputusan klik kartu Home dari kind-nya saja.
pub fn home_card_target(card: &oasis::model::PlaylistCard) -> HomeCardTarget {
    match &card.kind {
        oasis::model::CardKind::Playlist | oasis::model::CardKind::Album => HomeCardTarget::Detail,
        oasis::model::CardKind::Artist => HomeCardTarget::ArtistPage,
        oasis::model::CardKind::Video => match card.video_id.as_deref() {
            Some(vid) if !vid.trim().is_empty() => HomeCardTarget::PlayVideo(vid.to_string()),
            _ => HomeCardTarget::Unplayable,
        },
    }
}

/// Artis dari subtitle kartu video/episode: bagian pertama
/// sebelum '•' (pola yang sama kayak parse_item di
/// innertube.rs: "Artis • Album • 3:57" -> artis).
/// Subtitle apa adanya (mis. cuma nama artis) tetap jalan.
pub fn video_track_artist(subtitle: &str) -> &str {
    subtitle.split('•').next().unwrap_or("").trim()
}

impl App {
    pub fn current_track(&self) -> Option<Track> {
        self.queue.current().cloned()
    }
    /// Lagu ini ada di playlist lokal "Lagu Disukai"?
    pub fn is_liked(&self, t: &Track) -> bool {
        self.playlists
            .iter()
            .any(|p| p.name == "Lagu Disukai" && p.tracks.iter().any(|x| x.key() == t.key()))
    }
    /// Kolam lagu buat Library Album/Artis: playlist lokal +
    /// file lokal + lagu disukai akun (data asli saja).
    pub fn library_pool(&self) -> Vec<Track> {
        let mut out: Vec<Track> = Vec::new();
        let push = |t: &Track, out: &mut Vec<Track>| {
            if !out.iter().any(|x: &Track| x.key() == t.key()) {
                out.push(t.clone());
            }
        };
        for p in &self.playlists {
            for t in &p.tracks {
                push(t, &mut out);
            }
        }
        for t in &self.local_tracks {
            push(t, &mut out);
        }
        if let Some(sec) = self
            .home_sections
            .iter()
            .find(|s| s.title.to_lowercase().contains("disukai"))
        {
            for t in &sec.songs {
                push(t, &mut out);
            }
        }
        out
    }
    /// Album unik (album, artis, jumlah lagu) dari kolam Library.
    pub fn library_albums(&self) -> Vec<(String, String, usize)> {
        let mut out: Vec<(String, String, usize)> = Vec::new();
        for t in self.library_pool() {
            if t.album.trim().is_empty() {
                continue;
            }
            if let Some(e) = out.iter_mut().find(|e| e.0 == t.album && e.1 == t.artist) {
                e.2 += 1;
            } else {
                out.push((t.album.clone(), t.artist.clone(), 1));
            }
        }
        out.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
        out
    }
    /// Artis unik (nama, jumlah lagu) dari kolam Library.
    pub fn library_artists(&self) -> Vec<(String, usize)> {
        let mut out: Vec<(String, usize)> = Vec::new();
        for t in self.library_pool() {
            if t.artist.trim().is_empty() {
                continue;
            }
            if let Some(e) = out.iter_mut().find(|e| e.0 == t.artist) {
                e.1 += 1;
            } else {
                out.push((t.artist.clone(), 1));
            }
        }
        out.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
        out
    }
    pub fn duration(&self) -> f64 {
        self.queue.current().map(|t| t.duration_sec).unwrap_or(0.0)
    }

    /// Satu pintu semua seek (timeline, lirik, SMTC, prev):
    /// dijepit clamp_seek, pas stream masih diambil ditunda jadi
    /// pending (bukan nyasar ke lagu lama), posisi UI langsung
    /// target dan tick tidak menimpanya balik selama engine
    /// belum sempat menerapkan (thumb lompat balik = ngebug).
    pub fn seek_to(&mut self, sec: f64) {
        let target = oasis::playback::clamp_seek(sec, self.duration());
        self.pos_sec = target;
        self.seek_committed = target;
        self.seek_at = std::time::Instant::now();
        if self.loading {
            self.pending_seek = Some(target);
        } else {
            self.engine.send(Cmd::Seek(target));
        }
        self.smtc_state();
    }

    /// Mouse dilepas sesudah drag timeline: kirim seek final
    /// sekali saja kalau gesernya beda dari klik awal.
    pub fn seek_commit(&mut self) {
        if (self.pos_sec - self.seek_committed).abs() > 0.5 {
            let target = self.pos_sec;
            self.seek_to(target);
        }
    }

    pub fn save_settings(&self) {
        oasis::settings::save(&oasis::settings::Settings {
            volume: self.volume,
            last_folder: self.local_folder.clone(),
            shuffle: self.queue.shuffle,
            repeat: self.queue.repeat,
            queue: self.queue.tracks.clone(),
            queue_index: self.queue.current_index().unwrap_or(0),
            playlists: self.playlists.clone(),
            layout_rail: self.layout_rail,
            layout_now: self.layout_now,
            layout_card: 1.0,
            layout_collapsed: self.layout_collapsed,
            layout_hidden: self.layout_hidden,
            np_hidden: self.np_hidden,
            queue_expanded: self.queue_expanded,
            radius_factor: self.radius_factor,
            close_to_tray: self.close_to_tray,
            hero_auto: self.hero_auto,
            lyrics_auto: self.lyrics_auto,
            lyrics_highlight: self.lyrics_highlight,
            audio_output: self.audio_output.clone(),
            np_mode: self.np_mode,
            detail_view: self.detail_view,
            lyric_translate: self.lyric_translate,
            lyric_translate_lang: self.lyric_translate_lang.clone(),
            theme: self.theme,
            ui_language: self.ui_lang.label().to_string(),
            reduce_motion: self.reduce_motion,
            keep_screen: self.keep_screen,
            timeline_style: self.timeline_style,
            romanization: self.romanization,
            crossfade: self.crossfade,
            crossfade_secs: self.crossfade_secs,
            hide_explicit: self.hide_explicit,
            hide_video: self.hide_video,
            quality_stream: self.quality_stream,
            video_quality: self.video_quality,
            update_last_check: self.update_last_check.clone(),
            update_last_result: self.update_last_result.clone(),
            hidden_tracks: self.hidden_tracks.clone(),
            hidden_artists: self.hidden_artists.clone(),
            hidden_track_names: self.hidden_track_names.clone(),
            lyric_mappings: self.lyric_mappings.clone(),
            autoplay: self.autoplay,
            pinned_home: self.pinned_home.clone(),
            downloads: self.downloads.clone(),
            window: self.win_normal.map(|mut p| {
                p.maximized = self.maximized;
                p
            }),
        });
    }

    pub fn fetch_account_photo(&mut self) {
        if self.account_bmp.is_some() {
            return;
        }
        if let Some(s) = &self.auth {
            if !s.account_photo.is_empty() {
                let url = s.account_photo.clone();
                self.fetch_thumb_urls(vec![("account-photo".into(), url)], false);
            }
        }
    }

    pub fn do_search(&mut self) {
        let q = self.search_text.trim().to_string();
        if q.is_empty() {
            self.status = self.tr(T::TypeFirst).into();
            return;
        }
        // v0.1.46: cari dari kotak Home = pindah ke Jelajah
        // sesudah Enter (hasil tampil di sana, kotak yang sama
        // isinya ikut), bukan diam di Home tanpa hasil.
        if self.tab == Tab::Home {
            self.tab = Tab::YouTube;
            self.detail = None;
            self.artist_page = None;
        }
        self.nav
            .push(oasis::nav::Route::Search { query: q.clone() });
        self.search_query(q);
    }

    /// Jalankan pencarian tanpa push history (dipakai
    /// apply_route / Mood / kategori — pemanggil yang push).
    pub fn search_query(&mut self, q: String) {
        self.loading = true;
        self.status = oasis::locale::tr1(self.ui_lang, T::SearchingFor, &(q));
        let tx = self.tx.clone();
        self.spawn(move || {
            let _ = tx.send(Msg::SearchDone(oasis::innertube::search(&q)));
        });
    }

    /// Terapkan satu rute history (back/forward) TANPA push
    /// baru — ini yang mengembalikan halaman, bukan push.
    pub fn apply_route(&mut self, route: oasis::nav::Route) {
        self.close_floating();
        self.detail = None;
        self.artist_page = None;
        self.all_artists_open = false;
        self.builder_open = false;
        self.list_scroll = 0.0;
        match route {
            oasis::nav::Route::Home => {
                self.tab = Tab::Home;
                self.load_home();
            }
            oasis::nav::Route::Explore => {
                self.tab = Tab::YouTube;
                self.yt_results.clear();
                self.search_text.clear();
                self.load_categories();
            }
            oasis::nav::Route::Library => {
                self.tab = Tab::Playlist;
            }
            oasis::nav::Route::Local => {
                self.tab = Tab::Local;
            }
            oasis::nav::Route::History => {
                self.tab = Tab::History;
            }
            oasis::nav::Route::Settings => {
                self.tab = Tab::Settings;
            }
            oasis::nav::Route::Detail { title, browse_id } => {
                self.tab = Tab::Home;
                self.open_detail_by_browse(title, browse_id);
            }
            oasis::nav::Route::LocalDetail { title } => {
                self.tab = Tab::Home;
                self.open_local_detail(&title);
            }
            oasis::nav::Route::Search { query } => {
                self.tab = Tab::YouTube;
                self.search_text = query.clone();
                self.search_query(query);
            }
            oasis::nav::Route::Artist { browse_id, name } => {
                self.tab = Tab::Home;
                self.open_artist_by_id(browse_id, name);
            }
            oasis::nav::Route::AllArtists => {
                // v0.1.56 fix batch 4: back/forward ke daftar
                // artis = buka lagi daftarnya (isi live dari
                // home_artists, tanpa muat ulang server).
                self.tab = Tab::Home;
                self.all_artists_open = true;
            }
            oasis::nav::Route::Radio { title } => {
                self.tab = Tab::YouTube;
                self.search_text = title.clone();
                self.status = oasis::locale::tr1(self.ui_lang, T::RadioExhausted, &(title));
            }
        }
    }

    /// Overlay (detail / halaman artis / daftar semua artis)
    /// sedang terbuka dan bisa ditutup tombol kembali — logika
    /// murni di `oasis::nav::overlay_open` (dites unit), di
    /// sini tinggal meneruskan tiga flag `App` yang sama
    /// dipakai `draw_main` buat milih halaman yang menimpa Home.
    pub fn overlay_open(&self) -> bool {
        oasis::nav::overlay_open(
            self.detail.is_some(),
            self.artist_page.is_some(),
            self.all_artists_open,
        )
    }

    /// Window back (pill titlebar) aktif kalau history bisa
    /// mundur ATAU ada overlay yang bisa ditutup (0.1.56 fix
    /// batch 6, keputusan Mr Wan 2026-12-16 19:46 WIB).
    /// Logika murni di `oasis::nav::can_go_back` (dites unit).
    pub fn can_go_back(&self) -> bool {
        oasis::nav::can_go_back(self.nav.can_back(), self.overlay_open())
    }

    pub fn go_back(&mut self) {
        // 0.1.56 fix batch 6 (keputusan Mr Wan 2026-12-16
        // 19:46 WIB): fallback pill "← Kembali" halaman
        // artis/detail (`Action::DetailBack` v0.1.46) PINDAH
        // ke window back (`Action::NavBack`). History ada =
        // mundur biasa; history kosong + overlay terbuka =
        // tutup overlay saja, SAMA PERSIS kayak fallback lama
        // (4 baris state, tidak lebih, tidak kurang); history
        // kosong + tidak ada overlay = no-op.
        match oasis::nav::back_step(self.nav.can_back(), self.overlay_open()) {
            oasis::nav::BackStep::History => {
                if let Some(route) = self.nav.back().cloned() {
                    self.apply_route(route);
                }
            }
            oasis::nav::BackStep::CloseOverlay => {
                self.detail = None;
                self.artist_page = None;
                self.all_artists_open = false;
                self.list_scroll = 0.0;
            }
            oasis::nav::BackStep::Noop => {}
        }
    }

    pub fn go_forward(&mut self) {
        if let Some(route) = self.nav.forward().cloned() {
            self.apply_route(route);
        }
    }

    /// Buka detail playlist/album dari browse_id (dipakai
    /// HomeCard + history). Push history di pemanggil.
    pub fn open_detail_by_browse(&mut self, title: String, browse_id: String) {
        self.loading = true;
        self.status = oasis::locale::tr1(self.ui_lang, T::OpeningPlaylist, &(title));
        let tx = self.tx.clone();
        let session = self.auth.clone();
        self.spawn(move || {
            let result = match &session {
                Some(s) => oasis::innertube::playlist_tracks_auth(&browse_id, &s.cookie)
                    .or_else(|_| oasis::innertube::playlist_tracks(&browse_id)),
                None => oasis::innertube::playlist_tracks(&browse_id),
            };
            let _ = tx.send(Msg::PlaylistTracksDone { title, result });
        });
    }

    /// Putar satu video/episode dari kartu Home (batch 10,
    /// W4): Track dibangun dari kartu — judul = judul kartu,
    /// artis = bagian pertama subtitle, durasi 0 = belum
    /// diketahui (dikoreksi StreamReady pas stream jalan,
    /// lihat Msg::StreamReady), cover = cover kartu.
    /// Antrean diganti isi satu lagu ini, kayak klik lagu
    /// Home (HomeSong) yang mengganti antrean ke seksi itu.
    pub fn play_home_video(&mut self, card: &oasis::model::PlaylistCard, video_id: &str) {
        let track = oasis::model::Track {
            title: card.title.clone(),
            artist: video_track_artist(&card.subtitle).to_string(),
            album: String::new(),
            duration_sec: 0.0,
            cover_url: card.cover_url.clone(),
            source: oasis::model::Source::YouTube {
                video_id: video_id.to_string(),
            },
        };
        self.queue.set(vec![track], 0);
        self.play_current();
    }

    /// Buka detail lokal dari judul (Lagu Disukai / Downloaded /
    /// nama playlist lokal). Dipakai history + rail Downloads.
    pub fn open_local_detail(&mut self, title: &str) {
        if title == "Downloaded" {
            self.open_downloads_detail();
            return;
        }
        if let Some(p) = self.playlists.iter().find(|p| p.name == title) {
            let tracks = p.tracks.clone();
            self.detail = Some(Detail {
                title: title.to_string(),
                tracks,
            });
            self.tab = Tab::Home;
            self.list_scroll = 0.0;
            return;
        }
        if title.to_lowercase().contains("disukai") {
            if let Some(sec) = self
                .home_sections
                .iter()
                .find(|s| s.title.to_lowercase().contains("disukai"))
            {
                self.detail = Some(Detail {
                    title: sec.title.clone(),
                    tracks: sec.songs.clone(),
                });
                self.tab = Tab::Home;
                self.list_scroll = 0.0;
                return;
            }
            if self.auth.is_some() {
                self.status = self.tr(T::LikedNotLoaded).into();
                self.load_home();
            } else {
                self.status = self.tr(T::LikedNeedsLogin).into();
            }
            return;
        }
        self.status = oasis::locale::tr1(self.ui_lang, T::TrackGone, &(title));
    }

    /// Detail Downloaded: hanya file yang masih utuh di disk.
    /// File hilang/rusak tidak ditampilkan (jujur, bukan baris mati).
    pub fn open_downloads_detail(&mut self) {
        let ok: Vec<Track> = self
            .downloads
            .iter()
            .filter(|d| oasis::downloads::verify_on_disk(d))
            .map(|d| d.as_track())
            .collect();
        let n = self.downloads.len();
        if ok.len() < n {
            self.status = oasis::locale::tr3(
                self.ui_lang,
                T::DownloadedPartial,
                &(ok.len()),
                &(n),
                &(n - ok.len()),
            );
        } else {
            self.status = oasis::locale::tr1(self.ui_lang, T::DownloadedCount, &(ok.len()));
        }
        self.detail = Some(Detail {
            title: "Downloaded".into(),
            tracks: ok,
        });
        self.tab = Tab::Home;
        self.list_scroll = 0.0;
    }

    /// Muat kategori Jelajah dari server sekali per sesi
    /// (v0.1.46, port APK v31). Gagal = status jujur + kartu
    /// kosong (bukan kategori karangan).
    pub fn load_categories(&mut self) {
        if self.explore_cats_requested {
            return;
        }
        self.explore_cats_requested = true;
        let tx = self.tx.clone();
        self.spawn(move || {
            let _ = tx.send(Msg::CategoriesDone(oasis::innertube::categories()));
        });
    }

    /// Cover asli satu kategori (lazy, satu thread per kategori
    /// yang belum dicoba — pola APK: sekuensial + cache).
    pub fn load_category_cover(&mut self, params: String) {
        if self.explore_covers.contains_key(&params) {
            return;
        }
        self.explore_covers.insert(params.clone(), None);
        let tx = self.tx.clone();
        self.spawn(move || {
            let cover = oasis::innertube::category_cover(&params);
            let _ = tx.send(Msg::CatCoverDone { params, cover });
        });
    }

    /// Radio dari satu lagu benih (v0.1.46, port APK v29).
    /// `auto` = autoplay habis antrean (ditambah ke antrean,
    /// bukan ganti); manual = ganti antrean + putar.
    pub fn start_radio(&mut self, video_id: String, title: String, auto: bool) {
        if self.radio_pending {
            return;
        }
        self.radio_pending = true;
        self.radio_auto = auto;
        self.status = oasis::locale::tr1(self.ui_lang, T::LoadingRadio, &(title));
        let tx = self.tx.clone();
        self.spawn(move || {
            let _ = tx.send(Msg::RadioDone(oasis::innertube::radio(&video_id)));
        });
    }

    /// Halaman artis dari nama (v0.1.46, port APK v8): cari
    /// dulu browseId channel-nya, lalu muat halamannya. Dua
    /// langkah di satu worker supaya UI tidak ngeblok.
    pub fn open_artist_by_name(&mut self, name: String) {
        if self.artist_loading {
            return;
        }
        self.artist_loading = true;
        self.status = oasis::locale::tr1(self.ui_lang, T::OpeningPage, &(name));
        let tx = self.tx.clone();
        self.spawn(move || {
            let res = oasis::innertube::artist_search(&name)
                .and_then(|id| oasis::innertube::artist_page(&id));
            let _ = tx.send(Msg::ArtistDone(res));
        });
    }

    pub fn open_artist_by_id(&mut self, browse_id: String, name: String) {
        if self.artist_loading {
            return;
        }
        self.artist_loading = true;
        self.status = oasis::locale::tr1(self.ui_lang, T::OpeningPage, &(name));
        let tx = self.tx.clone();
        self.spawn(move || {
            let _ = tx.send(Msg::ArtistDone(oasis::innertube::artist_page(&browse_id)));
        });
    }

    /// Thumbnail artis Home + Semua artis (fix batch 5 item 2):
    /// resolve nama -> (browseId, cover_url) SEKALI per nama.
    /// Cache disk `artist-thumbs.json` dimuat sekali ke memori;
    /// nama yang hilang di-resolve SATU worker sekuensial
    /// (search B1, cadangan halaman artis B2 — lihat
    /// `innertube::artist_thumb`), hasilnya masuk memori +
    /// cache disk. Nama gagal = dead sesi ini (jangan hantam
    /// server tiap frame — draw_home jalan tiap frame).
    /// Dipanggil pas draw_home sesudah home_artists dihitung.
    pub fn maybe_fetch_artist_thumbs(&mut self) {
        if !self.artist_thumbs_disk_loaded {
            self.artist_thumbs_disk_loaded = true;
            for e in oasis::artist_thumbs::load_entries_at(&oasis::artist_thumbs::cache_path())
            {
                self.artist_thumbs.insert(e.key, e.cover_url);
            }
        }
        let missing: Vec<String> = self
            .home_artists
            .iter()
            .filter(|n| {
                let key = oasis::artist_thumbs::key_of(n);
                !self.artist_thumbs.contains_key(&key)
                    && !self.artist_thumb_fetching.contains(&key)
                    && !self.artist_thumb_dead.contains(&key)
            })
            .map(|n| n.clone())
            .collect();
        if missing.is_empty() {
            return;
        }
        for n in &missing {
            self.artist_thumb_fetching
                .insert(oasis::artist_thumbs::key_of(n));
        }
        let tx = self.tx.clone();
        self.spawn(move || {
            let mut done = Vec::new();
            let mut failed = Vec::new();
            for name in missing {
                match oasis::innertube::artist_thumb(&name) {
                    Ok(t) => done.push(t),
                    Err(_) => failed.push(name),
                }
            }
            let _ = tx.send(Msg::ArtistThumbs { done, failed });
        });
    }

    /// About the artist panel kanan (revisi Resona 0.1.47):
    /// muat halaman artis lagu yang sedang diputar (sekali
    /// per lagu, cuma pas panel kanan kelihatan w>=1080).
    /// Gagal = panel pakai fallback jujur, jangan karang bio.
    pub fn maybe_load_np_artist(&mut self) {
        if self.w < 1080.0 || self.np_artist_loading {
            return;
        }
        let Some(t) = self.current_track() else {
            return;
        };
        if !matches!(t.source, Source::YouTube { .. }) || t.artist.trim().is_empty() {
            return;
        }
        let key = t.key();
        if key == self.np_artist_key {
            return;
        }
        self.np_artist_key = key.clone();
        self.np_artist = None;
        self.np_artist_loading = true;
        let name = t
            .artist
            .split(',')
            .next()
            .unwrap_or(&t.artist)
            .trim()
            .to_string();
        let tx = self.tx.clone();
        self.spawn(move || {
            let res = oasis::innertube::artist_search(&name)
                .and_then(|id| oasis::innertube::artist_page(&id));
            let _ = tx.send(Msg::NpArtistDone { key, result: res });
        });
    }

    /// "Tidak tertarik" (v0.1.46, port APK v21): sembunyikan
    /// lagu ini dari Home (key), simpan persisten.
    pub fn hide_track(&mut self, t: &Track) {
        let key = t.key();
        if !self.hidden_tracks.contains(&key) {
            self.hidden_tracks.push(key.clone());
            self.hidden_track_names
                .insert(key, format!("{} — {}", t.title, t.artist));
            self.save_settings();
        }
        self.status = oasis::locale::tr1(self.ui_lang, T::HiddenFromHome, &(t.title));
    }

    pub fn hide_artist(&mut self, t: &Track) {
        let first = t
            .artist
            .split(',')
            .next()
            .unwrap_or(&t.artist)
            .trim()
            .to_string();
        if !first.is_empty()
            && !self
                .hidden_artists
                .iter()
                .any(|a| a.eq_ignore_ascii_case(&first))
        {
            self.hidden_artists.push(first.clone());
            self.save_settings();
        }
        self.status = oasis::locale::tr1(self.ui_lang, T::ArtistHiddenFromHome, &(first));
    }

    /// Kartu Featured Home (revisi Resona 0.1.47): playlist
    /// pertama dari server di semua seksi Home — data asli
    /// (judul/cover dari server). Kalau server tidak
    /// mengirim playlist itu, kartu tidak digambar; jangan
    /// karang judul "Indo Indie On Repeat".
    pub fn featured_playlist(&self) -> Option<oasis::model::PlaylistCard> {
        // Batch 10, W4: Featured HANYA playlist/album — kartu
        // Video/Episode/Artist tidak bisa dibuka sebagai
        // detail (Play-nya butuh playlist_tracks). Video
        // diputar langsung dari strip-nya (HomeCard), bukan
        // dari Featured.
        self.home_sections
            .iter()
            .flat_map(|s| s.playlists.iter())
            .filter(|c| {
                matches!(
                    &c.kind,
                    oasis::model::CardKind::Playlist | oasis::model::CardKind::Album
                )
            })
            .next()
            .cloned()
    }

    /// Lagu hero yang sedang tampil (buat eye-off + nama artis).
    /// Dari daftar TAMPIL (filter "tidak tertarik" ikut).
    pub fn hero_track(&self) -> Option<Track> {
        let songs = self.first_visible_songs();
        songs
            .get(self.hero_idx.min(songs.len().saturating_sub(1)))
            .cloned()
    }

    /// Unduh lagu offline (v0.1.46, port APK v26): ambil URL
    /// stream dulu (kualitas download = kualitas stream),
    /// lalu unduh + verifikasi di worker.
    pub fn start_download(&mut self, track: Track) {
        if self.download_busy {
            self.status = self.tr(T::DownloadBusy).into();
            return;
        }
        let video_id = match &track.source {
            Source::YouTube { video_id } => video_id.clone(),
            Source::Local { .. } => {
                self.status = self.tr(T::LocalSongExists).into();
                return;
            }
        };
        if self.downloads.iter().any(|d| d.video_id == video_id) {
            self.status = oasis::locale::tr1(self.ui_lang, T::AlreadyDownloaded, &(track.title));
            return;
        }
        self.download_busy = true;
        self.status = oasis::locale::tr1(self.ui_lang, T::DownloadingTrack, &(track.title));
        let tx = self.tx.clone();
        let visitor = self.visitor.clone();
        self.spawn(move || {
            let res = oasis::innertube::stream_url(&video_id, visitor.as_deref())
                .and_then(|info| oasis::downloads::download_track(&track, &info.url));
            let _ = tx.send(Msg::DownloadDone(res));
        });
    }

    /// Buka dialog cari lirik manual (v0.1.46, port APK v28).
    pub fn open_lyric_candidates(&mut self) {
        let Some(t) = self.current_track() else {
            return;
        };
        if self.lyric_cand_busy {
            return;
        }
        self.lyric_cand_busy = true;
        self.lyric_cand_open = true;
        self.lyric_candidates.clear();
        self.lyric_cand_key = t.key();
        let (title, artist, dur) = (t.title.clone(), t.artist.clone(), t.duration_sec);
        let tx = self.tx.clone();
        let key = t.key();
        self.spawn(move || {
            let cands = oasis::lrclib::search_candidates(&title, &artist, dur);
            let _ = tx.send(Msg::LyricCandidatesDone { key, cands });
        });
    }

    /// Terapkan pilihan lirik manual: simpan mapping + ambil
    /// lirik id itu (bukan fetch otomatis lagi).
    pub fn apply_lyric_pick(&mut self, idx: usize) {
        let Some(cand) = self.lyric_candidates.get(idx).cloned() else {
            return;
        };
        let key = self.lyric_cand_key.clone();
        self.lyric_mappings.insert(key.clone(), cand.id);
        self.save_settings();
        self.lyric_cand_open = false;
        self.status =
            oasis::locale::tr2(self.ui_lang, T::LyricsPicked, &(cand.title), &(cand.artist));
        self.refetch_lyrics();
    }

    /// Ambil ulang lirik lagu sekarang (sesudah pilih/hapus
    /// mapping manual).
    pub fn refetch_lyrics(&mut self) {
        let Some(t) = self.current_track() else {
            return;
        };
        let key = t.key();
        let mapping = self.lyric_mappings.get(&key).copied();
        let (title, artist, album, dur) = (
            t.title.clone(),
            t.artist.clone(),
            t.album.clone(),
            t.duration_sec,
        );
        // Lirik lokal (sidecar .lrc / tag) didahulukan sebelum online
        // — lihat oasis::lyrics::fetch_lyrics_mapped.
        let local_path = match &t.source {
            Source::Local { path } => Some(path.clone()),
            _ => None,
        };
        let tx = self.tx.clone();
        self.spawn(move || {
            let (lyrics, attempts) = oasis::lyrics::fetch_lyrics_traced(
                &title,
                &artist,
                &album,
                dur,
                mapping,
                local_path.as_deref().map(std::path::Path::new),
            );
            let _ = tx.send(Msg::Lyrics {
                key,
                lyrics,
                attempts,
            });
        });
    }

    /// Commit drag reorder 6-titik (v0.1.46, port APK v27):
    /// pindah SEKALI pas lepas + simpan persisten.
    pub fn commit_drag(&mut self) {
        if let Some((from, to)) = self.queue_drag.take() {
            if self.queue.move_to(from, to) {
                self.status =
                    oasis::locale::tr2(self.ui_lang, T::QueueReordered, &(from + 1), &(to + 1));
                self.save_settings();
            }
        }
        if let Some((from, to)) = self.pl_drag.take() {
            if let Some(open) = self.pl_open {
                if let Some(p) = self.playlists.get_mut(open) {
                    if p.move_track(from, to) {
                        self.status =
                            oasis::locale::tr1(self.ui_lang, T::PlaylistReordered, &(p.name));
                        self.save_settings();
                    }
                }
            }
        }
        // Feel drag selesai: animasi geser + garis drop reset.
        self.drag_row_cur.clear();
        self.drag_line_y = None;
        self.drag_anim_last = None;
    }

    /// Awal drag reorder (dipanggil dari on_action pas grip
    /// ditekan): catat jarak pegang + siapkan animasi feel.
    /// `row_top` = tepi atas baris (konten), `r` = hit grip.
    fn drag_start(&mut self, n: usize, row_top: f32) {
        self.drag_grab_dy = self.mouse.1 - (row_top + TITLEBAR_H);
        self.drag_lift_top = row_top;
        self.drag_row_cur = vec![0.0; n];
        self.drag_line_y = None;
        self.drag_anim_last = Some(std::time::Instant::now());
    }

    /// Hitung tujuan drag dari posisi mouse (dipanggil tiap
    /// mousemove pas drag aktif). `y` = koordinat window
    /// (sudah termasuk TITLEBAR_H, sama kayak geometri draw).
    /// Tujuan dihitung dari TENGAH baris terangkat (bukan
    /// ujung kursor) — stabil di mana pun grip dipegang;
    /// baris terangkat + garis drop dicatat buat draw.
    pub fn update_drag_target(&mut self, y: f32) {
        if let Some((from, _)) = self.queue_drag {
            if let Some((top, row_h, start)) = self.drag_geom_queue {
                let n = self.queue.tracks.len();
                let list_top = top - TITLEBAR_H - start as f32 * row_h;
                self.drag_lift_top = oasis::drag_lift_top(
                    y - TITLEBAR_H,
                    self.drag_grab_dy,
                    list_top,
                    list_top + n as f32 * row_h,
                    row_h,
                );
                let center = y - self.drag_grab_dy + row_h / 2.0;
                let to = oasis::drag_target(center, top, row_h, start, n);
                self.queue_drag = Some((from, to));
                let line = oasis::drag_drop_line_y(list_top, row_h, to);
                if self.drag_line_y.is_none() {
                    self.drag_line_y = Some(line);
                }
            }
        }
        if let Some((from, _)) = self.pl_drag {
            if let Some((top, row_h)) = self.drag_geom_pl {
                if let Some(open) = self.pl_open {
                    let n = self
                        .playlists
                        .get(open)
                        .map(|p| p.tracks.len())
                        .unwrap_or(0);
                    let list_top = top - TITLEBAR_H;
                    self.drag_lift_top = oasis::drag_lift_top(
                        y - TITLEBAR_H,
                        self.drag_grab_dy,
                        list_top,
                        list_top + n as f32 * row_h,
                        row_h,
                    );
                    let center = y - self.drag_grab_dy + row_h / 2.0;
                    let to = oasis::drag_target(center, top, row_h, 0, n);
                    self.pl_drag = Some((from, to));
                    let line = oasis::drag_drop_line_y(list_top, row_h, to);
                    if self.drag_line_y.is_none() {
                        self.drag_line_y = Some(line);
                    }
                }
            }
        }
    }

    /// Home dimuat lazy sesudah window tampil (tick pertama), bukan
    /// saat launch: baseline idle tidak naik gara-gara rekomendasi.
    pub fn load_home(&mut self) {
        if self.home_requested {
            return;
        }
        // fix17: Home baru = URL cover baru — kunci yang dulu
        // mati 404 boleh dicoba lagi (bukan mati selamanya).
        self.thumb_dead.clear();
        self.home_requested = true;
        self.loading = true;
        let tx = self.tx.clone();
        let session = self.auth.clone();
        let lang = self.ui_lang;
        self.spawn(move || {
            // Login ada: Home personal dulu. Sesi ditolak/
            // kedaluwarsa BUKAN akhir dunia — jatuh ke Home umum,
            // status jujur.
            if let Some(s) = session {
                match oasis::innertube::home_personal(&s.cookie) {
                    Ok(sections) => {
                        let _ = tx.send(Msg::HomeDone(Ok(sections), None));
                        return;
                    }
                    Err(e) => {
                        let note = oasis::locale::tr1(lang, T::PersonalDataRejected, &(e));
                        let _ = tx.send(Msg::HomeDone(oasis::innertube::home(), Some(note)));
                        return;
                    }
                }
            }
            let _ = tx.send(Msg::HomeDone(oasis::innertube::home_rich(), None));
        });
    }

    /// Login simpel kayak Resona: klik -> jendela login Google
    /// kebuka -> dia login -> beres. Tanpa Client ID.
    pub fn start_login(&mut self) {
        if self.auth_busy {
            return;
        }
        self.auth_busy = true;
        self.auth_panel = false;
        self.auth_focus = false;
        self.status = self.tr(T::LoginWindowOpen).into();
        login::open_login_window(self.tx.clone(), self.hwnd.0 as isize, self.ui_lang);
    }

    /// Cadangan kalau Google nolak jendela tertanam: tempel cookie
    /// sesi dari browser biasa. Tetap tanpa Client ID.
    pub fn save_cookie_login(&mut self) {
        match oasis::auth::normalize_cookie(&self.auth_cookie_text) {
            Some(cookie) => {
                let session = oasis::auth::Session {
                    cookie,
                    account_name: String::new(),
                    account_photo: String::new(),
                };
                match oasis::auth::save_session(&session) {
                    Ok(()) => {
                        self.auth_cookie_text.clear();
                        self.auth_panel = false;
                        self.auth_focus = false;
                        self.finish_login(session);
                    }
                    Err(e) => {
                        self.status = oasis::locale::tr1(self.ui_lang, T::SessionSaveFailed, &(e))
                    }
                }
            }
            None => {
                self.status = self.tr(T::CookieNoSapisid).into();
            }
        }
    }

    /// Sesudah sesi didapat (jendela login / tempel cookie): ambil
    /// nama akun di background, muat Home personal.
    pub fn finish_login(&mut self, session: oasis::auth::Session) {
        self.auth_busy = false;
        let tx = self.tx.clone();
        let cookie = session.cookie.clone();
        self.spawn(move || {
            let mut s = session;
            let (name, photo) = oasis::innertube::account_info(&cookie);
            if let Some(name) = name {
                s.account_name = name;
            }
            if let Some(photo) = photo {
                s.account_photo = photo;
            }
            let _ = oasis::auth::save_session(&s);
            let _ = tx.send(Msg::AuthDone(Ok(s)));
        });
        self.status = self.tr(T::LoginRead).into();
    }

    pub fn create_playlist(&mut self) {
        let name = self.pl_name_text.trim().to_string();
        let name = if name.is_empty() {
            format!("Playlist {}", self.playlists.len() + 1)
        } else {
            name
        };
        self.playlists
            .push(oasis::model::Playlist::new(name.clone()));
        self.pl_name_text.clear();
        self.status = oasis::locale::tr1(self.ui_lang, T::PlaylistCreated, &(name));
        self.save_settings();
    }

    fn add_track_to_playlist(&mut self, idx: usize) {
        if idx >= self.playlists.len() {
            return;
        }
        // Mode bulk (menu playlist "Add to playlist", v0.1.52):
        // semua lagu sekaligus, dedupe per lagu, hitung yang
        // masuk vs yang sudah ada.
        if let Some((tracks, label)) = self.bulk_add.take() {
            let pl_name = self.playlists[idx].name.clone();
            let mut added = 0;
            let mut dup = 0;
            for t in tracks {
                if self.playlists[idx].add(t) {
                    added += 1;
                } else {
                    dup += 1;
                }
            }
            self.status = if dup == 0 {
                oasis::locale::tr3(
                    self.ui_lang,
                    T::SongsAddedToPlaylist,
                    &(added),
                    &(label),
                    &(pl_name),
                )
            } else {
                oasis::locale::tr4(
                    self.ui_lang,
                    T::SongsAddedToPlaylistDup,
                    &(added),
                    &(label),
                    &(pl_name),
                    &(dup),
                )
            };
            self.save_settings();
            return;
        }
        let Some(track) = self.add_menu.take() else {
            return;
        };
        if idx >= self.playlists.len() {
            return;
        }
        let title = track.title.clone();
        let pl_name = self.playlists[idx].name.clone();
        if self.playlists[idx].add(track) {
            self.status =
                oasis::locale::tr2(self.ui_lang, T::AddedToPlaylist, &(title), &(pl_name));
        } else {
            self.status =
                oasis::locale::tr2(self.ui_lang, T::AlreadyInPlaylist, &(title), &(pl_name));
        }
        self.save_settings();
    }

    pub fn spawn_scan(&mut self, folder: String) {
        self.loading = true;
        self.status = oasis::locale::tr1(self.ui_lang, T::ScanningFolder, &(folder));
        let tx = self.tx.clone();
        self.spawn(move || {
            let tracks = oasis::local::scan_folder(std::path::Path::new(&folder));
            let _ = tx.send(Msg::LocalScan { folder, tracks });
        });
    }

    /// Cek manifest update desktop di worker (v0.1.45): tidak
    /// blokir UI thread, hasil balik lewat Msg::UpdateChecked.
    /// `manual` = tombol Settings (gagal = status jujur);
    /// cek otomatis gagal = diam, Settings yang bicara.
    pub fn check_update(&mut self, manual: bool) {
        if self.update_checking {
            if manual {
                self.status = self.tr(T::StillCheckingUpdates).into();
            }
            return;
        }
        self.update_checking = true;
        self.status = self.tr(T::CheckingUpdates).into();
        let tx = self.tx.clone();
        self.spawn(move || {
            let result = oasis::updater::fetch_manifest();
            let _ = tx.send(Msg::UpdateChecked(result, manual));
        });
    }

    /// Unduh file update di worker (exe + loader kalau hash
    /// berubah + helper), verifikasi SHA-256 di sana. Hasil
    /// balik lewat Msg::UpdateDownloaded; kalau Ok, apply
    /// otomatis (user sudah setuju di popup "Update sekarang").
    pub fn start_update_download(&mut self, manifest: oasis::updater::DesktopManifest) {
        if self.update_downloading {
            self.status = self.tr(T::UpdateDownloading).into();
            return;
        }
        self.update_downloading = true;
        self.status =
            oasis::locale::tr1(self.ui_lang, T::DownloadingUpdate, &(manifest.version_name));
        let tx = self.tx.clone();
        self.spawn(move || {
            let result = download_update_files(&manifest);
            let _ = tx.send(Msg::UpdateDownloaded(result));
        });
    }

    /// Pasang update yang sudah diunduh + terverifikasi: tulis
    /// pending.json, luncurkan helper TERELEVASI (verb "runas",
    /// satu prompt UAC), lalu keluar.
    /// Musik BERHENTI di sini (app keluar, helper ganti exe,
    /// app jalan lagi) — by design, jangan diklaim update
    /// jalan sambil lagu tetap muter.
    pub fn apply_update(&mut self) {
        let Some(pending) = self.update_pending.clone() else {
            self.status = self.tr(T::NoUpdateReady).into();
            return;
        };
        if let Err(e) = oasis::updater::write_pending(&pending) {
            self.status = oasis::locale::tr1(self.ui_lang, T::UpdateCancelled, &(e));
            return;
        }
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()));
        let Some(helper) = exe_dir.map(|d| d.join("oasis-updater.exe")) else {
            self.status = self.tr(T::UpdateCancelledNoExe).into();
            return;
        };
        if !helper.exists() {
            self.status = self.tr(T::UpdateCancelledNoUpdater).into();
            return;
        }
        let pending_path = oasis::updater::pending_path();
        // Batch 12, pendekatan A (laporan UAC §4A): helper HARUS
        // jalan terelevasi, kalau tidak ia tidak bisa menimpa
        // Oasis.exe di Program Files (Access denied). Satu prompt
        // UAC per update, tepat di momen ini. Tolak UAC (1223) =
        // status jujur "Update dibatalkan di prompt UAC", app
        // JANGAN keluar — quit hanya sesudah launch OK, seperti
        // urutan lama (spawn biasa diganti `runas`, BUKAN dihapus
        // urutannya). Spawn biasa TIDAK BOLEH dipakai lagi di sini.
        match oasis::updater::launch_elevated_helper(&helper, &pending_path) {
            Ok(()) => {
                self.save_settings();
                self.quit = true;
                unsafe {
                    let _ = PostMessageW(self.hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
                }
            }
            Err(e) => {
                self.status = e.message();
            }
        }
    }

    pub fn on_drop(&mut self, paths: Vec<String>) {
        for p in &paths {
            let path = std::path::Path::new(p);
            if path.is_dir() {
                self.tab = Tab::Local;
                self.local_folder = Some(p.clone());
                self.spawn_scan(p.clone());
                return;
            }
        }
        let tracks: Vec<Track> = paths
            .iter()
            .filter(|p| oasis::local::is_audio(std::path::Path::new(p)))
            .map(|p| oasis::local::track_from_file(std::path::Path::new(p)))
            .collect();
        if !tracks.is_empty() {
            self.tab = Tab::Local;
            self.local_tracks = tracks;
            self.status =
                oasis::locale::tr1(self.ui_lang, T::DragDropFiles, &(self.local_tracks.len()));
            self.list_scroll = 0.0;
        }
    }

    /// Hasil search lirik saat ini (indeks baris).
    pub fn lyrics_matches(&self) -> Vec<usize> {
        match &self.lyrics {
            Some(l) => oasis::lrc::find_matches(&l.lines, &self.lyrics_query),
            None => Vec::new(),
        }
    }

    /// Query berubah: tuju hasil pertama, scroll baris itu ke
    /// tengah vertikal panel (ruang atas-bawah seimbang).
    pub fn lyrics_query_changed(&mut self) {
        self.lyrics_match = 0;
        if let Some(&line) = self.lyrics_matches().first() {
            self.lyrics_scroll_to(line);
        }
    }

    /// Lompat antar hasil search (wrap), baris tujuan ke tengah.
    pub fn lyrics_jump_match(&mut self, dir: i32) {
        let m = self.lyrics_matches();
        if m.is_empty() {
            return;
        }
        let n = m.len() as i32;
        self.lyrics_match = ((self.lyrics_match as i32 + dir).rem_euclid(n)) as usize;
        self.lyrics_scroll_to(m[self.lyrics_match]);
    }

    /// Scroll supaya baris `line` tepat di tengah tinggi area
    /// lirik. Area lirik: top 104 (judul+search) s.d. atas
    /// nowbar; geometri sama dengan draw_lyrics. Scroll boleh
    /// negatif: baris pertama/terakhir tetap bisa middle
    /// vertikal dengan ruang kosong atas/bawah secukupnya
    /// (Mr Wan 18:00 WIB).
    /// Tinggi tiap baris lirik: baris panjang yang wrap 2
    /// baris dapat tinggi dobel (dulu pill 34px motong teks
    /// wrap, kelihatan di screenshot 20:29 WIB). Estimasi
    /// lebar karakter f14/f16, bukan layout per baris.
    pub fn lyric_heights(&self, panel_w: f32) -> Vec<f32> {
        let Some(l) = &self.lyrics else {
            return Vec::new();
        };
        let text_w = (panel_w - PAD * 2.0 - 16.0).max(80.0);
        l.lines
            .iter()
            .enumerate()
            .map(|(i, line)| {
                let est = line.text.chars().count() as f32 * 7.6;
                let rows = (est / text_w).ceil().clamp(1.0, 3.0);
                // Baris terjemahan di bawah asli (APK v28 tinggi
                // baris 56->80): slot desktop +24 cuma buat baris
                // yang terjemahannya beneran tampil, biar center+
                // middle dan pill tidak motong teks.
                let trans = self.translation_line(i);
                let extra = if oasis::translate::show_line(&line.text, trans) {
                    let test = trans.unwrap_or("").chars().count() as f32 * 6.4;
                    let trows = (test / text_w).ceil().clamp(1.0, 2.0);
                    24.0 * trows
                } else {
                    0.0
                };
                34.0 * rows + extra
            })
            .collect()
    }

    /// Baris terjemahan indeks i (None kalau mati/belum ada).
    pub fn translation_line(&self, i: usize) -> Option<&str> {
        if !self.lyric_translate {
            return None;
        }
        self.translation.as_ref()?.get(i).map(|s| s.as_str())
    }

    /// Muat terjemahan lirik sekarang kalau toggle nyala
    /// (port maybeLoadTranslation APK v28): cache persisten
    /// dulu, baru jaringan di worker; status loading/error
    /// jujur, hasil basi dibuang lewat key lagu|bahasa|hash.
    pub fn maybe_load_translation(&mut self) {
        let Some(l) = &self.lyrics else { return };
        if l.lines.is_empty() || self.lyrics_key.is_empty() {
            return;
        }
        if !self.lyric_translate {
            self.translation = None;
            self.translation_key.clear();
            self.translation_loading = false;
            self.translation_status.clear();
            return;
        }
        let texts: Vec<String> = l.lines.iter().map(|x| x.text.clone()).collect();
        let lang_label = self.lyric_translate_lang.clone();
        let lang = oasis::translate::code_for(&lang_label);
        let hash = oasis::translate::lyrics_hash(&texts);
        let key = oasis::translate::cache_key(&self.lyrics_key, lang, &hash);
        if key == self.translation_key && self.translation.is_some() {
            self.translation_status = self.tr(T::TranslationActive).into();
            return;
        }
        if let Some(cached) = oasis::translate::cached(&key) {
            if cached.len() == texts.len() {
                self.translation = Some(cached);
                self.translation_key = key;
                self.translation_loading = false;
                self.translation_status = self.tr(T::TranslationActive).into();
                return;
            }
        }
        if self.translation_loading && key == self.translation_key {
            return;
        }
        self.translation_key = key.clone();
        self.translation_loading = true;
        self.translation_status = self.tr(T::Translating).into();
        let tx = self.tx.clone();
        self.spawn(move || {
            let result = oasis::translate::translate(&texts, lang);
            if let Ok(r) = &result {
                oasis::translate::cache_put(&key, r.lines.clone());
            }
            let _ = tx.send(Msg::Translation {
                key,
                lang_label,
                result,
            });
        });
    }
    pub fn lyrics_scroll_to(&mut self, line: usize) {
        let top = 104.0;
        let bottom = self.h - NOWBAR_H - 16.0;
        let heights = self.lyric_heights(self.layout_now);
        let offset: f32 = heights.iter().take(line).sum();
        let lh = heights.get(line).copied().unwrap_or(34.0);
        self.lyrics_scroll = offset - (bottom - top) / 2.0 + lh / 2.0;
    }

    /// Auto-hide panel melayang (Mr Wan 23:03 WIB): menu
    /// titik-tiga, sleep, queue, tambah playlist, panel login
    /// wajib nutup klik luar + Esc, jangan stay kebuka.
    pub fn close_floating(&mut self) {
        // v0.1.50: queue_open BUKAN floating lagi (antrean
        // inline di panel kanan) — Esc/klik-kanan/Alt-Tab
        // tidak lagi menutup seksi antrean. Yang ditutup =
        // overlay panel kanan window sempit.
        self.np_overlay_open = false;
        self.sleep_menu = false;
        self.more_menu = false;
        self.mini_flyout = false;
        self.output_menu = false;
        self.add_menu = None;
        self.auth_panel = false;
        self.auth_focus = false;
        self.translate_menu = false;
        self.np_menu = false;
        self.detail_menu = false;
        self.timeline_menu = false;
        self.theme_menu = false;
        self.language_menu = false;
        self.quality_menu = false;
        self.update_popup = false;
        self.lyric_cand_open = false;
        // v0.1.52: menu "+" Library / panel impor / menu
        // playlist / rename + konteks bulk-add — satu floating
        // saja dalam satu waktu (aturan 23:03 WIB).
        self.lib_plus_menu = false;
        self.import_open = false;
        self.import_link_focus = false;
        self.import_name_focus = false;
        self.pl_menu = None;
        self.pl_rename_idx = None;
        self.pl_rename_focus = false;
        self.bulk_add = None;
    }

    /// Hide explicit/video APK: heuristik judul sama persis
    /// (server tidak kirim flag ke daftar desktop). Logika di
    /// builder.rs biar generate builder + tes pakai yang sama.
    pub fn filtered_out(&self, t: &Track) -> bool {
        oasis::builder::is_filtered(&t.title, &t.artist, self.hide_explicit, self.hide_video)
    }

    /// Lagu Home yang TAMPIL di seksi ke-`sec` (sesudah filter
    /// "tidak tertarik", v0.1.46). SEMUA indeks Home
    /// (HomeSong / AddMenu kind 2 / hero) memakai daftar ini,
    /// bukan home_sections mentah — display (draw_home) +
    /// handler satu aturan, klik tidak pernah salah lagu.
    pub fn visible_home_songs(&self, sec: usize) -> Vec<Track> {
        self.home_sections
            .get(sec)
            .map(|s| {
                s.songs
                    .iter()
                    .filter(|t| {
                        !oasis::hidden::is_hidden(t, &self.hidden_tracks, &self.hidden_artists)
                    })
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Lagu tampil seksi pertama yang ada lagunya (hero /
    /// grid / quick picks).
    pub fn first_visible_songs(&self) -> Vec<Track> {
        let Some(sec) = self.home_sections.iter().position(|s| !s.songs.is_empty()) else {
            return Vec::new();
        };
        self.visible_home_songs(sec)
    }

    pub fn builder_choices(&self) -> oasis::builder::Choices {
        oasis::builder::Choices {
            mood: self.builder_mood,
            seed: self.builder_seed.trim().to_string(),
            genre: self.builder_genre,
            energy: self.builder_energy,
            lang: self.builder_lang,
            era: self.builder_era,
            count_idx: self.builder_count,
        }
    }

    /// Playlist Builder: generate di background (prep doc):
    /// 1) kueri utama search, 2) seed -> radio dari 1-2 lagu
    /// benih, 3) lagu dari halaman kategori mood server,
    /// 4) kueri cadangan kalau masih kurang. Gabung/dedupe/
    /// filter/potong di builder.rs. Hasil kurang = jujur,
    /// jangan diisi lagu asal biar angka pas.
    pub fn generate_builder(&mut self, regen: bool) {
        if self.builder_busy {
            return;
        }
        let choices = self.builder_choices();
        let mut queries = oasis::builder::build_queries(&choices);
        if regen {
            // "Cari lagi": kueri cadangan duluan, hasil bisa
            // beda tanpa mengarang lagu.
            queries.rotate_left(1);
        }
        let count = choices.count();
        let hide_explicit = self.hide_explicit;
        let hide_video = self.hide_video;
        // v0.1.36: buang lagu yang sudah dikenal — antrean tersimpan,
        // semua playlist lokal (disukai + Builder sebelumnya), dan
        // seksi Riwayat server di Home. Bukan lagu baru = dibuang.
        let mut exclude: std::collections::HashSet<String> = std::collections::HashSet::new();
        for t in &self.queue.tracks {
            exclude.insert(t.key());
        }
        for pl in &self.playlists {
            for t in &pl.tracks {
                exclude.insert(t.key());
            }
        }
        if let Some(sec) = self
            .home_sections
            .iter()
            .find(|s| s.title.contains("Riwayat"))
        {
            for t in &sec.songs {
                exclude.insert(t.key());
            }
        }
        let allow_long = oasis::builder::wants_longform(&choices);
        self.builder_busy = true;
        self.builder_note.clear();
        self.builder_requested = count;
        self.builder_saved = None;
        self.status = oasis::locale::tr1(
            self.ui_lang,
            T::MakingPlaylist,
            &(choices.summary_lang(self.ui_lang)),
        );
        let tx = self.tx.clone();
        let lang = self.ui_lang;
        self.spawn(move || {
            let mut notes: Vec<String> = Vec::new();
            let mut sources: Vec<Vec<Track>> = Vec::new();
            let mut fetched = 0usize; // kueri build_queries yang sudah dicoba
            let mut seed_tracks: Vec<Track> = Vec::new();
            match oasis::innertube::search(&queries[0]) {
                Ok((tracks, _)) => sources.push(tracks),
                Err(e) => notes.push(oasis::locale::tr1(lang, T::BuilderMainSearchFailed, &(e))),
            }
            fetched = 1;
            if !choices.seed.is_empty() {
                match oasis::innertube::search(&choices.seed) {
                    Ok((seeds, _)) => {
                        seed_tracks = seeds.clone();
                        let mut used = 0;
                        for seed in seeds.iter().take(3) {
                            if used >= 2 {
                                break;
                            }
                            let Source::YouTube { video_id } = &seed.source else {
                                continue;
                            };
                            match oasis::innertube::radio(video_id) {
                                Ok(tracks) => {
                                    sources.push(tracks);
                                    used += 1;
                                }
                                Err(e) => notes.push(oasis::locale::tr2(
                                    lang,
                                    T::BuilderRadioFailed,
                                    &(seed.title),
                                    &(e),
                                )),
                            }
                        }
                        if used == 0 {
                            notes.push(tr(lang, T::BuilderSeedNotFound).to_string());
                        }
                    }
                    Err(e) => {
                        notes.push(oasis::locale::tr1(lang, T::BuilderSeedSearchFailed, &(e)))
                    }
                }
            }
            match oasis::innertube::categories() {
                Ok(cats) => {
                    if let Some(params) =
                        oasis::builder::category_params_for_mood(&cats, choices.mood())
                    {
                        match oasis::innertube::category_tracks(&params) {
                            Ok(tracks) => sources.push(tracks),
                            Err(e) => notes.push(format!("kategori mood gagal: {e}")),
                        }
                    }
                }
                Err(e) => notes.push(format!("daftar kategori gagal: {e}")),
            }
            let have: usize = sources.iter().map(|s| s.len()).sum();
            if have < count {
                for q in queries.iter().skip(1) {
                    match oasis::innertube::search(q) {
                        Ok((tracks, _)) => sources.push(tracks),
                        Err(e) => {
                            notes.push(oasis::locale::tr1(lang, T::BuilderBackupSearchFailed, &(e)))
                        }
                    }
                    fetched += 1;
                    let have2: usize = sources.iter().map(|s| s.len()).sum();
                    if have2 >= count {
                        break;
                    }
                }
            }
            let (mut tracks, mut skipped) = oasis::builder::merge(
                sources,
                count,
                hide_explicit,
                hide_video,
                &exclude,
                allow_long,
            );
            // (5) Hasil masih kurang SESUDAH filter (banyak yang
            // dibuang karena panjang/sudah dikenal): cari lagi dari
            // sumber lain — kueri yang belum dicoba + radio benih
            // ke-4/5 — lalu gabung ulang. Jangan isi lagu lama.
            if tracks.len() < count {
                let mut extra: Vec<Vec<Track>> = vec![tracks.clone()];
                for q in queries.iter().skip(fetched) {
                    match oasis::innertube::search(q) {
                        Ok((t, _)) => extra.push(t),
                        Err(e) => {
                            notes.push(oasis::locale::tr1(lang, T::BuilderBackupSearchFailed, &(e)))
                        }
                    }
                }
                for seed in seed_tracks.iter().skip(3).take(2) {
                    let Source::YouTube { video_id } = &seed.source else {
                        continue;
                    };
                    match oasis::innertube::radio(video_id) {
                        Ok(t) => extra.push(t),
                        Err(e) => notes.push(oasis::locale::tr2(
                            lang,
                            T::BuilderRadioFailed,
                            &(seed.title),
                            &(e),
                        )),
                    }
                }
                let (t2, s2) = oasis::builder::merge(
                    extra,
                    count,
                    hide_explicit,
                    hide_video,
                    &exclude,
                    allow_long,
                );
                tracks = t2;
                skipped += s2;
            }
            let _ = tx.send(Msg::BuilderDone {
                tracks,
                requested: count,
                skipped,
                notes,
            });
        });
    }

    /// Putar hasil builder langsung (tanpa simpan dulu).
    pub fn play_builder(&mut self) {
        if self.builder_results.is_empty() {
            self.status = self.tr(T::BuilderNoResultPlay).into();
            return;
        }
        let list = self.builder_results.clone();
        self.queue.set(list, 0);
        self.play_current();
    }

    /// Simpan hasil builder jadi playlist lokal (nama default
    /// "Builder — <Mood> <Genre>", tambah (2) kalau tabrakan),
    /// lalu buka detailnya. Simpan kedua kali = buka yang sudah
    /// disimpan, jangan mendobel playlist.
    pub fn save_builder(&mut self) {
        if self.builder_results.is_empty() {
            self.status = self.tr(T::BuilderNoResultSave).into();
            return;
        }
        if let Some(idx) = self.builder_saved {
            if idx < self.playlists.len() {
                self.pl_open = Some(idx);
                self.builder_open = false;
                self.builder_seed_focus = false;
                self.list_scroll = 0.0;
                self.status = oasis::locale::tr1(
                    self.ui_lang,
                    T::PlaylistAlreadySaved,
                    &(self.playlists[idx].name),
                );
                return;
            }
        }
        let base = self.builder_choices().default_name();
        let existing: Vec<String> = self.playlists.iter().map(|p| p.name.clone()).collect();
        let name = oasis::builder::unique_name(&existing, &base);
        let mut pl = oasis::model::Playlist::new(name.clone());
        for t in &self.builder_results {
            pl.add(t.clone());
        }
        let n = pl.tracks.len();
        self.playlists.push(pl);
        let idx = self.playlists.len() - 1;
        self.builder_saved = Some(idx);
        self.save_settings();
        self.status = oasis::locale::tr2(self.ui_lang, T::PlaylistSaved, &(name), &(n));
        self.pl_open = Some(idx);
        self.builder_open = false;
        self.builder_seed_focus = false;
        self.list_scroll = 0.0;
    }

    pub fn on_action(&mut self, action: Action, r: D2D_RECT_F, x: f32) {
        if !matches!(
            action,
            Action::LyricsSearchBox
                | Action::LyricsSearchPrev
                | Action::LyricsSearchNext
                | Action::LyricsSearchClear
                | Action::LyricsLine(_)
        ) {
            self.lyrics_search_focus = false;
        }
        if !matches!(action, Action::BuilderSeedBox) {
            self.builder_seed_focus = false;
        }
        // Flyout tray (v0.1.44): SATU floating saja — buka
        // panel melayang lain / mini / fullscreen / login =
        // flyout tutup. Aksi player (PlayPause/Next/Prev/
        // Repeat/Like/Seek) TIDAK menutup: flyout tetap
        // terbuka dan ikut segar lewat flyout_dirty.
        match action {
            Action::QueueToggle
            | Action::QueueOpen
            | Action::SleepMenu
            | Action::MoreMenu
            | Action::OutputMenu
            | Action::NpMenu
            | Action::DetailViewMenu
            | Action::TranslateMenu
            | Action::TimelineMenu
            | Action::AddCurrent
            | Action::MiniToggle
            | Action::FullscreenToggle
            | Action::CheckUpdate
            | Action::UpdateNow
            | Action::UpdateLater
            | Action::UpdatePopupClose
            | Action::AuthOpen => super::flyout::close(self),
            _ => {}
        }
        match action {
            Action::Noop => {}
            Action::TabHome => {
                self.tab = Tab::Home;
                // v0.1.56 fix batch 11 W2: pop ikon nav aktif.
                self.icon_anim_nav(self.tab);
                self.detail = None;
                self.artist_page = None;
                self.all_artists_open = false;
                self.builder_open = false;
                self.list_scroll = 0.0;
                self.nav.push(oasis::nav::Route::Home);
                self.load_home();
            }
            Action::TabYt => {
                self.tab = Tab::YouTube;
                // v0.1.56 fix batch 11 W2: pop ikon nav aktif.
                self.icon_anim_nav(self.tab);
                self.builder_open = false;
                self.list_scroll = 0.0;
                self.nav.push(oasis::nav::Route::Explore);
                self.load_categories();
            }
            Action::TabPlaylist => {
                self.tab = Tab::Playlist;
                // v0.1.56 fix batch 11 W2: pop ikon nav aktif.
                self.icon_anim_nav(self.tab);
                self.builder_open = false;
                self.list_scroll = 0.0;
                self.nav.push(oasis::nav::Route::Library);
            }
            Action::TabPlaylistCreate => {
                self.tab = Tab::Playlist;
                // v0.1.56 fix batch 11 W2: pop ikon nav aktif.
                self.icon_anim_nav(self.tab);
                self.pl_open = None;
                self.builder_open = false;
                self.list_scroll = 0.0;
                self.pl_focus = true;
                self.search_focus = false;
                self.nav.push(oasis::nav::Route::Library);
            }
            // ---- Menu "+" Your Library + impor (v0.1.52) ----
            Action::LibPlusMenu => {
                // Toggle (dipakai tombol "+" sidebar + backdrop
                // panelnya): buka = tutup yang lain dulu.
                let open = !self.lib_plus_menu;
                self.close_floating();
                self.lib_plus_menu = open;
            }
            Action::LibPlusNew => {
                self.close_floating();
                self.on_action(Action::TabPlaylistCreate, rect(0.0, 0.0, 0.0, 0.0), 0.0);
            }
            Action::LibPlusImport => {
                self.close_floating();
                self.import_open = true;
                self.import_link_text.clear();
                self.import_name_text.clear();
                self.import_link_focus = true;
                self.import_name_focus = false;
            }
            Action::ImportClose => {
                self.import_open = false;
                self.import_link_focus = false;
                self.import_name_focus = false;
            }
            Action::ImportLinkBox => {
                self.import_link_focus = true;
                self.import_name_focus = false;
            }
            Action::ImportNameBox => {
                self.import_name_focus = true;
                self.import_link_focus = false;
            }
            Action::ImportSubmit => self.submit_import(),
            Action::PlRenameBox => {
                self.pl_rename_focus = true;
            }
            Action::PlRenameSave => {
                if let Some(i) = self.pl_rename_idx.take() {
                    let name = self.pl_name_text.trim().to_string();
                    if !name.is_empty() && i < self.playlists.len() {
                        self.playlists[i].name = name.clone();
                        self.pl_name_text.clear();
                        self.pl_rename_focus = false;
                        self.status = oasis::locale::tr1(self.ui_lang, T::PlaylistRenamed, &(name));
                        self.save_settings();
                    }
                }
            }
            Action::PlRenameClose => {
                self.pl_rename_idx = None;
                self.pl_rename_focus = false;
                self.pl_name_text.clear();
            }
            Action::HomeSong(sec, idx) => {
                // Indeks = posisi di daftar TAMPIL (sesudah
                // filter "tidak tertarik"), bukan home mentah.
                let list = self.visible_home_songs(sec);
                if idx < list.len() {
                    self.queue.set(list, idx);
                    self.play_current();
                }
            }
            Action::HomeCard(sec, idx) => {
                if let Some(card) = self
                    .home_sections
                    .get(sec)
                    .and_then(|s| s.playlists.get(idx))
                    .cloned()
                {
                    // Batch 10, W4: klik per kind — jangan
                    // semua kartu dibuka sebagai playlist.
                    match home_card_target(&card) {
                        HomeCardTarget::Detail => {
                            // v0.1.46: rute history dicatat
                            // (back balik ke Home), muat ulang
                            // lewat helper bersama. Album MPRE
                            // lewat jalur yang sama
                            // (playlist_tracks -> parse_search,
                            // TERBUKTI probe 2026-12-17:
                            // 8 lagu "Valhalla Reckoning",
                            // 10 lagu "Wake the eagle").
                            self.nav.push(oasis::nav::Route::Detail {
                                title: card.title.clone(),
                                browse_id: card.browse_id.clone(),
                            });
                            self.open_detail_by_browse(card.title.clone(), card.browse_id.clone());
                            if matches!(&card.kind, oasis::model::CardKind::Album) {
                                self.status = oasis::locale::tr1(
                                    self.ui_lang,
                                    T::OpeningAlbum,
                                    &(card.title),
                                );
                            }
                        }
                        HomeCardTarget::ArtistPage => {
                            self.open_artist_by_id(card.browse_id, card.title);
                        }
                        HomeCardTarget::PlayVideo(vid) => {
                            self.play_home_video(&card, &vid);
                        }
                        HomeCardTarget::Unplayable => {
                            self.status =
                                oasis::locale::tr1(self.ui_lang, T::Unplayable, &(card.title));
                        }
                    }
                }
            }
            Action::DetailRow(idx) => {
                if let Some(d) = &self.detail {
                    let list = d.tracks.clone();
                    if idx < list.len() {
                        self.queue.set(list, idx);
                        self.play_current();
                    }
                }
            }
            Action::DetailPlayAll => {
                if let Some(d) = &self.detail {
                    if !d.tracks.is_empty() {
                        let list = d.tracks.clone();
                        self.queue.set(list, 0);
                        self.play_current();
                    }
                }
            }
            Action::AddMenu(kind, a, b) => {
                let track = match kind {
                    0 => self.yt_results.get(a).cloned(),
                    1 => self.local_tracks.get(a).cloned(),
                    2 => self.visible_home_songs(a).get(b).cloned(),
                    4 => self
                        .artist_page
                        .as_ref()
                        .and_then(|p| p.top_songs.get(a))
                        .cloned(),
                    5 => self.pinned_home.get(a).cloned(),
                    _ => self.detail.as_ref().and_then(|d| d.tracks.get(a)).cloned(),
                };
                self.add_menu = track;
                self.add_menu_scroll = 0.0;
            }
            Action::AddTo(idx) => self.add_track_to_playlist(idx),
            Action::AddToNew => {
                let name = format!("Playlist {}", self.playlists.len() + 1);
                self.playlists.push(oasis::model::Playlist::new(name));
                let idx = self.playlists.len() - 1;
                self.add_track_to_playlist(idx);
            }
            Action::AddMenuClose => self.add_menu = None,
            Action::PlNameBox => {
                self.pl_focus = true;
                self.search_focus = false;
            }
            Action::PlCreate => self.create_playlist(),
            Action::PlOpen(idx) => {
                if idx < self.playlists.len() {
                    self.pl_open = Some(idx);
                    self.list_scroll = 0.0;
                }
            }
            Action::PlPlay(idx) => {
                if let Some(p) = self.playlists.get(idx) {
                    if p.tracks.is_empty() {
                        self.status =
                            oasis::locale::tr1(self.ui_lang, T::PlaylistStillEmpty, &(p.name));
                    } else {
                        let list = p.tracks.clone();
                        self.queue.set(list, 0);
                        self.play_current();
                    }
                }
            }
            Action::PlDelete(idx) => {
                if idx < self.playlists.len() {
                    let name = self.playlists[idx].name.clone();
                    self.playlists.remove(idx);
                    if self.pl_open == Some(idx) {
                        self.pl_open = None;
                    }
                    self.status = oasis::locale::tr1(self.ui_lang, T::PlaylistDeleted, &(name));
                    self.save_settings();
                }
            }
            // ---- Menu ⋮ playlist (v0.1.52, port Resona) ----
            Action::PlMenu => {
                self.open_playlist_menu_from_detail();
            }
            Action::PlMenuDownload => {
                if let Some(ctx) = self.pl_menu.take() {
                    self.enqueue_playlist_download(ctx);
                }
            }
            Action::PlMenuAddToPlaylist => {
                if let Some(ctx) = self.pl_menu.take() {
                    if ctx.tracks.is_empty() {
                        self.status = self.tr(T::PlaylistEmpty).into();
                    } else {
                        let label = ctx.title.clone();
                        let tracks = ctx.tracks.clone();
                        self.close_floating();
                        self.bulk_add = Some((tracks, label));
                        self.add_menu = None;
                        self.add_menu_scroll = 0.0;
                    }
                }
            }
            Action::PlMenuAddSongs => {
                if let Some(ctx) = self.pl_menu.take() {
                    self.open_add_songs(ctx);
                }
            }
            Action::PlMenuEdit => {
                if let Some(ctx) = self.pl_menu.take() {
                    match ctx.local_idx {
                        Some(i) => {
                            self.pl_rename_idx = Some(i);
                            self.pl_name_text = ctx.title.clone();
                            self.pl_rename_focus = true;
                        }
                        None => {
                            self.status = self.tr(T::ServerPlaylistNoEdit).into();
                        }
                    }
                }
            }
            Action::PlMenuCopyLink => {
                if let Some(ctx) = self.pl_menu.take() {
                    match &ctx.browse_id {
                        Some(id) => {
                            let bare = id.strip_prefix("VL").unwrap_or(id.as_str());
                            let url = format!("https://music.youtube.com/playlist?list={bare}");
                            if crate::app::copy_text(&url) {
                                self.status = self.tr(T::PlaylistLinkCopied).into();
                            } else {
                                self.status = self.tr(T::CopyLinkFailed).into();
                            }
                        }
                        None => {
                            self.status = self.tr(T::LocalPlaylistNoLink).into();
                        }
                    }
                }
            }
            Action::PlMenuDelete => {
                if let Some(ctx) = self.pl_menu.take() {
                    match ctx.local_idx {
                        Some(i) => {
                            self.on_action(Action::PlDelete(i), rect(0.0, 0.0, 0.0, 0.0), 0.0);
                        }
                        None => {
                            self.status = self.tr(T::ServerPlaylistNoDelete).into();
                        }
                    }
                }
            }
            Action::PlMenuClose => {
                self.pl_menu = None;
            }
            Action::PlRow(idx) => {
                if let Some(open) = self.pl_open {
                    if let Some(p) = self.playlists.get(open) {
                        let list = p.tracks.clone();
                        if idx < list.len() {
                            self.queue.set(list, idx);
                            self.play_current();
                        }
                    }
                }
            }
            Action::PlRowRemove(idx) => {
                if let Some(open) = self.pl_open {
                    if let Some(p) = self.playlists.get_mut(open) {
                        if p.remove(idx) {
                            self.status = self.tr(T::SongRemovedPlaylist).into();
                            self.save_settings();
                        }
                    }
                }
            }
            Action::PlPlayAll => {
                if let Some(open) = self.pl_open {
                    self.on_action(Action::PlPlay(open), r, x);
                }
            }
            Action::PlBack => {
                self.pl_open = None;
                self.list_scroll = 0.0;
            }
            Action::BuilderOpen => {
                self.builder_open = true;
                self.list_scroll = 0.0;
            }
            Action::BuilderBack => {
                self.builder_open = false;
                self.list_scroll = 0.0;
            }
            Action::BuilderMood(i) => self.builder_mood = i.min(7),
            Action::BuilderSeedBox => {
                self.builder_seed_focus = true;
                self.search_focus = false;
                self.pl_focus = false;
            }
            Action::BuilderGenre(i) => {
                // Klik genre yang sudah aktif = batalkan (skip).
                self.builder_genre = if self.builder_genre == Some(i.min(3)) {
                    None
                } else {
                    Some(i.min(3))
                };
            }
            Action::BuilderSkipSeed => {
                self.builder_seed.clear();
                self.builder_genre = None;
            }
            Action::BuilderEnergy(i) => self.builder_energy = i.min(2),
            Action::BuilderLang(i) => self.builder_lang = i.min(2),
            Action::BuilderEra(i) => self.builder_era = i.min(2),
            Action::BuilderCount(i) => self.builder_count = i.min(2),
            Action::BuilderGenerate => self.generate_builder(false),
            Action::BuilderRegen => self.generate_builder(true),
            Action::BuilderPlay => self.play_builder(),
            Action::BuilderSave => self.save_builder(),
            Action::BuilderRow(idx) => {
                if idx < self.builder_results.len() {
                    let list = self.builder_results.clone();
                    self.queue.set(list, idx);
                    self.play_current();
                }
            }
            Action::TabLocal => {
                self.tab = Tab::Local;
                self.list_scroll = 0.0;
                self.nav.push(oasis::nav::Route::Local);
                if self.local_tracks.is_empty() && self.local_folder.is_none() {
                    self.status = self.tr(T::OpenFolderHint).into();
                }
            }
            Action::SearchBox => self.search_focus = true,
            Action::SearchGo => self.do_search(),
            Action::PickFolder => self.pick_folder(),
            Action::PickFiles => self.pick_files(),
            Action::Row(idx) => {
                let list = match self.tab {
                    Tab::YouTube => self.yt_results.clone(),
                    Tab::Local => self.local_tracks.clone(),
                    _ => Vec::new(),
                };
                if idx < list.len() {
                    self.queue.set(list, idx);
                    self.play_current();
                }
            }
            Action::PlayPause => self.toggle_play(),
            Action::Next => {
                self.icon_anim_slide(true);
                self.next_track(false)
            }
            Action::Prev => {
                self.icon_anim_slide(false);
                self.prev_track()
            }
            Action::Shuffle => {
                // v0.1.54: Shuffle = mode, bukan toggle bebas
                // — nyalain Shuffle = Repeat mati, matiin =
                // mode Off (bukan Repeat nyala diam-diam).
                let next = if self.queue.play_mode() == PlayMode::Shuffle {
                    PlayMode::Off
                } else {
                    PlayMode::Shuffle
                };
                self.queue.set_play_mode(next);
                // v0.1.56 fix batch 11 W2: flip tombol mode.
                self.icon_anim_mode(next);
                self.status = next.label().to_string() + ".";
                self.save_settings();
            }
            Action::Repeat => {
                // v0.1.54: Repeat di Settings = siklus repeat
                // saja (Off -> All -> One -> Off); kalau mode
                // lagi Shuffle, klik ini pindah ke Repeat All
                // (shuffle mati — dua-duanya tidak boleh nyala).
                let next = match self.queue.play_mode() {
                    PlayMode::RepeatAll => PlayMode::RepeatOne,
                    PlayMode::RepeatOne => PlayMode::Off,
                    _ => PlayMode::RepeatAll,
                };
                self.queue.set_play_mode(next);
                // v0.1.56 fix batch 11 W2: flip tombol mode.
                self.icon_anim_mode(next);
                self.status = match self.queue.repeat {
                    Repeat::Off => self.tr(T::RepeatOffStatus).into(),
                    Repeat::All => self.tr(T::RepeatAllStatus).into(),
                    Repeat::One => self.tr(T::RepeatOneStatus).into(),
                };
                self.save_settings();
            }
            Action::PlayMode => {
                // v0.1.54: SATU tombol mode putar (pola Nomad)
                // — Off -> Shuffle -> Repeat All -> Repeat One.
                let next = self.queue.play_mode().cycle();
                self.queue.set_play_mode(next);
                // v0.1.56 fix batch 11 W2: flip tombol mode.
                self.icon_anim_mode(next);
                self.status = next.label().to_string() + ".";
                self.save_settings();
            }
            Action::Seek => {
                let ratio = ((x - r.left) / (r.right - r.left).max(1.0)).clamp(0.0, 1.0);
                let dur = self.duration();
                if dur > 0.0 {
                    let target = ratio as f64 * dur;
                    if self.drag == Some(Action::Seek) {
                        // Lagi drag: preview posisi saja, seek
                        // beneran pas mouse dilepas (seek_commit).
                        self.pos_sec = oasis::playback::clamp_seek(target, dur);
                    } else {
                        self.seek_to(target);
                    }
                }
            }
            Action::Volume => {
                let ratio = ((x - r.left) / (r.right - r.left).max(1.0)).clamp(0.0, 1.0);
                self.volume = ratio;
                self.muted_vol = None;
                self.engine.send(Cmd::Volume(ratio));
            }
            Action::Mute => {
                // fix16: pop volume (iaVol .55s) pas tombol
                // mute diklik — bukan pas slider digeser.
                self.icon_anim_vol();
                if let Some(v) = self.muted_vol.take() {
                    self.volume = v;
                } else {
                    self.muted_vol = Some(self.volume);
                    self.volume = 0.0;
                }
                self.engine.send(Cmd::Volume(self.volume));
                self.save_settings();
            }
            Action::AuthOpen => self.start_login(),
            Action::AuthClose => {
                self.auth_panel = false;
                self.auth_focus = false;
            }
            Action::AuthCookieBox => self.auth_focus = true,
            Action::AuthCookieSave => self.save_cookie_login(),
            Action::AuthBrowser => {
                open_browser("https://music.youtube.com/");
                self.status = self.tr(T::LoginInBrowser).into();
            }
            Action::AuthLogout => {
                oasis::auth::delete_session();
                self.auth = None;
                self.auth_panel = false;
                self.auth_focus = false;
                self.status = self.tr(T::LoggedOut).into();
                self.home_requested = false;
                self.home_sections.clear();
                self.load_home();
            }
            Action::TabHistory => {
                self.tab = Tab::History;
                // v0.1.56 fix batch 11 W2: pop ikon nav aktif.
                self.icon_anim_nav(self.tab);
                self.detail = None;
                self.artist_page = None;
                self.builder_open = false;
                self.nav.push(oasis::nav::Route::History);
                if self.home_sections.is_empty() {
                    self.load_home();
                }
            }
            Action::Mood(m) => {
                self.tab = Tab::YouTube;
                self.search_text = m.to_string();
                self.search_focus = false;
                self.do_search();
            }
            Action::SearchPill => {
                // v0.1.46: pill titlebar dibuang — pintasan ini
                // (kalau masih terpanggil) fokus ke kotak cari
                // konten Home, bukan pindah Jelajah.
                self.tab = Tab::Home;
                self.detail = None;
                self.list_scroll = 0.0;
                self.search_focus = true;
            }
            Action::LikedSongs => {
                self.nav.push(oasis::nav::Route::LocalDetail {
                    title: "Lagu Disukai".into(),
                });
                self.open_local_detail("Lagu Disukai");
            }
            Action::Downloads => {
                // v0.1.46: Downloads akhirnya punya halaman
                // (detail lagu offline), bukan cuma status 0.
                self.nav.push(oasis::nav::Route::LocalDetail {
                    title: "Downloaded".into(),
                });
                self.open_downloads_detail();
            }
            Action::FeaturedPlay => {
                // Play ikut item carousel aktif (daftar tampil).
                let songs = self.first_visible_songs();
                if !songs.is_empty() {
                    let i = self.hero_idx.min(songs.len() - 1);
                    self.queue.set(songs, i);
                    self.play_current();
                }
            }
            Action::FeaturedShuffle => {
                // v0.1.54: acak = MODE Shuffle (bukan cuma
                // flag shuffle) — tombol mode ikut nyala.
                self.queue.set_play_mode(PlayMode::Shuffle);
                let songs = self.first_visible_songs();
                if !songs.is_empty() {
                    let i = self.hero_idx.min(songs.len() - 1);
                    self.queue.set(songs, i);
                    self.play_current();
                }
            }
            Action::HeroDot(i) => self.hero_go(i),
            Action::HeroSwipe => {
                if self.hero_drag_x.is_none() {
                    self.hero_drag_x = Some(x);
                }
            }
            Action::QuickPlayAll => {
                let songs = self.first_visible_songs();
                if songs.len() > 8 {
                    self.queue.set(songs[8..].to_vec(), 0);
                    self.play_current();
                }
            }
            Action::LikeCurrent => {
                if let Some(t) = self.current_track() {
                    self.toggle_like_track(&t);
                }
            }
            Action::AddCurrent => {
                self.more_menu = false;
                if let Some(t) = self.current_track() {
                    self.add_menu = Some(t);
                }
            }
            Action::QueueToggle => {
                // 0.1.56 fix batch: seksi Queue inline di NP
                // normal DIBUANG — tidak ada lagi yang ditutup/
                // dibuka sebagai seksi. QueueToggle sekarang =
                // buka mode Queue expand penuh (SATU-SATUNYA
                // tampilan daftar antrean), atau tutup kalau
                // lagi expanded. Pintu masuk yang sama: pill
                // "Open queue" (QueueOpen), tombol list-music
                // di player bar, item "Antrean" di more menu,
                // tombol tutup header expanded, Esc.
                // v0.1.52: buka TIDAK scroll-lompat ke antrean
                // (lompatan lama bikin antrean MENIMPA card NP,
                // Mr Wan 02:20 WIB, queue2-51.png).
                self.sleep_menu = false;
                self.more_menu = false;
                if self.w < 1080.0 {
                    // Window sempit: panel kanan jadi overlay.
                    if self.np_overlay_open {
                        self.np_overlay_open = false;
                    } else {
                        self.np_overlay_open = true;
                        self.queue_open = true;
                        self.queue_collapsed = false;
                        // Langsung expanded: overlay sempit
                        // dibuka DARI antrean, bukan dari NP.
                        self.queue_expanded = true;
                    }
                } else if self.queue_expanded && self.queue_open {
                    self.queue_open = false;
                    self.queue_expanded = false;
                    self.save_settings();
                } else {
                    self.queue_open = true;
                    self.queue_collapsed = false;
                    self.np_hidden = false;
                    self.queue_expanded = true;
                    self.save_settings();
                }
            }
            Action::QueueExpand => {
                // v0.1.55 Opsi B: toggle mode Queue expand
                // penuh. Masuk = antrean jadi tampilan sendiri
                // (selalu buka + bentangkan dulu, jangan
                // expand kartu yang ciut/tutup); keluar = balik
                // ke NP normal, antrean tetap buka terbentang.
                // Satu makna satu aksi: toggle ciut ▾/▸ tetap
                // urusan ciut, tombol ini urusan expand.
                self.sleep_menu = false;
                self.more_menu = false;
                if self.queue_expanded {
                    self.queue_expanded = false;
                    self.status = self.tr(T::BackToNowPlaying).into();
                } else {
                    self.queue_open = true;
                    self.queue_collapsed = false;
                    self.np_hidden = false;
                    if self.w < 1080.0 {
                        self.np_overlay_open = true;
                    }
                    self.queue_expanded = true;
                    self.status = self.tr(T::QueueFullHint).into();
                }
                self.save_settings();
            }
            Action::QueueOpen => {
                // v0.1.52 (Mr Wan 02:20 WIB): pill "Open
                // queue" di kartu Next — BUKAN toggle, selalu
                // BUKA mode Queue expand penuh. Dua bug 0.1.50/51
                // yang diperbaiki di sini: (1) pill lama pakai
                // QueueToggle, padahal queue_open default
                // true — klik PERTAMA malah MENUTUP seksi
                // ("header hilang tanpa baris", batch51 §(e));
                // (2) buka = scroll lompat ke antrean,
                // mendorong cover+judul+Next keluar clip —
                // antrean MENIMPA/menggantikan card NP
                // (queue2-51.png). Sekarang: tanpa scroll
                // lompat, antrean mengembang di tempat di
                // bawah Next, kartu NP tetap utuh di atas.
                self.sleep_menu = false;
                self.more_menu = false;
                self.queue_open = true;
                self.queue_collapsed = false;
                // v0.1.55 Opsi B + 0.1.56 fix batch: pill "Open
                // queue" = pintu masuk mode expand penuh
                // (SATU-SATUNYA tampilan daftar antrean; seksi
                // inline di NP normal sudah dibuang) — satu
                // jalur buka Queue yang jelas.
                self.queue_expanded = true;
                if self.w < 1080.0 {
                    self.np_overlay_open = true;
                } else {
                    self.np_hidden = false;
                    self.save_settings();
                }
            }
            Action::QueueClear => {
                // Hapus semua kecuali yang sedang diputar
                // (lagu sekarang tetap jalan).
                let n = self.queue.clear_except_current();
                self.status = if n == 0 {
                    self.tr(T::QueueOnlyCurrent).into()
                } else {
                    oasis::locale::tr1(self.ui_lang, T::QueueCleared, &(n))
                };
                self.save_settings();
            }
            Action::QueueCollapse => {
                self.queue_collapsed = !self.queue_collapsed;
            }
            Action::QueueRemove(i) => {
                let was_cur = self.queue.current_index() == Some(i);
                let title = self
                    .queue
                    .tracks
                    .get(i)
                    .map(|t| t.title.clone())
                    .unwrap_or_default();
                if self.queue.remove_at(i) {
                    if was_cur {
                        // Lagu yang sedang diputar dihapus =
                        // loncat ke lagu berikutnya (atau
                        // berhenti kalau antrean habis).
                        if self.queue.current().is_some() {
                            self.play_current();
                        } else {
                            self.engine.send(Cmd::Stop);
                            self.playing = false;
                            self.started = false;
                            self.status = self.tr(T::QueueEmptyStatus).into();
                            self.smtc_state();
                        }
                    } else {
                        self.status =
                            oasis::locale::tr1(self.ui_lang, T::RemovedFromQueue, &(title));
                    }
                    self.save_settings();
                }
            }
            Action::NpToggle => {
                // Hide/show panel kanan (Mr Wan 21:44 WIB).
                // Window sempit: hide = tutup overlay.
                if self.w >= 1080.0 {
                    self.np_hidden = !self.np_hidden;
                    self.save_settings();
                } else {
                    self.np_overlay_open = false;
                }
            }
            Action::StripDrag(kind) => {
                // Drag strip mulai: batalkan animasi strip ini
                // (drag mengambil alih), catat titik + scroll
                // awal. Klik kartu diurus strip_drag_end
                // (lepas tanpa geser = dispatch ulang klik).
                if let Some((k, _, _, _)) = self.strip_anim {
                    if k == kind {
                        self.strip_anim = None;
                    }
                }
                let start = self.strip_scroll(kind);
                self.strip_drag = Some((kind, x, start));
                self.strip_drag_dx = 0.0;
            }
            Action::StripLeft(kind) => {
                // v0.1.56 fix batch 7 (R3-c): SATU kartu per
                // klik (step dari strip_geom) — dulu satu klik
                // melompat view-40 ~= 4 kartu dalam 300ms,
                // mata cuma melihat lompatan, bukan singkap.
                // v0.1.56 fix batch 9 (item 6): TANPA SNAP —
                // target = scroll - step dijepit [0, max],
                // geser tepat 1 step dari posisi apa pun
                // (bukan rest berikutnya/sebelumnya batch 8).
                let (_, _, step) = self.strip_geom(kind);
                let target =
                    (self.strip_scroll(kind) - step).clamp(0.0, self.strip_max(kind));
                self.strip_anim_start(kind, target);
            }
            Action::StripRight(kind) => {
                // v0.1.56 fix batch 9 (item 6): TANPA SNAP —
                // target = scroll + step dijepit [0, max].
                let (_, _, step) = self.strip_geom(kind);
                let target =
                    (self.strip_scroll(kind) + step).clamp(0.0, self.strip_max(kind));
                self.strip_anim_start(kind, target);
            }
            Action::QueueJump(i) => {
                if self.queue.jump_to(i).is_some() {
                    self.play_current();
                }
            }
            Action::SleepMenu => {
                self.sleep_menu = !self.sleep_menu;
                self.queue_open = false;
                self.more_menu = false;
            }
            Action::MoreMenu => {
                self.more_menu = !self.more_menu;
                self.sleep_menu = false;
                self.queue_open = false;
            }
            Action::SleepSet(min) => {
                self.sleep_menu = false;
                if min == 0 {
                    self.sleep_until = None;
                    self.status = self.tr(T::SleepTimerOff).into();
                } else {
                    self.sleep_until = Some(
                        std::time::Instant::now() + std::time::Duration::from_secs(min as u64 * 60),
                    );
                    self.status = oasis::locale::tr1(self.ui_lang, T::SleepTimerSet, &(min));
                }
            }
            Action::FullscreenToggle => {
                self.fullscreen = !self.fullscreen;
                if self.fullscreen {
                    self.maybe_load_translation();
                }
                self.sleep_menu = false;
                self.more_menu = false;
                self.queue_open = false;
                self.np_menu = false;
                self.translate_menu = false;
            }
            Action::NpMenu => {
                self.np_menu = !self.np_menu;
                self.translate_menu = false;
            }
            Action::NpMode(m) => {
                self.np_mode = m.min(4);
                self.np_menu = false;
                if self.np_mode == 3 {
                    self.mv_status = self.tr(T::LookingForMv).into();
                    if let Some(t) = self.current_track() {
                        let tx = self.tx.clone();
                        self.spawn(move || {
                            let _ = tx.send(Msg::MvDone(oasis::innertube::find_music_video(&t)));
                        });
                    } else {
                        self.mv_status = self.tr(T::NoSongForMv).into();
                    }
                }
                self.save_settings();
            }
            Action::DetailViewMenu => {
                self.detail_menu = !self.detail_menu;
                self.translate_menu = false;
            }
            Action::DetailView(v) => {
                self.detail_view = v.min(1);
                self.detail_menu = false;
                self.list_scroll = 0.0;
                self.save_settings();
            }
            Action::TranslateMenu => {
                // Anchor menu = bawah pill bahasa yang diklik
                // (rect hit koordinat window, konten -titlebar).
                self.translate_menu = !self.translate_menu;
                self.translate_menu_xy = (r.left, r.bottom - TITLEBAR_H);
                if self.translate_menu {
                    self.queue_open = false;
                    self.sleep_menu = false;
                    self.more_menu = false;
                    self.output_menu = false;
                    self.np_menu = false;
                    self.detail_menu = false;
                }
            }
            Action::TranslatePick(i) => {
                self.translate_menu = false;
                if i == 0 {
                    self.lyric_translate = false;
                } else if let Some((label, _)) = oasis::translate::LANGS.get((i - 1) as usize) {
                    self.lyric_translate = true;
                    self.lyric_translate_lang = label.to_string();
                }
                self.translation = None;
                self.translation_key.clear();
                self.translation_error_key.clear();
                self.save_settings();
                self.maybe_load_translation();
            }
            Action::TranslateClearCache => {
                oasis::translate::clear_cache();
                self.translation = None;
                self.translation_key.clear();
                self.translation_status.clear();
                self.status = self.tr(T::TranslateCacheCleared).into();
                self.maybe_load_translation();
            }
            Action::MiniToggle => self.toggle_mini(),
            Action::LibFilter(i) => {
                self.lib_filter = i.min(3);
                self.list_scroll = 0.0;
            }
            Action::LibAlbum(i) => {
                if let Some((album, artist, _)) = self.library_albums().get(i).cloned() {
                    let tracks: Vec<Track> = self
                        .library_pool()
                        .into_iter()
                        .filter(|t| t.album == album && t.artist == artist)
                        .collect();
                    self.detail = Some(Detail {
                        title: album,
                        tracks,
                    });
                    self.tab = Tab::Home;
                    self.list_scroll = 0.0;
                }
            }
            Action::LibArtist(i) => {
                if let Some((artist, _)) = self.library_artists().get(i).cloned() {
                    let tracks: Vec<Track> = self
                        .library_pool()
                        .into_iter()
                        .filter(|t| t.artist == artist)
                        .collect();
                    self.detail = Some(Detail {
                        title: artist,
                        tracks,
                    });
                    self.tab = Tab::Home;
                    self.list_scroll = 0.0;
                }
            }
            Action::ShareCurrent => {
                if let Some(t) = self.current_track() {
                    self.status = match &t.source {
                        Source::YouTube { video_id } => {
                            format!("Link lagu: https://music.youtube.com/watch?v={video_id}")
                        }
                        Source::Local { path } => {
                            oasis::locale::tr1(self.ui_lang, T::LocalFilePath, &(path))
                        }
                    };
                }
            }
            Action::Scrollbar => {
                if let Some((_x, _w, top, bottom, total_h)) = self.sb_geom {
                    let track_h = bottom - top;
                    let max_scroll = (total_h - track_h).max(0.0);
                    if max_scroll > 0.0 {
                        let thumb_h = (track_h * track_h / total_h).max(32.0);
                        let thumb_y = top + (track_h - thumb_h) * (self.list_scroll / max_scroll);
                        let y = self.mouse.1 - TITLEBAR_H;
                        if self.drag == Some(Action::Scrollbar) {
                            // Drag thumb mengikuti mouse.
                            let ratio = ((y - self.sb_drag_offset - top) / (track_h - thumb_h))
                                .clamp(0.0, 1.0);
                            self.list_scroll = ratio * max_scroll;
                        } else if y >= thumb_y && y <= thumb_y + thumb_h {
                            self.sb_drag_offset = y - thumb_y;
                        } else {
                            // Klik track: lompat, thumb tengah di klik.
                            let ratio =
                                ((y - thumb_h / 2.0 - top) / (track_h - thumb_h)).clamp(0.0, 1.0);
                            self.list_scroll = ratio * max_scroll;
                            self.sb_drag_offset = thumb_h / 2.0;
                        }
                    }
                }
            }
            Action::TabSettings => {
                // fix16: spin gear (iaSpin .65s) pas dibuka.
                self.icon_anim_settings();
                self.tab = Tab::Settings;
                self.builder_open = false;
                self.list_scroll = 0.0;
                self.nav.push(oasis::nav::Route::Settings);
                // Daftar output nyata dienumerasi pas Settings
                // dibuka (TWS baru nyambung langsung kelihatan),
                // bukan di-cache dari launch.
                self.output_devices = crate::app::engine::list_outputs();
            }
            Action::OutputMenu => {
                self.output_menu = !self.output_menu;
                if self.output_menu {
                    self.output_devices = crate::app::engine::list_outputs();
                    self.queue_open = false;
                    self.sleep_menu = false;
                    self.more_menu = false;
                }
            }
            Action::OutputPick(i) => {
                self.output_menu = false;
                self.audio_output = if i < 0 {
                    None
                } else {
                    self.output_devices.get(i as usize).map(|d| d.id.clone())
                };
                self.engine.send(Cmd::SetOutput(self.audio_output.clone()));
                self.save_settings();
                // Kabar sukses/fallback datang dari engine
                // (output_seq di tick), bukan diklaim di sini.
                self.status = self.tr(T::SwitchingOutput).into();
            }
            Action::SetRadius(i) => {
                self.radius_factor = [0.7, 1.0, 1.3][(i as usize).min(2)];
                crate::app::apply_window_region(
                    self.hwnd,
                    (self.w * self.scale) as i32,
                    (self.h * self.scale) as i32,
                    self.scale,
                    self.radius_factor,
                    self.maximized,
                );
                self.save_settings();
            }
            Action::SetToggle(i) => {
                match i {
                    0 => self.close_to_tray = !self.close_to_tray,
                    1 => self.hero_auto = !self.hero_auto,
                    2 => self.lyrics_auto = !self.lyrics_auto,
                    4 => {
                        self.lyric_translate = !self.lyric_translate;
                        self.translation = None;
                        self.translation_key.clear();
                        self.translation_error_key.clear();
                    }
                    3 => {
                        // Toggle "Sidebar menyempit" di Settings:
                        // dari sembunyi = muncul dulu, baru balik
                        // ciut/lebar (v0.1.39).
                        if self.layout_hidden {
                            self.layout_hidden = false;
                        }
                        self.layout_collapsed = !self.layout_collapsed;
                    }
                    5 => {
                        self.keep_screen = !self.keep_screen;
                        apply_keep_screen(self.keep_screen);
                    }
                    6 => self.romanization = !self.romanization,
                    7 => {
                        self.crossfade = !self.crossfade;
                        self.engine.send(Cmd::SetCrossfade(self.crossfade));
                    }
                    8 => self.hide_explicit = !self.hide_explicit,
                    9 => self.hide_video = !self.hide_video,
                    10 => self.autoplay = !self.autoplay,
                    // Batch 14: toggle "Kurangi animasi" di
                    // Settings — mematikan semua motion ikon
                    // (gerbang icon_anim_enabled), persisten.
                    11 => self.reduce_motion = !self.reduce_motion,
                    _ => {}
                }
                self.save_settings();
                if i == 4 {
                    self.maybe_load_translation();
                }
            }
            Action::SetTheme(i) => {
                self.theme = i.min(3);
                set_theme(self.theme);
                // Logo ikut theme (v0.1.37): bitmap cache dilepas biar
                // varian gelap/terang ke-load ulang pas ganti theme.
                self.logo_bmp = None;
                self.empty_bmp = None;
                self.save_settings();
            }
            // fix21: Bahasa UI — ganti langsung berlaku tanpa
            // restart (semua draw membaca App::tr tiap frame).
            Action::LanguageMenu => {
                self.language_menu = !self.language_menu;
                self.language_menu_xy = (r.left, r.bottom - TITLEBAR_H);
                if self.language_menu {
                    self.queue_open = false;
                    self.sleep_menu = false;
                    self.more_menu = false;
                    self.output_menu = false;
                    self.np_menu = false;
                    self.detail_menu = false;
                    self.translate_menu = false;
                    self.timeline_menu = false;
                    self.theme_menu = false;
                    self.quality_menu = false;
                }
            }
            Action::SetLanguage(i) => {
                self.ui_lang = match i {
                    1 => oasis::locale::Lang::En,
                    _ => oasis::locale::Lang::Id,
                };
                self.language_menu = false;
                self.save_settings();
            }
            Action::TimelineMenu => {
                self.timeline_menu = !self.timeline_menu;
                self.timeline_menu_xy = (r.left, r.bottom - TITLEBAR_H);
                if self.timeline_menu {
                    self.queue_open = false;
                    self.sleep_menu = false;
                    self.more_menu = false;
                    self.output_menu = false;
                    self.np_menu = false;
                    self.detail_menu = false;
                    self.translate_menu = false;
                    self.language_menu = false;
                }
            }
            Action::TimelinePick(i) => {
                self.timeline_style = i.min(3);
                self.timeline_menu = false;
                self.save_settings();
            }
            Action::ThemeMenu => {
                self.theme_menu = !self.theme_menu;
                self.theme_menu_xy = (r.left, r.bottom - TITLEBAR_H);
                if self.theme_menu {
                    self.queue_open = false;
                    self.sleep_menu = false;
                    self.more_menu = false;
                    self.output_menu = false;
                    self.np_menu = false;
                    self.detail_menu = false;
                    self.translate_menu = false;
                    self.timeline_menu = false;
                    self.language_menu = false;
                    self.quality_menu = false;
                }
            }
            Action::QualityMenu => {
                self.quality_menu = !self.quality_menu;
                self.quality_menu_xy = (r.left, r.bottom - TITLEBAR_H);
                if self.quality_menu {
                    self.queue_open = false;
                    self.sleep_menu = false;
                    self.more_menu = false;
                    self.output_menu = false;
                    self.np_menu = false;
                    self.detail_menu = false;
                    self.translate_menu = false;
                    self.timeline_menu = false;
                    self.theme_menu = false;
                    self.language_menu = false;
                }
            }
            Action::Crossfade => {
                // Slider drag (pola Volume): 0-12 dtk, langkah
                // 0,5; simpan cuma pas nilai berubah.
                let ratio = ((x - r.left) / (r.right - r.left).max(1.0)).clamp(0.0, 1.0);
                let secs = (ratio * 12.0 * 2.0).round() / 2.0;
                if (secs - self.crossfade_secs).abs() >= 0.25 {
                    self.crossfade_secs = secs;
                    self.engine.send(Cmd::SetCrossfadeSecs(secs));
                    self.save_settings();
                }
            }
            Action::BrowseCatLeft => {
                // v0.1.50: pill slide ANIMASI (1400ms easeInOut,
                // fix batch 9, item 5; dulu 600ms fix batch 7),
                // bukan lompatan kayak dulu.
                let step = (self.browse_cat_view - 40.0).max(192.0);
                self.strip_anim_start(
                    StripKind::BrowseCat,
                    self.strip_scroll(StripKind::BrowseCat) - step,
                );
            }
            Action::BrowseCatRight => {
                let step = (self.browse_cat_view - 40.0).max(192.0);
                self.strip_anim_start(
                    StripKind::BrowseCat,
                    self.strip_scroll(StripKind::BrowseCat) + step,
                );
            }
            Action::BrowseShowAll => {
                self.browse_show_all = !self.browse_show_all;
                self.list_scroll = 0.0;
            }
            Action::ArtistAlbumsLeft => {
                // v0.1.50: pill slide ANIMASI (1400ms easeInOut,
                // fix batch 9, item 5; dulu 600ms fix batch 7).
                let step = (self.artist_albums_view - 40.0).max(132.0);
                self.strip_anim_start(
                    StripKind::ArtistAlbums,
                    self.strip_scroll(StripKind::ArtistAlbums) - step,
                );
            }
            Action::ArtistAlbumsRight => {
                let step = (self.artist_albums_view - 40.0).max(132.0);
                self.strip_anim_start(
                    StripKind::ArtistAlbums,
                    self.strip_scroll(StripKind::ArtistAlbums) + step,
                );
            }
            Action::FeatCardPlay => {
                if let Some(card) = self.featured_playlist() {
                    self.featured_play = 1;
                    self.nav.push(oasis::nav::Route::Detail {
                        title: card.title.clone(),
                        browse_id: card.browse_id.clone(),
                    });
                    self.open_detail_by_browse(card.title, card.browse_id);
                }
            }
            Action::FeatCardShuffle => {
                if let Some(card) = self.featured_playlist() {
                    self.featured_play = 2;
                    self.nav.push(oasis::nav::Route::Detail {
                        title: card.title.clone(),
                        browse_id: card.browse_id.clone(),
                    });
                    self.open_detail_by_browse(card.title, card.browse_id);
                }
            }
            Action::SidebarSearch => {
                self.tab = Tab::Home;
                self.detail = None;
                self.artist_page = None;
                self.list_scroll = 0.0;
                self.search_focus = true;
            }
            Action::SetQuality(i) => {
                self.quality_stream = i.min(2);
                oasis::innertube::set_quality(self.quality_stream);
                self.save_settings();
                self.status = self.tr(T::QualityAppliesNext).into();
            }
            Action::SetVideoQuality(i) => {
                self.video_quality = i.min(1);
                self.save_settings();
                self.status = self.tr(T::MvQualitySaved).into();
            }
            Action::ClearCache => {
                let n = self.thumbs.len()
                    + self.thumbs_big.len()
                    + self.cover_colors.len()
                    + self.hero_colors.len();
                self.thumbs = oasis::cache::LruCache::new(36);
                self.thumbs_big = oasis::cache::LruCache::new(15);
                self.cover_colors.clear();
                self.hero_colors.clear();
                self.thumb_retry_at.clear();
                self.thumb_dead.clear();
                self.icon_cache.clear();
                self.cache_status = oasis::locale::tr1(self.ui_lang, T::CacheClearedCount, &(n));
                self.status = self.cache_status.clone();
            }
            Action::CheckUpdate => {
                self.check_update(true);
            }
            Action::UpdatePopupClose | Action::UpdateLater => {
                self.update_popup = false;
            }
            Action::UpdateNow => {
                if let Some(manifest) = self.update_manifest.clone() {
                    self.update_popup = false;
                    self.start_update_download(manifest);
                } else {
                    self.update_popup = false;
                    self.status = self.tr(T::NoUpdateDownloadable).into();
                }
            }
            // ---- Batch 0.1.46: history, radio, artis, unduh,
            // tidak tertarik, lirik manual, drag reorder ----
            Action::NavBack => self.go_back(),
            Action::NavFwd => self.go_forward(),
            Action::HideHero => {
                if let Some(t) = self.hero_track() {
                    self.hide_track(&t);
                }
            }
            Action::OpenArtistHero => {
                if let Some(t) = self.hero_track() {
                    let name = t
                        .artist
                        .split(',')
                        .next()
                        .unwrap_or(&t.artist)
                        .trim()
                        .to_string();
                    if !name.is_empty() {
                        self.open_artist_by_name(name);
                    }
                }
            }
            Action::TrackRadio => {
                if let Some(t) = self.add_menu.take() {
                    match t.source {
                        Source::YouTube { video_id } => {
                            self.start_radio(video_id, format!("{} Radio", t.title), false)
                        }
                        Source::Local { .. } => self.status = self.tr(T::RadioNeedsStream).into(),
                    }
                }
            }
            Action::TrackDownload => {
                if let Some(t) = self.add_menu.take() {
                    self.start_download(t);
                }
            }
            Action::TrackArtist => {
                if let Some(t) = self.add_menu.take() {
                    let name = t
                        .artist
                        .split(',')
                        .next()
                        .unwrap_or(&t.artist)
                        .trim()
                        .to_string();
                    if !name.is_empty() {
                        self.open_artist_by_name(name);
                    }
                }
            }
            Action::TrackHide => {
                if let Some(t) = self.add_menu.take() {
                    self.hide_track(&t);
                }
            }
            Action::TrackHideArtist => {
                if let Some(t) = self.add_menu.take() {
                    self.hide_artist(&t);
                }
            }
            // ---- Menu lagu lengkap (v0.1.52, port Resona) ----
            Action::TrackPlayNext => {
                if let Some(t) = self.add_menu.take() {
                    let title = t.title.clone();
                    self.queue.insert_next(t);
                    self.status = oasis::locale::tr1(self.ui_lang, T::PlayNext, &(title));
                    self.save_settings();
                }
            }
            Action::TrackAddQueue => {
                if let Some(t) = self.add_menu.take() {
                    let title = t.title.clone();
                    self.queue.append(vec![t]);
                    self.status = oasis::locale::tr1(self.ui_lang, T::AddedToQueue, &(title));
                    self.save_settings();
                }
            }
            Action::TrackLike => {
                if let Some(t) = self.add_menu.take() {
                    self.toggle_like_track(&t);
                }
            }
            Action::TrackPin => {
                if let Some(t) = self.add_menu.take() {
                    if let Some(i) = self.pinned_home.iter().position(|p| p.key() == t.key()) {
                        self.pinned_home.remove(i);
                        self.status =
                            oasis::locale::tr1(self.ui_lang, T::UnpinnedFromHome, &(t.title));
                    } else {
                        self.pinned_home.push(t.clone());
                        self.status = oasis::locale::tr1(self.ui_lang, T::PinnedToHome, &(t.title));
                    }
                    self.save_settings();
                }
            }
            Action::TrackAlbum => {
                if let Some(t) = self.add_menu.take() {
                    match &t.source {
                        Source::YouTube { .. } => {
                            // Track tidak menyimpan browse_id
                            // album — cari albumnya lewat search
                            // (jujur: ini pencarian, bukan halaman
                            // album server).
                            let q = if t.album.trim().is_empty() {
                                format!("{} {}", t.title, t.artist)
                            } else {
                                format!("{} {}", t.album, t.artist)
                            };
                            self.search_text = q;
                            self.do_search();
                        }
                        Source::Local { .. } => {
                            self.status = self.tr(T::LocalNoAlbumPage).into();
                        }
                    }
                }
            }
            Action::TrackCopyLink => {
                if let Some(t) = self.add_menu.take() {
                    let vid = match &t.source {
                        Source::YouTube { video_id } => Some(video_id.as_str()),
                        Source::Local { .. } => None,
                    };
                    match oasis::track_share_url(vid) {
                        Some(url) => {
                            if crate::app::copy_text(&url) {
                                self.status = self.tr(T::SongLinkCopied).into();
                            } else {
                                self.status = self.tr(T::CopyLinkFailed).into();
                            }
                        }
                        None => {
                            self.status = self.tr(T::LocalSongNoLink).into();
                        }
                    }
                }
            }
            Action::ArtistCard(i) => {
                if let Some(name) = self.home_artists.get(i).cloned() {
                    self.open_artist_by_name(name);
                }
            }
            Action::HomeArtistCard(sec, idx) => {
                if let Some(card) = self
                    .home_sections
                    .get(sec)
                    .and_then(|s| s.artists.get(idx))
                    .cloned()
                {
                    // Batch 10, W4: browse_id UC eksak dari
                    // server — langsung halaman artis, tanpa
                    // cari by-name (bisa salah orang).
                    self.open_artist_by_id(card.browse_id, card.title);
                }
            }
            Action::AllArtists => {
                // v0.1.56 fix batch 4: link "Lihat artis"
                // header Home -> daftar semua artis rekomendasi
                // (isi home_artists yang sudah ada). Baris
                // daftar diklik pakai ArtistCard(i) yang SAMA
                // PERSIS kayak lingkaran di strip Home.
                self.all_artists_open = true;
                self.list_scroll = 0.0;
                self.nav.push(oasis::nav::Route::AllArtists);
            }
            Action::PinnedSong(i) => {
                if i < self.pinned_home.len() {
                    let list = self.pinned_home.clone();
                    self.queue.set(list, i);
                    self.play_current();
                }
            }
            Action::UnhideTrack(i) => {
                if i < self.hidden_tracks.len() {
                    let k = self.hidden_tracks.remove(i);
                    let name = self
                        .hidden_track_names
                        .remove(&k)
                        .unwrap_or_else(|| k.clone());
                    self.save_settings();
                    self.status = oasis::locale::tr1(self.ui_lang, T::ShownInHome, &(name));
                }
            }
            Action::UnhideArtist(i) => {
                if i < self.hidden_artists.len() {
                    let a = self.hidden_artists.remove(i);
                    self.save_settings();
                    self.status = oasis::locale::tr1(self.ui_lang, T::ArtistShownInHome, &(a));
                }
            }
            Action::QueueDrag(i) => {
                let n = self.queue.tracks.len();
                self.queue_drag = Some((i, i));
                // r = hit grip (tepi atas = tepi atas baris).
                self.drag_start(n, r.top);
            }
            Action::PlDrag(i) => {
                let n = self
                    .pl_open
                    .and_then(|o| self.playlists.get(o))
                    .map(|p| p.tracks.len())
                    .unwrap_or(0);
                self.pl_drag = Some((i, i));
                self.drag_start(n, r.top);
            }
            Action::LyricSearchManual => self.open_lyric_candidates(),
            Action::LyricPick(i) => self.apply_lyric_pick(i),
            Action::LyricPickClear => {
                self.lyric_cand_open = false;
                if let Some(t) = self.current_track() {
                    let key = t.key();
                    if self.lyric_mappings.remove(&key).is_some() {
                        self.save_settings();
                        self.status = self.tr(T::ManualLyricsCleared).into();
                        self.refetch_lyrics();
                    }
                }
            }
            Action::LyricCandClose => {
                self.lyric_cand_open = false;
            }
            Action::DownloadsClear => {
                let n = oasis::downloads::clear_downloads(&self.downloads);
                let total = self.downloads.len();
                self.downloads.clear();
                self.save_settings();
                self.status = oasis::locale::tr2(self.ui_lang, T::DownloadsRemoved, &(n), &(total));
                if self.detail.as_ref().map(|d| d.title.as_str()) == Some("Downloaded") {
                    self.open_downloads_detail();
                }
            }
            Action::CatOpen(i) => {
                if let Some(cat) = self.explore_categories.get(i).cloned() {
                    self.tab = Tab::YouTube;
                    self.search_text = cat.title.clone();
                    self.search_focus = false;
                    self.loading = true;
                    self.status =
                        oasis::locale::tr1(self.ui_lang, T::OpeningCategory, &(cat.title));
                    let tx = self.tx.clone();
                    let params = cat.params.clone();
                    self.spawn(move || {
                        let res = oasis::innertube::category_tracks(&params).map(|t| (t, None));
                        let _ = tx.send(Msg::SearchDone(res));
                    });
                }
            }
            Action::ArtistRadio => {
                let first = self
                    .artist_page
                    .as_ref()
                    .and_then(|p| p.top_songs.first().cloned());
                let name = self
                    .artist_page
                    .as_ref()
                    .map(|p| p.name.clone())
                    .unwrap_or_default();
                if let Some(t) = first {
                    if let Source::YouTube { video_id } = t.source {
                        self.start_radio(video_id, format!("{name} Radio"), false);
                    }
                }
            }
            Action::ArtistSong(i) => {
                if let Some(page) = self.artist_page.clone() {
                    if i < page.top_songs.len() {
                        self.queue.set(page.top_songs, i);
                        self.play_current();
                    }
                }
            }
            Action::ArtistPlay => {
                if let Some(page) = self.artist_page.clone() {
                    if !page.top_songs.is_empty() {
                        self.queue.set(page.top_songs, 0);
                        self.play_current();
                    }
                }
            }
            Action::ArtistShuffle => {
                // v0.1.54: acak = MODE Shuffle (lihat
                // FeaturedShuffle di atas).
                self.queue.set_play_mode(PlayMode::Shuffle);
                if let Some(page) = self.artist_page.clone() {
                    if !page.top_songs.is_empty() {
                        self.queue.set(page.top_songs, 0);
                        self.play_current();
                    }
                }
            }
            Action::ArtistAlbum(i) => {
                if let Some(a) = self
                    .artist_page
                    .as_ref()
                    .and_then(|p| p.albums.get(i))
                    .cloned()
                {
                    self.open_detail_by_browse(a.title, a.browse_id);
                }
            }
            Action::LibTabs => {
                self.tab = Tab::Playlist;
                self.list_scroll = 0.0;
            }
            Action::SetLyricsHighlight(i) => {
                self.lyrics_highlight = i.min(2);
                self.save_settings();
            }
            Action::LayoutReset => {
                self.layout_rail = oasis::rail_open_w(self.w);
                self.layout_now = 272.0;
                self.layout_collapsed = false;
                self.layout_hidden = false;
                self.save_settings();
            }
            Action::LayoutToggleRail => {
                // v0.1.39: dari sembunyi = muncul lagi ke keadaan
                // semula (lebar/ciut dipertahankan); selebihnya
                // balik lebar <-> ciut seperti dulu.
                if self.layout_hidden {
                    self.layout_hidden = false;
                } else {
                    self.layout_collapsed = !self.layout_collapsed;
                }
                self.save_settings();
            }
            // Drag pembatas panel (Mr Wan 16:52 WIB): lebar
            // mengikuti posisi mouse, batas min/max + konten
            // tengah tidak boleh kejepit di bawah 340px.
            // Tersimpan pas mouse dilepas (WM_LBUTTONUP).
            Action::DividerRail => {
                let right_w = if self.w >= 1080.0 {
                    self.layout_now + 8.0
                } else {
                    0.0
                };
                let max_rail = (self.w - right_w - 340.0 - 24.0).clamp(144.0, 280.0);
                let want = x - 12.0;
                // v0.1.39: drag jauh kiri = sembunyi total (want <
                // 44, keadaan ciut dipertahankan), lalu ciut, lalu
                // lebar. Ambang + pemetaan di oasis::rail_drag_state.
                let (hidden, collapsed) = oasis::rail_drag_state(want, self.layout_collapsed);
                self.layout_hidden = hidden;
                self.layout_collapsed = collapsed;
                if !hidden && !collapsed {
                    self.layout_rail = want.clamp(144.0, max_rail);
                }
            }
            Action::DividerNow => {
                let rail_w = self.rail_w();
                let max_now = (self.w - rail_w - 340.0 - 24.0).clamp(220.0, 420.0);
                self.layout_now = (self.w - 12.0 - x).clamp(220.0, max_now);
            }
            Action::WinMin => unsafe {
                let _ = ShowWindow(self.hwnd, SW_MINIMIZE);
            },
            Action::WinMax => unsafe {
                if self.maximized {
                    let _ = ShowWindow(self.hwnd, SW_RESTORE);
                } else {
                    let _ = ShowWindow(self.hwnd, SW_MAXIMIZE);
                }
            },
            Action::WinClose => unsafe {
                let _ = PostMessageW(self.hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
            },
            Action::LyricsToggle => {
                self.lyrics_open = !self.lyrics_open;
                if self.lyrics_open {
                    // Coba lagi sesudah error jaringan kemarin.
                    self.maybe_load_translation();
                    // Baris aktif langsung middle vertikal.
                    if let Some(l) = &self.lyrics {
                        if let Some(a) = oasis::lrc::active_line(&l.lines, self.pos_sec) {
                            self.lyrics_scroll_to(a);
                        }
                    }
                } else {
                    self.lyrics_search_focus = false;
                }
            }
            Action::LyricsSearchBox => {
                self.lyrics_search_focus = true;
                self.search_focus = false;
                self.pl_focus = false;
            }
            Action::LyricsSearchPrev => self.lyrics_jump_match(-1),
            Action::LyricsSearchNext => self.lyrics_jump_match(1),
            Action::LyricsSearchClear => {
                self.lyrics_query.clear();
                self.lyrics_match = 0;
                self.lyrics_search_focus = true;
            }
            Action::LyricsLine(idx) => {
                // Klik baris = seek ke waktu baris itu (sinkron saja).
                if let Some(l) = &self.lyrics {
                    if l.synced {
                        if let Some(line) = l.lines.get(idx) {
                            let at = line.at;
                            self.seek_to(at);
                        }
                    }
                }
            }
        }
        // v0.1.55: mode expand cuma bermakna kalau antrean
        // kebuka — aksi apa pun yang menutup antrean (menu
        // lain, fullscreen, QueueJump, ...) mematikan expand
        // juga, jangan sampai state basi nyala sendiri pas
        // antrean dibuka lagi. (Persistensi dikoreksi pas
        // save_settings berikutnya.)
        if !self.queue_open {
            self.queue_expanded = false;
        }
        // Flyout tray (v0.1.44): aksi apa pun yang mengubah
        // state = flyout ikut digambar ulang di tick berikut
        // (tick cuma invalidate kalau playing atau dirty).
        if self.flyout.is_some() {
            self.flyout_dirty = true;
        }
    }

    pub fn drag_to(&mut self, action: Action, x: f32, y: f32) {
        // Drag strip horizontal (v0.1.50): scroll ikut jari
        // per piksel. HARUS di sini, bukan jalur re-dispatch
        // di bawah (itu akan mencatat ulang titik awal tiap
        // mousemove = drag tidak pernah jalan).
        if let Action::StripDrag(_) = action {
            self.strip_drag_to(x);
            return;
        }
        // Drag reorder 6-titik: hitung tujuan dari posisi
        // mouse, jangan re-dispatch aksi (bukan klik).
        if matches!(action, Action::QueueDrag(_) | Action::PlDrag(_)) {
            self.update_drag_target(y);
            return;
        }
        // Rect hit terakhir untuk aksi ini dipakai ulang.
        if let Some(hit) = self.hits.iter().rev().find(|h| h.action == action) {
            let r = hit.r;
            self.on_action(action, r, x);
        }
    }

    pub fn toggle_play(&mut self) {
        if self.loading {
            // Stream lagi diambil: pause/play dicatat, diterapkan
            // pas lagu siap. Dulu ini memanggil play_current lagi
            // (fetch ulang, lagu restart dari nol).
            self.pending_pause = !self.pending_pause;
            self.playing = !self.pending_pause;
            // v0.1.56 fix batch 11 W2: morph play<->pause.
            self.icon_anim_play(self.playing);
            self.smtc_push(if self.playing {
                oasis::playback::PlaybackState::Playing
            } else {
                oasis::playback::PlaybackState::Paused
            });
            return;
        }
        let snap = self.engine.snapshot();
        if !snap.loaded {
            if self.queue.current().is_some() {
                self.play_current();
            } else {
                self.status = self.tr(T::PickSongFirst).into();
            }
            return;
        }
        self.engine.send(Cmd::Toggle);
        self.playing = !snap.playing;
        // v0.1.56 fix batch 11 W2: morph play<->pause.
        self.icon_anim_play(self.playing);
        // Dorong status eksplisit sekarang juga, jangan tunggu snapshot
        // engine (race itu yang bikin status SMTC bohong).
        self.smtc_push(if self.playing {
            oasis::playback::PlaybackState::Playing
        } else {
            oasis::playback::PlaybackState::Paused
        });
    }

    pub fn next_track(&mut self, auto: bool) {
        // Lagu terakhir sebelum maju — benih radio autoplay.
        let last = self.current_track();
        // Hide explicit/video: lewati lagu terfilter di antrean.
        let mut advanced = self.queue.advance(auto).is_some();
        while advanced {
            match self.current_track() {
                Some(t) if self.filtered_out(&t) => {
                    advanced = self.queue.advance(true).is_some();
                }
                _ => break,
            }
        }
        if advanced {
            self.play_current();
        } else if auto && self.autoplay {
            // Autoplay radio (v0.1.46, port APK v29): antrean
            // habis = radio dari lagu terakhir, ditambah ke
            // antrean. Lagu lokal tanpa videoId tidak bisa
            // radio — berhenti jujur.
            match last.and_then(|t| match t.source {
                Source::YouTube { video_id } => Some((video_id, t.title)),
                _ => None,
            }) {
                Some((vid, title)) => self.start_radio(vid, title, true),
                None => {
                    self.playing = false;
                    self.started = false;
                    self.status = self.tr(T::QueueEmptyStatus).into();
                    self.smtc_state();
                }
            }
        } else {
            self.playing = false;
            self.started = false;
            self.status = self.tr(T::QueueEmptyStatus).into();
            self.smtc_state();
        }
    }

    pub fn prev_track(&mut self) {
        if self.pos_sec > 3.0 {
            self.seek_to(0.0);
            return;
        }
        if self.queue.back().is_some() {
            self.play_current();
        }
    }

    pub fn play_current(&mut self) {
        self.play_current_at(0.0);
    }

    /// Putar lagu sekarang, lanjut dari `resume_pos` kalau
    /// > 0,5 dtk (v0.1.55 R3, pola APK v22 lastPosMs):
    /// posisi disimpan ke `pending_seek`, diterapkan pas
    /// StreamReady — bukan seek ke lagu lama, bukan putar
    /// dari 0 lalu seek. Dipakai auto-recover sesudah stream
    /// putus; play biasa = 0.0 (perilaku lama persis).
    pub fn play_current_at(&mut self, resume_pos: f64) {
        let Some(track) = self.current_track() else {
            return;
        };
        // Hitung percobaan pulih per lagu: lagu baru reset,
        // tiap recover +1 (tick membatasi maks 3x).
        let key = track.key();
        if resume_pos > 0.5 {
            if self.recover_key != key {
                self.recover_key = key;
                self.recover_attempts = 0;
            }
            self.recover_attempts = self.recover_attempts.saturating_add(1);
        } else {
            self.recover_key = key;
            self.recover_attempts = 0;
        }
        let track = track;
        // Generasi baru: hasil stream generasi lama (termasuk lagu
        // yang sama, replay klik beruntun) dibuang. Lagu lama
        // distop sekarang juga, bukan nunggu stream baru siap
        // (dulu lagu lama tetap bunyi + posisi UI ditimpa tick,
        // seek pas loading nyasar ke lagu lama).
        self.play_gen += 1;
        let gen = self.play_gen;
        // Lanjut dari posisi putus: pending_seek diterapkan
        // pas StreamReady (lihat Msg::StreamReady) — selama
        // loading, posisi UI sudah menunjukkan posisi lanjut,
        // bukan 0:00.
        self.pending_seek = if resume_pos > 0.5 {
            Some(resume_pos)
        } else {
            None
        };
        self.pending_pause = false;
        self.last_ended_seq = self.engine.snapshot().ended_seq;
        self.engine.send(Cmd::Stop);
        self.pos_sec = resume_pos;
        self.playing = true;
        self.started = true;
        self.lyrics = None;
        self.lyric_attempts = Vec::new();
        self.lyrics_key = track.key();
        self.lyrics_query.clear();
        self.lyrics_match = 0;
        self.translation = None;
        self.translation_key.clear();
        self.translation_loading = false;
        self.translation_status.clear();
        // Baris pertama nanti middle vertikal: scroll negatif
        // setengah area (ruang kosong atas secukupnya).
        self.lyrics_scroll_to(0);
        self.peaks.clear();
        self.peaks_key = track.key();
        self.last_peaks_seq = 0;
        self.peaks_seed = None;
        // Peaks streaming dari cache per lagu (APK v15): kalau lagu
        // ini pernah diputar, waveform lama tampil langsung sambil
        // tap mengisi lanjut; benih mentah diteruskan ke engine pas
        // StreamReady supaya akumulasi nyambung, bukan ngulang nol.
        if matches!(&track.source, Source::YouTube { .. }) {
            if let Some((sums, counts)) = oasis::peaks::cached_peaks(&track.key()) {
                let (peaks, _) = oasis::peaks::SharedPeaks::from_raw(sums, counts).normalized();
                self.peaks = peaks.to_vec();
                self.peaks_seed = Some((sums, counts));
            }
        }
        if let Source::Local { path } = &track.source {
            let tx = self.tx.clone();
            let (key, p) = (track.key(), path.clone());
            self.spawn(move || {
                let peaks = compute_peaks(&p);
                let _ = tx.send(Msg::Peaks { key, peaks });
            });
        }
        self.cover_key = track.key();
        self.cover_bmp = None;
        self.cover_bytes = None;
        self.status = oasis::locale::tr2(
            self.ui_lang,
            T::NowPlayingStatus,
            &(track.title),
            &(track.artist),
        );
        if let Some(smtc) = &self.smtc {
            smtc.update_track(&track.title, &track.artist, &track.album, None);
            smtc.update_state(
                oasis::playback::PlaybackState::Playing,
                0.0,
                track.duration_sec,
            );
        }
        // Lirik + cover di background. Lirik: mapping manual
        // (cari lirik manual v0.1.46) dipakai dulu, gagal =
        // jatuh ke fetch otomatis (lokal -> LRCLIB -> Kugou -> lrc.red -> PaxSenix -> BetterLyrics).
        {
            let tx = self.tx.clone();
            let (key, title, artist, album, dur) = (
                track.key(),
                track.title.clone(),
                track.artist.clone(),
                track.album.clone(),
                track.duration_sec,
            );
            let mapping = self.lyric_mappings.get(&key).copied();
            let local_path = match &track.source {
                Source::Local { path } => Some(path.clone()),
                _ => None,
            };
            self.spawn(move || {
                let (lyrics, attempts) = oasis::lyrics::fetch_lyrics_traced(
                    &title,
                    &artist,
                    &album,
                    dur,
                    mapping,
                    local_path.as_deref().map(std::path::Path::new),
                );
                let _ = tx.send(Msg::Lyrics {
                    key,
                    lyrics,
                    attempts,
                });
            });
        }
        {
            let tx = self.tx.clone();
            let key = track.key();
            let cover_url = track.cover_url.clone();
            let local_path = match &track.source {
                Source::Local { path } => Some(path.clone()),
                _ => None,
            };
            self.spawn(move || {
                let bytes = if let Some(p) = local_path {
                    oasis::local::embedded_cover(std::path::Path::new(&p))
                } else if let Some(url) = cover_url {
                    fetch_bytes(&url, 768 * 1024)
                } else {
                    None
                };
                let _ = tx.send(Msg::Cover { key, bytes });
            });
        }
        match &track.source {
            Source::Local { path } => {
                self.engine.send(Cmd::PlayLocal(path.clone()));
            }
            Source::YouTube { video_id } => {
                self.loading = true;
                self.status = oasis::locale::tr1(self.ui_lang, T::FetchingStream, &(track.title));
                let tx = self.tx.clone();
                let key = track.key();
                let vid = video_id.clone();
                let visitor = self.visitor.clone();
                self.spawn(move || {
                    // Pemanasan visitor sekali sebelum player
                    // (fix19 #5, pola APK v23): kalau cache
                    // kosong, ambil sekali di sini (thread latar)
                    // — bukan pas refresh di jalur audio. Kalau
                    // App sudah punya visitor, warmup ini no-op.
                    if visitor.is_none() {
                        let _ = oasis::innertube::warmup_visitor();
                    }
                    let result = oasis::innertube::stream_url(&vid, visitor.as_deref());
                    let _ = tx.send(Msg::StreamReady { key, gen, result });
                });
            }
        }
        self.save_settings();
    }

    /// Status SMTC dari snapshot engine (sumber kebenaran).
    pub fn smtc_state(&self) {
        let snap = self.engine.snapshot();
        let state = oasis::playback::PlaybackState::from_engine(
            self.started,
            snap.loaded,
            snap.playing,
            snap.error.is_some(),
        );
        self.smtc_push(state);
    }

    pub fn smtc_push(&self, state: oasis::playback::PlaybackState) {
        if let Some(smtc) = &self.smtc {
            smtc.update_state(state, self.pos_sec, self.duration());
        }
    }

    pub fn hero_len(&self) -> usize {
        self.first_visible_songs().len().min(5)
    }
    pub fn hero_go(&mut self, i: usize) {
        let n = self.hero_len();
        if n == 0 {
            return;
        }
        let i = i % n;
        if i != self.hero_idx {
            self.hero_prev = Some(self.hero_idx);
            self.hero_idx = i;
            self.hero_anim = std::time::Instant::now();
        }
        self.hero_next_at = std::time::Instant::now() + std::time::Duration::from_secs(5);
    }
    /// Scroll strip saat ini (v0.1.50): Browse/artis dari
    /// field, Home dari map per seksi.
    /// Batch 14 (port Space + video Quick picks Mr Wan):
    /// strip yang scroll-nya BELUM pernah diatur diam di
    /// posisi setengah langkah (oasis::strip_rest_scroll)
    /// — kartu parsial di kedua tepi, bukan kartu penuh di
    /// tepi kiri. Sesudah disentuh sekali (chevron/wheel/
    /// drag/animasi), nilai simpanan yang dipakai.
    pub fn strip_scroll(&self, kind: StripKind) -> f32 {
        if !self.strip_scroll_set.contains(&kind) {
            let (_, _, step) = self.strip_geom(kind);
            if step > 0.0 {
                return oasis::strip_rest_scroll(step, self.strip_max(kind));
            }
        }
        match kind {
            StripKind::BrowseCat => self.browse_cat_scroll,
            StripKind::ArtistAlbums => self.artist_albums_scroll,
            StripKind::HomeSec(i) => self.home_strip_scroll.get(&i).copied().unwrap_or(0.0),
            StripKind::HomeSongs(i) => self.home_songs_scroll.get(&i).copied().unwrap_or(0.0),
            StripKind::HomeArtists => self.home_artists_scroll,
            StripKind::HomeSecArtists(i) => self
                .home_sec_artists_scroll
                .get(&i)
                .copied()
                .unwrap_or(0.0),
        }
    }
    /// Geometri strip (total, terlihat, step kartu) buat pill
    /// slide. Home dari map yang dicatat pas draw.
    pub fn strip_geom(&self, kind: StripKind) -> (f32, f32, f32) {
        match kind {
            StripKind::BrowseCat => (self.browse_cat_total, self.browse_cat_view, 192.0),
            StripKind::ArtistAlbums => (self.artist_albums_total, self.artist_albums_view, 132.0),
            StripKind::HomeSec(i) => self
                .home_strip_geom
                .get(&i)
                .copied()
                .unwrap_or((0.0, 0.0, 0.0)),
            StripKind::HomeSongs(i) => self
                .home_songs_geom
                .get(&i)
                .copied()
                .unwrap_or((0.0, 0.0, 0.0)),
            StripKind::HomeArtists => (self.home_artists_total, self.home_artists_view, 96.0),
            StripKind::HomeSecArtists(i) => self
                .home_sec_artists_geom
                .get(&i)
                .copied()
                .unwrap_or((0.0, 0.0, 0.0)),
        }
    }
    pub fn strip_max(&self, kind: StripKind) -> f32 {
        let (total, view, _) = self.strip_geom(kind);
        (total - view).max(0.0)
    }
    pub fn strip_set_scroll(&mut self, kind: StripKind, v: f32) {
        let v = v.clamp(0.0, self.strip_max(kind));
        // Batch 14: sekali diatur, posisi diam setengah
        // langkah tidak lagi berlaku buat strip ini.
        self.strip_scroll_set.insert(kind);
        match kind {
            StripKind::BrowseCat => self.browse_cat_scroll = v,
            StripKind::ArtistAlbums => self.artist_albums_scroll = v,
            StripKind::HomeSec(i) => {
                self.home_strip_scroll.insert(i, v);
            }
            StripKind::HomeSongs(i) => {
                self.home_songs_scroll.insert(i, v);
            }
            StripKind::HomeArtists => {
                self.home_artists_scroll = v;
            }
            StripKind::HomeSecArtists(i) => {
                self.home_sec_artists_scroll.insert(i, v);
            }
        }
    }

    /// Strip di bawah titik (x, y) koordinat window (v0.1.52,
    /// trackpad): dicari dari yang terakhir digambar (paling
    /// atas) — rect dicatat ulang tiap draw di strip_rects.
    pub fn strip_at(&self, x: f32, y: f32) -> Option<StripKind> {
        self.strip_rects
            .iter()
            .rev()
            .find(|(_, r)| x >= r.left && x <= r.right && y >= r.top && y <= r.bottom)
            .map(|(k, _)| *k)
    }

    /// Scroll horizontal strip (trackpad WM_MOUSEHWHEEL /
    /// wheel, v0.1.52): strip di bawah kursor digeser.
    /// v0.1.56 fix batch 7 (R3-d): dulu `strip_set_scroll`
    /// langsung = lompat instan 60px/notch tanpa animasi;
    /// sekarang tiap notch dianimasikan STRIP_WHEEL_ANIM_MS
    /// (700ms, easeInOutCubic — v0.1.56 fix batch 9, item 5:
    /// dulu 300ms) lewat strip_anim_start_dur.
    /// Notch baru yang datang sebelum animasi lama selesai
    /// me-RE-TARGET dari target animasi lama (bukan dari
    /// scroll sekarang) — jarak notch-notche menumpuk mulus,
    /// bukan terpotong tiap notch. Di luar strip = diam.
    /// Delta + = geser kanan (sama kayak dulu).
    pub fn strip_wheel_h(&mut self, delta: f32, x: f32, y: f32) {
        if let Some(kind) = self.strip_at(x, y) {
            let base = match self.strip_anim {
                Some((k, _, to, _)) if k == kind => to,
                _ => self.strip_scroll(kind),
            };
            self.strip_anim_start_dur(
                kind,
                base + delta / 2.0,
                oasis::STRIP_WHEEL_ANIM_MS,
            );
        }
    }

    /// Artis rekomendasi Home (v0.1.52, Mr Wan 02:29 WIB):
    /// skor dari lagu yang sering didengar — disukai (bobot
    /// 3) + antrean (bobot 2) + rekomendasi Home (bobot 1).
    /// `sections` = seksi Home SESUDAH filter "tidak
    /// tertarik" (yang tampil); artis disembunyikan
    /// dilewati; nama kosong dilewati; maksimal 8.
    /// Dipanggil pas draw_home (data sudah ada), disimpan
    /// di home_artists buat hit kartu.
    pub fn home_artists_ranked(&self, sections: &[HomeSection]) -> Vec<String> {
        use std::collections::HashMap;
        let mut scores: HashMap<String, u32> = HashMap::new();
        let mut order: Vec<String> = Vec::new();
        if let Some(p) = self.playlists.iter().find(|p| p.name == "Lagu Disukai") {
            for t in &p.tracks {
                Self::bump_artist(&mut scores, &mut order, &self.hidden_artists, &t.artist, 3);
            }
        }
        for t in &self.queue.tracks {
            Self::bump_artist(&mut scores, &mut order, &self.hidden_artists, &t.artist, 2);
        }
        for s in sections {
            for t in &s.songs {
                Self::bump_artist(&mut scores, &mut order, &self.hidden_artists, &t.artist, 1);
            }
        }
        let items: Vec<(String, u32)> = order.iter().map(|n| (n.clone(), scores[n])).collect();
        oasis::top_artists_by_score(items, 8)
    }

    /// Satu hitungan skor artis: nama pertama sebelum koma,
    /// kosong/disembunyikan dilewati, urutan pertama kali
    /// muncul dicatat (dipakai sort stabil di lib).
    fn bump_artist(
        scores: &mut std::collections::HashMap<String, u32>,
        order: &mut Vec<String>,
        hidden: &[String],
        artist: &str,
        w: u32,
    ) {
        let n = artist.split(',').next().unwrap_or(artist).trim();
        if n.is_empty() || hidden.iter().any(|h| h == n) {
            return;
        }
        if !scores.contains_key(n) {
            order.push(n.to_string());
        }
        *scores.entry(n.to_string()).or_insert(0) += w;
    }

    /// Toggle "Lagu Disukai" buat satu lagu (dipakai
    /// LikeCurrent = lagu sekarang, dan TrackLike = lagu di
    /// menu). Satu tempat, satu aturan.
    fn toggle_like_track(&mut self, t: &Track) {
        if self.is_liked(t) {
            if let Some(p) = self.playlists.iter_mut().find(|p| p.name == "Lagu Disukai") {
                p.tracks.retain(|x| x.key() != t.key());
            }
            self.status = oasis::locale::tr1(self.ui_lang, T::RemovedFromLiked, &(t.title));
        } else {
            if !self.playlists.iter().any(|p| p.name == "Lagu Disukai") {
                self.playlists
                    .insert(0, Playlist::new("Lagu Disukai".into()));
            }
            if let Some(p) = self.playlists.iter_mut().find(|p| p.name == "Lagu Disukai") {
                p.tracks.push(t.clone());
            }
            self.status = oasis::locale::tr1(self.ui_lang, T::AddedToLiked, &(t.title));
        }
        self.save_settings();
        // v0.1.56 fix batch 11 W2: heart pop — cuma kalau
        // lagu yang di-toggle = lagu yang sedang diputar
        // (hati nowbar + header NP-nya yang kelihatan).
        // TrackLike dari menu lagu lain tidak memicu pop di
        // hati lagu sekarang (key beda, kick menolak).
        if self.current_track().map(|c| c.key()) == Some(t.key()) {
            let liked_now = self.is_liked(t);
            self.icon_anim_heart(&t.key(), liked_now);
        }
    }

    /// Klik kanan di atas lagu (v0.1.52): cari hit teratas
    /// yang bisa dipetakan ke lagu — ⋮ AddMenu langsung
    /// dipakai ulang; baris (Row/DetailRow/HomeSong/PlRow/
    /// QueueJump/ArtistSong) dipetakan ke lagunya. Bukan
    /// lagu = false (pemanggil lanjut tutup floating).
    pub fn open_track_menu_at(&mut self, x: f32, y: f32) -> bool {
        let hit = self
            .hits
            .iter()
            .rev()
            .find(|h| x >= h.r.left && x <= h.r.right && y >= h.r.top && y <= h.r.bottom)
            .map(|h| h.action);
        let Some(action) = hit else { return false };
        let ok = match action {
            Action::AddMenu(k, a, b) => {
                self.on_action(Action::AddMenu(k, a, b), rect(0.0, 0.0, 0.0, 0.0), x);
                true
            }
            Action::Row(idx) => {
                let list = match self.tab {
                    Tab::YouTube => self.yt_results.clone(),
                    Tab::Local => self.local_tracks.clone(),
                    _ => Vec::new(),
                };
                self.add_menu = list.get(idx).cloned();
                self.add_menu.is_some()
            }
            Action::DetailRow(idx) => {
                self.add_menu = self
                    .detail
                    .as_ref()
                    .and_then(|d| d.tracks.get(idx).cloned());
                self.add_menu.is_some()
            }
            Action::HomeSong(sec, idx) => {
                self.add_menu = self.visible_home_songs(sec).get(idx).cloned();
                self.add_menu.is_some()
            }
            Action::PinnedSong(i) => {
                self.add_menu = self.pinned_home.get(i).cloned();
                self.add_menu.is_some()
            }
            Action::PlRow(idx) => {
                self.add_menu = self
                    .pl_open
                    .and_then(|o| self.playlists.get(o))
                    .and_then(|p| p.tracks.get(idx).cloned());
                self.add_menu.is_some()
            }
            Action::QueueJump(i) => {
                self.add_menu = self.queue.tracks.get(i).cloned();
                self.add_menu.is_some()
            }
            Action::ArtistSong(i) => {
                self.add_menu = self
                    .artist_page
                    .as_ref()
                    .and_then(|p| p.top_songs.get(i).cloned());
                self.add_menu.is_some()
            }
            _ => false,
        };
        if ok {
            self.add_menu_scroll = 0.0;
        }
        ok
    }

    /// Klik kanan di atas baris playlist sidebar (v0.1.52):
    /// buka menu playlist lokal itu.
    pub fn open_playlist_menu_at(&mut self, x: f32, y: f32) -> bool {
        let hit = self
            .hits
            .iter()
            .rev()
            .find(|h| x >= h.r.left && x <= h.r.right && y >= h.r.top && y <= h.r.bottom)
            .map(|h| h.action);
        if let Some(Action::PlOpen(i)) = hit {
            if let Some(p) = self.playlists.get(i) {
                self.pl_menu = Some(PlMenuCtx {
                    title: p.name.clone(),
                    browse_id: None,
                    local_idx: Some(i),
                    tracks: p.tracks.clone(),
                });
                return true;
            }
        }
        false
    }

    /// Menu ⋮ playlist dari header detail (v0.1.52): konteks
    /// dari detail yang dibuka — server (browse_id dari
    /// history) atau lokal (nama cocok playlists / pl_open).
    fn open_playlist_menu_from_detail(&mut self) {
        let Some((title, tracks)) = self
            .detail
            .as_ref()
            .map(|d| (d.title.clone(), d.tracks.clone()))
        else {
            self.status = self.tr(T::OpenPlaylistFirst).into();
            return;
        };
        let (browse_id, local_idx) = if let Some(i) = self.pl_open {
            (None, Some(i))
        } else if let Some(i) = self.playlists.iter().position(|p| p.name == title) {
            (None, Some(i))
        } else {
            let bid = match self.nav.current() {
                oasis::nav::Route::Detail {
                    title: t,
                    browse_id,
                } if *t == title => Some(browse_id.clone()),
                _ => None,
            };
            (bid, None)
        };
        self.pl_menu = Some(PlMenuCtx {
            title,
            browse_id,
            local_idx,
            tracks,
        });
    }

    /// "Download" menu playlist (v0.1.52): semua lagu YouTube
    /// yang belum diunduh masuk antrean unduh, satu jalan
    /// dalam satu waktu; sisanya lanjut otomatis pas
    /// DownloadDone. Lokal/sudah diunduh dilewati jujur.
    fn enqueue_playlist_download(&mut self, ctx: PlMenuCtx) {
        let mut n = 0;
        for t in ctx.tracks {
            let is_yt = matches!(t.source, Source::YouTube { .. });
            let already = match &t.source {
                Source::YouTube { video_id } => {
                    self.downloads.iter().any(|d| d.video_id == *video_id)
                }
                Source::Local { .. } => true,
            };
            if is_yt && !already && !self.download_queue.iter().any(|q| q.key() == t.key()) {
                self.download_queue.push(t);
                n += 1;
            }
        }
        if n == 0 {
            self.status = self.tr(T::PlaylistAllDownloaded).into();
            return;
        }
        self.status =
            oasis::locale::tr2(self.ui_lang, T::DownloadingFromPlaylist, &(n), &(ctx.title));
        self.start_next_download();
    }

    /// Mulai unduhan pertama dari antrean playlist (kalau
    /// tidak ada yang jalan). Dipanggil sesudah enqueue +
    /// tiap DownloadDone.
    fn start_next_download(&mut self) {
        if self.download_busy {
            return;
        }
        if let Some(t) = self.download_queue.first().cloned() {
            self.download_queue.remove(0);
            self.start_download(t);
        }
    }

    /// "Add songs" menu playlist (v0.1.52): tidak ada pemilih
    /// lagu massal di app — jalurnya lewat search: buka
    /// Jelajah, cari lagu, ⋮ lagu -> Tambah ke playlist
    /// (target playlist ini, namanya ada di daftar picker).
    /// Jujur lewat status, jangan pura-pura ada halaman
    /// tambah-lagu.
    fn open_add_songs(&mut self, ctx: PlMenuCtx) {
        self.tab = Tab::YouTube;
        self.detail = None;
        self.artist_page = None;
        self.list_scroll = 0.0;
        self.search_focus = true;
        self.status = oasis::locale::tr1(self.ui_lang, T::AddToPlaylistHint, &(ctx.title));
    }

    /// Kirim impor playlist dari link (v0.1.52): YouTube =
    /// fetch daftar lagunya (auth-aware, sama jalur detail);
    /// Spotify = ditolak jujur (butuh API/login Spotify).
    pub fn submit_import(&mut self) {
        if self.import_busy {
            return;
        }
        let link = self.import_link_text.trim().to_string();
        let name = self.import_name_text.trim().to_string();
        let Some((kind, id)) = oasis::parse_playlist_link(&link) else {
            self.status = self.tr(T::LinkNotPlaylist).into();
            return;
        };
        if kind == "spotify" {
            self.status = self.tr(T::ImportSpotifyNo).into();
            return;
        }
        let browse_id = if id.starts_with("VL") {
            id
        } else {
            format!("VL{id}")
        };
        self.import_busy = true;
        self.status = self.tr(T::ImportingPlaylist).into();
        let tx = self.tx.clone();
        let session = self.auth.clone();
        self.spawn(move || {
            let result = match &session {
                Some(s) => oasis::innertube::playlist_tracks_auth(&browse_id, &s.cookie)
                    .or_else(|_| oasis::innertube::playlist_tracks(&browse_id)),
                None => oasis::innertube::playlist_tracks(&browse_id),
            };
            let _ = tx.send(Msg::ImportDone { name, result });
        });
    }
    /// Mulai animasi slide strip ke target (1400ms easeInOut,
    /// v0.1.56 fix batch 9, item 5: dulu 600ms — Resona
    /// ~1,4 dtk/kartu). Target sama (di bawah 0,5px) =
    /// langsung set, tanpa anim.
    pub fn strip_anim_start(&mut self, kind: StripKind, target: f32) {
        self.strip_anim_start_dur(kind, target, oasis::STRIP_ANIM_MS);
    }
    /// Sama kayak strip_anim_start, dengan durasi sendiri —
    /// wheel pakai STRIP_WHEEL_ANIM_MS (700ms per notch,
    /// v0.1.56 fix batch 9, item 5: dulu 300ms). Tick membaca
    /// durasi dari field strip_anim_dur_ms.
    pub fn strip_anim_start_dur(&mut self, kind: StripKind, target: f32, dur_ms: u128) {
        let from = self.strip_scroll(kind);
        let target = target.clamp(0.0, self.strip_max(kind));
        if (target - from).abs() < 0.5 {
            self.strip_set_scroll(kind, target);
            return;
        }
        self.strip_anim_dur_ms = dur_ms;
        self.strip_anim = Some((kind, from, target, std::time::Instant::now()));
        // v0.1.56 fix batch 8 (R1): KICK timer ke 16ms +
        // invalidate LANGSUNG — tanpa ini animasi yang dimulai
        // dari idle menunggu 0-250ms sampai WM_TIMER berikutnya
        // (timer idle 250ms), dan frame pertama sudah melompat
        // ~2% (chevron 1400ms) sampai ~18% (wheel 700ms) jarak
        // (dulu 29%/98% di 600/300ms).
        // tick() sendiri baru me-re-arm ke 16ms sesudah frame
        // pertama, jadi kick harus di sini, di tempat animasi
        // dimulai. Pola yang sama kayak hero (tick 16ms selama
        // animasi, balik 250ms sesudahnya — lihat tick()).
        unsafe {
            let _ = SetTimer(self.hwnd, TIMER_TICK, 16, None);
            let _ = InvalidateRect(self.hwnd, None, false);
        }
    }
    /// Drag strip jalan: scroll = awal - geser jari (geser
    /// kanan = konten ikut kanan = scroll berkurang).
    pub fn strip_drag_to(&mut self, x: f32) {
        if let Some((kind, start_x, start_scroll)) = self.strip_drag {
            let dx = x - start_x;
            self.strip_drag_dx = dx;
            self.strip_set_scroll(kind, start_scroll - dx);
        }
    }

    /// Animasi ikon Lucide (v0.1.56 fix batch 11 W2).
    /// GATE TUNGGAL: animasi ikon cuma jalan kalau
    /// `!self.reduced_motion` (Windows
    /// SPI_GETCLIENTAREAANIMATION). Tidak ada setting
    /// "Kurangi animasi" di settings.rs — kalau nanti Mr Wan
    /// minta toggle, sambungnya DI SINI (satu fungsi), bukan
    /// di tiap pemicu. Reduced motion = base langsung di-set
    /// ke tujuan (state akhir tetap benar, tanpa gerak).
    /// Batch 14: toggle-nya SUDAH ada — Settings
    /// "Kurangi animasi" (SetToggle 11, persisten
    /// reduce_motion) + gerbang Windows di atas, keduanya
    /// mematikan motion ikon.
    /// Pemicu no-op kalau: animasi slot itu sudah jalan
    /// (pemicu pertama menang — tick edge-detect akan
    /// me-reconcile sesudah animasi selesai), atau tujuan
    /// sudah sama dengan base (tidak ada perubahan state).
    /// Kick SELALU diikuti SetTimer 16ms + invalidate
    /// langsung (pola strip_anim_start_dur batch 8 R1) —
    /// tanpa ini frame pertama animasi menunggu 0-250ms
    /// sampai WM_TIMER idle berikutnya.
    pub fn icon_anim_enabled(&self) -> bool {
        !self.reduced_motion && !self.reduce_motion
    }
    fn icon_anim_kick(&mut self) {
        unsafe {
            let _ = SetTimer(self.hwnd, TIMER_TICK, 16, None);
            let _ = InvalidateRect(self.hwnd, None, false);
        }
    }
    /// Play <-> pause morph (ikon SOLID play/pause).
    pub fn icon_anim_play(&mut self, to: bool) {
        if !self.icon_anim_enabled() {
            self.icon_play_base = to;
            return;
        }
        if self.icon_play_anim.is_some() || self.icon_play_base == to {
            return;
        }
        self.icon_play_anim = Some((to, std::time::Instant::now()));
        self.icon_anim_kick();
    }
    /// Heart pop — cuma kalau lagu YANG SAMA berubah
    /// liked-nya. Ganti lagu = base pindah diam-diam (hati
    /// lagu baru tampil di statenya sendiri, tanpa pop).
    pub fn icon_anim_heart(&mut self, key: &str, to_liked: bool) {
        match &self.icon_heart_base {
            Some((k, _)) if k != key => {
                self.icon_heart_base = Some((key.to_string(), to_liked));
                return;
            }
            _ => {}
        }
        if !self.icon_anim_enabled() {
            self.icon_heart_base = Some((key.to_string(), to_liked));
            return;
        }
        if self.icon_heart_anim.is_some() {
            return;
        }
        if let Some((_, liked)) = &self.icon_heart_base {
            if *liked == to_liked {
                return;
            }
        }
        self.icon_heart_anim = Some((key.to_string(), to_liked, std::time::Instant::now()));
        self.icon_anim_kick();
    }
    /// Mode putar flip (Off/Shuffle/Repeat All/Repeat One).
    pub fn icon_anim_mode(&mut self, to: PlayMode) {
        if !self.icon_anim_enabled() {
            self.icon_mode_base = to;
            return;
        }
        if self.icon_mode_anim.is_some() || self.icon_mode_base == to {
            return;
        }
        self.icon_mode_anim = Some((to, std::time::Instant::now()));
        self.icon_anim_kick();
    }
    /// Nav aktif pop — cuma 4 tab nav utama yang punya ikon
    /// (Home/Browse/Library/History). Local/Settings: base
    /// dicatat, animasi tidak dimulai (tidak ada ikon yang
    /// bisa di-pop).
    pub fn icon_anim_nav(&mut self, to: Tab) {
        if !matches!(to, Tab::Home | Tab::YouTube | Tab::Playlist | Tab::History) {
            self.icon_nav_base = to;
            return;
        }
        if !self.icon_anim_enabled() {
            self.icon_nav_base = to;
            return;
        }
        if self.icon_nav_anim.is_some() || self.icon_nav_base == to {
            return;
        }
        self.icon_nav_anim = Some((to, std::time::Instant::now()));
        self.icon_anim_kick();
    }
    /// Slide prev/next pas diklik (fix16, keyframe Space
    /// iaSlideL/R .5s). `right` = Next (geser kanan),
    /// Prev = kiri. Klik terbaru menang (slot ditimpa).
    /// Reduced motion = no-op (gerbang icon_anim_enabled).
    pub fn icon_anim_slide(&mut self, right: bool) {
        if !self.icon_anim_enabled() {
            return;
        }
        self.icon_slide_anim = Some((right, std::time::Instant::now()));
        self.icon_anim_kick();
    }
    /// Pop volume pas tombol mute diklik (fix16, keyframe
    /// Space iaVol/iaPop .55s). Klik terbaru menang.
    pub fn icon_anim_vol(&mut self) {
        if !self.icon_anim_enabled() {
            return;
        }
        self.icon_vol_anim = Some(std::time::Instant::now());
        self.icon_anim_kick();
    }
    /// Spin gear Settings pas diklik (fix16, keyframe Space
    /// iaSpin .65s). Klik terbaru menang.
    pub fn icon_anim_settings(&mut self) {
        if !self.icon_anim_enabled() {
            return;
        }
        self.icon_settings_anim = Some(std::time::Instant::now());
        self.icon_anim_kick();
    }
    /// Ada animasi ikon yang masih jalan? Dipakai tick buat
    /// timer 16ms + invalidate (pola hero/strip/vinyl).
    pub fn icon_animating(&self) -> bool {
        self.icon_play_anim.is_some()
            || self.icon_heart_anim.is_some()
            || self.icon_mode_anim.is_some()
            || self.icon_nav_anim.is_some()
            || self.icon_slide_anim.is_some()
            || self.icon_vol_anim.is_some()
            || self.icon_settings_anim.is_some()
    }
    /// Mendaratkan animasi ikon yang durasinya sudah habis:
    /// base = tujuan, slot dikosongkan. Dipanggil tick di
    /// awal — draw sendiri menjepit progress ke 1,0, jadi
    /// frame di antara habis dan tick berikutnya tetap
    /// menggambar state akhir yang benar.
    pub fn icon_anim_expire(&mut self) {
        let now = std::time::Instant::now();
        if let Some((to, start)) = self.icon_play_anim {
            if now.duration_since(start).as_millis() >= oasis::ICON_ANIM_PLAY_MS {
                self.icon_play_base = to;
                self.icon_play_anim = None;
            }
        }
        if let Some((key, to, start)) = self.icon_heart_anim.take() {
            if now.duration_since(start).as_millis() >= oasis::ICON_ANIM_HEART_MS {
                self.icon_heart_base = Some((key, to));
            } else {
                self.icon_heart_anim = Some((key, to, start));
            }
        }
        if let Some((to, start)) = self.icon_mode_anim {
            if now.duration_since(start).as_millis() >= oasis::ICON_ANIM_MODE_MS {
                self.icon_mode_base = to;
                self.icon_mode_anim = None;
            }
        }
        if let Some((to, start)) = self.icon_nav_anim {
            if now.duration_since(start).as_millis() >= oasis::ICON_ANIM_NAV_MS {
                self.icon_nav_base = to;
                self.icon_nav_anim = None;
            }
        }
        // fix16: slot tanpa base (slide/vol/settings) cuma
        // dikosongkan sesudah durasinya habis — draw menjepit
        // progress ke 1,0, jadi frame terakhir tetap benar.
        if let Some((_, start)) = self.icon_slide_anim {
            if now.duration_since(start).as_millis() >= oasis::ICON_ANIM_SLIDE_MS {
                self.icon_slide_anim = None;
            }
        }
        if let Some(start) = self.icon_vol_anim {
            if now.duration_since(start).as_millis() >= oasis::ICON_ANIM_VOL_MS {
                self.icon_vol_anim = None;
            }
        }
        if let Some(start) = self.icon_settings_anim {
            if now.duration_since(start).as_millis() >= oasis::ICON_ANIM_SPIN_MS {
                self.icon_settings_anim = None;
            }
        }
    }
    /// Edge-detect perubahan state yang datang BUKAN dari
    /// klik tombol (SMTC/media key, engine snapshot, sleep
    /// timer habis, go_back/restore nav, ganti lagu) — tanpa
    /// ini ikon berubah diam-diam tanpa animasi. Dipanggil
    /// tick sesudah event SMTC diproses. Pemicu klik langsung
    /// (toggle_play/toggle_like_track/handler mode/tab) tetap
    /// memanggil icon_anim_* sendiri supaya animasi mulai
    /// TANPA menunggu tick berikutnya (latensi 0, bukan
    /// 0-250ms); kick di sini idempotent, jadi tidak dobel.
    pub fn icon_anim_edge_detect(&mut self) {
        if self.playing != self.icon_play_base {
            self.icon_anim_play(self.playing);
        }
        let mode = self.queue.play_mode();
        if mode != self.icon_mode_base {
            self.icon_anim_mode(mode);
        }
        if self.tab != self.icon_nav_base {
            self.icon_anim_nav(self.tab);
        }
        if let Some(t) = self.current_track() {
            let liked = self.is_liked(&t);
            match &self.icon_heart_base {
                Some((k, l)) if *k == t.key() => {
                    if *l != liked {
                        self.icon_anim_heart(&t.key(), liked);
                    }
                }
                _ => {
                    self.icon_heart_base = Some((t.key(), liked));
                }
            }
        }
    }
    /// Hover micro-animation Lucide (batch 13 W2, definisi
    /// situs di oasis::icon_hover_xform — angka verbatim
    /// dokumen W1). Dipanggil draw (icon_hover_at) SEKALI
    /// per frame per instans tombol:
    /// - `hovered` true + belum ada entri = mouse BARU
    ///   masuk -> catat Instant::now(), animasi jalan dari 0.
    /// - `hovered` true + entri ada = lanjutkan dari start
    ///   yang sama (jangan re-start tiap frame).
    /// - `hovered` false = mouse keluar -> entri dihapus,
    ///   ikon kembali normal (snap — lihat lib.rs).
    /// Kunci = (nama spesifikasi, pusat x, pusat y) —
    /// dibulatkan ke px: layout yang sama = kunci yang sama
    /// antar frame; resize/scroll = kunci berubah = animasi
    /// mulai ulang dari 0 (bukan bug, cuma restart).
    /// Reduced motion = identitas tanpa entri (gerbang
    /// icon_anim_enabled, sama kayak animasi klik batch 11).
    /// Ikon tanpa definisi = identitas tanpa entri (tidak
    /// ada overhead map buat 21 ikon diam itu).
    pub fn icon_hover_xform_for(
        &mut self,
        name: &'static str,
        cx: f32,
        cy: f32,
        hovered: bool,
    ) -> oasis::HoverXform {
        if !self.icon_anim_enabled() {
            return oasis::HoverXform::IDENTITY;
        }
        // Batch 14: ikon tanpa definisi khusus tetap dapat
        // hover UMUM Space (scale 1.28 + rot -8) — jangan
        // tolak di sini; yang benar-benar diam cuma
        // grip-vertical (lihat is_generic_hover).
        if oasis::icon_hover_duration_ms(name).is_none() && !oasis::is_generic_hover(name) {
            return oasis::HoverXform::IDENTITY;
        }
        // Hover umum = tahan selama hover, tanpa entri
        // timer (tidak ada durasi yang dihitung).
        if oasis::icon_hover_duration_ms(name).is_none() {
            if !hovered {
                return oasis::HoverXform::IDENTITY;
            }
            return oasis::icon_hover_xform(name, 0, true).unwrap_or(oasis::HoverXform::IDENTITY);
        }
        let key = (name, cx.round() as i32, cy.round() as i32);
        if !hovered {
            self.icon_hover.retain(|(k, _)| *k != key);
            return oasis::HoverXform::IDENTITY;
        }
        let start = match self.icon_hover.iter().find(|(k, _)| *k == key) {
            Some((_, start)) => *start,
            None => {
                let now = std::time::Instant::now();
                self.icon_hover.push((key, now));
                now
            }
        };
        let elapsed = start.elapsed().as_millis();
        oasis::icon_hover_xform(name, elapsed, true).unwrap_or(oasis::HoverXform::IDENTITY)
    }
    /// Ada animasi hover yang masih jalan? Dipakai tick
    /// buat timer 16ms + invalidate (pola hero/strip/
    /// vinyl/batch 11). Entri yang animasinya sudah selesai
    /// (keyframe habis / spring menetap) = false — timer
    /// balik 250ms, idle tetap hemat.
    pub fn icon_hover_animating(&self) -> bool {
        if !self.icon_anim_enabled() {
            return false;
        }
        let now = std::time::Instant::now();
        self.icon_hover.iter().any(|((name, _, _), start)| {
            let Some(dur) = oasis::icon_hover_duration_ms(name) else {
                return false;
            };
            now.duration_since(*start).as_millis() < dur as u128
        })
    }
    /// Buang entri hover yang ikonnya sudah tidak digambar
    /// lagi (menu ditutup, halaman pindah, tombol hilang)
    /// — entri itu tidak akan pernah dihapus lewat draw
    /// karena draw-nya tidak jalan. Grace 2 dtk sesudah
    /// durasi habis, supaya entri yang mouse-nya masih di
    /// atas tombol (animasi selesai, tahan spring) tidak
    /// ikut terbuang lalu re-start pas frame berikutnya.
    /// Dipanggil tick, sebelum icon_hover_animating.
    pub fn icon_hover_prune(&mut self) {
        if self.icon_hover.is_empty() {
            return;
        }
        let now = std::time::Instant::now();
        self.icon_hover.retain(|((name, _, _), start)| {
            let Some(dur) = oasis::icon_hover_duration_ms(name) else {
                return false;
            };
            now.duration_since(*start).as_millis() < dur as u128 + 2000
        });
    }
    /// Lepas drag strip: geser < 6px = KLIK (dispatch ulang
    /// hit teratas di titik lepas, kecuali hit strip
    /// sendiri); geser jauh = BERHENTI DI SITU (v0.1.56 fix
    /// batch 9, item 6: TANPA SNAP — dulu snap ke posisi
    /// diam terdekat + animasi; Resona berhenti di mana
    /// jari lepas, §23/§27). Tidak ada animasi lepas-drag,
    /// tidak ada fling/momentum.
    pub fn strip_drag_end(&mut self, x: f32, y: f32) {
        let Some((_kind, start_x, _)) = self.strip_drag.take() else {
            return;
        };
        let dx = x - start_x;
        self.strip_drag_dx = 0.0;
        if dx.abs() < 6.0 {
            // Klik (bukan drag): dispatch ulang hit teratas —
            // KECUALI grip reorder (fix11 W1: lepas drag strip
            // di atas grip antrean/playlist JANGAN mulai drag
            // reorder; app.drag habis ini dibersihkan, jadi
            // queue_drag/pl_drag bakal nyangkut tanpa capture
            // + tanpa update target = baris terangkat macet).
            if let Some(hit) = self.hits.iter().rev().find(|h| {
                !matches!(
                    h.action,
                    Action::StripDrag(_) | Action::QueueDrag(_) | Action::PlDrag(_)
                ) && x >= h.r.left
                    && x <= h.r.right
                    && y >= h.r.top
                    && y <= h.r.bottom
            }) {
                let (action, r) = (hit.action, hit.r);
                self.on_action(action, r, x);
            }
            return;
        }
        // Geser jauh: scroll sudah ikut jari di strip_drag_to
        // dan sudah dijepit [0, max] di strip_set_scroll —
        // tidak ada lagi yang dilakukan di sini.
    }

    pub fn hero_swipe_end(&mut self, x: f32) {
        if let Some(start) = self.hero_drag_x.take() {
            let dx = x - start;
            let n = self.hero_len();
            if n > 1 && dx.abs() > 40.0 {
                let next = if dx < 0.0 {
                    self.hero_idx + 1
                } else {
                    self.hero_idx + n - 1
                };
                self.hero_go(next);
            }
        }
    }

    /// Mini player: flyout 400x232 di atas player bar (Space).
    /// Dipanggil MiniToggle; tutup juga lewat close_floating
    /// (Esc / klik luar) + tombol expand di flyout.
    /// Urutan penting: close_floating() sendiri mengosongkan
    /// mini_flyout, jadi keadaan semula disimpan dulu baru
    /// dibalik — kalau tidak, menutup malah membuka lagi.
    pub fn toggle_mini(&mut self) {
        let was = self.mini_flyout;
        self.more_menu = false;
        self.close_floating();
        self.mini_flyout = !was;
    }

    pub fn tick(&mut self) {
        self.tick_count += 1;
        // Sleep timer habis: pause beneran + status jujur.
        if self
            .sleep_until
            .map_or(false, |t| std::time::Instant::now() >= t)
        {
            self.sleep_until = None;
            if self.playing {
                self.engine.send(Cmd::Pause);
                self.playing = false;
                self.smtc_push(oasis::playback::PlaybackState::Paused);
            }
            self.status = self.tr(T::SleepTimerDone).into();
        }
        // Posisi window berubah (move/resize/maximize): simpan
        // sesudah diam 600ms, bukan tiap event WM_MOVE (tulis
        // settings.json beruntun pas drag). Reboot mendadak
        // sesudah geser tetap kebawa.
        if self.win_dirty_at.map_or(false, |t| {
            t.elapsed() >= std::time::Duration::from_millis(600)
        }) {
            self.win_dirty_at = None;
            self.capture_window();
            self.save_settings();
        }
        if self.tick_count == 2 {
            self.load_home();
        }
        // About the artist panel kanan: muat sekali per lagu.
        self.maybe_load_np_artist();
        // Cek update otomatis SEKALI per sesi (v0.1.45): sesudah
        // Home dimuat, di worker; gagal = diam (status di
        // Settings yang bicara, bukan popup tiap buka).
        if self.tick_count == 3 && !self.update_checked_once {
            self.update_checked_once = true;
            self.check_update(false);
        }
        if self.tick_count % 2 == 0 {
            self.caret_on = !self.caret_on;
        }
        // Event SMTC (overlay Windows / media keys). AKAR BUG 2026-12-10:
        // event Pause dulu cuma mengubah self.playing tanpa pernah
        // memanggil SetPlaybackStatus, dan update berkala cuma jalan saat
        // playing, jadi status tidak pernah jadi Paused. Sekarang setiap
        // event langsung didorong eksplisit.
        let mut smtc_event = false;
        while let Ok(ev) = self.smtc_rx.try_recv() {
            smtc_event = true;
            match ev {
                SmtcEvent::Play => {
                    if self.engine.snapshot().loaded {
                        self.engine.send(Cmd::Resume);
                        self.playing = true;
                        self.smtc_push(oasis::playback::PlaybackState::Playing);
                    } else if self.queue.current().is_some() {
                        self.play_current();
                    }
                }
                SmtcEvent::Pause => {
                    self.engine.send(Cmd::Pause);
                    self.playing = false;
                    self.smtc_push(oasis::playback::PlaybackState::Paused);
                }
                SmtcEvent::Next => self.next_track(false),
                SmtcEvent::Previous => self.prev_track(),
                SmtcEvent::Seek(sec) => {
                    self.seek_to(sec);
                }
            }
        }
        let snap = self.engine.snapshot();
        if snap.output_seq != self.last_output_seq {
            self.last_output_seq = snap.output_seq;
            if let Some(msg) = &snap.output_msg {
                self.status = msg.clone();
            }
        }
        // v0.1.55 R3: stream PUTUS (Failed) = auto-recover,
        // bukan auto-next dan bukan diam di 0:00. Vonis Failed
        // dibedakan dari Ended di engine (failed_seq naik
        // sekali per kegagalan): lanjut dari posisi terakhir
        // (failed_pos, ditahan engine — bukan 0), URL stream
        // segar via play_current_at, maks 3x per lagu. Lagu
        // lokal tidak ikut (pending_seek cuma diterapkan
        // jalur StreamReady) — posisinya tetap ditahan, user
        // tekan play manual. Sesudah 3x gagal, error tampil
        // jujur lewat cabang error di bawah.
        if snap.failed_seq != self.last_failed_seq {
            self.last_failed_seq = snap.failed_seq;
            let is_stream = matches!(
                self.current_track().map(|t| t.source),
                Some(Source::YouTube { .. })
            );
            if let (true, Some(pos)) = (is_stream, snap.failed_pos) {
                if pos > 1.0 && self.recover_attempts < 3 {
                    // Jeda auto-recover dicatat (fix19 #4):
                    // dulu macet tidak meninggalkan jejak di
                    // error.log sama sekali.
                    oasis::settings::log_error(&format!(
                        "stream putus: auto-recover #{} dari {} (lagu {})",
                        self.recover_attempts + 1,
                        oasis::fmt_dur(pos),
                        self.current_track()
                            .map(|t| t.title.clone())
                            .unwrap_or_default()
                    ));
                    self.status = oasis::locale::tr1(
                        self.ui_lang,
                        T::StreamDroppedRetry,
                        &(oasis::fmt_dur(pos)),
                    );
                    self.play_current_at(pos);
                }
            }
        }
        if snap.ended_seq != self.last_ended_seq {
            self.last_ended_seq = snap.ended_seq;
            // Lagu lama habis pas user sudah replay/ganti lagu
            // (stream lagi diambil): jangan auto-next menimpa
            // pilihan user.
            if !self.loading {
                self.next_track(true);
            }
        } else if snap.loaded && !self.loading {
            // Sesudah seek, snapshot engine bisa masih posisi lama
            // ~1 tick: jangan timpa posisi target (thumb lompat
            // balik lalu maju lagi).
            let seek_fresh = self.seek_at.elapsed() < std::time::Duration::from_millis(700)
                && (snap.pos_sec - self.seek_committed).abs() > 1.5;
            if !seek_fresh {
                self.pos_sec = snap.pos_sec;
            }
            self.playing = snap.playing;
            // Peaks streaming progresif (APK v15): tap engine
            // mengisi bucket selagi lagu jalan; UI menelan kalau
            // ada flush baru. Lokal tidak ikut — peaks lokal
            // datang utuh via Msg::Peaks.
            if matches!(
                self.current_track().map(|t| t.source),
                Some(Source::YouTube { .. })
            ) {
                if let Ok(shared) = snap.peaks.lock() {
                    if shared.seq != self.last_peaks_seq {
                        self.last_peaks_seq = shared.seq;
                        let (peaks, _) = shared.normalized();
                        self.peaks = peaks.to_vec();
                    }
                }
            }
        }
        if let Some(err) = snap.error {
            // Selama auto-recover lagi jalan (loading), jangan
            // timpa status "mencoba lagi…" dengan error lama
            // dan jangan matikan playing — error tampil kalau
            // percobaan pulih sudah habis / tidak bisa pulih.
            if !self.loading && self.status != err {
                oasis::settings::log_error(&err);
                self.status = err;
                self.playing = false;
                self.smtc_state();
            }
        }
        // Update SMTC berkala juga saat pause (posisi/status jujur),
        // bukan cuma saat playing.
        if self.tick_count % 4 == 0 && self.started {
            self.smtc_state();
        }
        // Redraw cuma kalau ada yang berubah: tick 250ms yang selalu
        // invalidate bikin clone/brush/text-layout churn 4x/detik walau
        // idle, heap Private naik dan tidak turun (audit RAM).
        // Splash lewat waktunya: lepas bitmap, gambar ulang sekali.
        let mut splash_flip = false;
        if !self.splash_done && std::time::Instant::now() >= self.splash_until {
            self.splash_done = true;
            self.splash_bmp = None;
            splash_flip = true;
        }
        let caret_blink =
            (self.search_focus || self.lyrics_search_focus) && self.tick_count % 2 == 0;
        // Carousel hero auto-slide 5 dtk. HOVER TIDAK menjeda
        // lagi (Mr Wan 21:45 WIB: "mana penerapannya slide-
        // slide ini, belum lihat gw"): akar slide tidak
        // pernah kelihatan = mouse parkir di atas hero pas
        // beliau nonton, hover-pause menahan selamanya.
        // Jeda hanya selama drag swipe.
        let mut hero_flip = false;
        if self.hero_auto
            && self.tab == Tab::Home
            && self.hero_len() > 1
            && self.drag != Some(Action::HeroSwipe)
            && std::time::Instant::now() >= self.hero_next_at
        {
            let next = self.hero_idx + 1;
            self.hero_go(next);
            hero_flip = true;
        }
        if self.hero_prev.is_some()
            && self.hero_anim.elapsed() > std::time::Duration::from_millis(300)
        {
            self.hero_prev = None;
        }
        let hero_animating = self.hero_prev.is_some();
        // Animasi slide strip (v0.1.50): tick majukan scroll
        // pakai easeInOutCubic sampai durasi animasi (1400ms
        // chevron, 700ms wheel — v0.1.56 fix batch 9, item 5),
        // lalu mendarat pas. Timer 16ms selama animasi (pola
        // hero), bukan 250ms.
        let mut strip_animating = false;
        if let Some((kind, from, to, start)) = self.strip_anim {
            let el = start.elapsed().as_millis();
            let dur = self.strip_anim_dur_ms;
            if el >= dur {
                self.strip_set_scroll(kind, to);
                self.strip_anim = None;
            } else {
                self.strip_set_scroll(
                    kind,
                    oasis::strip_anim_pos(from, to, el, dur),
                );
                strip_animating = true;
            }
        }
        // Drag-reorder FEEL (fix11 W1): baris lain + garis drop
        // mengejar targetnya HALUS (bukan lompat). Timer 16ms
        // cuma selama ada yang masih bergerak; sesudah settle
        // balik 250ms (pola hero/strip). Redraw pas drag sudah
        // dijamin mousemove + `self.drag.is_some()` di bawah.
        let mut drag_animating = false;
        if self.queue_drag.is_some() || self.pl_drag.is_some() {
            let now = std::time::Instant::now();
            let dt = self
                .drag_anim_last
                .map(|t| now.duration_since(t).as_millis() as f32)
                .unwrap_or(16.0);
            self.drag_anim_last = Some(now);
            let step = |cur: f32, tgt: f32| oasis::drag_anim_step(cur, tgt, dt);
            if let Some((from, to)) = self.queue_drag {
                let n = self.queue.tracks.len();
                let pitch = oasis::np_queue_pitch(self.queue_expanded && self.queue_open);
                if self.drag_row_cur.len() != n {
                    self.drag_row_cur.resize(n, 0.0);
                }
                for i in 0..n {
                    let tgt = oasis::drag_row_shift(i, from, to, pitch);
                    let next = step(self.drag_row_cur[i], tgt);
                    if (next - self.drag_row_cur[i]).abs() > 0.001 {
                        drag_animating = true;
                    }
                    self.drag_row_cur[i] = next;
                }
                if let Some((top, _, start)) = self.drag_geom_queue {
                    let list_top = top - TITLEBAR_H - start as f32 * pitch;
                    let tgt = oasis::drag_drop_line_y(list_top, pitch, to);
                    if let Some(cur) = self.drag_line_y {
                        let next = step(cur, tgt);
                        if (next - cur).abs() > 0.001 {
                            drag_animating = true;
                        }
                        self.drag_line_y = Some(next);
                    }
                }
            }
            if let Some((from, to)) = self.pl_drag {
                let n = self
                    .pl_open
                    .and_then(|o| self.playlists.get(o))
                    .map(|p| p.tracks.len())
                    .unwrap_or(0);
                if self.drag_row_cur.len() != n {
                    self.drag_row_cur.resize(n, 0.0);
                }
                for i in 0..n {
                    let tgt = oasis::drag_row_shift(i, from, to, ROW_H);
                    let next = step(self.drag_row_cur[i], tgt);
                    if (next - self.drag_row_cur[i]).abs() > 0.001 {
                        drag_animating = true;
                    }
                    self.drag_row_cur[i] = next;
                }
                if let Some((top, _)) = self.drag_geom_pl {
                    let tgt = oasis::drag_drop_line_y(top - TITLEBAR_H, ROW_H, to);
                    if let Some(cur) = self.drag_line_y {
                        let next = step(cur, tgt);
                        if (next - cur).abs() > 0.001 {
                            drag_animating = true;
                        }
                        self.drag_line_y = Some(next);
                    }
                }
            }
        }
        // Animasi vinyl + riak fullscreen (Mr Wan 21:04 WIB):
        // cover muter halus pas playing, melambat sendiri pas
        // pause (bukan berhenti mendadak), cincin riak
        // mengembang memudar berurutan. Reduced motion Windows
        // (SPI_GETCLIENTAREAANIMATION mati) = diam total.
        // Timer cepat HANYA fullscreen + playing/melambat,
        // di luar itu balik 250ms biar CPU/RAM tidak naik liar.
        let vinyl_now = std::time::Instant::now();
        let vinyl_dt = vinyl_now
            .duration_since(self.vinyl_last)
            .as_secs_f32()
            .clamp(0.0, 0.05);
        self.vinyl_last = vinyl_now;
        // v0.1.56 fix batch 11 W2: reduced motion dibaca
        // SETIAP tick, bukan cuma pas fullscreen — dulu
        // `if self.fullscreen` di sini, jadi di window normal
        // reduced_motion tidak pernah diperbarui (tetap false
        // dari init) dan gerbang animasi ikon tidak akan
        // pernah menutup. Satu panggilan SPI per tick (250ms
        // idle) = murah.
        {
            let mut anim_on: i32 = 1;
            unsafe {
                let _ = SystemParametersInfoW(
                    SPI_GETCLIENTAREAANIMATION,
                    0,
                    Some(&mut anim_on as *mut i32 as *mut core::ffi::c_void),
                    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
                );
            }
            self.reduced_motion = anim_on == 0;
        }
        // Mr Wan 21:22 WIB: rotasi KONTINU 360 derajat pas
        // playing (60 deg/dtk = 1 putaran / 6 dtk, titik pasir
        // orbit kebaca), pause = berhenti PERSIS di sudut itu,
        // tidak spin-down, tidak balik ke 0.
        self.vinyl_speed = if self.fullscreen && self.playing && !self.reduced_motion {
            60.0
        } else {
            0.0
        };
        if self.fullscreen && !self.reduced_motion && self.playing {
            self.vinyl_angle = (self.vinyl_angle + self.vinyl_speed * vinyl_dt) % 360.0;
            self.vinyl_ripple = (self.vinyl_ripple + vinyl_dt * 0.30) % 1.0;
        } else if self.reduced_motion {
            self.vinyl_speed = 0.0;
        }
        let vinyl_animating =
            self.fullscreen && !self.reduced_motion && (self.playing || self.vinyl_speed > 0.0);
        // Animasi ikon Lucide (v0.1.56 fix batch 11 W2):
        // mendaratkan yang sudah habis + menangkap perubahan
        // state yang datang bukan dari klik (SMTC, engine,
        // sleep timer, go_back). Timer 16ms + invalidate di
        // bawah ikut kondisi yang sama kayak hero/strip/
        // vinyl — selesai balik 250ms, idle tetap hemat.
        self.icon_anim_expire();
        self.icon_anim_edge_detect();
        // Hover micro-animation Lucide (batch 13 W2):
        // prune entri basi + timer 16ms selama ada hover
        // yang masih jalan (pola yang sama kayak hero/
        // strip/vinyl/batch 11).
        self.icon_hover_prune();
        let icon_animating = self.icon_animating() || self.icon_hover_animating();
        // Slide carousel halus (Mr Wan 19:29 WIB): timer tick
        // 250ms bikin animasi patah 4fps. Pas animasi jalan
        // timer dipercepat 16ms (~60fps), selesai balik 250ms
        // biar idle tetap hemat. Vinyl cukup 33ms (~30fps,
        // 1,5 deg/frame) biar CPU tetap ringan.
        unsafe {
            let _ = SetTimer(
                self.hwnd,
                TIMER_TICK,
                if hero_animating || vinyl_animating || strip_animating || drag_animating || icon_animating {
                    16
                } else {
                    250
                },
                None,
            );
        }
        if self.playing
            || self.loading
            || smtc_event
            || caret_blink
            || self.drag.is_some()
            || splash_flip
            || hero_flip
            || hero_animating
            || vinyl_animating
            || strip_animating
            || icon_animating
        {
            unsafe {
                let _ = InvalidateRect(self.hwnd, None, false);
            }
        }
        // Flyout tray (v0.1.44): redraw 250ms HANYA saat
        // flyout terbuka + playing (posisi timeline jalan),
        // atau dirty sesudah aksi/pesan (play/pause, ganti
        // lagu, seek, like, repeat). Pause + tidak ada aksi
        // = tidak ada invalidate — isi statis, jangan churn.
        if self.flyout.is_some() && (self.playing || self.flyout_dirty) {
            self.flyout_dirty = false;
            super::flyout::invalidate(self);
        }
    }

    pub fn drain_msgs(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::HomeDone(Ok(sections), note) => {
                    self.loading = false;
                    let songs: usize = sections.iter().map(|s| s.songs.len()).sum();
                    let pls: usize = sections.iter().map(|s| s.playlists.len()).sum();
                    self.status = note.unwrap_or_else(|| {
                        if self.auth.is_some() {
                            oasis::locale::tr2(
                                self.ui_lang,
                                T::HomePersonalStatus,
                                &(songs),
                                &(pls),
                            )
                        } else {
                            oasis::locale::tr2(self.ui_lang, T::HomeGuestStatus, &(songs), &(pls))
                        }
                    });
                    self.home_sections = sections;
                    // Slide pertama 5 dtk sesudah data datang,
                    // bukan langsung lompat (timer dari buka app
                    // bisa sudah lewat pas Home baru kebuka).
                    self.hero_next_at =
                        std::time::Instant::now() + std::time::Duration::from_secs(5);
                    self.fetch_home_thumbs();
                }
                Msg::HomeDone(Err(e), _) => {
                    self.loading = false;
                    self.status = oasis::locale::tr1(self.ui_lang, T::HomeLoadFailed, &(e));
                }
                Msg::PlaylistTracksDone { title, result } => {
                    self.loading = false;
                    match result {
                        Ok(tracks) => {
                            self.status = oasis::locale::tr2(
                                self.ui_lang,
                                T::PlaylistTrackCount,
                                &(title),
                                &(tracks.len()),
                            );
                            self.fetch_thumbs_for(&tracks);
                            self.detail = Some(Detail {
                                title,
                                tracks: tracks.clone(),
                            });
                            self.list_scroll = 0.0;
                            // Kartu Featured Home: putar/acak
                            // sesudah track playlist dimuat.
                            match self.featured_play {
                                1 => {
                                    self.queue.set(tracks, 0);
                                    self.play_current();
                                }
                                2 => {
                                    // v0.1.54: acak = MODE Shuffle.
                                    self.queue.set_play_mode(PlayMode::Shuffle);
                                    self.queue.set(tracks, 0);
                                    self.play_current();
                                }
                                _ => {}
                            }
                            self.featured_play = 0;
                        }
                        Err(e) => {
                            self.status =
                                oasis::locale::tr1(self.ui_lang, T::PlaylistOpenFailed, &(e));
                            self.featured_play = 0;
                        }
                    }
                }
                // ---- Impor playlist dari link (v0.1.52) ----
                Msg::ImportDone { name, result } => {
                    self.import_busy = false;
                    self.import_open = false;
                    self.import_link_focus = false;
                    self.import_name_focus = false;
                    match result {
                        Ok(tracks) => {
                            if tracks.is_empty() {
                                self.status = self.tr(T::PlaylistUnreadable).into();
                            } else {
                                let title = if name.is_empty() {
                                    format!("Playlist impor {}", self.playlists.len() + 1)
                                } else {
                                    name
                                };
                                let mut pl = oasis::model::Playlist::new(title.clone());
                                for t in tracks {
                                    pl.add(t);
                                }
                                let n = pl.tracks.len();
                                self.playlists.push(pl);
                                self.save_settings();
                                self.status = oasis::locale::tr2(
                                    self.ui_lang,
                                    T::PlaylistImported,
                                    &(title),
                                    &(n),
                                );
                            }
                        }
                        Err(e) => {
                            self.status = oasis::locale::tr1(self.ui_lang, T::ImportFailed, &(e));
                        }
                    }
                }
                Msg::NpArtistDone { key, result } => {
                    self.np_artist_loading = false;
                    if key != self.current_track().map(|t| t.key()).unwrap_or_default() {
                        return; // lagu sudah ganti, hasil basi dibuang
                    }
                    match result {
                        Ok(page) => {
                            self.np_artist = Some(page);
                        }
                        Err(_) => {
                            self.np_artist = None;
                        }
                    }
                }
                Msg::SearchDone(Ok((tracks, visitor))) => {
                    self.loading = false;
                    if visitor.is_some() {
                        self.visitor = visitor;
                    }
                    self.status = oasis::locale::tr1(self.ui_lang, T::SongsFound, &(tracks.len()));
                    self.yt_results = tracks;
                    self.list_scroll = 0.0;
                    self.fetch_thumbs_for(&self.yt_results.clone());
                }
                Msg::SearchDone(Err(e)) => {
                    self.loading = false;
                    self.status = oasis::locale::tr1(self.ui_lang, T::SearchFailed, &(e));
                }
                Msg::CategoriesDone(Ok(cats)) => {
                    self.explore_categories = cats;
                    self.status = oasis::locale::tr1(
                        self.ui_lang,
                        T::BrowseCategories,
                        &(self.explore_categories.len()),
                    );
                }
                Msg::CategoriesDone(Err(e)) => {
                    self.status = oasis::locale::tr1(self.ui_lang, T::BrowseCategoriesFailed, &(e));
                }
                Msg::CatCoverDone { params, cover } => {
                    self.explore_covers.insert(params, cover);
                }
                Msg::RadioDone(result) => {
                    self.radio_pending = false;
                    match result {
                        Ok(tracks) => {
                            if self.radio_auto {
                                // Autoplay: tambah ke antrean + lanjut
                                // putar lagu berikutnya (bukan ganti
                                // antrean yang sedang jalan).
                                let n = tracks.len();
                                self.queue.append(tracks);
                                self.status =
                                    oasis::locale::tr1(self.ui_lang, T::AutoplayAdded, &(n));
                                self.save_settings();
                                self.next_track(true);
                            } else {
                                self.queue.set(tracks.clone(), 0);
                                self.status = oasis::locale::tr1(
                                    self.ui_lang,
                                    T::RadioSimilar,
                                    &(tracks.len()),
                                );
                                self.fetch_thumbs_for(&tracks);
                                self.play_current();
                            }
                        }
                        Err(e) => {
                            self.status = oasis::locale::tr1(self.ui_lang, T::RadioFailed, &(e));
                        }
                    }
                }
                Msg::ArtistDone(result) => {
                    self.artist_loading = false;
                    match result {
                        Ok(page) => {
                            self.nav.push(oasis::nav::Route::Artist {
                                browse_id: page.browse_id.clone(),
                                name: page.name.clone(),
                            });
                            self.status = oasis::locale::tr2(
                                self.ui_lang,
                                T::ArtistTopSongs,
                                &(page.name),
                                &(page.top_songs.len()),
                            );
                            self.fetch_thumbs_for(&page.top_songs.clone());
                            self.artist_page = Some(page);
                            self.detail = None;
                            self.tab = Tab::Home;
                            self.list_scroll = 0.0;
                        }
                        Err(e) => {
                            self.status =
                                oasis::locale::tr1(self.ui_lang, T::ArtistPageFailed, &(e));
                        }
                    }
                }
                Msg::LyricCandidatesDone { key, cands } => {
                    self.lyric_cand_busy = false;
                    if key != self.lyric_cand_key {
                        return; // lagu sudah ganti, hasil basi dibuang
                    }
                    self.lyric_candidates = cands;
                    if self.lyric_candidates.is_empty() {
                        self.status = self.tr(T::LrclibNoCandidates).into();
                    }
                }
                Msg::DownloadDone(result) => {
                    self.download_busy = false;
                    match result {
                        Ok(rec) => {
                            self.downloads.retain(|d| d.video_id != rec.video_id);
                            self.downloads.push(rec.clone());
                            self.save_settings();
                            self.status = oasis::locale::tr2(
                                self.ui_lang,
                                T::DownloadDone,
                                &(rec.title),
                                &(oasis::downloads::fmt_bytes(rec.bytes)),
                            );
                            if self.detail.as_ref().map(|d| d.title.as_str()) == Some("Downloaded")
                            {
                                self.open_downloads_detail();
                            }
                        }
                        Err(e) => {
                            self.status = oasis::locale::tr1(self.ui_lang, T::DownloadFailed, &(e));
                        }
                    }
                    // v0.1.52: antrean unduh playlist lanjut
                    // otomatis (gagal pun lanjut ke lagu berikut).
                    self.start_next_download();
                }
                Msg::BuilderDone {
                    tracks,
                    requested,
                    skipped,
                    notes,
                } => {
                    self.builder_busy = false;
                    self.builder_saved = None;
                    self.builder_results = tracks.clone();
                    self.builder_skipped = skipped;
                    self.builder_requested = requested;
                    let got = tracks.len();
                    let mut note = if got >= requested {
                        oasis::locale::tr1(self.ui_lang, T::BuilderGotAll, &(got))
                    } else if got == 0 {
                        self.tr(T::BuilderGotNone).to_string()
                    } else {
                        oasis::locale::tr3(
                            self.ui_lang,
                            T::BuilderGotSome,
                            &(got),
                            &(requested),
                            &(skipped),
                        )
                    };
                    if !notes.is_empty() {
                        note.push_str(&format!(" Catatan: {}.", notes.join("; ")));
                    }
                    self.builder_note = note.clone();
                    self.status = note;
                    self.fetch_thumbs_for(&tracks);
                }
                Msg::UpdateChecked(result, manual) => {
                    self.update_checking = false;
                    self.update_last_check = oasis::updater::now_wib();
                    match result {
                        Ok(manifest) => {
                            if oasis::updater::is_newer(
                                oasis::updater::current_version_code(),
                                &manifest,
                            ) {
                                self.update_manifest = Some(manifest.clone());
                                self.update_popup = true;
                                self.update_last_result = oasis::locale::tr1(
                                    self.ui_lang,
                                    T::UpdateAvailable,
                                    &(manifest.version_name),
                                );
                                self.status = oasis::locale::tr1(
                                    self.ui_lang,
                                    T::UpdateOasisAvailable,
                                    &(manifest.version_name),
                                );
                            } else {
                                self.update_manifest = Some(manifest.clone());
                                self.update_last_result = oasis::locale::tr4(
                                    self.ui_lang,
                                    T::AlreadyLatestDetail,
                                    &(oasis::updater::current_version_name()),
                                    &(oasis::updater::current_version_code()),
                                    &(manifest.version_name),
                                    &(manifest.version_code),
                                );
                                self.status = oasis::locale::tr1(
                                    self.ui_lang,
                                    T::AlreadyLatest,
                                    &(oasis::updater::current_version_name()),
                                );
                            }
                        }
                        Err(e) => {
                            self.update_last_result =
                                oasis::locale::tr1(self.ui_lang, T::UpdateCheckFailedShort, &(e));
                            if manual {
                                self.status =
                                    oasis::locale::tr1(self.ui_lang, T::UpdateCheckFailed, &(e));
                            }
                        }
                    }
                    self.save_settings();
                }
                Msg::UpdateDownloaded(result) => {
                    self.update_downloading = false;
                    match result {
                        Ok(pending) => {
                            self.update_pending = Some(pending);
                            self.update_popup = false;
                            self.status = self.tr(T::UpdateDownloadedRestart).into();
                            // User sudah setuju di popup "Update
                            // sekarang": pasang langsung (app keluar,
                            // musik berhenti, helper ganti exe).
                            self.apply_update();
                        }
                        Err(e) => {
                            self.update_popup = false;
                            self.update_last_result =
                                oasis::locale::tr1(self.ui_lang, T::UpdateDownloadFailed, &(e));
                            self.status = oasis::locale::tr1(self.ui_lang, T::UpdateFailed, &(e));
                            self.save_settings();
                        }
                    }
                }
                Msg::StreamReady { key, gen, result } => {
                    if gen != self.play_gen {
                        continue; // replay/ganti lagu: hasil basi dibuang
                    }
                    self.loading = false;
                    if self.current_track().map(|t| t.key()) != Some(key.clone()) {
                        continue; // lagu sudah ganti, hasil basi dibuang
                    }
                    match result {
                        Ok(info) => {
                            // Visitor segar dari respons player
                            // (fix19 #5): simpan ke App buat
                            // play/download berikutnya.
                            if let Some(v) = oasis::innertube::cached_visitor() {
                                self.visitor = Some(v);
                            }
                            if info.duration_sec > 0.0 {
                                if let Some(idx) = self.queue.current_index() {
                                    self.queue.tracks[idx].duration_sec = info.duration_sec;
                                }
                                // Durasi Home awalnya tidak diketahui;
                                // sesudah stream diambil, sebarkan ke
                                // daftar asal biar barisnya ikut terisi.
                                for sec in self.home_sections.iter_mut() {
                                    for t in sec.songs.iter_mut() {
                                        if t.key() == key {
                                            t.duration_sec = info.duration_sec;
                                        }
                                    }
                                }
                                for t in self.yt_results.iter_mut() {
                                    if t.key() == key {
                                        t.duration_sec = info.duration_sec;
                                    }
                                }
                                if let Some(d) = self.detail.as_mut() {
                                    for t in d.tracks.iter_mut() {
                                        if t.key() == key {
                                            t.duration_sec = info.duration_sec;
                                        }
                                    }
                                }
                            }
                            let video_id = match self.current_track().map(|t| t.source) {
                                Some(Source::YouTube { video_id }) => video_id,
                                _ => String::new(),
                            };
                            self.engine.send(Cmd::PlayStream {
                                url: info.url,
                                content_length: info.content_length,
                                video_id,
                                visitor: self.visitor.clone(),
                                duration_sec: info.duration_sec,
                                mime: info.mime,
                                itag: info.itag,
                                bitrate: info.bitrate,
                                peaks_seed: self.peaks_seed.take(),
                            });
                            self.playing = true;
                            if let Some(t) = self.current_track() {
                                self.status = oasis::locale::tr2(
                                    self.ui_lang,
                                    T::NowPlayingStatus,
                                    &(t.title),
                                    &(t.artist),
                                );
                            }
                            // Seek yang diminta pas loading baru
                            // diterapkan ke lagu ini sekarang.
                            if let Some(sec) = self.pending_seek.take() {
                                if sec > 0.5 {
                                    self.seek_to(sec);
                                }
                            }
                            if self.pending_pause {
                                self.pending_pause = false;
                                self.engine.send(Cmd::Pause);
                                self.playing = false;
                            }
                            self.smtc_state();
                        }
                        Err(e) => {
                            self.playing = false;
                            self.started = false;
                            self.smtc_push(oasis::playback::PlaybackState::Stopped);
                            oasis::settings::log_error(&format!("stream gagal diambil: {e}"));
                            self.status =
                                oasis::locale::tr1(self.ui_lang, T::StreamFetchFailed, &(e));
                        }
                    }
                }
                Msg::LocalScan { folder, tracks } => {
                    self.loading = false;
                    self.local_folder = Some(folder.clone());
                    self.status = if tracks.is_empty() {
                        oasis::locale::tr1(self.ui_lang, T::NoAudioFiles, &(folder))
                    } else {
                        oasis::locale::tr2(
                            self.ui_lang,
                            T::LocalSongsFrom,
                            &(tracks.len()),
                            &(folder),
                        )
                    };
                    self.local_tracks = tracks;
                    self.list_scroll = 0.0;
                    self.save_settings();
                }
                Msg::Peaks { key, peaks } => {
                    if key == self.peaks_key {
                        self.peaks = peaks;
                    }
                }
                Msg::Lyrics {
                    key,
                    lyrics,
                    attempts,
                } => {
                    if key == self.lyrics_key {
                        self.lyrics = lyrics;
                        self.lyric_attempts = attempts;
                        self.maybe_load_translation();
                    }
                }
                Msg::Translation {
                    key,
                    lang_label,
                    result,
                } => {
                    // Hasil basi (ganti lagu/bahasa di tengah
                    // jalan) dibuang, jangan menimpa yang baru.
                    if key == self.translation_key {
                        self.translation_loading = false;
                        match result {
                            Ok(r) => {
                                let n = self.lyrics.as_ref().map(|l| l.lines.len()).unwrap_or(0);
                                if r.lines.len() == n {
                                    self.translation = Some(r.lines);
                                    self.translation_status = if r.same_language {
                                        oasis::locale::tr1(
                                            self.ui_lang,
                                            T::LyricsAlreadyLang,
                                            &(lang_label),
                                        )
                                    } else {
                                        self.tr(T::TranslationActive).into()
                                    };
                                } else {
                                    self.translation_status =
                                        self.tr(T::TranslationFailedLines).into();
                                }
                            }
                            Err(e) => {
                                oasis::settings::log_error(&format!("terjemahan gagal: {e}"));
                                self.translation_status =
                                    "Terjemahan gagal: layanan tidak terjangkau, coba lagi nanti"
                                        .into();
                                if self.translation_error_key != key {
                                    self.translation_error_key = key;
                                    self.status = self.translation_status.clone();
                                }
                            }
                        }
                    }
                }
                Msg::Cover { key, bytes } => {
                    if key == self.cover_key {
                        self.cover_bytes = bytes;
                        self.cover_bmp = self
                            .cover_bytes
                            .as_deref()
                            .and_then(|b| cover::decode_to(b, 384))
                            .and_then(|c| self.bitmap_from_cover(&c));
                        if let (Some(smtc), Some(t)) = (&self.smtc, self.current_track()) {
                            smtc.update_track(
                                &t.title,
                                &t.artist,
                                &t.album,
                                self.cover_bytes.as_deref(),
                            );
                        }
                        // cover_bytes ditahan (cap fetch 256 KB) buat
                        // bangun ulang bitmap sesudah minimize/restore.
                    }
                }
                Msg::Thumb {
                    key,
                    bytes,
                    big,
                    not_found,
                } => {
                    // Fetch selesai (sukses/gagal): boleh dicoba
                    // lagi lain kali, jangan kunci di fetching.
                    self.thumb_fetching.remove(&key);
                    // fix17: 404/410 = cover memang tidak ada —
                    // mati sesi ini, jangan retry tiap 10 dtk.
                    // Gagal lain = transient, jadwal throttle
                    // tetap (coba lagi 10 dtk).
                    if not_found {
                        self.thumb_dead.insert(key.clone());
                    }
                    // Kegagalan fetch/decode JANGAN di-cache None
                    // permanen (cover kosong selamanya, Mr Wan
                    // 16:54 WIB): cuma sukses yang masuk cache,
                    // gagal bisa dicoba lagi pemicu fetch berikut.
                    let decoded = bytes
                        .as_deref()
                        .and_then(|b| cover::decode_to(b, if big { 384 } else { 96 }));
                    if let Some(c) = &decoded {
                        let col = c.dominant();
                        self.cover_colors.retain(|(k, _)| k != &key);
                        self.cover_colors.push((key.clone(), col));
                        if self.cover_colors.len() > 64 {
                            self.cover_colors.remove(0);
                        }
                        // fix16: warna HERO (algoritma Space
                        // coverRGB, BUKAN dominant) — cache
                        // sendiri, cap 256: hero tidak boleh
                        // kehilangan warna karena evict FIFO 64
                        // cover_colors (akar hero Negoro Angin
                        // abu-abu padahal cover sudah tampil).
                        let hero_col = c.cover_rgb();
                        self.hero_colors.retain(|(k, _)| k != &key);
                        self.hero_colors.push((key.clone(), hero_col));
                        if self.hero_colors.len() > 256 {
                            self.hero_colors.remove(0);
                        }
                        if key == "account-photo" {
                            self.account_bmp = self.bitmap_from_cover(c);
                        }
                    }
                    let bmp = decoded.as_ref().and_then(|c| self.bitmap_from_cover(c));
                    if bmp.is_some() {
                        // fix17: sukses = jadwal throttle
                        // dihapus — eviksi cache nanti boleh
                        // fetch ulang langsung, tanpa nunggu
                        // 10 dtk. Gagal = jadwal tetap, draw
                        // baru boleh coba lagi sesudah jeda.
                        // Sukses juga menghapus cap mati 404
                        // (URL yang sama bisa hidup lagi).
                        self.thumb_retry_at.remove(&key);
                        self.thumb_dead.remove(&key);
                        if big {
                            self.thumbs_big.insert(key, bmp);
                        } else {
                            self.thumbs.insert(key, bmp);
                        }
                    }
                }
                Msg::ArtistThumbs { done, failed } => {
                    // Resolve thumbnail artis selesai: masuk
                    // memori + cache disk (termasuk cover None =
                    // server tidak kirim foto, jangan resolve
                    // ulang tiap sesi). Gagal = dead sesi ini.
                    for t in done {
                        self.artist_thumb_fetching
                            .remove(&oasis::artist_thumbs::key_of(&t.name));
                        oasis::artist_thumbs::cache(
                            &t.name,
                            &t.browse_id,
                            t.cover_url.clone(),
                        );
                        self.artist_thumbs.insert(
                            oasis::artist_thumbs::key_of(&t.name),
                            t.cover_url,
                        );
                    }
                    for n in failed {
                        let key = oasis::artist_thumbs::key_of(&n);
                        self.artist_thumb_fetching.remove(&key);
                        self.artist_thumb_dead.insert(key);
                    }
                }
                Msg::AuthDone(Ok(session)) => {
                    if session.account_name.is_empty() && self.auth.is_none() {
                        // Baru dari jendela login: ambil nama akun
                        // dulu, Home personal sesudahnya.
                        self.finish_login(session);
                    } else {
                        self.auth_busy = false;
                        self.auth_panel = false;
                        self.auth_focus = false;
                        let name = if session.account_name.is_empty() {
                            self.tr(T::YtAccountFallback).to_string()
                        } else {
                            session.account_name.clone()
                        };
                        self.auth = Some(session);
                        self.fetch_account_photo();
                        self.status = oasis::locale::tr1(self.ui_lang, T::LoggedInAs, &(name));
                        self.home_requested = false;
                        self.home_sections.clear();
                        self.load_home();
                    }
                }
                Msg::AuthDone(Err(e)) => {
                    self.auth_busy = false;
                    self.auth_panel = true;
                    self.status = oasis::locale::tr1(self.ui_lang, T::SimpleLoginFailed, &(e));
                }
                Msg::AuthWindowClosed => {
                    if self.auth.is_none() && self.auth_busy {
                        self.auth_busy = false;
                        self.auth_panel = true;
                        self.status = self.tr(T::LoginWindowClosed).into();
                    }
                }
                Msg::PickedFolder(Some(folder)) => {
                    self.local_folder = Some(folder.clone());
                    self.spawn_scan(folder);
                }
                Msg::PickedFolder(None) => {}
                Msg::MvDone(res) => {
                    self.mv_status = match res {
                        Ok(Some(mv)) => oasis::locale::tr1(self.ui_lang, T::MvFound, &(mv.title)),
                        Ok(None) => self.tr(T::MvNotFound).into(),
                        Err(e) => oasis::locale::tr1(self.ui_lang, T::MvSearchFailed, &(e)),
                    };
                    self.status = self.mv_status.clone();
                }
                Msg::PickedFiles(paths) => {
                    if !paths.is_empty() {
                        self.on_drop(paths);
                    }
                }
            }
        }
    }

    /// Sesudah minimize/restore bitmap thumb dibuang buat RAM;
    /// fetch ulang yang tampil (dulu tidak pernah, cover kosong
    /// permanen sesudah restore). Contains-check di fetch_*
    /// bikin ini aman dipanggil tiap restore.
    pub fn refetch_covers(&mut self) {
        if !self.home_sections.is_empty() {
            self.fetch_home_thumbs();
        }
        if !self.yt_results.is_empty() {
            let tracks = self.yt_results.clone();
            self.fetch_thumbs_for(&tracks);
        }
        if self.cover_bmp.is_none() && self.cover_bytes.is_none() {
            if let Some(t) = self.current_track() {
                if let Some(url) = t.cover_url.clone() {
                    let tx = self.tx.clone();
                    let key = t.key();
                    self.cover_key = key.clone();
                    self.spawn(move || {
                        let bytes =
                            fetch_bytes(&url, 768 * 1024).or_else(|| fetch_bytes(&url, 768 * 1024));
                        let _ = tx.send(Msg::Cover { key, bytes });
                    });
                }
            }
        }
    }

    fn fetch_home_thumbs(&mut self) {
        let mut tracks: Vec<Track> = Vec::new();
        let mut cards: Vec<(String, String)> = Vec::new();
        for s in &self.home_sections {
            tracks.extend(s.songs.iter().cloned());
            for c in &s.playlists {
                if let Some(u) = &c.cover_url {
                    cards.push((c.key(), oasis::cover_url_sized(u, 544)));
                }
            }
        }
        self.fetch_thumbs_for(&tracks);
        // Carousel hero (5 item pertama) ikut tier besar.
        // fix17: hero WAJIB di DEPAN playlist di daftar
        // besar (oasis::home_big_thumb_order) — dulu hero
        // di belakang 49 playlist lalu dipotong take(24)
        // di fetch_thumb_urls, jadi cover besar hero TIDAK
        // PERNAH diminta (akar hero tanpa cover di Home).
        let hero_cards: Vec<(String, String)> = tracks
            .iter()
            .take(5)
            .filter_map(|t| {
                t.cover_url
                    .clone()
                    .map(|u| (t.key(), oasis::cover_url_sized(&u, 544)))
            })
            .collect();
        let cards = oasis::home_big_thumb_order(hero_cards, cards);
        self.fetch_thumb_urls(cards, true);
    }

    fn fetch_thumbs_for(&mut self, tracks: &[Track]) {
        let wanted: Vec<(String, String)> = tracks
            .iter()
            .filter_map(|t| {
                t.cover_url
                    .clone()
                    .map(|u| (t.key(), oasis::cover_url_sized(&u, 160)))
            })
            .filter(|(k, _)| !self.thumbs.contains(k))
            .take(24)
            .collect();
        self.fetch_thumb_urls(wanted, false);
    }

    /// fix17 — minta SATU cover dari draw, dengan throttle
    /// coba-ulang 10 dtk (oasis::thumb_retry_due). Dipakai
    /// hero + strip lagu + kartu playlist Home yang dulu
    /// TIDAK PERNAH minta ulang pas cover kosong: sekali
    /// fetch batch-nya gagal/dipotong, placeholder nempel
    /// selamanya sampai Home dimuat ulang — sementara cover
    /// Now Playing (Msg::Cover, di-fetch tiap ganti lagu)
    /// selalu muncul. Pola sama kayak situs lama (artist
    /// strip, Featured, antrean): sekali di thumb_fetching,
    /// cover muncul pas Msg::Thumb datang.
    /// Tanpa throttle, draw tiap frame = spawn thread baru
    /// tiap frame buat kunci yang gagal (banjir thread pas
    /// offline). Sukses fetch menghapus jadwal throttle
    /// (Msg::Thumb), jadi eviksi cache boleh fetch langsung.
    pub fn request_thumb(&mut self, key: String, url: String, big: bool) {
        if self.thumb_fetching.contains(&key) {
            return;
        }
        // fix17: cover yang mati 404 sesi ini jangan diminta
        // lagi — URL-nya memang tidak ada, bukan sesaat.
        if self.thumb_dead.contains(&key) {
            return;
        }
        let now = std::time::Instant::now();
        if !oasis::thumb_retry_due(self.thumb_retry_at.get(&key).copied(), now) {
            return;
        }
        self.thumb_retry_at.insert(
            key.clone(),
            now + std::time::Duration::from_secs(oasis::THUMB_RETRY_SECS),
        );
        self.thumb_fetching.insert(key.clone());
        self.fetch_thumb_urls(vec![(key, url)], big);
    }

    pub fn fetch_thumb_urls(&mut self, wanted: Vec<(String, String)>, big: bool) {
        // v0.1.55 R2: kunci yang di-skip di sini (sudah ada di
        // cache) JANGAN tertinggal di thumb_fetching — kunci
        // itu tidak akan pernah dapat Msg::Thumb lagi, jadi
        // tanpa prune ini ia terkunci selamanya (tidak bisa
        // di-fetch ulang) dan set-nya tumbuh sepanjang sesi.
        // Audit 0.1.55: Msg::Thumb SUDAH menghapus kunci pas
        // fetch selesai (bukan kebocoran itu) — yang ditutup
        // di sini jalur skip-cache: kunci yang di-insert
        // pemanggil draw lalu ternyata sudah ada di cache.
        let wanted_keys: Vec<String> = wanted.iter().map(|(k, _)| k.clone()).collect();
        let wanted: Vec<(String, String)> = wanted
            .into_iter()
            .filter(|(k, _)| {
                if big {
                    !self.thumbs_big.contains(k)
                } else {
                    !self.thumbs.contains(k)
                }
            })
            // fix17: kunci yang mati 404 sesi ini jangan ikut
            // batch (URL-nya memang tidak ada).
            .filter(|(k, _)| !self.thumb_dead.contains(k))
            .take(24)
            .collect();
        for k in &wanted_keys {
            if !wanted.iter().any(|(wk, _)| wk == k)
                && ((big && self.thumbs_big.contains(k)) || (!big && self.thumbs.contains(k)))
            {
                self.thumb_fetching.remove(k);
            }
        }
        if wanted.is_empty() {
            return;
        }
        let tx = self.tx.clone();
        self.spawn(move || {
            for (key, url) in wanted {
                let cap = if big { 768 * 1024 } else { 256 * 1024 };
                // fix17: 404/410 = cover memang tidak ada —
                // jangan coba ulang (hemat thread + request
                // pas bot-wall). Gagal lain = coba sekali lagi.
                let status = match fetch_bytes_status(&url, cap) {
                    FetchStatus::Ok(b) => FetchStatus::Ok(b),
                    FetchStatus::NotFound => FetchStatus::NotFound,
                    FetchStatus::Failed => fetch_bytes_status(&url, cap),
                };
                let not_found = matches!(status, FetchStatus::NotFound);
                let bytes = match status {
                    FetchStatus::Ok(b) => Some(b),
                    _ => None,
                };
                if tx
                    .send(Msg::Thumb {
                        key,
                        bytes,
                        big,
                        not_found,
                    })
                    .is_err()
                {
                    break;
                }
            }
        });
    }

    pub fn bitmap_from_pixels(&self, w: u32, h: u32, bgra: &[u8]) -> Option<ID2D1Bitmap> {
        unsafe {
            self.target
                .CreateBitmap(
                    D2D_SIZE_U { width: w, height: h },
                    Some(bgra.as_ptr() as *const std::ffi::c_void),
                    w * 4,
                    &windows::Win32::Graphics::Direct2D::D2D1_BITMAP_PROPERTIES {
                        pixelFormat:
                            windows::Win32::Graphics::Direct2D::Common::D2D1_PIXEL_FORMAT {
                                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                                alphaMode:
                                    windows::Win32::Graphics::Direct2D::Common::D2D1_ALPHA_MODE_PREMULTIPLIED,
                            },
                        dpiX: 96.0,
                        dpiY: 96.0,
                    },
                )
                .ok()
        }
    }

    pub fn bitmap_from_cover(&self, c: &cover::Cover) -> Option<ID2D1Bitmap> {
        unsafe {
            self.target
                .CreateBitmap(
                    D2D_SIZE_U { width: c.side, height: c.side },
                    Some(c.bgra.as_ptr() as *const std::ffi::c_void),
                    c.side * 4,
                    &windows::Win32::Graphics::Direct2D::D2D1_BITMAP_PROPERTIES {
                        pixelFormat:
                            windows::Win32::Graphics::Direct2D::Common::D2D1_PIXEL_FORMAT {
                                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                                alphaMode: windows::Win32::Graphics::Direct2D::Common::D2D1_ALPHA_MODE_PREMULTIPLIED,
                            },
                        dpiX: 96.0,
                        dpiY: 96.0,
                    },
                )
                .ok()
        }
    }

    fn pick_folder(&mut self) {
        let tx = self.tx.clone();
        self.spawn(move || {
            let out = powershell_dialog(
                "Add-Type -AssemblyName System.Windows.Forms; \
                 $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
                 $d.Description = 'Pilih folder musik'; \
                 if ($d.ShowDialog() -eq 'OK') { $d.SelectedPath }",
            );
            let _ = tx.send(Msg::PickedFolder(out.into_iter().next()));
        });
    }

    fn pick_files(&mut self) {
        let tx = self.tx.clone();
        self.spawn(move || {
            let out = powershell_dialog(
                "Add-Type -AssemblyName System.Windows.Forms; \
                 $d = New-Object System.Windows.Forms.OpenFileDialog; \
                 $d.Multiselect = $true; $d.Title = 'Pilih file musik'; \
                 $d.Filter = 'Audio|*.mp3;*.flac;*.ogg;*.wav;*.m4a;*.aac'; \
                 if ($d.ShowDialog() -eq 'OK') { $d.FileNames | ForEach-Object { $_ } }",
            );
            let _ = tx.send(Msg::PickedFiles(out));
        });
    }
}

/// fix17 — hasil fetch bytes yang membedakan "cover memang
/// tidak ada" (404/410) dari "gagal sesaat" (jaringan,
/// timeout, 403/429/5xx). Dipakai jalur cover (Msg::Thumb);
/// jalur lain (NP, stream) tetap pakai fetch_bytes.
pub enum FetchStatus {
    Ok(Vec<u8>),
    NotFound,
    Failed,
}

pub fn fetch_bytes_status(url: &str, cap: u64) -> FetchStatus {
    let resp = match oasis::http_agent().get(url).call() {
        Ok(resp) => resp,
        Err(ureq::Error::StatusCode(code)) if oasis::thumb_http_not_found(code) => {
            return FetchStatus::NotFound;
        }
        Err(_) => return FetchStatus::Failed,
    };
    let mut buf = Vec::new();
    if resp
        .into_body()
        .into_reader()
        .take(cap + 1)
        .read_to_end(&mut buf)
        .is_err()
    {
        return FetchStatus::Failed;
    }
    if buf.is_empty() || buf.len() as u64 > cap {
        // Lewat cap = kepotong, decode pasti gagal: anggap
        // gagal fetch (bisa retry), jangan kirim bytes rusak.
        return FetchStatus::Failed;
    }
    FetchStatus::Ok(buf)
}

pub fn fetch_bytes(url: &str, cap: u64) -> Option<Vec<u8>> {
    match fetch_bytes_status(url, cap) {
        FetchStatus::Ok(b) => Some(b),
        _ => None,
    }
}

fn powershell_dialog(script: &str) -> Vec<String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-STA", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match out {
        Ok(o) => String::from_utf8_lossy(&o.stdout)
            .lines()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// Peaks waveform NYATA file lokal (timeline APK): decode
/// rodio/symphonia, RMS 160 bucket. Satu matematika dengan tap
/// streaming (`oasis::peaks::PeaksAccum`); streaming dihitung
/// progresif oleh tap engine, bukan di sini.
pub fn compute_peaks(path: &str) -> Vec<f32> {
    use rodio::Source as _;
    let Ok(file) = std::fs::File::open(path) else {
        return Vec::new();
    };
    let Ok(dec) = rodio::Decoder::try_from(std::io::BufReader::with_capacity(64 * 1024, file))
    else {
        return Vec::new();
    };
    let ch = dec.channels().get() as usize;
    let rate = dec.sample_rate().get() as usize;
    let dur = dec.total_duration().map(|d| d.as_secs_f64()).unwrap_or(0.0);
    if dur <= 0.0 {
        return Vec::new();
    }
    let Some(mut acc) = oasis::peaks::PeaksAccum::new(dur, rate as u32, ch) else {
        return Vec::new();
    };
    for s in dec {
        acc.push(s);
    }
    let (peaks, _) = acc.normalized();
    peaks.to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(kind: oasis::model::CardKind, video_id: Option<&str>) -> oasis::model::PlaylistCard {
        oasis::model::PlaylistCard {
            title: "T".into(),
            subtitle: "Artis • 3:24".into(),
            browse_id: "VLx".into(),
            cover_url: None,
            kind,
            video_id: video_id.map(|s| s.to_string()),
        }
    }

    #[test]
    fn home_card_target_per_kind() {
        use oasis::model::CardKind::*;
        assert_eq!(
            home_card_target(&card(Playlist, None)),
            HomeCardTarget::Detail
        );
        assert_eq!(home_card_target(&card(Album, None)), HomeCardTarget::Detail);
        assert_eq!(
            home_card_target(&card(Artist, None)),
            HomeCardTarget::ArtistPage
        );
        assert_eq!(
            home_card_target(&card(Video, Some("abc123"))),
            HomeCardTarget::PlayVideo("abc123".to_string())
        );
        assert_eq!(
            home_card_target(&card(Video, None)),
            HomeCardTarget::Unplayable
        );
        assert_eq!(
            home_card_target(&card(Video, Some("  "))),
            HomeCardTarget::Unplayable
        );
    }

    #[test]
    fn video_track_artist_ambil_bagian_pertama() {
        assert_eq!(video_track_artist("Artis • 3:24"), "Artis");
        assert_eq!(video_track_artist("Artis"), "Artis");
        assert_eq!(video_track_artist(""), "");
        assert_eq!(video_track_artist("  Artis  • Album "), "Artis");
    }
}
