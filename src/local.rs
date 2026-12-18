use crate::model::{Source, Track};
use std::path::{Path, PathBuf};

// Opus TIDAK masuk daftar: decoder symphonia tidak punya codec opus,
// file .opus yang ter-scan cuma akan gagal diputar (jujur, bukan pajangan).
pub const AUDIO_EXTS: [&str; 7] = ["mp3", "flac", "ogg", "wav", "m4a", "aac", "oga"];

pub fn is_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| AUDIO_EXTS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// Scan rekursif folder, urut nama file. Metadata dibaca lofty;
/// file rusak/tanpa tag tetap masuk pakai nama file (jujur, tidak dibuang diam-diam).
pub fn scan_folder(root: &Path) -> Vec<Track> {
    let mut files: Vec<PathBuf> = Vec::new();
    collect(root, &mut files, 0);
    files.sort();
    files.iter().map(|p| track_from_file(p)).collect()
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    if depth > 8 || out.len() > 5000 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect(&p, out, depth + 1);
        } else if is_audio(&p) {
            out.push(p);
        }
    }
}

pub fn track_from_file(path: &Path) -> Track {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Tanpa judul".into());
    let mut t = Track {
        title: stem,
        artist: String::new(),
        album: String::new(),
        duration_sec: 0.0,
        cover_url: None,
        source: Source::Local {
            path: path.to_string_lossy().into_owned(),
        },
    };
    if let Ok(tagged) = lofty::read_from_path(path) {
        use lofty::file::{AudioFile, TaggedFileExt};
        use lofty::tag::Accessor;
        t.duration_sec = tagged.properties().duration().as_secs_f64();
        if let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) {
            if let Some(v) = tag.title() {
                if !v.trim().is_empty() {
                    t.title = v.into_owned();
                }
            }
            if let Some(v) = tag.artist() {
                t.artist = v.into_owned();
            }
            if let Some(v) = tag.album() {
                t.album = v.into_owned();
            }
        }
    }
    t
}

/// Cover tertanam file lokal (bytes gambar), None kalau tidak ada.
pub fn embedded_cover(path: &Path) -> Option<Vec<u8>> {
    use lofty::file::TaggedFileExt;
    let tagged = lofty::read_from_path(path).ok()?;
    let tag = tagged.primary_tag().or_else(|| tagged.first_tag())?;
    let pic = tag.pictures().first()?;
    Some(pic.data().to_vec())
}
