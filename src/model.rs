use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Source {
    Local { path: String },
    YouTube { video_id: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_sec: f64,
    pub cover_url: Option<String>,
    pub source: Source,
}

impl Track {
    pub fn key(&self) -> String {
        match &self.source {
            Source::Local { path } => format!("local:{path}"),
            Source::YouTube { video_id } => format!("yt:{video_id}"),
        }
    }
    pub fn is_local(&self) -> bool {
        matches!(self.source, Source::Local { .. })
    }
}

/// Playlist lokal buatan user, tersimpan di settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Playlist {
    pub name: String,
    pub tracks: Vec<Track>,
}

impl Playlist {
    pub fn new(name: String) -> Self {
        Self {
            name,
            tracks: Vec::new(),
        }
    }
    /// Tambah lagu; duplikat (key sama) tidak dimasukkan dua kali.
    pub fn add(&mut self, track: Track) -> bool {
        if self.tracks.iter().any(|t| t.key() == track.key()) {
            return false;
        }
        self.tracks.push(track);
        true
    }
    pub fn remove(&mut self, idx: usize) -> bool {
        if idx < self.tracks.len() {
            self.tracks.remove(idx);
            true
        } else {
            false
        }
    }
    /// Pindah lagu playlist lokal dari `from` ke `to` (drag
    /// 6-titik, port APK v27). Di luar jangkauan / sama =
    /// tidak berubah.
    pub fn move_track(&mut self, from: usize, to: usize) -> bool {
        let n = self.tracks.len();
        if from >= n || to >= n || from == to {
            return false;
        }
        let t = self.tracks.remove(from);
        self.tracks.insert(to, t);
        true
    }
}

/// Kartu playlist rekomendasi dari Home YouTube Music.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaylistCard {
    pub title: String,
    pub subtitle: String,
    pub browse_id: String,
    pub cover_url: Option<String>,
}

impl PlaylistCard {
    pub fn key(&self) -> String {
        format!("pl:{}", self.browse_id)
    }
}

/// Satu seksi Home: judul + lagu dan/atau kartu playlist.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HomeSection {
    pub title: String,
    pub songs: Vec<Track>,
    pub playlists: Vec<PlaylistCard>,
}
