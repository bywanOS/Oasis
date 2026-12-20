use std::io::{self, Read, Seek, SeekFrom};
use std::sync::mpsc::{channel, sync_channel, Receiver, Sender, SyncSender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Reader HTTP dengan Range request per chunk: stream YTM diputar tanpa
/// mengunduh utuh ke RAM/disk, seek = pindah posisi lalu fetch chunk baru.
/// Cache satu chunk 256 KiB: m4a ~128 kbps = ~16 KB/detik, jadi satu
/// chunk ~16 detik audio; 1 MiB lama cuma menahan RAM (audit 2026-12-10).
pub const CHUNK_SIZE: u64 = 256 * 1024;

/// Berapa chunk yang boleh di-fetch duluan di thread latar,
/// di luar chunk yang sedang dibaca decoder. 3 chunk =
/// ~48 detik audio @128 kbps (~24 detik @256 kbps): fetch
/// lambat 5–10 detik tidak terdengar (fix19 #1, UTAMA).
/// RAM: 3 × 256 KiB, kecil. Dulu TIDAK ADA prefetch —
/// fill() fetch HTTP Range blocking sinkron di jalur audio
/// (callback WASAPI), bantalan cuma BufReader 32 KiB
/// ~2 detik, jadi fill() lambat = jeda terdengar.
pub const PREFETCH_CHUNKS: usize = 3;

/// Fetch chunk yang totalnya lebih lambat dari ini dicatat
/// ke error.log (fix19 #4): macet dulu tidak meninggalkan
/// jejak sama sekali, sekarang tiap jeda ada buktinya.
pub const SLOW_FILL_MS: u128 = 500;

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

/// Satu unit yang dikirim thread fetch ke reader (jalur audio
/// cuma menerima dari kanal, tidak pernah menyentuh jaringan).
enum ChunkMsg {
    /// Chunk utuh [start, start+data.len()).
    Data { gen: u64, start: u64, data: Vec<u8> },
    /// Pos akhir tercapai (len) — reader mengembalikan 0.
    Eof { gen: u64 },
    /// Fetch gagal sesudah semua coba ulang (pesan buat
    /// stats.error + vonis Failed engine, pola lama).
    Err { gen: u64, msg: String },
}

/// Perintah reader -> thread fetch. Seek = mulai lagi dari
/// posisi baru; generasi ikut supaya chunk basi dari posisi
/// lama dibuang reader (bukan dimainkan).
enum FetchCmd {
    SeekTo { pos: u64, gen: u64 },
}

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
    /// Dipanggil dari THREAD FETCH (latar), bukan jalur audio —
    /// stream_url() di dalamnya (1–3 API + validasi + fetch_visitor)
    /// dulu jalan sinkron di fill() dan menahan produksi audio
    /// hitungan detik (fix19 #2).
    refresh: Option<Mutex<Box<dyn FnMut() -> Option<String> + Send>>>,
    /// Generasi posisi: naik tiap seek; chunk dari thread fetch
    /// yang generasinya beda = basi, dibuang.
    gen: u64,
    /// Kanal chunk dari thread fetch (None = thread belum
    /// dinyalakan; nyala malas pas read pertama, sesudah
    /// set_refresh dipanggil engine — jadi closure refresh
    /// sudah di tempat sebelum fetch pertama). Arc<Mutex>
    /// supaya reader tetap Sync (syarat rodio Decoder:
    /// TryFrom<BufReader<R>> butuh R: Read + Seek + Send
    /// + Sync; Receiver mpsc mentah hanya Send, bukan Sync).
    rx: Option<Arc<Mutex<Receiver<ChunkMsg>>>>,
    ctl: Option<Sender<FetchCmd>>,
    fetcher_on: bool,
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
            gen: 0,
            rx: None,
            ctl: None,
            fetcher_on: false,
        })
    }

    pub fn set_refresh(&mut self, f: Box<dyn FnMut() -> Option<String> + Send>) {
        self.refresh = Some(Mutex::new(f));
    }

    /// Nyalakan thread fetch (sekali saja, malas pas read
    /// pertama): thread ini yang mengambil chunk dari
    /// jaringan, selagi decoder membaca chunk yang sudah
    /// ada — jalur audio tidak pernah menunggu jaringan
    /// selama buffer prefetch masih ada.
    fn ensure_fetcher(&mut self) {
        if self.fetcher_on {
            return;
        }
        self.fetcher_on = true;
        let (tx, rx) = sync_channel::<ChunkMsg>(PREFETCH_CHUNKS);
        let (ctl_tx, ctl_rx) = channel::<FetchCmd>();
        self.rx = Some(Arc::new(Mutex::new(rx)));
        self.ctl = Some(ctl_tx);
        let url = self.url.clone();
        let agent = self.agent.clone();
        let len = self.len;
        let chunk_size = self.chunk_size;
        let start_pos = self.pos;
        let start_gen = self.gen;
        let stats = self.stats.clone();
        let refresh = self.refresh.take();
        // Gagal spawn praktis tidak terjadi; kalau terjadi,
        // kanal tertutup dan read() mengembalikan error jujur.
        let _ = std::thread::Builder::new()
            .name("stream-prefetch".into())
            .spawn(move || {
                fetch_loop(
                    url, agent, len, chunk_size, start_pos, start_gen, stats, refresh, tx, ctl_rx,
                )
            });
    }
}

/// Loop thread fetch: ambil chunk sekuensial dari `next_pos`,
/// kirim ke reader lewat kanal berbatas (backpressure: kalau
/// kanal penuh = reader masih punya cukup buffer, thread ini
/// diam, tidak fetch lebih jauh). Seek terbaru selalu
/// didahulukan: chunk basi dibuang, fetch mulai lagi dari
/// posisi baru. Thread berhenti sendiri kalau reader
/// di-drop (kanal putus) — tidak perlu perintah stop.
#[allow(clippy::too_many_arguments)]
fn fetch_loop(
    mut url: String,
    agent: ureq::Agent,
    len: u64,
    chunk_size: u64,
    start_pos: u64,
    start_gen: u64,
    stats: SharedStats,
    refresh: Option<Mutex<Box<dyn FnMut() -> Option<String> + Send>>>,
    tx: SyncSender<ChunkMsg>,
    ctl: Receiver<FetchCmd>,
) {
    let mut next_pos = start_pos;
    let mut gen = start_gen;
    // Pakai ulang alokasi chunk, jangan alokasi baru tiap
    // chunk (heap churn bikin Private tidak turun lagi).
    let mut buf_reuse: Vec<u8> = Vec::new();
    loop {
        // Kuras perintah seek terbaru (tanpa blokir): yang
        // dipakai cuma yang terakhir (drag seek beruntun).
        while let Ok(cmd) = ctl.try_recv() {
            match cmd {
                FetchCmd::SeekTo { pos, gen: g } => {
                    next_pos = pos;
                    gen = g;
                }
            }
        }
        if next_pos >= len {
            // EOF: kabari sekali, lalu tunggu perintah seek
            // (blokir — putus kalau reader sudah di-drop).
            // Stats eof TIDAK di-set di sini: engine memvonis
            // dari stats pas player kosong, dan player baru
            // kosong sesudah reader menelan Eof ini.
            if tx.send(ChunkMsg::Eof { gen }).is_err() {
                return;
            }
            match ctl.recv() {
                Ok(FetchCmd::SeekTo { pos, gen: g }) => {
                    next_pos = pos;
                    gen = g;
                    if let Ok(mut s) = stats.lock() {
                        s.eof = false;
                        s.error = None;
                    }
                    continue;
                }
                Err(_) => return,
            }
        }
        let start = next_pos;
        let end = (start + chunk_size - 1).min(len - 1);
        match fetch_chunk_retry(
            &agent,
            &mut url,
            &refresh,
            &stats,
            start,
            end,
            &mut buf_reuse,
        ) {
            Ok(()) => {
                let data = std::mem::take(&mut buf_reuse);
                let got = data.len() as u64;
                // Sebelum kirim, cek seek terbaru supaya chunk
                // basi tidak menahan antrean (reader membuangnya
                // juga via generasi — dua lapis pengaman).
                let mut latest: Option<FetchCmd> = None;
                while let Ok(cmd) = ctl.try_recv() {
                    latest = Some(cmd);
                }
                if let Some(FetchCmd::SeekTo { pos, gen: g }) = latest {
                    next_pos = pos;
                    gen = g;
                    buf_reuse = data; // alokasi dipakai ulang
                    continue;
                }
                match tx.send(ChunkMsg::Data { gen, start, data }) {
                    Ok(()) => {
                        // Maju sebanyak byte yang BENERAN
                        // didapat (server bisa mengembalikan
                        // lebih sedikit dari yang diminta).
                        next_pos = start + got;
                    }
                    Err(_) => return, // reader di-drop
                }
            }
            Err(msg) => {
                // Gagal total sesudah semua coba ulang: catat
                // + kabari reader sekali, lalu tunggu seek
                // (user/replay/auto-recover bikin reader baru)
                // atau putus kalau reader di-drop.
                if let Ok(mut s) = stats.lock() {
                    s.error = Some(msg.clone());
                }
                crate::settings::log_error(&format!("stream putus: {msg}"));
                if tx.send(ChunkMsg::Err { gen, msg }).is_err() {
                    return;
                }
                match ctl.recv() {
                    Ok(FetchCmd::SeekTo { pos, gen: g }) => {
                        next_pos = pos;
                        gen = g;
                        if let Ok(mut s) = stats.lock() {
                            s.error = None;
                        }
                        continue;
                    }
                    Err(_) => return,
                }
            }
        }
    }
}

/// Fetch satu chunk di thread latar: coba ulang maks 4x
/// (jeda 300/600/900 ms); 403/410 = URL mati -> minta URL
/// segar lewat `refresh` (stream_url: 1–3 API + validasi
/// 1 MiB + fetch_visitor kalau visitor null). Lambat
/// total >500 ms dicatat ke error.log (fix19 #4).
fn fetch_chunk_retry(
    agent: &ureq::Agent,
    url: &mut String,
    refresh: &Option<Mutex<Box<dyn FnMut() -> Option<String> + Send>>>,
    stats: &SharedStats,
    start: u64,
    end: u64,
    buf: &mut Vec<u8>,
) -> Result<(), String> {
    let t_start = Instant::now();
    let mut attempt = 0u32;
    let mut refreshed = false;
    loop {
        attempt += 1;
        match fetch_chunk(agent, url, start, end, buf) {
            Ok(()) => {
                let took = t_start.elapsed().as_millis();
                if took > SLOW_FILL_MS {
                    crate::settings::log_error(&format!(
                        "stream: fetch chunk lambat {took} ms di byte {start} (percobaan {attempt})"
                    ));
                }
                // Fetch berhasil = error lama sudah pulih, jangan
                // lengket jadi vonis "putus" di akhir lagu.
                if let Ok(mut s) = stats.lock() {
                    s.error = None;
                }
                return Ok(());
            }
            Err(e) => {
                let msg = e.to_string();
                let url_dead = msg.contains("403") || msg.contains("410");
                if url_dead && !refreshed {
                    refreshed = true;
                    let t0 = Instant::now();
                    let new_url = refresh
                        .as_ref()
                        .and_then(|f| f.lock().ok())
                        .and_then(|mut g| g());
                    if let Some(new_url) = new_url {
                        *url = new_url;
                        if let Ok(mut s) = stats.lock() {
                            s.refreshes += 1;
                        }
                        crate::settings::log_error(&format!(
                            "stream: URL diperbarui (403/410) dalam {} ms, lanjut byte {start}",
                            t0.elapsed().as_millis()
                        ));
                        continue;
                    }
                }
                if attempt >= 4 {
                    return Err(format!("stream putus di tengah lagu: {msg}"));
                }
                std::thread::sleep(Duration::from_millis(300 * attempt as u64));
            }
        }
    }
}

fn fetch_chunk(
    agent: &ureq::Agent,
    url: &str,
    start: u64,
    end: u64,
    buf: &mut Vec<u8>,
) -> io::Result<()> {
    let resp = agent
        .get(url)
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
    buf.clear();
    let read = resp
        .into_body()
        .into_reader()
        .take(end - start + 1)
        .read_to_end(buf);
    match read {
        Ok(0) => Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "stream kosong dari server",
        )),
        Ok(_) => Ok(()),
        Err(e) => Err(e),
    }
}

impl HttpRangeReader {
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
        if out.is_empty() {
            return Ok(0);
        }
        if self.pos >= self.len {
            if let Ok(mut s) = self.stats.lock() {
                s.eof = true;
            }
            return Ok(0);
        }
        self.ensure_fetcher();
        let in_chunk =
            self.pos >= self.chunk_start && self.pos < self.chunk_start + self.chunk.len() as u64;
        if !in_chunk {
            // Tarik chunk berikutnya dari thread fetch; chunk
            // basi (generasi lama, dari sebelum seek) dibuang.
            // Biasanya chunk SUDAH ada di kanal (prefetch) —
            // read ini tidak menyentuh jaringan sama sekali.
            let rx = self.rx.as_ref().ok_or_else(|| {
                io::Error::new(io::ErrorKind::Other, "thread fetch stream tidak jalan")
            })?;
            // Kunci cuma dipegang read() ini (satu thread
            // decoder); tidak ada perebutan dengan thread lain.
            let rx = rx
                .lock()
                .map_err(|_| io::Error::new(io::ErrorKind::Other, "kunci kanal chunk rusak"))?;
            // Chunk yang start-nya tidak nyambung di posisi
            // baca tidak boleh dimainkan (bug): buang, dan
            // kalau berulang, akhiri dengan error jujur.
            let mut mismatched = 0u32;
            loop {
                match rx.recv() {
                    Ok(ChunkMsg::Data { gen, start, data }) => {
                        if gen != self.gen {
                            continue;
                        }
                        if start <= self.pos && self.pos < start + data.len() as u64 {
                            self.chunk = data;
                            self.chunk_start = start;
                            break;
                        }
                        mismatched += 1;
                        if mismatched >= 3 {
                            return Err(self.fail(&format!(
                                "chunk stream tidak nyambung di byte {} (chunk mulai {start})",
                                self.pos
                            )));
                        }
                        // Minta ulang dari posisi sekarang:
                        // thread fetch mulai lagi dari sana.
                        self.gen = self.gen.wrapping_add(1);
                        if let Some(ctl) = self.ctl.as_ref() {
                            let _ = ctl.send(FetchCmd::SeekTo {
                                pos: self.pos,
                                gen: self.gen,
                            });
                        }
                        continue;
                    }
                    Ok(ChunkMsg::Eof { gen }) => {
                        if gen != self.gen {
                            continue;
                        }
                        if let Ok(mut s) = self.stats.lock() {
                            s.eof = true;
                        }
                        return Ok(0);
                    }
                    Ok(ChunkMsg::Err { gen, msg }) => {
                        if gen != self.gen {
                            continue;
                        }
                        return Err(self.fail(&msg));
                    }
                    Err(_) => {
                        return Err(io::Error::new(
                            io::ErrorKind::Other,
                            "thread fetch stream berhenti",
                        ));
                    }
                }
            }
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
        // Chunk lama tidak berlaku lagi (posisi baru belum
        // tentu di dalamnya — dulu chunk yang masih memuat
        // posisi baru dipakai ulang; sekarang selalu
        // di-fetch ulang, lebih sederhana dan selalu benar).
        // Generasi naik supaya chunk yang sudah di-fetch buat
        // posisi lama dibuang reader maupun thread fetch.
        self.chunk.clear();
        self.chunk_start = u64::MAX;
        self.gen = self.gen.wrapping_add(1);
        if self.fetcher_on {
            if let Some(ctl) = self.ctl.as_ref() {
                let _ = ctl.send(FetchCmd::SeekTo {
                    pos: self.pos,
                    gen: self.gen,
                });
            }
        }
        // Seek balik dari ujung (sesudah EOF) / dari error: stats
        // lama tidak boleh lengket. Dulu eof=true permanen, jadi
        // stream yang putus sesudah seek-balik divonis "habis" dan
        // auto-next diam-diam; error lama juga lengket walau sudah
        // pulih.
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
    use crate::test_http::{Mode, TestServer};

    fn reader(len: u64) -> HttpRangeReader {
        reader_with_chunk(len, CHUNK_SIZE)
    }

    fn reader_with_chunk(len: u64, chunk_size: u64) -> HttpRangeReader {
        HttpRangeReader {
            url: "https://example.invalid/x".into(),
            agent: crate::http_agent(),
            len,
            pos: 0,
            chunk_start: u64::MAX,
            chunk: Vec::new(),
            chunk_size,
            stats: Arc::new(Mutex::new(ReaderStats::default())),
            refresh: None,
            gen: 0,
            rx: None,
            ctl: None,
            fetcher_on: false,
        }
    }

    fn reader_for_server(server: &TestServer, chunk_size: u64) -> HttpRangeReader {
        let mut r = reader_with_chunk(server.body_len(), chunk_size);
        r.url = server.url();
        r
    }

    fn read_all(r: &mut HttpRangeReader) -> Vec<u8> {
        let mut out = Vec::new();
        let mut buf = [0u8; 512];
        loop {
            match r.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => out.extend_from_slice(&buf[..n]),
                Err(e) => panic!("read gagal: {e}"),
            }
        }
        out
    }

    fn expect_body(out: &[u8], len: u64) {
        assert_eq!(out.len() as u64, len, "panjang stream harus utuh");
        for (i, b) in out.iter().enumerate() {
            assert_eq!(*b, TestServer::body_byte(i as u64), "byte {i} salah");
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

    #[test]
    fn baca_utuh_dan_seek_lewat_thread_fetch() {
        let server = TestServer::start(8192, Mode::Normal);
        let mut r = reader_for_server(&server, 1024);
        // Baca 100 byte, lompat ke tengah, baca lagi, balik
        // ke awal — semua lewat thread fetch, isi harus
        // sama persis dengan body server.
        let mut buf = [0u8; 100];
        assert_eq!(r.read(&mut buf).unwrap(), 100);
        for (i, b) in buf.iter().enumerate() {
            assert_eq!(*b, TestServer::body_byte(i as u64));
        }
        assert_eq!(r.seek(SeekFrom::Start(5000)).unwrap(), 5000);
        assert_eq!(r.read(&mut buf).unwrap(), 100);
        for (i, b) in buf.iter().enumerate() {
            assert_eq!(*b, TestServer::body_byte(5000 + i as u64));
        }
        assert_eq!(r.seek(SeekFrom::Start(0)).unwrap(), 0);
        let out = read_all(&mut r);
        expect_body(&out, 8192);
        assert!(r.stats.lock().unwrap().eof, "eof harus set sesudah habis");
        // Seek ke ujung lalu baca = 0 (EOF).
        assert_eq!(r.seek(SeekFrom::Start(9000)).unwrap(), 8192);
        assert_eq!(r.read(&mut buf).unwrap(), 0);
    }

    #[test]
    fn prefetch_chunk_berikut_sudah_datang_selagi_chunk_lama_dibaca() {
        // Server lambat 500 ms per chunk; reader menghabiskan
        // chunk 0 perlahan (4x baca + tidur 200 ms). Tanpa
        // prefetch, baca pertama chunk 1 butuh ~500 ms lagi;
        // dengan prefetch, chunk 1 sudah ada di kanal.
        let server = TestServer::start(4096, Mode::Slow(500));
        let mut r = reader_for_server(&server, 1024);
        let mut buf = [0u8; 256];
        let t0 = Instant::now();
        assert_eq!(r.read(&mut buf).unwrap(), 256);
        let t_first = t0.elapsed();
        assert!(
            t_first.as_millis() >= 400,
            "fetch pertama harus kena delay server"
        );
        for _ in 0..3 {
            std::thread::sleep(Duration::from_millis(200));
            assert_eq!(r.read(&mut buf).unwrap(), 256);
        }
        let t_done0 = Instant::now();
        // Bukti 1: request chunk 1 sudah masuk server SEBELUM
        // chunk 0 selesai dibaca (fetch jalan di latar).
        let seen = server.seen();
        let req1 = seen
            .iter()
            .find(|s| s.start == 1024)
            .expect("thread fetch harus sudah minta chunk 1");
        assert!(
            req1.at < t_done0,
            "chunk 1 diminta sesudah chunk 0 habis = tidak ada prefetch"
        );
        // Bukti 2: baca pertama chunk 1 langsung dapat
        // (sudah di-buffer), jauh di bawah delay server 500 ms.
        let t1 = Instant::now();
        assert_eq!(r.read(&mut buf).unwrap(), 256);
        assert!(
            t1.elapsed().as_millis() < 250,
            "baca chunk 1 harus instan (prefetch), kena {:?}",
            t1.elapsed()
        );
        // Sisa stream tetap utuh.
        let mut rest = Vec::new();
        let mut big = [0u8; 512];
        loop {
            match r.read(&mut big) {
                Ok(0) => break,
                Ok(n) => rest.extend_from_slice(&big[..n]),
                Err(e) => panic!("read sisa gagal: {e}"),
            }
        }
        assert_eq!(rest.len(), 4096 - 1280);
        for (i, b) in rest.iter().enumerate() {
            assert_eq!(*b, TestServer::body_byte(1280 + i as u64));
        }
    }

    #[test]
    fn server_403_terus_gagal_jujur_sesudah_coba_ulang() {
        let server = TestServer::start(8192, Mode::Forbidden);
        let mut r = reader_for_server(&server, 1024);
        let mut buf = [0u8; 64];
        let t0 = Instant::now();
        let res = r.read(&mut buf);
        assert!(res.is_err(), "403 terus-menerus harus gagal, bukan diam");
        // Coba ulang 4x + backoff 300/600/900 ms = ~1,8 dtk.
        assert!(
            t0.elapsed().as_millis() >= 1500,
            "harus ada coba ulang + backoff, cuma {:?}",
            t0.elapsed()
        );
        assert!(
            r.stats.lock().unwrap().error.is_some(),
            "stats.error harus terisi buat vonis Failed"
        );
        // Sesudah gagal total, seek balik memberi kesempatan
        // lagi (stats direset, bukan lengket).
        assert_eq!(r.seek(SeekFrom::Start(0)).unwrap(), 0);
        assert!(r.stats.lock().unwrap().error.is_none());
    }
}
