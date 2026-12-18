use oasis::lrc::{active_line, find_matches, parse_lrc};
use oasis::model::{Source, Track};
use oasis::queue::{Queue, Repeat};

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
fn lirik_search_case_insensitive_dan_query_kosong() {
    let lines = parse_lrc("[00:01.00]Kulepas semua\n[00:03.00]tak akan kuulangi\n[00:05.00]KULEPAS lagi\n");
    assert_eq!(find_matches(&lines, "kulepas"), vec![0, 2]);
    assert_eq!(find_matches(&lines, "  TAK "), vec![1]);
    assert!(find_matches(&lines, "").is_empty());
    assert!(find_matches(&lines, "tidakada").is_empty());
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
    let tracks = oasis::innertube::parse_search(&v);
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
    let info = oasis::innertube::parse_player(&ok, "ANDROID_VR").unwrap();
    // m4a/AAC wajib menang atas opus walau bitrate opus lebih tinggi:
    // symphonia tidak bisa decode opus (gagal nyata di laptop 2026-12-10).
    assert_eq!(info.itag, 140);
    assert_eq!(info.content_length, Some(3836898));
    // Batch 12 W1: bitrate server ikut StreamInfo buat panel
    // Audio Pipeline; codec mime bare "audio/mp4" tanpa
    // codecs= tetap AAC lewat cadangan itag 140.
    assert_eq!(info.bitrate, Some(129578));
    assert_eq!(
        oasis::codec_from_mime(&info.mime).or_else(|| oasis::codec_from_itag(info.itag)),
        Some("AAC")
    );
    let bad = serde_json::json!({"playabilityStatus": {"status": "LOGIN_REQUIRED", "reason": "Sign in to confirm you're not a bot"}});
    let err = oasis::innertube::parse_player(&bad, "IOS").unwrap_err();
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
    let tracks = oasis::local::scan_folder(&dir);
    assert_eq!(tracks.len(), 2);
    assert!(tracks.iter().any(|t| t.title == "lagu satu"));
    assert!(tracks.iter().all(|t| t.is_local()));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cache_thumb_berbatas_dan_lru() {
    let mut c: oasis::cache::LruCache<String, i32> = oasis::cache::LruCache::new(3);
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
    use oasis::playback::PlaybackState::*;
    // Belum pernah play (antrean restore): Stopped, bukan Playing.
    assert_eq!(oasis::playback::PlaybackState::from_engine(false, false, false, false), Stopped);
    // Stream masih diambil sesudah tekan play: Playing.
    assert_eq!(oasis::playback::PlaybackState::from_engine(true, false, false, false), Playing);
    assert_eq!(oasis::playback::PlaybackState::from_engine(true, true, true, false), Playing);
    // Inti bug 2026-12-10: pause harus Paused, rate 0.
    let paused = oasis::playback::PlaybackState::from_engine(true, true, false, false);
    assert_eq!(paused, Paused);
    assert_eq!(paused.rate(), 0.0);
    assert_eq!(Playing.rate(), 1.0);
    // Error decoder/stream: Stopped.
    assert_eq!(oasis::playback::PlaybackState::from_engine(true, false, false, true), Stopped);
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
        let (cx, icon_cy, tr) = oasis::playback::empty_state_layout(l, t, r, b);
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
        oasis::cover_url_sized("https://yt3.googleusercontent.com/abc=w544-h544-l90-rj", 120),
        "https://yt3.googleusercontent.com/abc=w120-h120-l90-rj"
    );
    assert_eq!(
        oasis::cover_url_sized("https://yt3.googleusercontent.com/abc=s544", 240),
        "https://yt3.googleusercontent.com/abc=w240-h240-l90-rj"
    );
    // Tanpa pola ukuran: apa adanya.
    assert_eq!(
        oasis::cover_url_sized("https://yt3.googleusercontent.com/fixture120", 120),
        "https://yt3.googleusercontent.com/fixture120"
    );
}

#[test]
fn chunk_range_reader_kecil() {
    assert!(oasis::range_reader::CHUNK_SIZE <= 256 * 1024);
}

#[test]
fn akhir_lagu_putus_di_tengah_bukan_habis() {
    use oasis::playback::{track_end, TrackEnd};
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
    let sections = oasis::innertube::parse_home(&data);
    assert_eq!(sections.len(), 2);
    assert_eq!(sections[0].title, "Mix lagu");
    assert_eq!(sections[0].songs.len(), 1);
    assert_eq!(sections[0].songs[0].title, "Lagu Satu");
    assert_eq!(sections[0].songs[0].duration_sec, 251.0, "durasi fixed 4.11 = 4:11");
    assert_eq!(sections[1].playlists.len(), 2, "album MPREb kini diterima sebagai kartu Album (batch 10)");
    assert_eq!(sections[1].playlists[0].title, "Rock 80an");
    assert_eq!(sections[1].playlists[0].browse_id, "VLRDCLAK5uy_x");
    assert_eq!(sections[1].playlists[0].kind, oasis::model::CardKind::Playlist);
    assert_eq!(sections[1].playlists[1].title, "Album Saja");
    assert_eq!(sections[1].playlists[1].kind, oasis::model::CardKind::Album);
}

#[test]
fn playlist_lokal_tambah_duplikat_hapus_dan_simpan_muat() {
    let mut p = oasis::model::Playlist::new("Favorit".into());
    assert!(p.add(track("a")));
    assert!(p.add(track("b")));
    assert!(!p.add(track("a")), "duplikat tidak masuk dua kali");
    assert_eq!(p.tracks.len(), 2);
    assert!(p.remove(0));
    assert_eq!(p.tracks[0].title, "b");
    assert!(!p.remove(9));
    // Simpan/muat lewat JSON settings, termasuk settings lama tanpa field.
    let s = oasis::settings::Settings {
        playlists: vec![p],
        ..Default::default()
    };
    let json = serde_json::to_string(&s).unwrap();
    let back: oasis::settings::Settings = serde_json::from_str(&json).unwrap();
    assert_eq!(back.playlists.len(), 1);
    assert_eq!(back.playlists[0].name, "Favorit");
    let lama = r#"{"volume":0.5,"last_folder":null,"shuffle":false,"repeat":"Off","queue":[],"queue_index":0}"#;
    let old: oasis::settings::Settings = serde_json::from_str(lama).unwrap();
    assert!(old.playlists.is_empty(), "settings lama tetap kebaca");
}

#[test]
fn migrasi_settings_musicplayerbywan_ke_oasis() {
    let base = std::env::temp_dir().join(format!("oasis-migrasi-test-{}", std::process::id()));
    let legacy = base.join("MusicPlayerBywan").join("settings.json");
    let new = base.join("Oasis").join("settings.json");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(legacy.parent().unwrap()).unwrap();
    let isi = r#"{"volume":0.5,"last_folder":null,"shuffle":true,"repeat":"All","queue":[],"queue_index":0,"playlists":[{"name":"Favorit","tracks":[]}]}"#;
    std::fs::write(&legacy, isi).unwrap();
    assert!(oasis::settings::migrate_settings(&new, &legacy), "migrasi pertama jalan");
    assert_eq!(std::fs::read_to_string(&new).unwrap(), isi, "isi utuh pindah");
    assert!(legacy.exists(), "file lama tidak dihapus");
    let s: oasis::settings::Settings =
        serde_json::from_str(&std::fs::read_to_string(&new).unwrap()).unwrap();
    assert_eq!(s.playlists.len(), 1, "playlist ikut pindah");
    // Settings Oasis yang sudah ada tidak ditimpa migrasi ulang.
    std::fs::write(&new, "{}").unwrap();
    assert!(!oasis::settings::migrate_settings(&new, &legacy));
    assert_eq!(std::fs::read_to_string(&new).unwrap(), "{}");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn parse_home_album_dari_flex_ketiga_bukan_pemutaran() {
    // Bentuk asli Home live 2026-12-10: flex1 "Artis • 165 jt
    // pemutaran", flex2 album, tidak ada fixedColumns/durasi.
    let data = serde_json::json!({
        "contents": {"sectionListRenderer": {"contents": [
            {"musicCarouselShelfRenderer": {
                "header": {"musicCarouselShelfBasicHeaderRenderer": {"title": {"runs": [{"text": "Mix lagu"}]}}},
                "contents": [
                    {"musicResponsiveListItemRenderer": {
                        "playlistItemData": {"videoId": "xyz789"},
                        "flexColumns": [
                            {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Negoro Angin"}]}}},
                            {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Denny Caknan"}, {"text": " • "}, {"text": "165 jt pemutaran"}]}}},
                            {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Negoro Angin"}]}}}
                        ]
                    }}
                ]
            }}
        ]}}
    });
    let sections = oasis::innertube::parse_home(&data);
    let t = &sections[0].songs[0];
    assert_eq!(t.artist, "Denny Caknan");
    assert_eq!(t.album, "Negoro Angin", "album dari flex ketiga");
    assert_eq!(t.duration_sec, 0.0, "durasi Home memang tidak dikirim server");
}

#[test]
fn parse_library_cards_dan_nama_akun() {
    let data = serde_json::json!({"contents": {"gridRenderer": {"items": [
        {"musicTwoRowItemRenderer": {
            "navigationEndpoint": {"browseEndpoint": {"browseId": "VLPLabc"}},
            "title": {"runs": [{"text": "Playlist Saya"}]},
            "subtitle": {"runs": [{"text": "12 lagu"}]},
            "thumbnailRenderer": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": [{"url": "https://x=w544-h544"}]}}}
        }},
        {"musicTwoRowItemRenderer": {
            "navigationEndpoint": {"browseEndpoint": {"browseId": "MPREb_album"}},
            "title": {"runs": [{"text": "Album dilewati"}]},
            "subtitle": {"runs": []}
        }},
        {"musicResponsiveListItemRenderer": {
            "navigationEndpoint": {"browseEndpoint": {"browseId": "VLPLdef"}},
            "flexColumns": [
                {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Dari List"}]}}},
                {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "3 lagu"}]}}}
            ]
        }}
    ]}}});
    let cards = oasis::innertube::parse_library_cards(&data);
    assert_eq!(cards.len(), 2, "library tetap VL saja: album MPREb dilewati di sini");
    assert_eq!(cards[0].title, "Playlist Saya");
    assert_eq!(cards[1].browse_id, "VLPLdef");

    let menu = serde_json::json!({"actions": [{"openPopupAction": {"popup": {
        "multiPageMenuRenderer": {"header": {"activeAccountHeaderRenderer": {
            "accountName": {"runs": [{"text": "Mr Wan"}]},
            "channelHandle": {"runs": [{"text": "@mrwan"}]}
        }}}
    }}}]});
    assert_eq!(oasis::innertube::parse_account_name(&menu).as_deref(), Some("Mr Wan"));
    assert_eq!(oasis::innertube::parse_account_name(&serde_json::json!({})), None);
}

#[test]
fn seek_dijepit_ekor_dan_vonis_akhir_sesudah_seek_ke_ujung() {
    use oasis::playback::{clamp_seek, track_end, TrackEnd};
    // Drag timeline sampai mentok kanan: bukan persis durasi.
    assert_eq!(clamp_seek(237.0, 237.0), 236.25);
    assert_eq!(clamp_seek(999.0, 237.0), 236.25);
    assert_eq!(clamp_seek(-5.0, 237.0), 0.0);
    assert_eq!(clamp_seek(f64::NAN, 237.0), 0.0);
    // Seek maju-mundur biasa tidak diubah.
    assert_eq!(clamp_seek(65.0, 237.0), 65.0);
    assert_eq!(clamp_seek(0.0, 237.0), 0.0, "replay/prev ke awal sah");
    // Durasi tidak diketahui (lokal): cuma jepit bawah.
    assert_eq!(clamp_seek(500.0, 0.0), 500.0);
    // Sesudah seek ke ujung, last_pos = target terjepit, lagu
    // habis sendiri -> Ended (dulu last_pos basi -> Failed).
    let last_pos = clamp_seek(237.0, 237.0);
    assert_eq!(track_end(last_pos, 237.0, false, None), TrackEnd::Ended);
    // Seek pas pause ke tengah lalu stream putus: tetap Failed jujur.
    assert!(matches!(
        track_end(clamp_seek(100.0, 237.0), 237.0, false, Some("putus")),
        TrackEnd::Failed(_)
    ));
}

#[test]
fn parse_account_photo_thumbnail_terbesar_dan_account_info() {
    // Fixture bentuk account_menu asli: header di dalam popup,
    // accountPhoto.thumbnails urutan tidak menaik di sini biar
    // terbukti yang dipilih memang yang terbesar, bukan yang terakhir.
    let menu = serde_json::json!({"actions": [{"openPopupAction": {"popup": {
        "multiPageMenuRenderer": {"header": {"activeAccountHeaderRenderer": {
            "accountName": {"runs": [{"text": "Mr Wan"}]},
            "channelHandle": {"runs": [{"text": "@mrwan"}]},
            "accountPhoto": {"thumbnails": [
                {"url": "https://lh3.googleusercontent.com/a/foto=s176-c-k-c0x00ffffff-no-rj", "width": 176, "height": 176},
                {"url": "https://lh3.googleusercontent.com/a/foto=s88-c-k-c0x00ffffff-no-rj", "width": 88, "height": 88},
                {"url": "https://lh3.googleusercontent.com/a/foto=s44-c-k-c0x00ffffff-no-rj", "width": 44, "height": 44}
            ]}
        }}}
    }}}]});
    // Terbesar (176) yang menang, diminta 288px kayak APK v31.
    assert_eq!(
        oasis::innertube::parse_account_photo(&menu).as_deref(),
        Some("https://lh3.googleusercontent.com/a/foto=w288-h288-l90-rj")
    );
    let (name, photo) = oasis::innertube::parse_account_info(&menu);
    assert_eq!(name.as_deref(), Some("Mr Wan"));
    assert_eq!(
        photo.as_deref(),
        Some("https://lh3.googleusercontent.com/a/foto=w288-h288-l90-rj")
    );

    // Tanpa accountPhoto: foto None jujur, nama tetap kebaca.
    let tanpa_foto = serde_json::json!({"header": {"activeAccountHeaderRenderer": {
        "accountName": {"runs": [{"text": "Mr Wan"}]}
    }}});
    assert_eq!(oasis::innertube::parse_account_photo(&tanpa_foto), None);
    assert_eq!(
        oasis::innertube::parse_account_info(&tanpa_foto),
        (Some("Mr Wan".to_string()), None)
    );

    // accountPhoto kosong / respons kosong: tidak karang foto.
    let foto_kosong = serde_json::json!({"header": {"activeAccountHeaderRenderer": {
        "channelHandle": {"runs": [{"text": "@mrwan"}]},
        "accountPhoto": {"thumbnails": []}
    }}});
    assert_eq!(
        oasis::innertube::parse_account_info(&foto_kosong),
        (Some("@mrwan".to_string()), None)
    );
    assert_eq!(
        oasis::innertube::parse_account_info(&serde_json::json!({})),
        (None, None)
    );
}

fn yt_track(id: &str, title: &str, artist: &str, duration_sec: f64) -> Track {
    Track {
        title: title.into(),
        artist: artist.into(),
        album: String::new(),
        duration_sec,
        cover_url: None,
        source: Source::YouTube { video_id: id.into() },
    }
}

#[test]
fn music_video_score_ketat_judul_artis_durasi() {
    use oasis::innertube::music_video_score;
    let song = yt_track("songid00001", "Negoro Angin", "Denny Caknan", 237.0);

    // MV resmi: embel-embel dibuang, judul inti persis, selisih 13 dtk.
    let mv = yt_track("mvExact0001", "Negoro Angin (Official Music Video)", "Denny Caknan", 250.0);
    assert_eq!(music_video_score(&song, &mv), Some(13.0));
    // Judul lagu terkandung di judul MV: boleh, kena penalti 20.
    let mv2 = yt_track("mvContain01", "Denny Caknan - Negoro Angin Official MV", "Denny Caknan", 237.0);
    assert_eq!(music_video_score(&song, &mv2), Some(20.0));
    // Artis feat di lagu, kandidat artis utama saja: cocok.
    let song_feat = yt_track("songid00002", "Negoro Angin", "Denny Caknan feat. Someone", 237.0);
    assert!(music_video_score(&song_feat, &mv).is_some());

    // Tolak: videoId sama (itu lagu audionya sendiri).
    let sama = yt_track("songid00001", "Negoro Angin (Official Music Video)", "Denny Caknan", 237.0);
    assert_eq!(music_video_score(&song, &sama), None);
    // Tolak: embel-embel terlarang yang tidak ada di judul lagu.
    for judul in [
        "Negoro Angin (Sped Up)",
        "Negoro Angin (sped-up version)",
        "Negoro Angin Live at Jakarta",
        "Negoro Angin Karaoke",
        "Negoro Angin (Lyric Video)",
        "Negoro Angin Cover by Someone",
        "Negoro Angin Remix",
        "Negoro Angin Nightcore",
        "Negoro Angin (Slowed)",
    ] {
        let cand = yt_track("mvBad000001", judul, "Denny Caknan", 237.0);
        assert_eq!(music_video_score(&song, &cand), None, "harus ditolak: {judul}");
    }
    // Kata terlarang yang memang bagian judul lagu tidak menolak.
    let song_live = yt_track("songid00003", "Live Forever", "Denny Caknan", 237.0);
    let mv_live = yt_track("mvLive00001", "Live Forever (Official Music Video)", "Denny Caknan", 240.0);
    assert!(music_video_score(&song_live, &mv_live).is_some());

    // Tolak: judul inti beda / artis beda / artis kosong.
    let beda_judul = yt_track("mvDiff00001", "Lagu Lain (Official Music Video)", "Denny Caknan", 237.0);
    assert_eq!(music_video_score(&song, &beda_judul), None);
    let beda_artis = yt_track("mvDiff00002", "Negoro Angin (Official Music Video)", "Artis Lain", 237.0);
    assert_eq!(music_video_score(&song, &beda_artis), None);
    let artis_kosong = yt_track("mvDiff00003", "Negoro Angin (Official Music Video)", "", 237.0);
    assert_eq!(music_video_score(&song, &artis_kosong), None);

    // Durasi: selisih tepat 45 dtk lolos, 46 ditolak.
    let pas45 = yt_track("mvDur000001", "Negoro Angin (Official Music Video)", "Denny Caknan", 282.0);
    assert_eq!(music_video_score(&song, &pas45), Some(45.0));
    let lewat45 = yt_track("mvDur000002", "Negoro Angin (Official Music Video)", "Denny Caknan", 283.0);
    assert_eq!(music_video_score(&song, &lewat45), None);
    // Durasi kandidat tidak diketahui: tidak menolak (paritas APK),
    // tapi penalti 999 bikin dia kalah dari kandidat berdurasi jelas.
    let tak_tahu = yt_track("mvDur000003", "Negoro Angin (Official Music Video)", "Denny Caknan", 0.0);
    assert_eq!(music_video_score(&song, &tak_tahu), Some(999.0));
}

#[test]
fn pick_music_video_hanya_omv_dan_skor_terkecil() {
    // Fixture respons search filter Video: item responsive list,
    // subtitle video "Artis • views • durasi".
    let item = |id: &str, title: &str, subtitle: &str, video_type: &str| {
        serde_json::json!({"musicResponsiveListItemRenderer": {
            "playlistItemData": {"videoId": id},
            "musicVideoType": video_type,
            "flexColumns": [
                {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": title}]}}},
                {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": subtitle}]}}}
            ]
        }})
    };
    let song = yt_track("songid00001", "Negoro Angin", "Denny Caknan", 237.0);
    let data = serde_json::json!({"contents": {"sectionListRenderer": {"contents": [
        // ATV persis + durasi persis: tetap ditolak, bukan OMV.
        item("atvExact001", "Negoro Angin", "Denny Caknan • 1 jt pemutaran • 3:57", "MUSIC_VIDEO_TYPE_ATV"),
        // OMV judul terkandung, durasi persis: skor 20.
        item("mvContain01", "Denny Caknan - Negoro Angin Official MV", "Denny Caknan • 2 jt pemutaran • 3:57", "MUSIC_VIDEO_TYPE_OMV"),
        // OMV sped-up ikut ke-tag OMV: ditolak saringan judul.
        item("mvSpedUp001", "Negoro Angin (Sped Up)", "Denny Caknan • 3 jt pemutaran • 3:10", "MUSIC_VIDEO_TYPE_OMV"),
        // OMV judul inti persis, selisih 13 dtk: skor 13, menang.
        item("mvExact0001", "Negoro Angin (Official Music Video)", "Denny Caknan • 5 jt pemutaran • 4:10", "MUSIC_VIDEO_TYPE_OMV"),
        // OMV artis lain: ditolak.
        item("mvWrongArt1", "Negoro Angin (Official Music Video)", "Artis Lain • 1 jt pemutaran • 3:57", "MUSIC_VIDEO_TYPE_OMV")
    ]}}});
    let picked = oasis::innertube::pick_music_video(&song, &data).expect("MV ketemu");
    assert_eq!(picked.title, "Negoro Angin (Official Music Video)");
    assert_eq!(picked.source, Source::YouTube { video_id: "mvExact0001".into() });
    assert_eq!(picked.artist, "Denny Caknan");
    assert_eq!(picked.duration_sec, 250.0);

    // Hanya ATV / tidak ada yang cocok ketat: None jujur.
    let hanya_atv = serde_json::json!({"contents": [
        item("atvExact001", "Negoro Angin", "Denny Caknan • 3:57", "MUSIC_VIDEO_TYPE_ATV")
    ]});
    assert_eq!(oasis::innertube::pick_music_video(&song, &hanya_atv), None);
    assert_eq!(oasis::innertube::pick_music_video(&song, &serde_json::json!({})), None);
}

#[test]
fn builder_query_dan_merge_lewat_api_publik() {
    use oasis::builder::{build_queries, merge, Choices};
    use oasis::model::Source;
    let mut c = Choices::default();
    c.genre = Some(1);
    c.lang = 0;
    assert_eq!(build_queries(&c)[0], "lagu santai indie indonesia");
    let t = |id: &str| Track {
        title: id.into(),
        artist: "A".into(),
        album: String::new(),
        duration_sec: 200.0,
        cover_url: None,
        source: Source::YouTube { video_id: id.into() },
    };
    let (out, skipped) = merge(
        vec![vec![t("v1"), t("v2")], vec![t("v1")]],
        10,
        false,
        false,
        &std::collections::HashSet::new(),
        false,
    );
    assert_eq!(out.len(), 2);
    assert_eq!(skipped, 1);
}

#[test]
fn builder_nama_unik_dan_estimasi_total() {
    use oasis::builder::{format_total, unique_name, Choices};
    let mut c = Choices::default();
    assert_eq!(c.default_name(), "Builder — Santai");
    assert_eq!(
        unique_name(&["Builder — Santai".to_string()], "Builder — Santai"),
        "Builder — Santai (2)"
    );
    assert_eq!(format_total(4800.0, 20), "± 1 j 20 mnt");
}

#[test]
fn radio_parse_panel_video_renderer() {
    // Bentuk asli respons /next (probe VM 2026-12-12): antrean
    // radio = playlistPanelVideoRenderer, bukan list item.
    let data = serde_json::json!({"contents": [{"playlistPanelVideoRenderer": {
        "title": {"runs": [{"text": "Monolog"}]},
        "longBylineText": {"runs": [
            {"text": "Pamungkas"}, {"text": " • "},
            {"text": "Walk the Talk"}, {"text": " • "}, {"text": "2018"}]},
        "thumbnail": {"thumbnails": [{"url": "https://x/y=w60-h60-l90-rj"}]},
        "lengthText": {"runs": [{"text": "3:28"}]},
        "navigationEndpoint": {"watchEndpoint": {"videoId": "w_0RyTy-GlA"}}
    }}, {"playlistPanelVideoRenderer": {
        "title": {"runs": [{"text": "Monolog"}]},
        "longBylineText": {"runs": [{"text": "Pamungkas"}]},
        "thumbnail": {"thumbnails": []},
        "lengthText": {"runs": [{"text": "3:28"}]},
        "navigationEndpoint": {"watchEndpoint": {"videoId": "w_0RyTy-GlA"}}
    }}]});
    let tracks = oasis::innertube::parse_radio(&data);
    assert_eq!(tracks.len(), 1, "duplikat videoId sama didedupe");
    assert_eq!(tracks[0].title, "Monolog");
    assert_eq!(tracks[0].artist, "Pamungkas");
    assert_eq!(tracks[0].album, "Walk the Talk");
    assert!((tracks[0].duration_sec - 208.0).abs() < 0.01);
    assert_eq!(tracks[0].source, Source::YouTube { video_id: "w_0RyTy-GlA".into() });
    assert!(oasis::innertube::parse_radio(&serde_json::json!({})).is_empty());
}

fn rich_sections(fixture: &str) -> Vec<oasis::model::HomeSection> {
    let raw = match fixture {
        "home" => include_str!("fixtures/browse_FEmusic_home.json"),
        "explore" => include_str!("fixtures/browse_FEmusic_explore.json"),
        "charts" => include_str!("fixtures/browse_FEmusic_charts.json"),
        _ => unreachable!(),
    };
    let v: serde_json::Value = serde_json::from_str(raw).unwrap();
    oasis::innertube::parse_home(&v)
}

fn rich_titles(sections: &[oasis::model::HomeSection]) -> Vec<&str> {
    sections.iter().map(|s| s.title.as_str()).collect()
}

#[test]
fn batch10_parse_home_fixture_home_tetap_dua_seksi() {
    // Fixture ASLI probe 2026-12-17 (bukan karangan).
    let sections = rich_sections("home");
    assert_eq!(rich_titles(&sections), vec!["Mix lagu", "Throwbacks"]);
    assert_eq!(sections[0].songs.len(), 20);
    assert_eq!(sections[1].playlists.len(), 10);
    assert!(sections[1]
        .playlists
        .iter()
        .all(|c| c.kind == oasis::model::CardKind::Playlist));
    assert_eq!(sections[0].songs[0].title, "Negoro Angin");
}

#[test]
fn batch10_parse_home_fixture_explore() {
    let sections = rich_sections("explore");
    // "Jenis musik & suasana" (39 tombol navigasi) bukan seksi
    // kartu/lagu — tidak muncul di sini.
    assert_eq!(
        rich_titles(&sections),
        vec![
            "Album & single terbaru",
            "Episode populer",
            "Trending",
            "Video musik terbaru"
        ]
    );
    let album = &sections[0];
    assert_eq!(album.playlists.len(), 24);
    assert!(album
        .playlists
        .iter()
        .all(|c| c.kind == oasis::model::CardKind::Album));
    assert_eq!(album.playlists[0].title, "Valhalla Reckoning");
    assert_eq!(album.playlists[0].browse_id, "MPREb_KYyoq6qEQvd");
    assert_eq!(album.playlists[0].key(), "pl:MPREb_KYyoq6qEQvd");
    assert_eq!(album.playlists[0].subtitle, "Album • RAVNLORE");
    let ep = &sections[1];
    assert_eq!(ep.songs.len(), 24, "episode masuk songs sebagai Track");
    let t0 = &ep.songs[0];
    assert_eq!(t0.title, "The Catch Up Club Eps. 47 - Brangkuttt");
    assert_eq!(t0.artist, "The Catch Up Club [Season 1]");
    assert_eq!(t0.duration_sec, 3720.0, "durasi '1 j, 2 mnt'");
    assert_eq!(t0.key(), "yt:95CNI0xIlGg");
    assert_eq!(
        t0.source,
        Source::YouTube {
            video_id: "95CNI0xIlGg".into()
        }
    );
    assert!(t0.cover_url.as_deref().unwrap_or("").contains("95CNI0xIlGg"));
    let tr = &sections[2];
    assert_eq!(tr.songs.len(), 20, "Trending langsung masuk");
    assert_eq!(tr.songs[0].title, "Exit");
    let vid = &sections[3];
    assert_eq!(vid.playlists.len(), 24);
    assert!(vid
        .playlists
        .iter()
        .all(|c| c.kind == oasis::model::CardKind::Video));
    assert_eq!(vid.playlists[0].title, "ZYARA – Love Me One More Time");
    assert_eq!(vid.playlists[0].video_id.as_deref(), Some("UzxG3z4Iefg"));
    assert_eq!(vid.playlists[0].browse_id, "");
    assert_eq!(vid.playlists[0].key(), "vid:UzxG3z4Iefg");
}

#[test]
fn batch10_parse_home_fixture_charts() {
    let sections = rich_sections("charts");
    // "Acara podcast teratas mingguan" (MPSP) dilewati jujur —
    // belum ada halaman detail podcast; Top Songs tidak ada di
    // respons tamu, jadi tidak ada seksi lagu tangga lagu.
    assert_eq!(
        rich_titles(&sections),
        vec!["Tangga lagu video", "Genre", "Album teratas", "Artis teratas"]
    );
    assert_eq!(sections[0].playlists.len(), 4);
    assert_eq!(sections[1].playlists.len(), 8);
    assert!(sections[0]
        .playlists
        .iter()
        .all(|c| c.kind == oasis::model::CardKind::Playlist));
    let al = &sections[2];
    assert_eq!(al.playlists.len(), 50);
    assert!(al
        .playlists
        .iter()
        .all(|c| c.kind == oasis::model::CardKind::Album));
    assert_eq!(al.playlists[0].title, "NITROUS");
    assert_eq!(al.playlists[0].browse_id, "MPREb_guBwKxyD5gR");
    let ar = &sections[3];
    assert_eq!(ar.artists.len(), 40, "artis masuk section.artists");
    assert!(ar.playlists.is_empty(), "artis tidak kecampur playlist");
    assert!(ar.songs.is_empty());
    assert!(ar
        .artists
        .iter()
        .all(|c| c.kind == oasis::model::CardKind::Artist));
    assert_eq!(ar.artists[0].title, "Fuerza Regida");
    assert_eq!(ar.artists[0].browse_id, "UC0kxNxFQCK6d2spPz5Sme7Q");
    assert_eq!(ar.artists[0].subtitle, "7,39\u{a0}jt subscriber");
}

#[test]
fn batch10_order_rich_sections_urutan_kontrak() {
    let home = rich_sections("home");
    let mut extra = rich_sections("explore");
    extra.extend(rich_sections("charts"));
    let out = oasis::innertube::order_rich_sections(home, extra);
    assert_eq!(
        rich_titles(&out),
        vec![
            "Mix lagu",
            "Throwbacks",
            "Trending",
            "Album & single terbaru",
            "Artis teratas",
            "Album teratas",
            "Episode populer",
            "Tangga lagu video",
            "Genre",
            "Video musik terbaru",
        ]
    );
    // Hitungan isi tetap: 20 + 10 + 20 lagu Trending + 24 episode
    // + 24 album + 40 artis + 50 album + 4 + 8 playlist + 24 video.
    assert_eq!(out[0].songs.len(), 20);
    assert_eq!(out[2].songs.len(), 20);
    assert_eq!(out[6].songs.len(), 24);
    assert_eq!(out[4].artists.len(), 40);
    assert_eq!(out[5].playlists.len(), 50);
}

#[test]
fn batch10_order_rich_sections_dedup_dan_judul_tak_dikenal() {
    fn sec(title: &str) -> oasis::model::HomeSection {
        oasis::model::HomeSection {
            title: title.into(),
            ..Default::default()
        }
    }
    // Duplikat judul di extra dibuang (dasar menang).
    let out = oasis::innertube::order_rich_sections(
        vec![sec("Trending")],
        vec![sec("Trending"), sec("Genre")],
    );
    assert_eq!(rich_titles(&out), vec!["Trending", "Genre"]);
    // Judul tak dikenal tetap tampil di belakang, urutan server.
    let out = oasis::innertube::order_rich_sections(
        vec![],
        vec![sec("Seksi Baru"), sec("Trending")],
    );
    assert_eq!(rich_titles(&out), vec!["Trending", "Seksi Baru"]);
}

#[test]
fn batch10_playlist_card_key_pl_dan_vid() {
    let pl = oasis::model::PlaylistCard {
        title: "X".into(),
        subtitle: String::new(),
        browse_id: "VLabc".into(),
        cover_url: None,
        kind: oasis::model::CardKind::Playlist,
        video_id: None,
    };
    assert_eq!(pl.key(), "pl:VLabc");
    let vid = oasis::model::PlaylistCard {
        title: "Y".into(),
        subtitle: String::new(),
        browse_id: String::new(),
        cover_url: None,
        kind: oasis::model::CardKind::Video,
        video_id: Some("UzxG3z4Iefg".into()),
    };
    assert_eq!(vid.key(), "vid:UzxG3z4Iefg");
}

/// Drag-reorder feel (fix11 W1): geometri murni di lib.rs.
/// Angka patokan dari video Nomad: list_top 100, pitch 60,
/// 12 baris — baris Dashboard (from=1) di-drag.
#[test]
fn drag_target_diam_tetap_dan_pindah_pas_lewat_batas() {
    // Diam: tengah slot sendiri (100 + 1.5*60 = 190) -> tetap 1.
    assert_eq!(oasis::drag_target(190.0, 100.0, 60.0, 0, 12), 1);
    // Tengah baru melewati batas slot 1|2 (220) -> 2.
    assert_eq!(oasis::drag_target(221.0, 100.0, 60.0, 0, 12), 2);
    // Tengah masih di slot 1 (219) -> tetap 1.
    assert_eq!(oasis::drag_target(219.0, 100.0, 60.0, 0, 12), 1);
    // Di ujung atas/bawah dijepit, tidak kabur.
    assert_eq!(oasis::drag_target(-500.0, 100.0, 60.0, 0, 12), 0);
    assert_eq!(oasis::drag_target(9999.0, 100.0, 60.0, 0, 12), 11);
    // first != 0 (antrean: baris pertama tampil indeks 3).
    assert_eq!(oasis::drag_target(190.0, 100.0, 60.0, 3, 12), 4);
    assert_eq!(oasis::drag_target(100.0, 100.0, 60.0, 3, 12), 3);
}

#[test]
fn drag_row_shift_buka_celah_satu_pitch() {
    let p = 60.0;
    // from=1 -> target=4: baris 2,3,4 naik satu pitch.
    assert_eq!(oasis::drag_row_shift(0, 1, 4, p), 0.0);
    assert_eq!(oasis::drag_row_shift(2, 1, 4, p), -60.0);
    assert_eq!(oasis::drag_row_shift(3, 1, 4, p), -60.0);
    assert_eq!(oasis::drag_row_shift(4, 1, 4, p), -60.0);
    assert_eq!(oasis::drag_row_shift(5, 1, 4, p), 0.0);
    // from=4 -> target=1: baris 1,2,3 turun satu pitch.
    assert_eq!(oasis::drag_row_shift(0, 4, 1, p), 0.0);
    assert_eq!(oasis::drag_row_shift(1, 4, 1, p), 60.0);
    assert_eq!(oasis::drag_row_shift(2, 4, 1, p), 60.0);
    assert_eq!(oasis::drag_row_shift(3, 4, 1, p), 60.0);
    assert_eq!(oasis::drag_row_shift(5, 4, 1, p), 0.0);
    // Baris yang di-drag + target == from: tidak geser.
    assert_eq!(oasis::drag_row_shift(1, 1, 4, p), 0.0);
    assert_eq!(oasis::drag_row_shift(2, 1, 1, p), 0.0);
    // Ujung: dari 0 ke akhir (11) — semua di antaranya naik.
    assert_eq!(oasis::drag_row_shift(5, 0, 11, p), -60.0);
    assert_eq!(oasis::drag_row_shift(11, 0, 11, p), -60.0);
}

#[test]
fn drag_drop_line_y_tepi_atas_slot_tujuan() {
    assert_eq!(oasis::drag_drop_line_y(100.0, 60.0, 0), 100.0);
    assert_eq!(oasis::drag_drop_line_y(100.0, 60.0, 4), 340.0);
    // Ujung akhir: di bawah baris terakhir (100 + 11*60).
    assert_eq!(oasis::drag_drop_line_y(100.0, 60.0, 11), 760.0);
}

#[test]
fn drag_lift_top_ikut_kursor_dan_dijepit() {
    // Kursor 300, pegang 20px dari tepi atas baris -> 280.
    assert_eq!(oasis::drag_lift_top(300.0, 20.0, 100.0, 820.0, 56.0), 280.0);
    // Kelewat atas: dijepit di list_top - setengah baris.
    assert_eq!(oasis::drag_lift_top(0.0, 20.0, 100.0, 820.0, 56.0), 72.0);
    // Kelewat bawah: dijepit di list_bottom - setengah baris.
    assert_eq!(
        oasis::drag_lift_top(9999.0, 20.0, 100.0, 820.0, 56.0),
        792.0
    );
}

#[test]
fn drag_anim_step_mendekat_dan_jepret() {
    // Dari 0 ke -60: satu langkah 16ms bergerak sebagian,
    // tidak langsung sampai (halus, bukan lompat).
    let s1 = oasis::drag_anim_step(0.0, -60.0, 16.0);
    assert!(s1 < 0.0 && s1 > -60.0);
    // Makin dekat makin kecil langkahnya (eksponensial).
    let s2 = oasis::drag_anim_step(s1, -60.0, 16.0);
    assert!((s2 - s1).abs() < (s1 - 0.0).abs());
    // Sudah < 0,5px dari target = jepret pas, berhenti.
    assert_eq!(oasis::drag_anim_step(-59.8, -60.0, 16.0), -60.0);
    assert_eq!(oasis::drag_anim_step(10.0, 10.0, 16.0), 10.0);
}

#[test]
fn lyrics_pick_best_sinkron_menang_atas_polos() {
    use oasis::lrc::LyricLine;
    use oasis::lrclib::Lyrics;
    use oasis::lyrics::pick_best;
    let polos = Lyrics {
        lines: vec![LyricLine {
            at: 0.0,
            text: "polos".into(),
        }],
        synced: false,
        provider: "LRCLIB",
    };
    let sinkron = Lyrics {
        lines: vec![LyricLine {
            at: 1.0,
            text: "sinkron".into(),
        }],
        synced: true,
        provider: "LRCLIB",
    };
    assert_eq!(
        pick_best(vec![Some(polos), Some(sinkron.clone())]),
        Some(sinkron)
    );
    assert!(pick_best(vec![None, None]).is_none());
}

#[test]
fn lyrics_kugou_krc_fixture_jadi_sinkron() {
    use oasis::lyrics::kugou_krc_to_lyrics;
    let krc = "[ti:晴天]\n[ar:周杰伦]\n[00:02.25]词：周杰伦\n[00:29.26]故事的小黄花\n";
    let got = kugou_krc_to_lyrics(krc, 269.0).expect("krc terparse");
    assert!(got.synced);
    assert_eq!(got.lines.len(), 2);
    assert_eq!(got.lines[1].text, "故事的小黄花");
}

#[test]
fn lyrics_sidecar_lrc_dipakai_untuk_file_lokal() {
    use oasis::lyrics::local_lyrics;
    let dir = std::env::temp_dir().join("oasis-lyrics-test-core");
    let _ = std::fs::create_dir_all(&dir);
    let song = dir.join("tes.mp3");
    std::fs::write(dir.join("tes.lrc"), "[00:01.00]satu\n[00:02.00]dua\n").unwrap();
    let got = local_lyrics(&song, 100.0).expect("sidecar ketemu");
    assert!(got.synced);
    assert_eq!(got.lines.len(), 2);
    let _ = std::fs::remove_dir_all(&dir);
}
