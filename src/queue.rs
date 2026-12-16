use crate::model::Track;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Repeat {
    Off,
    All,
    One,
}
impl Repeat {
    pub fn cycle(self) -> Self {
        match self {
            Repeat::Off => Repeat::All,
            Repeat::All => Repeat::One,
            Repeat::One => Repeat::Off,
        }
    }

    /// Nama ikon Lucide (v0.1.42; repeat-once -> repeat-1 di 0.1.56): One = repeat-1, ikon
    /// sendiri dengan angka "1" polos di tengah — TANPA
    /// lingkaran/badge di sekitar angka 1. Off/All tetap
    /// ikon repeat biasa (warna yang membedakan aktif).
    pub fn icon(self) -> &'static str {
        match self {
            Repeat::One => "repeat-1",
            _ => "repeat",
        }
    }
}

/// SATU tombol mode putar (v0.1.54, Mr Wan 04:28 WIB,
/// pola Nomad): Shuffle + Repeat DISATUKAN — kalau
/// dua-duanya aktif bakal bentrok. Satu tombol cycling:
/// Off -> Shuffle -> Repeat All -> Repeat One -> Off.
/// Di bawahnya tetap dua field lama (shuffle bool +
/// repeat enum) supaya settings lama + save/load tidak
/// berubah format: mode diturunkan dari keduanya, dan
/// set_play_mode selalu mematikan sisi yang lain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayMode {
    Off,
    Shuffle,
    RepeatAll,
    RepeatOne,
}
impl PlayMode {
    pub fn cycle(self) -> Self {
        match self {
            PlayMode::Off => PlayMode::Shuffle,
            PlayMode::Shuffle => PlayMode::RepeatAll,
            PlayMode::RepeatAll => PlayMode::RepeatOne,
            PlayMode::RepeatOne => PlayMode::Off,
        }
    }

    /// Ikon tombol mode putar: Shuffle = shuffle, Repeat
    /// One = repeat-1 (angka "1" polos, tanpa lingkaran),
    /// Off/Repeat All = repeat biasa (warna yang bedakan).
    pub fn icon(self) -> &'static str {
        match self {
            PlayMode::Shuffle => "shuffle",
            PlayMode::RepeatOne => "repeat-1",
            _ => "repeat",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PlayMode::Off => "Mode putar mati",
            PlayMode::Shuffle => "Shuffle nyala",
            PlayMode::RepeatAll => "Repeat semua",
            PlayMode::RepeatOne => "Repeat lagu ini",
        }
    }
}

/// Antrean putar. Urutan asli disimpan; shuffle mengubah urutan putar saja.
#[derive(Clone, Debug, Default)]
pub struct Queue {
    pub tracks: Vec<Track>,
    order: Vec<usize>,
    pos: Option<usize>, // posisi di dalam order
    pub shuffle: bool,
    pub repeat: Repeat,
    rng: u64,
}

impl Default for Repeat {
    fn default() -> Self {
        Repeat::Off
    }
}

impl Queue {
    pub fn new() -> Self {
        Self {
            rng: 0x9E3779B97F4A7C15,
            ..Default::default()
        }
    }
    fn rand(&mut self) -> u64 {
        // xorshift64*, cukup buat shuffle, bukan kriptografi.
        let mut x = self.rng
            ^ (std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0));
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    pub fn set(&mut self, tracks: Vec<Track>, start: usize) {
        self.tracks = tracks;
        self.rebuild_order(start);
    }
    /// Tambah lagu di ujung antrean (radio autoplay habis
    /// antrean, port APK v29): urutan putar + lagu sekarang
    /// tidak berubah, lagu baru mengantre sesudahnya.
    pub fn append(&mut self, tracks: Vec<Track>) {
        let base = self.tracks.len();
        self.tracks.extend(tracks);
        for i in base..self.tracks.len() {
            self.order.push(i);
        }
    }
    /// Sisipkan lagu PERSIS sesudah lagu yang sedang diputar
    /// ("Play next", menu lagu v0.1.52): lagu sekarang tetap
    /// jalan, lagu ini yang berikutnya — bukan di ujung
    /// antrean (itu append). Antrean kosong = jadi
    /// satu-satunya lagu. Urutan shuffle ikut dijaga (order
    /// digeser + disisipi di posisi putar, bukan diacak ulang).
    pub fn insert_next(&mut self, track: Track) {
        match self.current_index() {
            None => {
                self.tracks.push(track);
                self.order.push(self.tracks.len() - 1);
                if self.tracks.len() == 1 {
                    self.pos = Some(0);
                }
            }
            Some(ci) => {
                let at = ci + 1;
                self.tracks.insert(at, track);
                for i in self.order.iter_mut() {
                    if *i >= at {
                        *i += 1;
                    }
                }
                let pi = self.pos.unwrap_or(0).min(self.order.len());
                self.order.insert(pi + 1, at);
            }
        }
    }
    fn rebuild_order(&mut self, start_track: usize) {
        let n = self.tracks.len();
        self.order = (0..n).collect();
        if self.shuffle && n > 1 {
            for i in (1..n).rev() {
                let j = (self.rand() % (i as u64 + 1)) as usize;
                self.order.swap(i, j);
            }
            // lagu yang dipilih user tetap yang pertama diputar
            if let Some(p) = self.order.iter().position(|&t| t == start_track) {
                self.order.swap(0, p);
            }
            self.pos = if n > 0 { Some(0) } else { None };
        } else {
            self.pos = if n > 0 {
                Some(start_track.min(n - 1))
            } else {
                None
            };
        }
    }
    pub fn set_shuffle(&mut self, on: bool) {
        if self.shuffle == on {
            return;
        }
        self.shuffle = on;
        let cur = self.current_index().unwrap_or(0);
        self.rebuild_order(cur);
    }

    /// Mode putar gabungan (v0.1.54): diturunkan dari dua
    /// field — shuffle menang kalau kebetulan dua-duanya
    /// nyala (state lama dari settings sebelum 0.1.54).
    pub fn play_mode(&self) -> PlayMode {
        if self.shuffle {
            PlayMode::Shuffle
        } else {
            match self.repeat {
                Repeat::Off => PlayMode::Off,
                Repeat::All => PlayMode::RepeatAll,
                Repeat::One => PlayMode::RepeatOne,
            }
        }
    }

    /// Set mode putar gabungan: sisi lain SELALU dimatikan
    /// (shuffle nyala = repeat Off; repeat nyala = shuffle
    /// mati + urutan asli dipulihkan lewat set_shuffle).
    pub fn set_play_mode(&mut self, mode: PlayMode) {
        match mode {
            PlayMode::Off => {
                self.set_shuffle(false);
                self.repeat = Repeat::Off;
            }
            PlayMode::Shuffle => {
                self.repeat = Repeat::Off;
                self.set_shuffle(true);
            }
            PlayMode::RepeatAll => {
                self.set_shuffle(false);
                self.repeat = Repeat::All;
            }
            PlayMode::RepeatOne => {
                self.set_shuffle(false);
                self.repeat = Repeat::One;
            }
        }
    }
    pub fn current_index(&self) -> Option<usize> {
        self.pos.and_then(|p| self.order.get(p).copied())
    }
    pub fn current(&self) -> Option<&Track> {
        self.current_index().and_then(|i| self.tracks.get(i))
    }
    pub fn jump_to(&mut self, track_idx: usize) -> Option<&Track> {
        if track_idx >= self.tracks.len() {
            return None;
        }
        if let Some(p) = self.order.iter().position(|&t| t == track_idx) {
            self.pos = Some(p);
        }
        self.current()
    }
    /// Maju karena lagu habis (auto) atau user pencet next (manual).
    /// Repeat One hanya menahan yang auto.
    pub fn advance(&mut self, auto: bool) -> Option<&Track> {
        let n = self.order.len();
        if n == 0 {
            return None;
        }
        if auto && self.repeat == Repeat::One {
            return self.current();
        }
        let p = self.pos.unwrap_or(0);
        if p + 1 < n {
            self.pos = Some(p + 1);
        } else if self.repeat == Repeat::All || (auto && self.repeat == Repeat::One) {
            self.pos = Some(0);
        } else if auto {
            return None; // habis, berhenti jujur
        } else {
            self.pos = Some(0); // manual next di ujung: muter ke awal
        }
        self.current()
    }
    pub fn back(&mut self) -> Option<&Track> {
        let n = self.order.len();
        if n == 0 {
            return None;
        }
        let p = self.pos.unwrap_or(0);
        self.pos = Some(if p == 0 { n - 1 } else { p - 1 });
        self.current()
    }
    /// Hapus satu lagu antrean (v0.1.50: tombol × tiap baris
    /// antrean di panel kanan). `order` + `pos` dipetakan ulang
    /// kayak move_to: lagu yang sedang diputar tetap lagu yang
    /// sama kalau yang dihapus bukan dia. Kembalian: apakah ada
    /// yang dihapus. Kalau yang dihapus = lagu sekarang, `pos`
    /// pindah ke lagu sesudahnya di urutan putar (pemanggil yang
    /// mutuskan putar langsung / biarkan habis dulu).
    pub fn remove_at(&mut self, idx: usize) -> bool {
        let n = self.tracks.len();
        if idx >= n {
            return false;
        }
        let cur = self.current_index();
        self.tracks.remove(idx);
        let map = |i: usize| -> Option<usize> {
            if i == idx {
                None
            } else if i > idx {
                Some(i - 1)
            } else {
                Some(i)
            }
        };
        self.order = self.order.iter().filter_map(|&i| map(i)).collect();
        self.pos = match cur {
            None => None,
            Some(c) => {
                if c == idx {
                    // Lagu sekarang dihapus: pos putar ke entri
                    // urutan yang tadinya SESUDAH dia — entri itu
                    // geser ke posisi yang sama di order baru
                    // (satu entri hilang di depannya), jadi
                    // pos lama dijepit ke ujung order baru.
                    // Order kosong = tidak ada lagu sekarang.
                    if self.order.is_empty() {
                        None
                    } else {
                        Some(self.pos.unwrap_or(0).min(self.order.len() - 1))
                    }
                } else {
                    map(c).and_then(|nc| self.order.iter().position(|&i| i == nc))
                }
            }
        };
        true
    }

    /// Hapus SEMUA antrean kecuali lagu yang sedang diputar
    /// (v0.1.50: ikon hapus semua di header Queue panel kanan).
    /// Lagu sekarang tetap jalan; kalau tidak ada lagu sekarang
    /// (antrean kosong / belum mulai) = hapus semua.
    /// Kembalian: jumlah lagu yang dihapus.
    pub fn clear_except_current(&mut self) -> usize {
        let n = self.tracks.len();
        match self.current_index() {
            Some(c) => {
                let keep = self.tracks[c].clone();
                self.tracks = vec![keep];
                self.order = vec![0];
                self.pos = Some(0);
                n - 1
            }
            None => {
                self.tracks.clear();
                self.order.clear();
                self.pos = None;
                n
            }
        }
    }

    pub fn len(&self) -> usize {
        self.tracks.len()
    }
    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }
    /// Pindah lagu antrean dari `from` ke `to` (drag 6-titik,
    /// port APK v27). Lagu yang sedang diputar tetap lagu yang
    /// sama sesudah pindah (pos di dalam order dipetakan ulang),
    /// urutan putar shuffle ikut indeks baru. Di luar jangkauan
    /// = tidak berubah. Kembalian: apakah ada yang pindah.
    pub fn move_to(&mut self, from: usize, to: usize) -> bool {
        let n = self.tracks.len();
        if from >= n || to >= n || from == to {
            return false;
        }
        let cur = self.current_index();
        let t = self.tracks.remove(from);
        self.tracks.insert(to, t);
        // order menyimpan indeks ke tracks: petakan tiap entri
        // lama ke indeks baru (indeks yang digeser ikut pindah).
        let map = |i: usize| -> usize {
            if i == from {
                to
            } else if from < to && i > from && i <= to {
                i - 1
            } else if to < from && i >= to && i < from {
                i + 1
            } else {
                i
            }
        };
        self.order = self.order.iter().map(|&i| map(i)).collect();
        if let Some(c) = cur {
            let nc = map(c);
            self.pos = self.order.iter().position(|&i| i == nc);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Source, Track};

    fn track(id: &str) -> Track {
        Track {
            title: format!("Lagu {id}"),
            artist: "Artis".into(),
            album: String::new(),
            duration_sec: 180.0,
            cover_url: None,
            source: Source::YouTube {
                video_id: id.to_string(),
            },
        }
    }
    fn queue3() -> Queue {
        let mut q = Queue::new();
        q.set(vec![track("a"), track("b"), track("c")], 1);
        q
    }

    #[test]
    fn hapus_baris_bukan_sekarang_pos_tetap() {
        // v0.1.50: × di baris antrean. Hapus "a" (idx 0)
        // sementara yang diputar "b" (idx 1): yang diputar
        // tetap "b", sekarang di idx 0.
        let mut q = queue3();
        assert_eq!(q.current().unwrap().title, "Lagu b");
        assert!(q.remove_at(0));
        assert_eq!(q.tracks.len(), 2);
        assert_eq!(q.current().unwrap().title, "Lagu b");
        assert_eq!(q.current_index(), Some(0));
        // Di luar jangkauan = tidak berubah.
        assert!(!q.remove_at(9));
        assert_eq!(q.tracks.len(), 2);
    }

    #[test]
    fn hapus_lagu_sekarang_pindah_ke_berikutnya() {
        // Hapus "b" yang sedang diputar: current pindah ke
        // "c" (yang tadinya sesudahnya di urutan putar).
        let mut q = queue3();
        assert!(q.remove_at(1));
        assert_eq!(q.tracks.len(), 2);
        assert_eq!(q.current().unwrap().title, "Lagu c");
        // Hapus "c" (terakhir + sedang diputar): sisa "a".
        assert!(q.remove_at(1));
        assert_eq!(q.current().unwrap().title, "Lagu a");
        // Hapus satu-satunya: antrean kosong, current None.
        assert!(q.remove_at(0));
        assert!(q.is_empty());
        assert_eq!(q.current_index(), None);
    }

    #[test]
    fn hapus_semua_kecuali_yang_diputar() {
        // v0.1.50: ikon hapus semua header Queue.
        let mut q = queue3();
        assert_eq!(q.clear_except_current(), 2);
        assert_eq!(q.tracks.len(), 1);
        assert_eq!(q.current().unwrap().title, "Lagu b");
        // Sudah cuma satu: hapus 0.
        assert_eq!(q.clear_except_current(), 0);
        // Antrean kosong: hapus 0, tetap kosong.
        let mut q2 = Queue::new();
        assert_eq!(q2.clear_except_current(), 0);
    }

    #[test]
    fn play_next_sisip_sesudah_yang_diputar() {
        // v0.1.52 (menu lagu "Play next"): a,b,c — b diputar.
        // x disisipkan sesudah b: berikutnya = x, lalu c.
        let mut q = queue3();
        q.insert_next(track("x"));
        assert_eq!(q.tracks.len(), 4);
        assert_eq!(q.current().unwrap().title, "Lagu b");
        assert_eq!(q.advance(false).unwrap().title, "Lagu x");
        assert_eq!(q.advance(false).unwrap().title, "Lagu c");
        // Antrean kosong: insert_next jadi satu-satunya.
        let mut q2 = Queue::new();
        q2.insert_next(track("y"));
        assert_eq!(q2.current().unwrap().title, "Lagu y");
    }
}
