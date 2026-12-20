//! Playlist Builder — logika murni, tanpa Windows dan tanpa
//! jaringan. Pilihan wizard (6 langkah, sesuai mock
//! android/docs/preview-demo-playlist-builder-mock.png dan
//! rencana android/docs/playlist-builder-prep.md) dipetakan ke
//! kueri innertube, hasil dari beberapa sumber digabung lalu
//! didedupe + difilter + dipotong ke jumlah yang diminta.
//! Nama playlist default + estimasi durasi juga di sini biar
//! bisa dites unit tanpa GUI.
//!
//! Jujur soal angka: `merge` mengembalikan (lagu, dilewati);
//! kalau hasil < yang diminta, pemanggil WAJIB menampilkan
//! "dapat X dari Y" + tombol Cari lagi, jangan isi lagu asal
//! biar angka pas.

use crate::innertube::Category;
use crate::model::Track;
use std::collections::HashSet;

/// Batas durasi lagu normal: 10 menit (600 detik). Di atas itu
/// kompilasi/ambience/study/sleep berjam-jam, bukan lagu — dibuang
/// kecuali user memang minta longform (lihat `wants_longform`).
pub const MAX_DUR_SEC: f64 = 600.0;
/// Pola judul/artis ambience & kompilasi berjam-jam (huruf kecil,
/// substring): "3 Hours of Chill Lofi", "Jazz Cafe Music",
/// "Increase Brain Power", "Coffee Shop Ambience", dst.
pub const LONG_PATTERNS: [&str; 18] = [
    "ambience",
    "ambient",
    "study",
    "sleep",
    "brain power",
    "brainpower",
    "coffee shop",
    "cafe music",
    "deep focus",
    "focus music",
    "meditation",
    "relaxing music",
    "hours",
    "hour",
    "3 hours",
    "2 hours",
    "lofi beats to",
    "chill lofi music for",
];
/// Kata yang menandakan user memang minta longform (di seed/genre
/// atau mood Tidur): tidur/sleep/ambience/study/meditasi/berjam-jam.
pub const LONG_WANTS: [&str; 9] = [
    "tidur",
    "sleep",
    "ambience",
    "ambient",
    "study",
    "meditation",
    "jam",
    "hours",
    "hour",
];

/// True kalau pilihan user memang minta longform: mood Tidur, atau
/// seed/genre nyebut tidur/sleep/ambience/study/meditasi/berjam-jam.
pub fn wants_longform(c: &Choices) -> bool {
    if c.mood() == "Tidur" {
        return true;
    }
    let s = format!("{} {}", c.seed, c.genre().unwrap_or("")).to_lowercase();
    LONG_WANTS.iter().any(|w| s.contains(w))
}

/// True kalau judul/artis cocok pola ambience/kompilasi berjam-jam.
pub fn is_ambience(title: &str, artist: &str) -> bool {
    let s = format!("{title} {artist}").to_lowercase();
    LONG_PATTERNS.iter().any(|p| s.contains(p))
}

/// True kalau lagu harus dibuang dari hasil Builder (bukan longform):
/// durasi >10 menit, atau judul pola ambience. Durasi 0 = server
/// tidak kirim, tidak bisa dinilai — lolos.
pub fn is_too_long(t: &Track, allow_long: bool) -> bool {
    if allow_long {
        return false;
    }
    (t.duration_sec > MAX_DUR_SEC) || is_ambience(&t.title, &t.artist)
}

pub const MOODS: [&str; 8] = [
    "Santai",
    "Fokus",
    "Semangat",
    "Sedih",
    "Romantis",
    "Tidur",
    "Olahraga",
    "Bepergian",
];
/// Versi Inggris MOODS (fix21): label chip wizard Builder
/// mengikuti bahasa UI; logika kategori tetap memakai
/// MOODS Indonesia (category_params_for_mood).
pub const MOODS_EN: [&str; 8] = [
    "Chill", "Focus", "Upbeat", "Sad", "Romantic", "Sleep", "Workout", "Travel",
];
pub const GENRES: [&str; 4] = ["Pop", "Indie", "R&B", "Lofi"];
/// (label, deskripsi) energi.
pub const ENERGIES: [(&str, &str); 3] = [
    ("Slow", "pelan, adem"),
    ("Sedang", "nyaman didengar"),
    ("Ngebut", "semangat, upbeat"),
];
pub const ENERGIES_EN: [(&str, &str); 3] = [
    ("Slow", "slow, mellow"),
    ("Medium", "easy listening"),
    ("Fast", "energetic, upbeat"),
];
pub const LANGS: [&str; 3] = ["Indo", "Barat", "Campur"];
pub const LANGS_EN: [&str; 3] = ["Indonesian", "Western", "Mixed"];
pub const ERAS: [&str; 3] = ["2010-an", "2020-an", "Bebas"];
pub const ERAS_EN: [&str; 3] = ["2010s", "2020s", "Any"];
pub const COUNTS: [usize; 3] = [10, 20, 30];
/// Estimasi kasar per jumlah (prep doc, dari durasi rata-rata
/// lagu ~4 menit); angka PASTI dihitung dari total durasi hasil
/// nyata lewat `format_total`, bukan angka ini.
pub const COUNT_ESTIMATES: [&str; 3] = ["± 40 mnt", "± 1 j 20 mnt", "± 2 jam"];
pub const COUNT_ESTIMATES_EN: [&str; 3] = ["± 40 min", "± 1 h 20 min", "± 2 hours"];

/// Pilihan Builder sesuai bahasa UI (fix21).
pub fn moods(lang: crate::locale::Lang) -> [&'static str; 8] {
    match lang {
        crate::locale::Lang::Id => MOODS,
        crate::locale::Lang::En => MOODS_EN,
    }
}
pub fn energies(lang: crate::locale::Lang) -> [(&'static str, &'static str); 3] {
    match lang {
        crate::locale::Lang::Id => ENERGIES,
        crate::locale::Lang::En => ENERGIES_EN,
    }
}
pub fn langs(lang: crate::locale::Lang) -> [&'static str; 3] {
    match lang {
        crate::locale::Lang::Id => LANGS,
        crate::locale::Lang::En => LANGS_EN,
    }
}
pub fn eras(lang: crate::locale::Lang) -> [&'static str; 3] {
    match lang {
        crate::locale::Lang::Id => ERAS,
        crate::locale::Lang::En => ERAS_EN,
    }
}
pub fn count_estimates(lang: crate::locale::Lang) -> [&'static str; 3] {
    match lang {
        crate::locale::Lang::Id => COUNT_ESTIMATES,
        crate::locale::Lang::En => COUNT_ESTIMATES_EN,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Choices {
    pub mood: u8,
    pub seed: String,
    pub genre: Option<u8>,
    pub energy: u8,
    pub lang: u8,
    pub era: u8,
    pub count_idx: u8,
}

impl Default for Choices {
    fn default() -> Self {
        Self {
            mood: 0,
            seed: String::new(),
            genre: None,
            energy: 1,
            lang: 2,
            era: 2,
            count_idx: 1,
        }
    }
}

impl Choices {
    pub fn mood(&self) -> &'static str {
        MOODS[self.mood.min(7) as usize]
    }
    pub fn genre(&self) -> Option<&'static str> {
        self.genre.map(|g| GENRES[g.min(3) as usize])
    }
    pub fn energy(&self) -> &'static str {
        ENERGIES[self.energy.min(2) as usize].0
    }
    pub fn lang(&self) -> &'static str {
        LANGS[self.lang.min(2) as usize]
    }
    pub fn era(&self) -> &'static str {
        ERAS[self.era.min(2) as usize]
    }
    pub fn count(&self) -> usize {
        COUNTS[self.count_idx.min(2) as usize]
    }
    pub fn count_estimate(&self) -> &'static str {
        COUNT_ESTIMATES[self.count_idx.min(2) as usize]
    }
    /// Ringkasan satu baris buat panel hasil, sesuai mock:
    /// "Santai • Indie • Sedang • Campur • 20 lagu".
    pub fn summary(&self) -> String {
        self.summary_lang(crate::locale::Lang::Id)
    }
    /// Ringkasan yang sama dalam bahasa UI (fix21): mood/
    /// energi/bahasa/era/estimasi ikut bahasa; genre tetap
    /// (Pop/Indie/R&B/Lofi nama gaya). `era` "Bebas"/"Any"
    /// tidak ditulis, sama seperti summary() lama.
    pub fn summary_lang(&self, lang: crate::locale::Lang) -> String {
        let mut parts: Vec<String> = vec![moods(lang)[self.mood.min(7) as usize].to_string()];
        if let Some(g) = self.genre() {
            parts.push(g.to_string());
        }
        parts.push(energies(lang)[self.energy.min(2) as usize].0.to_string());
        parts.push(langs(lang)[self.lang.min(2) as usize].to_string());
        let era = eras(lang)[self.era.min(2) as usize];
        if era != eras(lang)[2] {
            parts.push(era.to_string());
        }
        parts.push(crate::locale::tr1(
            lang,
            crate::locale::T::SongsN,
            &(self.count()),
        ));
        parts.join(" • ")
    }
    /// Nama default playlist lokal (prep doc): "Builder — <Mood>
    /// <Genre>"; tanpa genre cuma mood.
    pub fn default_name(&self) -> String {
        match self.genre() {
            Some(g) => format!("Builder — {} {}", self.mood(), g),
            None => format!("Builder — {}", self.mood()),
        }
    }
}

/// Kata kueri per mood (kata Indonesia, sesuai chip Home).
fn mood_word(mood: &str) -> &'static str {
    match mood {
        "Santai" => "santai",
        "Fokus" => "fokus",
        "Semangat" => "semangat",
        "Sedih" => "sedih",
        "Romantis" => "romantis",
        "Tidur" => "tidur",
        "Olahraga" => "olahraga",
        "Bepergian" => "bepergian",
        _ => "santai",
    }
}

fn push_word(out: &mut Vec<String>, w: &str) {
    if !w.is_empty() {
        out.push(w.to_string());
    }
}

/// Kueri utama + cadangan (prep doc): utama = mood + genre +
/// energi + bahasa + era; cadangan 1 = tanpa era + energi;
/// cadangan 2 = mood saja. Kueri yang sama persis tidak didobel.
pub fn build_queries(c: &Choices) -> Vec<String> {
    let mut main: Vec<String> = vec!["lagu".into()];
    push_word(&mut main, mood_word(c.mood()));
    if let Some(g) = c.genre() {
        push_word(&mut main, &g.to_lowercase());
    }
    match c.energy() {
        "Slow" => push_word(&mut main, "slow acoustic"),
        "Ngebut" => push_word(&mut main, "upbeat energetic"),
        _ => {}
    }
    match c.lang() {
        "Indo" => push_word(&mut main, "indonesia"),
        "Barat" => push_word(&mut main, "western english"),
        _ => {}
    }
    match c.era() {
        "2010-an" => push_word(&mut main, "2010s"),
        "2020-an" => push_word(&mut main, "2020s"),
        _ => {}
    }
    let mut out = vec![main.join(" ")];
    let mut fallback: Vec<String> = vec!["lagu".into()];
    push_word(&mut fallback, mood_word(c.mood()));
    if let Some(g) = c.genre() {
        push_word(&mut fallback, &g.to_lowercase());
    }
    if c.lang() == "Indo" {
        push_word(&mut fallback, "indonesia");
    } else if c.lang() == "Barat" {
        push_word(&mut fallback, "western english");
    }
    let fallback = fallback.join(" ");
    if fallback != out[0] {
        out.push(fallback);
    }
    let mood_only = format!("lagu {}", mood_word(c.mood()));
    if !out.contains(&mood_only) {
        out.push(mood_only);
    }
    // Kueri tambahan kalau hasil masih kurang (Cari lagi dari sumber
    // lain, bukan isi lagu lama): mood populer.
    let pop = format!("lagu {} populer", mood_word(c.mood()));
    if !out.contains(&pop) {
        out.push(pop);
    }
    out
}

/// Normalisasi judul kategori server buat dicocokkan dengan
/// mood: huruf kecil, tanpa spasi/tanda baca, tanpa "!" di
/// ujung ("Semangat!" di chip APK = "Semangat", "Olah Raga"
/// server = "Olahraga" pilihan).
fn norm_mood(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// Params halaman kategori server buat mood ini, kalau ada.
/// Tidak ada yang cocok = None (langkah kategori dilewati
/// jujur, bukan dikarang).
pub fn category_params_for_mood(cats: &[Category], mood: &str) -> Option<String> {
    let want = norm_mood(mood);
    cats.iter()
        .find(|c| norm_mood(&c.title) == want)
        .map(|c| c.params.clone())
}

/// Filter hide explicit/video desktop (heuristik judul, sama
/// persis dengan App::filtered_out di actions.rs — server
/// tidak kirim flag ke daftar desktop). Dipisah ke sini biar
/// merge bisa dites tanpa App.
pub fn is_filtered(title: &str, artist: &str, hide_explicit: bool, hide_video: bool) -> bool {
    let s = format!("{title} {artist}").to_lowercase();
    (hide_explicit && (s.contains("explicit") || title.contains("[E]")))
        || (hide_video && (s.contains("official video") || s.contains("music video")))
}

/// Gabung hasil dari beberapa sumber (urutan = prioritas):
/// dedupe by Track::key, buang yang kena filter, buang lagu
/// YouTube tanpa videoId, buang yang sudah ada di `exclude`
/// (riwayat/antrean/disukai/playlist Builder sebelumnya — bukan
/// lagu baru), buang yang terlalu panjang / pola ambience kecuali
/// `allow_long`, potong ke `count`. Balik (lagu, jumlah dilewati)
/// — dilewati = duplikat + kena filter + tanpa videoId + sudah
/// dikenal + terlalu panjang, dihitung dari semua sumber yang
/// diperiksa.
pub fn merge(
    sources: Vec<Vec<Track>>,
    count: usize,
    hide_explicit: bool,
    hide_video: bool,
    exclude: &HashSet<String>,
    allow_long: bool,
) -> (Vec<Track>, usize) {
    let mut out: Vec<Track> = Vec::new();
    let mut skipped = 0usize;
    for src in &sources {
        for t in src {
            let no_id = matches!(&t.source, crate::model::Source::YouTube { video_id } if video_id.is_empty());
            if no_id || is_filtered(&t.title, &t.artist, hide_explicit, hide_video) {
                skipped += 1;
                continue;
            }
            if exclude.contains(&t.key()) {
                skipped += 1;
                continue;
            }
            if is_too_long(t, allow_long) {
                skipped += 1;
                continue;
            }
            if out.iter().any(|x: &Track| x.key() == t.key()) {
                skipped += 1;
                continue;
            }
            // Sudah cukup: sisa yang lolos tidak dihitung
            // dilewati (bukan ditolak, cuma tidak dibutuhkan).
            if out.len() < count {
                out.push(t.clone());
            }
        }
    }
    (out, skipped)
}

/// Nama unik lawan playlist yang sudah ada: tambah " (2)",
/// " (3)", … kalau tabrakan (prep doc).
pub fn unique_name(existing: &[String], base: &str) -> String {
    if !existing.iter().any(|n| n == base) {
        return base.to_string();
    }
    let mut i = 2;
    loop {
        let cand = format!("{base} ({i})");
        if !existing.iter().any(|n| n == &cand) {
            return cand;
        }
        i += 1;
    }
}

/// Total durasi detik hasil nyata (durasi 0 = tidak diketahui,
/// tidak ikut dihitung).
pub fn total_duration(tracks: &[Track]) -> f64 {
    tracks
        .iter()
        .map(|t| t.duration_sec)
        .filter(|d| *d > 0.0)
        .sum()
}

/// Estimasi durasi dari total NYATA, gaya mock: "± 40 mnt",
/// "± 1 j 20 mnt", "± 2 jam". Total 0 (durasi belum diketahui)
/// = estimasi kasar dari jumlah lagu.
pub fn format_total(total_sec: f64, count: usize) -> String {
    if total_sec <= 0.0 {
        let idx = COUNTS.iter().position(|c| *c == count).unwrap_or(1);
        return COUNT_ESTIMATES[idx].to_string();
    }
    let mins = (total_sec / 60.0).round() as u64;
    if mins < 60 {
        format!("± {mins} mnt")
    } else if mins % 60 == 0 {
        let h = mins / 60;
        if h == 1 {
            "± 1 jam".to_string()
        } else {
            format!("± {h} jam")
        }
    } else {
        format!("± {} j {} mnt", mins / 60, mins % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Source;

    fn track(title: &str, artist: &str, id: &str, dur: f64) -> Track {
        Track {
            title: title.into(),
            artist: artist.into(),
            album: String::new(),
            duration_sec: dur,
            cover_url: None,
            source: Source::YouTube {
                video_id: id.into(),
            },
        }
    }

    #[test]
    fn query_utama_sesuai_prep_doc() {
        let mut c = Choices::default();
        c.genre = Some(1); // Indie
        c.lang = 0; // Indo
        let q = build_queries(&c);
        assert_eq!(q[0], "lagu santai indie indonesia");
        // Fokus + Lofi, tanpa kata tempo/bahasa/era.
        let mut c2 = Choices::default();
        c2.mood = 1;
        c2.genre = Some(3);
        assert_eq!(build_queries(&c2)[0], "lagu fokus lofi");
        // Semangat + Ngebut + Indo.
        let mut c3 = Choices::default();
        c3.mood = 2;
        c3.energy = 2;
        c3.lang = 0;
        assert_eq!(
            build_queries(&c3)[0],
            "lagu semangat upbeat energetic indonesia"
        );
    }

    #[test]
    fn query_cadangan_tidak_dobel() {
        let c = Choices::default(); // Santai, Campur, Bebas, Sedang
        let q = build_queries(&c);
        assert_eq!(
            q,
            vec!["lagu santai".to_string(), "lagu santai populer".to_string()]
        );
        let mut c2 = Choices::default();
        c2.era = 0; // 2010-an
        let q2 = build_queries(&c2);
        assert_eq!(q2[0], "lagu santai 2010s");
        assert_eq!(q2[1], "lagu santai");
        assert_eq!(q2[2], "lagu santai populer");
        assert_eq!(q2.len(), 3);
    }

    #[test]
    fn merge_dedupe_filter_potong_dan_hitung_dilewati() {
        let a = track("A", "X", "v1", 200.0);
        let b = track("B", "Y", "v2", 180.0);
        let dup = track("A", "X", "v1", 200.0);
        let expl = track("C explicit", "Z", "v3", 100.0);
        let no_id = track("D", "W", "", 100.0);
        let (out, skipped) = merge(
            vec![vec![a, b], vec![dup, expl, no_id]],
            2,
            true,
            false,
            &HashSet::new(),
            false,
        );
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].title, "A");
        assert_eq!(out[1].title, "B");
        // Duplikat + explicit + tanpa videoId = 3 dilewati.
        assert_eq!(skipped, 3);
    }

    #[test]
    fn merge_filter_mati_tidak_membuang() {
        let expl = track("C explicit", "Z", "v3", 100.0);
        let (out, skipped) = merge(vec![vec![expl]], 10, false, false, &HashSet::new(), false);
        assert_eq!(out.len(), 1);
        assert_eq!(skipped, 0);
    }

    #[test]
    fn merge_buang_panjang_ambience_dan_yang_sudah_dikenal() {
        // Kasus laporan Mr Wan: Jazz Cafe 121mnt, Increase Brain
        // Power 43mnt, 3 Hours Chill Lofi 183mnt — semuanya dibuang,
        // lagu normal 3-4 menit lolos.
        let long1 = track(
            "Jazz Cafe Music - Coffee Shop Ambience for Work & Study",
            "Rainy Jazz Club",
            "v1",
            7260.0,
        );
        let long2 = track(
            "Increase Brain Power Enhance Intelligence",
            "Music Body and Spirit",
            "v2",
            2608.0,
        );
        let long3 = track(
            "3 Hours of Chill Lofi Music for DEEP Sleep or Study Session",
            "Lumosound",
            "v3",
            11017.0,
        );
        let ok = track("Dunia Yang Nanti", "Raim Laode", "v4", 240.0);
        let seen = track("To the Bone", "Pamungkas", "v5", 300.0);
        let mut exclude = HashSet::new();
        exclude.insert("yt:v5".to_string());
        let (out, skipped) = merge(
            vec![vec![long1, long2, long3, ok, seen]],
            10,
            false,
            false,
            &exclude,
            false,
        );
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].title, "Dunia Yang Nanti");
        assert_eq!(skipped, 4);
        // Longform memang diminta (mood Tidur): durasi + pola lolos.
        let (out2, _) = merge(
            vec![vec![track(
                "Deep Sleep Ambience 8 Hours",
                "X",
                "v9",
                28800.0,
            )]],
            10,
            false,
            false,
            &HashSet::new(),
            true,
        );
        assert_eq!(out2.len(), 1);
        // Durasi 0 (server tidak kirim) tidak bisa dinilai — lolos.
        let (out3, _) = merge(
            vec![vec![track("Lagu Tanpa Durasi", "X", "v8", 0.0)]],
            10,
            false,
            false,
            &HashSet::new(),
            false,
        );
        assert_eq!(out3.len(), 1);
    }

    #[test]
    fn wants_longform_hanya_kalau_diminta() {
        let mut c = Choices::default(); // Santai
        assert!(!wants_longform(&c));
        c.mood = 5; // Tidur
        assert!(wants_longform(&c));
        let mut c2 = Choices::default();
        c2.seed = "sleep ambience 8 hours".into();
        assert!(wants_longform(&c2));
    }

    #[test]
    fn nama_default_dan_unik() {
        let mut c = Choices::default();
        assert_eq!(c.default_name(), "Builder — Santai");
        c.genre = Some(1);
        assert_eq!(c.default_name(), "Builder — Santai Indie");
        let existing = vec![
            "Builder — Santai".to_string(),
            "Builder — Santai (2)".to_string(),
        ];
        assert_eq!(
            unique_name(&existing, "Builder — Santai"),
            "Builder — Santai (3)"
        );
        assert_eq!(unique_name(&existing, "Builder — Fokus"), "Builder — Fokus");
    }

    #[test]
    fn ringkasan_sesuai_mock() {
        let mut c = Choices::default();
        c.genre = Some(1);
        assert_eq!(c.summary(), "Santai • Indie • Sedang • Campur • 20 lagu");
        let mut c2 = Choices::default();
        c2.era = 0;
        assert_eq!(c2.summary(), "Santai • Sedang • Campur • 2010-an • 20 lagu");
    }

    #[test]
    fn ringkasan_bahasa_inggris() {
        // fix21: summary_lang(En) — mood/energi/bahasa/era ikut
        // bahasa; genre tetap (nama gaya); era "Any" tidak ditulis.
        let mut c = Choices::default();
        c.genre = Some(1);
        assert_eq!(
            c.summary_lang(crate::locale::Lang::En),
            "Chill • Indie • Medium • Mixed • 20 songs"
        );
        let mut c2 = Choices::default();
        c2.era = 0;
        assert_eq!(
            c2.summary_lang(crate::locale::Lang::En),
            "Chill • Medium • Mixed • 2010s • 20 songs"
        );
    }

    #[test]
    fn format_total_dari_durasi_nyata() {
        assert_eq!(format_total(2400.0, 10), "± 40 mnt");
        assert_eq!(format_total(4800.0, 20), "± 1 j 20 mnt");
        assert_eq!(format_total(7200.0, 30), "± 2 jam");
        assert_eq!(format_total(3600.0, 10), "± 1 jam");
        assert_eq!(format_total(0.0, 20), "± 1 j 20 mnt");
    }

    #[test]
    fn kategori_mood_cocok_walau_beda_tulis() {
        let cats = vec![
            Category {
                title: "Semangat!".into(),
                params: "p1".into(),
            },
            Category {
                title: "Olah Raga".into(),
                params: "p2".into(),
            },
        ];
        assert_eq!(
            category_params_for_mood(&cats, "Semangat"),
            Some("p1".into())
        );
        assert_eq!(
            category_params_for_mood(&cats, "Olahraga"),
            Some("p2".into())
        );
        assert_eq!(category_params_for_mood(&cats, "Santai"), None);
    }
}
