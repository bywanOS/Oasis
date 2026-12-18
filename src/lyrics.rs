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
//!
//! Aturan pemilihan: lirik sinkron pertama yang ketemu menang.
//! Kalau semua provider hanya mengembalikan teks polos, dipakai
//! polos dari provider paling awal (lokal > LRCLIB > Kugou).
//! Provider yang gagal (timeout, HTTP error, respons tidak bisa
//! diparse) = lanjut ke provider berikut, bukan crash; kegagalan
//! jaringan dicatat ke `error.log` lewat `settings::log_error`.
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

use crate::lrc::{parse_lrc, plain_lyrics};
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

/// Ambil lirik dengan fallback lokal -> LRCLIB -> Kugou.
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
    if let Some(id) = mapping {
        if let Some(l) = crate::lrclib::fetch_by_id(id) {
            return Some(l);
        }
    }
    let mut plain_fallback: Option<Lyrics> = None;
    if let Some(p) = local_path {
        if let Some(l) = local_lyrics(p, duration) {
            if l.synced {
                return Some(l);
            }
            plain_fallback = Some(l);
        }
    }
    if let Some(l) = crate::lrclib::fetch_lyrics(title, artist, album, duration) {
        if l.synced {
            return Some(l);
        }
        if plain_fallback.is_none() {
            plain_fallback = Some(l);
        }
    }
    if let Some(l) = kugou_lyrics(title, artist, duration) {
        if l.synced {
            return Some(l);
        }
        if plain_fallback.is_none() {
            plain_fallback = Some(l);
        }
    }
    plain_fallback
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
    lyrics_from_text(&text, duration)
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
    lyrics_from_text(text, duration)
}

/// Teks lirik mentah -> `Lyrics`: ber-tag waktu jadi sinkron,
/// teks polos jadi timing merata. `None` kalau teks kosong.
fn lyrics_from_text(text: &str, duration: f64) -> Option<Lyrics> {
    if text.trim().is_empty() {
        return None;
    }
    let lines = parse_lrc(text);
    if !lines.is_empty() {
        return Some(Lyrics {
            lines,
            synced: true,
        });
    }
    Some(Lyrics {
        lines: plain_lyrics(text, duration),
        synced: false,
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
    lyrics_from_text(&cleaned, duration)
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
}
