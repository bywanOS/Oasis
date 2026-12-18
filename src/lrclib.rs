use crate::lrc::{parse_lrc, LyricLine};
use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct Lyrics {
    pub lines: Vec<LyricLine>,
    pub synced: bool,
    /// Provider yang berhasil memberi lirik ini ("LRCLIB", "Kugou",
    /// "Lokal", "lrc.red", "PaxSenix", "BetterLyrics") — ditampilkan
    /// jujur di panel lirik (batch 12 W2), bukan dikarang.
    pub provider: &'static str,
}

fn clean_title(t: &str) -> String {
    let mut s = t.to_string();
    for (a, b) in [('(', ')'), ('[', ']')] {
        while let (Some(i), Some(j)) = (s.find(a), s.find(b)) {
            if j > i {
                s.replace_range(i..=j, " ");
            } else {
                break;
            }
        }
    }
    for cut in [" feat.", " ft.", " featuring", " - official", " |"] {
        if let Some(i) = s.to_ascii_lowercase().find(cut) {
            s.truncate(i);
        }
    }
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn pick_synced(v: &Value) -> Option<Vec<LyricLine>> {
    let s = v.get("syncedLyrics")?.as_str()?;
    let lines = parse_lrc(s);
    if lines.is_empty() {
        None
    } else {
        Some(lines)
    }
}

/// LRCLIB: exact /api/get dulu, lalu /api/search pilih durasi terdekat,
/// terakhir lirik polos dengan timing merata (ditandai tidak sinkron).
/// `mapping_id` = id LRCLIB yang dipilih user lewat cari manual
/// (port APK v28): dipakai dulu lewat /api/get/{id}; gagal = jatuh
/// ke otomatis, bukan kosong diam-diam.
pub fn fetch_lyrics_mapped(
    title: &str,
    artist: &str,
    album: &str,
    duration: f64,
    mapping_id: Option<i64>,
) -> Option<Lyrics> {
    if let Some(id) = mapping_id {
        if let Some(l) = fetch_by_id(id) {
            return Some(l);
        }
    }
    fetch_lyrics(title, artist, album, duration)
}

/// Ambil lirik dari satu id LRCLIB (/api/get/{id}).
pub fn fetch_by_id(id: i64) -> Option<Lyrics> {
    let agent = crate::http_agent();
    let url = format!("https://lrclib.net/api/get/{id}");
    let mut resp = agent.get(&url).call().ok()?;
    let v = resp.body_mut().read_json::<Value>().ok()?;
    if let Some(lines) = pick_synced(&v) {
        return Some(Lyrics {
            lines,
            synced: true,
            provider: "LRCLIB",
        });
    }
    let dur = v.get("duration").and_then(|x| x.as_f64()).unwrap_or(0.0);
    v.get("plainLyrics")
        .and_then(|x| x.as_str())
        .filter(|p| !p.trim().is_empty())
        .map(|p| plain(p, dur))
}

/// Satu kandidat hasil cari manual LRCLIB (port APK v28).
/// `id` = id LRCLIB buat /api/get/{id}; `synced` = ada lirik
/// sinkron (tanpa itu kandidat tetap bisa dipilih, hasilnya
/// polos timing merata); `preview` = 2 baris pertama.
#[derive(Clone, Debug, PartialEq)]
pub struct LyricCandidate {
    pub id: i64,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration: f64,
    pub synced: bool,
    pub preview: String,
}

fn candidate_of(v: &Value) -> Option<LyricCandidate> {
    let id = v.get("id")?.as_i64()?;
    let title = v
        .get("trackName")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let artist = v
        .get("artistName")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let album = v
        .get("albumName")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let duration = v.get("duration").and_then(|x| x.as_f64()).unwrap_or(0.0);
    let synced = v
        .get("syncedLyrics")
        .and_then(|x| x.as_str())
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    let plain_text = v.get("plainLyrics").and_then(|x| x.as_str()).unwrap_or("");
    let synced_text = v.get("syncedLyrics").and_then(|x| x.as_str()).unwrap_or("");
    let src = if !synced_text.trim().is_empty() {
        synced_text
    } else {
        plain_text
    };
    let preview = src
        .lines()
        .map(|l| {
            let l = l.trim();
            // Buang tag waktu [mm:ss.xx] di depan baris sinkron.
            match l.find(']') {
                Some(i) if l.starts_with('[') => l[i + 1..].trim().to_string(),
                _ => l.to_string(),
            }
        })
        .filter(|l| !l.is_empty())
        .take(2)
        .collect::<Vec<_>>()
        .join(" / ");
    Some(LyricCandidate {
        id,
        title,
        artist,
        album,
        duration,
        synced,
        preview,
    })
}

/// Cari kandidat lirik manual di LRCLIB (/api/search).
/// Diurutkan: sinkron dulu, lalu durasi terdekat dengan lagu.
/// Maks 8 kandidat; kosong = tidak ada yang cocok (bukan error
/// palsu — pemanggil menampilkan "tidak ketemu" jujur).
pub fn search_candidates(title: &str, artist: &str, duration: f64) -> Vec<LyricCandidate> {
    let agent = crate::http_agent();
    let t = clean_title(title);
    let a = artist
        .split(',')
        .next()
        .unwrap_or(artist)
        .trim()
        .to_string();
    let q = crate::urlencode(&format!("{t} {a}"));
    let url = format!("https://lrclib.net/api/search?q={q}");
    let Ok(mut resp) = agent.get(&url).call() else {
        return Vec::new();
    };
    let Ok(arr) = resp.body_mut().read_json::<Value>() else {
        return Vec::new();
    };
    let Some(items) = arr.as_array() else {
        return Vec::new();
    };
    let mut out: Vec<LyricCandidate> = items.iter().filter_map(candidate_of).collect();
    out.sort_by(|x, y| {
        y.synced.cmp(&x.synced).then_with(|| {
            let dx = if duration > 0.0 {
                (x.duration - duration).abs()
            } else {
                0.0
            };
            let dy = if duration > 0.0 {
                (y.duration - duration).abs()
            } else {
                0.0
            };
            dx.partial_cmp(&dy).unwrap_or(std::cmp::Ordering::Equal)
        })
    });
    out.truncate(8);
    out
}
pub fn fetch_lyrics(title: &str, artist: &str, album: &str, duration: f64) -> Option<Lyrics> {
    let agent = crate::http_agent();
    let t = clean_title(title);
    let a = artist
        .split(',')
        .next()
        .unwrap_or(artist)
        .trim()
        .to_string();
    if duration > 5.0 {
        let url = format!(
            "https://lrclib.net/api/get?track_name={}&artist_name={}&album_name={}&duration={}",
            crate::urlencode(&t),
            crate::urlencode(&a),
            crate::urlencode(album),
            duration.round() as i64
        );
        if let Ok(mut resp) = agent.get(&url).call() {
            if let Ok(v) = resp.body_mut().read_json::<Value>() {
                if let Some(lines) = pick_synced(&v) {
                    return Some(Lyrics {
                        lines,
                        synced: true,
                        provider: "LRCLIB",
                    });
                }
                if let Some(p) = v.get("plainLyrics").and_then(|x| x.as_str()) {
                    return Some(plain(p, duration));
                }
            }
        }
    }
    let q = crate::urlencode(&format!("{t} {a}"));
    let url = format!("https://lrclib.net/api/search?q={q}");
    let mut resp = agent.get(&url).call().ok()?;
    let arr = resp.body_mut().read_json::<Value>().ok()?;
    let items = arr.as_array()?;
    let mut best: Option<(f64, Vec<LyricLine>)> = None;
    for it in items.iter().take(12) {
        if let Some(lines) = pick_synced(it) {
            let d = it.get("duration").and_then(|x| x.as_f64()).unwrap_or(0.0);
            let diff = if duration > 0.0 {
                (d - duration).abs()
            } else {
                0.0
            };
            if best.as_ref().map(|(bd, _)| diff < *bd).unwrap_or(true) {
                best = Some((diff, lines));
            }
        }
    }
    if let Some((_, lines)) = best {
        return Some(Lyrics {
            lines,
            synced: true,
            provider: "LRCLIB",
        });
    }
    for it in items.iter().take(5) {
        if let Some(p) = it.get("plainLyrics").and_then(|x| x.as_str()) {
            if !p.trim().is_empty() {
                return Some(plain(p, duration));
            }
        }
    }
    None
}

fn plain(text: &str, duration: f64) -> Lyrics {
    Lyrics {
        lines: crate::lrc::plain_lyrics(text, duration),
        synced: false,
        provider: "LRCLIB",
    }
}
