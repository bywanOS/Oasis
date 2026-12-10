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
        }
    }
}

pub fn settings_path() -> PathBuf {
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

pub fn load() -> Settings {
    let p = settings_path();
    std::fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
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

/// Error lengkap ditulis ke AppData\\MusicPlayerBywan\\error.log supaya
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
