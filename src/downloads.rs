//! Download offline (port APK v26): unduh lagu ke file lokal,
//! verifikasi utuh, kartu Downloaded di Library, putar offline
//! dari file. Murni logika + I/O file; pemutaran memakai jalur
//! file lokal yang sudah ada (engine PlayLocal), jadi tidak ada
//! decoder baru di sini.
//!
//! Verifikasi utuh = ukuran file hasil sama dengan
//! Content-Length yang dikirim server (kalau server mengirimnya)
//! DAN file tidak kosong DAN minimal 64 KiB (stream audio
//! YouTube paling pendek pun jauh di atas itu — file 0 byte /
//! potongan HTML error pasti ketangkap). File yang gagal
//! verifikasi DIHAPUS, bukan disimpan setengah jalan.

use crate::model::Track;
use serde::{Deserialize, Serialize};
use sha2::Digest;
use std::io::Read;
use std::path::PathBuf;

/// Satu lagu yang sudah diunduh utuh. `path` = file audio di
/// folder unduhan; `bytes` = ukuran terverifikasi; `sha256`
/// opsional (diisi kalau pengunduh menghitungnya).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DownloadedTrack {
    pub video_id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_sec: f64,
    pub cover_url: Option<String>,
    pub path: String,
    pub bytes: u64,
    #[serde(default)]
    pub sha256: String,
}

impl DownloadedTrack {
    pub fn as_track(&self) -> Track {
        Track {
            title: self.title.clone(),
            artist: self.artist.clone(),
            album: self.album.clone(),
            duration_sec: self.duration_sec,
            cover_url: self.cover_url.clone(),
            source: crate::model::Source::Local {
                path: self.path.clone(),
            },
        }
    }
}

/// Folder unduhan: %APPDATA%\Oasis\downloads (Windows),
/// ~/.config/oasis/downloads (lainnya). Satu folder dengan
/// settings, jadi ikut pindah saat migrasi folder.
pub fn downloads_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join("Oasis").join("downloads");
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home)
        .join(".config")
        .join("oasis")
        .join("downloads")
}

/// Nama file aman dari video_id + judul (tanpa karakter
/// yang dilarang Windows). video_id dulu supaya unik walau
/// judul sama.
pub fn file_name_for(video_id: &str, title: &str) -> String {
    let safe: String = title
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let short: String = safe.chars().take(60).collect();
    let short = short.trim();
    if short.is_empty() {
        format!("{video_id}.m4a")
    } else {
        format!("{video_id} - {short}.m4a")
    }
}

/// Cek file di disk masih utuh: ada, tidak kosong, ukuran
/// sama dengan yang tercatat. Dipakai sebelum memutar offline
/// (file bisa dihapus user dari Explorer).
pub fn verify_on_disk(rec: &DownloadedTrack) -> bool {
    let p = PathBuf::from(&rec.path);
    match std::fs::metadata(&p) {
        Ok(m) => m.is_file() && m.len() == rec.bytes && m.len() >= 64 * 1024,
        Err(_) => false,
    }
}

/// Verifikasi ukuran hasil unduh terhadap Content-Length.
/// None (server tidak mengirim) = lolos kalau tidak kosong
/// dan >= 64 KiB; Some(n) = wajib sama persis.
pub fn verify_size(got: u64, expected: Option<u64>) -> Result<(), String> {
    if got < 64 * 1024 {
        return Err(format!("unduhan cuma {got} byte, kemungkinan gagal"));
    }
    if let Some(exp) = expected {
        if got != exp {
            return Err(format!("unduhan tidak utuh: dapat {got} dari {exp} byte"));
        }
    }
    Ok(())
}

/// Unduh satu stream URL ke folder unduhan (blokir, jalan di
/// worker thread pemanggil). Tulis ke file `.part` dulu, lalu
/// verifikasi, lalu rename atomik ke nama akhir. Gagal di
/// titik mana pun = file `.part` dihapus + Err jujur.
pub fn download_track(track: &Track, stream_url: &str) -> Result<DownloadedTrack, String> {
    let video_id = match &track.source {
        crate::model::Source::YouTube { video_id } => video_id.clone(),
        crate::model::Source::Local { .. } => {
            return Err("lagu lokal sudah ada di perangkat, tidak perlu diunduh".into())
        }
    };
    let dir = downloads_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("folder unduhan tidak bisa dibuat: {e}"))?;
    let name = file_name_for(&video_id, &track.title);
    let dest = dir.join(&name);
    if dest.exists() {
        if let Ok(m) = std::fs::metadata(&dest) {
            if m.len() >= 64 * 1024 {
                return Ok(DownloadedTrack {
                    video_id,
                    title: track.title.clone(),
                    artist: track.artist.clone(),
                    album: track.album.clone(),
                    duration_sec: track.duration_sec,
                    cover_url: track.cover_url.clone(),
                    path: dest.to_string_lossy().into_owned(),
                    bytes: m.len(),
                    sha256: String::new(),
                });
            }
        }
    }
    let part = dir.join(format!("{name}.part"));
    let agent = crate::http_agent();
    let mut resp = agent
        .get(stream_url)
        .call()
        .map_err(|e| format!("unduhan gagal dimulai: {e}"))?;
    let expected = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok());
    let mut body = resp.body_mut().as_reader();
    let mut buf = [0u8; 65536];
    let mut file = std::fs::File::create(&part)
        .map_err(|e| format!("file unduhan tidak bisa ditulis: {e}"))?;
    let mut got: u64 = 0;
    let mut hasher = <sha2::Sha256 as sha2::Digest>::new();
    use std::io::Write;
    loop {
        match body.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                hasher.update(&buf[..n]);
                file.write_all(&buf[..n])
                    .map_err(|e| format!("gagal menulis unduhan: {e}"))?;
                got += n as u64;
            }
            Err(e) => {
                let _ = std::fs::remove_file(&part);
                return Err(format!("unduhan putus di {got} byte: {e}"));
            }
        }
    }
    drop(file);
    if let Err(e) = verify_size(got, expected) {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    std::fs::rename(&part, &dest).map_err(|e| format!("gagal menyelesaikan unduhan: {e}"))?;
    let hash = format!("{:x}", hasher.finalize());
    Ok(DownloadedTrack {
        video_id,
        title: track.title.clone(),
        artist: track.artist.clone(),
        album: track.album.clone(),
        duration_sec: track.duration_sec,
        cover_url: track.cover_url.clone(),
        path: dest.to_string_lossy().into_owned(),
        bytes: got,
        sha256: hash,
    })
}

/// Hapus semua file unduhan + kembalikan 0 catatan.
/// File yang sudah tidak ada dilewati (bukan error).
pub fn clear_downloads(records: &[DownloadedTrack]) -> usize {
    let mut n = 0;
    for r in records {
        if std::fs::remove_file(&r.path).is_ok() {
            n += 1;
        }
    }
    n
}

/// Ukuran total folder unduhan (byte), dari catatan saja
/// (tidak scan disk — murah, cukup buat label Settings).
pub fn total_bytes(records: &[DownloadedTrack]) -> u64 {
    records.iter().map(|r| r.bytes).sum()
}

pub fn fmt_bytes(n: u64) -> String {
    if n >= 1_048_576 {
        format!("{:.1} MB", n as f64 / 1_048_576.0)
    } else if n >= 1024 {
        format!("{:.0} KB", n as f64 / 1024.0)
    } else {
        format!("{n} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nama_file_aman_dan_unik_per_video() {
        assert_eq!(
            file_name_for("abc123", "Tulus / Hati-Hati: di Jalan?"),
            "abc123 - Tulus _ Hati-Hati_ di Jalan_.m4a"
        );
        assert_eq!(file_name_for("abc123", ""), "abc123.m4a");
        assert_ne!(file_name_for("a", "Sama"), file_name_for("b", "Sama"));
    }

    #[test]
    fn verify_size_menolak_kecil_dan_tidak_utuh() {
        assert!(verify_size(100, None).is_err(), "100 byte pasti bukan lagu");
        assert!(verify_size(65_536, None).is_ok());
        assert!(verify_size(100_000, Some(100_000)).is_ok());
        assert!(verify_size(99_999, Some(100_000)).is_err());
    }

    #[test]
    fn verify_on_disk_memerlukan_file_utuh() {
        let dir = std::env::temp_dir().join("oasis-dl-test");
        let _ = std::fs::create_dir_all(&dir);
        let p = dir.join("x.m4a");
        std::fs::write(&p, vec![0u8; 70_000]).unwrap();
        let rec = DownloadedTrack {
            video_id: "v".into(),
            title: "T".into(),
            artist: "A".into(),
            album: String::new(),
            duration_sec: 100.0,
            cover_url: None,
            path: p.to_string_lossy().into_owned(),
            bytes: 70_000,
            sha256: String::new(),
        };
        assert!(verify_on_disk(&rec));
        let mut rusak = rec.clone();
        rusak.bytes = 70_001;
        assert!(!verify_on_disk(&rusak), "ukuran tercatat beda = tidak utuh");
        let _ = std::fs::remove_file(&p);
        assert!(!verify_on_disk(&rec), "file hilang = tidak bisa offline");
    }

    #[test]
    fn fmt_bytes_dan_total() {
        assert_eq!(fmt_bytes(500), "500 B");
        assert_eq!(fmt_bytes(2048), "2 KB");
        assert_eq!(fmt_bytes(2_097_152), "2.0 MB");
        assert_eq!(total_bytes(&[]), 0);
    }
}
