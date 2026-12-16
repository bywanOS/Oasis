//! Terjemahan lirik desktop (batch 32, port APK v28
//! Translate.java + cache Store.java): layanan gratis tanpa
//! API key. Utama endpoint publik Google Translate
//! (client=gtx, terverifikasi dari VM 2026-12-11 di APK:
//! multiline utuh + deteksi bahasa sumber jalan). Cadangan
//! MyMemory per baris (kuota harian kecil, probe APK kena
//! 429, jadi hanya fallback). Antarmuka tidak resmi: bisa
//! berubah/dibatasi sewaktu-waktu, kegagalan dilaporkan
//! jujur ke user, tidak dikarang berhasil.
//!
//! Chunk 30 baris / 1400 char, jumlah baris hasil WAJIB sama
//! dengan sumber (beda = ulang per baris) biar sinkron waktu
//! tidak geser. Cache persisten per lagu+bahasa+hash isi
//! lirik, maks 24 entri, di file samping settings.json
//! (pola error.log/auth.bin), bukan di settings.json biar
//! save_settings yang sering tidak ikut menulis cache.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Pilihan bahasa sama persis APK v28 (label, kode).
pub const LANGS: [(&str, &str); 9] = [
    ("Indonesia", "id"),
    ("English", "en"),
    ("Melayu", "ms"),
    ("Arab", "ar"),
    ("Jepang", "ja"),
    ("Korea", "ko"),
    ("Spanyol", "es"),
    ("Prancis", "fr"),
    ("Jerman", "de"),
];

pub fn code_for(label: &str) -> &'static str {
    LANGS
        .iter()
        .find(|(l, _)| *l == label)
        .map(|(_, c)| *c)
        .unwrap_or("id")
}

/// Label sah dari settings lama/rusak: yang tidak dikenal
/// balik ke Indonesia (default APK), bukan kode karangan.
pub fn valid_label(label: &str) -> &'static str {
    LANGS
        .iter()
        .find(|(l, _)| *l == label)
        .map(|(l, _)| *l)
        .unwrap_or("Indonesia")
}

#[derive(Clone, Debug, Default)]
pub struct TransResult {
    pub lines: Vec<String>,
    pub source_lang: String,
    pub via: String,
    pub same_language: bool,
}

/// Hash isi lirik buat kunci cache (APK: hashCode teks gabung;
/// desktop FNV-1a stabil antar versi, bukan DefaultHasher yang
/// tidak dijamin stabil). Ganti kandidat lirik = hash beda =
/// terjemahan lama tidak kepakai.
pub fn lyrics_hash(lines: &[String]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for line in lines {
        for b in line.bytes().chain(std::iter::once(b'\n')) {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    format!("{h:016x}")
}

pub fn cache_key(track_key: &str, lang_code: &str, hash: &str) -> String {
    format!("{track_key}|{lang_code}|{hash}")
}

/// Baris terjemahan ditampilkan hanya kalau ada isinya dan
/// beda dari aslinya (APK v28: sama persis = bahasa sumber
/// sudah bahasa tujuan, jangan dobel baris identik).
pub fn show_line(original: &str, translated: Option<&str>) -> bool {
    match translated {
        Some(t) => {
            let t = t.trim();
            !t.is_empty() && !t.eq_ignore_ascii_case(original.trim())
        }
        None => false,
    }
}

/// Potong sumber jadi chunk (indeks awal, jumlah baris):
/// maks 30 baris atau 1400 char per chunk, sama APK.
fn chunk_ranges(src: &[String]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let (mut start, mut chars) = (0usize, 0usize);
    for (i, line) in src.iter().enumerate() {
        chars += line.chars().count() + 1;
        if i + 1 - start >= 30 || chars >= 1400 {
            out.push((start, i + 1 - start));
            start = i + 1;
            chars = 0;
        }
    }
    if start < src.len() {
        out.push((start, src.len() - start));
    }
    out
}

/// Inti terjemahan dengan fetcher disuntik (dites unit tanpa
/// jaringan): `gtx(texts, target)` mengembalikan baris hasil
/// + bahasa sumber terdeteksi, `my_memory(text, target)`
/// satu baris. Baris kosong tidak dikirim, posisinya dijaga.
pub fn translate_with<G, M>(
    src: &[String],
    target: &str,
    mut gtx: G,
    mut my_memory: M,
) -> Result<TransResult, String>
where
    G: FnMut(&[String], &str) -> Result<(Vec<String>, String), String>,
    M: FnMut(&str, &str) -> Result<String, String>,
{
    let mut r = TransResult::default();
    for (start, len) in chunk_ranges(src) {
        let chunk = &src[start..start + len];
        let mut idx: Vec<usize> = Vec::new();
        let mut texts: Vec<String> = Vec::new();
        for (i, line) in chunk.iter().enumerate() {
            let t = line.trim();
            if !t.is_empty() {
                idx.push(i);
                texts.push(t.to_string());
            }
        }
        let mut out = vec![String::new(); chunk.len()];
        if !texts.is_empty() {
            let done = match gtx(&texts, target) {
                Ok((lines, source)) => {
                    if r.source_lang.is_empty() {
                        r.source_lang = source;
                    }
                    if r.via.is_empty() {
                        r.via = "Google Translate".into();
                    }
                    if target == r.source_lang {
                        r.same_language = true;
                    }
                    lines
                }
                Err(_) => {
                    // Fallback MyMemory per baris (kuota kecil,
                    // jujur gagal kalau ikut ditolak).
                    let mut lines = Vec::with_capacity(texts.len());
                    for t in &texts {
                        lines.push(my_memory(t, target)?);
                    }
                    r.via = "MyMemory".into();
                    lines
                }
            };
            if done.len() != texts.len() {
                return Err("jumlah baris hasil tidak sama".into());
            }
            for (pos, line) in idx.iter().zip(done) {
                out[*pos] = line;
            }
        }
        r.lines.extend(out);
    }
    if r.lines.len() != src.len() {
        return Err("jumlah baris hasil tidak sama".into());
    }
    Ok(r)
}

fn http_get_json(url: &str) -> Result<Value, String> {
    let agent = crate::http_agent();
    let mut resp = agent
        .get(url)
        .header(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Oasis",
        )
        .call()
        .map_err(|e| format!("jaringan: {e}"))?;
    let status = resp.status().as_u16();
    if status != 200 {
        return Err(format!("HTTP {status}"));
    }
    resp.body_mut()
        .read_json::<Value>()
        .map_err(|e| format!("respons tidak terbaca: {e}"))
}

/// Parse respons gtx: segmen [0][i][0] digabung, bahasa
/// sumber di [2]. Jumlah baris hasil beda dari kiriman =
/// layanan menggabung baris, pemanggil ulang per baris.
pub fn parse_gtx(v: &Value) -> Result<(String, String), String> {
    let segs = v
        .get(0)
        .and_then(|s| s.as_array())
        .ok_or("respons kosong")?;
    let mut joined = String::new();
    for s in segs {
        if let Some(t) = s.get(0).and_then(|t| t.as_str()) {
            joined.push_str(t);
        }
    }
    let source = v.get(2).and_then(|s| s.as_str()).unwrap_or("").to_string();
    Ok((joined, source))
}

fn gtx_once(text: &str, target: &str) -> Result<(String, String), String> {
    let url = format!(
        "https://translate.googleapis.com/translate_a/single?client=gtx&sl=auto&tl={target}&dt=t&q={}",
        crate::urlencode(text)
    );
    parse_gtx(&http_get_json(&url)?)
}

fn gtx_batch(texts: &[String], target: &str) -> Result<(Vec<String>, String), String> {
    let (joined, source) = gtx_once(&texts.join("\n"), target)?;
    let parts: Vec<String> = joined.split('\n').map(|s| s.to_string()).collect();
    if parts.len() == texts.len() {
        return Ok((parts, source));
    }
    // Jumlah baris berubah: ulangi per baris supaya
    // sinkronisasi waktu tetap persis (APK v28).
    let mut out = Vec::with_capacity(texts.len());
    for t in texts {
        let (line, _) = gtx_once(t, target)?;
        out.push(line.trim().to_string());
    }
    Ok((out, source))
}

/// Parse respons MyMemory; penolakan kuota/invalid yang
/// nyamar jadi teks hasil wajib ditolak, bukan ditampilkan
/// sebagai terjemahan (APK v28).
pub fn parse_my_memory(v: &Value) -> Result<String, String> {
    let t = v
        .get("responseData")
        .and_then(|d| d.get("translatedText"))
        .and_then(|t| t.as_str())
        .unwrap_or("");
    let upper = t.to_uppercase();
    if t.is_empty() || upper.contains("QUERY LENGTH LIMIT") || upper.contains("INVALID") {
        return Err("MyMemory menolak".into());
    }
    Ok(t.to_string())
}

fn my_memory_once(text: &str, target: &str) -> Result<String, String> {
    let url = format!(
        "https://api.mymemory.translated.net/get?q={}&langpair=autodetect|{target}",
        crate::urlencode(text)
    );
    parse_my_memory(&http_get_json(&url)?)
}

/// Terjemahkan beneran lewat jaringan (thread worker).
pub fn translate(src: &[String], target: &str) -> Result<TransResult, String> {
    translate_with(src, target, gtx_batch, my_memory_once)
}

// --- Cache persisten maks 24 (Store.java lyric_trans) ---

pub const CACHE_MAX: usize = 24;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct CacheEntry {
    key: String,
    lines: Vec<String>,
}

/// File cache di samping settings.json (%APPDATA%\Oasis).
pub fn cache_path() -> PathBuf {
    crate::settings::settings_path().with_file_name("lyric-translations.json")
}

fn load_entries(path: &Path) -> Vec<CacheEntry> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_entries(path: &Path, entries: &[CacheEntry]) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(json) = serde_json::to_string(entries) {
        let _ = std::fs::write(path, json);
    }
}

pub fn cached_at(path: &Path, key: &str) -> Option<Vec<String>> {
    load_entries(path)
        .into_iter()
        .find(|e| e.key == key)
        .map(|e| e.lines)
}

/// Simpan + buang yang paling lama sampai maks 24 (APK
/// membuang kunci sembarang dari JSONObject; desktop LRU:
/// entri yang baru dipakai/ditulis pindah ke belakang).
pub fn cache_put_at(path: &Path, key: &str, lines: Vec<String>) {
    let mut entries = load_entries(path);
    entries.retain(|e| e.key != key);
    entries.push(CacheEntry {
        key: key.to_string(),
        lines,
    });
    while entries.len() > CACHE_MAX {
        entries.remove(0);
    }
    save_entries(path, &entries);
}

pub fn cached(key: &str) -> Option<Vec<String>> {
    cached_at(&cache_path(), key)
}

pub fn cache_put(key: &str, lines: Vec<String>) {
    cache_put_at(&cache_path(), key, lines);
}

pub fn clear_cache() {
    let _ = std::fs::remove_file(cache_path());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn bahasa_sama_apk_dan_default_aman() {
        assert_eq!(LANGS.len(), 9);
        assert_eq!(code_for("Indonesia"), "id");
        assert_eq!(code_for("Jepang"), "ja");
        assert_eq!(code_for("Klingon"), "id");
        assert_eq!(valid_label("Korea"), "Korea");
        assert_eq!(valid_label(""), "Indonesia");
    }

    #[test]
    fn hash_berubah_kalau_isi_berubah() {
        let a = lyrics_hash(&lines(&["satu", "dua"]));
        assert_eq!(a, lyrics_hash(&lines(&["satu", "dua"])));
        assert_ne!(a, lyrics_hash(&lines(&["satu", "tiga"])));
        assert_ne!(a, lyrics_hash(&lines(&["satudua"])));
        assert_eq!(cache_key("yt:x", "id", &a), format!("yt:x|id|{a}"));
    }

    #[test]
    fn baris_kosong_dan_sama_tidak_ditampilkan() {
        assert!(show_line("hello", Some("halo")));
        assert!(!show_line("halo", Some("Halo")));
        assert!(!show_line("halo", Some("  ")));
        assert!(!show_line("halo", None));
    }

    #[test]
    fn chunk_30_baris_atau_1400_char() {
        let many: Vec<String> = (0..65).map(|i| format!("baris {i}")).collect();
        assert_eq!(chunk_ranges(&many), vec![(0, 30), (30, 30), (60, 5)]);
        let long = lines(&[&"a".repeat(800), &"b".repeat(800), "c"]);
        // 801 char, lalu 1602 >= 1400: chunk tutup di baris 2.
        assert_eq!(chunk_ranges(&long), vec![(0, 2), (2, 1)]);
        assert!(chunk_ranges(&[]).is_empty());
    }

    #[test]
    fn posisi_baris_kosong_dijaga() {
        let src = lines(&["satu", "", "  ", "dua"]);
        let r = translate_with(
            &src,
            "en",
            |texts, _| {
                assert_eq!(texts, lines(&["satu", "dua"]).as_slice());
                Ok((lines(&["one", "two"]), "id".into()))
            },
            |_, _| Err("tidak boleh kepakai".into()),
        )
        .unwrap();
        assert_eq!(r.lines, lines(&["one", "", "", "two"]));
        assert_eq!(r.source_lang, "id");
        assert_eq!(r.via, "Google Translate");
        assert!(!r.same_language);
    }

    #[test]
    fn bahasa_sama_ditandai() {
        let r = translate_with(
            &lines(&["halo"]),
            "id",
            |_, _| Ok((lines(&["halo"]), "id".into())),
            |_, _| Err("x".into()),
        )
        .unwrap();
        assert!(r.same_language);
    }

    #[test]
    fn gtx_gagal_jatuh_mymemory_per_baris() {
        let r = translate_with(
            &lines(&["satu", "dua"]),
            "en",
            |_, _| Err("HTTP 429".into()),
            |t, _| Ok(format!("{t}!")),
        )
        .unwrap();
        assert_eq!(r.lines, lines(&["satu!", "dua!"]));
        assert_eq!(r.via, "MyMemory");
    }

    #[test]
    fn dua_layanan_gagal_error_jujur() {
        let r = translate_with(
            &lines(&["satu"]),
            "en",
            |_, _| Err("HTTP 429".into()),
            |_, _| Err("MyMemory menolak".into()),
        );
        assert_eq!(r.unwrap_err(), "MyMemory menolak");
    }

    #[test]
    fn jumlah_baris_beda_ditolak() {
        let r = translate_with(
            &lines(&["satu", "dua"]),
            "en",
            |_, _| Ok((lines(&["gabung"]), "id".into())),
            |_, _| Err("x".into()),
        );
        assert!(r.is_err());
    }

    #[test]
    fn parse_gtx_segmen_dan_bahasa_sumber() {
        let v: Value = serde_json::from_str(
            r#"[[["Halo ","Hello ",null,null,3],["dunia","world",null,null,3]],null,"en"]"#,
        )
        .unwrap();
        let (joined, source) = parse_gtx(&v).unwrap();
        assert_eq!(joined, "Halo dunia");
        assert_eq!(source, "en");
        assert!(parse_gtx(&serde_json::json!([null])).is_err());
    }

    #[test]
    fn parse_mymemory_tolak_kuota_dan_kosong() {
        let ok: Value =
            serde_json::from_str(r#"{"responseData":{"translatedText":"halo"}}"#).unwrap();
        assert_eq!(parse_my_memory(&ok).unwrap(), "halo");
        let quota: Value = serde_json::from_str(
            r#"{"responseData":{"translatedText":"QUERY LENGTH LIMIT EXCEEDED"}}"#,
        )
        .unwrap();
        assert!(parse_my_memory(&quota).is_err());
        assert!(parse_my_memory(&serde_json::json!({})).is_err());
    }

    /// Probe live manual (bukan CI): cargo test --lib
    /// probe_live -- --ignored. Bukti endpoint gtx masih
    /// jawab multiline dari VM, kayak probe APK v28.
    #[test]
    #[ignore]
    fn probe_live_gtx_multiline() {
        let r = translate(&lines(&["Hello world", "Good night"]), "id").unwrap();
        assert_eq!(r.lines.len(), 2);
        assert_eq!(r.source_lang, "en");
        assert!(!r.lines[0].is_empty());
        println!("probe: {:?} via {}", r.lines, r.via);
    }

    #[test]
    fn cache_persisten_maks_24_lru() {
        let dir = std::env::temp_dir().join(format!("oasis-trans-test-{}", std::process::id()));
        let path = dir.join("lyric-translations.json");
        let _ = std::fs::remove_dir_all(&dir);
        for i in 0..30 {
            cache_put_at(&path, &format!("k{i}"), lines(&[&format!("t{i}")]));
        }
        // 30 masuk, maks 24: k0..k5 terbuang, k29 ada.
        assert!(cached_at(&path, "k0").is_none());
        assert!(cached_at(&path, "k5").is_none());
        assert_eq!(cached_at(&path, "k29").unwrap(), lines(&["t29"]));
        // Tulis ulang k6 = paling baru, k7 yang terbuang berikut.
        cache_put_at(&path, "k6", lines(&["baru"]));
        cache_put_at(&path, "k30", lines(&["t30"]));
        assert_eq!(cached_at(&path, "k6").unwrap(), lines(&["baru"]));
        assert!(cached_at(&path, "k7").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
