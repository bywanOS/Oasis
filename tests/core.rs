use mpb::lrc::{active_line, parse_lrc};
use mpb::model::{Source, Track};
use mpb::queue::{Queue, Repeat};

fn track(n: &str) -> Track {
    Track {
        title: n.into(),
        artist: "A".into(),
        album: String::new(),
        duration_sec: 100.0,
        cover_url: None,
        source: Source::Local { path: format!("/{n}.mp3") },
    }
}

#[test]
fn lrc_parse_multi_tag_offset_dan_metadata() {
    let lines = parse_lrc("[ar:Someone]\n[offset:500]\n[00:01.00][00:05.50]halo\n[00:03.25]dunia\nbaris polos dibuang\n");
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0].text, "halo");
    assert!((lines[0].at - 1.5).abs() < 0.001);
    assert_eq!(lines[1].text, "dunia");
    assert_eq!(lines[2].at, 6.0);
    assert_eq!(active_line(&lines, 0.5), None);
    assert_eq!(active_line(&lines, 4.0), Some(1));
    assert_eq!(active_line(&lines, 99.0), Some(2));
}

#[test]
fn queue_next_prev_repeat_off_berhenti_di_ujung() {
    let mut q = Queue::new();
    q.set(vec![track("a"), track("b")], 0);
    assert_eq!(q.current().unwrap().title, "a");
    assert_eq!(q.advance(true).unwrap().title, "b");
    assert!(q.advance(true).is_none(), "auto di ujung repeat off harus berhenti");
    assert_eq!(q.back().unwrap().title, "a");
}

#[test]
fn queue_repeat_one_dan_all() {
    let mut q = Queue::new();
    q.set(vec![track("a"), track("b")], 1);
    q.repeat = Repeat::One;
    assert_eq!(q.advance(true).unwrap().title, "b", "auto repeat one menahan lagu");
    assert_eq!(q.advance(false).unwrap().title, "a", "manual next tetap maju");
    q.repeat = Repeat::All;
    q.jump_to(1);
    assert_eq!(q.advance(true).unwrap().title, "a");
}

#[test]
fn queue_shuffle_lagu_pilihan_tetap_pertama_dan_semua_kebagian() {
    let mut q = Queue::new();
    q.shuffle = true;
    q.set((0..10).map(|i| track(&i.to_string())).collect(), 4);
    assert_eq!(q.current().unwrap().title, "4");
    let mut seen = vec![q.current().unwrap().title.clone()];
    q.repeat = Repeat::All;
    for _ in 0..9 {
        seen.push(q.advance(false).unwrap().title.clone());
    }
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 10, "shuffle harus permutasi, bukan duplikat");
}

#[test]
fn innertube_parse_search_fixture() {
    let raw = include_str!("fixtures/search.json");
    let v: serde_json::Value = serde_json::from_str(raw).unwrap();
    let tracks = mpb::innertube::parse_search(&v);
    assert_eq!(tracks.len(), 2);
    assert_eq!(tracks[0].title, "Losing Us.");
    assert_eq!(tracks[0].artist, "Raissa Anggiani");
    assert_eq!(tracks[0].album, "Losing Us.");
    assert_eq!(tracks[0].duration_sec, 237.0);
    assert_eq!(
        tracks[0].cover_url.as_deref(),
        Some("https://yt3.googleusercontent.com/fixture120")
    );
    assert_eq!(tracks[1].duration_sec, 3723.0);
    assert_eq!(tracks[1].album, "");
}

#[test]
fn innertube_parse_player_pilih_audio_terbaik_dan_error_jujur() {
    let ok = serde_json::json!({
        "playabilityStatus": {"status": "OK"},
        "videoDetails": {"lengthSeconds": "237"},
        "streamingData": {"adaptiveFormats": [
            {"itag": 140, "mimeType": "audio/mp4", "averageBitrate": 129578, "url": "https://h/140", "contentLength": "3836898"},
            {"itag": 251, "mimeType": "audio/webm; codecs=\"opus\"", "averageBitrate": 141887, "url": "https://h/251", "contentLength": "4201671"},
            {"itag": 137, "mimeType": "video/mp4", "averageBitrate": 999999, "url": "https://h/v"},
            {"itag": 999, "mimeType": "audio/mp4", "averageBitrate": 999999, "signatureCipher": "x"}
        ]}
    });
    let info = mpb::innertube::parse_player(&ok, "ANDROID_VR").unwrap();
    // m4a/AAC wajib menang atas opus walau bitrate opus lebih tinggi:
    // symphonia tidak bisa decode opus (gagal nyata di laptop 2026-12-10).
    assert_eq!(info.itag, 140);
    assert_eq!(info.content_length, Some(3836898));
    let bad = serde_json::json!({"playabilityStatus": {"status": "LOGIN_REQUIRED", "reason": "Sign in to confirm you're not a bot"}});
    let err = mpb::innertube::parse_player(&bad, "IOS").unwrap_err();
    assert!(err.contains("LOGIN_REQUIRED"));
}

#[test]
fn scan_lokal_hanya_audio_dan_metadata_fallback_nama_file() {
    let dir = std::env::temp_dir().join(format!("mpb-scan-test-{}", std::process::id()));
    let sub = dir.join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(dir.join("lagu satu.mp3"), b"bukan mp3 asli").unwrap();
    std::fs::write(sub.join("dua.flac"), b"x").unwrap();
    std::fs::write(dir.join("catatan.txt"), b"x").unwrap();
    std::fs::write(dir.join("cover.jpg"), b"x").unwrap();
    let tracks = mpb::local::scan_folder(&dir);
    assert_eq!(tracks.len(), 2);
    assert!(tracks.iter().any(|t| t.title == "lagu satu"));
    assert!(tracks.iter().all(|t| t.is_local()));
    let _ = std::fs::remove_dir_all(&dir);
}
