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
}

fn def_rail() -> f32 { 176.0 }
fn def_now() -> f32 { 272.0 }
fn def_card() -> f32 { 1.0 }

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
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&p) {
        let _ = writeln!(f, "[{secs}] {msg}");
    }
}
