pub mod artist_thumbs;
pub mod auth;
pub mod builder;
pub mod cache;
pub mod downloads;
pub mod hidden;
pub mod innertube;
pub mod local;
pub mod locale;
pub mod lrc;
pub mod lrclib;
pub mod lyrics;
pub mod model;
pub mod nav;
pub mod peaks;
pub mod playback;
pub mod queue;
pub mod range_reader;
pub mod romanize;
pub mod settings;
#[cfg(test)]
pub mod test_http;
pub mod translate;
pub mod updater;

pub fn http_agent() -> ureq::Agent {
    // Satu agent bersama (clone murah, pool koneksi + sesi TLS dipakai
    // ulang). Sebelum ini tiap fetch bikin Agent baru: 24 thumbnail =
    // 24 pool/TLS config, RAM dan handshake boros (audit 2026-12-10).
    // Windows: TLS Schannel bawaan OS + cert store Windows (native-tls),
    // bukan rustls+aws-lc yang ikut baseline heap/kode. RootCerts
    // PlatformVerifier di native-tls = built-in roots OS.
    // Non-Windows (probe VM): rustls + platform verifier.
    static AGENT: std::sync::OnceLock<ureq::Agent> = std::sync::OnceLock::new();
    AGENT
        .get_or_init(|| {
            let mut tls =
                ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier);
            #[cfg(windows)]
            {
                tls = tls.provider(ureq::tls::TlsProvider::NativeTls);
            }
            ureq::Agent::config_builder()
                .timeout_connect(Some(std::time::Duration::from_secs(8)))
                .timeout_per_read(Some(std::time::Duration::from_secs(20)))
                .user_agent("Oasis/0.1")
                // Pool kecil: koneksi idle menahan buffer TLS/socket.
                // 4 total / 2 per host cukup buat search+stream+thumb.
                .max_idle_connections(4)
                .max_idle_connections_per_host(2)
                .max_idle_age(std::time::Duration::from_secs(30))
                .tls_config(tls.build())
                .build()
                .into()
        })
        .clone()
}

/// Kecilkan URL cover googleusercontent ke ukuran tampil.
/// URL thumbnail YTM bentuknya "...=w544-h544-l90-rj" atau "...=s544";
/// Ukuran diminta sesuai permukaan: baris lagu 160, kartu
/// playlist/Featured/Now Playing 544. URL tanpa pola ukuran
/// dikembalikan apa adanya.
pub fn cover_url_sized(url: &str, size: u32) -> String {
    if let Some(eq) = url.rfind('=') {
        let tail = &url[eq + 1..];
        // Pola =w<angka>-h<angka>... atau =s<angka>...
        let sized = (tail.starts_with('w')
            && tail[1..].chars().next().is_some_and(|c| c.is_ascii_digit()))
            || (tail.starts_with('s')
                && tail[1..].chars().next().is_some_and(|c| c.is_ascii_digit()));
        if sized {
            return format!("{}=w{size}-h{size}-l90-rj", &url[..eq]);
        }
    }
    url.to_string()
}

/// URL avatar artis persegi (fix batch 5 item 2): sama
/// kayak `cover_url_sized`, tapi segmen `-p` (photo)
/// WAJIB dipertahankan — tanpa `-p` server mengembalikan
/// 224x126, bukan kotak (terbukti probe 2026-12-16:
/// `=w224-h224-l90-rj` -> 224x126, `=w224-h224-p-l90-rj`
/// -> 224x224). Segmen lain (`-l90-rj`, `-c-k-no`)
/// ikut dipertahankan apa adanya.
pub fn avatar_url_sized(url: &str, size: u32) -> String {
    if let Some(eq) = url.rfind('=') {
        let tail = &url[eq + 1..];
        let parts: Vec<&str> = tail.split('-').collect();
        if !parts.is_empty() {
            let first = parts[0];
            let mut owned: Vec<String> = parts.iter().map(|s| s.to_string()).collect();
            if first.starts_with('w')
                && first[1..].chars().next().is_some_and(|c| c.is_ascii_digit())
            {
                owned[0] = format!("w{size}");
                if parts.len() > 1
                    && parts[1].starts_with('h')
                    && parts[1][1..]
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_ascii_digit())
                {
                    owned[1] = format!("h{size}");
                }
                return format!("{}={}", &url[..eq], owned.join("-"));
            }
            if first.starts_with('s')
                && first[1..].chars().next().is_some_and(|c| c.is_ascii_digit())
            {
                owned[0] = format!("s{size}");
                return format!("{}={}", &url[..eq], owned.join("-"));
            }
        }
    }
    cover_url_sized(url, size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avatar_url_sized_pertahankan_p_dan_segmen_lain() {
        assert_eq!(
            avatar_url_sized(
                "https://yt3.googleusercontent.com/x=w120-h120-p-l90-rj",
                224
            ),
            "https://yt3.googleusercontent.com/x=w224-h224-p-l90-rj"
        );
        assert_eq!(
            avatar_url_sized("https://yt3.googleusercontent.com/x=s176-c-k-no", 160),
            "https://yt3.googleusercontent.com/x=s160-c-k-no"
        );
        // Tanpa pola ukuran = apa adanya (fallback cover).
        assert_eq!(
            avatar_url_sized("https://example.com/a.jpg", 160),
            "https://example.com/a.jpg"
        );
    }

    #[test]
    fn parse_dur_id_text_durasi_episode_indonesia() {
        // Contoh nyata dari fixture Explore "Episode populer".
        assert_eq!(parse_dur_id_text("1 j, 2 mnt"), Some(3720.0));
        assert_eq!(parse_dur_id_text("44 mnt"), Some(2640.0));
        assert_eq!(parse_dur_id_text("12 mnt, 18 dtk"), Some(738.0));
        assert_eq!(parse_dur_id_text("9 mnt, 51 dtk"), Some(591.0));
        assert_eq!(parse_dur_id_text("2 j, 7 mnt"), Some(7620.0));
        // Format titik-dua tetap jalan lewat parse_dur_text.
        assert_eq!(parse_dur_id_text("3:57"), Some(237.0));
        // Bukan durasi = None, bukan karangan.
        assert_eq!(parse_dur_id_text(""), None);
        assert_eq!(parse_dur_id_text("gajelas"), None);
        assert_eq!(parse_dur_id_text("1 x"), None);
    }
}

pub fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn fmt_dur(sec: f64) -> String {
    if !sec.is_finite() || sec < 0.0 {
        return "--:--".into();
    }
    let s = sec.round() as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

pub fn parse_dur_text(t: &str) -> Option<f64> {
    let parts: Vec<&str> = t.trim().split(':').collect();
    if parts.len() < 2 || parts.len() > 3 {
        return None;
    }
    let mut total = 0f64;
    for p in &parts {
        total = total * 60.0 + p.parse::<f64>().ok()?;
    }
    Some(total)
}

/// Durasi teks Indonesia dari server ("1 j, 2 mnt", "44 mnt",
/// "12 mnt, 18 dtk") — dipakai durasi episode podcast
/// (playbackProgress.durationText). Format titik-dua ("3:57")
/// diteruskan ke parse_dur_text. Satuan: j/jam, mnt/menit,
/// dtk/detik. Pure, dites unit.
pub fn parse_dur_id_text(t: &str) -> Option<f64> {
    let t = t.trim().replace('•', " ");
    let t = t.trim();
    if t.is_empty() {
        return None;
    }
    if t.contains(':') {
        return parse_dur_text(t);
    }
    let mut total = 0f64;
    let mut any = false;
    for part in t.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let mut it = part.split_whitespace();
        let num: f64 = it.next()?.parse().ok()?;
        let unit = it.next().unwrap_or("");
        let mult = match unit {
            "j" | "jam" => 3600.0,
            "mnt" | "menit" => 60.0,
            "dtk" | "detik" => 1.0,
            _ => return None,
        };
        total += num * mult;
        any = true;
    }
    if any {
        Some(total)
    } else {
        None
    }
}

/// Luminansi gamma (0..1) buat putusan kontras teks di atas fill
/// (hero ikut cover, pill pasir, chip aktif). Pure, dites unit.
pub fn lum(c: (f32, f32, f32)) -> f32 {
    0.2126 * c.0 + 0.7152 * c.1 + 0.0722 * c.2
}
/// Warna teks/ikon di atas sebuah fill: fill gelap (lum<0.20) =
/// teks terang, fill terang = teks gelap pekat. Satu aturan buat
/// semua permukaan biar kontras terjaga di ketiga theme.
/// Terukur: teks gelap (0.10,0.07,0.02) di pasir terang ~4.7:1,
/// di pasir gelap ~12:1; teks terang di panel gelap >7:1.
pub fn on_fill(fill: (f32, f32, f32)) -> (f32, f32, f32) {
    if lum(fill) < 0.20 {
        (0.96, 0.95, 0.92)
    } else {
        (0.10, 0.07, 0.02)
    }
}

/// Drag pembatas rail|konten -> keadaan sidebar.
/// `want` = x mouse - 12 (lebar rail yang dimau), `was_collapsed` =
/// keadaan ciut sebelum drag (dipertahankan pas sembunyi, supaya
/// buka-lagi balik ke keadaan semula).
/// - want < 44: sembunyi total (edge handle di tepi kiri tetap ada
///   buat buka lagi, pola APK v9);
/// - 44 <= want < 100: ciut 64px (ambang 100 = aturan lama, drag
///   jauh kiri = ciut);
/// - want >= 100: lebar (lebar dijepit pemanggil 144..max_rail).
/// Kembalian: (hidden, collapsed).
pub fn rail_drag_state(want: f32, was_collapsed: bool) -> (bool, bool) {
    if want < 44.0 {
        (true, was_collapsed)
    } else if want < 100.0 {
        (false, true)
    } else {
        (false, false)
    }
}

/// Y awal baris nav sidebar (fix15, replika Space).
/// Brand pindah dari titlebar ke DALAM panel sidebar paling
/// atas (Space .side-brand: padding 4px 12px 14px, logo 26px):
/// panel mulai y=8, logo y=12..38, pad bawah 14 -> brand
/// berakhir y=52, nav mulai di situ — lebar DAN ciut sama
/// (ciut: logo 26px di tengah panel, tanpa teks, blok brand
/// tetap setinggi itu). Dulu 16.0 (tanpa brand di panel).
pub fn sidebar_nav_top(collapsed: bool) -> f32 {
    let _ = collapsed;
    52.0
}

/// Rect klik toggle sidebar di BARIS TITLEBAR (fix15, replika
/// Space: SATU tombol 28x28 di ujung KIRI titlebar, SELALU
/// tampil — lebar, ciut, maupun sembunyi total).
/// - rect TETAP (8, 6, 36, 34): x 8..36, cy 20 (tengah
///   titlebar 40), hit 28x28 — TIDAK ikut lebar rail lagi
///   (dulu cx = tepi kanan rail - 20, dijepit ke search pill).
/// - argumen `rail_w`/`w` dipertahankan supaya pemanggil
///   (draw_titlebar, WM_NCHITTEST) tidak berubah tanda
///   tangan, tapi nilainya tidak dipakai lagi.
/// - ikon di draw: panel-right-close 18px (Lucide asli),
///   warna dim, hover bg turq 0.10 + ink — TIDAK faint lagi
///   (alpha 0,55 + wash batch 14 DIHAPUS, ikut Space
///   .tb-toggle: dim, hover bg turq .10 + ink).
pub fn sidebar_toggle_rect(rail_w: f32, w: f32) -> Option<(f32, f32, f32, f32)> {
    let _ = (rail_w, w);
    Some((8.0, 6.0, 36.0, 34.0))
}

/// Rect klik back/forward Lucide (arrow-left/arrow-right)
/// di BARIS TITLEBAR (fix15, replika Space: .nav-pills
/// gap 2px, margin-left 4px dari toggle; .nav-pill 28px
/// LINGKARAN transparan, ikon 16px, disabled opacity 0.30,
/// hover bg card + ink).
/// - back (40, 6, 68, 34), fwd (70, 6, 98, 34): cy 20,
///   posisi TETAP di titlebar kiri sesudah toggle (8..36 +
///   gap 4) — TIDAK ikut lebar rail lagi (dulu dua PILL
///   44x28 gelap di ujung kiri area konten, main_x =
///   8+rail+8, ikon 20px).
/// - tanpa argumen: tidak ada lagi yang bergantung rail.
/// Kembalian (back, fwd), koordinat window. Dipakai gambar
/// (draw_titlebar) + WM_NCHITTEST (HTCLIENT, supaya klik
/// bukan drag window) — satu rumus.
pub fn nav_btn_rects() -> ((f32, f32, f32, f32), (f32, f32, f32, f32)) {
    ((40.0, 6.0, 68.0, 34.0), (70.0, 6.0, 98.0, 34.0))
}

/// Ikon auth di tombol rail bawah (v0.1.41): pintu + panah Lucide
/// asli, BUKAN headset. Headset hanya buat audio/musik.
/// - login: "log-in" (panah masuk ke pintu kanan);
/// - logout: "log-out" (panah keluar dari pintu kiri).
pub fn auth_icon(logged_in: bool) -> &'static str {
    if logged_in {
        "log-out"
    } else {
        "log-in"
    }
}

/// Klik (tekan+lepas tanpa geser < 4px) di pembatas rail =
/// toggle sidebar? (v0.1.40, diperluas 0.1.56 fix batch)
/// - sembunyi total: YA — strip tepi kiri satu-satunya cara
///   buka sidebar;
/// - ciut (64px): YA — strip setinggi penuh di tepi kanan rail
///   adalah tombol showing (chevron ›); klik = lebarkan.
///   Drag-resize TETAP jalan: mousedown mulai drag, toggle
///   cuma jalan pas lepas tanpa geser < 4px (WM_LBUTTONUP).
/// - lebar: TIDAK — toggle cuma satu, yang di baris titlebar
///   sebaris logo (v0.1.43); klik pembatas bukan toggle lagi,
///   cuma drag resize / klik dua kali reset.
pub fn divider_click_toggles(hidden: bool, collapsed: bool) -> bool {
    hidden || collapsed
}

/// Rasio kontras WCAG dua warna sRGB (0..1), linearisasi beneran.
/// Beda dari `lum()` di atas yang cuma heuristik terang/gelap buat
/// putusan on_fill. Ikon non-teks butuh >= 3:1.
pub fn contrast_ratio(a: (f32, f32, f32), b: (f32, f32, f32)) -> f32 {
    fn lin(c: f32) -> f32 {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    fn lum(c: (f32, f32, f32)) -> f32 {
        0.2126 * lin(c.0) + 0.7152 * lin(c.1) + 0.0722 * lin(c.2)
    }
    let (la, lb) = (lum(a), lum(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Posisi x garis playhead seek (fix24, Mr Wan 11:09 WIB):
/// titik playhead (lingkaran r7 turquoise + r3,5 pasir)
/// dibuang, diganti garis vertikal pasir 2px setinggi area
/// seek. Garis di ujung progress (x = left + width*ratio),
/// dijepit 1px dari tiap tepi supaya garis 2px (px-1..px+1)
/// tidak keluar dari trek. Dipakai draw_seek_style +
/// flyout tray.
pub fn seek_line_x(left: f32, width: f32, ratio: f32) -> f32 {
    if width <= 2.0 {
        return left + width / 2.0;
    }
    (left + width * ratio.clamp(0.0, 1.0)).clamp(left + 1.0, left + width - 1.0)
}

/// Radius kapsul Garis (v0.1.42): setengah sisi pendek, TIDAK
/// dikali radius_factor Settings. Garis 4px x radius 2.0 x
/// faktor 1,3 = 2,6 (melebihi setengah tebal) bikin ujung
/// tidak kapsul penuh; faktor 0,7 = 1,4 bikin ujung kotak.
/// Kapsul persis = ujung setengah lingkaran, garis utuh.
pub fn seek_capsule_radius(w: f32, h: f32) -> f32 {
    (w / 2.0).min(h / 2.0).max(0.0)
}

/// Layout SATU BARIS player bar (0.1.56 fix batch, Mr Wan
/// 02:53 WIB, mock OASIS-REFIX.svg layer player-bar + close-up
/// image-7fd74398.png) — MENGGANTI layout dua baris
/// (nowbar_seek_lane/nowbar_text_right, pensiun di sini).
/// Urutan kiri -> kanan, SEMUA tengah vertikal cy bar:
/// cover 60 -> judul/artis -> hati -> list-plus -> 0:00 ->
/// timeline -> 4:23 -> skip-back -> play -> skip-forward ->
/// tombol mode-cycle (satu tombol, PlayMode::icon) ->
/// list-music (queue) -> lirik (quote) -> speaker -> slider
/// volume -> titik-tiga -> fullscreen (maximize).
/// Ukur mock (satuan SVG, artboard 1280 lebar; faktor live
/// ~1,025 di window 1312): bar 1267,6 x 80,7 rx 17,7
/// (live NOWBAR_H 84, RADIUS_LG); cover 60x60 rx 8, inset
/// ~10 dari tepi bar; judul font 14 / artis 12, gap cover-teks
/// ~12; timeline (titik-titik mock) di tengah vertikal bar
/// persis (cy 752,3 = tengah bar 712..792,7); ikon 20 unit
/// grid-24 (icon() menormalisasi 0,84x -> glyph ~17-20).
/// Slot timeline 40px (cy +- 20): ruang bersih atas-bawah
/// garis tengah buat keempat gaya (Gelombang batang sampai
/// +-18, Gelombang mengalir amplitudo maks ~17, thumb r7).
/// Window sempit: yang dikorbankan BERURUTAN supaya kontrol
/// tidak pernah tumpang tindih — teks dulu (lebar -> 0),
/// lalu slider volume (96 -> 56 -> hilang, speaker tetap),
/// lalu hati/list-plus, lalu label waktu; timeline dijaga
/// >= 48px. Di window live 1312 tidak ada yang dikorbankan.
pub struct NowbarRow {
    /// Lebar blok teks judul/artis (0 = disembunyikan).
    pub text_w: f32,
    /// Hati + list-plus di kiri timeline tampil?
    /// Batch 14: dipecah — show_like (hati) dan show_add
    /// (list-plus) masuk menu titik-tiga sendiri-sendiri
    /// ikut urutan Space; show_actions = keduanya tampil.
    pub show_actions: bool,
    /// Hati tampil di bar (false = masuk menu titik-tiga)?
    pub show_like: bool,
    /// List-plus tampil di bar (false = masuk menu)?
    pub show_add: bool,
    /// Label waktu 0:00 / 4:23 tampil?
    pub show_times: bool,
    /// Fullscreen tampil di bar (false = masuk menu)?
    pub show_fs: bool,
    /// Lirik tampil di bar (false = masuk menu)?
    pub show_lyrics: bool,
    /// Antrean tampil di bar (false = masuk menu)?
    pub show_queue: bool,
    pub seek_left: f32,
    pub seek_right: f32,
    pub heart_cx: f32,
    pub listplus_cx: f32,
    pub prev_cx: f32,
    pub play_cx: f32,
    pub next_cx: f32,
    pub mode_cx: f32,
    pub queue_cx: f32,
    pub lyrics_cx: f32,
    pub speaker_cx: f32,
    /// slider_left == slider_right = slider disembunyikan
    /// (masuk menu titik-tiga, Space: slider di dalam menu).
    pub slider_left: f32,
    pub slider_right: f32,
    pub dots_cx: f32,
    pub fs_cx: f32,
}

fn nowbar_row_compute(
    w: f32,
    text_w: f32,
    slider_w: f32,
    show_like: bool,
    show_add: bool,
    show_times: bool,
    show_fs: bool,
    show_lyrics: bool,
    show_queue: bool,
) -> NowbarRow {
    // Grup kanan, dihitung dari tepi kanan bar (w-8, pad 16).
    // Batch 14 (port Space): kontrol masuk menu titik-tiga
    // bertahap — yang sembunyi tidak makan tempat, yang
    // tersisa geser ke kanan. Urutan dari tepi kanan:
    // fullscreen box 40 -> dots pitch 44 -> slider ->
    // speaker -> lirik -> queue -> mode-cycle (pitch 44).
    // Transport: mode -> next gap 56, play/next pitch 52.
    // Yang TIDAK PERNAH masuk menu (Space): cover, judul,
    // timeline, prev/play/next, tombol mode, ikon volume,
    // titik-tiga. Shuffle tidak pernah masuk menu (tombol
    // mode-cycle satu tombol, bukan shuffle terpisah).
    let fs_cx = if show_fs { w - 44.0 } else { 0.0 };
    let dots_cx = if show_fs { fs_cx - 44.0 } else { w - 44.0 };
    let slider_right = dots_cx - 38.0;
    let slider_left = slider_right - slider_w;
    let speaker_cx = if slider_w > 0.0 {
        slider_left - 17.0
    } else {
        slider_right - 17.0
    };
    let lyrics_cx = if show_lyrics {
        speaker_cx - 44.0
    } else {
        0.0
    };
    let queue_cx = if show_queue {
        if show_lyrics {
            lyrics_cx - 44.0
        } else {
            speaker_cx - 44.0
        }
    } else {
        0.0
    };
    let mode_anchor = if show_queue {
        queue_cx
    } else if show_lyrics {
        lyrics_cx
    } else {
        speaker_cx
    };
    let mode_cx = mode_anchor - 44.0;
    let next_cx = mode_cx - 56.0;
    let play_cx = next_cx - 52.0;
    let prev_cx = play_cx - 52.0;
    // Kanan timeline: kotak prev (20) + gap 12 + label durasi
    // 36 + gap 8 — atau cuma kotak+gap kalau label disembunyikan.
    let seek_right = if show_times {
        prev_cx - 76.0
    } else {
        prev_cx - 32.0
    };
    // Grup kiri: teks (96 = cover 24..84 + gap 12), lalu hati
    // (box 40, gap 8) + list-plus (pitch 44) + label 0:00.
    // Hati/list-plus yang masuk menu tidak makan tempat.
    // Fix 2 (0.1.56): label 0:00 mulai sesudah glyph
    // terakhir + GAP 12: seek_left = glyph + 66 (44 label
    // + 22 gap); dulu listplus 374 -> seek_left 440.
    let text_right = 96.0 + text_w;
    let heart_cx = if show_like { text_right + 28.0 } else { 0.0 };
    let listplus_cx = if show_add {
        if show_like {
            heart_cx + 44.0
        } else {
            text_right + 28.0
        }
    } else {
        0.0
    };
    let seek_left = if show_like || show_add {
        let last = if show_add { listplus_cx } else { heart_cx };
        if show_times {
            last + 66.0
        } else {
            last + 8.0
        }
    } else if show_times {
        text_right + 16.0
    } else {
        text_right + 8.0
    };
    NowbarRow {
        text_w,
        show_actions: show_like && show_add,
        show_like,
        show_add,
        show_times,
        show_fs,
        show_lyrics,
        show_queue,
        seek_left,
        seek_right,
        heart_cx,
        listplus_cx,
        prev_cx,
        play_cx,
        next_cx,
        mode_cx,
        queue_cx,
        lyrics_cx,
        speaker_cx,
        slider_left,
        slider_right,
        dots_cx,
        fs_cx,
    }
}

/// Layout satu baris player bar buat lebar window `w`.
/// Lihat NowbarRow / nowbar_row_compute buat urutan + aturan
/// pengorbanan window sempit.
/// Batch 14 (port Space): kontrol masuk menu titik-tiga
/// bertahap saat lebar mengecil, urutan persis Space —
/// fullscreen -> lirik -> antrean -> tambah -> suka ->
/// slider volume (slider jadi di dalam menu). Timeline
/// dijaga >= ~168px selama masih ada kontrol yang bisa
/// masuk menu; sesudah itu baru teks/waktu yang
/// dikorbankan seperti dulu (timeline >= 48).
pub fn nowbar_row(w: f32) -> NowbarRow {
    let mut text_w = ((w - 900.0) * 0.5).clamp(0.0, 220.0);
    let mut slider_w = if w >= 1100.0 {
        96.0
    } else if w >= 900.0 {
        56.0
    } else {
        0.0
    };
    let mut show_like = true;
    let mut show_add = true;
    let mut show_times = true;
    let mut show_fs = true;
    let mut show_lyrics = true;
    let mut show_queue = true;
    // Fase 1: masukkan kontrol ke menu titik-tiga satu per
    // satu (urutan Space) sampai timeline >= 168.
    loop {
        let r = nowbar_row_compute(
            w,
            text_w,
            slider_w,
            show_like,
            show_add,
            show_times,
            show_fs,
            show_lyrics,
            show_queue,
        );
        if r.seek_right - r.seek_left >= 168.0 {
            return r;
        }
        if show_fs {
            show_fs = false;
        } else if show_lyrics {
            show_lyrics = false;
        } else if show_queue {
            show_queue = false;
        } else if show_add {
            show_add = false;
        } else if show_like {
            show_like = false;
        } else if slider_w > 0.0 {
            slider_w = 0.0;
        } else {
            break;
        }
    }
    // Fase 2: pengorbanan lama (teks -> waktu) — tapi
    // timeline tetap diusahakan >= 168 dulu (Space):
    // kalau setelah fase 1 masih < 168, sembunyikan waktu
    // dulu (label 0:00/durasi) sebelum menyerah ke >= 48.
    // Di 640: teks sudah 0, waktu disembunyikan, timeline
    // 193 — sama seperti perilaku lama (waktu dikorbankan).
    loop {
        let r = nowbar_row_compute(
            w,
            text_w,
            slider_w,
            show_like,
            show_add,
            show_times,
            show_fs,
            show_lyrics,
            show_queue,
        );
        if r.seek_right - r.seek_left >= 168.0 {
            return r;
        }
        if text_w > 0.0 {
            text_w = 0.0;
        } else if show_times {
            show_times = false;
        } else if r.seek_right - r.seek_left >= 48.0 {
            return r;
        } else {
            return r;
        }
    }
}

/// Strip tab buka Now Playing (0.1.56 fix batch): SETINGGI
/// PENUH panel NP, bukan pill 22x88. Ukur mock SVG
/// (layer now-playing-panel, strip di tepi kanan panel):
/// lebar 22,7, tinggi = tinggi panel penuh, rx 11,8,
/// chevron-left 18px di tengah vertikal strip. Kembalian
/// (left, top, right, bottom), koordinat konten.
/// 0.1.56 fix batch 3 (Mr Wan 04:35 WIB, tab kolom CARD
/// flush nempel tepi panel/konten tanpa gap): tepi kanan
/// strip DIINSET PAD (16) dari tepi panel (w-8) — strip
/// (w-46 .. w-24), bukan (w-30 .. w-8). Tinggi tetap penuh.
pub fn np_tab_strip(w: f32, ch: f32, nowbar_h: f32) -> (f32, f32, f32, f32) {
    (w - 46.0, 8.0, w - 24.0, ch - nowbar_h - 16.0)
}

/// Gap tab strip ke tepi panel konten (0.1.56 fix batch 3):
/// PAD = 16, token yang sama dengan PAD di app/mod.rs.
/// Strip tab (NP + rail) tepi yang menghadap konten diinset
/// sejauh ini dari tepi panel — tidak flush lagi.
pub const TAB_STRIP_PAD: f32 = 16.0;

/// Lebar slot tab tepi (fix batch 5, ITEM 1 + ITEM 4): sliver CARD
/// 22px, setinggi penuh panel — berlaku buat tab NP kanan saja
/// sejak batch 14 (slot tab RAIL dihapus ikut Space).
/// Di kedua sisi slot ada gap TAB_STRIP_PAD (16):
/// sisi konten 16, sisi luar (tepi window / panel tetangga) 16.
pub const TAB_SLOT_W: f32 = 22.0;

/// Tepi kanan konten saat tab NP tersembunyi (fix batch 5, ITEM 1
/// + ITEM 4): konten BERAKHIR di `tab_left - PAD`, bukan di `w-8`.
/// w=1312 -> 1250 (= w-62: tepi window 8 + gap 16 + tab 22 +
/// gap 16). Tab NP (np_tab_strip) tetap di tempatnya
/// (w-46..w-24) — yang berubah adalah konten yang mengalah,
/// bukan tab yang digeser. Teks halaman artis (About/Wikipedia)
/// maks `content_right - PAD` = 1234, 32px sebelum tab.
pub fn np_tab_content_right(w: f32) -> f32 {
    w - 8.0 - TAB_STRIP_PAD - TAB_SLOT_W - TAB_STRIP_PAD
}

/// main_x konten (fix batch 5, ITEM 1 + ITEM 4): tepi kiri konten
/// = panel rail + gap.
/// Batch 14 (port Space): slot tab rail DIHAPUS — tidak ada
/// lagi kolom tab 22px + gap di tepi rail. Konten reflow
/// rapat di samping rail (gap 8, sama kayak rail lebar):
/// - rail sembunyi: 16 (= 8 + 0 + 8);
/// - rail ciut: 72 (= 8 + 56 + 8);
/// - rail lebar: 8 + rail_w + 8 (tidak berubah).
pub fn content_main_x(layout_hidden: bool, collapsed: bool, rail_w: f32) -> f32 {
    if layout_hidden {
        8.0 + 8.0
    } else if collapsed {
        8.0 + rail_w + 8.0
    } else {
        8.0 + rail_w + 8.0
    }
}

/// Slot kanan baris lagu (0.1.56 fix batch 5, item 8):
/// durasi + tombol "+" (+ "x" + gagang drag), dipakai
/// `song_row` di semua halaman list (Search/Home/Detail/
/// Playlist/Lokal/Antrean). TIDAK ADA slot indikator playing
/// di antara "+" dan durasi: dulu ikon "pause" stroke digambar
/// di px = r.right-76 (drag: r.right-116), menumpuk ~9px ke
/// kotak "+" (r.right-110..r.right-74) dan di 16px terbaca
/// sebagai dua kotak kosong "+□□" di baris yang diputar
/// (mask Lucide pause = 2 rect STROKE, tengahnya kosong).
/// Penanda baris diputar cukup tint turquoise + judul
/// turquoise (aturan "penanda aktif SATU saja") — status
/// play/pause tetap kelihatan di player bar.
pub struct SongRowRight {
    pub dur_l: f32,
    pub dur_r: f32,
    pub add_cx: Option<f32>,
    pub remove_cx: Option<f32>,
    pub drag_cx: Option<f32>,
}

pub fn song_row_right(
    r_right: f32,
    has_add: bool,
    has_remove: bool,
    has_drag: bool,
) -> SongRowRight {
    let (dur_l, dur_r) = if has_drag {
        (r_right - 96.0, r_right - 40.0)
    } else {
        (r_right - 68.0, r_right - 14.0)
    };
    let mut bx = r_right - 92.0;
    if has_drag {
        bx -= 40.0;
    }
    let add_cx = if has_add {
        let c = bx;
        bx -= 40.0;
        Some(c)
    } else {
        None
    };
    let remove_cx = if has_remove {
        let c = bx;
        Some(c)
    } else {
        None
    };
    SongRowRight {
        dur_l,
        dur_r,
        add_cx,
        remove_cx,
        drag_cx: if has_drag { Some(r_right - 30.0) } else { None },
    }
}

/// Layout baris 1 header panel lirik (0.1.56 fix batch 3,
/// Mr Wan 04:35 WIB — header "padat", judul "Lirik" ketimpa
/// pill "Cari lirik manual"): judul kiri + kontrol manual +
/// pill bahasa (translate) kanan, gap 8 antar elemen, PAD 16
/// di tepi. `pill_w` = lebar terukur runtime
/// (translate_pill_w) — bukan asumsi.
/// 0.1.57 fix batch 13 (Mr Wan 2026-12-19 01:17 WIB —
/// dobel "Cari lirik": pill teks "Cari lirik manual" baris 1
/// + kotak "Cari di lirik…" baris 2, ikon + kata sama):
/// kontrol manual SELALU tombol ikon search 40x40 — jalur
/// `manual_icon_only` yang dulu cuma dipakai pas panel
/// sempit, sekarang dipakai di semua lebar; pill teks penuh
/// dihapus, kotak "Cari di lirik…" baris 2 jadi satu-satunya
/// kotak cari penuh. Tooltip "Cari lirik manual" tetap.
/// `manual_icon_only` selalu true; `manual_left`/
/// `manual_right` = rect ikon 40x40; `title_right` = tepi
/// kanan rect judul (judul tidak pernah ke-clip: panel
/// tersempit 220 masih menyisakan 16+38+8+40+8+78+16 = 204).
pub struct LyricsHeader {
    pub manual_icon_only: bool,
    pub manual_left: f32,
    pub manual_right: f32,
    pub title_right: f32,
}

pub fn lyrics_header_layout(w: f32, pill_w: f32) -> LyricsHeader {
    let translate_left = w - 16.0 - pill_w;
    let manual_right = translate_left - 8.0;
    // Ikon saja 40x40 — selalu (fix13).
    let icon_left = manual_right - 40.0;
    LyricsHeader {
        manual_icon_only: true,
        manual_left: icon_left,
        manual_right,
        title_right: icon_left - 8.0,
    }
}

/// Layout baris 2 header lirik (0.1.56 fix batch 3): kotak
/// cari + hitungan + tombol prev/next, semua gap GAP (12)
/// satu token. Dulu hitungan→tombol gap 0 dan kotak→hitungan
/// 4 — tombol 32px nempel. `box_right` = tepi kanan kotak
/// cari; hitungan 48px; tombol 32px; tombol terakhir
/// berakhir tepat di w-PAD. Semua koordinat relatif panel
/// (x=0).
pub struct LyricsSearchRow {
    pub box_right: f32,
    pub count_left: f32,
    pub count_right: f32,
    pub prev_left: f32,
    pub prev_right: f32,
    pub next_left: f32,
    pub next_right: f32,
}

pub fn lyrics_search_row(w: f32) -> LyricsSearchRow {
    let next_right = w - 16.0;
    let next_left = next_right - 32.0;
    let prev_right = next_left - 12.0;
    let prev_left = prev_right - 32.0;
    let count_right = prev_left - 12.0;
    let count_left = count_right - 48.0;
    LyricsSearchRow {
        box_right: count_left - 12.0,
        count_left,
        count_right,
        prev_left,
        prev_right,
        next_left,
        next_right,
    }
}

/// Batas bawah backdrop panel melayang (v0.1.49).
/// AKAR ke-2 seek "nggk aktif": floating() mendaftarkan
/// backdrop klik-nutup SEWINDOW (0..ch) SESUDAH draw_nowbar,
/// jadi hit dicari dari belakang (rev) = backdrop MENANG
/// atas seek. Selama panel antrean / menu titik-tiga / sleep
/// / output / detail / timeline / theme / quality /
/// translate / mode fullscreen TERBUKA, klik apa pun di
/// player bar (termasuk seek + play) cuma menutup panel —
/// seek kelihatan mati. Panel-panel itu sendiri berakhir
/// di ch-NOWBAR_H-16 (di atas player bar), jadi backdrop
/// cukup sampai tepi atas player bar: ch - nowbar_h - 8.
/// Player bar tetap hidup selagi panel terbuka; klik di
/// luar panel DI ATAS player bar tetap menutup seperti dulu.
/// Dialog tengah (tambah playlist / cari lirik / login)
/// TIDAK pakai floating() — backdrop penuh mereka dibiarkan
/// (modal ber-dim, klik luar = tutup dialog).
pub fn floating_backdrop_bottom(ch: f32, nowbar_h: f32) -> f32 {
    ch - nowbar_h - 8.0
}

/// Posisi tooltip 24px (0.1.56 fix batch 4, ITEM C — audit
/// tooltip batch 3: tooltip digambar 32px di atas hit, jadi
/// menimpa header/teks di atasnya).
/// - Di atas hit kalau muat (kasus umum: baris lagu, player bar).
/// - Di BAWAH hit kalau posisi atasnya masuk zona header atas
///   window (titlebar + 32px pertama konten, tempat sapaan/
///   judul halaman): y_atas < titlebar_h + 32.
/// - Kalau di bawah tidak muat (hit dekat bawah window), balik
///   ke atas dijepit >= 4 (kasus ini praktis tidak terjadi:
///   hit bawah = player bar, y_atas-nya besar).
/// - x tetap: tengah di mouse, dijepit di dalam window.
/// Kembalian (x, y, di_bawah). Semua koordinat window.
pub fn tooltip_place(
    hit_top: f32,
    hit_bottom: f32,
    tip_w: f32,
    mouse_x: f32,
    win_w: f32,
    win_h: f32,
    titlebar_h: f32,
) -> (f32, f32, bool) {
    let x = (mouse_x - tip_w / 2.0).clamp(4.0, (win_w - tip_w - 4.0).max(4.0));
    let y_above = hit_top - titlebar_h - 32.0;
    if y_above < titlebar_h + 32.0 {
        let y_below = hit_bottom + 8.0;
        if y_below + 24.0 <= win_h - 4.0 {
            return (x, y_below, true);
        }
    }
    (x, y_above.max(4.0), false)
}

/// Cadangan bawah kolom sidebar (fix15, replika Space).
/// Footer Space (.side-foot) bottom-anchored: padding 14px
/// atas + teks 12px line-height 1.5 (18px/baris) + 8px bawah.
/// - FOOTER = 94: 14 + 4 baris x 18 + 8 — 4 baris menutup
///   teks FOOT terpanjang di rail tersempit (144px, lebar
///   teks 120px); di rail biasa (176-192px) cuma 2-3 baris.
/// - STATUS = 52: status live (satu-satunya kanal feedback)
///   di atas footer, 4 + 44 (f11wrap, maks ~3 baris) + 4.
///   Tampil HANYA bila status tidak kosong dan berbeda dari
///   teks FOOT view itu (aturan fix15, penyimpangan visual
///   yang disengaja — dicatat di laporan).
pub const SIDEBAR_FOOTER_RESERVE: f32 = 94.0;
pub const SIDEBAR_STATUS_RESERVE: f32 = 52.0;

/// Kotak teks footer (fix15-threshold, koreksi ambang):
/// reserve 94 dikurangi padding atas 14px yang kosong.
/// Footer tidak punya latar — yang terlihat cuma teksnya
/// di rect [panel_bottom-80, panel_bottom-8] — jadi penjaga
/// grup bawah (baris Playlist + gap 8) cukup clear kotak
/// teks 80 ini, bukan seluruh reserve. Tanpa koreksi ini
/// ambang penuh jadi 631 dan jendela 760px (panel_bottom
/// konten 620) jatuh ke compact walau teks footer muat
/// dengan gap 11px. (Bukan soal koordinat titlebar:
/// panel, anggaran, penjaga, dan tes semuanya sudah
/// konsisten dalam koordinat konten.)
pub const SIDEBAR_FOOTER_TEXT_BOX: f32 = 80.0;

/// Kompresi kolom sidebar (v0.1.49, anggaran dihitung ulang
/// fix15 buat ritme vertikal baru Space).
/// Ritme baru (terbuka, panel_top=8, nav_top=52, pitch 48):
/// nav 4x48=192 -> search 6+40=46 -> divider 16+1+12=29 ->
/// header 22 -> lib 3x48=144 -> Playlist 44.
/// - penuh: playlist berakhir 529; + gap 8 + kotak teks
///   footer 80 = 617 (bukan 631: cadangan 94 termasuk
///   padding atas 14px yang kosong — lihat
///   SIDEBAR_FOOTER_TEXT_BOX).
/// - sembunyikan search+divider+header: playlist berakhir
///   432; + 8 + 80 = 520 (pitch tetap 48).
/// - pitch 46: playlist berakhir 418; + 8 + 80 = 506.
///   Di bawah 506 kolom tetap sesak — sisa itu dicatat,
///   bukan dipaksa muat (butuh kolom sidebar bisa-scroll,
///   follow-up; sama kayak catatan v0.1.49).
/// Ciut: tanpa search/header/footer/status — playlist
/// berakhir 432 (pitch 48) / 418 (pitch 46); + gap 8 di
/// atas pad bawah 8: penuh >= 448, di bawahnya pitch 46.
/// Kembalian: (sembunyikan kotak cari pintasan + divider +
/// header "Your Library" — ketiganya cuma pintasan/label,
/// bukan nav — , pitch baris nav/lib). Tahap: penuh (48) ->
/// sembunyikan search+header (48) -> pitch 46 (hemat 14px).
pub fn sidebar_compact(panel_bottom: f32, collapsed: bool) -> (bool, f32) {
    if collapsed {
        if panel_bottom >= 448.0 {
            (false, 48.0)
        } else {
            (false, 46.0)
        }
    } else if panel_bottom >= 617.0 {
        (false, 48.0)
    } else if panel_bottom >= 520.0 {
        (true, 48.0)
    } else {
        (true, 46.0)
    }
}

/// Konteks teks footer sidebar (fix15, replika Space FOOT).
/// Dipetakan dari state desktop di draw_sidebar: tab +
/// detail yang dibuka + kotak cari yang sedang terisi.
/// - Home/Browse/Library/History/Local = tab-nya;
/// - Liked/Downloads = baris Library yang halamannya dibuka;
/// - Detail = detail playlist/album/kategori lain yang dibuka;
/// - Search = kotak cari terisi (hasil cari tampil);
/// - Settings = tab Pengaturan.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SidebarFootCtx {
    Home,
    Browse,
    Library,
    History,
    Liked,
    Downloads,
    Local,
    Search,
    Detail,
    Settings,
}

/// Teks footer sidebar kontekstual (fix15, teks = Space FOOT
/// verbatim, kecuali angka + baris Pengaturan).
/// - home: "{N} lagu + {M} playlist rekomendasi umum" dari
///   data ASLI (total lagu Home + total playlist rekomendasi
///   Home); angka yang 0 TIDAK ditulis — kalau data belum
///   dimuat (N=0, M=0), teks tanpa angka. Angka Space
///   (40/60) TIDAK PERNAH disalin.
/// - browse: "{N} kategori" dari jumlah kategori Jelajah
///   asli; 0 = tanpa angka.
/// - settings: versi dari Cargo.toml + status login asli
///   ("mode tamu" kalau tamu, "sudah masuk" kalau login).
pub fn sidebar_foot_text(
    ctx: SidebarFootCtx,
    home_songs: usize,
    home_playlists: usize,
    browse_cats: usize,
    logged_in: bool,
    lang: locale::Lang,
) -> String {
    // fix21: teks footer sesuai bahasa UI — kalimatnya di
    // locale.rs (Indonesia PERSIS seperti sebelumnya, tes
    // lama menguncinya; Inggris di sana juga).
    match ctx {
        SidebarFootCtx::Home => locale::foot_home(lang, home_songs, home_playlists),
        SidebarFootCtx::Browse => locale::foot_text(
            lang,
            locale::FootCtx::Browse,
            browse_cats,
            logged_in,
            env!("CARGO_PKG_VERSION"),
        ),
        SidebarFootCtx::Library => locale::foot_text(
            lang,
            locale::FootCtx::Library,
            browse_cats,
            logged_in,
            env!("CARGO_PKG_VERSION"),
        ),
        SidebarFootCtx::History => locale::foot_text(
            lang,
            locale::FootCtx::History,
            browse_cats,
            logged_in,
            env!("CARGO_PKG_VERSION"),
        ),
        SidebarFootCtx::Liked => locale::foot_text(
            lang,
            locale::FootCtx::Liked,
            browse_cats,
            logged_in,
            env!("CARGO_PKG_VERSION"),
        ),
        SidebarFootCtx::Downloads => locale::foot_text(
            lang,
            locale::FootCtx::Downloads,
            browse_cats,
            logged_in,
            env!("CARGO_PKG_VERSION"),
        ),
        SidebarFootCtx::Local => locale::foot_text(
            lang,
            locale::FootCtx::Local,
            browse_cats,
            logged_in,
            env!("CARGO_PKG_VERSION"),
        ),
        SidebarFootCtx::Search => locale::foot_text(
            lang,
            locale::FootCtx::Search,
            browse_cats,
            logged_in,
            env!("CARGO_PKG_VERSION"),
        ),
        SidebarFootCtx::Detail => locale::foot_text(
            lang,
            locale::FootCtx::Detail,
            browse_cats,
            logged_in,
            env!("CARGO_PKG_VERSION"),
        ),
        SidebarFootCtx::Settings => locale::foot_text(
            lang,
            locale::FootCtx::Settings,
            browse_cats,
            logged_in,
            env!("CARGO_PKG_VERSION"),
        ),
    }
}

/// Flash baris nav yang BARU jadi aktif (fix15, Space
/// .nav-item.just-on: iaNavBg bg turq 0.30 -> 0 selama
/// 0.8 dtk + iaNavLbl label slide 0.5 dtk).
/// Mengikuti pola icon_nav_anim yang ada (pemicu di
/// actions.rs, gambar di draw.rs).
/// - `nav_flash_bg_alpha`: alpha bg 0.30 -> 0 (linear,
///   pendekatan ease-out Space) selama 800 ms.
/// - `nav_flash_label`: (geser-x label, opacity label):
///   dari (-7px, 0.3) ke (0, 1) selama 500 ms, ease-out.
pub const NAV_FLASH_BG_MS: u128 = 800;
pub const NAV_FLASH_LBL_MS: u128 = 500;

pub fn nav_flash_bg_alpha(elapsed_ms: u128) -> f32 {
    let t = icon_anim_t(elapsed_ms, NAV_FLASH_BG_MS);
    0.30 * (1.0 - t)
}

pub fn nav_flash_label(elapsed_ms: u128) -> (f32, f32) {
    let t = icon_anim_t(elapsed_ms, NAV_FLASH_LBL_MS);
    let e = 1.0 - (1.0 - t) * (1.0 - t);
    (-7.0 * (1.0 - e), 0.3 + 0.7 * e)
}

/// Jumlah kolom grid kartu 1:1 (v0.1.46, Home Card + detail
/// Card, port APK v26/v31): lebar isi = panel - PAD*2 (16
/// kiri+kanan), kartu minimal `min_card`, gap 12 satu token,
/// min 2 kolom, maks `max_cols`. Rumus SAMA dengan yang dulu
/// inline di draw_detail (180, maks 5) — sekarang satu sumber
/// biar Home dan detail tidak drift.
pub fn card_cols(panel_w: f32, min_card: f32, max_cols: usize) -> usize {
    let inner = panel_w - 32.0;
    (((inner + 12.0) / (min_card + 12.0)).floor() as usize).clamp(2, max_cols)
}

/// Lebar satu kartu 1:1 dari jumlah kolom (gap 12 satu token).
pub fn card_w(panel_w: f32, cols: usize) -> f32 {
    (panel_w - 32.0 - (cols.saturating_sub(1)) as f32 * 12.0) / cols.max(1) as f32
}

/// Tinggi grid kartu 1:1 buat `n` item (termasuk gap antar
/// baris; baris terakhir ikut dihitung +gap seperti hitungan
/// total_h lama di draw_home/draw_detail, jadi scroll tidak
/// pernah kepotong satu baris).
pub fn card_grid_h(n: usize, cols: usize, cw: f32) -> f32 {
    if n == 0 {
        0.0
    } else {
        ((n + cols.max(1) - 1) / cols.max(1)) as f32 * (cw + 12.0)
    }
}

/// Ukuran pill slide seksi horizontal (v0.1.47, 0.1.48:
/// 36x72; v0.1.50 NAIK ke 48x96 — Mr Wan 21:51 WIB, panah
/// slide "MASIH kekecilan", minta segede Resona di
/// screenshot: panah di dalam lingkaran/pill gelap yang
/// jelas kelihatan). v0.1.52 (Mr Wan 02:25 WIB): 48x96
/// TERLALU GEDE — cover ketutupan pill. Tengah-tengah:
/// 40x80 (lebih besar dari 36x72 yang dia bilang kecil,
/// lebih kecil dari 48x96 yang nutupin cover). v0.1.53
/// (Mr Wan 04:14 WIB): isi pill BALIK ke ◧/◨ — kiri ◧,
/// kanan ◨, ukuran 20, muat di 40 lebar.
/// v0.1.56 (revisi Mr Wan 04:23-04:24 WIB): pill WAJIB
/// SETINGGI PENUH card/strip yang di-scroll — bukan lagi
/// 40x80 di tengah. Lebar tetap 40; tinggi = `strip_h`
/// penuh (tepi atas pill = tepi atas strip, tepi bawah =
/// tepi bawah strip). Berlaku di SEMUA strip horizontal
/// di seluruh app (Mix lagu, artis, album, kategori,
/// seksi playlist). Glyph chevron tetap di tengah
/// vertikal pill.
/// Pill vertikal gelap rounded, glyph chevron Lucide
/// putih di tengah. fix18 (Mr Wan 2026-12-20 07:50 WIB):
/// pill SEMBUNYI kalau mouse tidak di atas strip; muncul
/// PUDAR (bg 0,25/glyph 0,60) pas mouse di atas strip;
/// naik sedikit (0,45/0,75) pas mouse tepat di atas pill —
/// tidak pernah seterang hover lama (0,75/1,0). Selama
/// animasi strip, bg memudar lagi ke 0,25
/// (slide_pill_anim_alpha, R5).
pub const SLIDE_PILL_W: f32 = 40.0;

/// Pill vertikal gelap rounded, glyph chevron Lucide
/// putih di tengah. fix18 (permintaan Mr Wan 2026-12-20
/// 07:50 WIB, "chevronnya dibikin pudar ... munculnya pas
/// hover doang terus faded gitu jadi nggk ganggu", video
/// referensi strip poster film — chevron "<" tepi strip
/// muncul pas hover, pudar, tanpa lingkaran tegas): pill
/// SEMBUNYI kalau mouse tidak di atas strip (0,0); pas
/// mouse di atas strip, pill muncul PUDAR (bg 0,25/glyph
/// 0,60 — nilai default batch 9b yang sudah dia ACC
/// sebagai "lebih disamarkan"); pas mouse tepat di atas
/// pill, naik sedikit saja (0,45/0,75 — nilai default
/// batch 8) biar ketahuan bisa diklik, TANPA pernah sampai
/// ke terang lama (0,75/1,0). Berlaku SEMUA pill slide
/// (lagu, playlist, artis, kategori, album artis) — satu
/// fungsi, satu aturan. Selama animasi strip,
/// draw_slide_pill memudarkan lagi lewat
/// slide_pill_anim_alpha (R5, bg -> 0,25). Klik tetap
/// terdaftar walau pill tidak kelihatan (hit di
/// draw_slide_pill tidak berubah) — perilaku klik sama.
pub fn slide_pill_alpha(strip_hover: bool, pill_hover: bool) -> (f32, f32) {
    if !strip_hover {
        (0.0, 0.0)
    } else if pill_hover {
        (0.45, 0.75)
    } else {
        (0.25, 0.60)
    }
}

/// Alpha pill slide SELAMA animasi strip (v0.1.56 fix batch
/// 8, R5): pill memudar ke bg 0,25 supaya kartu masuk
/// kelihatan tumbuh dari celah, bukan tertutup pill. Glyph
/// ikut diskala dengan rasio yang sama (0,25 / bg dasar)
/// supaya kontras bg-vs-glyph tidak berubah. Dipakai
/// draw_slide_pill kalau strip itu sedang beranimasi.
/// Pure.
pub fn slide_pill_anim_alpha(bg_a: f32, ch_a: f32) -> (f32, f32) {
    if bg_a <= 0.0 {
        return (0.0, 0.0);
    }
    let k = 0.25 / bg_a;
    (0.25, (ch_a * k).clamp(0.0, 1.0))
}

/// Warna gelap latar pill slide (sama sejak v0.1.50).
pub const SLIDE_PILL_RGB: (f32, f32, f32) = (0.02, 0.05, 0.07);

/// Ujung-ujung gradasi horizontal latar pill slide
/// (fix23, keputusan desain Mr Wan 2026-12-20 11:02 WIB,
/// "untuk chevronnya yang ke arah card itu
/// transparansinya 100% cuy, jadi nyatu gitu.. terus ke
/// paling tepi baru agak gelap.."): sisi pill yang
/// menghadap kartu TRANSPARAN 100% (alpha 0 — nyatu sama
/// kartu, tidak ada latar kelihatan), ke arah tepi paling
/// luar strip baru AGAK GELAP. "Agak gelap" = warna gelap
/// pill yang sama (SLIDE_PILL_RGB) dengan alpha = alpha
/// hover fix18 (`bg_a`: 0,25 di atas strip, 0,45 di atas
/// pill) — jadi gelap maksimalnya TIDAK berubah dari
/// fix18, cuma memudar ke 0 ke arah kartu. Alpha hover
/// tetap mengalikan keseluruhan pill + glyph seperti
/// fix18; gradasi ini HANYA di dalam latar pill.
/// Mengembalikan (alpha tepi kiri, alpha tepi kanan):
/// pill kiri (`left` = true) gelap di kiri, transparan
/// di kanan (menghadap kartu); pill kanan sebaliknya.
/// Pure — dipakai draw_slide_pill buat stop gradasi D2D
/// dan dikunci tes (termasuk simulasi piksel 40px).
pub fn slide_pill_gradient_ends(left: bool, bg_a: f32) -> (f32, f32) {
    let bg_a = bg_a.clamp(0.0, 1.0);
    if left {
        (bg_a, 0.0)
    } else {
        (0.0, bg_a)
    }
}

/// Rect pill slide (x0, y0, x1, y1): NEMPEL di tepi
/// kiri/kanan strip (tanpa inset 4px — inset lama bikin
/// pill melayang di dalam kartu pertama/terakhir),
/// SETINGGI PENUH strip (v0.1.56, revisi Mr Wan 04:23-
/// 04:24 WIB): y0 = `strip_top`, y1 = `strip_top` +
/// `strip_h`. `strip_h` WAJIB tinggi penuh kartu/strip
/// itu (bukan cuma cover kalau ada label di bawah cover:
/// artis 112 = lingkaran 84 + nama, album 160 = cover
/// 120 + label 40, kategori = cover + label 28).
/// `strip_left/right` = tepi isi strip (x+PAD .. x+w-PAD).
/// Lebar pill tetap 40 (SLIDE_PILL_W).
pub fn slide_pill_rect(
    strip_left: f32,
    strip_right: f32,
    strip_top: f32,
    strip_h: f32,
    left: bool,
) -> (f32, f32, f32, f32) {
    let y0 = strip_top;
    if left {
        (strip_left, y0, strip_left + SLIDE_PILL_W, y0 + strip_h)
    } else {
        (strip_right - SLIDE_PILL_W, y0, strip_right, y0 + strip_h)
    }
}

/// Nama depan buat sapaan Home (revisi Mr Wan 04:23 WIB,
/// 0.1.56): tamu (tidak ada akun / nama akun kosong) =
/// None -> sapaan TANPA nama ("Good evening" saja);
/// login = Some(nama depan akun). Jangan pernah fallback
/// ke nama karangan — nama sapaan HANYA dari akun asli.
pub fn greeting_first_name(account_name: Option<&str>) -> Option<String> {
    match account_name {
        Some(n) if !n.trim().is_empty() => {
            Some(n.split_whitespace().next().unwrap_or(n).to_string())
        }
        _ => None,
    }
}

/// Geometri header seksi "Recommended artists" Home
/// (v0.1.56 fix batch 4, Mr Wan 04:35 + 05:19 WIB):
/// judul kiri + link "Lihat artis" kanan, tanpa tabrakan.
/// `x`/`w` = rect konten Home, `y` = atas baris header,
/// `title_w`/`link_w` = lebar teks TERUKUR (text_w, f15b
/// judul / f13b link — jangan asumsi lebar). Judul
/// dibatasi di link_left - GAP: teks DirectWrite ter-clip
/// rect-nya (D2D1_DRAW_TEXT_OPTIONS_CLIP), jadi judul
/// panjang tidak pernah menimpa link. Kembalian:
/// ((judul l,t,r,b), (link l,t,r,b)); tinggi baris 32
/// sama kayak header seksi lain. PAD 16 / GAP 12 = token
/// app/mod.rs (didup di sini supaya dites unit di lib).
pub fn artists_header_rects(
    x: f32,
    w: f32,
    y: f32,
    title_w: f32,
    link_w: f32,
) -> ((f32, f32, f32, f32), (f32, f32, f32, f32)) {
    let pad = 16.0;
    let gap = 12.0;
    let link_right = x + w - pad;
    let link_left = link_right - link_w;
    let title_left = x + pad;
    let title_right = (title_left + title_w).min(link_left - gap).max(title_left);
    (
        (title_left, y, title_right, y + 32.0),
        (link_left, y, link_right, y + 32.0),
    )
}

/// Tinggi label kategori Browse DI BAWAH kartu (v0.1.48):
/// label dulu di atas cover, menumpuk teks bawaan cover
/// ("Romantis" nimpa "Sweetheart Pop", Mr Wan 19:19 WIB).
/// Total tinggi kartu kategori = cover kotak + label ini.
pub const CATEGORY_LABEL_H: f32 = 28.0;

pub fn category_card_h(card_w: f32) -> f32 {
    card_w + CATEGORY_LABEL_H
}

/// Tinggi panel menu dropdown (fix22): header + n baris dua-teks
/// + padding bawah. Dipakai draw_theme_menu + draw_quality_menu
/// — angka ringkas (header 30, baris 36, bawah 6) menggantikan
/// yang lama (40/48/8) supaya dropdown tidak over; isi, pilihan,
/// centang + fungsi tetap. Pure.
pub fn dropdown_panel_h(header: f32, row_h: f32, n: f32, bottom_pad: f32) -> f32 {
    header + n * row_h + bottom_pad
}

/// Rect dua tombol kanan titlebar (v0.1.50, Mr Wan
/// Rect settings Pengaturan di kanan atas titlebar (v0.1.50:
/// Pengaturan + Login PINDAH ke kanan atas titlebar, di
/// samping ikon minimize — bukan di bawah sidebar lagi;
/// v0.1.53, Mr Wan 04:15 WIB: Login DIHAPUS dari titlebar,
/// Login cuma ada di halaman Settings saja — settings TETAP di
/// titlebar). Satu sel 46px selebar tombol window (min/max/
/// close), supaya WM_NCHITTEST satu rumus (x > w-46*4 =
/// client) + hit sejajar. Urutan dari kiri: [settings Pengaturan]
/// [Min][Max][Close]. Kembalian: (left, top, right, bottom),
/// koordinat window.
pub fn titlebar_account_rects(w: f32) -> (f32, f32, f32, f32) {
    (w - 184.0, 0.0, w - 138.0, 40.0)
}

/// Lebar cover Now Playing (v0.1.50): cover SKALA dengan
/// lebar panel — selebar isi panel penuh (panel - PAD*2),
/// tanpa cap anggaran tinggi lagi. Cap lama (budget_h,
/// Mr Wan 21:54 WIB) dibuang karena panel sekarang BISA
/// DISCROLL: cover boleh setinggi apa pun, sisanya
/// (judul/Next/Queue/Credits/About) menggeser ke bawah.
pub fn np_cover_w(panel_w: f32) -> f32 {
    (panel_w - 32.0).max(120.0)
}

/// Batas scroll panel Now Playing: 0 kalau isi muat.
pub fn np_scroll_max(content_h: f32, view_h: f32) -> f32 {
    (content_h - view_h).max(0.0)
}

/// Y konten header Queue di panel kanan (v0.1.52, Mr Wan
/// 02:20 WIB): cover + blok judul/artis 78 + kartu Next
/// 108 (kartu 84 + celah 24, v0.1.54) — antrean WAJIB
/// mulai DI BAWAH kartu Now Playing, bukan menimpanya,
/// bukan menggantikannya. Di 0.1.50/51 "Open queue" malah
/// scroll-lompat ke nilai ini, mendorong cover+judul+Next
/// keluar clip (kasus live 0.1.51, panel 326 / cover 294:
/// lompat 472px, cover ke y=-420..-126, kartu NP hilang
/// total — queue2-51.png). Mulai 0.1.52 tidak ada lagi
/// yang menggeser scroll pas buka antrean: antrean
/// mengembang di tempat di bawah kartu Next, user scroll
/// manual pakai wheel. v0.1.54 (Mr Wan 04:29 WIB,
/// "ANTRIAN MASIH NYEMPIL"): celah kartu Next -> Queue
/// 16 -> 24px + seksi Queue dibungkus kartu sendiri
/// (draw_np_queue), jadi antrean JELAS terpisah — bukan
/// baris telanjang yang nempel di kartu NP.
pub fn np_queue_top(cov_w: f32) -> f32 {
    cov_w + 186.0
}

/// Bawah kartu Now Playing (cover + judul/artis 78 + kartu
/// Next 108) — sama dengan np_queue_top: antrean mulai
/// tepat di bawah kartu, tanpa celah tumpang.
pub fn np_card_bottom(cov_w: f32) -> f32 {
    cov_w + 186.0
}

/// Geometri mode Queue expand penuh (v0.1.55, Opsi B Mr Wan
/// 2026-12-15 21:19 WIB): panel Queue jadi tampilan sendiri —
/// cover + judul + Next + Credits + About disembunyikan
/// sementara, Queue dapat seluruh viewport panel. Baris
/// dirapatkan (pitch 44, bukan 52) supaya target >=12 baris
/// tanpa scroll tercapai di viewport live (jendela 1312x801:
/// view_h ~609 -> 12 baris penuh). Header kartu tetap 44.
/// `np_queue_section_h` = tinggi kartu Queue (dipakai
/// draw_np_panel buat content_h/scrollbar DAN draw_np_queue
/// buat gambar — satu rumus, jangan drift).
pub fn np_queue_pitch(expanded: bool) -> f32 {
    if expanded {
        44.0
    } else {
        52.0
    }
}

pub fn np_queue_section_h(n: usize, collapsed: bool, expanded: bool) -> f32 {
    if collapsed {
        44.0
    } else if n == 0 {
        80.0
    } else {
        44.0 + n as f32 * np_queue_pitch(expanded)
    }
}

/// Panel Audio Pipeline / Signal Path (batch 12, W1): baris
/// read-only info stream yang lagi jalan, di Now Playing.
/// Datum yang TIDAK tersedia dari engine tampil "—",
/// jangan dikarang. Enam baris tetap — tinggi kartu
/// turunan jumlah baris, jangan drift dari draw_now_playing.
pub const NP_PIPELINE_ROWS: usize = 6;

/// Tinggi kartu Audio Pipeline: baris mulai y+36 (header
/// y+12..y+34, pola kartu Credits), pitch 17, pad bawah 2.
pub fn np_pipeline_card_h() -> f32 {
    36.0 + NP_PIPELINE_ROWS as f32 * 17.0 + 2.0
}

/// Codec dari itag YouTube (cadangan kalau mimeType server
/// tidak bawa codecs=): hanya itag audio yang map-nya
/// sudah mapan — 139/140/141 AAC, 249/250/251 Opus,
/// 171/172 Vorbis. Itag lain = None ("—"), jangan tebak.
pub fn codec_from_itag(itag: i64) -> Option<&'static str> {
    match itag {
        139 | 140 | 141 => Some("AAC"),
        249 | 250 | 251 => Some("Opus"),
        171 | 172 => Some("Vorbis"),
        _ => None,
    }
}

/// Codec dari mimeType innertube ("audio/mp4;
/// codecs=\"mp4a.40.2\""). Yang tidak dikenal = None ("—" di
/// panel) — jangan tebak codec dari mime yang ambigu (webm
/// tanpa codecs= bisa opus/vorbis; mp4 tanpa codecs= bisa
/// AAC/ALAC).
pub fn codec_from_mime(mime: &str) -> Option<&'static str> {
    let m = mime.to_ascii_lowercase();
    if m.contains("mp4a") || m.contains("aac") {
        Some("AAC")
    } else if m.contains("opus") {
        Some("Opus")
    } else if m.contains("vorbis") {
        Some("Vorbis")
    } else if m.contains("flac") {
        Some("FLAC")
    } else if m.contains("mp3") || m.contains("mpeg") {
        Some("MP3")
    } else if m.contains("wav") || m.contains("pcm") {
        Some("WAV")
    } else {
        None
    }
}

/// Bitrate bps -> "128 kbps"; tidak ada/nol/negatif = "—".
pub fn format_bitrate(bps: Option<i64>) -> String {
    match bps {
        Some(b) if b > 0 => format!("{} kbps", (b + 500) / 1000),
        _ => "—".to_string(),
    }
}

/// Sample rate Hz -> "44.1 kHz" / "48 kHz"; tidak ada = "—".
pub fn format_sample_rate(hz: Option<u32>) -> String {
    match hz {
        Some(h) if h > 0 => {
            if h % 1000 == 0 {
                format!("{} kHz", h / 1000)
            } else {
                format!("{:.1} kHz", h as f32 / 1000.0)
            }
        }
        _ => "—".to_string(),
    }
}

/// Bit depth -> "16-bit"; tidak ada = "—".
pub fn format_bit_depth(bits: Option<u8>) -> String {
    match bits {
        Some(b) if b > 0 => format!("{b}-bit"),
        _ => "—".to_string(),
    }
}

/// Baris panel Audio Pipeline, urutan tetap: Codec,
/// Bitrate, Sample rate, Bit depth, Decoder, Output.
/// Decoder SELALU Symphonia (rodio) — itu decoder yang
/// dipakai engine, bukan tebakan per lagu.
pub fn stream_rows(
    codec: Option<&str>,
    bitrate_bps: Option<i64>,
    sample_rate_hz: Option<u32>,
    bit_depth: Option<u8>,
    output: Option<&str>,
) -> Vec<(&'static str, String)> {
    vec![
        ("Codec", codec.unwrap_or("—").to_string()),
        ("Bitrate", format_bitrate(bitrate_bps)),
        ("Sample rate", format_sample_rate(sample_rate_hz)),
        ("Bit depth", format_bit_depth(bit_depth)),
        ("Decoder", "Symphonia (rodio)".to_string()),
        ("Output", output.unwrap_or("—").to_string()),
    ]
}

/// Indeks seksi Riwayat server di Home (batch 12, W1:
/// sumber seksi "Dengarkan lagi"). Predikat sama kayak
/// Recents di rail (judul mengandung "riwayat", tanpa
/// peduli besar-kecil huruf) — bukan judul baru.
pub fn replay_section_index(sections: &[crate::model::HomeSection]) -> Option<usize> {
    sections
        .iter()
        .position(|s| s.title.to_lowercase().contains("riwayat"))
}

/// Geometri layout Poster fullscreen (batch 12, W1):
/// cover kotak di tengah + judul gede + artis di bawahnya.
/// Kembalian (cover_top, cover_side, title_top, artist_top).
/// Gap cover->judul 16, judul 40 + gap 8 -> artis 28:
/// semua kelipatan 4. Cover tidak nabrak dropdown mode
/// (atas, 56) atau seek (bawah, ch-92).
pub fn poster_layout(w: f32, ch: f32) -> (f32, f32, f32, f32) {
    let avail_top = 64.0;
    let avail_bottom = ch - 184.0;
    let side = (w * 0.40).min(avail_bottom - avail_top).max(96.0);
    let cover_top = avail_top + ((avail_bottom - avail_top - side) / 2.0).max(0.0);
    let title_top = cover_top + side + 16.0;
    (cover_top, side, title_top, title_top + 48.0)
}

/// Tinggi menu titik-tiga player bar (v0.1.56 fix batch 3:
/// 16 padding atas+bawah + 44 per baris; 3 baris = 148.
/// Fix batch 5 ITEM 5: Fullscreen keluar, tinggal 2 baris
/// (Sleep timer + Mini player) = 16 + 2*44 = 104. Pure.
/// Batch 14 (port Space, popup dirapatkan): padding 4
/// atas+bawah (dulu 8+8) — 2 baris = 8 + 2*44 = 96.
pub fn more_menu_h(rows: usize) -> f32 {
    8.0 + rows as f32 * 44.0
}

/// Baris Queue yang kelihatan PENUH tanpa scroll dalam mode
/// expand, dari tinggi viewport panel (`bottom - 52`).
/// view_h 609 (jendela live 1312x801) -> 12 baris.
pub fn np_queue_expanded_rows(view_h: f32) -> usize {
    if view_h <= 44.0 {
        return 0;
    }
    ((view_h - 44.0) / np_queue_pitch(true)).floor() as usize
}

/// Drag-reorder FEEL (v0.1.56 fix batch 11 W1, referensi video
/// Nomad "NAV MODULES - DRAG TO REORDER", Talk 2162): baris
/// yang di-drag TERANGKAT mengikuti kursor (outline amber +
/// bg sedikit lebih terang), GARIS PUTUS-PUTUS amber di
/// posisi drop, baris lain GESER HALUS membuka celah (bukan
/// lompat). Mekanisme pindahnya SUDAH ada (queue_drag/pl_drag
/// + commit_drag); yang baru di sini cuma geometri feel-nya.
/// Semua fungsi murni (tanpa Win32) + dites unit.
///
/// Konvensi: `list_top` = tepi atas slot 0 (koordinat konten,
/// tanpa TITLEBAR_H); `pitch` = tinggi satu slot (52 normal /
/// 44 expand antrean, ROW_H playlist); `count` = jumlah baris;
/// `from` = indeks asal baris yang di-drag; `target` = indeks
/// AKHIR (dipakai langsung oleh queue.move_to / move_track).
/// Warna amber outline + garis = token SAND() (pasir Oasis),
/// bukan konstanta baru — di theme gelap (0.949, 0.753, 0.471)
/// = #F2C078, sekeluarga sama kuning/amber video; di theme
/// Pasir terang SAND() lebih gelap (0.725, 0.478, 0.118)
/// supaya tetap kontras di bg terang.
///
/// Posisi drop dari TENGAH baris yang di-drag: target berubah
/// pas tengah baris melewati batas antar slot (baris lebih
/// dari setengah masuk slot berikutnya). Di posisi diam
/// (tengah baris = tengah slotnya sendiri) hasilnya = `from`,
/// jadi baris tidak "pindah sendiri" sebelum digeser.
/// `first` = indeks baris pertama yang geometrinya dipakai
/// (antrean: baris pertama yang tampil; playlist: 0).
pub fn drag_target(center_y: f32, list_top: f32, pitch: f32, first: usize, count: usize) -> usize {
    if count == 0 || pitch <= 0.0 {
        return 0;
    }
    let rel = (center_y - list_top) / pitch;
    let slot = rel.floor() as i32;
    (first as i32 + slot).clamp(0, count.saturating_sub(1) as i32) as usize
}

/// Geser (px, + = turun) baris NON-drag di indeks `index`
/// selama baris `from` di-drag ke `target`: baris di antara
/// asal dan tujuan bergeser SATU pitch membuka celah, yang
/// lain diam. Dipakai sebagai TARGET animasi (nilai kini
/// didekati halus lewat drag_anim_step, bukan dipasang
/// langsung — itu yang bikin "no jumping").
pub fn drag_row_shift(index: usize, from: usize, target: usize, pitch: f32) -> f32 {
    if index == from || from == target {
        return 0.0;
    }
    // Indeks baris ini di daftar "sisa" (tanpa baris drag).
    let r = if index < from { index } else { index - 1 };
    // Slot baris ini sesudah celah dibuka: di depan target
    // tetap, di belakang target mundur satu slot.
    let slot = if r < target { r } else { r + 1 };
    (slot as f32 - index as f32) * pitch
}

/// Y garis putus-putus drop: tepi atas slot tujuan. Di ujung
/// akhir (= atas slot terakhir) garisnya jatuh persis di
/// bawah baris terakhir — sama kayak frame f_014 video.
pub fn drag_drop_line_y(list_top: f32, pitch: f32, target: usize) -> f32 {
    list_top + target as f32 * pitch
}

/// Tepi atas baris terangkat: kursor minus jarak pegang
/// (grab_dy, diukur pas mousedown), dijepit supaya baris
/// tidak kabur keluar daftar — boleh menjorok setengah baris
/// ke atas/bawah (video: baris sempat menimpa header pas
/// ditarik ke paling atas, f_017/f_031).
pub fn drag_lift_top(
    cursor_y: f32,
    grab_dy: f32,
    list_top: f32,
    list_bottom: f32,
    row_h: f32,
) -> f32 {
    (cursor_y - grab_dy).clamp(list_top - row_h * 0.5, list_bottom - row_h * 0.5)
}

/// Satu langkah animasi geser halus: dekati target secara
/// eksponensial (tau ~70ms -> ~140ms ke ~85% jarak, sama
/// kayak "drag row geser 140ms" APK v33). `dt_ms` = waktu
/// sejak langkah sebelumnya (dijepit pemanggil 0..100).
/// Jepret pas kalau sudah < 0,5px supaya animasi berhenti
/// bersih, bukan merayap tanpa henti.
pub fn drag_anim_step(current: f32, target: f32, dt_ms: f32) -> f32 {
    let diff = target - current;
    if diff.abs() < 0.5 {
        return target;
    }
    let dt = dt_ms.clamp(0.0, 100.0);
    let k = 1.0 - (-dt / 70.0).exp();
    current + diff * k
}

/// Tumpang-tindih dropdown List/Card vs pill "Putar semua"
/// di halaman detail (v0.1.50, "ikon preview di atas search
/// bar tidak berfungsi"): dropdown lama ditaruh di
/// right = x+w-PAD-148 (angka 148 HARDCODE, dikira lebar
/// pill "Putar semua"), padahal lebar pill asli =
/// pill_w(true, "Putar semua") yang ikut metrik font.
/// Kalau pill asli > 148, dropdown (didaftar sesudah pill)
/// MENCURI klik "Putar semua"; kalau < 148 ada celah.
/// true = dropdown menimpa pill. Perbaikan di draw_detail/
/// draw_playlist_detail: dropdown ditaruh dari lebar pill
/// ASLI (right = play_all.left - 8), bukan 148.
pub fn detail_dropdown_overlaps_playall(play_all_w: f32) -> bool {
    play_all_w > 148.0
}

/// TANPA SNAP (v0.1.56 fix batch 9, item 6): `strip_snap`,
/// `strip_rest_next`, `strip_rest_prev` + helper
/// `strip_rest_candidates` DIHAPUS — Resona tanpa snap
/// (§23/§27): scroll berhenti di mana jari/chevron/wheel
/// melepasnya, bukan ditarik ke posisi diam. Chevron =
/// scroll +- step dijepit [0, max]; lepas drag = berhenti
/// di situ, tanpa animasi. Tidak ada fling/momentum di
/// jalur drag strip (strip_drag_to set scroll langsung).

/// Peek permanen strip (v0.1.56 fix batch 7, R2-a; batch 8,
/// R2: 48 -> 16; batch 9, item 7: 16 -> 64): lebar kartu
/// berikutnya yang SELALU terpotong kelihatan di tepi kanan
/// strip saat posisi diam. Batch 8 memakai 16 — lantai
/// celah tipis yang di rest ujung (scroll 0/max) cuma
/// menyisakan 16px di belakang pill. Resona terukur
/// (§23/§27): kartu parsial di kedua tepi SELALU
/// substansial ~50-90px — 64px ada di kisaran itu, jadi
/// isyarat geser di ujung pun kebaca, bukan cuma pill.
/// Di posisi diam tengah (scroll bebas, tanpa snap) kartu
/// parsial kiri/kanan ikut posisi scroll apa adanya.
///
/// `strip_card_w(view, cols)` = lebar kartu strip supaya
/// celah peek-nya persis STRIP_PEEK_W: lebar isi efektif
/// = view - PEEK - GAP (PEEK buat kartu berikutnya yang
/// terpotong + satu GAP sebelum kartu itu), lalu dibagi
/// rata per kolom dengan rumus card_w yang sama. Contoh
/// view 800, 4 kolom: (800-64-12-3*12)/4 = 172; 4 kartu
/// menempati 0..724, kartu ke-5 mulai di 736, jadi yang
/// kelihatan di tepi kanan = 800-736 = 64 px persis.
/// Pure.
pub const STRIP_PEEK_W: f32 = 64.0;

pub fn strip_card_w(view: f32, cols: usize) -> f32 {
    let cols = cols.max(1) as f32;
    ((view - STRIP_PEEK_W - 12.0 - (cols - 1.0) * 12.0) / cols).max(0.0)
}

/// Durasi animasi slide strip (ms): pill chevron.
/// v0.1.56 fix batch 7 (R3-a): 300 -> 600 — 300ms terlalu
/// singkat buat mata membaca singkap (chevron lama melompat
/// ~4 kartu dalam 300ms); 600ms + easeInOutCubic bikin satu
/// kartu masuk dari celah sempat terbaca. v0.1.56 fix batch 9
/// (item 5): 600 -> 1400 — Resona terukur ~1,4 dtk/kartu
/// (§23/§27), gerak pelan; 1400/600 = 2,33x. Wheel pakai
/// durasi sendiri yang lebih pendek (STRIP_WHEEL_ANIM_MS),
/// dijaga proporsional yang sama.
pub const STRIP_ANIM_MS: u128 = 1400;

/// Durasi animasi wheel strip per notch (ms, v0.1.56 fix
/// batch 7, R3-d): wheel dulu lompat instan 0ms; sekarang
/// tiap notch dianimasikan 300ms (retarget kalau notch baru
/// datang sebelum animasi lama selesai). v0.1.56 fix batch 9
/// (item 5): 300 -> 700 — proporsional dengan STRIP_ANIM_MS
/// (1400/600 = 2,33x; 300*2,33 = 700).
pub const STRIP_WHEEL_ANIM_MS: u128 = 700;

/// Posisi DIAM strip (batch 14, port Space): setengah
/// langkah (step/2) — kartu parsial substansial di KEDUA
/// tepi viewport, bukan kartu penuh di tepi kiri. Patokan
/// Space (inspect 3b77ba84): scrollLeft = step/2. Video
/// referensi Quick picks Mr Wan (02:16 WIB) sama: kartu
/// tepi tampil sebagian terpotong lurus di kedua sisi.
/// Dijepit [0, max]: strip pendek (max < step/2) diam di
/// ujung (max); strip yang muat semua (max 0) diam di 0.
pub fn strip_rest_scroll(step: f32, max: f32) -> f32 {
    (step / 2.0).clamp(0.0, max.max(0.0))
}

/// Posisi animasi strip (v0.1.50): easeInOutCubic
/// (v0.1.56 fix batch 7: dulu easeOutCubic — lihat R3-b di
/// atas). t = elapsed/dur dijepit 0..1. Selesai persis
/// di `to` (t=1 -> 1,0). Bukan lompatan, bukan linear.
/// v0.1.56 fix batch 7 (R3-b): easeOutCubic -> easeInOutCubic
/// — easeOut lama menyelesaikan 70% jarak dalam 100ms
/// pertama (mata cuma melihat lompatan); easeInOut menempuh
/// 50% jarak di ~50% waktu, jadi kartu tepi sempat tinggal
/// di zona singkap dan gerakannya terbaca.
pub fn strip_anim_pos(from: f32, to: f32, elapsed_ms: u128, dur_ms: u128) -> f32 {
    if dur_ms == 0 || elapsed_ms >= dur_ms {
        return to;
    }
    let t = elapsed_ms as f32 / dur_ms as f32;
    let e = if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    };
    from + (to - from) * e
}

/// Animasi ikon Lucide (v0.1.56 fix batch 11 W2, Mr Wan
/// 2026-12-18 18:42 WIB: "jadiin icon-iconnya itu animated
/// lucide dong.."). Fungsi MURNI di sini — progress dari t,
/// nilai eased, interpolasi morph — supaya bisa dites unit
/// tanpa window/Direct2D. State + pemicu hidup di App
/// (src/app/mod.rs + actions.rs), gambar di draw.rs.
///
/// Aturan: animasi HARUS KELIHATAN (bukan halus tak kasat
/// mata — pelajaran Space), dan HANYA pada perubahan state /
/// interaksi nyata: play<->pause, like, ganti mode putar,
/// nav jadi aktif. Tanpa looping, tanpa animasi ikon yang
/// tidak punya state. Durasi ikut token motion Emil (<300ms).
/// Reduced motion (Windows SPI_GETCLIENTAREAANIMATION,
/// App.reduced_motion) = animasi dimatikan di pemicu, bukan
/// di sini — helper ini tidak tahu soal itu.

/// Durasi animasi ikon (ms): play morph 250, heart pop 300,
/// mode flip 220, nav pop 250.
pub const ICON_ANIM_PLAY_MS: u128 = 250;
pub const ICON_ANIM_HEART_MS: u128 = 300;
pub const ICON_ANIM_MODE_MS: u128 = 220;
pub const ICON_ANIM_NAV_MS: u128 = 250;

/// Progress animasi 0..1 dari elapsed/durasi (dijepit).
/// dur 0 = langsung selesai (1,0).
pub fn icon_anim_t(elapsed_ms: u128, dur_ms: u128) -> f32 {
    if dur_ms == 0 || elapsed_ms >= dur_ms {
        return 1.0;
    }
    elapsed_ms as f32 / dur_ms as f32
}

/// easeInOutCubic murni — kurva yang sama dengan
/// strip_anim_pos (v0.1.50): 50% jarak di ~50% waktu, jadi
/// gerakannya terbaca, bukan lompatan di 100ms pertama.
/// Sengaja tidak dipakai ulang dari strip_anim_pos supaya
/// fungsi strip yang sudah terbukti tidak disentuh.
pub fn ease_in_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// Morph play <-> pause (mask Lucide SOLID verbatim —
///
/// CATATAN JUJUR: mask ikon di sini RASTER 96x96
/// (assets/icons/*.alpha), bukan path vektor — interpolasi
/// vertex path Lucide tidak mungkin tanpa membawa data path
/// ke biner. Morph = crossfade + jepit horizontal (squeeze)
/// dari DUA mask asli: ikon lama menyempit + memudar,
/// ikon baru melebar + muncul. Di tengah (t=0,5) keduanya
/// setengah alpha + lebar 0,6 — terbaca sebagai perubahan
/// bentuk, bukan ganti gambar mendadak.
/// Kembalian: (alpha_dari, alpha_ke, scale_x_dari, scale_x_ke).
pub fn icon_morph(t: f32) -> (f32, f32, f32, f32) {
    let e = ease_in_out_cubic(t);
    (1.0 - e, e, 1.0 - 0.8 * e, 0.2 + 0.8 * e)
}

/// Pop scale hati / nav aktif: 1 -> 1+peak -> 1 (sinus,
/// puncak TEPAT di tengah). `show_to` = sudah lewat tengah
/// (t>=0,5) — di titik puncak itulah glyph bertukar
/// (outline -> fill, atau ikon nav baru), jadi pergantian
/// tidak kelihatan sebagai kedip, melainkan sebagai puncak
/// pop. Kembalian: (scale, show_to).
pub fn icon_pop(t: f32, peak: f32) -> (f32, bool) {
    let t = t.clamp(0.0, 1.0);
    (1.0 + peak * (std::f32::consts::PI * t).sin(), t >= 0.5)
}

/// Flip tombol mode putar: skala seragam menciut ke 0,55
/// di tengah lalu membesar lagi; ikon bertukar di tengah
/// (show_to). Beda dari pop (yang MEMBESAR dulu): flip =
/// mengecil dulu, jadi mata membedakan ganti mode dari
/// pop hati/nav. Kembalian: (scale, show_to).
pub fn icon_flip(t: f32) -> (f32, bool) {
    let t = t.clamp(0.0, 1.0);
    (1.0 - 0.45 * (std::f32::consts::PI * t).sin(), t >= 0.5)
}

/// Flip tombol mode putar VERSI SPACE (fix16, keyframe
/// iaFlip .22s verbatim): putar -360 derajat (tengah -200)
/// + membesar 1,45 di tengah, ikon bertukar di tengah.
/// Kembalian: (scale, rot_deg, show_to). Menggantikan
/// icon_flip di tombol mode — flip lama (menciut 0,55 tanpa
/// putar) bukan keyframe Space; icon_flip dipertahankan
/// buat kompatibilitas tes lama.
pub fn icon_flip2(t: f32) -> (f32, f32, bool) {
    let t = t.clamp(0.0, 1.0);
    let rot = hover_keyframes(&[0.0, 0.5, 1.0], &[0.0, -200.0, -360.0], t, false);
    let scale = hover_keyframes(&[0.0, 0.5, 1.0], &[1.0, 1.45, 1.0], t, false);
    (scale, rot, t >= 0.5)
}

/// Durasi animasi klik player (ms, keyframe Space):
/// slide prev/next .5s (iaSlideR/L), volume pop .55s
/// (iaVol/iaPop), spin settings .65s (iaSpin).
pub const ICON_ANIM_SLIDE_MS: u128 = 500;
pub const ICON_ANIM_VOL_MS: u128 = 550;
pub const ICON_ANIM_SPIN_MS: u128 = 650;

/// Geser prev/next pas diklik (fix16, keyframe Space
/// iaSlideR/L .5s verbatim): 0% diam, 35% geser 7px ke arah
/// gerak + scale 1,3, 65% balik 3px ke arah lawan, 100%
/// diam. `right` = tombol Next (geser kanan); Prev = kiri.
/// Kembalian: (dx_px, scale).
pub fn icon_slide(t: f32, right: bool) -> (f32, f32) {
    let t = t.clamp(0.0, 1.0);
    let dir = if right { 1.0 } else { -1.0 };
    let dx = hover_keyframes(&[0.0, 0.35, 0.65, 1.0], &[0.0, 7.0, -3.0, 0.0], t, false) * dir;
    let scale = hover_keyframes(&[0.0, 0.35, 0.65, 1.0], &[1.0, 1.3, 1.0, 1.0], t, false);
    (dx, scale)
}

/// Cincin (ring) klik ikon player (fix16, keyframe Space
/// iaRing verbatim): lingkaran border membesar 0,35 -> 2x
/// sambil memudar 0,95 -> 0. `t` = progress 0..1 dari
/// durasi cincin itu (hati .3s, flip .22s, play/pause .25s).
/// Kembalian: (scale, opacity).
pub fn icon_ring(t: f32) -> (f32, f32) {
    let t = t.clamp(0.0, 1.0);
    (0.35 + 1.65 * t, 0.95 * (1.0 - t))
}

/// Putar gear Settings pas diklik (fix16, keyframe Space
/// iaSpin .65s verbatim): 0% rot 0 scale 1, 55% rot 250
/// scale 1,3, 100% rot 360 scale 1.
/// Kembalian: (rot_deg, scale).
pub fn icon_spin(t: f32) -> (f32, f32) {
    let t = t.clamp(0.0, 1.0);
    let rot = hover_keyframes(&[0.0, 0.55, 1.0], &[0.0, 250.0, 360.0], t, false);
    let scale = hover_keyframes(&[0.0, 0.55, 1.0], &[1.0, 1.3, 1.0], t, false);
    (rot, scale)
}

/// Pop tombol volume pas diklik (fix16, keyframe Space
/// iaPop .55s verbatim — dipakai iaVol buat ikon volume):
/// 0% scale 1, 35% scale 1,5 rot -10, 65% scale 0,85
/// rot 5, 100% scale 1. Gelombang per-anak speaker Space
/// (iaWave di path ke-2/3) TIDAK portabel ke mask raster —
/// pop seluruh ikon adalah pendekatannya (dicatat jujur).
/// Kembalian: (scale, rot_deg).
pub fn icon_vol_pop(t: f32) -> (f32, f32) {
    let t = t.clamp(0.0, 1.0);
    let scale = hover_keyframes(&[0.0, 0.35, 0.65, 1.0], &[1.0, 1.5, 0.85, 1.0], t, false);
    let rot = hover_keyframes(&[0.0, 0.35, 0.65, 1.0], &[0.0, -10.0, 5.0, 0.0], t, false);
    (scale, rot)
}

/// Warna hero dari cover, ALGORITMA SPACE VERBATIM (fix16,
/// inspect a53cd71f, fungsi coverRGB index.html oasis-ui):
/// rata-rata ARITMETIK R/G/B seluruh piksel cover yang
/// sudah di-downscale ke 24x24; lalu luminance Rec.709
/// lum = 0.2126R + 0.7152G + 0.0722B; bila lum > 92, kalikan
/// ketiga kanal dengan k = 92/lum (hue dipertahankan);
/// bulatkan (Math.round). Bukan warna dominan, bukan
/// k-means, tanpa ubah saturasi/HSL. JANGAN dicampur
/// dengan notifRGB (saturasi x1.32, lum 52-102) atau
/// --apk-cc — itu fungsi BERBEDA.
/// Masukan = rata-rata kanal 0..255 (dihitung Cover::
/// cover_rgb dari piksel cover); keluaran = (r, g, b) 0..255.
pub const HERO_FALLBACK_RGB: (u8, u8, u8) = (102, 86, 85);
pub fn hero_cover_rgb(r: f64, g: f64, b: f64) -> (u8, u8, u8) {
    let (mut r, mut g, mut b) = (r, g, b);
    let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    if lum > 92.0 {
        let k = 92.0 / lum;
        r *= k;
        g *= k;
        b *= k;
    }
    (
        r.round().clamp(0.0, 255.0) as u8,
        g.round().clamp(0.0, 255.0) as u8,
        b.round().clamp(0.0, 255.0) as u8,
    )
}

/// fix17 — urutan antrean cover BESAR Home (fetch_home_thumbs):
/// hero (5 lagu pertama) WAJIB di depan playlist. Akar bug
/// lama: kartu playlist (49) dimasukkan dulu, hero di
/// belakang, lalu fetch_thumb_urls memotong `.take(24)` —
/// cover besar hero TIDAK PERNAH diminta (hero cuma dapat
/// thumb kecil 160 dari fetch_thumbs_for). Daftar ini yang
/// dipotong take(24); hero di depan = hero selalu kebagian.
/// Masukan: (key, url_sized_544) hero + playlist.
pub fn home_big_thumb_order(
    hero: Vec<(String, String)>,
    playlists: Vec<(String, String)>,
) -> Vec<(String, String)> {
    let mut out = hero;
    out.extend(playlists);
    out
}

/// fix17 — jeda coba-ulang cover yang gagal dimuat (detik).
/// Draw hero/strip minta cover tiap frame pas kosong; tanpa
/// jeda, satu cover yang gagal (offline/403/timeout) =
/// spawn thread baru TIAP frame. 10 dtk: cukup buat jaringan
/// pulih, tidak bikin banjir thread (maks ~1 thread per kunci
/// per 10 dtk). Sukses fetch menghapus jadwalnya, jadi
/// eviksi cache boleh fetch ulang langsung.
pub const THUMB_RETRY_SECS: u64 = 10;

/// fix17 — bolehkan kunci cover dicoba lagi sekarang?
/// `last_try` = kapan terakhir dicoba (None = belum pernah).
/// Murni (waktu disuntik) supaya bisa dites unit.
pub fn thumb_retry_due(last_try: Option<std::time::Instant>, now: std::time::Instant) -> bool {
    match last_try {
        None => true,
        Some(t) => now.duration_since(t).as_secs() >= THUMB_RETRY_SECS,
    }
}

/// fix17 — status HTTP yang berarti "cover memang tidak ada",
/// BUKAN gangguan jaringan sesaat: 404/410 = URL-nya mati
/// (lagu/playlist dihapus, pola ukuran salah) — jangan
/// dihantam ulang tiap 10 dtk, matikan buat sesi ini
/// (thumb_dead, pola artist_thumb_dead). 403/429/5xx =
/// transient (bot-wall/rate-limit/server) — tetap retry
/// 10 dtk, karena pulih sendiri pas jaringan/Google pulih.
/// Murni supaya bisa dites unit.
pub fn thumb_http_not_found(status: u16) -> bool {
    matches!(status, 404 | 410)
}

/// Hover micro-animation ikon Lucide (batch 13 W2, definisi
/// diterjemahkan dari lucide-animated, MIT — lihat
/// docs/batch56-fix13/ICON-INVESTIGATION.md; angka disalin
/// verbatim dari dokumen W1, bukan dari kode situs).
/// Fungsi MURNI di sini — progress dari elapsed, nilai
/// transform — supaya bisa dites unit tanpa window/Direct2D.
/// State (kapan mouse masuk, instans tombol mana) hidup di
/// App (src/app/mod.rs + actions.rs), gambar di draw.rs
/// (icon_hover_at -> icon_at_rot).
///
/// Dua keluarga, persis pola situs:
/// - KEYFRAME: jalan SEKALI selama durasi situs lalu kembali
///   identitas (play, heart, search, 4x chevron, moon,
///   folder-open, check, arrow-left/right + log-in/log-out
///   adaptasi). Mouse masih di atas sesudah selesai = diam
///   (situs tidak loop, kecuali heart repeat 2 = 3 putaran).
/// - SPRING: menuju target lalu TAHAN selama hover
///   (settings 180, plus 180, compass 360, maximize scale
///   1,08, download y+2 adaptasi). Keluar hover = kembali
///   normal SEKETIKA (snap — penyederhanaan jujur: situs
///   menganimasikan balik ke normal lewat spring yang sama,
///   Oasis belum punya animasi "leave"; snap tidak kelihatan
///   buat rotate 180/360 karena glyph-nya simetris, dan buat
///   translate cuma 2px).
/// Satuan geser = px ABSOLUT verbatim dari dokumen W1
/// (situs size 28); TIDAK di-skala ke ukuran ikon Oasis.
/// Skala animasi (sx/sy) diterapkan TERHADAP pusat bbox
/// (sama kayak icon_at batch 11).
/// Reduced motion = gerbang di App (icon_anim_enabled),
/// bukan di sini — helper ini tidak tahu soal itu.

/// Transform hover satu frame: geser (px), putar (derajat,
/// searah jarum jam, terhadap pusat bbox), skala seragam,
/// opacity. Identitas = (0, 0, 0, 1, 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoverXform {
    pub dx: f32,
    pub dy: f32,
    pub rot_deg: f32,
    pub scale: f32,
    pub opacity: f32,
}

impl HoverXform {
    pub const IDENTITY: HoverXform = HoverXform {
        dx: 0.0,
        dy: 0.0,
        rot_deg: 0.0,
        scale: 1.0,
        opacity: 1.0,
    };

    pub fn is_identity(&self) -> bool {
        *self == HoverXform::IDENTITY
    }
}

/// Interpolasi linear antar keyframe `values` pada `times`
/// (0..1, naik, panjang sama). `t` dijepit 0..1.
/// `ease_in_out` = tiap segmen dilewatkan easeInOutCubic
/// (dipakai kalau situs menyebut ease "easeInOut": moon,
/// folder-open); kalau tidak, linear — dokumen W1 tidak
/// menyebut easing buat keyframe lain, jadi linear adalah
/// asumsi yang didokumentasikan, bukan karangan situs.
fn hover_keyframes(times: &[f32], values: &[f32], t: f32, ease_in_out: bool) -> f32 {
    debug_assert_eq!(times.len(), values.len());
    debug_assert!(times.len() >= 2);
    let t = t.clamp(0.0, 1.0);
    if t <= times[0] {
        return values[0];
    }
    for i in 1..times.len() {
        if t <= times[i] {
            let span = (times[i] - times[i - 1]).max(f32::EPSILON);
            let mut u = (t - times[i - 1]) / span;
            if ease_in_out {
                u = ease_in_out_cubic(u);
            }
            return values[i - 1] + (values[i] - values[i - 1]) * u;
        }
    }
    *values.last().unwrap()
}

/// Pegas underdamped analitik 0 -> 1 (solusi eksak, bukan
/// integrasi numerik — deterministik, bisa dites unit).
/// x(t) = 1 - e^(-zw t) * (cos(wd t) + z/sqrt(1-z^2) *
/// sin(wd t)), w = sqrt(k/m), z = c / (2 sqrt(k m)).
/// Overshoot ikut z (makin kecil z, makin jauh lewat
/// target lalu balik — itu perilaku spring situs, bukan
/// bug). z >= 1 (overdamped/kritis) = fallback
/// 1 - e^(-w t) (tanpa overshoot).
pub fn hover_spring(t_sec: f32, stiffness: f32, damping: f32, mass: f32) -> f32 {
    let t_sec = t_sec.max(0.0);
    let k = stiffness.max(0.0);
    let m = mass.max(0.0001);
    let c = damping.max(0.0);
    let w = (k / m).sqrt();
    if w <= 0.0 {
        return 1.0;
    }
    let z = c / (2.0 * (k * m).sqrt());
    if z >= 1.0 {
        return 1.0 - (-w * t_sec).exp();
    }
    let wd = w * (1.0 - z * z).sqrt();
    let env = (-z * w * t_sec).exp();
    let osc = (wd * t_sec).cos() + (z / (1.0 - z * z).sqrt()) * (wd * t_sec).sin();
    1.0 - env * osc
}

/// Waktu (ms) sampai pegas menetap dalam 1% dari target:
/// amplop e^(-zw t) = 0,01 -> t = ln(100) / (z w).
/// Dijepit [100, 3000] ms. Ini durasi animasi hover buat
/// ikon spring (settings 921, plus 614, compass 614,
/// maximize 368, download 921 — dihitung, bukan ditebak).
pub fn hover_spring_settle_ms(stiffness: f32, damping: f32, mass: f32) -> u128 {
    let k = stiffness.max(0.0);
    let m = mass.max(0.0001);
    let c = damping.max(0.0);
    let w = (k / m).sqrt();
    if w <= 0.0 {
        return 100;
    }
    let z = c / (2.0 * (k * m).sqrt());
    if z <= 0.0 {
        return 3000;
    }
    let ms = (100.0f32.ln() / (z * w) * 1000.0).round() as u128;
    ms.clamp(100, 3000)
}

/// Durasi animasi hover (ms) buat satu ikon; None = tidak
/// ada definisi hover (ikon diam / pertahankan batch 11).
/// Keyframe = durasi situs. Spring = waktu menetap.
/// Heart = 450ms x 3 putaran (repeat 2 Motion = 2x ulang
/// sesudah putaran pertama).
pub fn icon_hover_duration_ms(name: &str) -> Option<u128> {
    match name {
        "play" => Some(500),
        "heart" => Some(450 * 3),
        "settings" => Some(hover_spring_settle_ms(50.0, 10.0, 1.0)),
        "search" => Some(1000),
        "chevron-down" | "chevron-up" | "chevron-left" | "chevron-right" => Some(500),
        "plus" => Some(hover_spring_settle_ms(100.0, 15.0, 1.0)),
        "moon" => Some(1200),
        "folder-open" => Some(600),
        "compass" => Some(hover_spring_settle_ms(120.0, 15.0, 1.0)),
        "check" => Some(400),
        "download" => Some(hover_spring_settle_ms(200.0, 10.0, 1.0)),
        "arrow-left" | "arrow-right" | "log-in" | "log-out" => Some(400),
        "maximize" => Some(hover_spring_settle_ms(250.0, 25.0, 1.0)),
        _ => None,
    }
}

/// Ikon yang animasi hover-nya bertipe SPRING (menuju
/// target + tahan selama hovered): settings, plus,
/// compass, download, maximize. Keyframe (play, heart,
/// search, chevron, moon, folder-open, check, arrow,
/// log-in/out) jalan sekali lalu selesai.
fn is_spring_hover(name: &str) -> bool {
    matches!(
        name,
        "settings" | "plus" | "compass" | "download" | "maximize"
    )
}
/// Transform hover pada `elapsed_ms` sesudah mouse masuk.
/// `hovered` = mouse MASIH di atas tombol.
/// Keyframe: jalan sekali lalu None (identitas).
/// Spring: menuju target + TAHAN (Some(target)) selama
/// hovered; kalau sudah tidak hovered = None.
/// None = tidak ada animasi (identitas / bukan ikon
/// beranimasi / animasi keyframe sudah selesai).
///
/// Angka per ikon (verbatim dokumen W1 — situs size 28,
/// px absolut):
/// - play: x [0,-1,2,0], rot [0,-10,0,0], 500ms,
///   times [0,0.2,0.5,1].
/// - heart: scale [1,1.08,1], 450ms, repeat 2 (3 putaran).
/// - settings: rot 180 spring (stiffness 50, damping 10).
/// - search: x [0,0,-3,0], y [0,-4,0,0], 1000ms
///   (bounce 0.3 situs TIDAK terwakili — celah, lihat laporan).
/// - chevron-*: [0,+/-2,0] 500ms, times [0,0.4,1].
/// - plus: rot 180 spring (100, 15).
/// - moon: rot [0,-10,10,-5,5,0], 1200ms, easeInOut.
/// - folder-open: rot [0,-8,6,-4,0], 600ms, easeInOut.
/// - compass: rot 360 spring (120, 15) — lingkaran luar
///   simetris putar, jadi whole-mask praktis identik.
/// - check (SEBAGIAN): scale [0.5,1] + opacity [0,1],
///   400ms; bagian draw pathLength situs tidak bisa.
/// - download (ADAPTASI): y +2 spring (200, 10, mass 1);
///   baki ikut turun — tidak sama persis dengan situs.
/// - arrow-left (ADAPTASI): x [0,3,0], 400ms; batang
///   tidak memendek kayak morph situs.
/// - arrow-right (ADAPTASI): x [0,-3,0], 400ms (cermin).
/// - log-in (ADAPTASI, situs "login"): x [0,3,0], 400ms;
///   pintu ikut geser.
/// - log-out (ADAPTASI, situs "logout"): x [0,-3,0], 400ms.
/// - maximize (ADAPTASI): scale 1,08 spring (250, 25)
///   ganti empat sudut menyebar.
/// Hover UMUM Space (keputusan koordinator batch 14, ikut
/// Space asli — iaHover): SEMUA ikon lain yang tidak punya
/// definisi khusus situs lucide-animated.com dapat scale
/// 1.28 + rotate -8° selama hover, dan scale 0.8 saat
/// ditekan. Ini menjawab keluhan Mr Wan "cuma gear yang
/// gerak". Pengecualian: grip-vertical (gagang drag —
/// animasi hover mengganggu affordance drag, tetap diam).
/// Ikon dengan definisi khusus (play, heart, settings,
/// dst) tetap pakai definisinya, bukan yang umum ini.
/// Scale tekan 0.8 BELUM terpasang: draw tidak punya
/// sinyal "tombol sedang ditekan" (cuma posisi mouse) —
/// dicatat di laporan, bukan dikarang.
pub fn is_generic_hover(name: &str) -> bool {
    !matches!(
        name,
        "play"
            | "heart"
            | "settings"
            | "search"
            | "chevron-down"
            | "chevron-up"
            | "chevron-left"
            | "chevron-right"
            | "plus"
            | "moon"
            | "folder-open"
            | "compass"
            | "check"
            | "download"
            | "arrow-left"
            | "arrow-right"
            | "log-in"
            | "log-out"
            | "maximize"
            | "grip-vertical"
    )
}

/// Warna outline amber drag antrean/playlist persis Space
/// (#F5B301) — bukan SAND() pasir (#F2C078). Dipakai
/// drag_outline + dashed_line di draw.rs.
pub const DRAG_AMBER: (f32, f32, f32) = (0.961, 0.702, 0.004);

/// Lebar rail TERBUKA persis Space (batch 14): 192px kalau
/// lebar window > 1240px, 176px kalau <= 1240px.
pub fn rail_open_w(w: f32) -> f32 {
    if w > 1240.0 {
        192.0
    } else {
        176.0
    }
}

pub fn icon_hover_xform(name: &str, elapsed_ms: u128, hovered: bool) -> Option<HoverXform> {
    // Hover umum Space: ikon tanpa definisi khusus tetap
    // membesar + miring selama hover (bukan None lagi).
    let dur = match icon_hover_duration_ms(name) {
        Some(d) => d,
        None => {
            if hovered && is_generic_hover(name) {
                let mut xf = HoverXform::IDENTITY;
                xf.scale = 1.28;
                xf.rot_deg = -8.0;
                return Some(xf);
            }
            return None;
        }
    };
    if elapsed_ms >= dur as u128 && !is_spring_hover(name) {
        return None;
    }
    if !hovered && is_spring_hover(name) {
        return None;
    }
    let t = elapsed_ms as f32 / dur as f32;
    let mut xf = HoverXform::IDENTITY;
    match name {
        "play" => {
            let times = [0.0, 0.2, 0.5, 1.0];
            xf.dx = hover_keyframes(&times, &[0.0, -1.0, 2.0, 0.0], t, false);
            xf.rot_deg = hover_keyframes(&times, &[0.0, -10.0, 0.0, 0.0], t, false);
        }
        "heart" => {
            // 3 putaran x 450ms; tiap putaran scale [1,1.08,1].
            let cycle = (elapsed_ms % 450) as f32 / 450.0;
            xf.scale = hover_keyframes(&[0.0, 0.5, 1.0], &[1.0, 1.08, 1.0], cycle, false);
        }
        "settings" => {
            xf.rot_deg = 180.0 * hover_spring(elapsed_ms as f32 / 1000.0, 50.0, 10.0, 1.0);
        }
        "search" => {
            let times = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];
            xf.dx = hover_keyframes(&times, &[0.0, 0.0, -3.0, 0.0], t, false);
            xf.dy = hover_keyframes(&times, &[0.0, -4.0, 0.0, 0.0], t, false);
        }
        "chevron-down" => {
            xf.dy = hover_keyframes(&[0.0, 0.4, 1.0], &[0.0, 2.0, 0.0], t, false);
        }
        "chevron-up" => {
            xf.dy = hover_keyframes(&[0.0, 0.4, 1.0], &[0.0, -2.0, 0.0], t, false);
        }
        "chevron-left" => {
            xf.dx = hover_keyframes(&[0.0, 0.4, 1.0], &[0.0, -2.0, 0.0], t, false);
        }
        "chevron-right" => {
            xf.dx = hover_keyframes(&[0.0, 0.4, 1.0], &[0.0, 2.0, 0.0], t, false);
        }
        "plus" => {
            xf.rot_deg = 180.0 * hover_spring(elapsed_ms as f32 / 1000.0, 100.0, 15.0, 1.0);
        }
        "moon" => {
            let times = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0];
            xf.rot_deg = hover_keyframes(&times, &[0.0, -10.0, 10.0, -5.0, 5.0, 0.0], t, true);
        }
        "folder-open" => {
            let times = [0.0, 0.25, 0.5, 0.75, 1.0];
            xf.rot_deg = hover_keyframes(&times, &[0.0, -8.0, 6.0, -4.0, 0.0], t, true);
        }
        "compass" => {
            xf.rot_deg = 360.0 * hover_spring(elapsed_ms as f32 / 1000.0, 120.0, 15.0, 1.0);
        }
        "check" => {
            let e = ease_in_out_cubic(t);
            xf.scale = 0.5 + 0.5 * e;
            xf.opacity = e;
        }
        "download" => {
            xf.dy = 2.0 * hover_spring(elapsed_ms as f32 / 1000.0, 200.0, 10.0, 1.0);
        }
        "arrow-left" => {
            xf.dx = hover_keyframes(&[0.0, 0.5, 1.0], &[0.0, 3.0, 0.0], t, false);
        }
        "arrow-right" => {
            xf.dx = hover_keyframes(&[0.0, 0.5, 1.0], &[0.0, -3.0, 0.0], t, false);
        }
        "log-in" => {
            xf.dx = hover_keyframes(&[0.0, 0.5, 1.0], &[0.0, 3.0, 0.0], t, false);
        }
        "log-out" => {
            xf.dx = hover_keyframes(&[0.0, 0.5, 1.0], &[0.0, -3.0, 0.0], t, false);
        }
        "maximize" => {
            xf.scale = 1.0 + 0.08 * hover_spring(elapsed_ms as f32 / 1000.0, 250.0, 25.0, 1.0);
        }
        _ => return None,
    }
    if xf.is_identity() {
        return None;
    }
    Some(xf)
}

/// Efek peel kartu strip ala APK (v0.1.50, revealRow APK
/// v6/v7: kartu masuk melebar dari celah, keluar menyempit,
/// tengah penuh, tinggi/gap tetap; cover terpotong wadah
/// jadi TERUNGKAP, bukan gepeng/scale).
/// Kembalian: (lebar kartu yang kelihatan di viewport,
/// alpha kartu). v0.1.56 fix batch 9 (§27: "alignnya ttp
/// tengah", terukur dari video Resona): alpha tepi DIHAPUS
/// — kartu tepi terang penuh (1,0), tanpa meredup; yang
/// berubah cuma LEBAR KELIHATAN (irisan dengan viewport).
/// Penuh di dalam = (card_w, 1,0); sebagian di tepi =
/// menyempit, alpha tetap 1,0; di luar = (0, 1,0) ->
/// pemanggil skip gambar.
pub fn strip_card_reveal(
    card_left: f32,
    card_w: f32,
    view_left: f32,
    view_right: f32,
) -> (f32, f32) {
    let vis = (card_left + card_w).min(view_right) - card_left.max(view_left);
    let vis = vis.clamp(0.0, card_w);
    (vis, 1.0)
}

/// Geometri peel NYINGKAP kartu kotak (v0.1.56 fix batch 4,
/// spek §10 + APK v6/v7 + video referensi frame demi frame):
/// kartu masuk MELEBAR dari celah di tepi, keluar MENYEMPIT
/// jadi celah, tengah penuh — yang berubah cuma LEBAR
/// KELIHATAN (irisan dengan viewport, dipotong clip strip),
/// TINGGI/GAP TETAP. Cover CENTER_CROP ke rect kelihatan
/// (v0.1.56 fix batch 9, spek §27 — terukur template-match
/// dari video Resona): cover digambar SELEBAR kartu penuh,
/// TENGAHNYA di tengah rect kelihatan (vis_center), lalu
/// terpotong clip kartu/strip — subjek tetap di tengah
/// celah, bukan nempel ke kartu. Tanpa parallax (dihapus
/// batch 9: cover Resona nempel 1:1 ke kartu, tanpa geser
/// beda laju pas drag), tanpa scale/gepeng.
/// Beda dari ScrollCraft 0.1.54 (skala seragam 0,82 + turun
/// 12px di tepi — itu mengecilkan TINGGI juga, drifting
/// dari video: kartu tepi tingginya sama persis, cuma
/// lebarnya terpotong viewport). ScrollCraft TETAP dipakai
/// strip avatar lingkaran (diameter mengecil, APK v24) +
/// album artis (di luar cakupan batch ini).
/// Kembalian: (rect kartu, rect cover, lebar kelihatan px,
/// alpha — selalu 1,0 sejak batch 9). Rect kartu = rect
/// layout penuh — TIDAK di-scale, TIDAK turun. `vis` = 0
/// kalau kartu di luar viewport (pemanggil skip gambar).
/// Kartu utuh: cover == rect kartu (identik perilaku lama).
/// Pure.
pub fn peel_rects(
    card_left: f32,
    card_top: f32,
    card_w: f32,
    view_left: f32,
    view_right: f32,
) -> ((f32, f32, f32, f32), (f32, f32, f32, f32), f32, f32) {
    let (vis, alpha) = strip_card_reveal(card_left, card_w, view_left, view_right);
    let vis_left = card_left.max(view_left);
    let vis_right = (card_left + card_w).min(view_right);
    let vis_center = (vis_left + vis_right) / 2.0;
    (
        (card_left, card_top, card_left + card_w, card_top + card_w),
        (
            vis_center - card_w / 2.0,
            card_top,
            vis_center + card_w / 2.0,
            card_top + card_w,
        ),
        vis,
        alpha,
    )
}

/// Rect label (judul + artis) kartu lagu strip peel, di dalam
/// rect kartu: judul 12px dari tepi, 56..32px dari bawah;
/// artis 32..12px dari bawah. Dipakai draw_song_strip +
/// strip playlist — label TIDAK BOLEH keluar dari kartu yang
/// menyempit (DrawText CLIP memotong ke rect ini). Pure.
pub fn peel_label_rects(
    card: (f32, f32, f32, f32),
) -> ((f32, f32, f32, f32), (f32, f32, f32, f32)) {
    (
        (card.0 + 12.0, card.3 - 56.0, card.2 - 12.0, card.3 - 32.0),
        (card.0 + 12.0, card.3 - 32.0, card.2 - 12.0, card.3 - 12.0),
    )
}

/// ScrollCraft (v0.1.54, Mr Wan 04:28 WIB: "belum ada
/// scroll effect cuy, sliding card-card lagu nya pake
/// scrollcraft"): efek scroll ala APK buat strip lagu —
/// kartu MENGECIL + TURUN + MEREDUP berdasarkan JARAK
/// pusat kartu dari tengah viewport, bukan cuma kartu
/// yang terpotong tepi. AKAR SEBENARNYA kenapa 0.1.52
/// tidak kelihatan: strip_card_reveal mengembalikan
/// LEBAR px yang kelihatan (0..card_w), bukan fraksi
/// 0..1 — tapi 5 call site mengoper nilai itu sebagai
/// `frac` ke strip_edge_scale, yang menjepit ke 1,0
/// begitu kartu kelihatan >= 1px: skala SELALU 1,0,
/// dy SELALU 0. Tes unit lolos karena manggil fungsi
/// langsung pakai 0..1, bukan lewat wiring call site.
/// ScrollCraft memperbaikinya di dua lapis: (1) frac
/// dihitung beneran vis/card_w di call site, (2) skala
/// dari jarak pusat (zona datar tengah 55% penuh, tepi
/// 0,82 + turun 12px + redup x0,65) — pas drag SEMUA
/// kartu berubah terus-menerus = efek KELIHATAN nyata.
/// `frac` tetap dari strip_card_reveal (kartu yang
/// keluar viewport tetap memudar). Kembalian: (skala,
/// turun_px, alpha). Dipakai strip lagu/playlist/
/// kategori/album/artis Home — kartu digambar mengecil
/// ke tengahnya, hit tetap selebar kartu penuh (target
/// sentuh utuh).
pub fn scrollcraft(card_cx: f32, view_left: f32, view_right: f32, frac: f32) -> (f32, f32, f32) {
    let mid = (view_left + view_right) / 2.0;
    let half = ((view_right - view_left) / 2.0).max(1.0);
    let d = ((card_cx - mid).abs() / half).clamp(0.0, 1.0);
    // Zona datar tengah 55%: kartu tengah tetap penuh;
    // di luar itu turun linear sampai tepi (t=1).
    let t = ((d - 0.55) / 0.45).clamp(0.0, 1.0);
    let scale = 1.0 - 0.18 * t;
    let dy = 12.0 * t;
    let f = frac.clamp(0.0, 1.0);
    let alpha = (0.45 + 0.55 * f) * (1.0 - 0.35 * t);
    (scale, dy, alpha)
}

/// Urutkan artis berdasarkan skor dengar (v0.1.52,
/// "Recommended artists" Mr Wan 02:29 WIB): skor dari
/// lagu yang sering didengar — disukai (bobot 3) +
/// antrean (bobot 2) + rekomendasi Home (bobot 1).
/// Skor sama = yang muncul duluan tetap duluan (sort
/// stabil). Kembalian: nama artis, maksimal `limit`.
pub fn top_artists_by_score(mut items: Vec<(String, u32)>, limit: usize) -> Vec<String> {
    items.sort_by(|a, b| b.1.cmp(&a.1));
    items.into_iter().take(limit).map(|(n, _)| n).collect()
}

/// Parse link playlist buat impor (v0.1.52, Mr Wan 02:29
/// WIB: "Import a playlist from a link"). YouTube /
/// YouTube Music: ambil `list=` (PL... / OLAK... / RD...).
/// Spotify: ambil id dari /playlist/{id} — DIDETEKSI saja,
/// impor Spotify TIDAK didukung (butuh API/login Spotify,
/// jangan karang impor). Bukan link playlist = None.
/// Kembalian: (kinds, id).
pub fn parse_playlist_link(url: &str) -> Option<(&'static str, String)> {
    let u = url.trim();
    let lower = u.to_lowercase();
    if lower.contains("youtube.com")
        || lower.contains("music.youtube.com")
        || lower.contains("youtu.be")
    {
        for part in u.split(['?', '&']) {
            if let Some(v) = part.strip_prefix("list=") {
                let id: String = v.chars().take_while(|c| *c != '#' && *c != '/').collect();
                if !id.is_empty() {
                    return Some(("youtube", id));
                }
            }
        }
        return None;
    }
    if lower.contains("open.spotify.com/playlist/") {
        let after = u.split("open.spotify.com/playlist/").nth(1)?;
        let id: String = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();
        if !id.is_empty() {
            return Some(("spotify", id));
        }
    }
    None
}

/// Link bagikan lagu (v0.1.52, menu lagu "Copy link"):
/// YouTube = music.youtube.com/watch?v=...; file lokal
/// tidak punya link (None, jangan karang URL).
pub fn track_share_url(video_id: Option<&str>) -> Option<String> {
    video_id.map(|v| format!("https://music.youtube.com/watch?v={v}"))
}

/// Jumlah titik pita Gelombang mengalir yang terlewat
/// (v0.1.42): titik i (0..=steps) di t = i/steps, terlewat
/// kalau t <= ratio. Dipakai draw_seek_style buat motong
/// polyline terang dari polyline redup — satu garis utuh,
/// bukan titik-titik.
pub fn flowing_done_points(steps: usize, ratio: f32) -> usize {
    let ratio = ratio.clamp(0.0, 1.0);
    (0..=steps)
        .take_while(|&i| i as f32 / steps as f32 <= ratio)
        .count()
}

/// Flyout tray (v0.1.44, desain docs/tray-flyout-feasibility-
/// 2026-12-13.md): jendela mini frameless di atas taskbar,
/// dibuka klik kiri ikon tray. Geometri murni biar dites unit
/// host — piksel dihitung pemanggil dari scale DPI.
/// - Ukuran logis 400x232 (mock: cover 112 + teks + timeline
///   Garis + kontrol 5). Gap 8 ke ikon tray / tepi work area.
/// - Posisi: tepi kanan flyout sejajar tepi kanan ikon tray,
///   di ATAS ikon (taskbar bawah). Taskbar atas/kiri/kanan:
///   kalau di atas tidak muat, jatuh ke BAWAH ikon. Selalu
///   dijepit masuk work area monitor tray (multi-monitor).
/// - Tanpa ikon tray (GetRect gagal): kanan-bawah work area.
/// Kembalian piksel: (x, y, w, h).
pub const TRAY_FLYOUT_W: f32 = 400.0;
pub const TRAY_FLYOUT_H: f32 = 232.0;
pub const TRAY_FLYOUT_GAP: f32 = 8.0;
pub fn tray_flyout_rect(
    tray: Option<(i32, i32, i32, i32)>,
    work: (i32, i32, i32, i32),
    scale: f32,
) -> (i32, i32, i32, i32) {
    let scale = if scale > 0.0 { scale } else { 1.0 };
    let w = (TRAY_FLYOUT_W * scale).round() as i32;
    let h = (TRAY_FLYOUT_H * scale).round() as i32;
    let gap = (TRAY_FLYOUT_GAP * scale).round() as i32;
    let clamp_x = |x: i32| x.clamp(work.0, (work.2 - w).max(work.0));
    let clamp_y = |y: i32| y.clamp(work.1, (work.3 - h).max(work.1));
    match tray {
        Some((_l, t, r, b)) => {
            let x = clamp_x(r - w);
            let mut y = t - gap - h;
            if y < work.1 {
                y = b + gap;
            }
            (x, clamp_y(y), w, h)
        }
        None => (clamp_x(work.2 - w - gap), clamp_y(work.3 - h - gap), w, h),
    }
}

/// Layout isi flyout tray (v0.1.44), koordinat logis dalam
/// flyout 400x232, PAD 16 satu token. Cover 112 persegi kiri;
/// judul/artis/status di kanannya; timeline Garis selebar
/// isi + waktu kiri-kanan; kontrol 5 (repeat/prev/play/next/
/// heart) satu baris, play besar di tengah persis.
/// Semua rect (left, top, right, bottom); play = kotak hit
/// 48x48 (lingkaran r24 di tengahnya).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrayFlyoutLayout {
    pub cover: (f32, f32, f32, f32),
    pub title: (f32, f32, f32, f32),
    pub artist: (f32, f32, f32, f32),
    pub status: (f32, f32, f32, f32),
    pub seek: (f32, f32, f32, f32),
    pub time_left: (f32, f32, f32, f32),
    pub time_right: (f32, f32, f32, f32),
    pub repeat: (f32, f32, f32, f32),
    pub prev: (f32, f32, f32, f32),
    pub play: (f32, f32, f32, f32),
    pub next: (f32, f32, f32, f32),
    pub heart: (f32, f32, f32, f32),
}
pub fn tray_flyout_layout() -> TrayFlyoutLayout {
    let cx = |c: f32| (c - 22.0, 180.0, c + 22.0, 224.0);
    TrayFlyoutLayout {
        cover: (16.0, 16.0, 128.0, 128.0),
        title: (144.0, 18.0, 384.0, 46.0),
        artist: (144.0, 48.0, 384.0, 72.0),
        status: (144.0, 74.0, 384.0, 98.0),
        seek: (16.0, 142.0, 384.0, 158.0),
        time_left: (16.0, 162.0, 80.0, 180.0),
        time_right: (304.0, 162.0, 384.0, 180.0),
        repeat: cx(56.0),
        prev: cx(128.0),
        play: (176.0, 178.0, 224.0, 226.0),
        next: cx(272.0),
        heart: cx(344.0),
    }
}

#[cfg(test)]
mod contrast_tests {
    use super::*;
    #[test]
    fn on_fill_terang_di_fill_gelap() {
        // Panel hero cokelat gelap "Yang Terdalam" (dominan dijepit
        // <=0.42) + panel gelap theme biru teal: teks terang.
        assert_eq!(on_fill((0.20, 0.10, 0.05)), (0.96, 0.95, 0.92));
        assert_eq!(on_fill((0.016, 0.078, 0.106)), (0.96, 0.95, 0.92));
        // Latar campuran hero theme Pasir: hero_col gelap + overlay
        // BG krem 0.72 = cokelat sedang, lum ~0.55: teks gelap.
        let hero_bg = (
            0.20 + (0.957 - 0.20) * 0.72,
            0.10 + (0.929 - 0.10) * 0.72,
            0.05 + (0.878 - 0.05) * 0.72,
        );
        assert!(lum(hero_bg) > 0.20);
        assert_eq!(on_fill(hero_bg), (0.10, 0.07, 0.02));
    }
    #[test]
    fn on_fill_gelap_di_pasir() {
        // Pasir terang (0.725,0.478,0.118) dan pasir gelap
        // (0.949,0.753,0.471): keduanya teks gelap.
        assert_eq!(on_fill((0.725, 0.478, 0.118)), (0.10, 0.07, 0.02));
        assert_eq!(on_fill((0.949, 0.753, 0.471)), (0.10, 0.07, 0.02));
        // Turquoise gelap theme (0.055,0.486,0.435): lum 0.39 ->
        // teks gelap (kontras ~7:1, lebih baik dari krem ~4:1).
        assert_eq!(on_fill((0.055, 0.486, 0.435)), (0.10, 0.07, 0.02));
    }

    #[test]
    fn sidebar_nav_top_brand_di_atas_nav() {
        // fix15 (replika Space): brand pindah ke dalam panel
        // (logo y=12..38 + pad bawah 14) -> nav mulai y=52,
        // lebar DAN ciut sama. Dulu 16.0 (tanpa brand).
        assert_eq!(sidebar_nav_top(false), 52.0);
        assert_eq!(sidebar_nav_top(true), 52.0);
    }

    #[test]
    fn sidebar_toggle_rect_ujung_kiri_titlebar() {
        // fix15 (replika Space): toggle SATU tombol 28x28 di
        // ujung KIRI titlebar (x 8..36, cy 20) — TETAP di
        // semua keadaan rail (lebar/ciut/sembunyi) dan semua
        // lebar window; tidak ikut lebar rail lagi.
        assert_eq!(
            sidebar_toggle_rect(176.0, 1280.0),
            Some((8.0, 6.0, 36.0, 34.0))
        );
        assert_eq!(
            sidebar_toggle_rect(56.0, 1280.0),
            Some((8.0, 6.0, 36.0, 34.0))
        );
        assert_eq!(
            sidebar_toggle_rect(0.0, 1280.0),
            Some((8.0, 6.0, 36.0, 34.0))
        );
        assert_eq!(
            sidebar_toggle_rect(280.0, 640.0),
            Some((8.0, 6.0, 36.0, 34.0))
        );
    }

    #[test]
    fn ikon_auth_pintu_panah_bukan_headset() {
        // v0.1.41: login = log-in, logout = log-out; headset
        // tidak pernah dipakai buat auth di permukaan mana pun.
        assert_eq!(auth_icon(false), "log-in");
        assert_eq!(auth_icon(true), "log-out");
        assert_ne!(auth_icon(false), "headphones");
        assert_ne!(auth_icon(true), "headphones");
    }

    #[test]
    fn divider_klik_toggle_pas_sembunyi_dan_ciut() {
        // 0.1.56 fix batch: klik pembatas = toggle pas
        // sembunyi (strip tepi kiri) DAN pas ciut (strip
        // setinggi penuh di tepi rail, chevron ›). Pas lebar
        // bukan toggle — cuma drag resize / klik dua kali.
        assert!(divider_click_toggles(true, false));
        assert!(divider_click_toggles(false, true));
        assert!(divider_click_toggles(true, true));
        assert!(!divider_click_toggles(false, false));
    }

    #[test]
    fn rail_drag_ambang_sembunyi_ciut_lebar() {
        assert_eq!(rail_drag_state(0.0, false), (true, false));
        assert_eq!(rail_drag_state(43.9, false), (true, false));
        // Sembunyi dari ciut: buka-lagi balik ciut, bukan lebar.
        assert_eq!(rail_drag_state(20.0, true), (true, true));
        assert_eq!(rail_drag_state(44.0, false), (false, true));
        assert_eq!(rail_drag_state(99.9, false), (false, true));
        assert_eq!(rail_drag_state(100.0, true), (false, false));
        assert_eq!(rail_drag_state(200.0, true), (false, false));
    }

    #[test]
    fn turq_kontras_tiga_theme_edge_handle() {
        // v0.1.50: TURQ full-alpha sekarang cuma dipakai
        // edge handle tepi kiri (satu-satunya cara buka
        // sidebar sembunyi, tetap 0,9 — bukan faint).
        // Toggle titlebar sengaja FAINT (tes di atas),
        // jadi tidak ikut ambang kontras ini.
        // Palet TURQ/CARD/BG disalin dari pal() di app/mod.rs.
        // Ikon non-teks: ambang 3:1. Terukur: CARD 9.11 / 9.17 /
        // 3.96, BG (celah divider) 11.12 / 10.95 / 4.37.
        let themes: [((f32, f32, f32), (f32, f32, f32), (f32, f32, f32)); 3] = [
            (
                (0.243, 0.839, 0.773),
                (0.035, 0.133, 0.173),
                (0.004, 0.035, 0.047),
            ),
            (
                (0.243, 0.839, 0.773),
                (0.118, 0.118, 0.141),
                (0.039, 0.039, 0.047),
            ),
            (
                (0.055, 0.486, 0.435),
                (0.929, 0.886, 0.800),
                (0.957, 0.929, 0.878),
            ),
        ];
        for (turq, card, bg) in themes {
            assert!(
                contrast_ratio(turq, card) >= 3.0,
                "TURQ vs CARD {turq:?} {card:?}"
            );
            assert!(
                contrast_ratio(turq, bg) >= 3.0,
                "TURQ vs BG {turq:?} {bg:?}"
            );
        }
        // Nilai pastinya dijaga biar regresi kontras ketahuan.
        assert!((contrast_ratio(themes[0].0, themes[0].1) - 9.11).abs() < 0.05);
        assert!((contrast_ratio(themes[1].0, themes[1].1) - 9.17).abs() < 0.05);
        assert!((contrast_ratio(themes[2].0, themes[2].1) - 3.96).abs() < 0.05);
    }

    #[test]
    fn garis_kapsul_radius_setengah_tebal_bukan_faktor() {
        // v0.1.42: Garis 4px -> radius 2.0 persis di semua
        // faktor rounded (0,7/1,0/1,3); progress pendek (lebar
        // < tebal) dijepit ke setengah lebar, bukan 0/negatif.
        assert_eq!(seek_capsule_radius(520.0, 4.0), 2.0);
        assert_eq!(seek_capsule_radius(28.0, 4.0), 2.0);
        assert_eq!(seek_capsule_radius(2.0, 4.0), 1.0);
        assert_eq!(seek_capsule_radius(0.0, 4.0), 0.0);
        assert_eq!(seek_capsule_radius(-5.0, 4.0), 0.0);
    }

    #[test]
    fn seek_line_x_di_ujung_progress_dijepit_tepi() {
        // fix24: garis playhead 2px di ujung progress; ratio
        // 0/1 dijepit 1px dari tepi supaya garis tidak keluar
        // trek; ratio di luar 0..1 dijepit ke ujung yang sama.
        assert_eq!(seek_line_x(100.0, 500.0, 0.0), 101.0);
        assert_eq!(seek_line_x(100.0, 500.0, 1.0), 599.0);
        assert_eq!(seek_line_x(100.0, 500.0, 0.5), 350.0);
        assert_eq!(seek_line_x(100.0, 500.0, 0.25), 225.0);
        assert_eq!(seek_line_x(100.0, 500.0, 2.0), 599.0);
        assert_eq!(seek_line_x(100.0, 500.0, -1.0), 101.0);
        assert!((seek_line_x(100.0, 500.0, 0.42) - 310.0).abs() < 0.01);
        // Trek sempit (<=2px): tengah trek, jangan jepit balik.
        assert_eq!(seek_line_x(100.0, 2.0, 0.5), 101.0);
        assert_eq!(seek_line_x(100.0, 0.0, 0.5), 100.0);
    }

    #[test]
    fn flowing_done_points_motong_di_ratio() {
        // v0.1.42: steps=90, titik 0..=90. ratio 0 -> cuma
        // titik awal (tidak cukup buat polyline terang);
        // 0.42 -> 38 titik (t<=0.42); 1.0 -> semua 91.
        assert_eq!(flowing_done_points(90, 0.0), 1);
        assert_eq!(flowing_done_points(90, 0.42), 38);
        assert_eq!(flowing_done_points(90, 1.0), 91);
        assert_eq!(flowing_done_points(90, 2.0), 91);
        assert_eq!(flowing_done_points(90, -1.0), 1);
    }

    #[test]
    fn tray_flyout_rect_di_atas_ikon_tray_taskbar_bawah() {
        // v0.1.44: work 1920x1040 (taskbar bawah 40px), ikon
        // tray di kanan bawah. Tepi kanan flyout = tepi kanan
        // ikon, 8px di atas ikon.
        let r = tray_flyout_rect(Some((1850, 1008, 1880, 1040)), (0, 0, 1920, 1040), 1.0);
        assert_eq!(r, (1480, 768, 400, 232));
        // Tanpa ikon tray: kanan-bawah work area, gap 8.
        let r = tray_flyout_rect(None, (0, 0, 1920, 1040), 1.0);
        assert_eq!(r, (1512, 800, 400, 232));
        // DPI 1.5: ukuran + gap ikut scale.
        let r = tray_flyout_rect(Some((1850, 1008, 1880, 1040)), (0, 0, 1920, 1040), 1.5);
        assert_eq!(r, (1280, 648, 600, 348));
    }

    #[test]
    fn tray_flyout_rect_taskbar_atas_jatuh_ke_bawah_dan_dijepit() {
        // v0.1.44: taskbar atas (work mulai y=40), ikon di
        // atas — di atas ikon tidak muat, jadi ke bawah ikon.
        let r = tray_flyout_rect(Some((1850, 0, 1880, 40)), (0, 40, 1920, 1080), 1.0);
        assert_eq!(r, (1480, 48, 400, 232));
        // Ikon di tepi kiri: tepi kanan ikon - lebar = negatif,
        // dijepit ke tepi kiri work area, bukan keluar layar.
        let r = tray_flyout_rect(Some((0, 1008, 30, 1040)), (0, 0, 1920, 1040), 1.0);
        assert_eq!(r, (0, 768, 400, 232));
        // Work area lebih kecil dari flyout: jepit ke (0,0),
        // jangan koordinat negatif.
        let r = tray_flyout_rect(None, (0, 0, 300, 200), 1.0);
        assert_eq!(r, (0, 0, 400, 232));
    }

    #[test]
    fn tray_flyout_layout_cover_persegi_play_tengah() {
        // v0.1.44: cover 112 persegi; judul di kanan cover
        // (gap 16); seek selebar isi (16..384); play 48x48
        // di tengah persis (cx 200); semua kontrol di dalam
        // flyout dan tidak tumpang-tindih dengan cover.
        let l = tray_flyout_layout();
        assert_eq!(l.cover, (16.0, 16.0, 128.0, 128.0));
        assert_eq!(l.title.0, 144.0);
        assert_eq!(l.seek, (16.0, 142.0, 384.0, 158.0));
        assert_eq!(l.play, (176.0, 178.0, 224.0, 226.0));
        let pcx = (l.play.0 + l.play.2) / 2.0;
        assert_eq!(pcx, 200.0);
        for r in [l.repeat, l.prev, l.play, l.next, l.heart] {
            assert!(r.0 >= 16.0 && r.2 <= 384.0 && r.1 >= 128.0 && r.3 <= 232.0);
        }
        // Urutan kiri-kanan: repeat < prev < play < next < heart.
        assert!(l.repeat.2 < l.prev.0 && l.prev.2 < l.play.0);
        assert!(l.play.2 < l.next.0 && l.next.2 < l.heart.0);
    }

    #[test]
    fn slide_pill_setinggi_penuh_strip() {
        // v0.1.56 (revisi Mr Wan 04:23-04:24 WIB): pill slide
        // WAJIB SETINGGI PENUH strip yang di-scroll — tepi
        // atas pill = tepi atas strip, tepi bawah = tepi
        // bawah strip. Bukan lagi 40x80 di tengah vertikal.
        // Lebar tetap 40, nempel di tepi kiri-kanan strip.
        let (l, r) = (
            slide_pill_rect(100.0, 900.0, 200.0, 180.0, true),
            slide_pill_rect(100.0, 900.0, 200.0, 180.0, false),
        );
        assert_eq!(l, (100.0, 200.0, 140.0, 380.0));
        assert_eq!(r, (860.0, 200.0, 900.0, 380.0));
        assert_eq!(SLIDE_PILL_W, 40.0);
        assert_eq!(l.3 - l.1, 180.0);
        // Strip Album artis: kartu penuh 160 (cover 120 +
        // label 40 di bawah cover), pill ikut 160.
        let a = slide_pill_rect(100.0, 900.0, 300.0, 160.0, true);
        assert_eq!(a, (100.0, 300.0, 140.0, 460.0));
        assert_eq!(a.3 - a.1, 160.0);
        // Strip artis Home: kartu penuh 112 (lingkaran 84 +
        // nama 28), pill ikut 112.
        let ar = slide_pill_rect(100.0, 900.0, 300.0, 112.0, true);
        assert_eq!(ar, (100.0, 300.0, 140.0, 412.0));
        // Strip kategori Browse: kartu penuh = cover + label
        // 28 (mis. cover 180 -> 208), pill ikut 208.
        let c = slide_pill_rect(100.0, 900.0, 300.0, category_card_h(180.0), true);
        assert_eq!(c, (100.0, 300.0, 140.0, 508.0));
        // Alpha fix18 (Mr Wan 2026-12-20 07:50 WIB,
        // "chevron pudar, muncul pas hover doang"): di luar
        // strip pill SEMBUNYI (0,0); hover strip = pudar
        // (0,25/0,60, nilai default batch 9b); hover pill =
        // naik sedikit (0,45/0,75, nilai default batch 8) —
        // tidak pernah seterang hover lama (0,75/1,0).
        assert_eq!(slide_pill_alpha(false, false), (0.0, 0.0));
        assert_eq!(slide_pill_alpha(false, true), (0.0, 0.0));
        assert_eq!(slide_pill_alpha(true, false), (0.25, 0.60));
        assert_eq!(slide_pill_alpha(true, true), (0.45, 0.75));
    }

    #[test]
    fn sapaan_tamu_tanpa_nama_login_pakai_nama_depan() {
        // v0.1.56 (revisi Mr Wan 04:23 WIB): mode tamu
        // (auth None / nama akun kosong) sapaan TANPA nama;
        // login pakai nama DEPAN akun.
        assert_eq!(greeting_first_name(None), None);
        assert_eq!(greeting_first_name(Some("")), None);
        assert_eq!(greeting_first_name(Some("   ")), None);
        assert_eq!(
            greeting_first_name(Some("Alwan Faiq")),
            Some("Alwan".to_string())
        );
        assert_eq!(
            greeting_first_name(Some("Bywan")),
            Some("Bywan".to_string())
        );
    }

    #[test]
    fn scrollcraft_tengah_penuh_tepi_mengecil_turun_meredup() {
        // v0.1.54 (Mr Wan 04:28 WIB): ScrollCraft ganti
        // strip_edge_scale 0.1.52 — skala lama cuma dari
        // frac: kartu tepi terpotong ~30% = skala 0,96 +
        // turun 1,7px, praktis tidak kelihatan.
        let close = |a: (f32, f32, f32), b: (f32, f32, f32)| {
            (a.0 - b.0).abs() < 0.001 && (a.1 - b.1).abs() < 0.001 && (a.2 - b.2).abs() < 0.001
        };
        // Tengah viewport, penuh kelihatan: penuh.
        assert!(close(
            scrollcraft(500.0, 100.0, 900.0, 1.0),
            (1.0, 0.0, 1.0)
        ));
        // Zona datar 55%: 0,5 dari tengah masih penuh.
        assert!(close(
            scrollcraft(640.0, 100.0, 900.0, 1.0),
            (1.0, 0.0, 1.0)
        ));
        // Tepi viewport, penuh kelihatan: 0,82 + turun 12 +
        // redup 0,65.
        assert!(close(
            scrollcraft(100.0, 100.0, 900.0, 1.0),
            (0.82, 12.0, 0.65)
        ));
        assert!(close(
            scrollcraft(900.0, 100.0, 900.0, 1.0),
            (0.82, 12.0, 0.65)
        ));
        // Setengah kelihatan di tepi: alpha reveal 0,725 x
        // redup tepi 0,65 = 0,47125.
        let (_, _, a) = scrollcraft(100.0, 100.0, 900.0, 0.5);
        assert!((a - 0.47125).abs() < 0.001, "alpha={a}");
        // Di luar 0..1 dijepit, tidak pernah negatif.
        assert!(close(
            scrollcraft(500.0, 100.0, 900.0, 2.0),
            (1.0, 0.0, 1.0)
        ));
        assert!(close(
            scrollcraft(500.0, 100.0, 900.0, -1.0),
            (1.0, 0.0, 0.45)
        ));
    }

    #[test]
    fn import_link_playlist_youtube_vs_spotify() {
        // v0.1.52 (Mr Wan 02:29 WIB): impor playlist dari link.
        assert_eq!(
            parse_playlist_link("https://music.youtube.com/playlist?list=PLabc123&si=x"),
            Some(("youtube", "PLabc123".to_string()))
        );
        assert_eq!(
            parse_playlist_link("https://www.youtube.com/playlist?list=OLAK5uy_xyz"),
            Some(("youtube", "OLAK5uy_xyz".to_string()))
        );
        assert_eq!(
            parse_playlist_link("https://open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M?si=z"),
            Some(("spotify", "37i9dQZF1DXcBWIGoYBM5M".to_string()))
        );
        assert_eq!(
            parse_playlist_link("https://music.youtube.com/watch?v=dQw4w9WgXcQ"),
            None
        );
        assert_eq!(parse_playlist_link("bukan link"), None);
        assert_eq!(parse_playlist_link(""), None);
        // Link bagikan lagu: YouTube ada, lokal tidak ada.
        assert_eq!(
            track_share_url(Some("dQw4w9WgXcQ")),
            Some("https://music.youtube.com/watch?v=dQw4w9WgXcQ".to_string())
        );
        assert_eq!(track_share_url(None), None);
    }

    #[test]
    fn recommended_artists_urut_skor_dengar() {
        // v0.1.52 (Mr Wan 02:29 WIB): artis yang musiknya
        // sering didengar paling atas; seri = yang muncul
        // duluan tetap duluan; dibatasi limit.
        let top = top_artists_by_score(
            vec![
                ("Tulus".to_string(), 5),
                ("Denny Caknan".to_string(), 9),
                ("NOAH".to_string(), 5),
                ("Raim Laode".to_string(), 2),
            ],
            3,
        );
        assert_eq!(top, vec!["Denny Caknan", "Tulus", "NOAH"]);
        assert_eq!(top_artists_by_score(vec![("A".to_string(), 1)], 5).len(), 1);
        assert!(top_artists_by_score(vec![], 5).is_empty());
    }

    #[test]
    fn label_kategori_di_bawah_kartu_bukan_di_cover() {
        // v0.1.48: total tinggi kartu kategori = cover kotak
        // + label 28 di bawah; label tidak lagi menumpuk teks
        // bawaan cover.
        assert_eq!(CATEGORY_LABEL_H, 28.0);
        assert_eq!(category_card_h(180.0), 208.0);
        assert_eq!(category_card_h(240.0), 268.0);
    }

    #[test]
    fn nowbar_row_satu_baris_urutan_mock() {
        // 0.1.56 fix batch: satu baris persis mock — cover 60,
        // hati, list-plus, 0:00, timeline, 4:23, transport,
        // mode-cycle, queue, lirik, speaker, slider, dots,
        // fullscreen. Window live 1312: tidak ada yang
        // dikorbankan, timeline 265px (Fix 2: seek_left
        // 410 -> 440, label 0:00 geser kanan 30px).
        let r = nowbar_row(1312.0);
        assert_eq!(r.text_w, 206.0);
        assert!(r.show_actions && r.show_times);
        assert_eq!((r.seek_left, r.seek_right), (440.0, 705.0));
        assert_eq!((r.heart_cx, r.listplus_cx), (330.0, 374.0));
        assert_eq!(
            (r.prev_cx, r.play_cx, r.next_cx, r.mode_cx),
            (781.0, 833.0, 885.0, 941.0)
        );
        assert_eq!(
            (r.queue_cx, r.lyrics_cx, r.speaker_cx),
            (985.0, 1029.0, 1073.0)
        );
        assert_eq!((r.slider_left, r.slider_right), (1090.0, 1186.0));
        assert_eq!((r.dots_cx, r.fs_cx), (1224.0, 1268.0));
        // Urutan kiri -> kanan, tidak tumpang tindih.
        // Fix 2: rect label 0:00 (seek_left-44..seek_left-8)
        // harus mulai sesudah tepi kanan glyph list-plus
        // (listplus_cx+10, ikon 20px) + GAP 12 — assert ini
        // menangkap persis bug tabrakan label x ikon.
        assert!(
            r.seek_left - 44.0 >= r.listplus_cx + 10.0 + 12.0,
            "label 0:00 nabrak list-plus"
        );
        assert!(r.seek_right < r.prev_cx - 20.0);
        assert!(r.mode_cx > r.next_cx && r.queue_cx > r.mode_cx);
    }

    #[test]
    fn nowbar_row_sempit_tidak_pernah_tumpang() {
        // Window sempit: teks/slider/aksi/waktu dikorbankan
        // berurutan, timeline dijaga >= 48, kontrol tidak
        // pernah tumpang tindih.
        for w in [
            640.0f32, 700.0, 800.0, 900.0, 1000.0, 1080.0, 1280.0, 1440.0, 1920.0,
        ] {
            let r = nowbar_row(w);
            assert!(
                r.seek_right - r.seek_left >= 48.0,
                "w={w} timeline terlalu sempit"
            );
            assert!(r.seek_left >= 96.0, "w={w} timeline masuk cover/teks");
            assert!(
                r.seek_right < r.prev_cx - 20.0,
                "w={w} timeline nabrak transport"
            );
            assert!(
                r.fs_cx + 20.0 <= w - 8.0 + 0.001,
                "w={w} fullscreen keluar bar"
            );
            if r.show_actions {
                assert!(
                    r.seek_left > r.listplus_cx,
                    "w={w} timeline nabrak list-plus"
                );
            }
            // Fix 2: label 0:00 (seek_left-44..) bersih dari
            // glyph list-plus (listplus+10) + GAP 12, di
            // semua lebar yang masih menampilkan keduanya.
            if r.show_actions && r.show_times {
                assert!(
                    r.seek_left - 44.0 >= r.listplus_cx + 10.0 + 12.0,
                    "w={w} label 0:00 nabrak list-plus"
                );
            }
        }
        let r = nowbar_row(1080.0);
        assert_eq!((r.seek_left, r.seek_right), (324.0, 513.0));
        assert_eq!(r.slider_left, 898.0);
        // 1920: tabrakan yang sama terjadi di lebar penuh —
        // label mulai 410, glyph berakhir 398 (gap 12).
        let r = nowbar_row(1920.0);
        assert_eq!((r.seek_left, r.seek_right), (454.0, 1313.0));
        assert_eq!((r.heart_cx, r.listplus_cx), (344.0, 388.0));
        // 640: teks + slider + hati/list-plus + waktu
        // dikorbankan, timeline tetap >= 48.
        let r = nowbar_row(640.0);
        assert_eq!(r.text_w, 0.0);
        assert!(!r.show_actions && !r.show_times);
        assert_eq!(r.slider_left, r.slider_right);
        assert!(r.seek_right - r.seek_left >= 48.0);
    }

    #[test]
    fn rail_open_w_dua_breakpoint_space() {
        // Batch 14 (port Space): rail terbuka 192px kalau
        // lebar window > 1240px, 176px kalau <= 1240px.
        assert_eq!(rail_open_w(1920.0), 192.0);
        assert_eq!(rail_open_w(1312.0), 192.0);
        assert_eq!(rail_open_w(1241.0), 192.0);
        assert_eq!(rail_open_w(1240.0), 176.0);
        assert_eq!(rail_open_w(1080.0), 176.0);
        assert_eq!(rail_open_w(900.0), 176.0);
    }

    #[test]
    fn nowbar_row_overflow_urutan_space() {
        // Batch 14 (port Space): kontrol masuk menu
        // titik-tiga bertahap — fullscreen -> lirik ->
        // antrean -> tambah -> suka -> slider volume.
        // Yang tidak pernah masuk menu: cover, judul,
        // timeline, prev/play/next, mode, ikon volume.
        // 1312: semua tampil di bar.
        let r = nowbar_row(1312.0);
        assert!(r.show_fs && r.show_lyrics && r.show_queue);
        assert!(r.show_add && r.show_like);
        assert_ne!(r.slider_left, r.slider_right);
        // 900: fullscreen + lirik sudah masuk menu, antrean
        // + tambah + suka + slider masih di bar.
        let r = nowbar_row(900.0);
        assert!(!r.show_fs, "900 fs masih di bar");
        assert!(!r.show_lyrics, "900 lirik masih di bar");
        assert!(r.show_queue && r.show_add && r.show_like);
        assert_ne!(r.slider_left, r.slider_right);
        assert_eq!((r.seek_left, r.seek_right), (234.0, 421.0));
        // 800: antrean ikut masuk menu, tambah + suka tetap.
        let r = nowbar_row(800.0);
        assert!(!r.show_fs && !r.show_lyrics && !r.show_queue);
        assert!(r.show_add && r.show_like);
        // 700: tambah + suka juga masuk menu; transport +
        // mode + speaker + timeline tetap di bar.
        let r = nowbar_row(700.0);
        assert!(!r.show_fs && !r.show_lyrics && !r.show_queue);
        assert!(!r.show_add && !r.show_like);
        assert!(r.prev_cx > 0.0 && r.play_cx > r.prev_cx);
        assert!(r.next_cx > r.play_cx && r.mode_cx > r.next_cx);
        assert!(r.speaker_cx > 0.0 && r.dots_cx > 0.0);
        assert!(r.seek_right - r.seek_left >= 168.0);
    }

    #[test]
    fn tab_strip_setinggi_penuh_bukan_pill() {
        // 0.1.56 fix batch: strip = tinggi panel penuh
        // (8..ch-NOWBAR_H-16), lebar 22 — bukan pill 22x88.
        // Fix batch 3 (Mr Wan 04:35 WIB): tepi strip yang
        // menghadap konten diinset PAD (16) dari tepi panel —
        // NP: kanan panel w-8 -> strip kanan w-24.
        // Batch 14: strip rail DIHAPUS (ikut Space) — yang
        // dites di sini cuma strip NP kanan.
        assert_eq!(
            np_tab_strip(1312.0, 761.0, 84.0),
            (1266.0, 8.0, 1288.0, 661.0)
        );
        assert_eq!(
            np_tab_strip(1920.0, 1040.0, 84.0),
            (1874.0, 8.0, 1896.0, 940.0)
        );
        let (l, t, r, b) = np_tab_strip(1312.0, 761.0, 84.0);
        assert_eq!(r - l, 22.0);
        assert_eq!(b - t, 653.0);
        // Gap PAD ke tepi panel/konten — anti-tabrakan baru
        // (menangkap persis revisi 04:35 WIB).
        assert_eq!(1312.0 - 8.0 - r, TAB_STRIP_PAD);
    }

    #[test]
    fn tab_sliver_slot_layout_sendiri_bukan_overlay() {
        // ITEM 1 + ITEM 4, fix batch 5 (Mr Wan 14:01 WIB):
        // tab = sliver CARD 22px setinggi penuh panel di SLOT
        // LAYOUT SENDIRI — konten berakhir / mulai di luar slot
        // + gap 16 di kedua sisi; rect tab dan rect konten DISJOINT.
        // --- NP tersembunyi, w=1312 (live) ---
        let (tl, tt, tr, tb) = np_tab_strip(1312.0, 761.0, 84.0);
        let cr = np_tab_content_right(1312.0);
        assert_eq!((tl, tr), (1266.0, 1288.0));
        assert_eq!(cr, 1250.0);
        assert_eq!(tr - tl, TAB_SLOT_W);
        assert_eq!(tb - tt, 653.0); // tinggi panel penuh 8..661
        assert_eq!(tl - cr, TAB_STRIP_PAD); // gap konten -> tab
        assert_eq!(1312.0 - 8.0 - tr, TAB_STRIP_PAD); // gap tab -> tepi
        // Teks halaman artis maks x+w-PAD = cr-16 = 1234: 32px
        // sebelum tab (dulu teks jalan sampai 1288 = di bawah tab).
        assert_eq!(cr - 16.0, 1234.0);
        assert!(cr - 16.0 < tl);
        // --- NP tersembunyi, w=1920 ---
        let (tl, _, tr, _) = np_tab_strip(1920.0, 1040.0, 84.0);
        assert_eq!(np_tab_content_right(1920.0), 1858.0);
        assert_eq!(tl - np_tab_content_right(1920.0), TAB_STRIP_PAD);
        assert_eq!(1920.0 - 8.0 - tr, TAB_STRIP_PAD);
        // --- Rail ciut 56 (batch 14, Space): main_x 72,
        // tanpa slot tab — konten reflow rapat di samping
        // rail (8 + 56 + 8). Ikon rail berpusat x=36
        // (panel 8..64, tengah 36).
        assert_eq!(content_main_x(false, true, 56.0), 72.0);
        // --- Rail sembunyi: main_x 16, tanpa slot tab ---
        assert_eq!(content_main_x(true, false, 0.0), 16.0);
        // --- Rail lebar 176: tanpa tab, tidak berubah ---
        assert_eq!(content_main_x(false, false, 176.0), 192.0);
    }

    #[test]
    fn song_row_right_tanpa_indikator_pause_tofu() {
        // 0.1.56 fix batch 5, item 8 ("Indie Berulang",
        // baris "Menari-nari" yang diputar tampil "+□□"):
        // kolom "+" baris playing HARUS identik dengan baris
        // lain — tidak ada glyph tambahan di antara tombol "+"
        // dan durasi. Dulu ikon "pause" stroke digambar di
        // px = r.right-76, menumpuk ke kotak "+" dan di 16px
        // terbaca dua kotak kosong (mask pause = 2 rect
        // STROKE, tengah kosong). Sekarang slot kanan cuma
        // durasi + "+" (+ "x" + gagang drag), tanpa slot
        // indikator — struct SongRowRight memang tidak punya
        // field untuk itu.
        // Detail playlist: add saja (r_right 1000).
        let s = song_row_right(1000.0, true, false, false);
        assert_eq!((s.dur_l, s.dur_r), (932.0, 986.0));
        assert_eq!(s.add_cx, Some(908.0));
        assert_eq!(s.remove_cx, None);
        assert_eq!(s.drag_cx, None);
        // Kotak "+" 36px (tengah 908 -> 890..926) tidak
        // menyentuh durasi (mulai 932): celah 6px bersih.
        assert_eq!(s.add_cx.unwrap() + 18.0, 926.0);
        assert!(s.dur_l - (s.add_cx.unwrap() + 18.0) >= 6.0);
        // Nilai px lama (r.right-76 = 924) jatuh DI DALAM
        // kotak "+" (890..926) — bukti kenapa dulu "+□□"
        // nempel ke "+": glyph pause menumpuk tombol.
        assert!((908.0 - 18.0..=908.0 + 18.0).contains(&924.0));
        // Playlist lokal (drag): "+" geser 40, durasi geser.
        let d = song_row_right(1000.0, false, true, true);
        assert_eq!((d.dur_l, d.dur_r), (904.0, 960.0));
        assert_eq!(d.remove_cx, Some(868.0));
        assert_eq!(d.drag_cx, Some(970.0));
        assert!(d.dur_l - (d.remove_cx.unwrap() + 18.0) >= 0.0);
        // Home List / Search (add saja, tanpa drag/remove):
        // "+" dan durasi sama persis dengan detail — kolom
        // "+" konsisten antar halaman.
        let h = song_row_right(800.0, true, false, false);
        assert_eq!(h.add_cx, Some(708.0));
        assert_eq!((h.dur_l, h.dur_r), (732.0, 786.0));
    }

    #[test]
    fn lyrics_header_layout_tidak_pernah_ke_clip() {
        // 0.1.56 fix batch 3: baris 1 header lirik — judul +
        // kontrol manual + pill bahasa. Lebar runtime tipikal
        // (Segoe UI): judul "Lirik" ~34, bahasa "Mati" ~76.
        // 0.1.57 fix batch 13: kontrol manual SELALU ikon
        // saja 40x40 (dulu cuma pas panel sempit) — di lebar
        // berapa pun judul tetap utuh, rect judul tidak bisa
        // terbalik.
        for w in [220.0, 272.0, 340.0, 420.0] {
            let lay = lyrics_header_layout(w, 76.0);
            assert!(lay.manual_icon_only);
            assert!(lay.title_right - 16.0 >= 34.0);
            assert_eq!(lay.manual_right, w - 16.0 - 76.0 - 8.0);
            assert_eq!(lay.manual_right - lay.manual_left, 40.0);
            assert_eq!(lay.title_right, lay.manual_left - 8.0);
        }
    }

    #[test]
    fn lyrics_header_manual_selalu_ikon_bukan_pill_teks() {
        // 0.1.57 fix batch 13 (Mr Wan 2026-12-19 01:17 WIB,
        // dobel "Cari lirik"): panel LEBAR pun (420 — dulu
        // pill teks "Cari lirik manual" penuh ~182px) kontrol
        // manual tetap ikon search 40x40, bukan pill teks.
        // Kunci regresi: kalau ada yang mengembalikan cabang
        // pill penuh, tes ini merah.
        let wide = lyrics_header_layout(420.0, 76.0);
        assert!(wide.manual_icon_only);
        assert_eq!(wide.manual_right - wide.manual_left, 40.0);
        // Ikon berakhir 8px sebelum pill bahasa, pill bahasa
        // berakhir di w-PAD.
        assert_eq!(wide.manual_right, 420.0 - 16.0 - 76.0 - 8.0);
    }

    #[test]
    fn lyrics_search_row_gap_satu_token() {
        // 0.1.56 fix batch 3: kotak cari + hitungan + prev/next
        // gap GAP (12) semua; tombol terakhir berakhir di w-PAD.
        for w in [272.0, 340.0, 420.0] {
            let r = lyrics_search_row(w);
            assert_eq!(r.next_right, w - 16.0);
            assert_eq!(r.count_right - r.count_left, 48.0);
            assert_eq!(r.prev_right - r.prev_left, 32.0);
            assert_eq!(r.next_right - r.next_left, 32.0);
            assert_eq!(r.count_left - r.box_right, 12.0);
            assert_eq!(r.prev_left - r.count_right, 12.0);
            assert_eq!(r.next_left - r.prev_right, 12.0);
            assert!(r.box_right > 16.0);
        }
    }

    #[test]
    fn lucide_mask_transport_stroke_bukan_isi_penuh() {
        // 0.1.56 fix batch 3 (Mr Wan 04:35 WIB): play/pause/
        // skip-back/skip-forward WAJIB Lucide stroke — mask
        // dibaca langsung dari file (app/mod.rs cfg(windows),
        // jadi tes ini di lib yang jalan di Linux). Tengah
        // segitiga play/skip harus kosong; heart-fill tengah
        // harus penuh (itu STATE disukai, bukan gaya ikon).
        // Bbox diukur dari file (alpha>40) = nilai --check
        // generator yang dipakai icon_bbox di app/mod.rs.
        fn bbox(bytes: &[u8]) -> (usize, usize, usize, usize) {
            let mut x0 = 96usize;
            let mut y0 = 96usize;
            let mut x1 = 0usize;
            let mut y1 = 0usize;
            for y in 0..96 {
                for x in 0..96 {
                    if bytes[y * 96 + x] > 40 {
                        x0 = x0.min(x);
                        y0 = y0.min(y);
                        x1 = x1.max(x);
                        y1 = y1.max(y);
                    }
                }
            }
            (x0, y0, x1 - x0 + 1, y1 - y0 + 1)
        }
        let play: &[u8] = include_bytes!("../assets/icons/icon-play.alpha");
        let skip_back: &[u8] = include_bytes!("../assets/icons/icon-skip-back.alpha");
        let skip_fwd: &[u8] = include_bytes!("../assets/icons/icon-skip-forward.alpha");
        let pause: &[u8] = include_bytes!("../assets/icons/icon-pause.alpha");
        let heart_fill: &[u8] = include_bytes!("../assets/icons/icon-heart-fill.alpha");
        let eye_off: &[u8] = include_bytes!("../assets/icons/icon-eye-off.alpha");
        let grip: &[u8] = include_bytes!("../assets/icons/icon-grip-vertical.alpha");
        for (name, m) in [
            ("play", play),
            ("skip-back", skip_back),
            ("skip-forward", skip_fwd),
            ("pause", pause),
            ("heart-fill", heart_fill),
            ("eye-off", eye_off),
            ("grip-vertical", grip),
        ] {
            assert_eq!(m.len(), 9216, "mask bukan 96x96: {name}");
        }
        assert_eq!(bbox(play), (20, 8, 65, 81));
        assert_eq!(bbox(skip_back), (16, 12, 65, 73));
        assert_eq!(bbox(skip_fwd), (16, 12, 65, 73));
        // Pause SOLID (fix batch 5 ITEM 6): 2 bar isi penuh
        // (dulu 2 rect STROKE, tengah kosong). Bbox baru
        // (24,16,49,65); tengah tiap bar (x=32 dan x=64,
        // y=48) harus penuh; celah antar bar (x=48) kosong.
        assert_eq!(bbox(pause), (24, 16, 49, 65));
        assert_eq!(bbox(eye_off), (3, 4, 90, 89));
        assert_eq!(bbox(grip), (28, 12, 41, 73));
        // Transport SOLID (fix batch 5 ITEM 6): tengah
        // segitiga play/skip + kedua bar pause HARUS penuh.
        assert!(play[48 * 96 + 48] > 200, "play tidak isi penuh");
        assert!(skip_back[48 * 96 + 48] > 200, "skip-back tidak isi penuh");
        assert!(skip_fwd[48 * 96 + 48] > 200, "skip-forward tidak isi penuh");
        assert!(pause[48 * 96 + 32] > 200, "pause bar kiri tidak isi penuh");
        assert!(pause[48 * 96 + 64] > 200, "pause bar kanan tidak isi penuh");
        assert!(
            pause[48 * 96 + 48] < 40,
            "pause celah antar bar harus kosong"
        );
        assert!(heart_fill[48 * 96 + 48] > 200, "heart-fill tidak penuh");
        // fix16 (Mr Wan "ikon planya bukan lucide"): transport
        // SOLID tetap, tapi sudut MEMBULAT persis render Lucide
        // (polygon-stroke: isi + stroke 2 round join) — piksel
        // sudut bbox play (20,8) HARUS kosong (dulu tajam =
        // terisi), tengah tetap penuh. Batang skip rx=1 (round
        // cap): tengah batang penuh, sudut atas batang kosong.
        assert!(
            play[8 * 96 + 20] < 40,
            "sudut play harus membulat, bukan tajam"
        );
        assert!(
            skip_back[48 * 96 + 20] > 200,
            "batang skip-back tidak penuh"
        );
        assert!(
            skip_back[20 * 96 + 16] < 40,
            "ujung batang skip-back harus membulat"
        );
        assert!(
            skip_fwd[48 * 96 + 76] > 200,
            "batang skip-forward tidak penuh"
        );
        assert!(
            skip_fwd[20 * 96 + 72] < 40,
            "ujung batang skip-forward harus membulat"
        );
    }

    #[test]
    fn fix16_sidebar_solid_mask_terisi_dan_cutout_kosong() {
        // fix16 (port CSS Space .ic.solid): house-solid =
        // siluet rumah penuh + pintu CUTOUT (panel tembus);
        // compass-solid = cakram penuh + jarum CUTOUT.
        // fix17 (Mr Wan 06:22 WIB, keputusan dia menang atas
        // Space yang outline): history/library-solid JUGA
        // terisi beneran — history = cakram + jarum cutout,
        // library = 4 batang buku terisi (bukan outline
        // ditebalkan 2.7/3.1 lagi; asersi lama itu diganti).
        fn bbox(bytes: &[u8]) -> (usize, usize, usize, usize) {
            let mut x0 = 96usize;
            let mut y0 = 96usize;
            let mut x1 = 0usize;
            let mut y1 = 0usize;
            for y in 0..96 {
                for x in 0..96 {
                    if bytes[y * 96 + x] > 40 {
                        x0 = x0.min(x);
                        y0 = y0.min(y);
                        x1 = x1.max(x);
                        y1 = y1.max(y);
                    }
                }
            }
            (x0, y0, x1 - x0 + 1, y1 - y0 + 1)
        }
        let house: &[u8] = include_bytes!("../assets/icons/icon-house-solid.alpha");
        let compass: &[u8] = include_bytes!("../assets/icons/icon-compass-solid.alpha");
        let history: &[u8] = include_bytes!("../assets/icons/icon-history-solid.alpha");
        let library: &[u8] = include_bytes!("../assets/icons/icon-library-solid.alpha");
        for (name, m) in [
            ("house-solid", house),
            ("compass-solid", compass),
            ("history-solid", history),
            ("library-solid", library),
        ] {
            assert_eq!(m.len(), 9216, "mask bukan 96x96: {name}");
        }
        assert_eq!(bbox(house), (12, 8, 73, 77));
        assert_eq!(bbox(compass), (8, 8, 81, 81));
        // fix17: history = cakram r9 (12,12,73,73), library =
        // 4 batang (9,16,78,66 — tinggi 66 karena batang
        // miring turun ke y=20,48).
        assert_eq!(bbox(history), (12, 12, 73, 73));
        assert_eq!(bbox(library), (9, 16, 78, 66));
        // House: atap + dinding penuh, pintu (tengah bawah)
        // KOSONG (cutout warna panel).
        assert!(house[24 * 96 + 48] > 200, "atap house-solid tidak penuh");
        assert!(house[60 * 96 + 16] > 200, "dinding house-solid tidak penuh");
        assert!(
            house[68 * 96 + 48] < 40,
            "pintu house-solid harus cutout kosong"
        );
        // Compass: cakram penuh, jarum (tengah) KOSONG.
        assert!(
            compass[10 * 96 + 48] > 200,
            "cakram compass-solid tidak penuh"
        );
        assert!(
            compass[48 * 96 + 84] > 200,
            "cakram compass-solid tidak penuh"
        );
        assert!(
            compass[48 * 96 + 48] < 40,
            "jarum compass-solid harus cutout kosong"
        );
        // fix17: history-solid TERISI — cakram penuh
        // (atas/kiri/kanan), jarum (tengah) CUTOUT kosong.
        // Panah melingkar sengaja tidak di-cutout (di luar
        // cakram). Library-solid TERISI — 4 batang penuh,
        // celah antar batang KOSONG.
        assert!(
            history[20 * 96 + 48] > 200,
            "cakram history-solid tidak penuh"
        );
        assert!(
            history[48 * 96 + 20] > 200,
            "cakram history-solid tidak penuh"
        );
        assert!(
            history[48 * 96 + 76] > 200,
            "cakram history-solid tidak penuh"
        );
        assert!(
            history[36 * 96 + 48] < 40,
            "jarum history-solid harus cutout kosong"
        );
        // Batang 1/2/3 + miring penuh di tengahnya (y=48);
        // celah antar batang kosong (x=24/40/60).
        for (x, name) in [
            (16, "batang 1"),
            (32, "batang 2"),
            (48, "batang 3"),
            (70, "batang miring"),
        ] {
            assert!(
                library[48 * 96 + x] > 200,
                "library-solid {name} tidak penuh"
            );
        }
        for x in [24, 40, 60] {
            assert!(
                library[48 * 96 + x] < 40,
                "celah library-solid x={x} harus kosong"
            );
        }
        // Outline biasa tetap ada buat perbandingan (tidak
        // berubah): history (8,8,80,80), library (12,12,73,73).
        let hist: &[u8] = include_bytes!("../assets/icons/icon-history.alpha");
        let lib: &[u8] = include_bytes!("../assets/icons/icon-library.alpha");
        assert_eq!(bbox(hist), (8, 8, 80, 80));
        assert_eq!(bbox(lib), (12, 12, 73, 73));
    }

    #[test]
    fn fix17_lib_chip_solid_mask_terisi() {
        // fix17: baris Your Library pas aktif pakai varian
        // solid — download-solid = tray + panah satu siluet,
        // folder-open-solid = path Lucide diisi penuh.
        // Heart sudah punya heart-fill dari dulu (tidak dites
        // ulang di sini).
        fn bbox(bytes: &[u8]) -> (usize, usize, usize, usize) {
            let mut x0 = 96usize;
            let mut y0 = 96usize;
            let mut x1 = 0usize;
            let mut y1 = 0usize;
            for y in 0..96 {
                for x in 0..96 {
                    if bytes[y * 96 + x] > 40 {
                        x0 = x0.min(x);
                        y0 = y0.min(y);
                        x1 = x1.max(x);
                        y1 = y1.max(y);
                    }
                }
            }
            (x0, y0, x1 - x0 + 1, y1 - y0 + 1)
        }
        let dl: &[u8] = include_bytes!("../assets/icons/icon-download-solid.alpha");
        let fo: &[u8] = include_bytes!("../assets/icons/icon-folder-open-solid.alpha");
        assert_eq!(dl.len(), 9216);
        assert_eq!(fo.len(), 9216);
        assert_eq!(bbox(dl), (12, 12, 73, 73));
        assert_eq!(bbox(fo), (8, 12, 80, 69));
        // Download: batang panah + kepala + tray penuh.
        assert!(
            dl[20 * 96 + 48] > 200,
            "batang panah download-solid tidak penuh"
        );
        assert!(
            dl[48 * 96 + 48] > 200,
            "kepala panah download-solid tidak penuh"
        );
        assert!(dl[72 * 96 + 48] > 200, "tray download-solid tidak penuh");
        // Folder: tengah + tab penuh, luar kosong.
        assert!(fo[60 * 96 + 48] > 200, "folder-open-solid tidak penuh");
        assert!(fo[20 * 96 + 20] > 200, "tab folder-open-solid tidak penuh");
        assert!(fo[48 * 96 + 88] < 40, "luar folder-open-solid harus kosong");
    }

    #[test]
    fn fix17_hero_duluan_di_antrean_cover_besar() {
        // fix17: hero (5 lagu) WAJIB di depan playlist di
        // daftar cover besar — kalau tidak, take(24) di
        // fetch_thumb_urls memotong hero (49 playlist dulu).
        let hero: Vec<(String, String)> = (0..5)
            .map(|i| {
                (
                    format!("yt:hero{i}"),
                    format!("https://x/h{i}=w544-h544-l90-rj"),
                )
            })
            .collect();
        let playlists: Vec<(String, String)> = (0..49)
            .map(|i| {
                (
                    format!("pl:{i}"),
                    format!("https://x/p{i}=w544-h544-l90-rj"),
                )
            })
            .collect();
        let ordered = home_big_thumb_order(hero, playlists);
        assert_eq!(ordered.len(), 54);
        assert!(ordered
            .iter()
            .take(5)
            .all(|(k, _)| k.starts_with("yt:hero")));
        // Simulasi take(24) fetch_thumb_urls: hero tetap ada.
        let batch: Vec<_> = ordered.iter().take(24).collect();
        assert_eq!(batch.len(), 24);
        assert!(batch
            .iter()
            .all(|(k, _)| k.starts_with("yt:hero") || k.starts_with("pl:")));
        assert_eq!(
            batch
                .iter()
                .filter(|(k, _)| k.starts_with("yt:hero"))
                .count(),
            5
        );
        // Tanpa hero (kosong) = playlist saja, tidak panik.
        let empty = home_big_thumb_order(vec![], vec![("pl:0".into(), "u".into())]);
        assert_eq!(empty.len(), 1);
    }

    #[test]
    fn fix17_throttle_coba_ulang_cover_10_detik() {
        // fix17: cover gagal dicoba lagi paling cepat 10 dtk
        // sesudah percobaan terakhir — draw tiap frame tidak
        // boleh spawn thread baru terus.
        use std::time::{Duration, Instant};
        let now = Instant::now();
        assert!(thumb_retry_due(None, now), "belum pernah = boleh coba");
        assert!(!thumb_retry_due(Some(now), now), "baru saja = belum boleh");
        assert!(
            !thumb_retry_due(Some(now - Duration::from_secs(9)), now),
            "9 dtk = belum boleh"
        );
        assert!(
            thumb_retry_due(Some(now - Duration::from_secs(10)), now),
            "10 dtk = boleh lagi"
        );
        assert!(
            thumb_retry_due(Some(now - Duration::from_secs(3600)), now),
            "lama = boleh lagi"
        );
        assert_eq!(THUMB_RETRY_SECS, 10);
    }

    #[test]
    fn fix17_cover_404_dan_410_mati_sesi_bukan_transient() {
        // fix17: 404/410 = cover memang tidak ada — jangan
        // retry tiap 10 dtk. 403 (bot-wall/rate-limit),
        // 429, 500, 200 = transient/bukan-404 — tetap retry.
        assert!(thumb_http_not_found(404));
        assert!(thumb_http_not_found(410));
        assert!(!thumb_http_not_found(403));
        assert!(!thumb_http_not_found(429));
        assert!(!thumb_http_not_found(500));
        assert!(!thumb_http_not_found(200));
    }

    #[test]
    fn fix16_animasi_player_keyframe_space() {
        // fix16: slide prev/next .5s (iaSlideR/L), ring iaRing,
        // spin settings .65s (iaSpin), flip mode .22s (iaFlip),
        // pop volume .55s (iaPop).
        // Slide kanan: 35% geser +7 scale 1,3; 65% -3; akhir 0.
        let (dx, s) = icon_slide(0.35, true);
        assert!((dx - 7.0).abs() < 0.01 && (s - 1.3).abs() < 0.01);
        let (dx, _) = icon_slide(0.65, true);
        assert!((dx + 3.0).abs() < 0.01);
        let (dx, _) = icon_slide(0.35, false);
        assert!((dx + 7.0).abs() < 0.01);
        assert_eq!(icon_slide(1.0, true), (0.0, 1.0));
        assert_eq!(icon_slide(0.0, false), (0.0, 1.0));
        // Ring: mulai kecil nyaris penuh, akhir 2x + hilang.
        let (rs, ro) = icon_ring(0.0);
        assert!((rs - 0.35).abs() < 0.01 && (ro - 0.95).abs() < 0.01);
        let (rs, ro) = icon_ring(1.0);
        assert!((rs - 2.0).abs() < 0.01 && ro.abs() < 0.01);
        // Spin: tengah 250 derajat + scale 1,3; akhir 360/1.
        let (rot, sc) = icon_spin(0.55);
        assert!((rot - 250.0).abs() < 0.01 && (sc - 1.3).abs() < 0.01);
        let (rot, sc) = icon_spin(1.0);
        assert!((rot - 360.0).abs() < 0.01 && (sc - 1.0).abs() < 0.01);
        // Flip mode: tengah -200 derajat + scale 1,45,
        // tukar ikon di tengah; akhir -360/1.
        let (fs, fr, show) = icon_flip2(0.5);
        assert!((fr + 200.0).abs() < 0.01 && (fs - 1.45).abs() < 0.01 && show);
        let (fs, fr, show) = icon_flip2(1.0);
        assert!((fr + 360.0).abs() < 0.01 && (fs - 1.0).abs() < 0.01 && show);
        assert!(!icon_flip2(0.25).2);
        // Vol pop: 35% scale 1,5 rot -10; 65% 0,85 rot 5.
        let (vs, vr) = icon_vol_pop(0.35);
        assert!((vs - 1.5).abs() < 0.01 && (vr + 10.0).abs() < 0.01);
        let (vs, vr) = icon_vol_pop(0.65);
        assert!((vs - 0.85).abs() < 0.01 && (vr - 5.0).abs() < 0.01);
        assert_eq!(icon_vol_pop(1.0), (1.0, 0.0));
    }

    #[test]
    fn fix16_hero_cover_rgb_algoritma_space() {
        // fix16: coverRGB Space verbatim (inspect a53cd71f):
        // rata-rata -> lum Rec.709, clamp 92, round.
        // Fallback Space = 102,86,85.
        assert_eq!(HERO_FALLBACK_RGB, (102, 86, 85));
        // Cover Negoro Angin (mix0.jpg Space): mean
        // (75.2, 67.5, 71.4), lum 69.4 < 92 = tanpa clamp.
        assert_eq!(hero_cover_rgb(75.2, 67.5, 71.4), (75, 68, 71));
        // Terang: lum > 92 = dikali 92/lum, hue dipertahankan.
        // Putih (255,255,255): lum 255 -> k 0.3608 -> 92,92,92.
        assert_eq!(hero_cover_rgb(255.0, 255.0, 255.0), (92, 92, 92));
        // Merah terang (200,40,40): lum 74.3 < 92 = tetap.
        assert_eq!(hero_cover_rgb(200.0, 40.0, 40.0), (200, 40, 40));
        // Kuning terang (220,200,60): lum 194.2 -> k 0.4738.
        assert_eq!(hero_cover_rgb(220.0, 200.0, 60.0), (104, 95, 28));
        // Hitam tetap hitam; abu gelap generik BUKAN hasil
        // fungsi ini (itu fallback kalau cover belum ada).
        assert_eq!(hero_cover_rgb(0.0, 0.0, 0.0), (0, 0, 0));
    }

    #[test]
    fn nav_btn_lingkaran_tetap_kiri_titlebar() {
        // fix15 (replika Space .nav-pill): back/forward =
        // LINGKARAN 28px transparan di titlebar kiri sesudah
        // toggle (toggle 8..36 + gap 4 -> back 40..68, gap 2
        // -> fwd 70..98), posisi TETAP — tidak ikut lebar
        // rail. Dulu pill/kapsul gelap 44x28 di ujung kiri
        // area konten (main_x = 8+rail+8).
        let (b, f) = nav_btn_rects();
        assert_eq!(b, (40.0, 6.0, 68.0, 34.0));
        assert_eq!(f, (70.0, 6.0, 98.0, 34.0));
        assert_eq!(b.2 - b.0, 28.0);
        assert_eq!(b.3 - b.1, 28.0);
        assert_eq!(b.0 - 36.0, 4.0);
        assert_eq!(f.0 - b.2, 2.0);
    }

    #[test]
    fn floating_backdrop_tidak_menutup_player_bar() {
        // v0.1.49: backdrop floating dulu sewindow (0..ch),
        // menang atas seek (rev) selagi panel terbuka. Batas
        // baru = tepi atas player bar (ch - 84 - 8).
        assert_eq!(floating_backdrop_bottom(626.0, 84.0), 534.0);
        assert_eq!(floating_backdrop_bottom(380.0, 84.0), 288.0);
        // Panel antrean/menu berakhir ch-100, di atas batas.
        assert!(floating_backdrop_bottom(626.0, 84.0) > 626.0 - 100.0);
    }

    #[test]
    fn sidebar_compact_ambang_dan_pitch() {
        // fix15: ritme baru (nav_top 52, pitch 48, search
        // 46, divider 29, header 22, kotak teks footer 80).
        // Terbuka: penuh >= 617, sembunyikan search+header
        // 520..616 (pitch tetap 48), pitch 46 di bawah 520.
        // Ciut (tanpa footer): penuh >= 448, pitch 46 di
        // bawahnya.
        // Regresi jendela 760px (panel_bottom konten
        // 760-140=620): harus penuh, bukan compact.
        assert_eq!(sidebar_compact(760.0, false), (false, 48.0));
        assert_eq!(sidebar_compact(631.0, false), (false, 48.0));
        assert_eq!(sidebar_compact(620.0, false), (false, 48.0));
        assert_eq!(sidebar_compact(617.0, false), (false, 48.0));
        assert_eq!(sidebar_compact(616.0, false), (true, 48.0));
        assert_eq!(sidebar_compact(520.0, false), (true, 48.0));
        assert_eq!(sidebar_compact(519.0, false), (true, 46.0));
        assert_eq!(sidebar_compact(506.0, false), (true, 46.0));
        assert_eq!(sidebar_compact(448.0, true), (false, 48.0));
        assert_eq!(sidebar_compact(447.0, true), (false, 46.0));
        assert_eq!(sidebar_compact(434.0, true), (false, 46.0));
    }

    #[test]
    fn sidebar_kolom_tidak_tumpang_di_ambang_compact() {
        // fix15: simulasikan kolom penuh (tanpa Recents)
        // dengan tahap compact — baris Playlist (44) + gap 8
        // HARUS berakhir di atas grup bawah (kotak teks
        // footer 80 + status 52 bila tampil; ciut: cuma
        // pad 8).
        // Ritme baru: nav mulai 52; search 46 + divider 29
        // + header 22 cuma pas tampil; lib 3x pitch.
        // Di bawah 506 (terbuka) kolom memang tidak muat
        // penuh (sisa tercatat di laporan, butuh sidebar
        // bisa-scroll).
        for panel_bottom in [506.0f32, 520.0, 617.0, 620.0, 631.0, 660.0, 760.0, 900.0] {
            for collapsed in [false, true] {
                let (hide, pitch) = sidebar_compact(panel_bottom, collapsed);
                let mut y = 52.0;
                y += 4.0 * pitch; // nav
                if !collapsed && !hide {
                    y += 46.0 + 29.0 + 22.0; // search + divider + header
                }
                y += 3.0 * pitch; // lib rows
                let show_status = !collapsed
                    && panel_bottom - SIDEBAR_FOOTER_TEXT_BOX - SIDEBAR_STATUS_RESERVE
                        >= y + 52.0;
                let group_top = if collapsed {
                    panel_bottom - 8.0
                } else {
                    panel_bottom
                        - SIDEBAR_FOOTER_TEXT_BOX
                        - if show_status {
                            SIDEBAR_STATUS_RESERVE
                        } else {
                            0.0
                        }
                };
                let playlist_bottom = y + 44.0;
                assert!(
                    playlist_bottom + 8.0 <= group_top + 0.001,
                    "pb={panel_bottom} ciut={collapsed} playlist {playlist_bottom} nabrak grup {group_top}"
                );
                assert!(
                    group_top
                        + if collapsed {
                            0.0
                        } else if show_status {
                            SIDEBAR_STATUS_RESERVE + SIDEBAR_FOOTER_TEXT_BOX
                        } else {
                            SIDEBAR_FOOTER_TEXT_BOX
                        }
                        <= panel_bottom + 0.001,
                    "pb={panel_bottom} grup bawah meluber panel"
                );
            }
        }
    }

    #[test]
    fn sidebar_foot_teks_konteks_dan_angka_asli() {
        // fix15: teks = Space FOOT verbatim; angka cuma dari
        // data asli — TIDAK PERNAH angka Space (40/60/38).
        assert_eq!(
            sidebar_foot_text(SidebarFootCtx::Home, 40, 60, 0, false, locale::Lang::Id),
            "Home: 40 lagu + 60 playlist rekomendasi umum. Personal butuh login Google."
        );
        // Data belum dimuat (0/0) = teks tanpa angka.
        assert_eq!(
            sidebar_foot_text(SidebarFootCtx::Home, 0, 0, 0, false, locale::Lang::Id),
            "Home: rekomendasi umum. Personal butuh login Google."
        );
        // Cuma satu angka yang ada = cuma angka itu yang ditulis.
        assert_eq!(
            sidebar_foot_text(SidebarFootCtx::Home, 12, 0, 0, false, locale::Lang::Id),
            "Home: 12 lagu rekomendasi umum. Personal butuh login Google."
        );
        assert_eq!(
            sidebar_foot_text(SidebarFootCtx::Browse, 0, 0, 38, false, locale::Lang::Id),
            "Jelajah: 38 kategori dari YouTube Music."
        );
        assert_eq!(
            sidebar_foot_text(SidebarFootCtx::Browse, 0, 0, 0, false, locale::Lang::Id),
            "Jelajah: kategori dari YouTube Music."
        );
        assert_eq!(
            sidebar_foot_text(SidebarFootCtx::Library, 0, 0, 0, false, locale::Lang::Id),
            "Library: koleksi kamu di perangkat ini. Personal butuh login Google."
        );
        assert_eq!(
            sidebar_foot_text(SidebarFootCtx::History, 0, 0, 0, false, locale::Lang::Id),
            "History: lagu yang baru kamu putar di sesi ini."
        );
        assert_eq!(
            sidebar_foot_text(SidebarFootCtx::Liked, 0, 0, 0, false, locale::Lang::Id),
            "Lagu disukai butuh login Google dulu."
        );
        assert_eq!(
            sidebar_foot_text(SidebarFootCtx::Downloads, 0, 0, 0, false, locale::Lang::Id),
            "Downloads: lagu tersimpan di perangkat ini."
        );
        assert_eq!(
            sidebar_foot_text(SidebarFootCtx::Local, 0, 0, 0, false, locale::Lang::Id),
            "Lokal: file musik dari perangkat ini."
        );
        assert_eq!(
            sidebar_foot_text(SidebarFootCtx::Search, 0, 0, 0, false, locale::Lang::Id),
            "Search: cari lagu, artis, atau album dari YouTube Music."
        );
        assert_eq!(
            sidebar_foot_text(SidebarFootCtx::Detail, 0, 0, 0, false, locale::Lang::Id),
            "Detail: daftar lagu dari YouTube Music."
        );
        // Pengaturan: versi asli + status login asli.
        assert_eq!(
            sidebar_foot_text(SidebarFootCtx::Settings, 0, 0, 0, false, locale::Lang::Id),
            format!(
                "Pengaturan: Oasis {} · mode tamu.",
                env!("CARGO_PKG_VERSION")
            )
        );
        assert_eq!(
            sidebar_foot_text(SidebarFootCtx::Settings, 0, 0, 0, true, locale::Lang::Id),
            format!(
                "Pengaturan: Oasis {} · sudah masuk.",
                env!("CARGO_PKG_VERSION")
            )
        );
        // Warna ikon chip library = gelap #1A1206 di atas
        // ketiga fill chip (turq/palm/sand terang).
        assert_eq!(on_fill((0.243, 0.839, 0.773)), (0.10, 0.07, 0.02));
        assert_eq!(on_fill((0.247, 0.659, 0.612)), (0.10, 0.07, 0.02));
        assert_eq!(on_fill((0.949, 0.753, 0.471)), (0.10, 0.07, 0.02));
    }

    #[test]
    fn fix21_sidebar_foot_teks_inggris() {
        // fix21: footer yang sama dalam bahasa Inggris.
        assert_eq!(
            sidebar_foot_text(SidebarFootCtx::Home, 53, 49, 0, false, locale::Lang::En),
            "Home: 53 songs + 49 playlists, general recommendations. Personal needs a Google login."
        );
        assert_eq!(
            sidebar_foot_text(SidebarFootCtx::Browse, 0, 0, 38, false, locale::Lang::En),
            "Browse: 38 categories from YouTube Music."
        );
        assert_eq!(
            sidebar_foot_text(SidebarFootCtx::Library, 0, 0, 0, false, locale::Lang::En),
            "Library: your collection on this device. Personal needs a Google login."
        );
        assert_eq!(
            sidebar_foot_text(SidebarFootCtx::Settings, 0, 0, 0, false, locale::Lang::En),
            format!(
                "Settings: Oasis {} · guest mode.",
                env!("CARGO_PKG_VERSION")
            )
        );
        assert_eq!(
            sidebar_foot_text(SidebarFootCtx::Settings, 0, 0, 0, true, locale::Lang::En),
            format!("Settings: Oasis {} · signed in.", env!("CARGO_PKG_VERSION"))
        );
    }

    #[test]
    fn nav_flash_bg_dan_label_space() {
        // fix15: iaNavBg turq 0.30 -> 0 selama 0.8 dtk;
        // iaNavLbl label dari (-7px, opacity 0.3) ke (0, 1)
        // selama 0.5 dtk.
        assert!((nav_flash_bg_alpha(0) - 0.30).abs() < 0.001);
        assert!(nav_flash_bg_alpha(400) > 0.0 && nav_flash_bg_alpha(400) < 0.30);
        assert_eq!(nav_flash_bg_alpha(800), 0.0);
        assert_eq!(nav_flash_bg_alpha(2000), 0.0);
        let (dx0, op0) = nav_flash_label(0);
        assert!((dx0 - -7.0).abs() < 0.001);
        assert!((op0 - 0.3).abs() < 0.001);
        let (dx1, op1) = nav_flash_label(500);
        assert!((dx1 - 0.0).abs() < 0.001);
        assert!((op1 - 1.0).abs() < 0.001);
        let (dxm, opm) = nav_flash_label(250);
        assert!(dxm > -7.0 && dxm < 0.0);
        assert!(opm > 0.3 && opm < 1.0);
    }

    // TANPA SNAP (v0.1.56 fix batch 9, item 6): tes
    // strip_snap_ke_batas_kartu + strip_rest_next_prev_chevron_
    // mendarat_di_rest DIHAPUS bersama fns-nya — Resona tanpa
    // snap (§23/§27), tidak ada lagi posisi diam/rest.

    #[test]
    fn strip_anim_ease_in_out_mendarat_pas() {
        // v0.1.56 fix batch 7 (R3-a/R3-b): 600ms easeInOutCubic
        // (dulu 300ms easeOutCubic — 70% jarak dalam 100ms
        // pertama, mata cuma melihat lompatan). v0.1.56 fix
        // batch 9 (item 5): durasi 600 -> 1400 (chevron) /
        // 300 -> 700 (wheel) — Resona ~1,4 dtk/kartu.
        // t=0 di `from`, t>=dur persis `to`; setengah waktu =
        // setengah jarak.
        assert_eq!(strip_anim_pos(0.0, 192.0, 0, 1400), 0.0);
        assert_eq!(strip_anim_pos(0.0, 192.0, 1400, 1400), 192.0);
        assert_eq!(strip_anim_pos(0.0, 192.0, 9999, 1400), 192.0);
        let mid = strip_anim_pos(0.0, 192.0, 700, 1400);
        assert!((mid - 96.0).abs() < 0.001, "mid={mid}");
        // EaseInOut simetris: 25% waktu = 6,25% jarak,
        // 75% waktu = 93,75% jarak (bukan front-loaded).
        let q1 = strip_anim_pos(0.0, 192.0, 350, 1400);
        assert!((q1 - 12.0).abs() < 0.001, "q1={q1}");
        let q3 = strip_anim_pos(0.0, 192.0, 1050, 1400);
        assert!((q3 - 180.0).abs() < 0.001, "q3={q3}");
        assert_eq!(STRIP_ANIM_MS, 1400);
        assert_eq!(STRIP_WHEEL_ANIM_MS, 700);
    }

    #[test]
    fn strip_rest_setengah_langkah_kedua_tepi_parsial() {
        // Batch 14 (port Space + video Quick picks Mr Wan):
        // posisi diam = step/2 — kartu parsial di KEDUA
        // tepi. Kartu 172 + gap 12 = step 184 -> diam 92.
        assert_eq!(strip_rest_scroll(184.0, 1000.0), 92.0);
        assert_eq!(strip_rest_scroll(192.0, 1000.0), 96.0);
        // Strip pendek: max < step/2 -> diam di ujung.
        assert_eq!(strip_rest_scroll(184.0, 40.0), 40.0);
        // Strip muat semua: diam di 0.
        assert_eq!(strip_rest_scroll(184.0, 0.0), 0.0);
        assert_eq!(strip_rest_scroll(0.0, 0.0), 0.0);
    }

    #[test]
    fn icon_anim_t_dijepit_0_sampai_1() {
        // v0.1.56 fix batch 11 W2: progress mentah, dijepit.
        assert_eq!(icon_anim_t(0, 250), 0.0);
        assert_eq!(icon_anim_t(125, 250), 0.5);
        assert_eq!(icon_anim_t(250, 250), 1.0);
        assert_eq!(icon_anim_t(9999, 250), 1.0);
        assert_eq!(icon_anim_t(100, 0), 1.0);
    }

    #[test]
    fn icon_anim_ease_in_out_cubic_simetris() {
        // v0.1.56 fix batch 11 W2: kurva sama dengan strip —
        // 0->0, tengah->0,5, 1->1; 25% waktu = 6,25% jarak.
        assert_eq!(ease_in_out_cubic(0.0), 0.0);
        assert_eq!(ease_in_out_cubic(1.0), 1.0);
        assert!((ease_in_out_cubic(0.5) - 0.5).abs() < 0.001);
        assert!((ease_in_out_cubic(0.25) - 0.0625).abs() < 0.001);
        assert!((ease_in_out_cubic(0.75) - 0.9375).abs() < 0.001);
        assert_eq!(ease_in_out_cubic(-1.0), 0.0);
        assert_eq!(ease_in_out_cubic(2.0), 1.0);
    }

    #[test]
    fn icon_morph_play_pause_crossfade_squeeze() {
        // v0.1.56 fix batch 11 W2: morph = crossfade +
        // jepit-X dari DUA mask Lucide SOLID verbatim.
        // Awal: ikon lama penuh (alpha 1, lebar 1), ikon baru
        // nyaris tidak ada (alpha 0, lebar 0,2). Akhir:
        // kebalikannya. Tengah: keduanya setengah alpha +
        // lebar 0,6 — terbaca sebagai perubahan bentuk.
        let (fa, ta, fsx, tsx) = icon_morph(0.0);
        assert!((fa - 1.0).abs() < 0.001, "fa={fa}");
        assert!((ta - 0.0).abs() < 0.001, "ta={ta}");
        assert!((fsx - 1.0).abs() < 0.001, "fsx={fsx}");
        assert!((tsx - 0.2).abs() < 0.001, "tsx={tsx}");
        let (fa, ta, fsx, tsx) = icon_morph(1.0);
        assert!((fa - 0.0).abs() < 0.001, "fa={fa}");
        assert!((ta - 1.0).abs() < 0.001, "ta={ta}");
        assert!((fsx - 0.2).abs() < 0.001, "fsx={fsx}");
        assert!((tsx - 1.0).abs() < 0.001, "tsx={tsx}");
        let (fa, ta, fsx, tsx) = icon_morph(0.5);
        assert!((fa - 0.5).abs() < 0.001, "fa={fa}");
        assert!((ta - 0.5).abs() < 0.001, "ta={ta}");
        assert!((fsx - 0.6).abs() < 0.001, "fsx={fsx}");
        assert!((tsx - 0.6).abs() < 0.001, "tsx={tsx}");
        // Alpha selalu berjumlah 1 (tidak ada kedip gelap /
        // terang berlebih di tengah), lebar tidak pernah 0.
        for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let (fa, ta, fsx, tsx) = icon_morph(t);
            assert!((fa + ta - 1.0).abs() < 0.001, "t={t}");
            assert!(fsx > 0.0 && tsx > 0.0, "t={t}");
        }
        // Durasi token: semua di bawah 300ms (Emil).
        assert!(ICON_ANIM_PLAY_MS <= 300);
        assert!(ICON_ANIM_HEART_MS <= 300);
        assert!(ICON_ANIM_MODE_MS <= 300);
        assert!(ICON_ANIM_NAV_MS <= 300);
    }

    #[test]
    fn icon_pop_hati_puncak_di_tengah_tukar_glyph() {
        // v0.1.56 fix batch 11 W2: pop 1 -> 1,3 -> 1,
        // puncak TEPAT di tengah; glyph bertukar di tengah
        // (show_to), bukan di awal/akhir.
        let (s, to) = icon_pop(0.0, 0.30);
        assert!((s - 1.0).abs() < 0.001, "s={s}");
        assert!(!to);
        let (s, to) = icon_pop(0.5, 0.30);
        assert!((s - 1.3).abs() < 0.001, "s={s}");
        assert!(to);
        let (s, to) = icon_pop(1.0, 0.30);
        assert!((s - 1.0).abs() < 0.001, "s={s}");
        assert!(to);
        // Sebelum tengah glyph lama, sesudah tengah glyph baru.
        assert!(!icon_pop(0.49, 0.30).1);
        assert!(icon_pop(0.5, 0.30).1);
        // Nav pakai peak lebih kecil (0,18) — tetap kelihatan,
        // tidak meledak.
        let (s, _) = icon_pop(0.5, 0.18);
        assert!((s - 1.18).abs() < 0.001, "s={s}");
    }

    #[test]
    fn icon_flip_mode_menciut_dulu_baru_tukar() {
        // v0.1.56 fix batch 11 W2: flip = mengecil ke 0,55
        // di tengah (beda arah dari pop yang membesar),
        // ikon bertukar di tengah.
        let (s, to) = icon_flip(0.0);
        assert!((s - 1.0).abs() < 0.001, "s={s}");
        assert!(!to);
        let (s, to) = icon_flip(0.5);
        assert!((s - 0.55).abs() < 0.001, "s={s}");
        assert!(to);
        let (s, to) = icon_flip(1.0);
        assert!((s - 1.0).abs() < 0.001, "s={s}");
        assert!(to);
        assert!(!icon_flip(0.49).1);
        assert!(icon_flip(0.5).1);
    }

    #[test]
    fn hover_spring_mulai_0_menetap_1_dan_waktu_menetap() {
        // Batch 13 W2: pegas analitik 0 -> 1; waktu menetap
        // 1% = ln(100)/(z*w) — dihitung, bukan ditebak:
        // settings (50/10) 921ms, plus (100/15) 614ms,
        // compass (120/15) 614ms, maximize (250/25) 368ms,
        // download (200/10) 921ms.
        assert!((hover_spring(0.0, 50.0, 10.0, 1.0) - 0.0).abs() < 0.001);
        assert!((hover_spring(10.0, 50.0, 10.0, 1.0) - 1.0).abs() < 0.001);
        assert_eq!(hover_spring_settle_ms(50.0, 10.0, 1.0), 921);
        assert_eq!(hover_spring_settle_ms(100.0, 15.0, 1.0), 614);
        assert_eq!(hover_spring_settle_ms(120.0, 15.0, 1.0), 614);
        assert_eq!(hover_spring_settle_ms(250.0, 25.0, 1.0), 368);
        assert_eq!(hover_spring_settle_ms(200.0, 10.0, 1.0), 921);
        // Overshoot itu perilaku spring, bukan bug: download
        // (z=0,35) lewat target ~30% di puncak pertama.
        let peak = hover_spring(0.2375, 200.0, 10.0, 1.0);
        assert!(peak > 1.2 && peak < 1.35, "peak={peak}");
        // Settle di semua spring situs = nilai target.
        for (k, c) in [
            (50.0, 10.0),
            (100.0, 15.0),
            (120.0, 15.0),
            (250.0, 25.0),
            (200.0, 10.0),
        ] {
            let settle = hover_spring_settle_ms(k, c, 1.0);
            let v = hover_spring(settle as f32 / 1000.0, k, c, 1.0);
            assert!((v - 1.0).abs() < 0.02, "k={k} c={c} v={v}");
        }
    }

    #[test]
    fn hover_keyframes_play_wiggle_verbatim_w1() {
        // Batch 13 W2 (W1 §1a): play x [0,-1,2,0],
        // rotate [0,-10,0,0], 500ms, times [0,0.2,0.5,1].
        assert_eq!(icon_hover_duration_ms("play"), Some(500));
        // t=0 = identitas -> None (tidak ada transform).
        assert_eq!(icon_hover_xform("play", 0, true), None);
        let xf = icon_hover_xform("play", 100, true).unwrap();
        assert!((xf.dx - -1.0).abs() < 0.001, "dx={}", xf.dx);
        assert!((xf.rot_deg - -10.0).abs() < 0.001, "rot={}", xf.rot_deg);
        let xf = icon_hover_xform("play", 250, true).unwrap();
        assert!((xf.dx - 2.0).abs() < 0.001, "dx={}", xf.dx);
        assert!((xf.rot_deg - 0.0).abs() < 0.001, "rot={}", xf.rot_deg);
        // Selesai (500ms) = kembali normal.
        assert_eq!(icon_hover_xform("play", 500, true), None);
        assert_eq!(icon_hover_xform("play", 9999, true), None);
    }

    #[test]
    fn hover_chevron_empat_arah_dua_px() {
        // Batch 13 W2 (W1 §1a): chevron [0,+/-2,0], 500ms,
        // times [0,0.4,1] — puncak di t=0,4 (200ms).
        for (name, dx, dy) in [
            ("chevron-down", 0.0, 2.0),
            ("chevron-up", 0.0, -2.0),
            ("chevron-left", -2.0, 0.0),
            ("chevron-right", 2.0, 0.0),
        ] {
            assert_eq!(icon_hover_duration_ms(name), Some(500));
            let xf = icon_hover_xform(name, 200, true).unwrap();
            assert!((xf.dx - dx).abs() < 0.001, "{name} dx={}", xf.dx);
            assert!((xf.dy - dy).abs() < 0.001, "{name} dy={}", xf.dy);
            assert_eq!(icon_hover_xform(name, 500, true), None);
        }
    }

    #[test]
    fn hover_heart_tiga_putaran_scale_108() {
        // Batch 13 W2 (W1 §1a): heart scale [1,1.08,1],
        // 450ms, repeat 2 Motion = 3 putaran = 1350ms.
        assert_eq!(icon_hover_duration_ms("heart"), Some(1350));
        for start in [0, 450, 900] {
            let xf = icon_hover_xform("heart", start + 225, true).unwrap();
            assert!(
                (xf.scale - 1.08).abs() < 0.001,
                "start={start} s={}",
                xf.scale
            );
        }
        assert_eq!(icon_hover_xform("heart", 1350, true), None);
    }

    #[test]
    fn hover_spring_settings_180_tahan_selama_hover() {
        // Batch 13 W2 (W1 §1a): settings rot 180 spring
        // (50/10) — menuju target, TAHAN selama hovered,
        // kembali normal kalau sudah tidak hovered (snap).
        assert_eq!(icon_hover_duration_ms("settings"), Some(921));
        assert_eq!(icon_hover_xform("settings", 0, true), None);
        let xf = icon_hover_xform("settings", 921, true).unwrap();
        assert!((xf.rot_deg - 180.0).abs() < 2.0, "rot={}", xf.rot_deg);
        let xf = icon_hover_xform("settings", 5000, true).unwrap();
        assert!((xf.rot_deg - 180.0).abs() < 0.01, "rot={}", xf.rot_deg);
        assert_eq!(icon_hover_xform("settings", 5000, false), None);
    }

    #[test]
    fn hover_search_moon_folder_check_verbatim_w1() {
        // search: x [0,0,-3,0], y [0,-4,0,0], 1000ms.
        assert_eq!(icon_hover_duration_ms("search"), Some(1000));
        let xf = icon_hover_xform("search", 500, true).unwrap();
        assert!((xf.dx - -1.5).abs() < 0.001, "dx={}", xf.dx);
        assert!((xf.dy - -2.0).abs() < 0.001, "dy={}", xf.dy);
        assert_eq!(icon_hover_xform("search", 1000, true), None);
        // moon: rot [0,-10,10,-5,5,0], 1200ms, easeInOut.
        assert_eq!(icon_hover_duration_ms("moon"), Some(1200));
        let xf = icon_hover_xform("moon", 600, true).unwrap();
        assert!((xf.rot_deg - 2.5).abs() < 0.001, "rot={}", xf.rot_deg);
        assert_eq!(icon_hover_xform("moon", 1200, true), None);
        // folder-open: rot [0,-8,6,-4,0], 600ms, easeInOut.
        assert_eq!(icon_hover_duration_ms("folder-open"), Some(600));
        let xf = icon_hover_xform("folder-open", 300, true).unwrap();
        assert!((xf.rot_deg - 6.0).abs() < 0.001, "rot={}", xf.rot_deg);
        // check SEBAGIAN: scale [0.5,1] + opacity [0,1], 400ms.
        assert_eq!(icon_hover_duration_ms("check"), Some(400));
        let xf = icon_hover_xform("check", 0, true).unwrap();
        assert!((xf.scale - 0.5).abs() < 0.001, "s={}", xf.scale);
        assert!((xf.opacity - 0.0).abs() < 0.001, "o={}", xf.opacity);
        let xf = icon_hover_xform("check", 200, true).unwrap();
        assert!((xf.scale - 0.75).abs() < 0.001, "s={}", xf.scale);
        assert!((xf.opacity - 0.5).abs() < 0.001, "o={}", xf.opacity);
        assert_eq!(icon_hover_xform("check", 400, true), None);
    }

    #[test]
    fn hover_adaptasi_terlabel_bukan_klaim_situs() {
        // Batch 13 W2 (W1 §4): adaptasi whole-mask — angka
        // transform-nya dari situs, tapi glyph utuh ikut
        // bergerak (situs cuma menggerakkan sub-path).
        // download: y +2 spring (200/10/1), tahan.
        assert_eq!(icon_hover_duration_ms("download"), Some(921));
        let xf = icon_hover_xform("download", 921, true).unwrap();
        assert!((xf.dy - 2.0).abs() < 0.05, "dy={}", xf.dy);
        // arrow-left/right: translateX [0,+/-3,0], 400ms.
        for (name, dx) in [("arrow-left", 3.0), ("arrow-right", -3.0)] {
            assert_eq!(icon_hover_duration_ms(name), Some(400));
            let xf = icon_hover_xform(name, 200, true).unwrap();
            assert!((xf.dx - dx).abs() < 0.001, "{name} dx={}", xf.dx);
        }
        // log-in/log-out (situs "login"/"logout"): [0,+/-3,0].
        for (name, dx) in [("log-in", 3.0), ("log-out", -3.0)] {
            assert_eq!(icon_hover_duration_ms(name), Some(400));
            let xf = icon_hover_xform(name, 200, true).unwrap();
            assert!((xf.dx - dx).abs() < 0.001, "{name} dx={}", xf.dx);
        }
        // maximize: scale 1,08 spring (250/25), tahan.
        assert_eq!(icon_hover_duration_ms("maximize"), Some(368));
        let xf = icon_hover_xform("maximize", 368, true).unwrap();
        assert!((xf.scale - 1.08).abs() < 0.005, "s={}", xf.scale);
        // compass: rot 360 spring (120/15), tahan.
        assert_eq!(icon_hover_duration_ms("compass"), Some(614));
        let xf = icon_hover_xform("compass", 614, true).unwrap();
        assert!((xf.rot_deg - 360.0).abs() < 4.0, "rot={}", xf.rot_deg);
    }

    #[test]
    fn hover_tanpa_definisi_dapat_hover_umum_space() {
        // Batch 14 (keputusan koordinator, ikut Space asli
        // iaHover): ikon tanpa definisi khusus TIDAK lagi
        // diam — dapat hover UMUM scale 1.28 + rotate -8°
        // selama hover, None pas tidak hover. Durasi khusus
        // tetap None (bukan animasi keyframe/spring).
        // Pengecualian: grip-vertical (gagang drag) tetap
        // diam total, tanpa hover umum.
        for name in [
            "pause",
            "x",
            "history",
            "eye-off",
            "house",
            "shuffle",
            "repeat",
            "repeat-1",
            "volume-2",
            "volume-x",
            "skip-back",
            "skip-forward",
            "library",
            "music",
            "share",
            "trash-2",
            "ellipsis",
            "list-music",
            "list-plus",
            "quote",
            "picture-in-picture-2",
            "layout-list",
            "panel-right-close",
            "view-card",
            "panel-collapse",
            "heart-outline",
            "heart-fill",
        ] {
            assert_eq!(icon_hover_duration_ms(name), None, "{name}");
            assert_eq!(icon_hover_xform(name, 100, false), None, "{name}");
            let xf = icon_hover_xform(name, 100, true).expect(name);
            assert!((xf.scale - 1.28).abs() < 0.001, "{name} scale={}", xf.scale);
            assert!(
                (xf.rot_deg - -8.0).abs() < 0.001,
                "{name} rot={}",
                xf.rot_deg
            );
        }
        // Grip drag: tetap diam, hover umum tidak berlaku.
        assert_eq!(icon_hover_xform("grip-vertical", 100, true), None);
        assert_eq!(icon_hover_duration_ms("grip-vertical"), None);
    }

    #[test]
    fn strip_peek_kartu_berikutnya_terpotong_64px() {
        // v0.1.56 fix batch 7 (R2-a) + batch 8 (R2: 48 -> 16)
        // + batch 9 (item 7: 16 -> 64): di posisi diam
        // (scroll 0) kartu berikutnya SELALU terpotong
        // STRIP_PEEK_W di tepi kanan — 64px ada di kisaran
        // parsial Resona terukur ~50-90px (§23/§27), bukan
        // lagi celah 16px di belakang pill.
        // view 800 (window 1312, S1), 4 kolom: card 172, step
        // 184; kartu ke-5 mulai di 4*184 = 736, kelihatan 64.
        assert_eq!(STRIP_PEEK_W, 64.0);
        let cw = strip_card_w(800.0, 4);
        assert!((cw - 172.0).abs() < 0.001, "cw={cw}");
        let step = cw + 12.0;
        let next_left = 4.0 * step;
        let (vis, _) = strip_card_reveal(next_left, cw, 0.0, 800.0);
        assert!((vis - 64.0).abs() < 0.001, "vis={vis}");
        // Kartu terakhir tetap bisa dicapai: 8 lagu, total
        // 8*184-12 = 1460, max 660; di max, kartu terakhir
        // berakhir persis di tepi kanan (tanpa ruang mati).
        let total = 8.0 * step - 12.0;
        let max = (total - 800.0).max(0.0);
        assert!((max - 660.0).abs() < 0.001, "max={max}");
        let last_left = 7.0 * step - max;
        assert!((last_left + cw - 800.0).abs() < 0.001, "last_right={}", last_left + cw);
        // Playlist 3 kolom, view 800: card 233,33, step
        // 245,33; kartu ke-4 mulai di 736, kelihatan 64 juga.
        let pcw = strip_card_w(800.0, 3);
        assert!((pcw - 233.333_33).abs() < 0.01, "pcw={pcw}");
        let pstep = pcw + 12.0;
        let (pvis, _) = strip_card_reveal(3.0 * pstep, pcw, 0.0, 800.0);
        assert!((pvis - 64.0).abs() < 0.01, "pvis={pvis}");
    }

    #[test]
    fn strip_tanpa_snap_parsial_kedua_tepi_di_tengah_slide() {
        // v0.1.56 fix batch 9 (item 6): TANPA snap — tidak ada
        // lagi rest setengah-step batch 8 (R4); scroll berhenti
        // di mana pun, parsial kiri/kanan ikut posisi scroll
        // apa adanya, kayak Resona (offset diam arbitrary).
        // S1 baru: card 172, step 184, view 800.
        let cw = strip_card_w(800.0, 4);
        let step = cw + 12.0;
        // Tengah slide chevron 0 -> 184 (t=700ms dari 1400,
        // scroll 92): kiri #1 80px, kanan #5 156px — parsial
        // di KEDUA tepi, bukan cuma kanan.
        let mid = strip_anim_pos(0.0, step, 700, 1400);
        assert!((mid - 92.0).abs() < 0.001, "mid={mid}");
        let (lvis, _) = strip_card_reveal(0.0 - mid, cw, 0.0, 800.0);
        assert!((lvis - 80.0).abs() < 0.001, "lvis={lvis}");
        let (rvis, _) = strip_card_reveal(4.0 * step - mid, cw, 0.0, 800.0);
        assert!((rvis - 156.0).abs() < 0.001, "rvis={rvis}");
        // Akhir slide (scroll 184, tepat 1 step): kartu #1
        // sudah hilang, #6 masuk 64px (= peek) — chevron
        // geser tepat 1 step, tanpa rest.
        let (evis, _) = strip_card_reveal(5.0 * step - step, cw, 0.0, 800.0);
        assert!((evis - 64.0).abs() < 0.001, "evis={evis}");
        let (xvis, _) = strip_card_reveal(0.0 - step, cw, 0.0, 800.0);
        assert_eq!(xvis, 0.0);
    }

    #[test]
    fn slide_pill_alpha_lebih_transparan_dan_fade_animasi() {
        // v0.1.56 fix batch 8: revisi Mr Wan 2026-12-17 04:15
        // WIB ("chevron sama pillnya dibuat lebih transparan
        // lagi") — default 0,72/0,90 -> 0,45/0,75, hover
        // 0,95/1,0 -> 0,75/1,0. R5: selama animasi bg -> 0,25,
        // glyph ikut diskala rasio yang sama.
        // v0.1.56 fix batch 9b: revisi Mr Wan 2026-12-17 09:37
        // WIB ("pill chevron lebih disamarkan lagi") —
        // default 0,45/0,75 -> 0,25/0,60, hover TETAP
        // 0,75/1,0. Dari diam, fade animasi (bg -> 0,25)
        // sudah sama dengan bg diam — glyph tetap 0,60.
        // fix18 (Mr Wan 2026-12-20 07:50 WIB, "chevron
        // pudar, muncul pas hover doang"): di luar strip
        // pill SEMBUNYI (0,0); hover strip = pudar
        // (0,25/0,60); hover pill = naik sedikit (0,45/
        // 0,75) — terang lama (0,75/1,0) tidak ada lagi.
        assert_eq!(slide_pill_alpha(false, false), (0.0, 0.0));
        assert_eq!(slide_pill_alpha(false, true), (0.0, 0.0));
        assert_eq!(slide_pill_alpha(true, false), (0.25, 0.60));
        assert_eq!(slide_pill_alpha(true, true), (0.45, 0.75));
        let (bg0, ch0) = slide_pill_anim_alpha(0.25, 0.60);
        assert_eq!(bg0, 0.25);
        assert!((ch0 - (0.60 * 0.25 / 0.25)).abs() < 0.001, "ch0={ch0}");
        // fix18: dari hover pill (0,45/0,75), fade animasi
        // (bg -> 0,25) ikut meredupkan glyph ke ~0,42.
        let (bg, ch) = slide_pill_anim_alpha(0.45, 0.75);
        assert_eq!(bg, 0.25);
        assert!((ch - (0.75 * 0.25 / 0.45)).abs() < 0.001, "ch={ch}");
        assert_eq!(slide_pill_anim_alpha(0.0, 0.0), (0.0, 0.0));
    }

    #[test]
    fn slide_pill_gradient_transparan_ke_kartu_gelap_ke_tepi() {
        // fix23 (keputusan desain Mr Wan 2026-12-20 11:02
        // WIB, "untuk chevronnya yang ke arah card itu
        // transparansinya 100% cuy, jadi nyatu gitu..
        // terus ke paling tepi baru agak gelap.."):
        // latar pill digradasi horizontal — sisi
        // menghadap kartu alpha 0, tepi luar gelap tipis
        // alpha = bg_a hover fix18 (0,25 di atas strip,
        // 0,45 di atas pill). Alpha hover fix18 TETAP
        // (bukan keputusan lama terima 0,45/0,75 apa
        // adanya vs redupin ke ~0,35/0,65 — instruksi
        // baru ini yang dipakai).
        // Ujung-ujung: pill kiri gelap di kiri,
        // transparan di kanan (menghadap kartu); pill
        // kanan sebaliknya.
        assert_eq!(slide_pill_gradient_ends(true, 0.25), (0.25, 0.0));
        assert_eq!(slide_pill_gradient_ends(false, 0.25), (0.0, 0.25));
        assert_eq!(slide_pill_gradient_ends(true, 0.45), (0.45, 0.0));
        assert_eq!(slide_pill_gradient_ends(false, 0.45), (0.0, 0.45));
        // Sembunyi (di luar strip, bg 0) = gradasi 0
        // di kedua ujung — tidak ada latar sama sekali.
        assert_eq!(slide_pill_gradient_ends(true, 0.0), (0.0, 0.0));
        assert_eq!(slide_pill_gradient_ends(false, 0.0), (0.0, 0.0));
        // Ujung luar gradasi = alpha hover fix18 yang
        // sama (bukan nilai baru): hover strip 0,25,
        // hover pill 0,45.
        for pill_hover in [false, true] {
            let (bg_a, _) = slide_pill_alpha(true, pill_hover);
            let (a_l, a_r) = slide_pill_gradient_ends(true, bg_a);
            assert_eq!(a_l, bg_a);
            assert_eq!(a_r, 0.0);
            let (b_l, b_r) = slide_pill_gradient_ends(false, bg_a);
            assert_eq!(b_l, 0.0);
            assert_eq!(b_r, bg_a);
        }
        // Bukti piksel: simulasi interpolasi linear D2D
        // (dua stop + CLAMP) sepanjang lebar pill 40px —
        // ukur alpha tiap piksel. Pill kiri, bg 0,25:
        // piksel tepi luar gelap (~0,25), piksel tepi
        // kartu nyaris 0 (< 0,02), tengah ~0,125,
        // menurun monoton ke arah kartu.
        let w = SLIDE_PILL_W as usize; // 40
        let bg_a = 0.25f32;
        let (a0, a1) = slide_pill_gradient_ends(true, bg_a);
        let mut prev = f32::MAX;
        for i in 0..w {
            let t = (i as f32 + 0.5) / w as f32;
            let a = a0 + (a1 - a0) * t;
            assert!(a <= prev + 0.001, "piksel {i} naik: {a} > {prev}");
            prev = a;
            if i == 0 {
                assert!((a - 0.25).abs() < 0.01, "piksel tepi luar={a}");
            }
            if i == w / 2 {
                assert!((a - 0.125).abs() < 0.01, "piksel tengah={a}");
            }
            if i == w - 1 {
                assert!(a < 0.02, "piksel tepi kartu={a}");
            }
        }
        // Pill kanan, bg 0,45: cermin — naik monoton,
        // piksel tepi kartu < 0,02, tepi luar ~0,45.
        let (b0, b1) = slide_pill_gradient_ends(false, 0.45);
        let mut prev = f32::MIN;
        for i in 0..w {
            let t = (i as f32 + 0.5) / w as f32;
            let a = b0 + (b1 - b0) * t;
            assert!(a >= prev - 0.001, "piksel {i} turun: {a} < {prev}");
            prev = a;
            if i == 0 {
                assert!(a < 0.02, "piksel tepi kartu={a}");
            }
            if i == w - 1 {
                assert!((a - 0.45).abs() < 0.01, "piksel tepi luar={a}");
            }
        }
    }

    #[test]
    fn strip_peel_menyempit_tanpa_redup_di_tepi() {
        // v0.1.50 (APK revealRow): kartu penuh di dalam =
        // alpha 1; setengah kelihatan = lebar separuh, alpha
        // TETAP 1,0 (v0.1.56 fix batch 9, spek §27: alpha
        // tepi dihapus — kartu tepi terang penuh kayak Resona);
        // di luar = lebar 0, alpha tetap 1,0.
        assert_eq!(strip_card_reveal(100.0, 180.0, 100.0, 900.0), (180.0, 1.0));
        assert_eq!(strip_card_reveal(10.0, 180.0, 100.0, 900.0), (90.0, 1.0));
        assert_eq!(strip_card_reveal(950.0, 180.0, 100.0, 900.0), (0.0, 1.0));
        // Parallax DIHAPUS batch 9 (spek §27): tidak ada lagi
        // geser cover pas drag — cover nempel 1:1 ke kartu.
    }

    #[test]
    fn peel_rects_lebar_tepi_vs_tengah_tinggi_gap_tetap_cover_clip() {
        // v0.1.56 fix batch 4 (spek §10 + APK v6/v7 + video
        // referensi frame demi frame): kartu tepi cuma
        // menyempit LEBAR-nya (terpotong viewport), tinggi +
        // gap tetap. v0.1.56 fix batch 9 (spek §27): cover
        // CENTER_CROP ke rect kelihatan (tengah cover ==
        // tengah rect kelihatan), alpha selalu 1,0, tanpa
        // parallax.
        let (r, cov, vis, a) = peel_rects(200.0, 100.0, 180.0, 100.0, 900.0);
        // Tengah, penuh kelihatan: cover == rect kartu.
        assert_eq!(r, (200.0, 100.0, 380.0, 280.0));
        assert_eq!(cov, (200.0, 100.0, 380.0, 280.0));
        assert_eq!(vis, 180.0);
        assert_eq!(a, 1.0);
        // Setengah keluar kiri: rect layout TETAP penuh
        // (lebar 180, tinggi 180), kelihatan separuh, alpha 1,0.
        let (r, cov, vis, a) = peel_rects(10.0, 100.0, 180.0, 100.0, 900.0);
        assert_eq!(r, (10.0, 100.0, 190.0, 280.0));
        assert_eq!(vis, 90.0);
        assert_eq!(a, 1.0);
        // Cover selebar kartu penuh (180), TENGAHNYA di tengah
        // rect kelihatan [100..190] = 145 — bukan nempel ke
        // kartu (tengah kartu 100) dan bukan parallax.
        assert_eq!(cov, (55.0, 100.0, 235.0, 280.0));
        assert_eq!(cov.2 - cov.0, 180.0);
        assert_eq!((cov.0 + cov.2) / 2.0, 145.0);
        // Celah di tepi kanan: kelihatan 20px, alpha tetap 1,0.
        let (_, cov, vis, a) = peel_rects(880.0, 100.0, 180.0, 100.0, 900.0);
        assert_eq!(vis, 20.0);
        assert_eq!(a, 1.0);
        assert_eq!((cov.0 + cov.2) / 2.0, 890.0); // tengah [880..900]
        // Di luar viewport: vis 0, alpha tetap 1,0.
        let (_, _, vis, a) = peel_rects(950.0, 100.0, 180.0, 100.0, 900.0);
        assert_eq!((vis, a), (0.0, 1.0));
        // Gap tetap: dua kartu bersebelahan jarak layout-nya
        // tetap card_w + GAP walau satu di tepi.
        let (r0, _, _, _) = peel_rects(100.0, 100.0, 180.0, 100.0, 900.0);
        let (r1, _, _, _) = peel_rects(100.0 + 180.0 + 12.0, 100.0, 180.0, 100.0, 900.0);
        assert_eq!(r1.0 - r0.0, 192.0);
        assert_eq!(r1.2 - r1.0, r0.2 - r0.0); // lebar sama
        assert_eq!(r1.3 - r1.1, r0.3 - r0.1); // tinggi sama
    }

    #[test]
    fn peel_rects_cover_center_di_rect_kelihatan() {
        // v0.1.56 fix batch 9 (spek §27, "alignnya ttp
        // tengah"): FORMULA cover_center == vis_center di
        // semua posisi — cover selebar kartu penuh, tengahnya
        // di tengah rect kelihatan, terpotong clip. Yang
        // diassert FORMULA-nya, bukan piksel video persis.
        // (a) Kartu utuh: tengah cover == tengah kartu.
        let (_, cov, vis, a) = peel_rects(200.0, 100.0, 180.0, 100.0, 900.0);
        assert_eq!(vis, 180.0);
        assert_eq!((cov.0 + cov.2) / 2.0, 290.0);
        assert_eq!(cov.2 - cov.0, 180.0);
        assert_eq!(a, 1.0);
        // (b) Kartu setengah keluar kiri: rect kelihatan
        // [100..190], pusat 145.
        let (_, cov, vis, a) = peel_rects(10.0, 100.0, 180.0, 100.0, 900.0);
        assert_eq!(vis, 90.0);
        assert_eq!((cov.0 + cov.2) / 2.0, 145.0);
        assert_eq!(cov.2 - cov.0, 180.0);
        assert_eq!(a, 1.0);
        // (c) Kartu setengah keluar kanan: rect kelihatan
        // [810..900], pusat 855.
        let (_, cov, vis, a) = peel_rects(810.0, 100.0, 180.0, 100.0, 900.0);
        assert_eq!(vis, 90.0);
        assert_eq!((cov.0 + cov.2) / 2.0, 855.0);
        assert_eq!(cov.2 - cov.0, 180.0);
        assert_eq!(a, 1.0);
        // (d) Celah sempit 108px dari kartu 240px (kasus
        // terukur Resona §27: jendela foto [72..180] dari
        // 240 = TENGAH, subjek utuh di tengah celah):
        // kartu [-132..108], kelihatan [0..108], pusat 54.
        let (_, cov, vis, a) = peel_rects(-132.0, 100.0, 240.0, 0.0, 800.0);
        assert_eq!(vis, 108.0);
        assert_eq!((cov.0 + cov.2) / 2.0, 54.0);
        assert_eq!(cov, (-66.0, 100.0, 174.0, 340.0));
        assert_eq!(cov.2 - cov.0, 240.0);
        assert_eq!(a, 1.0);
        // Label: alpha selalu 1,0 — fade label DIHAPUS
        // batch 9; label digambar alpha 1,0 (brush dikali
        // alpha peel_rects, yang di sini selalu 1,0) dan
        // di-clip ke rect kelihatan oleh clip strip.
    }

    #[test]
    fn fix22_peel_rect_kartu_tepi_sudutnya_di_luar_layar() {
        // fix22 (akar kartu "masih belum rounded" di strip
        // kategori Browse, screenshot Mr Wan 11:00 WIB):
        // peel_rects mengembalikan rect kartu PENUH — kartu
        // yang tersingkap di tepi viewport punya sudut ASLI
        // di luar layar; clip kartu sendiri membulatkan sudut
        // itu, jadi sudut yang KELIHATAN di tepi viewport
        // ditentukan clip STRIP. Strip yang clip-nya masih
        // kotak (PushAxisAlignedClip) = sudut tepi kotak.
        // Tes ini mengunci kontraknya: rect layout kartu
        // tepi melewati tepi viewport.
        let (r, _, vis, _) = peel_rects(10.0, 100.0, 180.0, 100.0, 900.0);
        assert_eq!(r, (10.0, 100.0, 190.0, 280.0));
        assert!(r.0 < 100.0, "sudut kiri kartu di luar viewport");
        assert_eq!(vis, 90.0);
        let (r, _, vis, _) = peel_rects(880.0, 100.0, 180.0, 100.0, 900.0);
        assert_eq!(r, (880.0, 100.0, 1060.0, 280.0));
        assert!(r.2 > 900.0, "sudut kanan kartu di luar viewport");
        assert_eq!(vis, 20.0);
    }

    #[test]
    fn fix22_dropdown_panel_ringkas() {
        // fix22: dropdown Theme + Kualitas streaming
        // dipadatkan — header 28 (dulu 40), baris 36 (dulu
        // 48), padding bawah 8 (tetap). Theme 4 baris:
        // 240 -> 180; Kualitas 3 baris: 192 -> 144.
        // Panel juga menyempit 300 -> 280 (draw.rs).
        assert_eq!(dropdown_panel_h(28.0, 36.0, 4.0, 8.0), 180.0);
        assert_eq!(dropdown_panel_h(28.0, 36.0, 3.0, 8.0), 144.0);
        // Angka lama (jangan balik tanpa sengaja):
        assert_eq!(dropdown_panel_h(40.0, 48.0, 4.0, 8.0), 240.0);
        assert_eq!(dropdown_panel_h(40.0, 48.0, 3.0, 8.0), 192.0);
    }

    #[test]
    fn peel_strip_rects_disjoint_gap_tetap() {
        // v0.1.56 fix batch 5 ITEM 7: strip 6 kartu di
        // beberapa posisi scroll — rect layout kartu
        // bersebelahan TIDAK PERNAH overlap: jaraknya tetap
        // GAP, lebar/tinggi sama (peel cuma memotong
        // kelihatan, bukan menggeser layout).
        let card_w = 180.0;
        let gap = 12.0;
        for scroll in [0.0, 50.0, 115.0, 192.0, 300.0, 500.0] {
            let mut prev: Option<(f32, f32, f32, f32)> = None;
            for i in 0..6 {
                let left = 100.0 + i as f32 * (card_w + gap) - scroll;
                let (r, _, vis, _) = peel_rects(left, 100.0, card_w, 100.0, 900.0);
                // Lebar/tinggi layout tetap walau menyempit kelihatan.
                assert_eq!(r.2 - r.0, card_w, "scroll={scroll} i={i}");
                assert_eq!(r.3 - r.1, card_w, "scroll={scroll} i={i}");
                if vis > 0.0 {
                    if let Some(p) = prev {
                        // Disjoint: kartu ini mulai tepat GAP
                        // sesudah kartu sebelumnya berakhir.
                        assert!(
                            (r.0 - p.2 - gap).abs() < 0.001,
                            "scroll={scroll} r0={} p2={}",
                            r.0,
                            p.2
                        );
                        assert!(r.0 >= p.2, "overlap scroll={scroll}");
                    }
                    prev = Some(r);
                }
            }
        }
    }

    #[test]
    fn peel_label_rects_di_dalam_kartu() {
        // v0.1.56 fix batch 5 ITEM 7: label tidak boleh
        // keluar dari kartu yang menyempit — rect judul +
        // artis selalu di dalam rect kartu (DrawText CLIP
        // memotong ke rect ini, bukan ke rect strip).
        for left in [-150.0, 10.0, 200.0, 880.0] {
            let (r, _, _, _) = peel_rects(left, 100.0, 180.0, 100.0, 900.0);
            let (title, artist) = peel_label_rects(r);
            for lr in [title, artist] {
                assert!(
                    lr.0 >= r.0 && lr.2 <= r.2,
                    "label x keluar kartu: {lr:?} vs {r:?}"
                );
                assert!(
                    lr.1 >= r.1 && lr.3 <= r.3,
                    "label y keluar kartu: {lr:?} vs {r:?}"
                );
            }
            // Judul di atas artis, tidak tumpang tindih.
            assert!(title.3 <= artist.1);
        }
    }

    #[test]
    fn titlebar_akun_di_samping_minimize() {
        // v0.1.50 (Mr Wan 21:44 WIB): [Pengaturan][Login]
        // [Min][Max][Close], sel 46px sejajar, tanpa celah.
        // v0.1.53 (Mr Wan 04:15 WIB): Login DIHAPUS dari
        // titlebar (cuma di Settings) — tinggal [settings]
        // [Min][Max][Close], settings berakhir tepat di minimize.
        let s = titlebar_account_rects(1280.0);
        assert_eq!(s, (1096.0, 0.0, 1142.0, 40.0));
        assert_eq!(s.2, 1280.0 - 138.0);
    }

    #[test]
    fn np_cover_skala_lebar_panel_dan_scroll() {
        // v0.1.50: cover selebar isi panel (panel-32), tanpa
        // cap tinggi — panel bisa discroll, jadi cover boleh
        // setinggi apa pun. Panel 280 -> cover 248.
        assert_eq!(np_cover_w(280.0), 248.0);
        assert_eq!(np_cover_w(428.0), 396.0);
        assert_eq!(np_cover_w(100.0), 120.0);
        // Scroll: isi muat = 0; isi lebih = selisih.
        assert_eq!(np_scroll_max(400.0, 600.0), 0.0);
        assert_eq!(np_scroll_max(900.0, 600.0), 300.0);
    }

    #[test]
    fn queue_di_bawah_kartu_now_playing_bukan_nimpa() {
        // v0.1.52 (Mr Wan 02:20 WIB): "queue itu bukan
        // nambah di now playing tapi nimpa di card now
        // playing" — 0.1.50/51 "Open queue" scroll-lompat
        // ke header antrean, mendorong cover+judul+Next
        // keluar clip (queue2-51.png: panel cuma antrean).
        // Invarian alir: header antrean mulai TEPAT di
        // bawah kartu NP (cover + 78 judul + 108 Next),
        // tidak pernah di atas / menimpa bagian mana pun.
        for cov in [120.0, 248.0, 294.0, 396.0] {
            assert_eq!(np_queue_top(cov), np_card_bottom(cov));
            assert!(np_queue_top(cov) > cov);
            assert!(np_queue_top(cov) > cov + 78.0);
        }
        // Kasus live 0.1.51 (panel 326, cover 294): nilai
        // lompat scroll lama = 472px = persis tinggi kartu
        // NP — sesudah lompat, cover di y=-420..-126 (clip
        // mulai 52), kartu hilang total. Scroll 0 = kartu
        // utuh, antrean di bawahnya. v0.1.54: celah Next ->
        // Queue 16 -> 24 (total kartu 108), nilai jadi 480.
        assert_eq!(np_queue_top(294.0), 480.0);
        assert_eq!(np_card_bottom(294.0), 480.0);
    }

    #[test]
    fn queue_expand_penuh_duabelas_baris_tanpa_scroll() {
        // v0.1.55 Opsi B: mode expand = Queue sendiri,
        // pitch dirapatkan 52 -> 44 supaya >=12 baris
        // kelihatan penuh tanpa scroll di viewport live.
        // Jendela 1312x801: view_h = 801-40-84-16-52 = 609.
        assert_eq!(np_queue_pitch(false), 52.0);
        assert_eq!(np_queue_pitch(true), 44.0);
        assert_eq!(np_queue_expanded_rows(609.0), 12);
        assert!(np_queue_expanded_rows(609.0) >= 12);
        // 20 lagu expand: kartu 44+20*44=924, muat 12
        // baris + scroll sisa 8; normal tetap 44+20*52.
        assert_eq!(np_queue_section_h(20, false, true), 924.0);
        assert_eq!(np_queue_section_h(20, false, false), 1084.0);
        assert_eq!(np_queue_section_h(20, true, true), 44.0);
        assert_eq!(np_queue_section_h(0, false, true), 80.0);
        assert_eq!(np_queue_expanded_rows(300.0), 5);
        assert_eq!(np_queue_expanded_rows(40.0), 0);
    }

    #[test]
    fn menu_titik_tiga_dua_baris_tinggi_96() {
        // 0.1.56 fix batch 5 ITEM 5: "Fullscreen" keluar
        // dari menu titik-tiga (duplikat tombol player bar),
        // tinggal Sleep timer + Mini player.
        // Batch 14 (port Space, popup dirapatkan): padding
        // 4 atas+bawah — 2 baris = 8 + 2*44 = 96 (dulu 104).
        assert_eq!(more_menu_h(2), 96.0);
        assert_eq!(more_menu_h(3), 140.0);
        assert_eq!(more_menu_h(5), 228.0);
        assert_eq!(more_menu_h(0), 8.0);
    }

    #[test]
    fn dropdown_preview_bukan_angka_148_paten() {
        // v0.1.50 ("ikon preview di atas search bar tidak
        // berfungsi"): angka 148 hardcode cuma benar kalau
        // pill "Putar semua" persis 148px. Pill lebih lebar
        // = dropdown menimpa pill (klik Putar semua malah
        // buka menu List/Card).
        assert!(!detail_dropdown_overlaps_playall(148.0));
        assert!(!detail_dropdown_overlaps_playall(140.0));
        assert!(detail_dropdown_overlaps_playall(149.0));
        assert!(detail_dropdown_overlaps_playall(160.0));
    }

    #[test]
    fn home_0156_empat_kolom_semua_state() {
        // 0.1.56 (mock OASIS-REFIX.svg): LaguCard Home TETAP
        // 4 kolom di S1/S2/S3 window 1312 — konten 832 (rail
        // 176 + NP 272) / 1112 (NP ketutup) / 1224 (rail ciut
        // 64 + NP ketutup). Cap 4 HANYA Home (draw_home
        // pakai max_cols=4); detail tetap maks 5.
        // Kartu fluid ikut konten: 191 / 261 / 289.
        for (w, want_w) in [(832.0f32, 191.0), (1112.0, 261.0), (1224.0, 289.0)] {
            let cols = card_cols(w, 180.0, 4);
            assert_eq!(cols, 4, "lebar konten {w}");
            assert!((card_w(w, cols) - want_w).abs() < 0.5, "kartu {w}");
            let last_right = 16.0 + (cols - 1) as f32 * (card_w(w, cols) + 12.0) + card_w(w, cols);
            assert_eq!(last_right, w - 16.0);
        }
    }

    #[test]
    fn header_artis_judul_kiri_link_kanan_tidak_tabrakan() {
        // 0.1.56 fix batch 4 (Mr Wan 04:35 WIB, teks di atas
        // teks): judul "Recommended artists" kiri + link
        // "Lihat artis" kanan. Lebar konten Home = window -
        // rail 176 - NP 272 - celah: 1312 -> 832, 1920 ->
        // 1440 (draw.rs main_x/list_w). Lebar teks batas
        // atas longgar (runtime diukur text_w: f15b judul
        // ~200px, f13b link ~90px di Segoe UI).
        for content_w in [832.0f32, 1440.0] {
            let (t, l) = artists_header_rects(0.0, content_w, 0.0, 200.0, 90.0);
            assert_eq!(t.0, 16.0, "judul mulai di PAD, konten {content_w}");
            assert_eq!(l.2, content_w - 16.0, "link nempel tepi kanan isi");
            assert_eq!(l.0, content_w - 16.0 - 90.0);
            assert!(t.2 + 12.0 <= l.0, "judul-link gap >= GAP 12, konten {content_w}");
            assert_eq!(t.3 - t.1, 32.0);
            assert_eq!(l.3 - l.1, 32.0);
        }
    }

    #[test]
    fn header_artis_judul_panjang_tetap_tidak_nimpa_link() {
        // Judul selebar apa pun (mis. font scale besar):
        // rect judul dijepit di link_left - GAP, teks
        // ter-clip rect-nya, link utuh tidak ketutup.
        let (t, l) = artists_header_rects(0.0, 832.0, 0.0, 700.0, 90.0);
        assert!(t.2 + 12.0 <= l.0);
        assert_eq!(l.0, 832.0 - 16.0 - 90.0);
        assert_eq!(l.2 - l.0, 90.0, "link tidak terpotong");
    }

    #[test]
    fn tooltip_di_atas_kalau_muat() {
        // Baris tengah window (hit window 400..440, win
        // 1280x720, titlebar 40): di atas, y = 400-40-32.
        let (x, y, below) = tooltip_place(400.0, 440.0, 100.0, 640.0, 1280.0, 720.0, 40.0);
        assert_eq!((x, y, below), (590.0, 328.0, false));
        // x dijepit di dalam window (mouse di tepi kiri/kanan).
        assert_eq!(
            tooltip_place(400.0, 440.0, 100.0, 10.0, 1280.0, 720.0, 40.0).0,
            4.0
        );
        assert_eq!(
            tooltip_place(400.0, 440.0, 100.0, 1270.0, 1280.0, 720.0, 40.0).0,
            1176.0
        );
    }

    #[test]
    fn tooltip_balik_bawah_di_zona_header_atas() {
        // Tombol titlebar (hit window 6..34): posisi atas
        // (-66) masuk titlebar -> balik bawah, y = 34+8.
        assert_eq!(
            tooltip_place(6.0, 34.0, 80.0, 214.0, 1280.0, 720.0, 40.0),
            (174.0, 42.0, true)
        );
        // Baris cari Home (hit konten 72..116 = window
        // 112..156): y_atas 40 < 40+32 -> balik bawah,
        // y = 156+8 (di atas chips, bukan sapaan).
        assert_eq!(
            tooltip_place(112.0, 156.0, 120.0, 640.0, 1280.0, 720.0, 40.0),
            (580.0, 164.0, true)
        );
        // Dropdown detail (hit konten 14..54 = window
        // 54..94): y_atas -18 -> balik bawah, y = 94+8.
        assert_eq!(
            tooltip_place(54.0, 94.0, 130.0, 1150.0, 1280.0, 720.0, 40.0),
            (1085.0, 102.0, true)
        );
    }

    #[test]
    fn tooltip_bawah_tidak_muat_balik_ke_atas() {
        // Hit atas tapi window pendek sekali sehingga bawah
        // pun tidak muat (y_bawah+24 > h-4): balik ke atas
        // dijepit >= 4, bukan keluar window.
        let (x, y, below) = tooltip_place(6.0, 34.0, 80.0, 100.0, 400.0, 60.0, 40.0);
        assert!(!below);
        assert_eq!((x, y), (60.0, 4.0));
    }

    #[test]
    fn codec_dari_mime_innertube_dan_ambigu_jadi_none() {
        // Batch 12 W1: mime asli innertube selalu bawa codecs=.
        assert_eq!(
            codec_from_mime("audio/mp4; codecs=\"mp4a.40.2\""),
            Some("AAC")
        );
        assert_eq!(codec_from_mime("audio/webm; codecs=\"opus\""), Some("Opus"));
        assert_eq!(
            codec_from_mime("audio/webm; codecs=\"vorbis\""),
            Some("Vorbis")
        );
        assert_eq!(codec_from_mime("audio/mpeg"), Some("MP3"));
        // Ambigu (tanpa codecs=): jangan tebak — None = "—".
        assert_eq!(codec_from_mime("audio/mp4"), None);
        assert_eq!(codec_from_mime("audio/webm"), None);
        assert_eq!(codec_from_mime(""), None);
        // Cadangan itag: hanya itag audio yang map-nya mapan.
        assert_eq!(codec_from_itag(140), Some("AAC"));
        assert_eq!(codec_from_itag(251), Some("Opus"));
        assert_eq!(codec_from_itag(171), Some("Vorbis"));
        assert_eq!(codec_from_itag(137), None);
        assert_eq!(codec_from_itag(0), None);
    }

    #[test]
    fn format_stream_datum_kosong_jadi_strip() {
        assert_eq!(format_bitrate(Some(128_000)), "128 kbps");
        assert_eq!(format_bitrate(Some(129_024)), "129 kbps");
        assert_eq!(format_bitrate(None), "—");
        assert_eq!(format_bitrate(Some(0)), "—");
        assert_eq!(format_sample_rate(Some(44_100)), "44.1 kHz");
        assert_eq!(format_sample_rate(Some(48_000)), "48 kHz");
        assert_eq!(format_sample_rate(None), "—");
        assert_eq!(format_bit_depth(Some(16)), "16-bit");
        assert_eq!(format_bit_depth(Some(24)), "24-bit");
        assert_eq!(format_bit_depth(None), "—");
    }

    #[test]
    fn stream_rows_enam_baris_urutan_tetap_dan_jujur() {
        // Batch 12 W1: stream AAC 128k 44.1kHz, bit depth
        // tidak tersedia dari engine (stream) = "—".
        let rows = stream_rows(Some("AAC"), Some(128_000), Some(44_100), None, None);
        assert_eq!(rows.len(), NP_PIPELINE_ROWS);
        assert_eq!(rows[0], ("Codec", "AAC".to_string()));
        assert_eq!(rows[1], ("Bitrate", "128 kbps".to_string()));
        assert_eq!(rows[2], ("Sample rate", "44.1 kHz".to_string()));
        assert_eq!(rows[3], ("Bit depth", "—".to_string()));
        assert_eq!(rows[4], ("Decoder", "Symphonia (rodio)".to_string()));
        assert_eq!(rows[5], ("Output", "—".to_string()));
        // Tidak ada stream sama sekali: semua "—" kecuali decoder.
        let rows = stream_rows(None, None, None, None, Some("Speaker (default sistem)"));
        assert_eq!(rows[0].1, "—");
        assert_eq!(rows[4].1, "Symphonia (rodio)");
        assert_eq!(rows[5].1, "Speaker (default sistem)");
        // Tinggi kartu turunan jumlah baris.
        assert_eq!(np_pipeline_card_h(), 140.0);
    }

    #[test]
    fn replay_section_dari_judul_riwayat_case_insensitive() {
        // Batch 12 W1: sumber "Dengarkan lagi" = seksi
        // Riwayat server yang sudah ada, bukan data baru.
        let secs = vec![
            crate::model::HomeSection {
                title: "Mix buat kamu".into(),
                ..Default::default()
            },
            crate::model::HomeSection {
                title: "Riwayat putar".into(),
                ..Default::default()
            },
        ];
        assert_eq!(replay_section_index(&secs), Some(1));
        let secs = vec![crate::model::HomeSection {
            title: "RIWAYAT".into(),
            ..Default::default()
        }];
        assert_eq!(replay_section_index(&secs), Some(0));
        let secs: Vec<crate::model::HomeSection> = vec![];
        assert_eq!(replay_section_index(&secs), None);
    }

    #[test]
    fn poster_layout_cover_tengah_judul_artis_di_bawah() {
        // Batch 12 W1: jendela live 1312x801 — cover 524.8
        // (40% lebar), tidak nabrak dropdown (atas 56)
        // atau seek (bawah ch-92 = 709).
        let (ct, side, tt, at) = poster_layout(1312.0, 801.0);
        assert!((side - 524.8).abs() < 0.01, "side={side}");
        assert!(ct >= 64.0, "cover_top={ct}");
        assert!((tt - (ct + side + 16.0)).abs() < 0.01);
        assert!((at - (tt + 48.0)).abs() < 0.01);
        assert!(at + 28.0 <= 801.0 - 92.0, "artist bottom={}", at + 28.0);
        // Jendela kecil: cover dijepit 96, tidak negatif.
        let (_, side2, _, _) = poster_layout(640.0, 480.0);
        assert!(side2 >= 96.0);
    }
}
