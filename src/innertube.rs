use crate::model::{CardKind, HomeSection, PlaylistCard, Source, Track};
use serde_json::{json, Value};

// Kunci publik WEB_REMIX yang memang dikirim ke semua browser pengunjung
// music.youtube.com (sama seperti dipakai ytmusicapi). Bukan rahasia akun.
const WEB_REMIX_KEY: &str = "AIzaSyC9XL3ZjWddXya6X74dJoCTL-WEYFDNX30";
const WEB_REMIX_VER: &str = "1.20260114.03.00";
const UA_WEB: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
const PARAMS_SONGS: &str = "EgWKAQIIAWoKEAoQAxAEEAkQBQ==";
// Filter search "Video" (port APK v32 findMusicVideo): hasil berisi
// MV resmi MUSIC_VIDEO_TYPE_OMV, bukan lagu audio ATV.
const PARAMS_VIDEOS: &str = "EgWKAQIQAWoKEAoQAxAEEAkQBQ==";

#[derive(Clone, Debug)]
pub struct StreamInfo {
    pub url: String,
    pub mime: String,
    pub itag: i64,
    pub content_length: Option<u64>,
    pub duration_sec: f64,
    pub client: String,
    /// Bitrate rata-rata format (bps) dari adaptiveFormats
    /// server — data asli buat panel Audio Pipeline (batch
    /// 12, W1). None = server tidak kirim averageBitrate.
    pub bitrate: Option<i64>,
}

fn post_json(url: &str, body: &Value, headers: &[(&str, &str)]) -> Result<Value, String> {
    let agent = crate::http_agent();
    let mut req = agent.post(url).header("Content-Type", "application/json");
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let mut resp = req.send_json(body).map_err(|e| format!("jaringan: {e}"))?;
    let data = resp
        .body_mut()
        .read_json::<Value>()
        .map_err(|e| format!("respons tidak terbaca: {e}"))?;
    // Visitor dari SEMUA respons (fix19 #5): search/home/
    // browse/player — bukan cuma search. Satu choke point
    // ini cukup, semua endpoint innertube lewat sini.
    if let Some(v) = data
        .pointer("/responseContext/visitorData")
        .and_then(|v| v.as_str())
    {
        remember_visitor(v);
    }
    Ok(data)
}

/// VisitorData terakhir dari respons YouTube (pola APK v23):
/// syarat player tidak kena bot-wall. Dulu visitor cuma
/// ditangkap dari respons search (actions.rs) dan kalau
/// null, stream_url() memanggil fetch_visitor() TIAP kali
/// (satu round-trip tambahan tiap play + tiap refresh).
/// Sekarang: post_json() menangkap visitorData dari semua
/// respons ke cache proses ini; stream_url() memakai cache,
/// dan pemanasan sekali sebelum play kalau cache kosong.
static VISITOR_CACHE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

pub fn remember_visitor(v: &str) {
    if v.is_empty() {
        return;
    }
    if let Ok(mut g) = VISITOR_CACHE.lock() {
        *g = Some(v.to_string());
    }
}

pub fn cached_visitor() -> Option<String> {
    VISITOR_CACHE.lock().ok().and_then(|g| g.clone())
}

/// Pemanasan visitor sekali sebelum play (pola APK v23):
/// kalau cache sudah ada, langsung dipakai (tanpa
/// round-trip); kalau kosong, fetch_visitor() sekali dan
/// simpan ke cache buat play + refresh berikutnya.
pub fn warmup_visitor() -> Option<String> {
    if let Some(v) = cached_visitor() {
        return Some(v);
    }
    let v = fetch_visitor();
    if let Some(v) = &v {
        remember_visitor(v);
    }
    v
}

fn search_data(query: &str, params: &str) -> Result<Value, String> {
    let body = json!({
        "context": {"client": {
            "clientName": "WEB_REMIX", "clientVersion": WEB_REMIX_VER,
            "hl": "en", "gl": "ID", "utcOffsetMinutes": 420
        }},
        "query": query,
        "params": params
    });
    let url = format!(
        "https://music.youtube.com/youtubei/v1/search?key={WEB_REMIX_KEY}&prettyPrint=false"
    );
    post_json(
        &url,
        &body,
        &[
            ("User-Agent", UA_WEB),
            ("Origin", "https://music.youtube.com"),
            ("Referer", "https://music.youtube.com/"),
            ("X-YouTube-Client-Name", "67"),
            ("X-YouTube-Client-Version", WEB_REMIX_VER),
        ],
    )
}

pub fn search(query: &str) -> Result<(Vec<Track>, Option<String>), String> {
    let data = search_data(query, PARAMS_SONGS)?;
    let visitor = data
        .pointer("/responseContext/visitorData")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let tracks = parse_search(&data);
    if tracks.is_empty() {
        if let Some(err) = data.pointer("/error/message").and_then(|v| v.as_str()) {
            return Err(format!("YouTube Music menolak: {err}"));
        }
    }
    Ok((tracks, visitor))
}

/// Ambil visitorData segar (syarat player tidak kena bot-wall).
pub fn fetch_visitor() -> Option<String> {
    search("music").ok().and_then(|(_, v)| v)
}

pub fn parse_search(data: &Value) -> Vec<Track> {
    let mut items: Vec<&Value> = Vec::new();
    collect_renderers(data, &mut items);
    let mut out: Vec<Track> = Vec::new();
    for item in items {
        if let Some(t) = parse_item(item) {
            if !out.iter().any(|x: &Track| x.key() == t.key()) {
                out.push(t);
            }
        }
    }
    out
}

fn collect_renderers<'a>(v: &'a Value, out: &mut Vec<&'a Value>) {
    match v {
        Value::Object(map) => {
            if let Some(item) = map.get("musicResponsiveListItemRenderer") {
                out.push(item);
            }
            for child in map.values() {
                collect_renderers(child, out);
            }
        }
        Value::Array(arr) => {
            for child in arr {
                collect_renderers(child, out);
            }
        }
        _ => {}
    }
}

fn runs(col: &Value) -> Vec<String> {
    col.pointer("/musicResponsiveListItemFlexColumnRenderer/text/runs")
        .and_then(|r| r.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|r| {
                    r.get("text")
                        .and_then(|t| t.as_str())
                        .map(|s| s.to_string())
                })
                .collect()
        })
        .unwrap_or_default()
}

fn parse_item(item: &Value) -> Option<Track> {
    let video_id = item
        .pointer("/playlistItemData/videoId")
        .and_then(|v| v.as_str())?
        .to_string();
    let cols = item.get("flexColumns")?.as_array()?;
    let title = runs(cols.first()?).join("");
    if title.trim().is_empty() {
        return None;
    }
    // Kolom kedua: "Artis • Album • 3:57" (album kadang tidak ada)
    let joined = cols.get(1).map(|c| runs(c).join("")).unwrap_or_default();
    let sub: Vec<String> = joined
        .split('•')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let mut artist = String::new();
    let mut album = String::new();
    let mut duration = 0f64;
    for (i, part) in sub.iter().enumerate() {
        let part = part.trim();
        if let Some(d) = crate::parse_dur_text(part) {
            duration = d;
        } else if part.contains("pemutaran") || part.contains("views") || part.contains("plays") {
            // Home: kolom kedua "Artis • 165 jt pemutaran" — jumlah
            // putar, bukan album (dulu tampil jadi album palsu).
            continue;
        } else if i == 0 {
            artist = part.to_string();
        } else if album.is_empty() {
            album = part.to_string();
        }
    }
    if album.is_empty() {
        // Home: album ada di flexColumn ketiga. Durasi memang tidak
        // dikirim server buat Home (probe live 2026-12-10: tidak ada
        // fixedColumns), jadi duration tetap 0 = tidak diketahui,
        // UI menampilkan --:-- dan terisi sesudah stream diambil.
        album = cols
            .get(2)
            .map(|c| runs(c).join(""))
            .unwrap_or_default()
            .trim()
            .to_string();
    }
    if duration == 0.0 {
        // Playlist/Home: durasi di fixedColumns, format lokal "4.11".
        if let Some(fixed) = item.get("fixedColumns").and_then(|f| f.as_array()) {
            for col in fixed {
                let txt: String = col
                    .pointer("/musicResponsiveListItemFixedColumnRenderer/text/runs")
                    .and_then(|r| r.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|r| r.get("text").and_then(|t| t.as_str()))
                            .collect()
                    })
                    .unwrap_or_default();
                let norm = txt.trim().replace('.', ":");
                if let Some(d) = crate::parse_dur_text(&norm) {
                    duration = d;
                    break;
                }
            }
        }
    }
    let cover_url = item
        .pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails")
        .and_then(|t| t.as_array())
        .and_then(|arr| arr.last())
        .and_then(|t| t.get("url"))
        .and_then(|u| u.as_str())
        // Thumbnail terbesar dari YTM bisa 544px; yang ditampilkan maks
        // cover nowbar 56px + SMTC. Minta 240 saja (audit RAM 2026-12-10).
        .map(|s| crate::cover_url_sized(s, 544));
    Some(Track {
        title: title.trim().to_string(),
        artist,
        album,
        duration_sec: duration,
        cover_url,
        source: Source::YouTube { video_id },
    })
}

struct PlayerClient {
    name: &'static str,
    client: Value,
    ua: &'static str,
}

fn player_clients() -> Vec<PlayerClient> {
    // URUTAN PENTING (probe 2026-12-10, 3 lagu): URL stream
    // ANDROID_VR dan IOS cuma bisa diambil 1 MiB pertama, sesudah itu
    // googlevideo balas 403 persis di byte 1048576, jadi lagu
    // kepotong di tengah (~65 detik di 128 kbps) lalu auto-next.
    // VISIONOS lolos chunk @1MiB, @2MiB, dan chunk terakhir.
    // ANDROID_MUSIC minta login, WEB_REMIX/TVHTML5 UNPLAYABLE tanpa
    // potoken, jadi tidak dipakai.
    vec![
        PlayerClient {
            name: "VISIONOS",
            ua: UA_WEB,
            client: json!({
                "clientName": "VISIONOS", "clientVersion": "1.02",
                "deviceMake": "Apple", "deviceModel": "RealityDevice17,1",
                "osName": "visionOS", "osVersion": "26.5.23O471",
                "hl": "en", "gl": "ID", "utcOffsetMinutes": 420
            }),
        },
        PlayerClient {
            name: "IOS",
            ua: "com.google.ios.youtube/21.02.3 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X)",
            client: json!({
                "clientName": "IOS", "clientVersion": "21.02.3",
                "deviceMake": "Apple", "deviceModel": "iPhone16,2",
                "osName": "iOS", "osVersion": "18.3.2.21D82",
                "hl": "en", "gl": "ID", "utcOffsetMinutes": 420,
                "userAgent": "com.google.ios.youtube/21.02.3 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X)"
            }),
        },
        PlayerClient {
            name: "ANDROID_VR",
            ua: "com.google.android.apps.youtube.vr.oculus/1.65.10 (Linux; U; Android 12L; eureka-user Build/SQ3A.220605.009.A1) gzip",
            client: json!({
                "clientName": "ANDROID_VR", "clientVersion": "1.65.10",
                "deviceMake": "Oculus", "deviceModel": "Quest 3",
                "osName": "Android", "osVersion": "12L",
                "hl": "en", "gl": "ID", "utcOffsetMinutes": 420,
                "userAgent": "com.google.android.apps.youtube.vr.oculus/1.65.10 (Linux; U; Android 12L; eureka-user Build/SQ3A.220605.009.A1) gzip"
            }),
        },
    ]
}

/// Ambil URL stream audio langsung. Coba beberapa client berurutan;
/// error terakhir dikembalikan apa adanya buat ditampilkan ke user.
/// Cap bitrate kualitas streaming Settings (APK): 0=tanpa
/// cap (Tinggi), Hemat 64k, Standar 128k. Format di atas cap
/// tetap cadangan kalau tidak ada yang di bawah cap.
pub static MAX_BITRATE: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
pub fn set_quality(q: u8) {
    let cap = match q {
        0 => 64_000,
        1 => 128_000,
        _ => 0,
    };
    MAX_BITRATE.store(cap, std::sync::atomic::Ordering::Relaxed);
}

pub fn stream_url(video_id: &str, visitor: Option<&str>) -> Result<StreamInfo, String> {
    let visitor_owned;
    let visitor = match visitor {
        Some(v) if !v.is_empty() => Some(v),
        _ => {
            // Cache dulu (sudah hangat dari respons
            // search/home/browse/player sebelumnya); kalau
            // kosong, pemanasan sekali (bukan tiap panggil).
            visitor_owned = warmup_visitor();
            visitor_owned.as_deref()
        }
    };
    let mut last_err = String::from("stream tidak didapat");
    for pc in player_clients() {
        match try_player(&pc, video_id, visitor) {
            Ok(info) => {
                // URL yang cuma lolos 1 MiB pertama = lagu kepotong.
                // Buktikan byte sesudah 1 MiB bisa diambil; kalau
                // ditolak, coba client berikutnya, jangan diterima.
                if url_reaches_past_1mib(&info) {
                    return Ok(info);
                }
                last_err = format!("{}: URL stream ditolak sesudah 1 MiB", pc.name);
            }
            Err(e) => last_err = format!("{}: {e}", pc.name),
        }
    }
    Err(last_err)
}

/// Cek 1 byte di offset 1 MiB: batas persis tempat URL client
/// tertentu mulai balas 403 (probe 2026-12-10). Lagu pendek di bawah
/// 1 MiB tidak perlu dicek.
///
/// Bedakan URL mentok vs gangguan sesaat (fix19 #3): dulu error
/// APA PUN saat validasi — termasuk gangguan jaringan sesaat —
/// menolak URL itu, lalu client berikutnya dicoba dengan nasib
/// yang sama, sampai stream_url() gagal total ("stream gagal
/// diambil"). Sekarang: 403/410 dan 4xx lain = URL memang mentok,
/// tolak langsung; 429/5xx/gangguan transport/timeout = coba ulang
/// validasi (maks 3x, jeda 300/600 ms). Kalau sesudah 3x masih
/// tidak tuntas (jaringan benar-benar tidak bisa memastikan),
/// URL tetap DIPAKAI — menolaknya lebih buruk (lagu gagal mulai),
/// sementara kalau ternyata mentok, refresh latar (fix19 #2)
/// menanganinya di tengah lagu dengan buffer menahan.
fn url_reaches_past_1mib(info: &StreamInfo) -> bool {
    if !matches!(info.content_length, Some(c) if c > 1024 * 1024) {
        return true;
    }
    let mut attempt = 0u32;
    loop {
        attempt += 1;
        match crate::http_agent()
            .get(&info.url)
            .header("Range", "bytes=1048576-1048576")
            .call()
        {
            Ok(_) => return true,
            Err(e) => {
                if !validation_transient(&e) {
                    // 403/410/4xx lain: URL memang mentok.
                    return false;
                }
                if attempt >= 3 {
                    // Tidak tuntas, bukan bukti mentok: pakai
                    // saja + catat, biar jejaknya ada di log.
                    crate::settings::log_error(&format!(
                        "validasi 1 MiB tidak tuntas sesudah {attempt}x (jaringan: {e}), URL tetap dipakai"
                    ));
                    return true;
                }
                std::thread::sleep(std::time::Duration::from_millis(300 * attempt as u64));
            }
        }
    }
}

/// Gangguan sesaat (boleh coba ulang validasi): 429/5xx dan
/// semua error non-status (Io/timeout/DNS/TLS/dll). BUKAN
/// sesaat: 4xx lain — 403/410 = URL mentok di 1 MiB,
/// 404 = sumber sudah tidak ada.
fn validation_transient(e: &ureq::Error) -> bool {
    match e {
        ureq::Error::StatusCode(code) => *code == 429 || *code >= 500,
        _ => true,
    }
}

/// Ambil stream dari satu client tertentu (probe/diagnosis).
pub fn stream_url_client(
    name: &str,
    video_id: &str,
    visitor: Option<&str>,
) -> Result<StreamInfo, String> {
    let pc = player_clients()
        .into_iter()
        .find(|c| c.name == name)
        .ok_or("client tidak dikenal")?;
    try_player(&pc, video_id, visitor)
}

fn try_player(
    pc: &PlayerClient,
    video_id: &str,
    visitor: Option<&str>,
) -> Result<StreamInfo, String> {
    let mut client = pc.client.clone();
    let mut headers: Vec<(&str, &str)> = vec![("User-Agent", pc.ua)];
    if let Some(v) = visitor {
        client["visitorData"] = json!(v);
        headers.push(("X-Goog-Visitor-Id", v));
    }
    let body = json!({
        "context": {"client": client},
        "videoId": video_id,
        "playbackContext": {"contentPlaybackContext": {"html5Preference": "HTML5_PREF_WANTS"}},
        "racyCheckOk": true,
        "contentCheckOk": true
    });
    let data = post_json(
        "https://www.youtube.com/youtubei/v1/player?prettyPrint=false",
        &body,
        &headers,
    )?;
    parse_player(&data, pc.name)
}

pub fn parse_player(data: &Value, client_name: &str) -> Result<StreamInfo, String> {
    let status = data
        .pointer("/playabilityStatus/status")
        .and_then(|v| v.as_str())
        .unwrap_or("?");
    if status != "OK" {
        let reason = data
            .pointer("/playabilityStatus/reason")
            .and_then(|v| v.as_str())
            .unwrap_or(status);
        return Err(format!("{status} ({reason})"));
    }
    let duration = data
        .pointer("/videoDetails/lengthSeconds")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0);
    let formats = data
        .pointer("/streamingData/adaptiveFormats")
        .and_then(|v| v.as_array())
        .ok_or("tidak ada adaptiveFormats")?;
    // Audio saja, URL langsung (bukan cipher). WAJIB utamakan audio/mp4
    // (m4a/AAC itag 140): decoder symphonia tidak punya codec opus, jadi
    // webm/opus itag 251 ditolak "The format of the data has not been
    // recognized" (terbukti di laptop Mr Wan 2026-12-10 03:36 WIB).
    // Di dalam keluarga mime yang sama, bitrate tertinggi yang menang.
    let mut best: Option<&Value> = None;
    let mut best_score = i64::MIN;
    for f in formats {
        let mime = f.get("mimeType").and_then(|v| v.as_str()).unwrap_or("");
        if !mime.starts_with("audio/") || f.get("url").is_none() {
            continue;
        }
        let br = f
            .get("averageBitrate")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        let family = if mime.starts_with("audio/mp4") {
            2_000_000
        } else if mime.starts_with("audio/mpeg") || mime.starts_with("audio/ogg") {
            1_000_000
        } else {
            0
        };
        let cap = MAX_BITRATE.load(std::sync::atomic::Ordering::Relaxed);
        let over = if cap > 0 && br > cap { 500_000 } else { 0 };
        let score = family + br - over;
        if score > best_score {
            best_score = score;
            best = Some(f);
        }
    }
    let f = best.ok_or("tidak ada format audio ber-URL langsung")?;
    Ok(StreamInfo {
        url: f
            .get("url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        mime: f
            .get("mimeType")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        itag: f.get("itag").and_then(|v| v.as_i64()).unwrap_or(0),
        content_length: f
            .get("contentLength")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<u64>().ok()),
        duration_sec: duration,
        client: client_name.to_string(),
        bitrate: f.get("averageBitrate").and_then(|v| v.as_i64()),
    })
}

fn browse(browse_id: &str) -> Result<Value, String> {
    browse_params(browse_id, None)
}

fn browse_params(browse_id: &str, params: Option<&str>) -> Result<Value, String> {
    let mut body = json!({
        "context": {"client": {
            "clientName": "WEB_REMIX", "clientVersion": WEB_REMIX_VER,
            "hl": "id", "gl": "ID", "utcOffsetMinutes": 420
        }},
        "browseId": browse_id
    });
    if let Some(p) = params {
        body["params"] = json!(p);
    }
    let url = format!(
        "https://music.youtube.com/youtubei/v1/browse?key={WEB_REMIX_KEY}&prettyPrint=false"
    );
    post_json(
        &url,
        &body,
        &[
            ("User-Agent", UA_WEB),
            ("Origin", "https://music.youtube.com"),
            ("Referer", "https://music.youtube.com/"),
            ("X-YouTube-Client-Name", "67"),
            ("X-YouTube-Client-Version", WEB_REMIX_VER),
        ],
    )
}

/// Home rekomendasi tanpa login. Probe 2026-12-10: FEmusic_home kebuka
/// tanpa akun, isinya seksi umum ("Mix lagu" 20 lagu, "Throwbacks"
/// 10 playlist). Ini BUKAN rekomendasi personal; personal butuh login
/// Google, dan UI harus bilang begitu apa adanya.
pub fn home() -> Result<Vec<HomeSection>, String> {
    let data = browse("FEmusic_home")?;
    let sections = parse_home(&data);
    if sections.is_empty() {
        if let Some(err) = data.pointer("/error/message").and_then(|v| v.as_str()) {
            return Err(format!("YouTube Music menolak: {err}"));
        }
        return Err("Home kosong dari YouTube Music".into());
    }
    Ok(sections)
}

/// Urutan prioritas seksi Home kaya (batch 10, INVESTIGASI.md
/// §7): seksi Home lama dulu (Mix lagu, Throwbacks), lalu
/// Trending, Album & single terbaru, Artis teratas, Album
/// teratas, Episode populer, Tangga lagu video, Genre, Video
/// musik terbaru. Judul tidak dikenal = 99 (tetap tampil di
/// belakang, urutan server dipertahankan).
fn rich_rank(title: &str) -> usize {
    match title {
        "Trending" => 3,
        "Album & single terbaru" => 4,
        "Artis teratas" => 5,
        "Album teratas" => 6,
        "Episode populer" => 7,
        "Tangga lagu video" => 8,
        "Genre" => 9,
        "Video musik terbaru" => 10,
        _ => 99,
    }
}

/// Susun seksi Home kaya dari seksi dasar + seksi tambahan
/// (Explore/Charts): dasar utuh di depan sesuai urutan server,
/// tambahan diurutkan per rich_rank (stabil — urutan server
/// dipertahankan bila rank sama), duplikat judul dibuang (dasar
/// menang). Pure, dites unit dari fixture asli.
pub fn order_rich_sections(
    base: Vec<HomeSection>,
    extra: Vec<HomeSection>,
) -> Vec<HomeSection> {
    let mut out: Vec<HomeSection> = base;
    let mut ranked: Vec<(usize, usize, HomeSection)> = extra
        .into_iter()
        .enumerate()
        .map(|(i, s)| (rich_rank(&s.title), i, s))
        .collect();
    ranked.sort_by_key(|(r, i, _)| (*r, *i));
    for (_, _, s) in ranked {
        if s.title.trim().is_empty() {
            continue;
        }
        if out.iter().any(|x| x.title == s.title) {
            continue;
        }
        out.push(s);
    }
    out
}

/// Home kaya tamu (batch 10 "perkaja isi"): home() + Explore
/// (FEmusic_explore) + Charts (FEmusic_charts), urutan
/// INVESTIGASI.md §7. Endpoint gagal = seksi itu dilewati +
/// dicatat ke error.log, bukan fatal; error hanya kalau SEMUA
/// endpoint gagal (UI menampilkan pesan jujur seperti home()).
/// TIDAK MASUK: podcast MPSP (belum ada halaman detailnya),
/// daftar lagu Top Songs Charts (tidak ada di respons tamu),
/// liked-playlists tamu (halaman login-gate, kosong).
pub fn home_rich() -> Result<Vec<HomeSection>, String> {
    home_rich_with(None)
}

/// Home kaya dengan sesi login: dasar = home_personal (gagal =
/// jatuh ke home() tamu), Explore + Charts lewat browse_auth.
/// Belum dipanggil dari mana pun (load_home tamu memakai
/// home_rich()); disiapkan buat wiring login berikutnya.
pub fn home_rich_auth(cookie: &str) -> Result<Vec<HomeSection>, String> {
    home_rich_with(Some(cookie))
}

fn home_rich_with(cookie: Option<&str>) -> Result<Vec<HomeSection>, String> {
    let mut last_err = String::from("Home tidak bisa dimuat");
    let base: Vec<HomeSection> = match cookie {
        Some(c) => match home_personal(c) {
            Ok(s) => s,
            Err(e) => {
                last_err = e.clone();
                crate::settings::log_error(&format!("home_rich: home_personal gagal: {e}"));
                match home() {
                    Ok(s) => s,
                    Err(e2) => {
                        last_err = e2;
                        Vec::new()
                    }
                }
            }
        },
        None => match home() {
            Ok(s) => s,
            Err(e) => {
                last_err = e;
                Vec::new()
            }
        },
    };
    let mut extra: Vec<HomeSection> = Vec::new();
    for bid in ["FEmusic_explore", "FEmusic_charts"] {
        let res = match cookie {
            Some(c) => browse_auth(bid, c),
            None => browse(bid),
        };
        match res {
            Ok(data) => extra.extend(parse_home(&data)),
            Err(e) => {
                crate::settings::log_error(&format!("home_rich: {bid} gagal: {e}"));
            }
        }
    }
    let out = order_rich_sections(base, extra);
    if out.is_empty() {
        return Err(last_err);
    }
    Ok(out)
}

pub fn parse_home(data: &Value) -> Vec<HomeSection> {
    let mut shelves: Vec<&Value> = Vec::new();
    collect_shelves(data, &mut shelves);
    let mut out = Vec::new();
    for shelf in shelves {
        let title = shelf
            .pointer("/header/musicCarouselShelfBasicHeaderRenderer/title/runs")
            .and_then(|r| r.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|r| r.get("text").and_then(|t| t.as_str()))
                    .collect::<String>()
            })
            .unwrap_or_default();
        let mut section = HomeSection {
            title: title.trim().to_string(),
            ..Default::default()
        };
        if let Some(contents) = shelf.get("contents").and_then(|c| c.as_array()) {
            for item in contents {
                if let Some(resp) = item.get("musicResponsiveListItemRenderer") {
                    if let Some(t) = parse_item(resp) {
                        if !section.songs.iter().any(|x: &Track| x.key() == t.key()) {
                            section.songs.push(t);
                        }
                    } else if let Some(c) = parse_responsive_card(resp) {
                        // Baris tanpa videoId: kartu album/artis
                        // (Charts). Artis pisah ke section.artists.
                        if c.kind == CardKind::Artist {
                            section.artists.push(c);
                        } else {
                            section.playlists.push(c);
                        }
                    }
                } else if let Some(card) = item.get("musicTwoRowItemRenderer") {
                    if let Some(c) = parse_playlist_card(card) {
                        if c.kind == CardKind::Artist {
                            section.artists.push(c);
                        } else {
                            section.playlists.push(c);
                        }
                    }
                } else if let Some(ep) = item.get("musicMultiRowListItemRenderer") {
                    // Episode podcast (Explore "Episode populer"):
                    // masuk songs sebagai Track yang bisa diputar.
                    if let Some(t) = parse_episode_track(ep) {
                        if !section.songs.iter().any(|x: &Track| x.key() == t.key()) {
                            section.songs.push(t);
                        }
                    }
                }
            }
        }
        if !section.songs.is_empty() || !section.playlists.is_empty() || !section.artists.is_empty() {
            out.push(section);
        }
    }
    out
}

fn collect_shelves<'a>(v: &'a Value, out: &mut Vec<&'a Value>) {
    match v {
        Value::Object(map) => {
            if let Some(shelf) = map.get("musicCarouselShelfRenderer") {
                out.push(shelf);
                return; // isi shelf tidak perlu ditelusuri lagi
            }
            for child in map.values() {
                collect_shelves(child, out);
            }
        }
        Value::Array(arr) => {
            for child in arr {
                collect_shelves(child, out);
            }
        }
        _ => {}
    }
}

/// Kartu dari `musicTwoRowItemRenderer` (batch 10 "perkaja isi"):
/// playlist VL, album MPRE, artis UC (browseEndpoint), atau video
/// OMV (watchEndpoint, tanpa browseId). MPSP (podcast) dan prefix
/// lain dilewati jujur — tidak ada jalur detailnya di desktop,
/// jangan diklik lalu kosong.
fn parse_playlist_card(item: &Value) -> Option<PlaylistCard> {
    let runs_text = |path: &str| -> String {
        item.pointer(path)
            .and_then(|r| r.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|r| r.get("text").and_then(|t| t.as_str()))
                    .collect::<String>()
            })
            .unwrap_or_default()
    };
    let cover_url = item
        .pointer("/thumbnailRenderer/musicThumbnailRenderer/thumbnail/thumbnails")
        .and_then(|t| t.as_array())
        .and_then(|arr| arr.last())
        .and_then(|t| t.get("url"))
        .and_then(|u| u.as_str())
        .map(|s| crate::cover_url_sized(s, 544));
    // (a) browseEndpoint: VL playlist, MPRE album, UC artis.
    if let Some(browse_id) = item
        .pointer("/navigationEndpoint/browseEndpoint/browseId")
        .and_then(|v| v.as_str())
    {
        let kind = if browse_id.starts_with("VL") {
            CardKind::Playlist
        } else if browse_id.starts_with("MPRE") {
            CardKind::Album
        } else if browse_id.starts_with("UC") {
            CardKind::Artist
        } else {
            return None;
        };
        let title = runs_text("/title/runs");
        if title.trim().is_empty() {
            return None;
        }
        return Some(PlaylistCard {
            title: title.trim().to_string(),
            subtitle: runs_text("/subtitle/runs").trim().to_string(),
            browse_id: browse_id.to_string(),
            cover_url,
            kind,
            video_id: None,
        });
    }
    // (b) watchEndpoint: kartu video (Explore "Video musik
    // terbaru", tipe OMV). Tidak punya browseId — kunci dari
    // videoId, bukan "pl:" kosong.
    if let Some(video_id) = item
        .pointer("/navigationEndpoint/watchEndpoint/videoId")
        .and_then(|v| v.as_str())
    {
        let vtype = item
            .pointer("/navigationEndpoint/watchEndpoint/watchEndpointMusicSupportedConfigs/watchEndpointMusicConfig/musicVideoType")
            .and_then(|v| v.as_str());
        if let Some(t) = vtype {
            if t != "MUSIC_VIDEO_TYPE_OMV" {
                return None;
            }
        }
        let title = runs_text("/title/runs");
        if title.trim().is_empty() {
            return None;
        }
        return Some(PlaylistCard {
            title: title.trim().to_string(),
            subtitle: runs_text("/subtitle/runs").trim().to_string(),
            browse_id: String::new(),
            cover_url,
            kind: CardKind::Video,
            video_id: Some(video_id.to_string()),
        });
    }
    None
}

/// Kartu dari `musicResponsiveListItemRenderer` TANPA videoId
/// (Charts "Album teratas" MPRE / "Artis teratas" UC): baris
/// list yang bukan lagu, melainkan kartu browseEndpoint.
/// Baris DENGAN videoId = lagu (parse_item), bukan kartu.
/// MPSP (acara podcast) dilewati — belum ada halaman detail
/// podcast di desktop.
fn parse_responsive_card(item: &Value) -> Option<PlaylistCard> {
    if item
        .pointer("/playlistItemData/videoId")
        .and_then(|v| v.as_str())
        .is_some()
    {
        return None;
    }
    let browse_id = item
        .pointer("/navigationEndpoint/browseEndpoint/browseId")
        .and_then(|v| v.as_str())?;
    let kind = if browse_id.starts_with("MPRE") {
        CardKind::Album
    } else if browse_id.starts_with("UC") {
        CardKind::Artist
    } else if browse_id.starts_with("VL") {
        CardKind::Playlist
    } else {
        return None;
    };
    let cols = item.get("flexColumns")?.as_array()?;
    let title = runs(cols.first()?).join("");
    if title.trim().is_empty() {
        return None;
    }
    let subtitle = cols.get(1).map(|c| runs(c).join("")).unwrap_or_default();
    let cover_url = item
        .pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails")
        .and_then(|t| t.as_array())
        .and_then(|arr| arr.last())
        .and_then(|t| t.get("url"))
        .and_then(|u| u.as_str())
        .map(|s| crate::cover_url_sized(s, 544));
    Some(PlaylistCard {
        title: title.trim().to_string(),
        subtitle: subtitle.trim().to_string(),
        browse_id: browse_id.to_string(),
        cover_url,
        kind,
        video_id: None,
    })
}

/// Episode podcast dari `musicMultiRowListItemRenderer` (Explore
/// "Episode populer") sebagai Track yang bisa diputar: videoId
/// dari onTap.watchEndpoint, durasi dari
/// playbackProgress.durationText ("1 j, 2 mnt"), artis = nama
/// acara (secondTitle). Bukan episode (tipe lain / tanpa
/// videoId) = None — seksi didrop jujur, bukan diisi lagu palsu.
fn parse_episode_track(item: &Value) -> Option<Track> {
    let vtype = item
        .pointer("/onTap/watchEndpoint/watchEndpointMusicSupportedConfigs/watchEndpointMusicConfig/musicVideoType")
        .and_then(|v| v.as_str());
    if let Some(t) = vtype {
        if t != "MUSIC_VIDEO_TYPE_PODCAST_EPISODE" {
            return None;
        }
    }
    let video_id = item
        .pointer("/onTap/watchEndpoint/videoId")
        .and_then(|v| v.as_str())?
        .to_string();
    let title = runs_text_at(item, "/title/runs");
    if title.trim().is_empty() {
        return None;
    }
    let artist = runs_text_at(item, "/secondTitle/runs")
        .trim()
        .to_string();
    let duration = item
        .pointer("/playbackProgress/musicPlaybackProgressRenderer/durationText/runs")
        .and_then(|r| r.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|r| r.get("text").and_then(|t| t.as_str()))
                .collect::<String>()
        })
        .and_then(|s| crate::parse_dur_id_text(&s))
        .unwrap_or(0.0);
    let cover_url = item
        .pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails")
        .and_then(|t| t.as_array())
        .and_then(|arr| arr.last())
        .and_then(|t| t.get("url"))
        .and_then(|u| u.as_str())
        .map(|s| crate::cover_url_sized(s, 544));
    Some(Track {
        title: title.trim().to_string(),
        artist,
        album: String::new(),
        duration_sec: duration,
        cover_url,
        source: Source::YouTube { video_id },
    })
}

/// Kategori mood/genre server (port APK Innertube.categories,
/// dipakai Playlist Builder langkah kategori + Home chip).
/// Judul + params halaman kategori itu; warna server tidak
/// dipakai desktop.
#[derive(Clone, Debug, PartialEq)]
pub struct Category {
    pub title: String,
    pub params: String,
}

pub fn categories() -> Result<Vec<Category>, String> {
    let data = browse("FEmusic_moods_and_genres")?;
    let mut out: Vec<Category> = Vec::new();
    collect_categories(&data, &mut out);
    if out.is_empty() {
        if let Some(err) = data.pointer("/error/message").and_then(|v| v.as_str()) {
            return Err(format!("YouTube Music menolak: {err}"));
        }
        return Err("Kategori kosong dari YouTube Music".into());
    }
    Ok(out)
}

fn collect_categories(v: &Value, out: &mut Vec<Category>) {
    match v {
        Value::Object(map) => {
            if let Some(b) = map.get("musicNavigationButtonRenderer") {
                let title = b
                    .pointer("/buttonText/runs")
                    .and_then(|r| r.as_array())
                    .and_then(|a| a.first())
                    .and_then(|r| r.get("text"))
                    .and_then(|t| t.as_str())
                    .unwrap_or("")
                    .to_string();
                let params = b
                    .pointer("/clickCommand/browseEndpoint/params")
                    .and_then(|p| p.as_str())
                    .unwrap_or("")
                    .to_string();
                if !title.trim().is_empty() && !params.is_empty() {
                    out.push(Category {
                        title: title.trim().to_string(),
                        params,
                    });
                }
            }
            for child in map.values() {
                collect_categories(child, out);
            }
        }
        Value::Array(arr) => {
            for child in arr {
                collect_categories(child, out);
            }
        }
        _ => {}
    }
}

/// Lagu dari halaman kategori mood/genre server (port APK
/// browseDetail FEmusic_moods_and_genres_category). Halaman
/// kategori ternyata berisi KARTU playlist (musicTwoRowItem),
/// bukan lagu langsung (probe VM 2026-12-12: "Santai" = 20+
/// kartu VL... tanpa satu pun musicResponsiveListItem) — jadi
/// ambil lagu dari 2 playlist pertama halaman itu lewat
/// playlist_tracks. Kalau suatu kategori berisi lagu langsung,
/// jalur parse_search dipakai.
pub fn category_tracks(params: &str) -> Result<Vec<Track>, String> {
    let data = browse_params("FEmusic_moods_and_genres_category", Some(params))?;
    let direct = parse_search(&data);
    if !direct.is_empty() {
        return Ok(direct);
    }
    let mut cards: Vec<PlaylistCard> = Vec::new();
    for s in parse_home(&data) {
        for c in s.playlists {
            if !cards.iter().any(|x| x.browse_id == c.browse_id) {
                cards.push(c);
            }
        }
    }
    if cards.is_empty() {
        if let Some(err) = data.pointer("/error/message").and_then(|v| v.as_str()) {
            return Err(format!("YouTube Music menolak: {err}"));
        }
        return Err("Kategori ini kosong atau tidak kebuka".into());
    }
    let mut out: Vec<Track> = Vec::new();
    let mut last_err = String::from("playlist kategori tidak kebuka");
    for card in cards.iter().take(2) {
        match playlist_tracks(&card.browse_id) {
            Ok(mut t) => out.append(&mut t),
            Err(e) => last_err = e,
        }
    }
    if out.is_empty() {
        return Err(format!("Kategori ini kosong: {last_err}"));
    }
    Ok(out)
}

/// Cover asli satu kategori (port APK v31 `categoryCover`):
/// cover playlist PERTAMA halaman kategori itu, bukan pinjam
/// Home. None = kategori tidak punya kartu bercover (pemanggil
/// memakai gradient jujur, bukan karangan).
pub fn category_cover(params: &str) -> Option<String> {
    let data = browse_params("FEmusic_moods_and_genres_category", Some(params)).ok()?;
    for s in parse_home(&data) {
        for c in s.playlists {
            if let Some(u) = c.cover_url {
                return Some(u);
            }
        }
    }
    None
}

/// Halaman artis (port APK v8, data NYATA saja): nama +
/// deskripsi + statistik + lagu teratas + album dari server.
/// Statistik (subscriber/audiens) hanya diisi kalau server
/// mengirim — tidak dikarang.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArtistPage {
    pub browse_id: String,
    pub name: String,
    pub description: String,
    pub stats: Vec<String>,
    pub cover_url: Option<String>,
    pub top_songs: Vec<Track>,
    pub albums: Vec<PlaylistCard>,
}

fn runs_text_at(v: &Value, path: &str) -> String {
    v.pointer(path)
        .and_then(|r| r.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|r| r.get("text").and_then(|t| t.as_str()))
                .collect::<String>()
        })
        .unwrap_or_default()
}

fn largest_thumb(v: &Value) -> Option<String> {
    v.pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails")
        .or_else(|| v.pointer("/thumbnail/thumbnails"))
        .and_then(|t| t.as_array())
        .and_then(|arr| arr.last())
        .and_then(|t| t.get("url"))
        .and_then(|u| u.as_str())
        .map(|s| crate::cover_url_sized(s, 544))
}

fn find_header<'a>(v: &'a Value) -> Option<&'a Value> {
    match v {
        Value::Object(map) => {
            if let Some(h) = map.get("musicImmersiveHeaderRenderer") {
                return Some(h);
            }
            for child in map.values() {
                if let Some(h) = find_header(child) {
                    return Some(h);
                }
            }
            None
        }
        Value::Array(arr) => arr.iter().filter_map(find_header).next(),
        _ => None,
    }
}

fn collect_stats(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Object(map) => {
            if let Some(runs) = map.get("runs").and_then(|r| r.as_array()) {
                let txt: String = runs
                    .iter()
                    .filter_map(|r| r.get("text").and_then(|t| t.as_str()))
                    .collect();
                let low = txt.to_lowercase();
                if (low.contains("subscriber")
                    || low.contains("pengikut")
                    || low.contains("pendengar")
                    || low.contains("bulanan")
                    || low.contains("monthly"))
                    && !txt.trim().is_empty()
                    && !out.iter().any(|x: &String| x == &txt)
                {
                    out.push(txt);
                }
            }
            for child in map.values() {
                collect_stats(child, out);
            }
        }
        Value::Array(arr) => {
            for child in arr {
                collect_stats(child, out);
            }
        }
        _ => {}
    }
}

fn collect_albums<'a>(v: &'a Value, out: &mut Vec<PlaylistCard>) {
    match v {
        Value::Object(map) => {
            if let Some(item) = map.get("musicTwoRowItemRenderer") {
                if let Some(bid) = item
                    .pointer("/navigationEndpoint/browseEndpoint/browseId")
                    .and_then(|x| x.as_str())
                {
                    if bid.starts_with("MPRE") {
                        let title = runs_text_at(item, "/title/runs");
                        if !title.trim().is_empty() {
                            out.push(PlaylistCard {
                                title: title.trim().to_string(),
                                subtitle: runs_text_at(item, "/subtitle/runs").trim().to_string(),
                                browse_id: bid.to_string(),
                                cover_url: largest_thumb(item),
                                kind: CardKind::Album,
                                video_id: None,
                            });
                        }
                    }
                }
            }
            for child in map.values() {
                collect_albums(child, out);
            }
        }
        Value::Array(arr) => {
            for child in arr {
                collect_albums(child, out);
            }
        }
        _ => {}
    }
}

/// Parse halaman artis dari JSON browse (murni, dites unit
/// dari fixture — tanpa jaringan).
pub fn parse_artist_page(browse_id: &str, data: &Value) -> ArtistPage {
    let mut page = ArtistPage {
        browse_id: browse_id.to_string(),
        ..Default::default()
    };
    if let Some(h) = find_header(data) {
        page.name = runs_text_at(h, "/title/runs").trim().to_string();
        page.description = runs_text_at(h, "/description/runs").trim().to_string();
        page.cover_url = largest_thumb(h);
        collect_stats(h, &mut page.stats);
    }
    if page.name.is_empty() {
        // Fallback: judul header pertama yang ketemu.
        page.name = data
            .pointer("/header/musicVisualHeaderRenderer/title/runs")
            .and_then(|r| r.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|r| r.get("text").and_then(|t| t.as_str()))
                    .collect::<String>()
            })
            .unwrap_or_default()
            .trim()
            .to_string();
    }
    let mut songs = parse_search(data);
    songs.truncate(10);
    page.top_songs = songs;
    let mut albums = Vec::new();
    collect_albums(data, &mut albums);
    // Dedupe album (server bisa mengulang carousel yang sama).
    let mut seen = std::collections::HashSet::new();
    page.albums = albums
        .into_iter()
        .filter(|a| seen.insert(a.browse_id.clone()))
        .collect();
    page
}

pub fn artist_page(browse_id: &str) -> Result<ArtistPage, String> {
    let data = browse(browse_id)?;
    let page = parse_artist_page(browse_id, &data);
    if page.name.is_empty() && page.top_songs.is_empty() && page.albums.is_empty() {
        if let Some(err) = data.pointer("/error/message").and_then(|v| v.as_str()) {
            return Err(format!("YouTube Music menolak: {err}"));
        }
        return Err("Halaman artis kosong dari YouTube Music".into());
    }
    Ok(page)
}

fn collect_artist_ids<'a>(v: &'a Value, name: &str, out: &mut Vec<(String, String)>) {
    match v {
        Value::Object(map) => {
            if let Some(text) = map.get("text").and_then(|t| t.as_str()) {
                if let Some(bid) = v
                    .pointer("/navigationEndpoint/browseEndpoint/browseId")
                    .and_then(|b| b.as_str())
                {
                    if bid.starts_with("UC") {
                        out.push((text.to_string(), bid.to_string()));
                    }
                }
            }
            for child in map.values() {
                collect_artist_ids(child, name, out);
            }
        }
        Value::Array(arr) => {
            for child in arr {
                collect_artist_ids(child, name, out);
            }
        }
        _ => {}
    }
}

/// Cari browseId channel artis dari nama (jalur masuk halaman
/// artis desktop: Track hanya menyimpan nama artis, bukan id).
/// Cocok nama persis dulu (case-insensitive), lalu yang
/// mengandung nama; terakhir UC pertama apa pun. Err kalau
/// tidak ada channel yang ketemu — bukan dikarang.
pub fn artist_search(name: &str) -> Result<String, String> {
    let data = search_data(name, "")?;
    let mut found: Vec<(String, String)> = Vec::new();
    collect_artist_ids(&data, name, &mut found);
    let want = name.trim().to_lowercase();
    if let Some((_, id)) = found.iter().find(|(t, _)| t.trim().to_lowercase() == want) {
        return Ok(id.clone());
    }
    if let Some((_, id)) = found.iter().find(|(t, _)| t.to_lowercase().contains(&want)) {
        return Ok(id.clone());
    }
    found
        .into_iter()
        .next()
        .map(|(_, id)| id)
        .ok_or_else(|| format!("Artis \"{name}\" tidak ketemu di YouTube Music"))
}

/// Thumbnail artis dari server (fix batch 5 item 2, BUKTI
/// respons nyata 2026-12-16, search "Tulus" + browse
/// UC_DHlXllTSMB8pTC38_leFg):
/// - RUTE B1 (utama, 1 panggilan search): kartu teratas
///   `musicCardShelfRenderer` — pilihan server sendiri
///   (judul persis + subjudul "Artis • … audiens bulanan"
///   + `thumbnailCrop: MUSIC_THUMBNAIL_CROP_CIRCLE`) —
///   avatar persegi `yt3.googleusercontent.com/…
///   =w120-h120-p-l90-rj`. Kalau tidak ada kartu teratas,
///   baris artis `musicResponsiveListItemRenderer` (kolom 2
///   "Artis • … subscriber") dengan nama PERSIS.
/// - RUTE B2 (cadangan): kalau B1 tidak bawa foto, jatuh
///   ke `artist_page` — header
///   `musicImmersiveHeaderRenderer.thumbnail` (APK
///   `ap.cover`, desktop `ArtistPage.cover_url`) — contoh
///   nyata: banner `…=w1440-h600-p-l90-rj` (lebar;
///   `cover_url_sized` memotong jadi kotak).
/// - RUTE (a) kartu UC `parse_home` TIDAK dipakai: kartu
///   `musicTwoRowItemRenderer` UC memang bawa thumbnail di
///   `/thumbnailRenderer/.../thumbnails`, tapi `home_artists`
///   dihitung dari nama artis lagu (disukai + antrean +
///   rekomendasi), bukan dari kartu shelf — tidak ada
///   pemetaan nama-ke-kartu yang bisa diandalkan.
/// - KETAT (pelajaran probe 8 artis): pencocokan nama
///   WAJIB persis (normalisasi lowercase + spasi) — ranking
///   longgar ("mengandung nama" / UC pertama) SALAH ARTIS:
///   "NOAH" -> Noah Kahan, "Denny Caknan" -> NDX A.K.A,
///   "Backstreet Boys" -> *NSYNC, "NIKI" -> Niki El Poeta.
///   Tidak cocok persis = Err (inisial huruf), JANGAN foto
///   orang lain. Server juga bisa kirim DUA channel satu
///   nama ("Tulus" vs "Tulus M" UC7Q4a29…) — kartu teratas
///   yang memutuskan (UC_DHlXll…, 51,1 jt audiens).
/// - Avatar generik `gstatic …/artist_avatar@1200.png`
///   (Adrian Khalif) = BUKAN foto, diperlakukan tidak ada.
/// Nama di hasil = nama yang diminta (kunci cache),
/// bukan teks baris.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArtistThumb {
    pub name: String,
    pub browse_id: String,
    pub cover_url: Option<String>,
}

/// Avatar generik server (siluet abu-abu, bukan foto
/// artis): jangan pernah ditampilkan sebagai foto.
fn is_placeholder_avatar(url: &str) -> bool {
    url.contains("artist_avatar")
}

fn norm_name(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// Kartu teratas search (pilihan server sendiri): judul
/// persis + subjudul artis + browseId UC di navigationEndpoint
/// run judul. Balik None kalau tidak ada / tidak cocok persis.
fn parse_top_card_thumb(data: &Value, name: &str) -> Option<ArtistThumb> {
    fn find_card<'a>(v: &'a Value) -> Option<&'a Value> {
        match v {
            Value::Object(map) => {
                if let Some(c) = map.get("musicCardShelfRenderer") {
                    return Some(c);
                }
                for child in map.values() {
                    if let Some(c) = find_card(child) {
                        return Some(c);
                    }
                }
                None
            }
            Value::Array(arr) => arr.iter().filter_map(find_card).next(),
            _ => None,
        }
    }
    let card = find_card(data)?;
    let title = runs_text_at(card, "/title/runs");
    if norm_name(&title) != norm_name(name) {
        return None;
    }
    let sub = runs_text_at(card, "/subtitle/runs");
    if !sub.to_lowercase().contains("artis") {
        return None;
    }
    let mut browse_id = String::new();
    if let Some(runs) = card.pointer("/title/runs").and_then(|r| r.as_array()) {
        for r in runs {
            if let Some(bid) = r
                .pointer("/navigationEndpoint/browseEndpoint/browseId")
                .and_then(|b| b.as_str())
            {
                if bid.starts_with("UC") {
                    browse_id = bid.to_string();
                    break;
                }
            }
        }
    }
    if browse_id.is_empty() {
        return None;
    }
    let cover_url = card
        .pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails")
        .and_then(|t| t.as_array())
        .and_then(|arr| arr.last())
        .and_then(|t| t.get("url"))
        .and_then(|u| u.as_str())
        .filter(|u| !is_placeholder_avatar(u))
        .map(|s| s.to_string());
    Some(ArtistThumb {
        name: title.trim().to_string(),
        browse_id,
        cover_url,
    })
}

fn collect_artist_thumbs(v: &Value, out: &mut Vec<(ArtistThumb, bool)>) {
    match v {
        Value::Object(map) => {
            if let Some(item) = map.get("musicResponsiveListItemRenderer") {
                if let Some(bid) = item
                    .pointer("/navigationEndpoint/browseEndpoint/browseId")
                    .and_then(|b| b.as_str())
                {
                    if bid.starts_with("UC") {
                        let name = runs_text_at(
                            item,
                            "/flexColumns/0/musicResponsiveListItemFlexColumnRenderer/text/runs",
                        );
                        let sub = runs_text_at(
                            item,
                            "/flexColumns/1/musicResponsiveListItemFlexColumnRenderer/text/runs",
                        );
                        // Baris artis: subjudul "Artis/Artist • …".
                        // Baris lagu tidak pernah punya browseId UC di
                        // navigationEndpoint (punya watchEndpoint).
                        let is_artist = sub.to_lowercase().contains("artis");
                        let cover_url = item
                            .pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails")
                            .and_then(|t| t.as_array())
                            .and_then(|arr| arr.last())
                            .and_then(|t| t.get("url"))
                            .and_then(|u| u.as_str())
                            .filter(|u| !is_placeholder_avatar(u))
                            .map(|s| s.to_string());
                        if !name.trim().is_empty() {
                            out.push((
                                ArtistThumb {
                                    name: name.trim().to_string(),
                                    browse_id: bid.to_string(),
                                    cover_url,
                                },
                                is_artist,
                            ));
                        }
                    }
                }
            }
            for child in map.values() {
                collect_artist_thumbs(child, out);
            }
        }
        Value::Array(arr) => {
            for child in arr {
                collect_artist_thumbs(child, out);
            }
        }
        _ => {}
    }
}

/// Cari thumbnail artis dari JSON search (murni, dites unit
/// dari fixture — tanpa jaringan). Urutan: kartu teratas
/// (pilihan server), lalu baris artis nama PERSIS. Tidak
/// ada yang cocok persis = None (inisial huruf, bukan foto
/// orang lain) — lihat doc `ArtistThumb`.
pub fn parse_artist_search_thumb(data: &Value, name: &str) -> Option<ArtistThumb> {
    if let Some(t) = parse_top_card_thumb(data, name) {
        return Some(t);
    }
    let mut found: Vec<(ArtistThumb, bool)> = Vec::new();
    collect_artist_thumbs(data, &mut found);
    if found.is_empty() {
        return None;
    }
    // Baris artis ("Artis • … subscriber") diutamakan;
    // kalau tidak ada, baris UC lain tetap dipakai.
    let artist_rows: Vec<&(ArtistThumb, bool)> =
        found.iter().filter(|(_, a)| *a).collect();
    let pool: Vec<&ArtistThumb> = if artist_rows.is_empty() {
        found.iter().map(|(t, _)| t).collect()
    } else {
        artist_rows.into_iter().map(|(t, _)| t).collect()
    };
    let want = norm_name(name);
    pool.into_iter()
        .find(|t| norm_name(&t.name) == want)
        .cloned()
}

/// Resolve thumbnail satu artis dari nama: search (B1),
/// cadangan halaman artis (B2) kalau search tidak bawa
/// foto. Err kalau nama tidak ketemu persis / tidak ada
/// channel yang cocok — pemanggil pakai inisial huruf.
/// `cover_url` None = server tidak kirim foto (bukan
/// dikarang) — pemanggil tetap simpan browseId + pakai
/// inisial huruf sebagai fallback.
pub fn artist_thumb(name: &str) -> Result<ArtistThumb, String> {
    let data = search_data(name, "")?;
    let mut found = parse_artist_search_thumb(&data, name)
        .ok_or_else(|| format!("Artis \"{name}\" tidak ketemu di YouTube Music"))?;
    found.name = name.trim().to_string();
    if found.cover_url.is_none() {
        // B2: header halaman artis (APK ap.cover).
        if let Ok(page) = artist_page(&found.browse_id) {
            found.cover_url = page
                .cover_url
                .filter(|u| !is_placeholder_avatar(u));
        }
    }
    Ok(found)
}

/// Radio dari satu lagu benih (port APK Innertube.radio):
/// POST /next playlistId RDAMVM+videoId, params wAEB,
/// isAudioOnly. Respons /next berisi playlistPanelVideoRenderer
/// (BUKAN musicResponsiveListItemRenderer seperti search), jadi
/// diparse parse_radio — APK collectItems tidak menangani
/// renderer ini, radio APK tidak pernah dapat item dari sini.
pub fn radio(video_id: &str) -> Result<Vec<Track>, String> {
    let body = json!({
        "context": {"client": {
            "clientName": "WEB_REMIX", "clientVersion": WEB_REMIX_VER,
            "hl": "en", "gl": "ID", "utcOffsetMinutes": 420
        }},
        "videoId": video_id,
        "playlistId": format!("RDAMVM{video_id}"),
        "params": "wAEB",
        "isAudioOnly": true
    });
    let url =
        format!("https://music.youtube.com/youtubei/v1/next?key={WEB_REMIX_KEY}&prettyPrint=false");
    let data = post_json(
        &url,
        &body,
        &[
            ("User-Agent", UA_WEB),
            ("Origin", "https://music.youtube.com"),
            ("Referer", "https://music.youtube.com/"),
            ("X-YouTube-Client-Name", "67"),
            ("X-YouTube-Client-Version", WEB_REMIX_VER),
        ],
    )?;
    let tracks = parse_radio(&data);
    if tracks.is_empty() {
        if let Some(err) = data.pointer("/error/message").and_then(|v| v.as_str()) {
            return Err(format!("YouTube Music menolak: {err}"));
        }
        return Err("Radio kosong dari YouTube Music".into());
    }
    Ok(tracks)
}

/// Parse antrean radio /next: playlistPanelVideoRenderer.
/// videoId di navigationEndpoint.watchEndpoint, judul di
/// title.runs, "Artis • Album • Tahun" di longBylineText.runs,
/// durasi di lengthText.runs.
pub fn parse_radio(data: &Value) -> Vec<Track> {
    let mut items: Vec<&Value> = Vec::new();
    collect_radio_items(data, &mut items);
    let mut out: Vec<Track> = Vec::new();
    for item in items {
        if let Some(t) = parse_radio_item(item) {
            if !out.iter().any(|x: &Track| x.key() == t.key()) {
                out.push(t);
            }
        }
    }
    out
}

fn collect_radio_items<'a>(v: &'a Value, out: &mut Vec<&'a Value>) {
    match v {
        Value::Object(map) => {
            if let Some(item) = map.get("playlistPanelVideoRenderer") {
                out.push(item);
            }
            for child in map.values() {
                collect_radio_items(child, out);
            }
        }
        Value::Array(arr) => {
            for child in arr {
                collect_radio_items(child, out);
            }
        }
        _ => {}
    }
}

fn parse_radio_item(item: &Value) -> Option<Track> {
    let video_id = item
        .pointer("/navigationEndpoint/watchEndpoint/videoId")
        .and_then(|v| v.as_str())?
        .to_string();
    let runs_text = |path: &str| -> String {
        item.pointer(path)
            .and_then(|r| r.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|r| r.get("text").and_then(|t| t.as_str()))
                    .collect::<String>()
            })
            .unwrap_or_default()
    };
    let title = runs_text("/title/runs");
    if title.trim().is_empty() {
        return None;
    }
    let joined = runs_text("/longBylineText/runs");
    let sub: Vec<String> = joined
        .split('•')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let mut artist = String::new();
    let mut album = String::new();
    let mut duration = 0f64;
    for (i, part) in sub.iter().enumerate() {
        let part = part.trim();
        if let Some(d) = crate::parse_dur_text(part) {
            duration = d;
        } else if part.contains("pemutaran") || part.contains("views") || part.contains("plays") {
            continue;
        } else if i == 0 {
            artist = part.to_string();
        } else if album.is_empty() {
            album = part.to_string();
        }
    }
    if duration == 0.0 {
        let len = runs_text("/lengthText/runs");
        duration = crate::parse_dur_text(len.trim()).unwrap_or(0.0);
    }
    let cover_url = item
        .pointer("/thumbnail/thumbnails")
        .and_then(|t| t.as_array())
        .and_then(|arr| arr.last())
        .and_then(|t| t.get("url"))
        .and_then(|u| u.as_str())
        .map(|s| crate::cover_url_sized(s, 544));
    Some(Track {
        title: title.trim().to_string(),
        artist,
        album,
        duration_sec: duration,
        cover_url,
        source: Source::YouTube { video_id },
    })
}

/// Isi playlist rekomendasi (browse VL...). Probe 2026-12-10: satu
/// playlist Throwbacks isinya 87 lagu; dibatasi 50 biar antrean dan
/// thumbnail tidak membengkak.
pub fn playlist_tracks(browse_id: &str) -> Result<Vec<Track>, String> {
    let data = browse(browse_id)?;
    let mut tracks = parse_search(&data);
    tracks.truncate(50);
    if tracks.is_empty() {
        if let Some(err) = data.pointer("/error/message").and_then(|v| v.as_str()) {
            return Err(format!("YouTube Music menolak: {err}"));
        }
        return Err("Playlist ini kosong atau tidak kebuka".into());
    }
    Ok(tracks)
}

/// Browse dengan cookie sesi login simpel (pola ytmusicapi
/// browser-auth): client WEB_REMIX + Cookie + Authorization
/// SAPISIDHASH. Jujur: innertube privat, sesi bisa kedaluwarsa/
/// ditolak sewaktu-waktu, kegagalan ditampilkan apa adanya dan
/// UI jatuh kembali ke Home umum — guest tidak ikut rusak.
fn browse_auth(browse_id: &str, cookie: &str) -> Result<Value, String> {
    let body = json!({
        "context": {"client": {
            "clientName": "WEB_REMIX", "clientVersion": WEB_REMIX_VER,
            "hl": "id", "gl": "ID", "utcOffsetMinutes": 420
        }},
        "browseId": browse_id
    });
    let url = format!(
        "https://music.youtube.com/youtubei/v1/browse?key={WEB_REMIX_KEY}&prettyPrint=false"
    );
    let auth = crate::auth::authorization_header(cookie)
        .ok_or("Sesi login tidak punya SAPISID, login lagi.")?;
    post_json(
        &url,
        &body,
        &[
            ("User-Agent", UA_WEB),
            ("Origin", "https://music.youtube.com"),
            ("Referer", "https://music.youtube.com/"),
            ("X-YouTube-Client-Name", "67"),
            ("X-YouTube-Client-Version", WEB_REMIX_VER),
            ("Authorization", &auth),
            ("Cookie", cookie),
            ("X-Goog-AuthUser", "0"),
        ],
    )
}

fn auth_error(data: &Value) -> Option<String> {
    data.pointer("/error/message")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

/// Kartu playlist dari respons library (grid musicTwoRowItemRenderer
/// dan/atau baris list dengan navigationEndpoint VL...).
pub fn parse_library_cards(data: &Value) -> Vec<PlaylistCard> {
    let mut cards: Vec<PlaylistCard> = Vec::new();
    fn walk(v: &Value, out: &mut Vec<PlaylistCard>) {
        match v {
            Value::Object(map) => {
                if let Some(card) = map.get("musicTwoRowItemRenderer") {
                    // Seksi library ini khusus PLAYLIST ("Playlist
                    // YouTube Music kamu"): album/artis/video dari
                    // parse_playlist_card tetap dilewati di sini,
                    // walau di Home mereka diterima (batch 10).
                    if let Some(c) = parse_playlist_card(card) {
                        if c.kind == CardKind::Playlist
                            && !out.iter().any(|x| x.browse_id == c.browse_id)
                        {
                            out.push(c);
                        }
                    }
                }
                if let Some(item) = map.get("musicResponsiveListItemRenderer") {
                    if let Some(bid) = item
                        .pointer("/navigationEndpoint/browseEndpoint/browseId")
                        .and_then(|b| b.as_str())
                    {
                        if bid.starts_with("VL") {
                            let cols = item.get("flexColumns").and_then(|c| c.as_array());
                            let title = cols
                                .and_then(|c| c.first())
                                .map(|c| runs(c).join(""))
                                .unwrap_or_default();
                            let subtitle = cols
                                .and_then(|c| c.get(1))
                                .map(|c| runs(c).join(""))
                                .unwrap_or_default();
                            if !title.trim().is_empty() && !out.iter().any(|x| x.browse_id == bid) {
                                out.push(PlaylistCard {
                                    title: title.trim().to_string(),
                                    subtitle: subtitle.trim().to_string(),
                                    browse_id: bid.to_string(),
                                    cover_url: item
                                        .pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails")
                                        .and_then(|t| t.as_array())
                                        .and_then(|a| a.last())
                                        .and_then(|t| t.get("url"))
                                        .and_then(|u| u.as_str())
                                        .map(|s| crate::cover_url_sized(s, 544)),
                                    kind: CardKind::Playlist,
                                    video_id: None,
                                });
                            }
                        }
                    }
                }
                for child in map.values() {
                    walk(child, out);
                }
            }
            Value::Array(arr) => {
                for child in arr {
                    walk(child, out);
                }
            }
            _ => {}
        }
    }
    walk(data, &mut cards);
    cards
}

fn active_account_header(data: &Value) -> Option<&Value> {
    match data {
        Value::Object(map) => {
            if let Some(h) = map.get("activeAccountHeaderRenderer") {
                return Some(h);
            }
            map.values().find_map(active_account_header)
        }
        Value::Array(arr) => arr.iter().find_map(active_account_header),
        _ => None,
    }
}

/// Nama akun dari account_menu (activeAccountHeaderRenderer).
pub fn parse_account_name(data: &Value) -> Option<String> {
    let h = active_account_header(data)?;
    let runs_text = |k: &str| -> String {
        h.pointer(&format!("/{k}/runs"))
            .and_then(|r| r.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|r| r.get("text").and_then(|t| t.as_str()))
                    .collect()
            })
            .unwrap_or_default()
    };
    let name = runs_text("accountName");
    if !name.trim().is_empty() {
        return Some(name.trim().to_string());
    }
    let handle = runs_text("channelHandle");
    if !handle.trim().is_empty() {
        return Some(handle.trim().to_string());
    }
    None
}

/// Foto akun dari account_menu: thumbnail TERBESAR di
/// activeAccountHeaderRenderer.accountPhoto (port APK v31
/// Innertube.account). Hanya dari accountPhoto, tidak menebak
/// thumbnail lain di header. URL diminta 288px kayak APK
/// (sized(...,288)); server tidak kirim foto = None, jangan karang.
pub fn parse_account_photo(data: &Value) -> Option<String> {
    fn walk<'a>(v: &'a Value, best: &mut Option<((u64, u64), &'a str)>) {
        match v {
            Value::Object(map) => {
                if let Some(thumbs) = map.get("thumbnails").and_then(|t| t.as_array()) {
                    for t in thumbs {
                        let Some(url) = t
                            .get("url")
                            .and_then(|u| u.as_str())
                            .filter(|u| !u.trim().is_empty())
                        else {
                            continue;
                        };
                        let w = t.get("width").and_then(|x| x.as_u64()).unwrap_or(0);
                        let h = t.get("height").and_then(|x| x.as_u64()).unwrap_or(0);
                        // Sisi terpanjang dulu, lalu luas; seri = yang
                        // belakangan menang (urutan server menaik).
                        let key = (w.max(h), w.saturating_mul(h));
                        if best.map_or(true, |(k, _)| key >= k) {
                            *best = Some((key, url));
                        }
                    }
                }
                for child in map.values() {
                    walk(child, best);
                }
            }
            Value::Array(arr) => {
                for child in arr {
                    walk(child, best);
                }
            }
            _ => {}
        }
    }
    let photo = active_account_header(data)?.get("accountPhoto")?;
    let mut best: Option<((u64, u64), &str)> = None;
    walk(photo, &mut best);
    best.map(|(_, url)| crate::cover_url_sized(url, 288))
}

/// (nama, foto) akun dari satu respons account_menu.
pub fn parse_account_info(data: &Value) -> (Option<String>, Option<String>) {
    (parse_account_name(data), parse_account_photo(data))
}

/// (nama, foto) akun asli dari sesi login, satu POST account_menu.
/// Gagal/sesi ditolak = (None, None) jujur, UI fallback ikon/inisial.
pub fn account_info(cookie: &str) -> (Option<String>, Option<String>) {
    let body = json!({
        "context": {"client": {
            "clientName": "WEB_REMIX", "clientVersion": WEB_REMIX_VER,
            "hl": "id", "gl": "ID", "utcOffsetMinutes": 420
        }}
    });
    let url = format!(
        "https://music.youtube.com/youtubei/v1/account/account_menu?key={WEB_REMIX_KEY}&prettyPrint=false"
    );
    let Some(auth) = crate::auth::authorization_header(cookie) else {
        return (None, None);
    };
    let Ok(data) = post_json(
        &url,
        &body,
        &[
            ("User-Agent", UA_WEB),
            ("Origin", "https://music.youtube.com"),
            ("Authorization", &auth),
            ("Cookie", cookie),
            ("X-Goog-AuthUser", "0"),
        ],
    ) else {
        return (None, None);
    };
    parse_account_info(&data)
}

pub fn account_name(cookie: &str) -> Option<String> {
    account_info(cookie).0
}

/// Home personal + library sesudah login. Urutan: seksi Home
/// personal (FEmusic_home terautentikasi), playlist library
/// (FEmusic_liked_playlists), lagu disukai (VLLM), riwayat
/// (FEmusic_history). Bagian yang gagal/kosong dilewati jujur;
/// error hanya kalau semuanya gagal (token ditolak dsb).
pub fn home_personal(cookie: &str) -> Result<Vec<HomeSection>, String> {
    let mut out: Vec<HomeSection> = Vec::new();
    let mut last_err = String::from("tidak ada data personal");
    match browse_auth("FEmusic_home", cookie) {
        Ok(data) => {
            if let Some(e) = auth_error(&data) {
                last_err = e;
            } else {
                out.extend(parse_home(&data));
            }
        }
        Err(e) => last_err = e,
    }
    if let Ok(data) = browse_auth("FEmusic_liked_playlists", cookie) {
        let cards = parse_library_cards(&data);
        if !cards.is_empty() {
            out.push(HomeSection {
                title: "Playlist YouTube Music kamu".into(),
                songs: Vec::new(),
                playlists: cards,
                artists: Vec::new(),
            });
        } else if let Some(e) = auth_error(&data) {
            last_err = e;
        }
    }
    for (browse_id, title) in [
        ("VLLM", "Lagu disukai"),
        ("FEmusic_history", "Riwayat putar"),
    ] {
        if let Ok(data) = browse_auth(browse_id, cookie) {
            let mut tracks = parse_search(&data);
            tracks.truncate(50);
            if !tracks.is_empty() {
                out.push(HomeSection {
                    title: title.into(),
                    songs: tracks,
                    playlists: Vec::new(),
                    artists: Vec::new(),
                });
            } else if let Some(e) = auth_error(&data) {
                last_err = e;
            }
        }
    }
    if out.is_empty() {
        return Err(format!(
            "Sesi login kebaca tapi YouTube Music menolak data personal: {last_err}"
        ));
    }
    Ok(out)
}

/// Isi playlist library sesudah login (playlist privat butuh token;
/// playlist publik tetap bisa jalur guest playlist_tracks).
pub fn playlist_tracks_auth(browse_id: &str, cookie: &str) -> Result<Vec<Track>, String> {
    let data = browse_auth(browse_id, cookie)?;
    let mut tracks = parse_search(&data);
    tracks.truncate(50);
    if tracks.is_empty() {
        if let Some(err) = auth_error(&data) {
            return Err(format!("YouTube Music menolak: {err}"));
        }
        return Err("Playlist ini kosong atau tidak kebuka".into());
    }
    Ok(tracks)
}

// --- Mode Video: MV resmi (OMV), port APK v32 Innertube.findMusicVideo ---
// Lagu biasa (ATV) stream videonya cuma cover diam; MV resmi itu
// videoId terpisah MUSIC_VIDEO_TYPE_OMV dan TIDAK ada penunjuk resmi
// lagu->MV (probe APK 2026-12-11: counterpart kosong). Jadi cari lewat
// search filter Video lalu cocokkan KETAT judul inti+artis+durasi;
// ragu = None (status jujur), jangan muter video asal (sped-up/live/
// karaoke ikut ke-tag OMV di hasil search).

fn collapse_non_alnum(t: &str) -> String {
    t.chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Judul inti: huruf kecil, buang (...) dan [...], buang embel-embel
/// official/music video/video clip/mv/lyric.../audio (semantik regex
/// APK normTitle), sisa alfanumerik saja.
fn norm_title(s: &str) -> String {
    let lower = s.to_lowercase();
    let mut stripped = String::with_capacity(lower.len());
    let mut segment = String::new();
    let mut close: Option<char> = None;
    for c in lower.chars() {
        match close {
            Some(cl) if c == cl => {
                close = None;
                segment.clear();
                stripped.push(' ');
            }
            Some(_) => segment.push(c),
            None if c == '(' || c == '[' => {
                close = Some(if c == '(' { ')' } else { ']' });
                segment.clear();
                segment.push(c);
            }
            None => stripped.push(c),
        }
    }
    if close.is_some() {
        // Kurung tidak tertutup: regex APK tidak membuangnya.
        stripped.push_str(&segment);
    }
    let mut t = stripped;
    for phrase in ["official", "music video", "video clip"] {
        t = t.replace(phrase, " ");
    }
    // "mv" di batas kata sesudahnya (regex APK: mv\b).
    let mut no_mv = String::with_capacity(t.len());
    let mut rest = t.as_str();
    while let Some(i) = rest.find("mv") {
        let after = &rest[i + 2..];
        let boundary = after
            .chars()
            .next()
            .map_or(true, |c| !(c.is_alphanumeric() || c == '_'));
        no_mv.push_str(&rest[..i]);
        if boundary {
            no_mv.push(' ');
        } else {
            no_mv.push_str("mv");
        }
        rest = after;
    }
    no_mv.push_str(rest);
    t = no_mv;
    // Regex APK lyric.* : semua sesudah "lyric" dibuang.
    if let Some(i) = t.find("lyric") {
        t.truncate(i);
    }
    t = t.replace("audio", " ");
    collapse_non_alnum(&t)
}

/// Artis inti: potong di feat/ft/featuring/x/&/and/dan pertama yang
/// berdiri sebagai kata sendiri (regex APK normArtist), sisa
/// alfanumerik saja.
fn norm_artist(s: &str) -> String {
    let lower = s.to_lowercase();
    let mut cut = lower.len();
    for kw in ["featuring", "feat", "ft", "x", "&", "and", "dan"] {
        let mut start = 0;
        while let Some(rel) = lower[start..].find(kw) {
            let i = start + rel;
            let j = i + kw.len();
            let prev_ok = lower[..i]
                .chars()
                .last()
                .map_or(true, |c| !(c.is_alphanumeric() || c == '_'));
            let next_ok = lower[j..]
                .chars()
                .next()
                .map_or(true, |c| !(c.is_alphanumeric() || c == '_'));
            if prev_ok && next_ok {
                cut = cut.min(i);
                break;
            }
            start = j;
        }
    }
    collapse_non_alnum(&lower[..cut])
}

/// Skor kecocokan MV murni (tanpa jaringan/JSON): Some(skor) kalau
/// kandidat lolos semua saringan ketat, skor kecil = makin cocok
/// (selisih durasi + 20 kalau judul inti tidak persis sama).
/// None = tolak: videoId sama, judul mengandung
/// sped-up/live/karaoke/lyric/cover/remix/dll yang tidak ada di
/// judul lagu, judul inti beda, artis beda/kosong, atau selisih
/// durasi > 45 dtk (durasi tidak diketahui di salah satu sisi
/// tidak menolak, tapi kena penalti 999 kayak APK).
pub fn music_video_score(song: &Track, cand: &Track) -> Option<f64> {
    if let (Source::YouTube { video_id: song_id }, Source::YouTube { video_id: cand_id }) =
        (&song.source, &cand.source)
    {
        if cand_id.is_empty() || cand_id == song_id {
            return None;
        }
    }
    let song_title = song.title.to_lowercase();
    let cand_title = cand.title.to_lowercase();
    for w in [
        "sped up",
        "sped-up",
        "live",
        "karaoke",
        "lyric",
        "cover",
        "remix",
        "nightcore",
        "slowed",
        "teaser",
        "trailer",
        "behind",
        "reaction",
    ] {
        if cand_title.contains(w) && !song_title.contains(w) {
            return None;
        }
    }
    let want_t = norm_title(&song.title);
    if want_t.is_empty() {
        return None;
    }
    let cand_t = norm_title(&cand.title);
    // Judul inti wajib sama persis sesudah buang embel-embel, atau
    // judul lagu utuh terkandung di judul MV.
    if cand_t != want_t && !cand_t.contains(&want_t) {
        return None;
    }
    let want_a = norm_artist(&song.artist);
    let cand_a = norm_artist(&cand.artist);
    if !want_a.is_empty()
        && (cand_a.is_empty()
            || !(cand_a == want_a || cand_a.contains(&want_a) || want_a.contains(&cand_a)))
    {
        return None;
    }
    let known = song.duration_sec > 0.0 && cand.duration_sec > 0.0;
    let diff = if known {
        (cand.duration_sec - song.duration_sec).abs()
    } else {
        999.0
    };
    if known && diff > 45.0 {
        return None;
    }
    Some(diff + if cand_t == want_t { 0.0 } else { 20.0 })
}

fn item_is_omv(v: &Value) -> bool {
    // APK mengecek substring di JSON item; di sini nilai string persis
    // MUSIC_VIDEO_TYPE_OMV di mana pun di dalam item (judul yang
    // kebetulan mengandung teks itu tidak ikut lolos).
    match v {
        Value::String(s) => s == "MUSIC_VIDEO_TYPE_OMV",
        Value::Array(arr) => arr.iter().any(item_is_omv),
        Value::Object(map) => map.values().any(item_is_omv),
        _ => false,
    }
}

/// Pilih MV terbaik dari respons search filter Video (murni, tanpa
/// jaringan): hanya item MUSIC_VIDEO_TYPE_OMV yang dinilai
/// music_video_score, skor terkecil menang, seri = yang pertama.
pub fn pick_music_video(song: &Track, data: &Value) -> Option<Track> {
    let mut items: Vec<&Value> = Vec::new();
    collect_renderers(data, &mut items);
    let mut best: Option<(f64, Track)> = None;
    for item in items {
        if !item_is_omv(item) {
            continue;
        }
        let Some(t) = parse_item(item) else { continue };
        let Some(score) = music_video_score(song, &t) else {
            continue;
        };
        if best.as_ref().map_or(true, |(s, _)| score < *s) {
            best = Some((score, t));
        }
    }
    best.map(|(_, t)| t)
}

/// Cari MV resmi buat lagu YouTube: search filter Video
/// "artis judul", lalu pick_music_video. Lagu lokal/tanpa videoId
/// dan tidak ketemu yang cocok ketat = Ok(None) jujur; jaringan/
/// server menolak = Err buat ditampilkan apa adanya.
pub fn find_music_video(song: &Track) -> Result<Option<Track>, String> {
    let Source::YouTube { video_id } = &song.source else {
        return Ok(None);
    };
    if video_id.is_empty() {
        return Ok(None);
    }
    let query = format!("{} {}", song.artist, song.title);
    let data = search_data(query.trim(), PARAMS_VIDEOS)?;
    let picked = pick_music_video(song, &data);
    if picked.is_none() {
        if let Some(err) = data.pointer("/error/message").and_then(|v| v.as_str()) {
            return Err(format!("YouTube Music menolak: {err}"));
        }
    }
    Ok(picked)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fixture minimal respons library: satu kartu grid VL, satu
    /// kartu grid duplikat (browseId sama), satu album MPREb yang
    /// wajib dilewati, satu baris list VL. Tanpa network.
    fn library_fixture() -> Value {
        json!({
            "contents": {
                "singleColumnBrowseResultsRenderer": {
                    "tabs": [{
                        "tabRenderer": {
                            "content": {
                                "sectionListRenderer": {
                                    "contents": [
                                        {"musicShelfRenderer": {"contents": [
                                            {"musicTwoRowItemRenderer": {
                                                "title": {"runs": [{"text": "Chill Mix"}]},
                                                "subtitle": {"runs": [{"text": "Playlist · 42 lagu"}]},
                                                "navigationEndpoint": {"browseEndpoint": {"browseId": "VLPLchill1"}},
                                                "thumbnailRenderer": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": [
                                                    {"url": "https://i.ytimg.com/vi/x/hqdefault.jpg?w=544&h=544"}
                                                ]}}}
                                            }},
                                            {"musicTwoRowItemRenderer": {
                                                "title": {"runs": [{"text": "Chill Mix"}]},
                                                "subtitle": {"runs": [{"text": "Playlist · 42 lagu"}]},
                                                "navigationEndpoint": {"browseEndpoint": {"browseId": "VLPLchill1"}},
                                                "thumbnailRenderer": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": []}}}
                                            }},
                                            {"musicTwoRowItemRenderer": {
                                                "title": {"runs": [{"text": "Album Orang"}]},
                                                "subtitle": {"runs": [{"text": "Album"}]},
                                                "navigationEndpoint": {"browseEndpoint": {"browseId": "MPREb_album1"}},
                                                "thumbnailRenderer": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": []}}}
                                            }},
                                            {"musicResponsiveListItemRenderer": {
                                                "flexColumns": [
                                                    {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Lagu Lama"}]}}},
                                                    {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Playlist · 10 lagu"}]}}}
                                                ],
                                                "navigationEndpoint": {"browseEndpoint": {"browseId": "VLPLlama2"}},
                                                "thumbnail": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": [
                                                    {"url": "https://i.ytimg.com/vi/y/hqdefault.jpg"}
                                                ]}}}
                                            }}
                                        ]}}
                                    ]
                                }
                            }
                        }
                    }]
                }
            }
        })
    }

    #[test]
    fn parse_library_cards_grid_dedupes_and_skips_albums() {
        let cards = parse_library_cards(&library_fixture());
        // Grid VL sekali (duplikat dibuang) + baris list VL = 2.
        // Album MPREb tidak masuk: tidak bisa dibuka isinya.
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].title, "Chill Mix");
        assert_eq!(cards[0].subtitle, "Playlist · 42 lagu");
        assert_eq!(cards[0].browse_id, "VLPLchill1");
        assert!(cards[0]
            .cover_url
            .as_deref()
            .unwrap_or("")
            .contains("w=544"));
        assert_eq!(cards[1].title, "Lagu Lama");
        assert_eq!(cards[1].browse_id, "VLPLlama2");
    }

    #[test]
    fn parse_library_cards_empty_and_no_vl() {
        assert!(parse_library_cards(&json!({})).is_empty());
        assert!(parse_library_cards(&json!({
            "contents": [{"musicTwoRowItemRenderer": {
                "title": {"runs": [{"text": "Bukan Playlist"}]},
                "navigationEndpoint": {"browseEndpoint": {"browseId": "UCartis1"}}
            }}]
        }))
        .is_empty());
    }

    #[test]
    fn parse_artist_page_nama_deskripsi_statistik_lagu_album() {
        let data = json!({
        "header": {"musicImmersiveHeaderRenderer": {
            "title": {"runs": [{"text": "Tulus"}]},
            "description": {"runs": [{"text": "Penyanyi asal Indonesia."}]},
            "thumbnail": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": [
                {"url": "https://i.ytimg.com/cover.jpg=w=544&h=544"}
            ]}}},
            "subscriptionButtonRenderer": {"runs": [{"text": "2,5 jt subscriber"}]}
        }},
        "contents": {"singleColumnBrowseResultsRenderer": {"tabs": [{
            "tabRenderer": {"content": {"sectionListRenderer": {"contents": [
                {"musicShelfRenderer": {"contents": [
                    {"musicResponsiveListItemRenderer": {
                        "playlistItemData": {"videoId": "v1"},
                        "flexColumns": [
                            {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Hati-Hati di Jalan"}]}}},
                            {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Tulus • Manusia • 4:05"}]}}}
                        ],
                        "thumbnail": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": [{"url": "https://i.ytimg.com/vi/v1/hq.jpg"}]}}}
                    }}
                ]}},
                {"musicCarouselShelfRenderer": {"contents": [
                    {"musicTwoRowItemRenderer": {
                        "title": {"runs": [{"text": "Manusia"}]},
                        "subtitle": {"runs": [{"text": "Album · 2022"}]},
                        "navigationEndpoint": {"browseEndpoint": {"browseId": "MPREb_manusia"}},
                        "thumbnailRenderer": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": [{"url": "https://i.ytimg.com/album.jpg"}]}}}
                    }},
                    {"musicTwoRowItemRenderer": {
                        "title": {"runs": [{"text": "Manusia"}]},
                        "subtitle": {"runs": [{"text": "Album · 2022"}]},
                        "navigationEndpoint": {"browseEndpoint": {"browseId": "MPREb_manusia"}},
                        "thumbnailRenderer": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": []}}}
                    }}
                ]}}
            ]}}}}]}}});
        let page = parse_artist_page("UCtulus1", &data);
        assert_eq!(page.name, "Tulus");
        assert_eq!(page.description, "Penyanyi asal Indonesia.");
        assert_eq!(page.top_songs.len(), 1);
        assert_eq!(page.top_songs[0].title, "Hati-Hati di Jalan");
        assert_eq!(page.albums.len(), 1, "album duplikat dibuang");
        assert_eq!(page.albums[0].title, "Manusia");
        assert_eq!(page.albums[0].browse_id, "MPREb_manusia");
    }

    #[test]
    fn artist_id_dicari_dari_run_teks_nama() {
        let data = json!({
            "contents": [{"musicResponsiveListItemRenderer": {
                "flexColumns": [
                    {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [
                        {"text": "Hati-Hati di Jalan"},
                        {"text": "Tulus", "navigationEndpoint": {"browseEndpoint": {"browseId": "UCtulus1"}}}
                    ]}}},
                    {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [
                        {"text": "Lain", "navigationEndpoint": {"browseEndpoint": {"browseId": "UClain2"}}}
                    ]}}}
                ]
            }}]
        });
        let mut found = Vec::new();
        collect_artist_ids(&data, "Tulus", &mut found);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0], ("Tulus".to_string(), "UCtulus1".to_string()));
    }

    /// Fixture meniru respons search nyata 2026-12-16
    /// (query "Tulus"): baris artis UC7Q4a29… dengan avatar
    /// persegi yt3 `=w60-h60` + `=w120-h120`, kolom 2
    /// "Artis • 8,65 rb subscriber"; di bawahnya baris lagu
    /// (watchEndpoint, tanpa UC) yang wajib diabaikan.
    fn search_artist_fixture() -> Value {
        json!({
            "contents": {"tabbedSearchResultsRenderer": {"tabs": [{"tabRenderer": {"content": {
                "sectionListRenderer": {"contents": [
                    {"musicShelfRenderer": {"contents": [
                        {"musicResponsiveListItemRenderer": {
                            "flexColumns": [
                                {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Tulus"}]}}},
                                {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Artis • 8,65 rb subscriber"}]}}}
                            ],
                            "navigationEndpoint": {"browseEndpoint": {"browseId": "UC7Q4a29g7y4eqsN1FpBYU8g"}},
                            "thumbnail": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": [
                                {"url": "https://yt3.googleusercontent.com/avatar=w60-h60-l90-rj", "width": 60, "height": 60},
                                {"url": "https://yt3.googleusercontent.com/avatar=w120-h120-l90-rj", "width": 120, "height": 120}
                            ]}}}
                        }},
                        {"musicResponsiveListItemRenderer": {
                            "flexColumns": [
                                {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Hati-Hati di Jalan"}]}}},
                                {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Tulus • Manusia"}]}}}
                            ],
                            "navigationEndpoint": {"watchEndpoint": {"videoId": "v1"}},
                            "thumbnail": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": [
                                {"url": "https://i.ytimg.com/vi/v1/hq.jpg"}
                            ]}}}
                        }}
                    ]}}
                ]
            }}}}]}}
        })
    }

    #[test]
    fn parse_artist_search_thumb_baris_artis_bawa_avatar_persegi() {
        let t = parse_artist_search_thumb(&search_artist_fixture(), "Tulus")
            .expect("baris artis ketemu");
        assert_eq!(t.browse_id, "UC7Q4a29g7y4eqsN1FpBYU8g");
        // Thumbnail TERBESAR (terakhir) = avatar 120 persegi.
        assert_eq!(
            t.cover_url.as_deref(),
            Some("https://yt3.googleusercontent.com/avatar=w120-h120-l90-rj")
        );
    }

    #[test]
    fn parse_artist_search_thumb_tanpa_foto_tetap_bawa_id() {
        let mut data = search_artist_fixture();
        // Buang thumbnail baris artis: id tetap, cover None.
        data["contents"]["tabbedSearchResultsRenderer"]["tabs"][0]["tabRenderer"]["content"]
            ["sectionListRenderer"]["contents"][0]["musicShelfRenderer"]["contents"][0]
            ["musicResponsiveListItemRenderer"]["thumbnail"] = json!({});
        let t = parse_artist_search_thumb(&data, "Tulus").expect("baris artis ketemu");
        assert_eq!(t.browse_id, "UC7Q4a29g7y4eqsN1FpBYU8g");
        assert!(t.cover_url.is_none());
    }

    #[test]
    fn parse_artist_search_thumb_tanpa_baris_uc_kosong() {
        assert!(parse_artist_search_thumb(&json!({}), "Tulus").is_none());
        assert!(parse_artist_search_thumb(
            &json!({"contents": [{"musicResponsiveListItemRenderer": {
                "flexColumns": [
                    {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Lagu"}]}}}
                ],
                "navigationEndpoint": {"watchEndpoint": {"videoId": "v1"}}
            }}]}),
            "Tulus"
        )
        .is_none());
    }

    /// Kartu teratas = pilihan server (probe nyata "Tulus"):
    /// judul persis "Tulus" + subjudul Artis, browseId
    /// UCtop — menang atas baris "Tulus M" (channel lain).
    #[test]
    fn parse_artist_search_thumb_kartu_teratas_menang() {
        let data = json!({
            "contents": {"sectionListRenderer": {"contents": [
                {"musicCardShelfRenderer": {
                    "title": {"runs": [{"text": "Tulus", "navigationEndpoint": {"browseEndpoint": {"browseId": "UCtop1"}}}]},
                    "subtitle": {"runs": [{"text": "Artis"}, {"text": " • "}, {"text": "51,1 jt audiens bulanan"}]},
                    "thumbnail": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": [
                        {"url": "https://yt3.googleusercontent.com/top=w120-h120-p-l90-rj"}
                    ]}}}
                }},
                {"musicShelfRenderer": {"contents": [
                    {"musicResponsiveListItemRenderer": {
                        "flexColumns": [
                            {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Tulus M"}]}}},
                            {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Artis • 8,65 rb subscriber"}]}}}
                        ],
                        "navigationEndpoint": {"browseEndpoint": {"browseId": "UC7Q4a29g7y4eqsN1FpBYU8g"}},
                        "thumbnail": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": [
                            {"url": "https://yt3.googleusercontent.com/row=w120-h120-l90-rj"}
                        ]}}}
                    }}
                ]}}
            ]}}
        });
        let t = parse_artist_search_thumb(&data, "Tulus").expect("kartu teratas ketemu");
        assert_eq!(t.browse_id, "UCtop1", "kartu teratas, bukan baris Tulus M");
        assert_eq!(
            t.cover_url.as_deref(),
            Some("https://yt3.googleusercontent.com/top=w120-h120-p-l90-rj")
        );
    }

    /// KETAT: "NOAH" tidak boleh cocok ke "Noah Kahan"
    /// (probe nyata) — lebih baik inisial daripada foto
    /// orang lain. Sama untuk "Tulus" vs baris "Tulus M".
    #[test]
    fn parse_artist_search_thumb_tolak_nama_mirip() {
        let data = json!({
            "contents": [{"musicShelfRenderer": {"contents": [
                {"musicResponsiveListItemRenderer": {
                    "flexColumns": [
                        {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Noah Kahan"}]}}},
                        {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Artis • 12 jt subscriber"}]}}}
                    ],
                    "navigationEndpoint": {"browseEndpoint": {"browseId": "UCkahan1"}},
                    "thumbnail": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": [
                        {"url": "https://yt3.googleusercontent.com/kahan=w120-h120-l90-rj"}
                    ]}}}
                }},
                {"musicResponsiveListItemRenderer": {
                    "flexColumns": [
                        {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Tulus M"}]}}},
                        {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Artis • 8,65 rb subscriber"}]}}}
                    ],
                    "navigationEndpoint": {"browseEndpoint": {"browseId": "UC7Q4a29g7y4eqsN1FpBYU8g"}},
                    "thumbnail": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": [
                        {"url": "https://yt3.googleusercontent.com/m=w120-h120-l90-rj"}
                    ]}}}
                }}
            ]}}]
        });
        assert!(
            parse_artist_search_thumb(&data, "NOAH").is_none(),
            "Noah Kahan bukan NOAH"
        );
        assert!(
            parse_artist_search_thumb(&data, "Tulus").is_none(),
            "Tulus M bukan Tulus (tanpa kartu teratas)"
        );
    }

    /// Avatar generik gstatic = bukan foto (probe nyata
    /// Adrian Khalif): id tetap, cover None.
    #[test]
    fn parse_artist_search_thumb_avatar_generik_bukan_foto() {
        let data = json!({
            "contents": [{"musicShelfRenderer": {"contents": [
                {"musicResponsiveListItemRenderer": {
                    "flexColumns": [
                        {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Adrian Khalif"}]}}},
                        {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Artis"}]}}}
                    ],
                    "navigationEndpoint": {"browseEndpoint": {"browseId": "UCak1"}},
                    "thumbnail": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": [
                        {"url": "https://www.gstatic.com/youtube/media/ytm/images/artist_avatar@1200.png?sqp=x"}
                    ]}}}
                }}
            ]}}]
        });
        let t = parse_artist_search_thumb(&data, "Adrian Khalif")
            .expect("baris artis ketemu");
        assert_eq!(t.browse_id, "UCak1");
        assert!(t.cover_url.is_none(), "avatar generik dibuang");
    }

    #[test]
    fn parse_artist_page_cover_url_dari_header() {
        // Fixture yang sama dengan
        // parse_artist_page_nama_deskripsi_statistik_lagu_album:
        // header sudah bawa thumbnail — cover_url wajib terisi.
        let data = json!({
            "header": {"musicImmersiveHeaderRenderer": {
                "title": {"runs": [{"text": "Tulus"}]},
                "thumbnail": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": [
                    {"url": "https://i.ytimg.com/cover.jpg=w=544&h=544"}
                ]}}}
            }},
            "contents": {}
        });
        let page = parse_artist_page("UCtulus1", &data);
        assert_eq!(page.name, "Tulus");
        assert!(
            page.cover_url
                .as_deref()
                .unwrap_or("")
                .contains("cover.jpg"),
            "cover header kepakai buat fallback B2"
        );
    }

    // --- fix19: visitor cache + validasi 1 MiB ---

    fn stream_info(url: &str, content_length: Option<u64>) -> StreamInfo {
        StreamInfo {
            url: url.to_string(),
            mime: "audio/mp4".into(),
            itag: 140,
            content_length,
            duration_sec: 200.0,
            client: "VISIONOS".into(),
            bitrate: Some(128_000),
        }
    }

    #[test]
    fn visitor_cache_simpan_dan_baca() {
        // Nilai unik per tes supaya tidak bentrok dengan
        // cache dari tes lain (static proses).
        let v = format!("Cgt-test-visitor-{}", std::process::id());
        remember_visitor(&v);
        assert_eq!(cached_visitor().as_deref(), Some(v.as_str()));
        // String kosong tidak menimpa yang sudah ada.
        remember_visitor("");
        assert_eq!(cached_visitor().as_deref(), Some(v.as_str()));
    }

    #[test]
    fn validasi_1mib_403_ditolak_langsung() {
        use crate::test_http::{Mode, TestServer};
        // Body > 1 MiB supaya validasi jalan.
        let server = TestServer::start(1024 * 1024 + 4096, Mode::Forbidden);
        let info = stream_info(&server.url(), Some(server.body_len()));
        assert!(
            !url_reaches_past_1mib(&info),
            "403 = URL mentok, harus ditolak tanpa coba ulang"
        );
    }

    #[test]
    fn validasi_1mib_gangguan_sesaat_dicoba_ulang() {
        use crate::test_http::{Mode, TestServer};
        let server = TestServer::start(1024 * 1024 + 4096, Mode::FailFirst(2));
        let info = stream_info(&server.url(), Some(server.body_len()));
        assert!(
            url_reaches_past_1mib(&info),
            "500 dua kali lalu 206 = gangguan sesaat, harus lolos sesudah coba ulang"
        );
    }

    #[test]
    fn validasi_1mib_tidak_tuntas_tetap_dipakai() {
        // Port 1 tertutup: koneksi ditolak (gangguan, bukan
        // bukti URL mentok) — URL tetap dipakai, bukan ditolak.
        let info = stream_info("http://127.0.0.1:1/audio", Some(1024 * 1024 + 4096));
        assert!(
            url_reaches_past_1mib(&info),
            "validasi yang tidak tuntas bukan bukti URL mentok"
        );
    }

    #[test]
    fn validasi_1mib_lagu_pendek_tidak_dicek() {
        // Di bawah 1 MiB: tidak ada request jaringan sama sekali.
        let info = stream_info("http://127.0.0.1:1/audio", Some(512 * 1024));
        assert!(url_reaches_past_1mib(&info));
    }
}
