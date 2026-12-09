use std::io::{self, Read, Seek, SeekFrom};

/// Reader HTTP dengan Range request per chunk: stream YTM diputar tanpa
/// mengunduh utuh ke RAM/disk, seek = pindah posisi lalu fetch chunk baru.
/// Cache satu chunk 256 KiB: m4a ~128 kbps = ~16 KB/detik, jadi satu
/// chunk ~16 detik audio; 1 MiB lama cuma menahan RAM (audit 2026-12-10).
pub const CHUNK_SIZE: u64 = 256 * 1024;
pub struct HttpRangeReader {
    url: String,
    agent: ureq::Agent,
    len: u64,
    pos: u64,
    chunk_start: u64,
    chunk: Vec<u8>,
    chunk_size: u64,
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
                    .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "panjang stream tidak diketahui"))?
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
        })
    }

    fn fill(&mut self) -> io::Result<()> {
        if self.pos >= self.len {
            self.chunk.clear();
            self.chunk_start = self.pos;
            return Ok(());
        }
        let start = self.pos;
        let end = (start + self.chunk_size - 1).min(self.len - 1);
        let resp = self
            .agent
            .get(&self.url)
            .header("Range", &format!("bytes={start}-{end}"))
            .call()
            .map_err(io_err)?;
        // Pakai ulang alokasi chunk lama, jangan alokasi baru tiap chunk
        // (heap churn bikin Private tidak turun lagi).
        let mut buf = std::mem::take(&mut self.chunk);
        buf.clear();
        resp.into_body()
            .into_reader()
            .take(end - start + 1)
            .read_to_end(&mut buf)?;
        if buf.is_empty() {
            self.chunk = buf;
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "stream kosong"));
        }
        self.chunk = buf;
        self.chunk_start = start;
        Ok(())
    }
}

fn io_err(e: ureq::Error) -> io::Error {
    io::Error::new(io::ErrorKind::Other, e.to_string())
}

impl Read for HttpRangeReader {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.pos >= self.len {
            return Ok(0);
        }
        let in_chunk = self.pos >= self.chunk_start
            && self.pos < self.chunk_start + self.chunk.len() as u64;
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
        Ok(self.pos)
    }
}
