//! Cache thumbnail artis per nama (fix batch 5 item 2).
//! Satu nama = satu resolve search (B1) / halaman artis (B2)
//! — tanpa cache, tiap Home load = 8 nama x 1-2 panggilan
//! Innertube. Cache DISK (`artist-thumbs.json` di samping
//! settings.json, pola `wave-cache.json` peaks.rs) + memori
//! di App — jadi sesi berikut lingkaran langsung berfoto
//! tanpa fetch ulang. Kunci = nama lowercase; nilai
//! `cover_url` None = server tidak kirim foto (browseId
//! tetap kesimpan, jangan resolve ulang tiap sesi).
//! Kegagalan jaringan TIDAK di-cache (bisa dicoba lagi
//! sesi berikut); nama gagal sesi ini ditandai dead di
//! App supaya tidak dihantam tiap frame.
//! Cap 32 entri (maks 8 artis tampil, sisanya riwayat).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Entri cache maksimum (pola translate.rs: LRU 24; di sini
/// 32 karena nama artis berganti ikut lagu yang didengar).
pub const CACHE_MAX: usize = 32;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArtistThumbEntry {
    pub key: String,
    pub browse_id: String,
    pub cover_url: Option<String>,
}

/// File cache di samping settings.json (%APPDATA%\Oasis),
/// pola lyric-translations.json (translate.rs) + wave-cache.
pub fn cache_path() -> PathBuf {
    crate::settings::settings_path().with_file_name("artist-thumbs.json")
}

/// Kunci cache: nama artis lowercase (cocok dengan
/// `home_artists` yang casing-nya ikut lagu).
pub fn key_of(name: &str) -> String {
    name.trim().to_lowercase()
}

pub fn load_entries_at(path: &Path) -> Vec<ArtistThumbEntry> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_entries_at(path: &Path, entries: &[ArtistThumbEntry]) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(json) = serde_json::to_string(entries) {
        let _ = std::fs::write(path, json);
    }
}

pub fn cached_at(path: &Path, name: &str) -> Option<ArtistThumbEntry> {
    let key = key_of(name);
    load_entries_at(path).into_iter().find(|e| e.key == key)
}

pub fn cache_at(path: &Path, name: &str, browse_id: &str, cover_url: Option<String>) {
    let key = key_of(name);
    let mut entries = load_entries_at(path);
    entries.retain(|e| e.key != key);
    entries.push(ArtistThumbEntry {
        key,
        browse_id: browse_id.to_string(),
        cover_url,
    });
    while entries.len() > CACHE_MAX {
        entries.remove(0);
    }
    save_entries_at(path, &entries);
}

pub fn cached(name: &str) -> Option<ArtistThumbEntry> {
    cached_at(&cache_path(), name)
}

pub fn cache(name: &str, browse_id: &str, cover_url: Option<String>) {
    cache_at(&cache_path(), name, browse_id, cover_url);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_path(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("oasis-artist-thumbs-test-{tag}.json"))
    }

    #[test]
    fn cache_miss_lalu_hit_dan_tanpa_foto() {
        let p = tmp_path("miss-hit");
        let _ = std::fs::remove_file(&p);
        assert!(cached_at(&p, "Tulus").is_none());
        cache_at(&p, "Tulus", "UCtulus1", Some("https://x/tulus=w120-h120-l90-rj".into()));
        let hit = cached_at(&p, "tulus").expect("hit case-insensitive");
        assert_eq!(hit.browse_id, "UCtulus1");
        assert_eq!(
            hit.cover_url.as_deref(),
            Some("https://x/tulus=w120-h120-l90-rj")
        );
        // Tanpa foto: browseId tetap kesimpan, cover None.
        cache_at(&p, "Tanpa Foto", "UCnofoto1", None);
        let hit2 = cached_at(&p, "TANPA FOTO").expect("hit tanpa foto");
        assert_eq!(hit2.browse_id, "UCnofoto1");
        assert!(hit2.cover_url.is_none());
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn cache_timbang_ulang_dan_cap_32() {
        let p = tmp_path("cap");
        let _ = std::fs::remove_file(&p);
        cache_at(&p, "Tulus", "UCtulus1", Some("https://x/lama".into()));
        cache_at(&p, "Tulus", "UCtulus1", Some("https://x/baru".into()));
        assert_eq!(load_entries_at(&p).len(), 1, "timbang = 1 entri");
        assert_eq!(
            cached_at(&p, "Tulus").unwrap().cover_url.as_deref(),
            Some("https://x/baru")
        );
        for i in 0..40 {
            cache_at(&p, &format!("Artis{i:02}"), "UCx", None);
        }
        assert_eq!(load_entries_at(&p).len(), CACHE_MAX);
        assert!(
            cached_at(&p, "Tulus").is_none(),
            "entri tertua terbuang pas cap"
        );
        let _ = std::fs::remove_file(&p);
    }
}
