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
        source: Source::Local {
            path: format!("/{n}.mp3"),
        },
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
    let lines =
        parse_lrc("[00:01.00]Kulepas semua\n[00:03.00]tak akan kuulangi\n[00:05.00]KULEPAS lagi\n");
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
    assert!(
        q.advance(true).is_none(),
        "auto di ujung repeat off harus berhenti"
    );
    assert_eq!(q.back().unwrap().title, "a");
}

#[test]
fn queue_repeat_one_dan_all() {
    let mut q = Queue::new();
    q.set(vec![track("a"), track("b")], 1);
    q.repeat = Repeat::One;
    assert_eq!(
        q.advance(true).unwrap().title,
        "b",
        "auto repeat one menahan lagu"
    );
    assert_eq!(
        q.advance(false).unwrap().title,
        "a",
        "manual next tetap maju"
    );
    q.repeat = Repeat::All;
    q.jump_to(1);
    assert_eq!(q.advance(true).unwrap().title, "a");
}

#[test]
fn repeat_one_ikon_sendiri_tanpa_lingkaran() {
    // v0.1.42: One = ikon repeat-1 Lucide (panah + "1"
    // polos di tengah, tanpa lingkaran); Off/All tetap repeat.
    // Mask-nya diverifikasi di scripts/make-lucide-view-icons.py
    // --check (bbox = repeat, "1" di tengah).
    assert_eq!(Repeat::One.icon(), "repeat-1");
    assert_eq!(Repeat::All.icon(), "repeat");
    assert_eq!(Repeat::Off.icon(), "repeat");
    assert_ne!(Repeat::One.icon(), Repeat::All.icon());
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
    assert_eq!(
        oasis::playback::PlaybackState::from_engine(false, false, false, false),
        Stopped
    );
    // Stream masih diambil sesudah tekan play: Playing.
    assert_eq!(
        oasis::playback::PlaybackState::from_engine(true, false, false, false),
        Playing
    );
    assert_eq!(
        oasis::playback::PlaybackState::from_engine(true, true, true, false),
        Playing
    );
    // Inti bug 2026-12-10: pause harus Paused, rate 0.
    let paused = oasis::playback::PlaybackState::from_engine(true, true, false, false);
    assert_eq!(paused, Paused);
    assert_eq!(paused.rate(), 0.0);
    assert_eq!(Playing.rate(), 1.0);
    // Error decoder/stream: Stopped.
    assert_eq!(
        oasis::playback::PlaybackState::from_engine(true, false, false, true),
        Stopped
    );
}

#[test]
fn empty_state_center_matematis_semua_ukuran() {
    // (area kiri, atas, kanan, bawah) beberapa ukuran jendela/panel.
    for (l, t, r, b) in [
        (208.0, 72.0, 1180.0, 656.0),
        (208.0, 72.0, 840.0, 656.0), // panel lirik terbuka
        (208.0, 72.0, 848.0, 324.0), // jendela kecil 640x420
        (0.0, 0.0, 500.0, 300.0),
    ] {
        let (cx, icon_cy, tr) = oasis::playback::empty_state_layout(l, t, r, b);
        let area_cx = (l + r) / 2.0;
        let area_cy = (t + b) / 2.0;
        assert!((cx - area_cx).abs() < 0.01, "ikon tidak center horizontal");
        // Rect teks simetris terhadap pusat area.
        assert!(
            ((tr.0 + tr.2) / 2.0 - area_cx).abs() < 0.01,
            "teks tidak center horizontal"
        );
        // Grup ikon(44)+gap(12)+teks(20)=76, pusat grup = pusat area.
        let group_top = icon_cy - 22.0;
        let group_bottom = tr.3;
        assert!((group_bottom - group_top - 76.0).abs() < 0.01);
        assert!(
            ((group_top + group_bottom) / 2.0 - area_cy).abs() < 0.01,
            "grup tidak center vertikal"
        );
        // Gap ikon->teks tepat 12.
        assert!((tr.1 - (icon_cy + 22.0) - 12.0).abs() < 0.01);
    }
}

#[test]
fn cover_url_dikecilkan_ke_ukuran_tampil() {
    assert_eq!(
        oasis::cover_url_sized(
            "https://yt3.googleusercontent.com/abc=w544-h544-l90-rj",
            120
        ),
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
    match track_end(
        65.0,
        237.0,
        false,
        Some("stream putus di tengah lagu: http status: 403"),
    ) {
        TrackEnd::Failed(e) => assert!(e.contains("403")),
        TrackEnd::Ended => panic!("putus di tengah tidak boleh dianggap habis"),
    }
    // EOF beneran = habis, walau posisi metadata meleset.
    assert_eq!(track_end(235.0, 237.0, true, None), TrackEnd::Ended);
    // File lokal selesai di ujung durasi.
    assert_eq!(track_end(236.5, 237.0, false, None), TrackEnd::Ended);
    // Berhenti jauh sebelum ujung tanpa error reader = gagal jujur.
    assert!(matches!(
        track_end(40.0, 237.0, false, None),
        TrackEnd::Failed(_)
    ));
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
    assert_eq!(
        sections[0].songs[0].duration_sec, 251.0,
        "durasi fixed 4.11 = 4:11"
    );
    assert_eq!(sections[1].playlists.len(), 1, "album MPREb dilewati");
    assert_eq!(sections[1].playlists[0].title, "Rock 80an");
    assert_eq!(sections[1].playlists[0].browse_id, "VLRDCLAK5uy_x");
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
    assert!(
        oasis::settings::migrate_settings(&new, &legacy),
        "migrasi pertama jalan"
    );
    assert_eq!(
        std::fs::read_to_string(&new).unwrap(),
        isi,
        "isi utuh pindah"
    );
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
    assert_eq!(
        t.duration_sec, 0.0,
        "durasi Home memang tidak dikirim server"
    );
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
    assert_eq!(cards.len(), 2);
    assert_eq!(cards[0].title, "Playlist Saya");
    assert_eq!(cards[1].browse_id, "VLPLdef");

    let menu = serde_json::json!({"actions": [{"openPopupAction": {"popup": {
        "multiPageMenuRenderer": {"header": {"activeAccountHeaderRenderer": {
            "accountName": {"runs": [{"text": "Mr Wan"}]},
            "channelHandle": {"runs": [{"text": "@mrwan"}]}
        }}}
    }}}]});
    assert_eq!(
        oasis::innertube::parse_account_name(&menu).as_deref(),
        Some("Mr Wan")
    );
    assert_eq!(
        oasis::innertube::parse_account_name(&serde_json::json!({})),
        None
    );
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
        source: Source::YouTube {
            video_id: id.into(),
        },
    }
}

#[test]
fn music_video_score_ketat_judul_artis_durasi() {
    use oasis::innertube::music_video_score;
    let song = yt_track("songid00001", "Negoro Angin", "Denny Caknan", 237.0);

    // MV resmi: embel-embel dibuang, judul inti persis, selisih 13 dtk.
    let mv = yt_track(
        "mvExact0001",
        "Negoro Angin (Official Music Video)",
        "Denny Caknan",
        250.0,
    );
    assert_eq!(music_video_score(&song, &mv), Some(13.0));
    // Judul lagu terkandung di judul MV: boleh, kena penalti 20.
    let mv2 = yt_track(
        "mvContain01",
        "Denny Caknan - Negoro Angin Official MV",
        "Denny Caknan",
        237.0,
    );
    assert_eq!(music_video_score(&song, &mv2), Some(20.0));
    // Artis feat di lagu, kandidat artis utama saja: cocok.
    let song_feat = yt_track(
        "songid00002",
        "Negoro Angin",
        "Denny Caknan feat. Someone",
        237.0,
    );
    assert!(music_video_score(&song_feat, &mv).is_some());

    // Tolak: videoId sama (itu lagu audionya sendiri).
    let sama = yt_track(
        "songid00001",
        "Negoro Angin (Official Music Video)",
        "Denny Caknan",
        237.0,
    );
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
        assert_eq!(
            music_video_score(&song, &cand),
            None,
            "harus ditolak: {judul}"
        );
    }
    // Kata terlarang yang memang bagian judul lagu tidak menolak.
    let song_live = yt_track("songid00003", "Live Forever", "Denny Caknan", 237.0);
    let mv_live = yt_track(
        "mvLive00001",
        "Live Forever (Official Music Video)",
        "Denny Caknan",
        240.0,
    );
    assert!(music_video_score(&song_live, &mv_live).is_some());

    // Tolak: judul inti beda / artis beda / artis kosong.
    let beda_judul = yt_track(
        "mvDiff00001",
        "Lagu Lain (Official Music Video)",
        "Denny Caknan",
        237.0,
    );
    assert_eq!(music_video_score(&song, &beda_judul), None);
    let beda_artis = yt_track(
        "mvDiff00002",
        "Negoro Angin (Official Music Video)",
        "Artis Lain",
        237.0,
    );
    assert_eq!(music_video_score(&song, &beda_artis), None);
    let artis_kosong = yt_track(
        "mvDiff00003",
        "Negoro Angin (Official Music Video)",
        "",
        237.0,
    );
    assert_eq!(music_video_score(&song, &artis_kosong), None);

    // Durasi: selisih tepat 45 dtk lolos, 46 ditolak.
    let pas45 = yt_track(
        "mvDur000001",
        "Negoro Angin (Official Music Video)",
        "Denny Caknan",
        282.0,
    );
    assert_eq!(music_video_score(&song, &pas45), Some(45.0));
    let lewat45 = yt_track(
        "mvDur000002",
        "Negoro Angin (Official Music Video)",
        "Denny Caknan",
        283.0,
    );
    assert_eq!(music_video_score(&song, &lewat45), None);
    // Durasi kandidat tidak diketahui: tidak menolak (paritas APK),
    // tapi penalti 999 bikin dia kalah dari kandidat berdurasi jelas.
    let tak_tahu = yt_track(
        "mvDur000003",
        "Negoro Angin (Official Music Video)",
        "Denny Caknan",
        0.0,
    );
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
    assert_eq!(
        picked.source,
        Source::YouTube {
            video_id: "mvExact0001".into()
        }
    );
    assert_eq!(picked.artist, "Denny Caknan");
    assert_eq!(picked.duration_sec, 250.0);

    // Hanya ATV / tidak ada yang cocok ketat: None jujur.
    let hanya_atv = serde_json::json!({"contents": [
        item("atvExact001", "Negoro Angin", "Denny Caknan • 3:57", "MUSIC_VIDEO_TYPE_ATV")
    ]});
    assert_eq!(oasis::innertube::pick_music_video(&song, &hanya_atv), None);
    assert_eq!(
        oasis::innertube::pick_music_video(&song, &serde_json::json!({})),
        None
    );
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
        source: Source::YouTube {
            video_id: id.into(),
        },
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
    assert_eq!(
        tracks[0].source,
        Source::YouTube {
            video_id: "w_0RyTy-GlA".into()
        }
    );
    assert!(oasis::innertube::parse_radio(&serde_json::json!({})).is_empty());
}

#[test]
fn divider_klik_toggle_pas_sidebar_sembunyi_dan_ciut() {
    // v0.1.40 + 0.1.56 fix batch: klik pembatas rail = toggle
    // pas sidebar sembunyi total (strip tepi kiri, satu-satunya
    // cara buka) DAN pas ciut (strip setinggi penuh di tepi
    // rail = tombol showing). Pas sidebar LEBAR, toggle cuma
    // satu di atas (pojok rail); klik pembatas bukan toggle
    // lagi, cuma drag resize / klik dua kali reset. Garis
    // divider rail juga dibuang total — resize lewat area tepi
    // tak terlihat.
    assert!(oasis::divider_click_toggles(true, false));
    assert!(oasis::divider_click_toggles(false, true));
    assert!(!oasis::divider_click_toggles(false, false));
}

#[test]
fn sidebar_home_rapat_atas_lebar_dan_ciut_sama_16() {
    // v0.1.43: lebar DAN ciut Home mulai y=16 (pad 8 di dalam
    // panel, sama kayak inset horizontal; dulu ciut 48 karena
    // toggle butuh baris sendiri di atas — toggle sekarang di
    // baris titlebar sebaris logo, baris itu tidak ada lagi).
    assert_eq!(oasis::sidebar_nav_top(false), 16.0);
    assert_eq!(oasis::sidebar_nav_top(true), 16.0);
}

#[test]
fn sidebar_toggle_sebaris_logo_bukan_baris_sendiri() {
    // v0.1.43: toggle di baris titlebar (cy 20), logo kiri,
    // toggle kanan menempel tepi kanan rail; sembunyi = None;
    // window sempit dijepit ke kiri search pill.
    assert_eq!(
        oasis::sidebar_toggle_rect(176.0, 1280.0),
        Some((150.0, 6.0, 178.0, 34.0))
    );
    assert_eq!(
        oasis::sidebar_toggle_rect(64.0, 1280.0),
        Some((38.0, 6.0, 66.0, 34.0))
    );
    assert_eq!(oasis::sidebar_toggle_rect(0.0, 1280.0), None);
    assert_eq!(
        oasis::sidebar_toggle_rect(280.0, 640.0),
        Some((150.0, 6.0, 178.0, 34.0))
    );
}

#[test]
fn ikon_auth_pintu_panah_bukan_headset() {
    // v0.1.41: logout = log-out (pintu kiri + panah keluar),
    // login = log-in (panah masuk + pintu kanan); headset
    // hanya buat audio/musik, tidak pernah buat auth.
    assert_eq!(oasis::auth_icon(true), "log-out");
    assert_eq!(oasis::auth_icon(false), "log-in");
    assert_ne!(oasis::auth_icon(true), "headphones");
    assert_ne!(oasis::auth_icon(false), "headphones");
}

#[test]
fn sidebar_drag_pembatas_sembunyi_ciut_lebar() {
    // Ambang drag pembatas rail: <44 sembunyi (keadaan ciut
    // dipertahankan), 44..<100 ciut, >=100 lebar.
    assert_eq!(oasis::rail_drag_state(10.0, false), (true, false));
    assert_eq!(oasis::rail_drag_state(10.0, true), (true, true));
    assert_eq!(oasis::rail_drag_state(44.0, false), (false, true));
    assert_eq!(oasis::rail_drag_state(99.0, false), (false, true));
    assert_eq!(oasis::rail_drag_state(144.0, true), (false, false));
}

#[test]
fn sidebar_settings_lama_tanpa_hidden_tetap_kebaca() {
    let lama = r#"{"volume":0.5,"last_folder":null,"shuffle":false,"repeat":"Off","queue":[],"queue_index":0}"#;
    let s: oasis::settings::Settings = serde_json::from_str(lama).unwrap();
    assert!(!s.layout_hidden, "settings lama = sidebar tidak sembunyi");
    assert!(!s.layout_collapsed);
    let baru = r#"{"volume":0.5,"last_folder":null,"shuffle":false,"repeat":"Off","queue":[],"queue_index":0,"layout_hidden":true}"#;
    let s: oasis::settings::Settings = serde_json::from_str(baru).unwrap();
    assert!(s.layout_hidden);
}

#[test]
fn updater_manifest_format_android_dan_banding_integer() {
    // v0.1.45: manifest desktop format SAMA kayak
    // android/dist/update.json (versionCode integer, exeUrl
    // ganti apkUrl). Banding WAJIB integer, bukan string.
    let text = r#"{"versionCode":45,"versionName":"0.1.45","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","size":3988480,"exeUrl":"https://bywan.my.id/oasis/Oasis.exe","notes":"Oasis 0.1.45: in-app update desktop."}"#;
    let m = oasis::updater::parse_manifest(text).unwrap();
    assert_eq!(m.version_code, 45);
    assert_eq!(m.version_name, "0.1.45");
    assert!(oasis::updater::is_newer(44, &m));
    assert!(!oasis::updater::is_newer(45, &m));
    assert!(!oasis::updater::is_newer(46, &m));
    // Field hilang / JSON rusak / sha pendek = Err.
    assert!(oasis::updater::parse_manifest(
        r#"{"versionName":"0.1.45","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","size":1,"exeUrl":"https://x/Oasis.exe"}"#
    )
    .is_err());
    assert!(oasis::updater::parse_manifest("{rusak").is_err());
    assert!(oasis::updater::parse_manifest(
        r#"{"versionCode":45,"versionName":"0.1.45","sha256":"abc","size":1,"exeUrl":"https://x/Oasis.exe"}"#
    )
    .is_err());
    // Jebakan string: "0.1.9" > "0.1.10" sebagai string,
    // padahal 0.1.10 lebih baru (9 < 10 per segmen angka).
    assert!("0.1.9" > "0.1.10");
    assert!(oasis::updater::is_version_name_newer("0.1.9", "0.1.10"));
    assert!(!oasis::updater::is_version_name_newer("0.1.10", "0.1.9"));
}

#[test]
fn updater_sha256_vektor_dikenal_dan_pending_round_trip() {
    // Vektor NIST yang sama dipakai lib + helper (helper
    // implementasi tangan, lib pakai crate sha2 — keduanya
    // harus sepakat, kalau tidak update gagal verifikasi).
    assert_eq!(
        oasis::updater::sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert!(oasis::updater::verify_sha256(
        b"abc",
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    ));
    assert!(!oasis::updater::verify_sha256(b"abc", &"00".repeat(32)));
    // Round-trip pending.json lewat file temp (bukan path
    // %APPDATA% asli — tes tidak menyentuh data user).
    let dir = std::env::temp_dir().join(format!("oasis-pending-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("pending.json");
    let p = oasis::updater::PendingUpdate {
        pid: 4242,
        exe_path: "C:\\Oasis\\Oasis.exe".into(),
        new_exe: dir.join("Oasis.exe").to_string_lossy().into_owned(),
        sha256: "b".repeat(64),
        version_name: "0.1.45".into(),
        loader_new: None,
        loader_target: None,
    };
    oasis::updater::write_pending_to(&path, &p).unwrap();
    assert_eq!(oasis::updater::read_pending_from(&path).unwrap(), p);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn tray_flyout_rect_atas_tray_atau_kanan_bawah() {
    // v0.1.44 (gabung 0.1.43 divider + nav): posisi flyout
    // dari rect ikon tray, fallback kanan-bawah work area.
    assert_eq!(
        oasis::tray_flyout_rect(Some((1850, 1008, 1880, 1040)), (0, 0, 1920, 1040), 1.0),
        (1480, 768, 400, 232)
    );
    assert_eq!(
        oasis::tray_flyout_rect(None, (0, 0, 1920, 1040), 1.0),
        (1512, 800, 400, 232)
    );
    // Taskbar atas: tidak muat di atas ikon -> ke bawah ikon.
    assert_eq!(
        oasis::tray_flyout_rect(Some((1850, 0, 1880, 40)), (0, 40, 1920, 1080), 1.0),
        (1480, 48, 400, 232)
    );
}

#[test]
fn tray_flyout_layout_ukuran_dan_urutan_kontrol() {
    // v0.1.44: ukuran flyout 400x232; cover persegi 112;
    // play di tengah; urutan repeat/prev/play/next/heart.
    assert_eq!((oasis::TRAY_FLYOUT_W, oasis::TRAY_FLYOUT_H), (400.0, 232.0));
    let l = oasis::tray_flyout_layout();
    assert_eq!(l.cover, (16.0, 16.0, 128.0, 128.0));
    assert_eq!((l.play.0 + l.play.2) / 2.0, 200.0);
    assert!(l.repeat.2 < l.prev.0 && l.prev.2 < l.play.0);
    assert!(l.play.2 < l.next.0 && l.next.2 < l.heart.0);
    assert_eq!(l.seek, (16.0, 142.0, 384.0, 158.0));
}

#[test]
fn grid_kartu_home_card_kolom_lebar_dan_tinggi_1_1() {
    // v0.1.46: Home Card + detail Card, satu rumus lib.
    // Panel konten lebar (list_w ~800, mis. window 1180 -
    // rail 176 - Now Playing 272): isi 768 -> 4 kolom kartu
    // 183 (min 180, gap 12); 10 lagu = 3 baris x (183+12).
    assert_eq!(oasis::card_cols(800.0, 180.0, 5), 4);
    assert_eq!(oasis::card_w(800.0, 4), 183.0);
    assert_eq!(oasis::card_grid_h(10, 4, 183.0), 585.0);
    // Sempit: min 2 kolom dijaga walau cuma muat 1 kartu min.
    assert_eq!(oasis::card_cols(400.0, 180.0, 5), 2);
    assert_eq!(oasis::card_w(400.0, 2), 178.0);
    // Kartu SELALU 1:1: tinggi grid = lebar kartu per baris,
    // 0 lagu = 0, 1 lagu = satu baris penuh.
    assert_eq!(oasis::card_grid_h(0, 4, 183.0), 0.0);
    assert_eq!(oasis::card_grid_h(1, 4, 183.0), 195.0);
    assert_eq!(oasis::card_grid_h(8, 4, 183.0), 390.0);
    // Lebar: 5 kolom cuma kalau panel cukup (maks 5).
    assert_eq!(oasis::card_cols(1100.0, 180.0, 5), 5);
    assert_eq!(oasis::card_cols(1100.0, 180.0, 4), 4);
}

#[test]
fn antrean_drag_pindah_lagu_sedang_putar_tetap() {
    // v0.1.46 gap 7 (APK v27): drag 6-titik antrean.
    let mut q = Queue::new();
    q.set(vec![track("a"), track("b"), track("c"), track("d")], 1);
    assert_eq!(q.current().unwrap().title, "b");
    assert!(q.move_to(1, 3), "b digeser ke ujung");
    assert_eq!(
        q.tracks
            .iter()
            .map(|t| t.title.as_str())
            .collect::<Vec<_>>(),
        vec!["a", "c", "d", "b"]
    );
    assert_eq!(
        q.current().unwrap().title,
        "b",
        "lagu yang diputar tidak ganti"
    );
    assert_eq!(q.current_index(), Some(3));
    assert!(q.move_to(0, 0) == false, "pindah ke tempat sama = no-op");
    assert!(q.move_to(0, 9) == false, "di luar jangkauan = no-op");
    // Geser lagu sebelum yang diputar: posisi ikut bergeser.
    assert!(q.move_to(0, 2));
    assert_eq!(q.current().unwrap().title, "b");
    assert_eq!(q.current_index(), Some(3));
}

#[test]
fn antrean_drag_shuffle_posisi_tetap_benar() {
    let mut q = Queue::new();
    q.set(vec![track("a"), track("b"), track("c")], 0);
    q.set_shuffle(true);
    let cur = q.current().unwrap().title.clone();
    let from = q.current_index().unwrap();
    let to = if from == 0 { 2 } else { 0 };
    assert!(q.move_to(from, to));
    assert_eq!(q.current().unwrap().title, cur, "shuffle: lagu putar tetap");
}

#[test]
fn playlist_lokal_drag_pindah_urutan_persisten() {
    use oasis::model::Playlist;
    let mut p = Playlist::new("P".into());
    p.add(track("a"));
    p.add(track("b"));
    p.add(track("c"));
    assert!(p.move_track(0, 2));
    assert_eq!(
        p.tracks
            .iter()
            .map(|t| t.title.as_str())
            .collect::<Vec<_>>(),
        vec!["b", "c", "a"]
    );
    assert!(!p.move_track(5, 0));
    assert!(!p.move_track(1, 1));
}

#[test]
fn nav_history_baru_potong_forward_maks_60() {
    use oasis::nav::{NavHistory, Route};
    let mut h = NavHistory::new();
    h.push(Route::Explore);
    h.push(Route::Search {
        query: "tulus".into(),
    });
    h.back();
    h.push(Route::Library);
    assert!(!h.can_forward());
    assert_eq!(h.current(), &Route::Library);
    assert_eq!(h.back(), Some(&Route::Explore));
    assert_eq!(h.forward(), Some(&Route::Library));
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
    };
    let sinkron = Lyrics {
        lines: vec![LyricLine {
            at: 1.0,
            text: "sinkron".into(),
        }],
        synced: true,
    };
    assert_eq!(pick_best(vec![Some(polos), Some(sinkron.clone())]), Some(sinkron));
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
