use std::io::{self, Read, Seek, SeekFrom};
use std::sync::{Arc, Mutex};

/// Reader HTTP dengan Range request per chunk: stream YTM diputar tanpa
/// mengunduh utuh ke RAM/disk, seek = pindah posisi lalu fetch chunk baru.
/// Cache satu chunk 256 KiB: m4a ~128 kbps = ~16 KB/detik, jadi satu
/// chunk ~16 detik audio; 1 MiB lama cuma menahan RAM (audit 2026-12-10).
pub const CHUNK_SIZE: u64 = 256 * 1024;

/// Keadaan reader yang dibaca engine buat membedakan "lagu habis
/// beneran" dari "stream putus di tengah". Bug 2026-12-10: URL client
/// tertentu balas 403 sesudah 1 MiB, decoder berhenti, player kosong,
/// dan itu dianggap lagu habis lalu auto-next padahal belum selesai.
#[derive(Clone, Default, Debug)]
pub struct ReaderStats {
    /// Semua byte sudah terkirim ke decoder (pos mencapai panjang).
    pub eof: bool,
    /// Error jaringan terakhir yang tidak bisa dipulihkan.
    pub error: Option<String>,
    /// Berapa kali URL stream diperbarui di tengah lagu.
    pub refreshes: u32,
}

pub type SharedStats = Arc<Mutex<ReaderStats>>;

pub struct HttpRangeReader {
    url: String,
    agent: ureq::Agent,
    len: u64,
    pos: u64,
    chunk_start: u64,
    chunk: Vec<u8>,
    chunk_size: u64,
    pub stats: SharedStats,
    /// Dipanggil saat server menolak (403/410, URL kedaluwarsa/dibatasi):
    /// kembalikan URL stream segar untuk lagu yang sama, reader lanjut
    /// dari posisi byte yang sama. Tanpa ini satu 403 = lagu kepotong.
    refresh: Option<Mutex<Box<dyn FnMut() -> Option<String> + Send>>>,
}

impl HttpRangeReader {
    pub fn new(url: String, content_length: Option<u64>) -> io::Result<Self> {
        let agent = crate::http_agent();
        let len = match content_length {
            Some(l) if l > 0 => l,
            _ => {
                // Probe 1 byte buat tahu total dari Content-Range.
                let resp = agent
                    .get(&url)
                    .header("Range", "bytes=0-0")
                    .call()
                    .map_err(io_err)?;
                let cr = resp
                    .headers()
                    .get("content-range")
                    .and_then(|h| h.to_str().ok())
                    .unwrap_or("")
                    .to_string();
                cr.rsplit('/')
                    .next()
                    .and_then(|s| s.trim().parse::<u64>().ok())
                    .ok_or_else(|| {
                        io::Error::new(io::ErrorKind::InvalidData, "panjang stream tidak diketahui")
                    })?
            }
        };
        Ok(Self {
            url,
            agent,
            len,
            pos: 0,
            chunk_start: u64::MAX,
            chunk: Vec::new(),
            chunk_size: CHUNK_SIZE,
            stats: Arc::new(Mutex::new(ReaderStats::default())),
            refresh: None,
        })
    }

    pub fn set_refresh(&mut self, f: Box<dyn FnMut() -> Option<String> + Send>) {
        self.refresh = Some(Mutex::new(f));
    }

    fn fill(&mut self) -> io::Result<()> {
        if self.pos >= self.len {
            self.chunk.clear();
            self.chunk_start = self.pos;
            if let Ok(mut s) = self.stats.lock() {
                s.eof = true;
            }
            return Ok(());
        }
        let start = self.pos;
        let end = (start + self.chunk_size - 1).min(self.len - 1);
        // Jaringan lambat/putus sesaat = buffering (decoder menunggu di
        // read ini), BUKAN lagu selesai. Coba ulang beberapa kali;
        // 403/410 = URL mati, minta URL segar lalu lanjut byte yang sama.
        let mut attempt = 0u32;
        let mut refreshed = false;
        loop {
            attempt += 1;
            match self.fetch_chunk(start, end) {
                Ok(buf) => {
                    if buf.is_empty() {
                        return Err(self.fail("stream kosong dari server"));
                    }
                    self.chunk = buf;
                    self.chunk_start = start;
                    // Fetch berhasil = error lama sudah pulih, jangan
                    // lengket jadi vonis "putus" di akhir lagu.
                    if let Ok(mut s) = self.stats.lock() {
                        s.error = None;
                    }
                    return Ok(());
                }
                Err(e) => {
                    let msg = e.to_string();
                    let url_dead = msg.contains("403") || msg.contains("410");
                    if url_dead && !refreshed {
                        refreshed = true;
                        if let Some(f) = self.refresh.as_ref() {
                            let new_url = f.lock().ok().and_then(|mut g| g());
                            if let Some(new_url) = new_url {
                                self.url = new_url;
                                if let Ok(mut s) = self.stats.lock() {
                                    s.refreshes += 1;
                                }
                                continue;
                            }
                        }
                    }
                    if attempt >= 4 {
                        return Err(self.fail(&format!("stream putus di tengah lagu: {msg}")));
                    }
                    std::thread::sleep(std::time::Duration::from_millis(300 * attempt as u64));
                }
            }
        }
    }

    fn fetch_chunk(&mut self, start: u64, end: u64) -> io::Result<Vec<u8>> {
        let resp = self
            .agent
            .get(&self.url)
            .header("Range", &format!("bytes={start}-{end}"))
            .call()
            .map_err(io_err)?;
        // Server yang mengabaikan Range membalas 200 + body dari byte
        // 0; kalau itu diterima sebagai chunk di `start`, audio sesudah
        // seek jadi byte lagu lain (korup/nge-lompat). Wajib 206 dan
        // Content-Range mulai persis di start yang diminta.
        let status = resp.status().as_u16();
        let cr = resp
            .headers()
            .get("content-range")
            .and_then(|h| h.to_str().ok())
            .unwrap_or("")
            .to_string();
        if !range_response_ok(status, &cr, start) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("range ditolak server: status {status} content-range {cr}"),
            ));
        }
        // Pakai ulang alokasi chunk lama, jangan alokasi baru tiap chunk
        // (heap churn bikin Private tidak turun lagi).
        let mut buf = std::mem::take(&mut self.chunk);
        buf.clear();
        let read = resp
            .into_body()
            .into_reader()
            .take(end - start + 1)
            .read_to_end(&mut buf);
        match read {
            Ok(_) => Ok(buf),
            Err(e) => {
                self.chunk = buf;
                Err(e)
            }
        }
    }

    fn fail(&self, msg: &str) -> io::Error {
        if let Ok(mut s) = self.stats.lock() {
            s.error = Some(msg.to_string());
        }
        io::Error::new(io::ErrorKind::Other, msg.to_string())
    }
}

fn io_err(e: ureq::Error) -> io::Error {
    io::Error::new(io::ErrorKind::Other, e.to_string())
}

impl Read for HttpRangeReader {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.pos >= self.len {
            if let Ok(mut s) = self.stats.lock() {
                s.eof = true;
            }
            return Ok(0);
        }
        let in_chunk =
            self.pos >= self.chunk_start && self.pos < self.chunk_start + self.chunk.len() as u64;
        if !in_chunk {
            self.fill()?;
        }
        let off = (self.pos - self.chunk_start) as usize;
        let n = out.len().min(self.chunk.len() - off);
        out[..n].copy_from_slice(&self.chunk[off..off + n]);
        self.pos += n as u64;
        Ok(n)
    }
}

impl Seek for HttpRangeReader {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        let new = match from {
            SeekFrom::Start(n) => n as i128,
            SeekFrom::End(n) => self.len as i128 + n as i128,
            SeekFrom::Current(n) => self.pos as i128 + n as i128,
        };
        if new < 0 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "seek negatif"));
        }
        self.pos = (new as u64).min(self.len);
        // Seek balik dari ujung (sesudah EOF) / dari error: stats
        // lama tidak boleh lengket. Dulu eof=true permanen, jadi
        // stream yang putus sesudah seek-balik divonis "habis" dan
        // auto-next diam-diam; error lama juga lengket walau sudah
        // pulih. Chunk yang masih memuat posisi baru tetap dipakai.
        if self.pos < self.len {
            if let Ok(mut s) = self.stats.lock() {
                s.eof = false;
                s.error = None;
            }
        }
        Ok(self.pos)
    }
}

/// Respons Range sah hanya 206 dengan Content-Range "bytes
/// start-end/total" yang start-nya persis yang diminta.
pub fn range_response_ok(status: u16, content_range: &str, want_start: u64) -> bool {
    if status != 206 {
        return false;
    }
    let Some(rest) = content_range.trim().strip_prefix("bytes ") else {
        return false;
    };
    let Some((start, _)) = rest.split_once('-') else {
        return false;
    };
    start.trim().parse::<u64>().ok() == Some(want_start)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reader(len: u64) -> HttpRangeReader {
        HttpRangeReader {
            url: "https://example.invalid/x".into(),
            agent: crate::http_agent(),
            len,
            pos: 0,
            chunk_start: u64::MAX,
            chunk: Vec::new(),
            chunk_size: CHUNK_SIZE,
            stats: Arc::new(Mutex::new(ReaderStats::default())),
            refresh: None,
        }
    }

    #[test]
    fn seek_balik_dari_eof_mereset_stats() {
        let mut r = reader(1000);
        r.seek(SeekFrom::Start(1000)).unwrap();
        let mut buf = [0u8; 4];
        assert_eq!(r.read(&mut buf).unwrap(), 0);
        assert!(r.stats.lock().unwrap().eof);
        // Seek balik: eof/error lama tidak lengket.
        r.stats.lock().unwrap().error = Some("putus".into());
        assert_eq!(r.seek(SeekFrom::Start(100)).unwrap(), 100);
        let s = r.stats.lock().unwrap();
        assert!(!s.eof, "eof harus reset sesudah seek balik");
        assert!(s.error.is_none(), "error lama harus reset");
    }

    #[test]
    fn seek_dijepit_dan_negatif_ditolak() {
        let mut r = reader(1000);
        assert_eq!(r.seek(SeekFrom::Start(999_999)).unwrap(), 1000);
        assert_eq!(r.seek(SeekFrom::End(-10)).unwrap(), 990);
        assert_eq!(r.seek(SeekFrom::Current(-40)).unwrap(), 950);
        assert!(r.seek(SeekFrom::Current(-2000)).is_err());
    }

    #[test]
    fn respons_range_harus_206_dan_start_persis() {
        assert!(range_response_ok(206, "bytes 100-200/1000", 100));
        assert!(!range_response_ok(200, "", 100), "200 = Range diabaikan");
        assert!(!range_response_ok(206, "bytes 0-200/1000", 100));
        assert!(!range_response_ok(206, "bytes abc-def/1000", 100));
        assert!(!range_response_ok(403, "", 0));
    }
}
