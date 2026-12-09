use crate::lrc::{parse_lrc, LyricLine};
use serde_json::Value;

#[derive(Clone, Debug)]
pub struct Lyrics {
    pub lines: Vec<LyricLine>,
    pub synced: bool,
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
pub fn fetch_lyrics(title: &str, artist: &str, album: &str, duration: f64) -> Option<Lyrics> {
    let agent = crate::http_agent();
    let t = clean_title(title);
    let a = artist.split(',').next().unwrap_or(artist).trim().to_string();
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
                    return Some(Lyrics { lines, synced: true });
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
            let diff = if duration > 0.0 { (d - duration).abs() } else { 0.0 };
            if best.as_ref().map(|(bd, _)| diff < *bd).unwrap_or(true) {
                best = Some((diff, lines));
            }
        }
    }
    if let Some((_, lines)) = best {
        return Some(Lyrics { lines, synced: true });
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
    let raw: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let step = if duration > 10.0 && !raw.is_empty() {
        duration / raw.len() as f64
    } else {
        4.0
    };
    Lyrics {
        lines: raw
            .iter()
            .enumerate()
            .map(|(i, l)| LyricLine {
                at: i as f64 * step,
                text: l.trim().to_string(),
            })
            .collect(),
        synced: false,
    }
}
