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

    /// Nama ikon Phosphor (v0.1.42): One = repeat-once, ikon
    /// sendiri dengan angka "1" polos di tengah — TANPA
    /// lingkaran/badge di sekitar angka 1. Off/All tetap
    /// ikon repeat biasa (warna yang membedakan aktif).
    pub fn icon(self) -> &'static str {
        match self {
            Repeat::One => "repeat-once",
            _ => "repeat",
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
        let mut x = self.rng ^ (std::time::SystemTime::now()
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
