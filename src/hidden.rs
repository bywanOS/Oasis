//! "Tidak tertarik" (port APK v21): sembunyikan lagu / artis
//! dari permukaan Home saja (hero, quick picks, seksi Home).
//! Search, Library, dan halaman artis tetap menampilkan.
//! Persisten di settings.json; batalkan di Settings >
//! Rekomendasi. Murni logika, dites unit.

use crate::model::Track;

/// Lagu disembunyikan kalau key-nya ada di daftar, atau
/// artisnya (nama persis, case-insensitive) ada di daftar
/// artis. Artis dipisah koma di Track.artist ("A, B"):
/// sembunyi kalau SALAH SATU artisnya disembunyikan.
pub fn is_hidden(track: &Track, hidden_tracks: &[String], hidden_artists: &[String]) -> bool {
    if hidden_tracks.iter().any(|k| k == &track.key()) {
        return true;
    }
    if hidden_artists.is_empty() {
        return false;
    }
    let lowered: Vec<String> = hidden_artists.iter().map(|a| a.to_lowercase()).collect();
    track
        .artist
        .split(',')
        .map(|a| a.trim().to_lowercase())
        .any(|a| lowered.iter().any(|h| h == &a))
}

/// Saring satu daftar Home; kembalikan (tampil, disembunyikan).
pub fn filter_home<'a>(
    tracks: &'a [Track],
    hidden_tracks: &[String],
    hidden_artists: &[String],
) -> (Vec<&'a Track>, usize) {
    let mut shown = Vec::new();
    let mut hidden = 0usize;
    for t in tracks {
        if is_hidden(t, hidden_tracks, hidden_artists) {
            hidden += 1;
        } else {
            shown.push(t);
        }
    }
    (shown, hidden)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Source;

    fn track(title: &str, artist: &str, vid: &str) -> Track {
        Track {
            title: title.into(),
            artist: artist.into(),
            album: String::new(),
            duration_sec: 100.0,
            cover_url: None,
            source: Source::YouTube {
                video_id: vid.into(),
            },
        }
    }

    #[test]
    fn sembunyi_per_lagu_dan_per_artis() {
        let a = track("Lagu A", "Tulus", "v1");
        let b = track("Lagu B", "Tulus, Raisa", "v2");
        let c = track("Lagu C", "Raisa", "v3");
        assert!(is_hidden(&a, &["yt:v1".to_string()], &[]));
        assert!(!is_hidden(&c, &["yt:v1".to_string()], &[]));
        assert!(is_hidden(&a, &[], &["tulus".to_string()]));
        assert!(
            is_hidden(&b, &[], &["RAISA".to_string()]),
            "artis kedua ikut kesembunyi"
        );
        assert!(!is_hidden(&c, &[], &["tulus".to_string()]));
    }

    #[test]
    fn filter_home_menghitung_yang_disembunyikan() {
        let ts = vec![track("A", "Tulus", "v1"), track("B", "Raisa", "v2")];
        let (shown, hidden) = filter_home(&ts, &["yt:v1".to_string()], &[]);
        assert_eq!(shown.len(), 1);
        assert_eq!(hidden, 1);
        assert_eq!(shown[0].title, "B");
    }
}
