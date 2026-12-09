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
}
