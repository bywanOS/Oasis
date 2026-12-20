use crate::model::{Playlist, Track};
use crate::queue::Repeat;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub volume: f32,
    pub last_folder: Option<String>,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub queue: Vec<Track>,
    pub queue_index: usize,
    /// Playlist lokal user. #[serde(default)] supaya settings lama
    /// (sebelum ada playlist) tetap kebaca, bukan ke-reset.
    #[serde(default)]
    pub playlists: Vec<Playlist>,
    /// Lebar layout bisa diatur user (Mr Wan 16:26 WIB).
    #[serde(default = "def_rail")]
    pub layout_rail: f32,
    #[serde(default = "def_now")]
    pub layout_now: f32,
    #[serde(default = "def_card")]
    pub layout_card: f32,
    #[serde(default)]
    pub layout_collapsed: bool,
    /// Sidebar sembunyi total (v0.1.39): rail 0px, konten melebar,
    /// edge handle di tepi kiri tetap ada buat buka lagi. Masuk
    /// lewat drag pembatas jauh ke kiri (want < 44); keluar lewat
    /// klik edge handle / toggle / reset layout. Settings lama =
    /// tidak sembunyi.
    #[serde(default)]
    pub layout_hidden: bool,
    /// Panel kanan Now Playing disembunyikan (v0.1.50, Mr Wan
    /// 21:44 WIB: toggle hide/show panel, buka lagi pakai
    /// panah > di tepi kanan). Settings lama = tampil.
    #[serde(default)]
    pub np_hidden: bool,
    /// Pengaturan (Mr Wan 17:55 WIB), semua default aman buat
    /// settings lama: radius 1.0 = skala 12/20/28.
    #[serde(default = "def_one")]
    pub radius_factor: f32,
    #[serde(default = "def_true")]
    pub close_to_tray: bool,
    #[serde(default = "def_true")]
    pub hero_auto: bool,
    #[serde(default = "def_true")]
    pub lyrics_auto: bool,
    /// Posisi+ukuran window terakhir (Mr Wan 19:24 WIB: Oasis
    /// muncul kiri atas sesudah reboot/buka lagi karena dulu
    /// CW_USEDEFAULT terus). None = belum pernah kesimpan,
    /// pertama kali center di monitor cursor/utama.
    #[serde(default)]
    pub window: Option<WindowPlacement>,
    /// Gaya highlight baris aktif lirik (Mr Wan 20:11 WIB):
    /// 0 stabilo pill, 1 huruf kontras tanpa blok, 2 mati.
    #[serde(default)]
    pub lyrics_highlight: u8,
    /// Output audio pilihan user (Mr Wan 2026-12-11 00:12 WIB:
    /// speaker/TWS/headset). None = default sistem Windows.
    /// Isi = DeviceId cpal format "host:id", stabil antar
    /// restart; device hilang -> fallback default + status
    /// jujur, pilihan tidak dihapus diam-diam.
    #[serde(default)]
    pub audio_output: Option<String>,
    /// Mode fullscreen desktop adaptasi APK v31-32:
    /// 0 Both, 1 Cover, 2 Lirik, 3 Video (MV samar).
    /// Batch 12, W1: + 4 Poster (cover gede + judul gede,
    /// minimal).
    #[serde(default)]
    pub np_mode: u8,
    /// Tampilan daftar (v0.1.46, port APK v26/v31):
    /// 0 List, 1 Card — SATU pilihan persisten buat Home
    /// (quick picks + seksi) DAN detail playlist/album/lokal.
    /// List = baris bernomor seperti dulu; Card = grid
    /// multi-baris kartu kotak 1:1 tanpa ikon play
    /// (klik kartu = play, APK v10).
    #[serde(default)]
    pub detail_view: u8,
    /// Terjemahan lirik port APK v28 (batch 32): Mati
    /// default, bahasa label sama APK (Indonesia default).
    /// Cache terjemahan file terpisah, bukan di sini.
    #[serde(default)]
    pub lyric_translate: bool,
    #[serde(default = "def_translate_lang")]
    pub lyric_translate_lang: String,
    /// Samakan Settings APK v33 (batch 34): tema 0 biru teal
    /// Oasis, 1 gelap netral, 2 pasir terang.
    #[serde(default)]
    pub theme: u8,
    /// Bahasa UI (fix21): label "Indonesia"/"English",
    /// default Indonesia (sama seperti teks UI sekarang).
    #[serde(default = "def_ui_lang")]
    pub ui_language: String,
    /// "Kurangi animasi" (batch 14, port Space): gerak ikon
    /// (hover + klik) dimatikan. Default mati — settings
    /// lama = animasi tetap jalan seperti dulu.
    #[serde(default)]
    pub reduce_motion: bool,
    #[serde(default)]
    pub keep_screen: bool,
    /// Timeline seek APK: 0 Garis, 1 Gelombang, 2 Garis-garis,
    /// 3 Gelombang mengalir (default APK).
    #[serde(default = "def_timeline")]
    pub timeline_style: u8,
    #[serde(default)]
    pub romanization: bool,
    #[serde(default)]
    pub crossfade: bool,
    /// Durasi fade-in crossfade detik (v0.1.47, revisi Resona:
    /// slider Crossfade Settings 0-12 dtk). Default 1.2 =
    /// perilaku lama persis (engine hardcode 1.2 sebelum ini).
    #[serde(default = "def_crossfade_secs")]
    pub crossfade_secs: f32,
    #[serde(default)]
    pub hide_explicit: bool,
    #[serde(default)]
    pub hide_video: bool,
    /// Kualitas streaming APK: 0 Hemat, 1 Standar, 2 Tinggi.
    #[serde(default = "def_quality")]
    pub quality_stream: u8,
    /// Kualitas video MV APK: 0=480p, 1=720p. Decode MV
    /// desktop belum ada, pilihan disimpan jujur.
    #[serde(default = "def_one_u8")]
    pub video_quality: u8,
    /// In-app update desktop (v0.1.45): kapan terakhir cek
    /// ("HH:MM WIB", kosong = belum pernah) + hasil terakhir
    /// ("Sudah terbaru …" / "Diupdate ke …" / "Cek gagal …").
    /// Ditampilkan jujur di Settings, bukan dikarang.
    #[serde(default)]
    pub update_last_check: String,
    #[serde(default)]
    pub update_last_result: String,
    /// "Tidak tertarik" (v0.1.46, port APK v21): key lagu
    /// (yt:<videoId> / local:<path>) + nama artis yang
    /// disembunyikan dari permukaan Home saja. Search /
    /// Library / halaman artis tetap menampilkan.
    #[serde(default)]
    pub hidden_tracks: Vec<String>,
    #[serde(default)]
    pub hidden_artists: Vec<String>,
    /// Nama tampil buat daftar undo Settings > Rekomendasi
    /// (v0.1.47): key lagu -> "Judul — Artis". Key saja
    /// (yt:<id>) tidak bisa dibaca manusia; mapping ini
    /// tampilan saja, filter tetap pakai hidden_tracks.
    #[serde(default)]
    pub hidden_track_names: std::collections::HashMap<String, String>,
    /// Cari lirik manual (v0.1.46, port APK v28): mapping
    /// per lagu key lagu -> id LRCLIB yang dipilih user.
    /// Fetch lirik memakai id ini dulu; kosong = otomatis.
    #[serde(default)]
    pub lyric_mappings: std::collections::HashMap<String, i64>,
    /// Autoplay radio (v0.1.46, port APK v29): antrean habis
    /// = lanjut radio dari lagu terakhir. Default true (APK).
    #[serde(default = "def_true")]
    pub autoplay: bool,
    /// Lagu yang disematkan di Home ("Pin to Home", menu lagu
    /// v0.1.52, port Resona): trek lengkap disimpan (bukan
    /// cuma key — lagu server tidak selalu ada di kolam lokal
    /// pas Home dibuka lagi). Tampil sebagai strip
    /// "Disematkan" di Home; kosong = strip tidak tampil.
    #[serde(default)]
    pub pinned_home: Vec<Track>,
    /// Mode Queue expand penuh (v0.1.55, Opsi B): panel
    /// Queue jadi tampilan sendiri (cover/Next/Credits/
    /// About disembunyikan sementara). Default mati —
    /// settings lama = NP normal, bukan expand diam-diam.
    #[serde(default)]
    pub queue_expanded: bool,
    /// Unduhan offline (v0.1.46, port APK v26): lagu yang
    /// sudah diunduh utuh + terverifikasi, bisa diputar offline.
    #[serde(default)]
    pub downloads: Vec<crate::downloads::DownloadedTrack>,
}

/// Rect window normal (bukan maximized/minimized) dalam piksel
/// fisik koordinat layar virtual (multi-monitor bisa negatif)
/// + keadaan maximized. Restore dari maximized balik ke rect ini.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowPlacement {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    #[serde(default)]
    pub maximized: bool,
}

pub const WIN_MIN_W: i32 = 900;
pub const WIN_MIN_H: i32 = 560;
pub const WIN_DEF_W: i32 = 1180;
pub const WIN_DEF_H: i32 = 760;

/// Tentukan rect buka dari data tersimpan + work area monitor
/// yang ADA sekarang. `fallback` = work area monitor cursor
/// (atau utama). Aturan:
/// - belum ada data: ukuran default, center di fallback;
/// - data masih kelihatan cukup di monitor mana pun: pakai,
///   dijepit utuh masuk work area monitor itu (monitor dicabut/
///   resolusi berubah tidak bikin window nyangkut di luar);
/// - data di luar semua monitor: center di fallback, ukuran
///   tersimpan dipertahankan sejauh muat.
pub fn resolve_window_placement(
    saved: Option<WindowPlacement>,
    monitors: &[(i32, i32, i32, i32)],
    fallback: (i32, i32, i32, i32),
) -> WindowPlacement {
    let fit = |w: i32, h: i32, work: (i32, i32, i32, i32)| {
        (
            w.clamp(WIN_MIN_W.min(work.2 - work.0), (work.2 - work.0).max(1)),
            h.clamp(WIN_MIN_H.min(work.3 - work.1), (work.3 - work.1).max(1)),
        )
    };
    let center = |w: i32, h: i32, work: (i32, i32, i32, i32), maximized: bool| {
        let (w, h) = fit(w, h, work);
        WindowPlacement {
            x: work.0 + (work.2 - work.0 - w) / 2,
            y: work.1 + (work.3 - work.1 - h) / 2,
            w,
            h,
            maximized,
        }
    };
    let Some(s) = saved else {
        return center(WIN_DEF_W, WIN_DEF_H, fallback, false);
    };
    // Monitor dengan irisan terbesar terhadap rect tersimpan.
    let mut best: Option<((i32, i32, i32, i32), i64, i32, i32)> = None;
    for &m in monitors {
        let iw = (s.x + s.w).min(m.2) - s.x.max(m.0);
        let ih = (s.y + s.h).min(m.3) - s.y.max(m.1);
        if iw > 0 && ih > 0 {
            let area = iw as i64 * ih as i64;
            if best.map_or(true, |(_, a, _, _)| area > a) {
                best = Some((m, area, iw, ih));
            }
        }
    }
    // Kelihatan cukup = titlebar bisa diraih: irisan lebar
    // >=160 dan tinggi >=80. Kurang dari itu anggap hilang.
    match best {
        Some((m, _, iw, ih)) if iw >= 160 && ih >= 80 => {
            let (w, h) = fit(s.w, s.h, m);
            WindowPlacement {
                x: s.x.clamp(m.0, (m.2 - w).max(m.0)),
                y: s.y.clamp(m.1, (m.3 - h).max(m.1)),
                w,
                h,
                maximized: s.maximized,
            }
        }
        _ => center(s.w, s.h, fallback, s.maximized),
    }
}

fn def_rail() -> f32 {
    176.0
}
fn def_now() -> f32 {
    272.0
}
fn def_card() -> f32 {
    1.0
}
fn def_one() -> f32 {
    1.0
}
fn def_true() -> bool {
    true
}
fn def_translate_lang() -> String {
    "Indonesia".into()
}
fn def_ui_lang() -> String {
    "Indonesia".into()
}
fn def_timeline() -> u8 {
    3
}
fn def_quality() -> u8 {
    2
}
fn def_one_u8() -> u8 {
    1
}
fn def_crossfade_secs() -> f32 {
    1.2
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: 0.8,
            last_folder: None,
            shuffle: false,
            repeat: Repeat::Off,
            queue: Vec::new(),
            queue_index: 0,
            playlists: Vec::new(),
            layout_rail: def_rail(),
            layout_now: def_now(),
            layout_card: def_card(),
            layout_collapsed: false,
            layout_hidden: false,
            np_hidden: false,
            radius_factor: 1.0,
            close_to_tray: true,
            hero_auto: true,
            lyrics_auto: true,
            window: None,
            lyrics_highlight: 0,
            audio_output: None,
            np_mode: 0,
            detail_view: 0,
            lyric_translate: false,
            lyric_translate_lang: def_translate_lang(),
            theme: 0,
            ui_language: def_ui_lang(),
            reduce_motion: false,
            keep_screen: false,
            timeline_style: def_timeline(),
            romanization: false,
            crossfade: false,
            crossfade_secs: def_crossfade_secs(),
            hide_explicit: false,
            hide_video: false,
            quality_stream: def_quality(),
            video_quality: def_one_u8(),
            update_last_check: String::new(),
            update_last_result: String::new(),
            hidden_tracks: Vec::new(),
            hidden_artists: Vec::new(),
            hidden_track_names: std::collections::HashMap::new(),
            lyric_mappings: std::collections::HashMap::new(),
            autoplay: true,
            pinned_home: Vec::new(),
            downloads: Vec::new(),
            queue_expanded: false,
        }
    }
}

pub fn settings_path() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join("Oasis").join("settings.json");
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home)
        .join(".config")
        .join("oasis")
        .join("settings.json")
}

/// Folder lama sebelum rename ke Oasis (2026-12-10). Settings di sini
/// (playlist/antrean/volume) wajib ikut pindah, bukan hilang.
fn legacy_settings_path() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata)
            .join("MusicPlayerBywan")
            .join("settings.json");
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home)
        .join(".config")
        .join("music-player-bywan")
        .join("settings.json")
}

/// Salin settings lama ke folder Oasis kalau yang baru belum ada.
/// File lama tidak dihapus/ditimpa (bisa jadi cadangan), dan settings
/// Oasis yang sudah ada tidak pernah ditimpa migrasi.
pub fn migrate_settings(new_path: &std::path::Path, legacy_path: &std::path::Path) -> bool {
    if new_path.exists() || !legacy_path.exists() {
        return false;
    }
    if let Some(dir) = new_path.parent() {
        if std::fs::create_dir_all(dir).is_err() {
            return false;
        }
    }
    std::fs::copy(legacy_path, new_path).is_ok()
}

pub fn load() -> Settings {
    let p = settings_path();
    migrate_settings(&p, &legacy_settings_path());
    // Kalau salin migrasi gagal, baca langsung dari folder lama
    // daripada reset playlist/antrean user.
    let text = std::fs::read_to_string(&p)
        .ok()
        .or_else(|| std::fs::read_to_string(legacy_settings_path()).ok());
    text.and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(s: &Settings) {
    let p = settings_path();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(json) = serde_json::to_string(s) {
        let _ = std::fs::write(p, json);
    }
}

/// Error lengkap ditulis ke AppData\\Oasis\\error.log supaya
/// diagnosis tidak nebak dari pesan UI yang kepotong.
pub fn log_error(msg: &str) {
    let p = settings_path().with_file_name("error.log");
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&p)
    {
        let _ = writeln!(f, "[{secs}] {msg}");
    }
}

/// Geometri kartu seksi halaman Pengaturan (fix27): header 44px,
/// tiap baris 60px, kartu 12px lebih tinggi dari isi, celah 12px ke
/// seksi berikut. Mengembalikan (y baris pertama, y seksi berikut).
/// SATU-SATUNYA sumber angka ini: `set_section` di draw.rs
/// memakainya, dan pemanggil lanjut ke seksi berikut lewat
/// `next_y` — jangan pernah menghitung sendiri
/// `y += 44.0 + N * 60.0 + 24.0` (fix21 menambah baris Bahasa,
/// set_section 7.0 -> 8.0, tapi satu situs hitungan ketinggalan
/// 7.0: PLAYBACK naik 60px lalu judulnya menumpuk deskripsi
/// baris Timeline seek).
pub fn section_geom(y: f32, rows: f32) -> (f32, f32) {
    (y + 44.0, y + 44.0 + rows * 60.0 + 24.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Dua monitor: kiri 1920x1080 di x negatif, utama 1920x1040 work.
    const MONS: [(i32, i32, i32, i32); 2] = [(-1920, 0, 0, 1040), (0, 0, 1920, 1040)];

    #[test]
    fn pertama_kali_center_di_fallback() {
        let p = resolve_window_placement(None, &MONS, MONS[1]);
        assert_eq!((p.w, p.h), (1180, 760));
        assert_eq!((p.x, p.y), ((1920 - 1180) / 2, (1040 - 760) / 2));
        assert!(!p.maximized);
    }

    #[test]
    fn rect_monitor_kiri_negatif_dipulihkan() {
        let s = WindowPlacement {
            x: -1500,
            y: 120,
            w: 1180,
            h: 760,
            maximized: false,
        };
        assert_eq!(resolve_window_placement(Some(s), &MONS, MONS[1]), s);
    }

    #[test]
    fn monitor_dicabut_center_utama_ukuran_ikut() {
        let s = WindowPlacement {
            x: -1500,
            y: 120,
            w: 1000,
            h: 700,
            maximized: true,
        };
        let p = resolve_window_placement(Some(s), &[MONS[1]], MONS[1]);
        assert_eq!((p.x, p.y, p.w, p.h), (460, 170, 1000, 700));
        assert!(p.maximized);
    }

    #[test]
    fn sebagian_keluar_dijepit_masuk_work_area() {
        let s = WindowPlacement {
            x: 1700,
            y: 900,
            w: 1180,
            h: 760,
            maximized: false,
        };
        let p = resolve_window_placement(Some(s), &MONS, MONS[1]);
        assert_eq!((p.x, p.y), (1920 - 1180, 1040 - 760));
    }

    #[test]
    fn ukuran_rusak_dijepit_min_dan_maks() {
        let kecil = WindowPlacement {
            x: 10,
            y: 10,
            w: 10,
            h: 10,
            maximized: false,
        };
        let p = resolve_window_placement(Some(kecil), &MONS, MONS[1]);
        assert_eq!((p.w, p.h), (WIN_MIN_W, WIN_MIN_H));
        let gede = WindowPlacement {
            x: 10,
            y: 10,
            w: 9999,
            h: 9999,
            maximized: false,
        };
        let p = resolve_window_placement(Some(gede), &MONS, MONS[1]);
        assert_eq!((p.x, p.y, p.w, p.h), (0, 0, 1920, 1040));
    }

    #[test]
    fn settings_lama_tanpa_window_tetap_kebaca() {
        let s: Settings = serde_json::from_str(
            r#"{"volume":0.5,"last_folder":null,"shuffle":false,"repeat":"Off","queue":[],"queue_index":0}"#,
        )
        .unwrap();
        assert_eq!(s.window, None);
        // Terjemahan lirik batch 32: settings lama = Mati +
        // Indonesia, bukan nyala sendiri.
        assert!(!s.lyric_translate);
        assert_eq!(s.lyric_translate_lang, "Indonesia");
        // v0.1.39: settings lama tanpa layout_hidden = tidak sembunyi.
        assert!(!s.layout_hidden);
        assert!(!s.layout_collapsed);
    }

    #[test]
    fn settings_baru_layout_hidden_kebaca() {
        let s: Settings = serde_json::from_str(
            r#"{"volume":0.5,"last_folder":null,"shuffle":false,"repeat":"Off","queue":[],"queue_index":0,"layout_hidden":true,"layout_collapsed":true}"#,
        )
        .unwrap();
        assert!(s.layout_hidden);
        assert!(s.layout_collapsed);
    }

    #[test]
    fn tampilan_list_card_persisten_dan_default_list() {
        // v0.1.46: detail_view = SATU pilihan Home + detail.
        // Settings lama tanpa field = List (0), bukan Card
        // diam-diam; nilai 1 kebaca + round-trip utuh.
        let lama: Settings = serde_json::from_str(
            r#"{"volume":0.5,"last_folder":null,"shuffle":false,"repeat":"Off","queue":[],"queue_index":0}"#,
        )
        .unwrap();
        assert_eq!(lama.detail_view, 0);
        let card: Settings = serde_json::from_str(
            r#"{"volume":0.5,"last_folder":null,"shuffle":false,"repeat":"Off","queue":[],"queue_index":0,"detail_view":1}"#,
        )
        .unwrap();
        assert_eq!(card.detail_view, 1);
        let back: Settings = serde_json::from_str(&serde_json::to_string(&card).unwrap()).unwrap();
        assert_eq!(back.detail_view, 1);
    }

    #[test]
    fn batch46_tidak_tertarik_mapping_autoplay_download_default() {
        // v0.1.46: settings lama tanpa field baru = kosong /
        // autoplay nyala (default APK) / tanpa unduhan; nilai
        // baru round-trip utuh, bukan hilang pas simpan.
        let lama: Settings = serde_json::from_str(
            r#"{"volume":0.5,"last_folder":null,"shuffle":false,"repeat":"Off","queue":[],"queue_index":0}"#,
        )
        .unwrap();
        assert!(lama.hidden_tracks.is_empty());
        assert!(lama.hidden_artists.is_empty());
        assert!(lama.lyric_mappings.is_empty());
        assert!(lama.autoplay, "autoplay default true seperti APK");
        assert!(lama.downloads.is_empty());
        assert_eq!(
            lama.crossfade_secs, 1.2,
            "crossfade default = perilaku lama 1.2 dtk"
        );
        // v0.1.55: settings lama tanpa queue_expanded = NP
        // normal (mati), bukan expand diam-diam; nilai baru
        // round-trip utuh.
        assert!(!lama.queue_expanded);
        let mut expand = lama.clone();
        expand.queue_expanded = true;
        let back: Settings =
            serde_json::from_str(&serde_json::to_string(&expand).unwrap()).unwrap();
        assert!(back.queue_expanded);
        // Batch 14: settings lama tanpa reduce_motion =
        // animasi tetap jalan (mati); nilai baru round-trip.
        assert!(!lama.reduce_motion);
        let mut rm = lama.clone();
        rm.reduce_motion = true;
        let back: Settings = serde_json::from_str(&serde_json::to_string(&rm).unwrap()).unwrap();
        assert!(back.reduce_motion);
        let mut baru = lama.clone();
        baru.hidden_tracks.push("yt:v1".into());
        baru.hidden_artists.push("Tulus".into());
        baru.lyric_mappings.insert("yt:v1".into(), 12345);
        baru.autoplay = false;
        let back: Settings = serde_json::from_str(&serde_json::to_string(&baru).unwrap()).unwrap();
        assert_eq!(back.hidden_tracks, vec!["yt:v1".to_string()]);
        assert_eq!(back.hidden_artists, vec!["Tulus".to_string()]);
        assert_eq!(back.lyric_mappings.get("yt:v1"), Some(&12345));
        assert!(!back.autoplay);
    }

    /// Regresi fix27: deskripsi baris terakhir sebuah seksi
    /// (teks y+30..y+50) tidak boleh bersentuhan dengan judul
    /// seksi berikut (teks y+12..y+40), dan harus tetap di dalam
    /// kartu seksi itu sendiri. Tabel baris = jumlah baris yang
    /// digambar tiap seksi di `draw_settings` (draw.rs).
    #[test]
    fn settings_sections_do_not_overlap() {
        let sections = [
            ("NOTIFICATIONS", 1.0f32),
            ("APPEARANCE", 8.0),
            ("PLAYBACK", 7.0),
            ("AUDIO QUALITY", 5.0),
            ("EQUALIZER", 1.0),
            ("CONTENT", 1.0),
            ("REKOMENDASI", 1.0),
            ("LYRICS", 8.0),
            ("WINDOWS", 3.0),
            ("STORAGE", 2.0),
            ("ACCOUNT", 3.0),
            ("ABOUT", 3.0),
        ];
        let mut y = 0.0;
        for (title, rows) in sections {
            let (row_y, next_y) = section_geom(y, rows);
            // Baris terakhir: label y+8..y+30, deskripsi y+30..y+50.
            let last_desc_bottom = row_y + (rows - 1.0) * 60.0 + 50.0;
            assert!(
                last_desc_bottom < next_y + 12.0,
                "{title}: deskripsi baris terakhir ({last_desc_bottom}) menumpuk judul seksi berikut (mulai {})",
                next_y + 12.0
            );
            assert!(
                last_desc_bottom < next_y - 12.0,
                "{title}: deskripsi baris terakhir ({last_desc_bottom}) keluar dari kartu (bawah {})",
                next_y - 12.0
            );
            y = next_y;
        }
        // APPEARANCE 8 baris (fix21): seksi berikut mulai di 548,
        // bukan 488 (angka 7.0 lama yang bikin PLAYBACK menumpuk
        // deskripsi Timeline seek: judul mulai 500 < 514).
        assert_eq!(section_geom(0.0, 8.0), (44.0, 548.0));
        assert_eq!(section_geom(0.0, 7.0), (44.0, 488.0));
    }
}
