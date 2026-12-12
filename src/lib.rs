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
