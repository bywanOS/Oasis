//! Server HTTP lokal kecil buat tes unit (HANYA cfg(test)):
//! melayani Range request atas body tetap, tanpa jaringan luar.
//! Dipakai tes prefetch (range_reader) + validasi 1 MiB
//! (innertube). Tiap respons `Connection: close` supaya
//! ureq buka koneksi baru per request — sederhana dan
//! deterministik; thread server dilepas (daemon) saat
//! proses tes selesai.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Satu request yang dicatat server — bukti prefetch:
/// kapan chunk diminta vs kapan reader selesai memakainya.
#[derive(Clone, Debug)]
pub struct SeenRequest {
    pub start: u64,
    pub at: Instant,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// 206 dengan range yang diminta.
    Normal,
    /// 206 tapi tiap respons ditahan `delay_ms`.
    Slow(u64),
    /// Selalu 403.
    Forbidden,
    /// `n` request pertama 500, sesudahnya normal.
    FailFirst(u32),
}

pub struct TestServer {
    pub port: u16,
    seen: Arc<Mutex<Vec<SeenRequest>>>,
    mode: Arc<Mutex<Mode>>,
    body_len: u64,
    failed: Arc<AtomicU32>,
}

impl TestServer {
    /// Body deterministik: byte ke-i = (i % 251) sebagai u8.
    pub fn body_byte(i: u64) -> u8 {
        (i % 251) as u8
    }

    pub fn start(body_len: u64, mode: Mode) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind test server");
        let port = listener.local_addr().expect("port test server").port();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let mode = Arc::new(Mutex::new(mode));
        let failed = Arc::new(AtomicU32::new(0));
        let s_seen = seen.clone();
        let s_mode = mode.clone();
        let s_failed = failed.clone();
        std::thread::Builder::new()
            .name("test-http".into())
            .spawn(move || {
                for stream in listener.incoming() {
                    match stream {
                        Ok(s) => {
                            let seen = s_seen.clone();
                            let mode = s_mode.clone();
                            let failed = s_failed.clone();
                            std::thread::Builder::new()
                                .name("test-http-conn".into())
                                .spawn(move || {
                                    handle(s, body_len, seen, mode, failed);
                                })
                                .ok();
                        }
                        Err(_) => break,
                    }
                }
            })
            .ok();
        Self {
            port,
            seen,
            mode,
            body_len,
            failed,
        }
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}/audio", self.port)
    }

    pub fn body_len(&self) -> u64 {
        self.body_len
    }

    pub fn set_mode(&self, mode: Mode) {
        if let Ok(mut m) = self.mode.lock() {
            *m = mode;
        }
        self.failed.store(0, Ordering::SeqCst);
    }

    pub fn seen(&self) -> Vec<SeenRequest> {
        self.seen.lock().map(|g| g.clone()).unwrap_or_default()
    }
}

fn handle(
    mut stream: TcpStream,
    body_len: u64,
    seen: Arc<Mutex<Vec<SeenRequest>>>,
    mode: Arc<Mutex<Mode>>,
    failed: Arc<AtomicU32>,
) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let mut buf = [0u8; 8192];
    let mut req = Vec::new();
    loop {
        match stream.read(&mut buf) {
            Ok(0) => return,
            Ok(n) => {
                req.extend_from_slice(&buf[..n]);
                if req.windows(4).any(|w| w == b"\r\n\r\n") || req.len() > 8192 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let text = String::from_utf8_lossy(&req);
    let mut start = 0u64;
    let mut end = body_len.saturating_sub(1);
    let mut has_range = false;
    // Nama header di HTTP tidak case-sensitive; ureq
    // mengirimnya huruf kecil ("range: ...").
    for line in text.lines() {
        let lower = line.to_ascii_lowercase();
        if let Some(v) = lower.strip_prefix("range:") {
            let v = v.trim();
            if let Some(r) = v.strip_prefix("bytes=") {
                if let Some((a, b)) = r.split_once('-') {
                    if let Ok(s) = a.trim().parse::<u64>() {
                        start = s;
                        has_range = true;
                        if let Ok(e) = b.trim().parse::<u64>() {
                            end = e.min(body_len.saturating_sub(1));
                        }
                    }
                }
            }
        }
    }
    if let Ok(mut g) = seen.lock() {
        g.push(SeenRequest {
            start,
            at: Instant::now(),
        });
    }
    let mode = mode.lock().map(|g| *g).unwrap_or(Mode::Normal);
    match mode {
        Mode::Slow(ms) => std::thread::sleep(Duration::from_millis(ms)),
        Mode::Forbidden => {
            let _ = stream.write_all(
                b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
            return;
        }
        Mode::FailFirst(n) => {
            let n_now = failed.fetch_add(1, Ordering::SeqCst);
            if n_now < n {
                let _ = stream.write_all(b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                return;
            }
        }
        Mode::Normal => {}
    }
    if !has_range {
        // Tanpa Range: kirim utuh (200). Jalur ini tidak
        // dipakai reader (selalu Range), tapi lengkap saja.
        let head =
            format!("HTTP/1.1 200 OK\r\nContent-Length: {body_len}\r\nConnection: close\r\n\r\n");
        let _ = stream.write_all(head.as_bytes());
        write_body(&mut stream, 0, body_len);
        return;
    }
    if start >= body_len {
        let _ = stream.write_all(
            b"HTTP/1.1 416 Range Not Satisfiable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        );
        return;
    }
    let n = end - start + 1;
    let head = format!(
        "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{end}/{body_len}\r\nContent-Length: {n}\r\nConnection: close\r\n\r\n"
    );
    let _ = stream.write_all(head.as_bytes());
    write_body(&mut stream, start, n);
}

fn write_body(stream: &mut TcpStream, start: u64, n: u64) {
    let mut chunk = [0u8; 8192];
    let mut left = n;
    let mut i = start;
    while left > 0 {
        let m = left.min(chunk.len() as u64) as usize;
        for (k, b) in chunk[..m].iter_mut().enumerate() {
            *b = TestServer::body_byte(i + k as u64);
        }
        if stream.write_all(&chunk[..m]).is_err() {
            return;
        }
        left -= m as u64;
        i += m as u64;
    }
}
