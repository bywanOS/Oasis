//! Probe live innertube: search + ambil stream URL + cek Range 1KB.
//! URL stream penuh tidak pernah dicetak, cuma host + status.
use std::io::Read;

fn main() {
    let query = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "Raissa Anggiani Losing Us".into());
    println!("query: {query}");
    let (tracks, visitor) = match oasis::innertube::search(&query) {
        Ok(v) => v,
        Err(e) => {
            println!("SEARCH GAGAL: {e}");
            std::process::exit(1);
        }
    };
    println!(
        "search: {} lagu, visitorData: {}",
        tracks.len(),
        visitor.is_some()
    );
    for t in tracks.iter().take(5) {
        println!(
            "  - {} | {} | {} | {:.0}s | {:?}",
            t.title, t.artist, t.album, t.duration_sec, t.source
        );
    }
    let Some(first) = tracks.first() else {
        println!("tidak ada hasil");
        std::process::exit(1);
    };
    let oasis::model::Source::YouTube { video_id } = &first.source else {
        unreachable!()
    };
    match oasis::innertube::stream_url(video_id, visitor.as_deref()) {
        Ok(info) => {
            let host = info.url.split('/').nth(2).unwrap_or("?").to_string();
            println!(
                "stream: client={} itag={} mime={} clen={:?} host={}",
                info.client, info.itag, info.mime, info.content_length, host
            );
            // Cek Range beneran jalan (yang dipakai HttpRangeReader).
            match oasis::range_reader::HttpRangeReader::new(info.url.clone(), info.content_length) {
                Ok(mut r) => {
                    use std::io::{Seek, SeekFrom};
                    let mut buf = [0u8; 1024];
                    let n = r.read(&mut buf).unwrap_or(0);
                    // Magic bytes wajib dicek: baca 1024 byte saja tidak
                    // membuktikan formatnya bisa di-decode (opus lolos
                    // probe lama, lalu ditolak symphonia di laptop).
                    let magic: String = buf[..n.min(16)]
                        .iter()
                        .map(|b| {
                            if b.is_ascii_graphic() {
                                *b as char
                            } else {
                                '.'
                            }
                        })
                        .collect();
                    let seek_ok = r.seek(SeekFrom::Start(100_000)).is_ok()
                        && r.read(&mut buf).map(|n| n > 0).unwrap_or(false);
                    println!("range read: {n} byte, magic=[{magic}], seek+read: {seek_ok}");
                }
                Err(e) => println!("range reader gagal: {e}"),
            }
        }
        Err(e) => {
            println!("STREAM GAGAL: {e}");
            std::process::exit(2);
        }
    }
    // Home rekomendasi + isi playlist pertama.
    match oasis::innertube::home() {
        Ok(sections) => {
            for s in &sections {
                println!(
                    "home seksi \"{}\": {} lagu, {} playlist",
                    s.title,
                    s.songs.len(),
                    s.playlists.len()
                );
                for t in s.songs.iter().take(3) {
                    println!(
                        "  lagu: {} | {} | {:.0}s",
                        t.title, t.artist, t.duration_sec
                    );
                }
                for c in s.playlists.iter().take(3) {
                    println!("  playlist: {} | {}", c.title, c.subtitle);
                }
            }
            if let Some(card) = sections.iter().flat_map(|s| s.playlists.iter()).next() {
                match oasis::innertube::playlist_tracks(&card.browse_id) {
                    Ok(tracks) => println!(
                        "isi playlist \"{}\": {} lagu, pertama: {}",
                        card.title,
                        tracks.len(),
                        tracks.first().map(|t| t.title.as_str()).unwrap_or("-")
                    ),
                    Err(e) => println!("isi playlist GAGAL: {e}"),
                }
            }
        }
        Err(e) => println!("HOME GAGAL: {e}"),
    }
    // LRCLIB sekalian
    match oasis::lrclib::fetch_lyrics(
        &first.title,
        &first.artist,
        &first.album,
        first.duration_sec,
    ) {
        Some(l) => println!("lrclib: {} baris, synced={}", l.lines.len(), l.synced),
        None => println!("lrclib: tidak ketemu"),
    }
}
