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

#[test]
fn cache_thumb_berbatas_dan_lru() {
    let mut c: mpb::cache::LruCache<String, i32> = mpb::cache::LruCache::new(3);
    for i in 0..10 {
        c.insert(format!("k{i}"), i);
    }
    assert_eq!(c.len(), 3, "cache tidak boleh lewat batas");
    assert!(!c.contains(&"k0".to_string()));
    assert!(c.contains(&"k9".to_string()));
    // get menandai paling baru: k7 disentuh, insert baru membuang k8.
    assert_eq!(c.get(&"k7".to_string()), Some(7));
    c.insert("baru".into(), 99);
    assert!(c.contains(&"k7".to_string()), "yang baru disentuh bertahan");
    assert!(!c.contains(&"k8".to_string()), "yang paling lama dibuang");
    assert_eq!(c.len(), 3);
}

#[test]
fn status_smtc_dari_state_engine() {
    use mpb::playback::PlaybackState::*;
    // Belum pernah play (antrean restore): Stopped, bukan Playing.
    assert_eq!(mpb::playback::PlaybackState::from_engine(false, false, false, false), Stopped);
    // Stream masih diambil sesudah tekan play: Playing.
    assert_eq!(mpb::playback::PlaybackState::from_engine(true, false, false, false), Playing);
    assert_eq!(mpb::playback::PlaybackState::from_engine(true, true, true, false), Playing);
    // Inti bug 2026-12-10: pause harus Paused, rate 0.
    let paused = mpb::playback::PlaybackState::from_engine(true, true, false, false);
    assert_eq!(paused, Paused);
    assert_eq!(paused.rate(), 0.0);
    assert_eq!(Playing.rate(), 1.0);
    // Error decoder/stream: Stopped.
    assert_eq!(mpb::playback::PlaybackState::from_engine(true, false, false, true), Stopped);
}

#[test]
fn empty_state_center_matematis_semua_ukuran() {
    // (area kiri, atas, kanan, bawah) beberapa ukuran jendela/panel.
    for (l, t, r, b) in [
        (208.0, 72.0, 1180.0, 656.0),
        (208.0, 72.0, 840.0, 656.0),   // panel lirik terbuka
        (208.0, 72.0, 848.0, 324.0),   // jendela kecil 640x420
        (0.0, 0.0, 500.0, 300.0),
    ] {
        let (cx, icon_cy, tr) = mpb::playback::empty_state_layout(l, t, r, b);
        let area_cx = (l + r) / 2.0;
        let area_cy = (t + b) / 2.0;
        assert!((cx - area_cx).abs() < 0.01, "ikon tidak center horizontal");
        // Rect teks simetris terhadap pusat area.
        assert!(((tr.0 + tr.2) / 2.0 - area_cx).abs() < 0.01, "teks tidak center horizontal");
        // Grup ikon(44)+gap(12)+teks(20)=76, pusat grup = pusat area.
        let group_top = icon_cy - 22.0;
        let group_bottom = tr.3;
        assert!((group_bottom - group_top - 76.0).abs() < 0.01);
        assert!(((group_top + group_bottom) / 2.0 - area_cy).abs() < 0.01, "grup tidak center vertikal");
        // Gap ikon->teks tepat 12.
        assert!((tr.1 - (icon_cy + 22.0) - 12.0).abs() < 0.01);
    }
}

#[test]
fn cover_url_dikecilkan_ke_ukuran_tampil() {
    assert_eq!(
        mpb::cover_url_sized("https://yt3.googleusercontent.com/abc=w544-h544-l90-rj", 120),
        "https://yt3.googleusercontent.com/abc=w120-h120-l90-rj"
    );
    assert_eq!(
        mpb::cover_url_sized("https://yt3.googleusercontent.com/abc=s544", 240),
        "https://yt3.googleusercontent.com/abc=w240-h240-l90-rj"
    );
    // Tanpa pola ukuran: apa adanya.
    assert_eq!(
        mpb::cover_url_sized("https://yt3.googleusercontent.com/fixture120", 120),
        "https://yt3.googleusercontent.com/fixture120"
    );
}

#[test]
fn chunk_range_reader_kecil() {
    assert!(mpb::range_reader::CHUNK_SIZE <= 256 * 1024);
}

#[test]
fn akhir_lagu_putus_di_tengah_bukan_habis() {
    use mpb::playback::{track_end, TrackEnd};
    // Kasus bug 2026-12-10: stream 403 di ~65 detik dari lagu 237 detik.
    match track_end(65.0, 237.0, false, Some("stream putus di tengah lagu: http status: 403")) {
        TrackEnd::Failed(e) => assert!(e.contains("403")),
        TrackEnd::Ended => panic!("putus di tengah tidak boleh dianggap habis"),
    }
    // EOF beneran = habis, walau posisi metadata meleset.
    assert_eq!(track_end(235.0, 237.0, true, None), TrackEnd::Ended);
    // File lokal selesai di ujung durasi.
    assert_eq!(track_end(236.5, 237.0, false, None), TrackEnd::Ended);
    // Berhenti jauh sebelum ujung tanpa error reader = gagal jujur.
    assert!(matches!(track_end(40.0, 237.0, false, None), TrackEnd::Failed(_)));
    // Durasi tidak diketahui + EOF = habis.
    assert_eq!(track_end(0.0, 0.0, true, None), TrackEnd::Ended);
}

#[test]
fn parse_home_seksi_lagu_dan_playlist() {
    let data = serde_json::json!({
        "contents": {"sectionListRenderer": {"contents": [
            {"musicCarouselShelfRenderer": {
                "header": {"musicCarouselShelfBasicHeaderRenderer": {"title": {"runs": [{"text": "Mix lagu"}]}}},
                "contents": [
                    {"musicResponsiveListItemRenderer": {
                        "playlistItemData": {"videoId": "abc123"},
                        "flexColumns": [
                            {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Lagu Satu"}]}}},
                            {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Artis A"}]}}}
                        ],
                        "fixedColumns": [
                            {"musicResponsiveListItemFixedColumnRenderer": {"text": {"runs": [{"text": "4.11"}]}}}
                        ]
                    }}
                ]
            }},
            {"musicCarouselShelfRenderer": {
                "header": {"musicCarouselShelfBasicHeaderRenderer": {"title": {"runs": [{"text": "Throwbacks"}]}}},
                "contents": [
                    {"musicTwoRowItemRenderer": {
                        "title": {"runs": [{"text": "Rock 80an"}]},
                        "subtitle": {"runs": [{"text": "Bon Jovi, Queen"}]},
                        "navigationEndpoint": {"browseEndpoint": {"browseId": "VLRDCLAK5uy_x"}},
                        "thumbnailRenderer": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": [
                            {"url": "https://yt3.googleusercontent.com/p=w226-h226-l90-rj"}
                        ]}}}
                    }},
                    {"musicTwoRowItemRenderer": {
                        "title": {"runs": [{"text": "Album Saja"}]},
                        "subtitle": {"runs": [{"text": "Album"}]},
                        "navigationEndpoint": {"browseEndpoint": {"browseId": "MPREb_album"}}
                    }}
                ]
            }}
        ]}}
    });
    let sections = mpb::innertube::parse_home(&data);
    assert_eq!(sections.len(), 2);
    assert_eq!(sections[0].title, "Mix lagu");
    assert_eq!(sections[0].songs.len(), 1);
    assert_eq!(sections[0].songs[0].title, "Lagu Satu");
    assert_eq!(sections[0].songs[0].duration_sec, 251.0, "durasi fixed 4.11 = 4:11");
    assert_eq!(sections[1].playlists.len(), 1, "album MPREb dilewati");
    assert_eq!(sections[1].playlists[0].title, "Rock 80an");
    assert_eq!(sections[1].playlists[0].browse_id, "VLRDCLAK5uy_x");
}

#[test]
fn playlist_lokal_tambah_duplikat_hapus_dan_simpan_muat() {
    let mut p = mpb::model::Playlist::new("Favorit".into());
    assert!(p.add(track("a")));
    assert!(p.add(track("b")));
    assert!(!p.add(track("a")), "duplikat tidak masuk dua kali");
    assert_eq!(p.tracks.len(), 2);
    assert!(p.remove(0));
    assert_eq!(p.tracks[0].title, "b");
    assert!(!p.remove(9));
    // Simpan/muat lewat JSON settings, termasuk settings lama tanpa field.
    let s = mpb::settings::Settings {
        playlists: vec![p],
        ..Default::default()
    };
    let json = serde_json::to_string(&s).unwrap();
    let back: mpb::settings::Settings = serde_json::from_str(&json).unwrap();
    assert_eq!(back.playlists.len(), 1);
    assert_eq!(back.playlists[0].name, "Favorit");
    let lama = r#"{"volume":0.5,"last_folder":null,"shuffle":false,"repeat":"Off","queue":[],"queue_index":0}"#;
    let old: mpb::settings::Settings = serde_json::from_str(lama).unwrap();
    assert!(old.playlists.is_empty(), "settings lama tetap kebaca");
}
