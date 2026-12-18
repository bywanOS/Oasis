//! Peaks waveform NYATA progresif (APK v15): RMS 160 bucket dari
//! sampel PCM yang ter-decode, terisi bertahap selagi lagu jalan,
//! di-cache per lagu. Bucket yang belum ter-decode = 0.0 (datar
//! redup di gambar), TIDAK PERNAH dikarang pola waveform.
//!
//! Dua jalur masuk, satu matematika (`PeaksAccum`, sama dengan
//! `compute_peaks` file lokal):
//! - file lokal: `compute_peaks` decode utuh di background;
//! - streaming: `PeaksTap` di engine membungkus decoder rodio —
//!   tiap sampel diteruskan apa adanya ke playback sambil
//!   `TapDriver` di sini mengakumulasinya (rodio itu dependensi
//!   Windows saja, jadi drivernya bebas-rodio dan dites di VM).
//! Cache menyimpan mentah (sums + counts, bukan ternormalisasi)
//! supaya sesi berikut bisa LANJUT mengisi dari titik terakhir,
//! bukan ngulang dari nol.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub const PEAK_COUNT: usize = 160;
/// Flush tap ke state bersama tiap 8192 sampel (~85 ms stereo
/// @48 kHz): cukup sering buat timeline terasa hidup, cukup
/// jarang buat lock Mutex tidak mengganggu thread audio.
const FLUSH_SAMPLES: u32 = 8192;
/// Entri cache maksimum (pola translate.rs: LRU 24).
const CACHE_MAX: usize = 24;

/// Ada data PCM terukur atau belum? Dipakai renderer timeline:
/// peaks kosong = belum ada data, BUKAN gelombang datar.
pub fn has_data(peaks: &[f32]) -> bool {
    peaks.iter().any(|p| *p > 0.0)
}

/// Keadaan peaks streaming yang dibagikan engine -> UI.
/// `sums`/`counts` mentah; normalisasi (bagi max sejauh ini)
/// dilakukan pembaca supaya nilai awal tidak membeku.
/// (Default manual: array 160 tidak punya impl Default std.)
#[derive(Clone, Debug)]
pub struct SharedPeaks {
    pub sums: [f64; PEAK_COUNT],
    pub counts: [u64; PEAK_COUNT],
    /// Naik tiap flush tap yang membawa data baru; UI menelan
    /// ulang hanya kalau seq berubah.
    pub seq: u64,
}

impl Default for SharedPeaks {
    fn default() -> Self {
        Self {
            sums: [0.0; PEAK_COUNT],
            counts: [0; PEAK_COUNT],
            seq: 0,
        }
    }
}

impl SharedPeaks {
    pub fn from_raw(sums: [f64; PEAK_COUNT], counts: [u64; PEAK_COUNT]) -> Self {
        Self {
            sums,
            counts,
            seq: 0,
        }
    }
    /// Gabung delta mentah dari tap; seq naik hanya kalau ada
    /// data baru beneran.
    pub fn merge(&mut self, sums: &[f64; PEAK_COUNT], counts: &[u64; PEAK_COUNT]) {
        let mut fresh = false;
        for i in 0..PEAK_COUNT {
            if counts[i] > 0 {
                self.sums[i] += sums[i];
                self.counts[i] += counts[i];
                fresh = true;
            }
        }
        if fresh {
            self.seq = self.seq.wrapping_add(1);
        }
    }
    /// Jumlah bucket yang sudah punya data.
    pub fn filled(&self) -> usize {
        self.counts.iter().filter(|c| **c > 0).count()
    }
    /// Peaks ternormalisasi 0..1 (bagi max sejauh ini) + jumlah
    /// bucket terisi. Bucket kosong = 0.0.
    pub fn normalized(&self) -> ([f32; PEAK_COUNT], usize) {
        let mut peaks = [0f32; PEAK_COUNT];
        let mut max = 0.001f32;
        let mut filled = 0;
        for i in 0..PEAK_COUNT {
            if self.counts[i] > 0 {
                peaks[i] = (self.sums[i] / self.counts[i] as f64).sqrt() as f32;
                max = max.max(peaks[i]);
                filled += 1;
            }
        }
        for p in &mut peaks {
            *p = (*p / max).clamp(0.0, 1.0);
        }
        (peaks, filled)
    }
}

/// Akumulator RMS per bucket dari sampel interleaved. Satu
/// matematika buat tap streaming + `compute_peaks` lokal.
#[derive(Clone, Debug)]
pub struct PeaksAccum {
    sums: [f64; PEAK_COUNT],
    counts: [u64; PEAK_COUNT],
    /// Frame berikutnya (0-based); frame = sampel / channel.
    frame: u64,
    sample_in_frame: usize,
    channels: usize,
    sample_rate: u32,
    frames_per_bucket: u64,
}

impl PeaksAccum {
    pub fn new(duration_sec: f64, sample_rate: u32, channels: usize) -> Option<Self> {
        Self::from_seed(
            [0.0; PEAK_COUNT],
            [0; PEAK_COUNT],
            duration_sec,
            sample_rate,
            channels,
        )
    }
    pub fn from_seed(
        sums: [f64; PEAK_COUNT],
        counts: [u64; PEAK_COUNT],
        duration_sec: f64,
        sample_rate: u32,
        channels: usize,
    ) -> Option<Self> {
        if !(duration_sec > 0.0) || sample_rate == 0 || channels == 0 {
            return None;
        }
        let total_frames = (duration_sec * sample_rate as f64) as u64;
        let frames_per_bucket = (total_frames / PEAK_COUNT as u64).max(1);
        Some(Self {
            sums,
            counts,
            frame: 0,
            sample_in_frame: 0,
            channels,
            sample_rate,
            frames_per_bucket,
        })
    }
    /// Satu sampel interleaved (f32 rodio). Frame maju tiap
    /// `channels` sampel; bucket = frame / frame-per-bucket.
    pub fn push(&mut self, s: f32) {
        let b = (self.frame / self.frames_per_bucket).min((PEAK_COUNT - 1) as u64) as usize;
        let v = s as f64;
        self.sums[b] += v * v;
        self.counts[b] += 1;
        self.sample_in_frame += 1;
        if self.sample_in_frame >= self.channels {
            self.sample_in_frame = 0;
            self.frame += 1;
        }
    }
    /// Pindah posisi (seek): frame lanjut dari posisi baru.
    /// Bucket yang sudah terisi TETAP (data nyata, bukan dihapus).
    pub fn seek_to(&mut self, pos_sec: f64) {
        self.frame = (pos_sec.max(0.0) * self.sample_rate as f64) as u64;
        self.sample_in_frame = 0;
    }
    /// Ambil delta mentah sejak flush terakhir; lokal di-nol-kan.
    /// (replace, bukan take: array 160 tidak punya Default.)
    pub fn take_delta(&mut self) -> ([f64; PEAK_COUNT], [u64; PEAK_COUNT]) {
        let sums = std::mem::replace(&mut self.sums, [0.0; PEAK_COUNT]);
        let counts = std::mem::replace(&mut self.counts, [0; PEAK_COUNT]);
        (sums, counts)
    }
    pub fn normalized(&self) -> ([f32; PEAK_COUNT], usize) {
        SharedPeaks::from_raw(self.sums, self.counts).normalized()
    }
    pub fn filled(&self) -> usize {
        self.counts.iter().filter(|c| **c > 0).count()
    }
    pub fn sums(&self) -> &[f64; PEAK_COUNT] {
        &self.sums
    }
    pub fn counts(&self) -> &[u64; PEAK_COUNT] {
        &self.counts
    }
}

/// Penggerak tap (bebas rodio, dites di VM): `PeaksTap` di engine
/// Windows cuma meneruskan tiap sampel + seek ke sini. Flush
/// berkala ke state bersama; flush akhir dipanggil pas decoder
/// habis, pas seek, dan pas tap di-drop.
pub struct TapDriver {
    accum: PeaksAccum,
    shared: Arc<Mutex<SharedPeaks>>,
    since_flush: u32,
}

impl TapDriver {
    pub fn new(accum: PeaksAccum, shared: Arc<Mutex<SharedPeaks>>) -> Self {
        Self {
            accum,
            shared,
            since_flush: 0,
        }
    }
    /// Satu sampel dari decoder.
    pub fn push_sample(&mut self, s: f32) {
        self.accum.push(s);
        self.since_flush += 1;
        if self.since_flush >= FLUSH_SAMPLES {
            self.flush();
        }
    }
    /// Flush delta ke state bersama (no-op kalau tidak ada
    /// sampel baru sejak flush terakhir).
    pub fn flush(&mut self) {
        if self.since_flush == 0 {
            return;
        }
        let (sums, counts) = self.accum.take_delta();
        if let Ok(mut g) = self.shared.lock() {
            g.merge(&sums, &counts);
        }
        self.since_flush = 0;
    }
    /// Seek sukses di decoder: frame lanjut dari posisi baru.
    pub fn seek_to(&mut self, pos_sec: f64) {
        self.accum.seek_to(pos_sec);
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct WaveEntry {
    key: String,
    // Vec, bukan [f64; 160]: serde tidak punya impl array > 32.
    sums: Vec<f64>,
    counts: Vec<u64>,
}

/// File cache di samping settings.json (%APPDATA%\Oasis),
/// pola lyric-translations.json (translate.rs).
pub fn cache_path() -> PathBuf {
    crate::settings::settings_path().with_file_name("wave-cache.json")
}

fn load_entries(path: &Path) -> Vec<WaveEntry> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_entries(path: &Path, entries: &[WaveEntry]) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(json) = serde_json::to_string(entries) {
        let _ = std::fs::write(path, json);
    }
}

pub fn cached_peaks_at(path: &Path, key: &str) -> Option<([f64; PEAK_COUNT], [u64; PEAK_COUNT])> {
    let e = load_entries(path).into_iter().find(|e| e.key == key)?;
    if e.sums.len() != PEAK_COUNT || e.counts.len() != PEAK_COUNT {
        return None;
    }
    let mut sums = [0.0; PEAK_COUNT];
    let mut counts = [0; PEAK_COUNT];
    sums.copy_from_slice(&e.sums);
    counts.copy_from_slice(&e.counts);
    Some((sums, counts))
}

pub fn cache_peaks_at(
    path: &Path,
    key: &str,
    sums: &[f64; PEAK_COUNT],
    counts: &[u64; PEAK_COUNT],
) {
    let mut entries = load_entries(path);
    entries.retain(|e| e.key != key);
    entries.push(WaveEntry {
        key: key.to_string(),
        sums: sums.to_vec(),
        counts: counts.to_vec(),
    });
    while entries.len() > CACHE_MAX {
        entries.remove(0);
    }
    save_entries(path, &entries);
}

pub fn cached_peaks(key: &str) -> Option<([f64; PEAK_COUNT], [u64; PEAK_COUNT])> {
    cached_peaks_at(&cache_path(), key)
}

pub fn cache_peaks(key: &str, sums: &[f64; PEAK_COUNT], counts: &[u64; PEAK_COUNT]) {
    cache_peaks_at(&cache_path(), key, sums, counts);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sine stereo interleaved (kiri penuh, kanan setengah),
    /// generator data buat tes — bukan sumber rodio.
    fn stereo_sine(secs: f32, rate: u32, freq: f32, amp: f32) -> Vec<f32> {
        let n = (secs * rate as f32) as usize;
        let mut data = Vec::with_capacity(n * 2);
        for i in 0..n {
            let s = (i as f32 / rate as f32 * freq * std::f32::consts::TAU).sin() * amp;
            data.push(s);
            data.push(s * 0.5);
        }
        data
    }

    fn shared() -> Arc<Mutex<SharedPeaks>> {
        Arc::new(Mutex::new(SharedPeaks::default()))
    }

    #[test]
    fn tanpa_data_datar() {
        let acc = PeaksAccum::new(160.0, 48_000, 2).unwrap();
        let (peaks, filled) = acc.normalized();
        assert_eq!(filled, 0);
        assert!(peaks.iter().all(|p| *p == 0.0));
        assert!(!has_data(&peaks));
    }

    #[test]
    fn akumulasi_progresif_sesuai_porsi() {
        // 16 detik, 160 bucket = 0,1 dtk/bucket. 8 detik pertama
        // sine keras, sisanya belum ter-decode: cuma 80 bucket
        // pertama terisi.
        let mut acc = PeaksAccum::new(16.0, 48_000, 2).unwrap();
        for s in stereo_sine(8.0, 48_000, 440.0, 0.8) {
            acc.push(s);
        }
        let (peaks, filled) = acc.normalized();
        assert_eq!(filled, 80);
        assert!(peaks[..80].iter().all(|p| *p > 0.5));
        assert!(peaks[80..].iter().all(|p| *p == 0.0));
        assert!(has_data(&peaks));
        // Lanjut 8 detik sunyi (amp 0): bucket sisa terisi
        // (counts > 0) tapi nilainya tetap 0 — sunyi jujur.
        for s in stereo_sine(8.0, 48_000, 440.0, 0.0) {
            acc.push(s);
        }
        let (peaks, filled) = acc.normalized();
        assert_eq!(filled, 160);
        assert!(peaks[..80].iter().all(|p| *p > 0.5));
        assert!(peaks[80..].iter().all(|p| *p == 0.0));
    }

    #[test]
    fn seek_melompat_bucket_kosong_di_tengah() {
        let mut acc = PeaksAccum::new(16.0, 48_000, 2).unwrap();
        for s in stereo_sine(2.0, 48_000, 440.0, 0.8) {
            acc.push(s);
        }
        acc.seek_to(10.0);
        for s in stereo_sine(2.0, 48_000, 440.0, 0.8) {
            acc.push(s);
        }
        let (peaks, filled) = acc.normalized();
        // 2 dtk awal (bucket 0..20) + 2 dtk di 10 dtk (100..120).
        assert_eq!(filled, 40);
        assert!(peaks[..20].iter().all(|p| *p > 0.5));
        assert!(peaks[20..100].iter().all(|p| *p == 0.0));
        assert!(peaks[100..120].iter().all(|p| *p > 0.5));
        assert!(peaks[120..].iter().all(|p| *p == 0.0));
    }

    #[test]
    fn seed_cache_lanjut_mengisi() {
        // Sesi 1: 4 detik pertama.
        let mut a1 = PeaksAccum::new(16.0, 48_000, 2).unwrap();
        for s in stereo_sine(4.0, 48_000, 440.0, 0.8) {
            a1.push(s);
        }
        // Sesi 2: seed dari sesi 1, lanjut dari posisi 4 detik.
        let mut a2 = PeaksAccum::from_seed(*a1.sums(), *a1.counts(), 16.0, 48_000, 2).unwrap();
        a2.seek_to(4.0);
        for s in stereo_sine(4.0, 48_000, 440.0, 0.8) {
            a2.push(s);
        }
        let (peaks, filled) = a2.normalized();
        assert_eq!(filled, 80);
        assert!(peaks[..80].iter().all(|p| *p > 0.5));
        assert!(peaks[80..].iter().all(|p| *p == 0.0));
    }

    #[test]
    fn driver_flush_berkala_dan_akhir() {
        let sh = shared();
        let mut drv = TapDriver::new(PeaksAccum::new(16.0, 48_000, 2).unwrap(), sh.clone());
        // 8191 sampel: belum flush, shared masih kosong.
        for s in stereo_sine(0.2, 48_000, 440.0, 0.8).into_iter().take(8191) {
            drv.push_sample(s);
        }
        assert_eq!(sh.lock().unwrap().filled(), 0);
        // Sampel ke-8192: flush, bucket pertama terisi.
        drv.push_sample(0.8);
        assert!(sh.lock().unwrap().filled() > 0);
        // Sisa sedikit lalu flush manual (akhir lagu / drop):
        // data masuk walau di bawah ambang berkala.
        let before = sh.lock().unwrap().seq;
        for s in stereo_sine(0.01, 48_000, 440.0, 0.8).into_iter().take(100) {
            drv.push_sample(s);
        }
        drv.flush();
        assert!(sh.lock().unwrap().seq > before);
    }

    #[test]
    fn driver_seek_pindah_bucket() {
        let sh = shared();
        let mut drv = TapDriver::new(PeaksAccum::new(16.0, 48_000, 2).unwrap(), sh.clone());
        for s in stereo_sine(1.0, 48_000, 440.0, 0.8) {
            drv.push_sample(s);
        }
        drv.flush();
        drv.seek_to(8.0);
        for s in stereo_sine(1.0, 48_000, 440.0, 0.8) {
            drv.push_sample(s);
        }
        drv.flush();
        let g = sh.lock().unwrap();
        assert_eq!(g.filled(), 20);
        let (peaks, _) = g.normalized();
        assert!(peaks[..10].iter().all(|p| *p > 0.5));
        assert!(peaks[10..80].iter().all(|p| *p == 0.0));
        assert!(peaks[80..90].iter().all(|p| *p > 0.5));
    }

    #[test]
    fn shared_seq_naik_hanya_kalau_ada_data() {
        let mut sp = SharedPeaks::default();
        assert_eq!(sp.seq, 0);
        sp.merge(&[0.0; PEAK_COUNT], &[0; PEAK_COUNT]);
        assert_eq!(sp.seq, 0);
        let mut sums = [0.0; PEAK_COUNT];
        let mut counts = [0u64; PEAK_COUNT];
        sums[3] = 1.0;
        counts[3] = 100;
        sp.merge(&sums, &counts);
        assert_eq!(sp.seq, 1);
        assert_eq!(sp.filled(), 1);
    }

    #[test]
    fn accum_tolak_durasi_tidak_dikenal() {
        assert!(PeaksAccum::new(0.0, 48_000, 2).is_none());
        assert!(PeaksAccum::new(-1.0, 48_000, 2).is_none());
        assert!(PeaksAccum::new(16.0, 0, 2).is_none());
        assert!(PeaksAccum::new(16.0, 48_000, 0).is_none());
    }

    #[test]
    fn fallback_peaks_kosong() {
        assert!(!has_data(&[]));
        assert!(!has_data(&[0.0; 160]));
        assert!(has_data(&[0.0, 0.0, 0.01]));
    }

    #[test]
    fn cache_roundtrip_dan_lru() {
        let dir = std::env::temp_dir().join("oasis-peaks-test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("wave-cache.json");
        let _ = std::fs::remove_file(&path);
        let mut acc = PeaksAccum::new(16.0, 48_000, 2).unwrap();
        for s in stereo_sine(4.0, 48_000, 440.0, 0.8) {
            acc.push(s);
        }
        cache_peaks_at(&path, "yt:abc", acc.sums(), acc.counts());
        let (sums, counts) = cached_peaks_at(&path, "yt:abc").unwrap();
        // f64 lewat JSON: toleransi 1e-9 relatif (parse serde_json
        // bisa selisih 1 ulp); counts bulat harus eksak.
        for (a, b) in sums.iter().zip(acc.sums().iter()) {
            assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{a} vs {b}");
        }
        assert_eq!(counts, *acc.counts());
        assert!(cached_peaks_at(&path, "yt:lain").is_none());
        // LRU: 24 entri lagi, yang pertama terbuang.
        for i in 0..24 {
            cache_peaks_at(&path, &format!("yt:k{i}"), acc.sums(), acc.counts());
        }
        assert!(cached_peaks_at(&path, "yt:abc").is_none());
        assert!(cached_peaks_at(&path, "yt:k23").is_some());
        let _ = std::fs::remove_file(&path);
    }
}
