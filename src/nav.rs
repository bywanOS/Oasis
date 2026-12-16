//! History navigasi halaman ala browser (port APK v30).
//! Stack rute maks 60; navigasi baru memotong forward; rute
//! sama persis tidak didobel (klik ulang = refresh, bukan
//! entri baru). Murni logika, tidak tahu soal UI/Win32, biar
//! dites unit di VM Linux.

/// Satu halaman yang bisa dikunjungi ulang lewat back/forward.
/// `Detail` menyimpan browse_id supaya kembali ke detail =
/// muat ulang lagu playlist itu (bukan snapshot basi);
/// `Search` menyimpan query; `Artist` menyimpan browse_id
/// channel; `Tracks` menyimpan judul + lagu radio/lokal
/// (back/forward TIDAK memutar ulang — cuma menampilkan).
#[derive(Clone, Debug, PartialEq)]
pub enum Route {
    Home,
    Explore,
    Library,
    Local,
    History,
    Settings,
    Detail { title: String, browse_id: String },
    LocalDetail { title: String },
    Search { query: String },
    Artist { browse_id: String, name: String },
    Radio { title: String },
    /// Daftar semua artis rekomendasi Home (v0.1.56 fix
    /// batch 4): isi = home_artists yang sudah ada, tanpa
    /// data baru. Unit (tanpa payload): daftar dibaca live
    /// dari home_artists tiap frame, sama kayak strip.
    AllArtists,
}

impl Route {
    pub fn label(&self) -> String {
        match self {
            Route::Home => "Home".into(),
            Route::Explore => "Jelajah".into(),
            Route::Library => "Library".into(),
            Route::Local => "Lokal".into(),
            Route::History => "Riwayat".into(),
            Route::Settings => "Pengaturan".into(),
            Route::Detail { title, .. } => title.clone(),
            Route::LocalDetail { title } => title.clone(),
            Route::Search { query } => format!("Cari: {query}"),
            Route::Artist { name, .. } => name.clone(),
            Route::Radio { title } => title.clone(),
            Route::AllArtists => "Semua artis".into(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct NavHistory {
    stack: Vec<Route>,
    idx: usize,
}

pub const MAX_HISTORY: usize = 60;

impl NavHistory {
    pub fn new() -> Self {
        Self {
            stack: vec![Route::Home],
            idx: 0,
        }
    }

    pub fn current(&self) -> &Route {
        &self.stack[self.idx]
    }

    pub fn can_back(&self) -> bool {
        self.idx > 0
    }

    pub fn can_forward(&self) -> bool {
        self.idx + 1 < self.stack.len()
    }

    pub fn len(&self) -> usize {
        self.stack.len()
    }

    /// Rute baru: potong semua forward, dorong, jepit 60
    /// (yang paling lama dibuang). Rute sama persis dengan
    /// yang sedang tampil = tidak didobel.
    pub fn push(&mut self, route: Route) {
        if self.current() == &route {
            return;
        }
        self.stack.truncate(self.idx + 1);
        self.stack.push(route);
        if self.stack.len() > MAX_HISTORY {
            self.stack.remove(0);
        }
        self.idx = self.stack.len() - 1;
    }

    pub fn back(&mut self) -> Option<&Route> {
        if self.can_back() {
            self.idx -= 1;
            Some(&self.stack[self.idx])
        } else {
            None
        }
    }

    pub fn forward(&mut self) -> Option<&Route> {
        if self.can_forward() {
            self.idx += 1;
            Some(&self.stack[self.idx])
        } else {
            None
        }
    }
}

/// Langkah tombol kembali (0.1.56 fix batch 6, keputusan Mr Wan
/// 2026-12-16 19:46 WIB): pill "← Kembali" in-page halaman
/// artis/detail dihapus, fungsinya PINDAH ke window back (pill
/// titlebar, `Action::NavBack`). Logika murni di sini biar satu
/// tempat + dites unit di VM Linux (`App` butuh Win32, tidak
/// bisa dites di sini); `App::go_back` / `App::can_go_back`
/// tinggal memanggilnya.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackStep {
    /// History ada: mundur satu rute (`apply_route`).
    History,
    /// History kosong tapi overlay terbuka: tutup overlay
    /// saja — SAMA PERSIS kayak fallback `DetailBack` lama
    /// (v0.1.46): `detail`/`artist_page`/`all_artists_open`
    /// dibersihkan + `list_scroll = 0.0`.
    CloseOverlay,
    /// History kosong + tidak ada overlay: tidak terjadi
    /// apa-apa (no-op).
    Noop,
}

/// Overlay (detail / halaman artis / daftar semua artis) sedang
/// terbuka dan bisa ditutup tombol kembali. Tiga flag `App` yang
/// sama dipakai `draw_main` buat milih halaman yang menimpa Home.
pub fn overlay_open(detail: bool, artist_page: bool, all_artists_open: bool) -> bool {
    detail || artist_page || all_artists_open
}

/// Satu keputusan buat `go_back`: history menang atas overlay
/// (detail di atas halaman artis = back ke rute sebelumnya,
/// `apply_route` yang membersihkan overlay-nya).
pub fn back_step(can_back: bool, overlay_is_open: bool) -> BackStep {
    if can_back {
        BackStep::History
    } else if overlay_is_open {
        BackStep::CloseOverlay
    } else {
        BackStep::Noop
    }
}

/// Window back (pill titlebar) aktif kalau history bisa mundur
/// ATAU ada overlay yang bisa ditutup — kondisi enable yang sama
/// dipakai `draw` + dites di bawah.
pub fn can_go_back(can_back: bool, overlay_is_open: bool) -> bool {
    can_back || overlay_is_open
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn baru_awal_home_tidak_bisa_mundur() {
        let h = NavHistory::new();
        assert_eq!(h.current(), &Route::Home);
        assert!(!h.can_back());
        assert!(!h.can_forward());
    }

    #[test]
    fn push_maju_mundur_dan_rute_sama_tidak_dobel() {
        let mut h = NavHistory::new();
        h.push(Route::Explore);
        h.push(Route::Explore);
        assert_eq!(h.len(), 2, "klik ulang tab sama bukan entri baru");
        h.push(Route::Search {
            query: "tulus".into(),
        });
        assert_eq!(
            h.current(),
            &Route::Search {
                query: "tulus".into()
            }
        );
        assert!(h.can_back());
        assert_eq!(h.back(), Some(&Route::Explore));
        assert!(h.can_forward());
        assert_eq!(
            h.forward(),
            Some(&Route::Search {
                query: "tulus".into()
            })
        );
    }

    #[test]
    fn rute_baru_memotong_forward() {
        let mut h = NavHistory::new();
        h.push(Route::Explore);
        h.push(Route::Library);
        h.back();
        assert!(h.can_forward());
        h.push(Route::Local);
        assert!(!h.can_forward(), "forward sesudah rute baru harus hilang");
        assert_eq!(h.current(), &Route::Local);
        assert_eq!(h.back(), Some(&Route::Explore));
    }

    #[test]
    fn maks_60_rute_yang_lama_dibuang() {
        let mut h = NavHistory::new();
        for i in 0..70 {
            h.push(Route::Search {
                query: format!("q{i}"),
            });
        }
        assert_eq!(h.len(), MAX_HISTORY);
        assert_eq!(
            h.current(),
            &Route::Search {
                query: "q69".into()
            }
        );
        assert!(h.can_back());
    }

    #[test]
    fn semua_artis_selalu_punya_history_back() {
        // 0.1.56 fix batch 5 ITEM 3: pill "← Kembali"
        // in-page di "Semua artis" DIHAPUS — window back
        // (pill titlebar) sudah menangani. Invarian yang
        // bikin hapusan ini aman: halaman ini HANYA masuk
        // lewat nav.push(Route::AllArtists), jadi can_back()
        // selalu true sesudah masuk; back = Home lagi.
        let mut h = NavHistory::new();
        assert!(!h.can_back(), "awal belum ada history");
        h.push(Route::AllArtists);
        assert!(
            h.can_back(),
            "sesudah masuk Semua artis, window back harus bisa"
        );
        assert_eq!(h.back(), Some(&Route::Home));
    }

    #[test]
    fn daftar_artis_masuk_history_dan_bisa_mundur_ke_home() {
        // 0.1.56 fix batch 4: link "Lihat artis" Home ->
        // Route::AllArtists; back = Home lagi (bukan
        // halaman artis), forward = daftar lagi.
        let mut h = NavHistory::new();
        h.push(Route::AllArtists);
        assert_eq!(h.current(), &Route::AllArtists);
        assert_eq!(h.current().label(), "Semua artis");
        h.push(Route::AllArtists);
        assert_eq!(h.len(), 2, "klik ulang link sama bukan entri baru");
        assert_eq!(h.back(), Some(&Route::Home));
        assert_eq!(h.forward(), Some(&Route::AllArtists));
    }

    // 0.1.56 fix batch 6 (keputusan Mr Wan 2026-12-16 19:46
    // WIB): fallback pill "← Kembali" artis/detail PINDAH ke
    // window back. (a) history ada = mundur biasa, overlay
    // tidak mengubah itu.
    #[test]
    fn back6_history_ada_mundur_biasa() {
        assert_eq!(back_step(true, false), BackStep::History);
        assert_eq!(
            back_step(true, true),
            BackStep::History,
            "history menang: detail di atas halaman artis pun back ke rute sebelumnya"
        );
        assert!(can_go_back(true, false));
        assert!(can_go_back(true, true));
    }

    // (b) history kosong + halaman artis terbuka = tutup overlay.
    #[test]
    fn back6_history_kosong_artis_terbuka_tutup_overlay() {
        assert!(overlay_open(false, true, false), "artist_page saja = overlay");
        assert_eq!(back_step(false, true), BackStep::CloseOverlay);
        assert!(can_go_back(false, true), "window back aktif saat fallback berlaku");
    }

    // (c) history kosong + detail terbuka = tutup overlay.
    #[test]
    fn back6_history_kosong_detail_terbuka_tutup_overlay() {
        assert!(overlay_open(true, false, false), "detail saja = overlay");
        assert!(overlay_open(false, false, true), "all_artists saja = overlay");
        assert!(overlay_open(true, true, true));
        assert_eq!(back_step(false, true), BackStep::CloseOverlay);
        assert!(can_go_back(false, true));
    }

    // (d) history kosong + tidak ada overlay = no-op, window
    // back tetap disabled (Home polos, tidak ada yang ditutup).
    #[test]
    fn back6_history_kosong_tanpa_overlay_noop() {
        assert!(!overlay_open(false, false, false));
        assert_eq!(back_step(false, false), BackStep::Noop);
        assert!(!can_go_back(false, false));
    }

    // (e) kondisi enable window back = SATU tempat
    // (can_go_back): semua kombinasi can_back x overlay.
    #[test]
    fn back6_window_back_aktif_kalau_history_atau_overlay() {
        assert!(can_go_back(true, false));
        assert!(can_go_back(false, true));
        assert!(can_go_back(true, true));
        assert!(!can_go_back(false, false));
    }
}
