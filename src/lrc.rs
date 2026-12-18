#[derive(Clone, Debug, PartialEq)]
pub struct LyricLine {
    pub at: f64,
    pub text: String,
}

/// Parse LRC: tag [mm:ss.xx] berurutan di awal baris, multi-tag diduplikasi.
/// Tag metadata ([ar:...], [offset:...]) dilewati, offset diterapkan.
pub fn parse_lrc(src: &str) -> Vec<LyricLine> {
    let mut offset = 0f64;
    let mut out: Vec<LyricLine> = Vec::new();
    for raw in src.lines() {
        let mut rest = raw.trim();
        let mut times: Vec<f64> = Vec::new();
        while rest.starts_with('[') {
            let Some(end) = rest.find(']') else { break };
            let tag = &rest[1..end];
            if let Some(v) = tag.strip_prefix("offset:") {
                if let Ok(ms) = v.trim().parse::<f64>() {
                    offset = ms / 1000.0;
                }
            } else if let Some(t) = parse_tag_time(tag) {
                times.push(t);
            }
            rest = rest[end + 1..].trim_start();
        }
        if times.is_empty() {
            continue;
        }
        for t in times {
            out.push(LyricLine {
                at: t,
                text: rest.trim().to_string(),
            });
        }
    }
    for l in &mut out {
        l.at = (l.at + offset).max(0.0);
    }
    out.sort_by(|a, b| a.at.partial_cmp(&b.at).unwrap_or(std::cmp::Ordering::Equal));
    out
}

fn parse_tag_time(tag: &str) -> Option<f64> {
    let (m, s) = tag.split_once(':')?;
    let mins: f64 = m.trim().parse().ok()?;
    let secs: f64 = s.trim().replace(',', ".").parse().ok()?;
    if mins < 0.0 || secs < 0.0 || secs >= 60.0 {
        return None;
    }
    Some(mins * 60.0 + secs)
}

/// Lirik polos (tanpa timing) jadi baris-baris dengan timing merata
/// sepanjang durasi lagu — dipakai semua provider yang hanya
/// mengembalikan teks polos (LRCLIB plainLyrics, tag USLT, dll).
/// `synced` di `Lyrics` pemanggil tetap false: ini BUKAN sinkron.
pub fn plain_lyrics(text: &str, duration: f64) -> Vec<LyricLine> {
    let raw: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let step = if duration > 10.0 && !raw.is_empty() {
        duration / raw.len() as f64
    } else {
        4.0
    };
    raw.iter()
        .enumerate()
        .map(|(i, l)| LyricLine {
            at: i as f64 * step,
            text: l.trim().to_string(),
        })
        .collect()
}

/// Cari baris lirik yang mengandung query (case-insensitive,
/// query kosong = tidak ada hasil). Dipakai search di panel lirik
/// (Mr Wan 17:58 WIB): highlight semua hasil, lompat antar hasil.
pub fn find_matches(lines: &[LyricLine], query: &str) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.text.to_lowercase().contains(&q))
        .map(|(i, _)| i)
        .collect()
}

/// Indeks baris aktif pada posisi detik; None sebelum baris pertama.
pub fn active_line(lines: &[LyricLine], pos: f64) -> Option<usize> {
    if lines.is_empty() || pos < lines[0].at {
        return None;
    }
    let mut lo = 0usize;
    let mut hi = lines.len() - 1;
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if lines[mid].at <= pos {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    Some(lo)
}
