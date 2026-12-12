pub mod auth;
pub mod builder;
pub mod cache;
pub mod innertube;
pub mod local;
pub mod lrclib;
pub mod lrc;
pub mod model;
pub mod playback;
pub mod queue;
pub mod romanize;
pub mod range_reader;
pub mod settings;
pub mod translate;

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
            let mut tls = ureq::tls::TlsConfig::builder()
                .root_certs(ureq::tls::RootCerts::PlatformVerifier);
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
    if lum(fill) < 0.20 { (0.96, 0.95, 0.92) } else { (0.10, 0.07, 0.02) }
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
}
