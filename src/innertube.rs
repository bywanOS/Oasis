use crate::model::{HomeSection, PlaylistCard, Source, Track};
use serde_json::{json, Value};

// Kunci publik WEB_REMIX yang memang dikirim ke semua browser pengunjung
// music.youtube.com (sama seperti dipakai ytmusicapi). Bukan rahasia akun.
const WEB_REMIX_KEY: &str = "AIzaSyC9XL3ZjWddXya6X74dJoCTL-WEYFDNX30";
const WEB_REMIX_VER: &str = "1.20260114.03.00";
const UA_WEB: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
const PARAMS_SONGS: &str = "EgWKAQIIAWoKEAoQAxAEEAkQBQ==";

#[derive(Clone, Debug)]
pub struct StreamInfo {
    pub url: String,
    pub mime: String,
    pub itag: i64,
    pub content_length: Option<u64>,
    pub duration_sec: f64,
    pub client: String,
}

fn post_json(url: &str, body: &Value, headers: &[(&str, &str)]) -> Result<Value, String> {
    let agent = crate::http_agent();
    let mut req = agent.post(url).header("Content-Type", "application/json");
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let mut resp = req
        .send_json(body)
        .map_err(|e| format!("jaringan: {e}"))?;
    resp.body_mut()
        .read_json::<Value>()
        .map_err(|e| format!("respons tidak terbaca: {e}"))
}

pub fn search(query: &str) -> Result<(Vec<Track>, Option<String>), String> {
    let body = json!({
        "context": {"client": {
            "clientName": "WEB_REMIX", "clientVersion": WEB_REMIX_VER,
            "hl": "en", "gl": "ID", "utcOffsetMinutes": 420
        }},
        "query": query,
        "params": PARAMS_SONGS
    });
    let url = format!(
        "https://music.youtube.com/youtubei/v1/search?key={WEB_REMIX_KEY}&prettyPrint=false"
    );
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
                .filter_map(|r| r.get("text").and_then(|t| t.as_str()).map(|s| s.to_string()))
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
        album = cols.get(2).map(|c| runs(c).join("")).unwrap_or_default().trim().to_string();
    }
    if duration == 0.0 {
        // Playlist/Home: durasi di fixedColumns, format lokal "4.11".
        if let Some(fixed) = item.get("fixedColumns").and_then(|f| f.as_array()) {
            for col in fixed {
                let txt: String = col
                    .pointer("/musicResponsiveListItemFixedColumnRenderer/text/runs")
                    .and_then(|r| r.as_array())
                    .map(|arr| arr.iter().filter_map(|r| r.get("text").and_then(|t| t.as_str())).collect())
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
pub fn stream_url(video_id: &str, visitor: Option<&str>) -> Result<StreamInfo, String> {
    let visitor_owned;
    let visitor = match visitor {
        Some(v) if !v.is_empty() => Some(v),
        _ => {
            visitor_owned = fetch_visitor();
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
fn url_reaches_past_1mib(info: &StreamInfo) -> bool {
    match info.content_length {
        Some(clen) if clen > 1024 * 1024 => crate::http_agent()
            .get(&info.url)
            .header("Range", "bytes=1048576-1048576")
            .call()
            .is_ok(),
        _ => true,
    }
}

/// Ambil stream dari satu client tertentu (probe/diagnosis).
pub fn stream_url_client(name: &str, video_id: &str, visitor: Option<&str>) -> Result<StreamInfo, String> {
    let pc = player_clients().into_iter().find(|c| c.name == name).ok_or("client tidak dikenal")?;
    try_player(&pc, video_id, visitor)
}

fn try_player(pc: &PlayerClient, video_id: &str, visitor: Option<&str>) -> Result<StreamInfo, String> {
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
        let br = f.get("averageBitrate").and_then(|v| v.as_i64()).unwrap_or(0);
        let family = if mime.starts_with("audio/mp4") {
            2_000_000
        } else if mime.starts_with("audio/mpeg") || mime.starts_with("audio/ogg") {
            1_000_000
        } else {
            0
        };
        let score = family + br;
        if score > best_score {
            best_score = score;
            best = Some(f);
        }
    }
    let f = best.ok_or("tidak ada format audio ber-URL langsung")?;
    Ok(StreamInfo {
        url: f.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        mime: f.get("mimeType").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        itag: f.get("itag").and_then(|v| v.as_i64()).unwrap_or(0),
        content_length: f
            .get("contentLength")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<u64>().ok()),
        duration_sec: duration,
        client: client_name.to_string(),
    })
}

fn browse(browse_id: &str) -> Result<Value, String> {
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
                    }
                } else if let Some(card) = item.get("musicTwoRowItemRenderer") {
                    if let Some(c) = parse_playlist_card(card) {
                        section.playlists.push(c);
                    }
                }
            }
        }
        if !section.songs.is_empty() || !section.playlists.is_empty() {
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

fn parse_playlist_card(item: &Value) -> Option<PlaylistCard> {
    let browse_id = item
        .pointer("/navigationEndpoint/browseEndpoint/browseId")
        .and_then(|v| v.as_str())?
        .to_string();
    // Hanya playlist (VL...) yang bisa dibuka isinya di sini; album
    // MPREb dan artis UC dilewati jujur, bukan diklik lalu kosong.
    if !browse_id.starts_with("VL") {
        return None;
    }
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
    let cover_url = item
        .pointer("/thumbnailRenderer/musicThumbnailRenderer/thumbnail/thumbnails")
        .and_then(|t| t.as_array())
        .and_then(|arr| arr.last())
        .and_then(|t| t.get("url"))
        .and_then(|u| u.as_str())
        .map(|s| crate::cover_url_sized(s, 544));
    Some(PlaylistCard {
        title: title.trim().to_string(),
        subtitle: runs_text("/subtitle/runs").trim().to_string(),
        browse_id,
        cover_url,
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
                    if let Some(c) = parse_playlist_card(card) {
                        if !out.iter().any(|x| x.browse_id == c.browse_id) {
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
                            if !title.trim().is_empty()
                                && !out.iter().any(|x| x.browse_id == bid)
                            {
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

/// Nama akun dari account_menu (activeAccountHeaderRenderer).
pub fn parse_account_name(data: &Value) -> Option<String> {
    fn find<'a>(v: &'a Value) -> Option<&'a Value> {
        match v {
            Value::Object(map) => {
                if let Some(h) = map.get("activeAccountHeaderRenderer") {
                    return Some(h);
                }
                map.values().find_map(find)
            }
            Value::Array(arr) => arr.iter().find_map(find),
            _ => None,
        }
    }
    let h = find(data)?;
    let runs_text = |k: &str| -> String {
        h.pointer(&format!("/{k}/runs"))
            .and_then(|r| r.as_array())
            .map(|a| a.iter().filter_map(|r| r.get("text").and_then(|t| t.as_str())).collect())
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

pub fn account_name(cookie: &str) -> Option<String> {
    let body = json!({
        "context": {"client": {
            "clientName": "WEB_REMIX", "clientVersion": WEB_REMIX_VER,
            "hl": "id", "gl": "ID", "utcOffsetMinutes": 420
        }}
    });
    let url = format!(
        "https://music.youtube.com/youtubei/v1/account/account_menu?key={WEB_REMIX_KEY}&prettyPrint=false"
    );
    let auth = crate::auth::authorization_header(cookie)?;
    let data = post_json(
        &url,
        &body,
        &[
            ("User-Agent", UA_WEB),
            ("Origin", "https://music.youtube.com"),
            ("Authorization", &auth),
            ("Cookie", cookie),
            ("X-Goog-AuthUser", "0"),
        ],
    )
    .ok()?;
    parse_account_name(&data)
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
            });
        } else if let Some(e) = auth_error(&data) {
            last_err = e;
        }
    }
    for (browse_id, title) in [("VLLM", "Lagu disukai"), ("FEmusic_history", "Riwayat putar")] {
        if let Ok(data) = browse_auth(browse_id, cookie) {
            let mut tracks = parse_search(&data);
            tracks.truncate(50);
            if !tracks.is_empty() {
                out.push(HomeSection {
                    title: title.into(),
                    songs: tracks,
                    playlists: Vec::new(),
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
