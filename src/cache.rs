//! Cache LRU kecil berbatas keras. Dipakai buat thumbnail cover:
//! sebelum ini HashMap thumb tidak pernah dibuang, tiap search nambah
//! sampai 24 bitmap 240x240 (~230 KB per bitmap) dan Private naik terus
//! sepanjang sesi (audit RAM 2026-12-10).
use std::hash::Hash;

pub struct LruCache<K, V> {
    cap: usize,
    entries: Vec<(K, V)>, // urut: paling lama di depan, paling baru di belakang
}

impl<K: PartialEq + Eq + Hash, V: Clone> LruCache<K, V> {
    pub fn new(cap: usize) -> Self {
        Self {
            cap: cap.max(1),
            entries: Vec::new(),
        }
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn contains(&self, key: &K) -> bool {
        self.entries.iter().any(|(k, _)| k == key)
    }
    /// Ambil nilai dan tandai paling baru dipakai.
    pub fn get(&mut self, key: &K) -> Option<V> {
        let pos = self.entries.iter().position(|(k, _)| k == key)?;
        let entry = self.entries.remove(pos);
        let value = entry.1.clone();
        self.entries.push(entry);
        Some(value)
    }
    /// Masukkan; yang paling lama dibuang sampai di bawah batas.
    /// Mengembalikan jumlah entri yang dibuang.
    pub fn insert(&mut self, key: K, value: V) -> usize {
        if let Some(pos) = self.entries.iter().position(|(k, _)| *k == key) {
            self.entries.remove(pos);
        }
        self.entries.push((key, value));
        let mut evicted = 0;
        while self.entries.len() > self.cap {
            self.entries.remove(0);
            evicted += 1;
        }
        evicted
    }
}
