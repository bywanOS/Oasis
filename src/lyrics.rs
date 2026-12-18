//! Engine lirik tambahan di atas LRCLIB (`src/lrclib.rs`).
//!
//! Urutan fallback (lihat `fetch_lyrics_mapped`):
//! 1. Lokal — file `.lrc` sidecar di samping file lagu, lalu lirik
//!    tertanam di tag file (USLT / frame lirik, dibaca lofty). Hanya
//!    untuk lagu lokal; selalu didahulukan karena itu lirik pilihan
//!    user sendiri, bukan tebakan server.
//! 2. LRCLIB — engine online utama, perilaku lama dipertahankan:
//!    kalau LRCLIB mengembalikan lirik sinkron, itu yang dipakai,
//!    provider berikut tidak dipanggil.
//! 3. Kugou — search + lirik KRC, tanpa API key.
//! 4. lrc.red (batch 12 W2, terverifikasi live 2026-12-18):
//!    search.json -> ISRC -> /s/{isrc}.lrc, cadangan .ttml.
//!    Tanpa API key. `.lrc`-nya enhanced (tag kata `<mm:ss.xx>`
//!    di dalam baris) — dibersihkan dulu sebelum parse.
//! 5. PaxSenix (batch 12 W2, terverifikasi live 2026-12-18):
//!    iTunes Search (tanpa key) -> Apple track id ->
//!    /apple-music/lyrics?id=, field `lrc` siap parse. Kadang
//!    503 "service busy" — dicoba sekali lagi, gagal = lanjut.
//! 6. BetterLyrics (batch 12 W2, terverifikasi SEBAGIAN
//!    2026-12-18): /getLyrics mengembalikan TTML, tapi TANPA API
//!    key hanya cache HIT yang dilayani — query belum di-cache
//!    dijawab 401 "API key required". Tetap dipakai sebagai
//!    fallback terakhir (lagu populer sering HIT), 401 = lanjut,
//!    bukan error fatal. API key butuh ACC/daftar terpisah.
//!
//! Aturan pemilihan: lirik sinkron pertama yang ketemu menang.
//! Kalau semua provider hanya mengembalikan teks polos, dipakai
//! polos dari provider paling awal (lokal > LRCLIB > Kugou > ...).
//! Provider yang gagal (timeout, HTTP error, respons tidak bisa
//! diparse) = lanjut ke provider berikut, bukan crash; kegagalan
//! jaringan dicatat ke `error.log` lewat `settings::log_error`.
//!
//! BiniLyrics TIDAK dimasukkan (terverifikasi live 2026-12-18):
//! `lyrics-api.binimum.org/getLyrics` menjawab 307 redirect ke
//! `lrc.red/api/v1` — datanya sama persis dengan lrc.red, bukan
//! sumber independen. Menambahkannya cuma menduplikasi lrc.red.
//!
//! Provider yang DIPROBE 2026-12-16 tapi TIDAK diimplementasikan
//! (jujur, jangan diklaim ada):
//! - NetEase Cloud Music: endpoint lirik by-id jalan, tapi search
//!   `/api/search/get/web` mengembalikan `result` terenkripsi
//!   (weapi AES, kunci per-request via RSA — tidak bisa dibuka
//!   tanpa implementasi enkripsi penuh; 3 hipotesis kunci AES
//!   yang dites via openssl semuanya gagal) dan `/api/search/pc`
//!   mengembalikan anti-bot `code -462` (verifikasi binding HP).
//!   Tanpa search, id lagu tidak bisa ditemukan.
//! - QQ Music: search `c.y.qq.com` dan `u.y.qq.com/musicu.fcg`
//!   mengembalikan `code 0` tapi daftar lagu KOSONG dari VM
//!   (kemungkinan butuh cookie/login sekarang).
//! - Kuwo: search jalan, tapi endpoint lirik
//!   `m.kuwo.cn/newh5/singles/songinfoandlrc` mengembalikan
//!   `status 301 "音乐查询失败"` untuk semua id yang dites.
//! - Baidu/Taihe: search suggestion kosong, endpoint lirik
//!   butuh id yang tidak bisa ditemukan.
//! - Genius / Musixmatch: butuh API key (berbayar) — ditolak
//!   sesuai instruksi, jangan ditambah tanpa ACC Mr Wan.

use crate::lrc::{parse_lrc, plain_lyrics, LyricLine};
use crate::lrclib::Lyrics;
use serde_json::Value;
use std::path::Path;

// ---------------------------------------------------------------------------
// Aturan pemilihan (murni, dites unit)
// ---------------------------------------------------------------------------

/// Pilih dari hasil tiap provider sesuai urutan: sinkron pertama
/// menang; kalau tidak ada yang sinkron, polos pertama menang.
pub fn pick_best(results: Vec<Option<Lyrics>>) -> Option<Lyrics> {
    let mut first_plain: Option<Lyrics> = None;
    for r in results.into_iter().flatten() {
        if r.synced {
            return Some(r);
        }
        if first_plain.is_none() {
            first_plain = Some(r);
        }
    }
    first_plain
}

// ---------------------------------------------------------------------------
// Orkestrasi
// ---------------------------------------------------------------------------

/// Hasil satu provider dalam rantai fallback — dipakai layar lirik
/// untuk menampilkan status jujur per provider (ala Obsidian:
/// ACTIVE SYNC / Not found), dari hasil fetch nyata, bukan karangan.
#[derive(Clone, Debug, PartialEq)]
pub enum ProviderOutcome {
    /// Lirik sinkron ketemu (menang, rantai berhenti).
    Synced,
    /// Hanya teks polos (disimpan sebagai fallback, rantai lanjut).
    Plain,
    /// Provider menjawab tapi tidak ada lirik lagu ini.
    NotFound,
    /// Gagal teknis (network, HTTP 4xx/5xx selain 404, respons
    /// tidak bisa diparse, 401 butuh API key) — lanjut, bukan crash.
    Error,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProviderAttempt {
    pub provider: &'static str,
    pub outcome: ProviderOutcome,
}

/// Catatan jujur buat empty state panel lirik dari hasil fetch nyata.
/// Provider yang sama dicoba dua kali (mis. LRCLIB via mapping lalu
/// otomatis) hanya disebut sekali. Murni — dites unit.
pub fn lyrics_empty_note(attempts: &[ProviderAttempt]) -> String {
    let mut not_found: Vec<&'static str> = Vec::new();
    let mut failed: Vec<&'static str> = Vec::new();
    for a in attempts {
        match a.outcome {
            ProviderOutcome::NotFound => {
                if !not_found.contains(&a.provider) {
                    not_found.push(a.provider);
                }
            }
            ProviderOutcome::Error => {
                if !failed.contains(&a.provider) {
                    failed.push(a.provider);
                }
            }
            // Synced/Plain tidak mungkin muncul di sini (hasilnya
            // sudah jadi lirik); kalau muncul, abaikan saja.
            ProviderOutcome::Synced | ProviderOutcome::Plain => {}
        }
    }
    if not_found.is_empty() && failed.is_empty() {
        return "Buat lagu ini belum ada liriknya.".to_string();
    }
    let mut parts = String::new();
    if !not_found.is_empty() {
        parts.push_str(&format!("Tidak ketemu di {}.", not_found.join(", ")));
    }
    if !failed.is_empty() {
        if !parts.is_empty() {
            parts.push(' ');
        }
        parts.push_str(&format!("{} gagal, coba lagi nanti.", failed.join(", ")));
    }
    parts
}

/// Satu langkah rantai: catat hasil provider, simpan polos pertama
/// sebagai fallback, kembalikan `Some` hanya kalau sinkron (menang).
fn consider(
    attempts: &mut Vec<ProviderAttempt>,
    plain_fallback: &mut Option<Lyrics>,
    provider: &'static str,
    got: Option<Lyrics>,
    none_outcome: ProviderOutcome,
) -> Option<Lyrics> {
    match got {
        Some(l) => {
            let outcome = if l.synced {
                ProviderOutcome::Synced
            } else {
                ProviderOutcome::Plain
            };
            attempts.push(ProviderAttempt { provider, outcome });
            if l.synced {
                return Some(l);
            }
            if plain_fallback.is_none() {
                *plain_fallback = Some(l);
            }
            None
        }
        None => {
            attempts.push(ProviderAttempt {
                provider,
                outcome: none_outcome,
            });
            None
        }
    }
}

/// Ambil lirik dengan fallback lokal -> LRCLIB -> Kugou -> lrc.red
/// -> PaxSenix -> BetterLyrics, beserta jejak tiap provider yang
/// dicoba (buat status jujur di layar). `mapping` = id LRCLIB
/// pilihan manual user (dipakai dulu, sama seperti perilaku lama).
/// `local_path` = path file lagu lokal (None untuk lagu streaming
/// — sumber lokal dilewati).
pub fn fetch_lyrics_traced(
    title: &str,
    artist: &str,
    album: &str,
    duration: f64,
    mapping: Option<i64>,
    local_path: Option<&Path>,
) -> (Option<Lyrics>, Vec<ProviderAttempt>) {
    let mut attempts: Vec<ProviderAttempt> = Vec::new();
    let mut plain_fallback: Option<Lyrics> = None;
    if let Some(id) = mapping {
        if let Some(won) = consider(
            &mut attempts,
            &mut plain_fallback,
            "LRCLIB",
            crate::lrclib::fetch_by_id(id),
            ProviderOutcome::NotFound,
        ) {
            return (Some(won), attempts);
        }
    }
    if let Some(p) = local_path {
        if let Some(won) = consider(
            &mut attempts,
            &mut plain_fallback,
            "Lokal",
            local_lyrics(p, duration),
            ProviderOutcome::NotFound,
        ) {
            return (Some(won), attempts);
        }
    }
    if let Some(won) = consider(
        &mut attempts,
        &mut plain_fallback,
        "LRCLIB",
        crate::lrclib::fetch_lyrics(title, artist, album, duration),
        ProviderOutcome::NotFound,
    ) {
        return (Some(won), attempts);
    }
    if let Some(won) = consider(
        &mut attempts,
        &mut plain_fallback,
        "Kugou",
        kugou_lyrics(title, artist, duration),
        ProviderOutcome::NotFound,
    ) {
        return (Some(won), attempts);
    }
    let (got, outcome) = lrcred_lyrics(title, artist, duration);
    if let Some(won) = consider(&mut attempts, &mut plain_fallback, "lrc.red", got, outcome) {
        return (Some(won), attempts);
    }
    let (got, outcome) = paxsenix_lyrics(title, artist, duration);
    if let Some(won) = consider(&mut attempts, &mut plain_fallback, "PaxSenix", got, outcome) {
        return (Some(won), attempts);
    }
    let (got, outcome) = betterlyrics_lyrics(title, artist, album, duration);
    if let Some(won) = consider(
        &mut attempts,
        &mut plain_fallback,
        "BetterLyrics",
        got,
        outcome,
    ) {
        return (Some(won), attempts);
    }
    (plain_fallback, attempts)
}

/// Ambil lirik dengan fallback lokal -> LRCLIB -> Kugou -> lrc.red
/// -> PaxSenix -> BetterLyrics.
/// `mapping` = id LRCLIB pilihan manual user (dipakai dulu, sama
/// seperti perilaku lama). `local_path` = path file lagu lokal
/// (None untuk lagu streaming — sumber lokal dilewati).
pub fn fetch_lyrics_mapped(
    title: &str,
    artist: &str,
    album: &str,
    duration: f64,
    mapping: Option<i64>,
    local_path: Option<&Path>,
) -> Option<Lyrics> {
    fetch_lyrics_traced(title, artist, album, duration, mapping, local_path).0
}

// ---------------------------------------------------------------------------
// Sumber lokal: sidecar .lrc + tag tertanam
// ---------------------------------------------------------------------------

/// Lirik dari file lokal: sidecar `.lrc` dulu, lalu tag tertanam.
/// Sidecar menang atas tag (file .lrc biasanya ditulis/diperbaiki
/// user sendiri). Mengembalikan `None` kalau tidak ada sumber lokal.
pub fn local_lyrics(path: &Path, duration: f64) -> Option<Lyrics> {
    if let Some(l) = sidecar_lyrics(path, duration) {
        return Some(l);
    }
    embedded_lyrics(path, duration)
}

/// File `.lrc` di samping file lagu (nama sama, ekstensi `.lrc`).
/// Isi ber-tag waktu -> sinkron; isi polos -> timing merata.
pub fn sidecar_lyrics(path: &Path, duration: f64) -> Option<Lyrics> {
    let lrc_path = path.with_extension("lrc");
    let text = std::fs::read_to_string(&lrc_path).ok()?;
    lyrics_from_text(&text, duration, "Lokal")
}

/// Lirik tertanam di tag file (USLT / frame lirik, dibaca lofty).
/// Isi bisa LRC sinkron (beberapa tool menyimpan LRC di USLT)
/// atau teks polos. Catatan jujur: frame SYLT ID3v2 tidak
/// diekspos lofty sebagai string, jadi SYLT murni belum terbaca
/// — file seperti itu tetap butuh sidecar `.lrc`.
pub fn embedded_lyrics(path: &Path, duration: f64) -> Option<Lyrics> {
    use lofty::file::TaggedFileExt;
    use lofty::tag::ItemKey;
    let tagged = lofty::read_from_path(path).ok()?;
    let tag = tagged.primary_tag().or_else(|| tagged.first_tag())?;
    let text = tag
        .get_string(ItemKey::Lyrics)
        .or_else(|| tag.get_string(ItemKey::UnsyncLyrics))?;
    lyrics_from_text(text, duration, "Lokal")
}

/// Teks lirik mentah -> `Lyrics`: ber-tag waktu jadi sinkron,
/// teks polos jadi timing merata. `None` kalau teks kosong.
fn lyrics_from_text(text: &str, duration: f64, provider: &'static str) -> Option<Lyrics> {
    if text.trim().is_empty() {
        return None;
    }
    let lines = parse_lrc(text);
    if !lines.is_empty() {
        return Some(Lyrics {
            lines,
            synced: true,
            provider,
        });
    }
    Some(Lyrics {
        lines: plain_lyrics(text, duration),
        synced: false,
        provider,
    })
}

// ---------------------------------------------------------------------------
// Kugou (tanpa API key, terverifikasi live dari VM 2026-12-16)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct KugouSong {
    pub hash: String,
    pub title: String,
    pub artist: String,
    pub duration: f64,
}

/// Normalisasi buat pencocokan judul/artis: huruf kecil, buang
/// isi kurung/siku, buang feat/ft, buang spasi ganda.
fn norm(s: &str) -> String {
    let mut out = String::new();
    let mut depth = 0i32;
    for c in s.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = (depth - 1).max(0),
            _ if depth == 0 => out.push(c.to_ascii_lowercase()),
            _ => {}
        }
    }
    for cut in [" feat.", " ft.", " featuring"] {
        if let Some(i) = out.find(cut) {
            out.truncate(i);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Skor kecocokan kandidat Kugou (kecil = lebih cocok): selisih
/// durasi + penalti judul/artis tidak cocok.
fn kugou_score(title: &str, artist: &str, duration: f64, s: &KugouSong) -> f64 {
    let mut score = if duration > 0.0 {
        (s.duration - duration).abs()
    } else {
        0.0
    };
    let nt = norm(title);
    let ns = norm(&s.title);
    if !nt.is_empty() && !ns.is_empty() && nt != ns {
        // Judul mirip (salah satu mengandung yang lain) = penalti kecil,
        // beda total = penalti besar.
        score += if nt.contains(&ns) || ns.contains(&nt) {
            30.0
        } else {
            300.0
        };
    }
    let na = norm(artist.split(',').next().unwrap_or(artist));
    let sa = norm(&s.artist);
    if !na.is_empty() && !sa.is_empty() && na != sa {
        score += if sa.contains(&na) || na.contains(&sa) {
            15.0
        } else {
            60.0
        };
    }
    score
}

/// Parse hasil search Kugou (`data.info[]`) jadi kandidat.
/// Murni (tanpa network) — dites unit dari fixture JSON.
pub fn parse_kugou_search(v: &Value) -> Vec<KugouSong> {
    let Some(items) = v
        .get("data")
        .and_then(|d| d.get("info"))
        .and_then(|i| i.as_array())
    else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|it| {
            let hash = it.get("hash")?.as_str()?.to_string();
            if hash.is_empty() {
                return None;
            }
            Some(KugouSong {
                hash,
                title: it
                    .get("songname")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
                artist: it
                    .get("singername")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
                duration: it.get("duration").and_then(|x| x.as_f64()).unwrap_or(0.0),
            })
        })
        .collect()
}

/// Cari lagu di Kugou. Gagal network / kosong = `Vec` kosong
/// (pemanggil lanjut, bukan error).
pub fn kugou_search(title: &str, artist: &str) -> Vec<KugouSong> {
    let agent = crate::http_agent();
    let q = crate::urlencode(&format!(
        "{} {}",
        title,
        artist.split(',').next().unwrap_or(artist).trim()
    ));
    let url = format!(
        "http://mobilecdn.kugou.com/api/v3/search/song?format=json&keyword={q}&page=1&pagesize=10&showtype=1"
    );
    let Ok(mut resp) = agent.get(&url).call() else {
        crate::settings::log_error("lirik Kugou: search gagal (network)");
        return Vec::new();
    };
    let Ok(v) = resp.body_mut().read_json::<Value>() else {
        crate::settings::log_error("lirik Kugou: search respons bukan JSON");
        return Vec::new();
    };
    parse_kugou_search(&v)
}

/// Bersihkan teks KRC jadi LRC biasa: buang tag suku kata
/// `<ms,ms,ms>` dan durasi `,ms` di dalam tag waktu
/// (`[00:29.26,500]` -> `[00:29.26]`), lalu parse.
/// Murni — dites unit dari fixture KRC.
pub fn kugou_krc_to_lyrics(text: &str, duration: f64) -> Option<Lyrics> {
    let mut cleaned = String::with_capacity(text.len());
    let mut in_angle = false;
    let mut in_bracket = false;
    let mut in_comma = false;
    for c in text.chars() {
        match c {
            '<' => in_angle = true,
            '>' => in_angle = false,
            '[' if !in_angle => {
                in_bracket = true;
                in_comma = false;
                cleaned.push(c);
            }
            ']' if !in_angle => {
                in_bracket = false;
                in_comma = false;
                cleaned.push(c);
            }
            ',' if in_bracket => in_comma = true,
            _ if in_angle || in_comma => {}
            _ => cleaned.push(c),
        }
    }
    lyrics_from_text(&cleaned, duration, "Kugou")
}

/// Ambil lirik dari Kugou: search, pilih kandidat skor terbaik,
/// ambil KRC-nya. `None` kalau tidak ketemu / gagal.
pub fn kugou_lyrics(title: &str, artist: &str, duration: f64) -> Option<Lyrics> {
    let mut cands = kugou_search(title, artist);
    if cands.is_empty() {
        return None;
    }
    cands.sort_by(|a, b| {
        kugou_score(title, artist, duration, a)
            .partial_cmp(&kugou_score(title, artist, duration, b))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let best = cands.into_iter().next()?;
    // Skor > 400 = judul beda total + durasi jauh: jangan pakai
    // lirik lagu yang salah (lebih jujur kosong daripada salah).
    if kugou_score(title, artist, duration, &best) > 400.0 {
        return None;
    }
    let agent = crate::http_agent();
    let ms = (duration.max(0.0) * 1000.0) as u64;
    let url = format!(
        "http://m.kugou.com/app/i/krc.php?cmd=100&hash={}&timelength={}",
        best.hash, ms
    );
    let Ok(mut resp) = agent.get(&url).call() else {
        crate::settings::log_error("lirik Kugou: ambil KRC gagal (network)");
        return None;
    };
    let Ok(text) = resp.body_mut().read_to_string() else {
        crate::settings::log_error("lirik Kugou: KRC bukan teks");
        return None;
    };
    kugou_krc_to_lyrics(&text, duration)
}

// ---------------------------------------------------------------------------
// Util bersama provider baru: buang tag <...> + parse TTML
// ---------------------------------------------------------------------------

/// Buang semua tag `<...>` dari teks (dipakai LRC enhanced lrc.red:
/// `[00:27.40]<00:27.40>I <00:27.55>been ...` -> `I been ...`).
/// Murni — dites unit dari fixture asli.
pub fn strip_angle_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_tag = false;
    for c in text.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

/// Waktu TTML: `"27.395"` (detik) atau `"0:03.896"` / `"1:02:03.500"`.
/// Murni — dites unit.
pub fn ttml_time(s: &str) -> Option<f64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let mut parts: Vec<&str> = s.split(':').collect();
    let secs: f64 = parts.pop()?.trim().parse().ok()?;
    let mut total = secs;
    let mut mult = 60.0;
    while let Some(p) = parts.pop() {
        let v: f64 = p.trim().parse().ok()?;
        total += v * mult;
        mult *= 60.0;
    }
    if total < 0.0 {
        return None;
    }
    Some(total)
}

fn decode_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
}

fn begin_attr(tag: &str) -> Option<f64> {
    let key = "begin=\"";
    let i = tag.find(key)?;
    let v = &tag[i + key.len()..];
    let end = v.find('"')?;
    ttml_time(&v[..end])
}

/// TTML -> baris lirik sinkron, level baris `<p>` (kata di dalam
/// `<span>` digabung jadi satu baris). Dipakai lrc.red (.ttml) dan
/// BetterLyrics (JSON field `ttml`). Murni — dites unit dari
/// fixture respons nyata. `None` kalau tidak ada baris ber-waktu.
pub fn ttml_to_lyrics(ttml: &str, provider: &'static str) -> Option<Lyrics> {
    let mut lines: Vec<LyricLine> = Vec::new();
    let mut rest = ttml;
    while let Some(p_start) = rest.find("<p") {
        let after_p = &rest[p_start..];
        let Some(tag_end) = after_p.find('>') else {
            break;
        };
        let tag = &after_p[..tag_end];
        let content_start = p_start + tag_end + 1;
        let Some(close) = rest[content_start..].find("</p>") else {
            break;
        };
        let raw = &rest[content_start..content_start + close];
        rest = &rest[content_start + close + 4..];
        let Some(at) = begin_attr(tag) else {
            continue;
        };
        let text = decode_entities(&strip_angle_tags(raw))
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if text.is_empty() {
            continue;
        }
        lines.push(LyricLine { at, text });
    }
    if lines.is_empty() {
        return None;
    }
    lines.sort_by(|a, b| a.at.partial_cmp(&b.at).unwrap_or(std::cmp::Ordering::Equal));
    Some(Lyrics {
        lines,
        synced: true,
        provider,
    })
}

// ---------------------------------------------------------------------------
// lrc.red (tanpa API key, terverifikasi live dari VM 2026-12-18)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct LrcredHit {
    pub isrc: String,
    pub title: String,
    pub artist: String,
    pub duration: f64,
}

/// Parse hasil `GET /search.json` lrc.red (`hits[]`).
/// Murni — dites unit dari fixture respons nyata.
pub fn parse_lrcred_search(v: &Value) -> Vec<LrcredHit> {
    let Some(hits) = v.get("hits").and_then(|h| h.as_array()) else {
        return Vec::new();
    };
    hits.iter()
        .filter_map(|it| {
            Some(LrcredHit {
                isrc: it.get("isrc")?.as_str()?.to_string(),
                title: it
                    .get("title")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
                artist: it
                    .get("artist")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
                duration: it.get("duration").and_then(|x| x.as_f64()).unwrap_or(0.0),
            })
        })
        .filter(|h| !h.isrc.is_empty())
        .collect()
}

/// Cari lagu di lrc.red. Gagal network / kosong = `Vec` kosong
/// (pemanggil lanjut, bukan error).
pub fn lrcred_search(title: &str, artist: &str) -> Vec<LrcredHit> {
    let agent = crate::http_agent();
    let q = crate::urlencode(&format!(
        "{} {}",
        title,
        artist.split(',').next().unwrap_or(artist).trim()
    ));
    let url = format!("https://lrc.red/search.json?q={q}");
    let Ok(mut resp) = agent.get(&url).call() else {
        crate::settings::log_error("lirik lrc.red: search gagal (network)");
        return Vec::new();
    };
    let Ok(v) = resp.body_mut().read_json::<Value>() else {
        crate::settings::log_error("lirik lrc.red: search respons bukan JSON");
        return Vec::new();
    };
    parse_lrcred_search(&v)
}

/// Ambil lirik dari lrc.red: search, pilih kandidat skor terbaik,
/// ambil `/s/{isrc}.lrc` (cadangan `.ttml` kalau `.lrc` 404 —
/// terbukti live: "Someone To Stay" terdaftar tapi `.lrc`-nya 404,
/// TTML-nya ada 72 baris).
/// Mengembalikan outcome jujur: `NotFound` kalau search kosong /
/// skor terlalu jauh / kedua format kosong; `Error` kalau network
/// atau respons tidak bisa dibaca.
pub fn lrcred_lyrics(
    title: &str,
    artist: &str,
    duration: f64,
) -> (Option<Lyrics>, ProviderOutcome) {
    let mut hits = lrcred_search(title, artist);
    if hits.is_empty() {
        return (None, ProviderOutcome::NotFound);
    }
    hits.sort_by(|a, b| {
        let sa = KugouSong {
            hash: a.isrc.clone(),
            title: a.title.clone(),
            artist: a.artist.clone(),
            duration: a.duration,
        };
        let sb = KugouSong {
            hash: b.isrc.clone(),
            title: b.title.clone(),
            artist: b.artist.clone(),
            duration: b.duration,
        };
        kugou_score(title, artist, duration, &sa)
            .partial_cmp(&kugou_score(title, artist, duration, &sb))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let best = hits.into_iter().next().expect("hits tidak kosong");
    // Skor > 400 = judul beda total + durasi jauh: jangan pakai
    // lirik lagu yang salah (lebih jujur kosong daripada salah).
    if kugou_score(
        title,
        artist,
        duration,
        &KugouSong {
            hash: best.isrc.clone(),
            title: best.title.clone(),
            artist: best.artist.clone(),
            duration: best.duration,
        },
    ) > 400.0
    {
        return (None, ProviderOutcome::NotFound);
    }
    let agent = crate::http_agent();
    let mut net_error = false;
    match agent
        .get(&format!("https://lrc.red/s/{}.lrc", best.isrc))
        .call()
    {
        Ok(mut resp) => {
            if let Ok(text) = resp.body_mut().read_to_string() {
                let lines = parse_lrc(&strip_angle_tags(&text));
                if !lines.is_empty() {
                    return (
                        Some(Lyrics {
                            lines,
                            synced: true,
                            provider: "lrc.red",
                        }),
                        ProviderOutcome::Synced,
                    );
                }
            } else {
                net_error = true;
            }
        }
        Err(ureq::Error::StatusCode(404)) => {}
        Err(_) => {
            crate::settings::log_error("lirik lrc.red: ambil .lrc gagal (network)");
            net_error = true;
        }
    }
    match agent
        .get(&format!("https://lrc.red/s/{}.ttml", best.isrc))
        .call()
    {
        Ok(mut resp) => {
            if let Ok(text) = resp.body_mut().read_to_string() {
                if let Some(l) = ttml_to_lyrics(&text, "lrc.red") {
                    return (Some(l), ProviderOutcome::Synced);
                }
                return (None, ProviderOutcome::NotFound);
            }
            (None, ProviderOutcome::Error)
        }
        Err(ureq::Error::StatusCode(404)) => (None, ProviderOutcome::NotFound),
        Err(_) => {
            crate::settings::log_error("lirik lrc.red: ambil .ttml gagal (network)");
            (
                None,
                if net_error {
                    ProviderOutcome::Error
                } else {
                    ProviderOutcome::NotFound
                },
            )
        }
    }
}

// ---------------------------------------------------------------------------
// PaxSenix via iTunes Search (tanpa API key, terverifikasi live 2026-12-18)
// ---------------------------------------------------------------------------

/// Cari Apple track id lagu lewat iTunes Search (tanpa key).
/// `None` kalau tidak ketemu / skor terlalu jauh.
pub fn itunes_track_id(title: &str, artist: &str, duration: f64) -> Option<i64> {
    let agent = crate::http_agent();
    let q = crate::urlencode(&format!(
        "{} {}",
        title,
        artist.split(',').next().unwrap_or(artist).trim()
    ));
    let url = format!("https://itunes.apple.com/search?term={q}&media=music&entity=song&limit=5");
    let Ok(mut resp) = agent.get(&url).call() else {
        crate::settings::log_error("lirik PaxSenix: iTunes search gagal (network)");
        return None;
    };
    let Ok(v) = resp.body_mut().read_json::<Value>() else {
        crate::settings::log_error("lirik PaxSenix: iTunes respons bukan JSON");
        return None;
    };
    let Some(results) = v.get("results").and_then(|r| r.as_array()) else {
        return None;
    };
    let mut best: Option<(f64, i64)> = None;
    for r in results {
        let Some(id) = r.get("trackId").and_then(|x| x.as_i64()) else {
            continue;
        };
        let t = r.get("trackName").and_then(|x| x.as_str()).unwrap_or("");
        let a = r.get("artistName").and_then(|x| x.as_str()).unwrap_or("");
        let d = r
            .get("trackTimeMillis")
            .and_then(|x| x.as_f64())
            .unwrap_or(0.0)
            / 1000.0;
        let score = kugou_score(
            title,
            artist,
            duration,
            &KugouSong {
                hash: id.to_string(),
                title: t.to_string(),
                artist: a.to_string(),
                duration: d,
            },
        );
        if best.as_ref().map(|(bs, _)| score < *bs).unwrap_or(true) {
            best = Some((score, id));
        }
    }
    let (score, id) = best?;
    if score > 400.0 {
        return None;
    }
    Some(id)
}

/// Ambil lirik dari PaxSenix (Apple Music proxy): field `lrc` di
/// respons JSON sudah LRC baris biasa, siap `parse_lrc`.
/// 503 "service busy" dicoba sekali lagi; 404 = tidak ketemu.
pub fn paxsenix_lyrics(
    title: &str,
    artist: &str,
    duration: f64,
) -> (Option<Lyrics>, ProviderOutcome) {
    let Some(id) = itunes_track_id(title, artist, duration) else {
        return (None, ProviderOutcome::NotFound);
    };
    let agent = crate::http_agent();
    let url = format!("https://lyrics.paxsenix.org/apple-music/lyrics?id={id}");
    let mut retried = false;
    loop {
        match agent.get(&url).call() {
            Ok(mut resp) => {
                let Ok(v) = resp.body_mut().read_json::<Value>() else {
                    crate::settings::log_error("lirik PaxSenix: respons bukan JSON");
                    return (None, ProviderOutcome::Error);
                };
                let Some(lrc) = v.get("lrc").and_then(|x| x.as_str()) else {
                    crate::settings::log_error("lirik PaxSenix: field lrc tidak ada");
                    return (None, ProviderOutcome::Error);
                };
                let lines = parse_lrc(&strip_angle_tags(lrc));
                if lines.is_empty() {
                    return (None, ProviderOutcome::NotFound);
                }
                return (
                    Some(Lyrics {
                        lines,
                        synced: true,
                        provider: "PaxSenix",
                    }),
                    ProviderOutcome::Synced,
                );
            }
            Err(ureq::Error::StatusCode(503)) if !retried => {
                // "Lyrics service busy" — terbukti live kadang
                // transien (miss id=1: 503 lalu 404). Coba sekali lagi.
                retried = true;
                continue;
            }
            Err(ureq::Error::StatusCode(404)) => {
                return (None, ProviderOutcome::NotFound);
            }
            Err(_) => {
                crate::settings::log_error("lirik PaxSenix: ambil lirik gagal (network)");
                return (None, ProviderOutcome::Error);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// BetterLyrics (tanpa API key = HANYA cache HIT, terverifikasi 2026-12-18)
// ---------------------------------------------------------------------------

/// Ambil lirik dari BetterLyrics: `GET /getLyrics` mengembalikan
/// JSON field `ttml` (word-synced). Tanpa API key server hanya
/// melayani query yang sudah di-cache — query belum di-cache
/// dijawab 401 "API key required" (terbukti live). 401 = lanjut
/// ke provider berikut (outcome `Error`, bukan `NotFound`: lagunya
/// mungkin ada, cuma terkunci key).
pub fn betterlyrics_lyrics(
    title: &str,
    artist: &str,
    album: &str,
    duration: f64,
) -> (Option<Lyrics>, ProviderOutcome) {
    let agent = crate::http_agent();
    let url = format!(
        "https://api.betterlyrics.org/getLyrics?song={}&artist={}&album={}&duration={}",
        crate::urlencode(title),
        crate::urlencode(artist),
        crate::urlencode(album),
        duration.round() as i64,
    );
    match agent.get(&url).call() {
        Ok(mut resp) => {
            let Ok(v) = resp.body_mut().read_json::<Value>() else {
                crate::settings::log_error("lirik BetterLyrics: respons bukan JSON");
                return (None, ProviderOutcome::Error);
            };
            let Some(ttml) = v.get("ttml").and_then(|x| x.as_str()) else {
                crate::settings::log_error("lirik BetterLyrics: field ttml tidak ada");
                return (None, ProviderOutcome::Error);
            };
            match ttml_to_lyrics(ttml, "BetterLyrics") {
                Some(l) => (Some(l), ProviderOutcome::Synced),
                None => (None, ProviderOutcome::NotFound),
            }
        }
        Err(ureq::Error::StatusCode(401)) => {
            crate::settings::log_error(
                "lirik BetterLyrics: butuh API key (tanpa key hanya cache HIT)",
            );
            (None, ProviderOutcome::Error)
        }
        Err(ureq::Error::StatusCode(404)) => (None, ProviderOutcome::NotFound),
        Err(_) => {
            crate::settings::log_error("lirik BetterLyrics: ambil lirik gagal (network)");
            (None, ProviderOutcome::Error)
        }
    }
}

// ---------------------------------------------------------------------------
// Tes unit
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lrc::LyricLine;

    fn synced(lines: &[(&str, f64)]) -> Lyrics {
        Lyrics {
            lines: lines
                .iter()
                .map(|(t, at)| LyricLine {
                    at: *at,
                    text: (*t).to_string(),
                })
                .collect(),
            synced: true,
            provider: "Tes",
        }
    }

    fn plain(lines: &[&str]) -> Lyrics {
        Lyrics {
            lines: lines
                .iter()
                .enumerate()
                .map(|(i, t)| LyricLine {
                    at: i as f64 * 4.0,
                    text: (*t).to_string(),
                })
                .collect(),
            synced: false,
            provider: "Tes",
        }
    }

    #[test]
    fn pick_best_sinkron_pertama_menang() {
        let a = plain(&["polos lokal"]);
        let b = synced(&[("sinkron lrclib", 1.0)]);
        let c = synced(&[("sinkron kugou", 2.0)]);
        let got = pick_best(vec![Some(a), Some(b.clone()), Some(c)]);
        assert_eq!(got, Some(b));
    }

    #[test]
    fn pick_best_tanpa_sinkron_pakai_polos_pertama() {
        let a = plain(&["polos lokal"]);
        let b = plain(&["polos lrclib"]);
        let got = pick_best(vec![Some(a.clone()), Some(b), None]);
        assert_eq!(got, Some(a));
    }

    #[test]
    fn pick_best_semua_kosong() {
        assert_eq!(pick_best(vec![None, None]), None);
    }

    #[test]
    fn krc_dibersihkan_jadi_lrc_sinkron() {
        // Fixture KRC asli (Kugou, "晴天" 周杰伦): tag metadata,
        // tag suku kata <...>, dan durasi ,ms di tag waktu.
        let krc = "[ti:晴天]\n[ar:周杰伦]\n[offset:0]\n[00:02.25]词：周杰伦\n[00:04.50,500]曲：周杰伦<0,100,0>test\n[00:29.26]故事的小黄花<0,200,0>从出生那年就飘着\n";
        let got = kugou_krc_to_lyrics(krc, 269.0).expect("krc terparse");
        assert!(got.synced);
        assert_eq!(got.lines.len(), 3);
        assert!((got.lines[0].at - 2.25).abs() < 0.01);
        assert_eq!(got.lines[0].text, "词：周杰伦");
        assert!((got.lines[1].at - 4.5).abs() < 0.01);
        assert_eq!(got.lines[1].text, "曲：周杰伦test");
        assert_eq!(got.lines[2].text, "故事的小黄花从出生那年就飘着");
    }

    #[test]
    fn krc_tanpa_tag_waktu_jadi_polos() {
        let got = kugou_krc_to_lyrics("baris satu\nbaris dua\n", 100.0).expect("teks polos");
        assert!(!got.synced);
        assert_eq!(got.lines.len(), 2);
    }

    #[test]
    fn parse_kugou_search_dari_fixture() {
        // Fixture respons search Kugou (bentuk asli 2026-12-16).
        let v: Value = serde_json::from_str(
            r#"{"status":1,"data":{"total":2,"info":[
                {"hash":"b3a52a7a958bf0aed0ebfba2e9a818b7","songname":"晴天","singername":"周杰伦","duration":269},
                {"hash":"","songname":"tanpa hash","singername":"X","duration":10},
                {"hash":"eb2cd30dd7258994f008e6dbdce79024","songname":"晴天 (Live)","singername":"周杰伦","duration":299}
            ]}}"#,
        )
        .unwrap();
        let songs = parse_kugou_search(&v);
        assert_eq!(songs.len(), 2);
        assert_eq!(songs[0].title, "晴天");
        assert_eq!(songs[0].hash, "b3a52a7a958bf0aed0ebfba2e9a818b7");
    }

    #[test]
    fn kugou_score_pilih_yang_paling_cocok() {
        let a = KugouSong {
            hash: "a".into(),
            title: "晴天".into(),
            artist: "周杰伦".into(),
            duration: 269.0,
        };
        let b = KugouSong {
            hash: "b".into(),
            title: "晴天 (Live)".into(),
            artist: "周杰伦".into(),
            duration: 299.0,
        };
        let c = KugouSong {
            hash: "c".into(),
            title: "Lagu Lain".into(),
            artist: "Orang Lain".into(),
            duration: 200.0,
        };
        assert!(
            kugou_score("晴天", "周杰伦", 269.0, &a) < kugou_score("晴天", "周杰伦", 269.0, &b)
        );
        assert!(
            kugou_score("晴天", "周杰伦", 269.0, &b) < kugou_score("晴天", "周杰伦", 269.0, &c)
        );
        assert!(kugou_score("晴天", "周杰伦", 269.0, &c) > 400.0);
    }

    #[test]
    fn sidecar_lrc_dibaca_dan_polos_jadi_timing_merata() {
        let dir = std::env::temp_dir().join("oasis-lyrics-test-sidecar");
        let _ = std::fs::create_dir_all(&dir);
        let song = dir.join("lagu.mp3");
        let lrc = dir.join("lagu.lrc");
        std::fs::write(&lrc, "[00:01.00]halo\n[00:03.00]dunia\n").unwrap();
        let got = sidecar_lyrics(&song, 100.0).expect("sidecar sinkron");
        assert!(got.synced);
        assert_eq!(got.lines.len(), 2);
        // Sidecar polos -> timing merata, bukan sinkron.
        std::fs::write(&lrc, "satu\ndua\ntiga\n").unwrap();
        let got = sidecar_lyrics(&song, 90.0).expect("sidecar polos");
        assert!(!got.synced);
        assert_eq!(got.lines.len(), 3);
        assert!((got.lines[1].at - 30.0).abs() < 0.01);
        // Tanpa sidecar -> None.
        let _ = std::fs::remove_file(&lrc);
        assert!(sidecar_lyrics(&song, 100.0).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn embedded_uslt_dibaca_dari_tag_mp3() {
        // Fixture MP3 asli (ffmpeg, 0,1 dtk senyap + frame USLT):
        // tests/fixtures/uslt.mp3 — lirik "[00:01.00]halo uslt".
        // Membuktikan jalur tag tertanam (bukan cuma sidecar).
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/uslt.mp3");
        let got = embedded_lyrics(&path, 100.0).expect("USLT ketemu");
        assert!(got.synced);
        assert_eq!(got.lines.len(), 2);
        assert_eq!(got.lines[0].text, "halo uslt");
    }

    // --- Provider baru batch 12 W2: fixture respons NYATA probe ---
    // Semua fixture di bawah ini hasil curl live 2026-12-18 dari VM
    // (lihat docs/batch56-fix12/BUILD-W2.md tabel probe).

    fn fixture(name: &str) -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name);
        std::fs::read_to_string(path).expect("fixture ada")
    }

    #[test]
    fn ttml_waktu_format_detik_dan_menit() {
        assert!((ttml_time("27.395").unwrap() - 27.395).abs() < 0.001);
        assert!((ttml_time("0:03.896").unwrap() - 3.896).abs() < 0.001);
        assert!((ttml_time("1:02:03.500").unwrap() - 3723.5).abs() < 0.001);
        assert!(ttml_time("").is_none());
        assert!(ttml_time("bukan-waktu").is_none());
    }

    #[test]
    fn lrcred_search_fixture_pilih_isrc_blinding_lights() {
        let v: Value = serde_json::from_str(&fixture("lrcred-search-blinding-lights.json"))
            .expect("fixture JSON valid");
        let mut hits = parse_lrcred_search(&v);
        assert!(!hits.is_empty());
        assert_eq!(hits[0].isrc, "USUG11904206");
        assert_eq!(hits[0].title, "Blinding Lights");
        hits.sort_by(|a, b| {
            let sa = KugouSong {
                hash: a.isrc.clone(),
                title: a.title.clone(),
                artist: a.artist.clone(),
                duration: a.duration,
            };
            let sb = KugouSong {
                hash: b.isrc.clone(),
                title: b.title.clone(),
                artist: b.artist.clone(),
                duration: b.duration,
            };
            kugou_score("Blinding Lights", "The Weeknd", 200.0, &sa)
                .partial_cmp(&kugou_score("Blinding Lights", "The Weeknd", 200.0, &sb))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        assert_eq!(hits[0].isrc, "USUG11904206");
    }

    #[test]
    fn lrcred_lrc_fixture_inline_tag_kata_dibersihkan() {
        // .lrc lrc.red itu enhanced: tiap kata bawa tag <mm:ss.xx>.
        // Tanpa strip, teks baris penuh tag — terbukti dari fixture.
        let raw = fixture("lrcred-blinding-lights.lrc");
        assert!(raw.contains("<00:27.55>"), "fixture memang enhanced");
        let lines = parse_lrc(&strip_angle_tags(&raw));
        assert_eq!(lines.len(), 37);
        assert_eq!(lines[0].text, "I been tryna call");
        assert!(!lines[0].text.contains('<'));
        assert!((lines[0].at - 27.40).abs() < 0.01);
    }

    #[test]
    fn ttml_betterlyrics_fixture_jadi_sinkron() {
        let v: Value = serde_json::from_str(&fixture("betterlyrics-blinding-lights.json"))
            .expect("fixture JSON valid");
        let ttml = v
            .get("ttml")
            .and_then(|x| x.as_str())
            .expect("field ttml ada");
        let got = ttml_to_lyrics(ttml, "BetterLyrics").expect("ttml terparse");
        assert!(got.synced);
        assert_eq!(got.provider, "BetterLyrics");
        assert_eq!(got.lines.len(), 35);
        assert_eq!(got.lines[0].text, "I been tryna call");
        assert!((got.lines[0].at - 27.395).abs() < 0.01);
    }

    #[test]
    fn paxsenix_lrc_fixture_jadi_sinkron() {
        let v: Value = serde_json::from_str(&fixture("paxsenix-blinding-lights.json"))
            .expect("fixture JSON valid");
        let lrc = v
            .get("lrc")
            .and_then(|x| x.as_str())
            .expect("field lrc ada");
        // 36 baris mentah = 1 metadata `[by:...]` + 35 baris ber-waktu.
        assert_eq!(lrc.lines().count(), 36);
        let lines = parse_lrc(&strip_angle_tags(lrc));
        assert_eq!(lines.len(), 35);
        assert_eq!(lines[0].text, "I been tryna call");
        assert!((lines[0].at - 27.395).abs() < 0.01);
    }

    #[test]
    fn lyrics_empty_note_jujur_per_provider() {
        // Belum ada fetch = pesan umum lama.
        assert_eq!(lyrics_empty_note(&[]), "Buat lagu ini belum ada liriknya.");
        let attempts = vec![
            ProviderAttempt {
                provider: "LRCLIB",
                outcome: ProviderOutcome::NotFound,
            },
            ProviderAttempt {
                provider: "LRCLIB",
                outcome: ProviderOutcome::NotFound,
            },
            ProviderAttempt {
                provider: "Kugou",
                outcome: ProviderOutcome::NotFound,
            },
            ProviderAttempt {
                provider: "BetterLyrics",
                outcome: ProviderOutcome::Error,
            },
        ];
        assert_eq!(
            lyrics_empty_note(&attempts),
            "Tidak ketemu di LRCLIB, Kugou. BetterLyrics gagal, coba lagi nanti."
        );
    }
}
