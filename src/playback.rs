//! Pemetaan state engine -> status SMTC, murni dan bisa dites tanpa Windows.
//!
//! Bug nyata 2026-12-10: TryPause dari luar membekukan posisi tapi status
//! SMTC tetap "Playing", karena event Pause tidak pernah diteruskan ke
//! SetPlaybackStatus dan update berkala cuma jalan saat playing.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaybackState {
    Playing,
    Paused,
    Stopped,
}

impl PlaybackState {
    /// `started`: user sudah menekan play untuk lagu sekarang (termasuk
    /// saat stream masih diambil). `loaded`: engine benar-benar memegang
    /// lagu. `playing`: engine tidak pause. `has_error`: engine/stream gagal.
    pub fn from_engine(started: bool, loaded: bool, playing: bool, has_error: bool) -> Self {
        if has_error || !started {
            PlaybackState::Stopped
        } else if !loaded {
            // Stream masih diambil sesudah user menekan play: niatnya main.
            PlaybackState::Playing
        } else if playing {
            PlaybackState::Playing
        } else {
            PlaybackState::Paused
        }
    }

    /// Rate buat timeline SMTC: posisi diam saat pause/stop.
    pub fn rate(self) -> f64 {
        match self {
            PlaybackState::Playing => 1.0,
            PlaybackState::Paused | PlaybackState::Stopped => 0.0,
        }
    }
}

/// Layout empty-state: ikon + teks satu grup, center matematis di area.
/// Mengembalikan (pusat ikon x, pusat ikon y, rect teks l/t/r/b).
/// Grup: ikon 44 + gap 12 + teks 20 = 76 tinggi; pusat grup = pusat area.
pub fn empty_state_layout(
    area_left: f32,
    area_top: f32,
    area_right: f32,
    area_bottom: f32,
) -> (f32, f32, (f32, f32, f32, f32)) {
    const ICON: f32 = 44.0;
    const GAP: f32 = 12.0;
    const TEXT_H: f32 = 20.0;
    let group_h = ICON + GAP + TEXT_H;
    let cx = (area_left + area_right) / 2.0;
    let cy = (area_top + area_bottom) / 2.0;
    let group_top = cy - group_h / 2.0;
    let icon_cy = group_top + ICON / 2.0;
    let text_top = group_top + ICON + GAP;
    // Teks selebar area dikurangi padding 40+40, alignment center yang
    // menengahkan glyph-nya; rect-nya sendiri simetris terhadap cx.
    let text = (
        area_left + 40.0,
        text_top,
        area_right - 40.0,
        text_top + TEXT_H,
    );
    (cx, icon_cy, text)
}

/// Target seek yang aman dikirim ke decoder. Bug Mr Wan 18:06 WIB:
/// timeline diatur-atur (drag seek berulang, seek dekat ujung, seek
/// pas pause) bikin play ngebug. Seek persis di/lewat durasi bikin
/// symphonia error atau player kosong dengan posisi terakhir basi,
/// lalu vonisnya "berhenti sebelum habis". Jadi target dijepit
/// menyisakan ekor 0,75 detik: lagu main sampai habis sendiri dan
/// auto-next lewat jalur ended yang jujur. Durasi tidak diketahui
/// (file lokal tanpa metadata): cuma jepit bawah.
pub fn clamp_seek(sec: f64, duration_sec: f64) -> f64 {
    if !sec.is_finite() {
        return 0.0;
    }
    let sec = sec.max(0.0);
    if duration_sec > 1.5 {
        sec.min(duration_sec - 0.75)
    } else if duration_sec > 0.0 {
        sec.min(duration_sec / 2.0)
    } else {
        sec
    }
}

/// Vonis akhir lagu saat player kosong. Player kosong TIDAK selalu
/// berarti lagu habis: stream yang putus di tengah (403 sesudah
/// 1 MiB, jaringan mati) juga mengosongkan player, dan dulu itu
/// langsung auto-next seolah lagu selesai (bug Mr Wan 2026-12-10).
#[derive(Clone, Debug, PartialEq)]
pub enum TrackEnd {
    /// Habis beneran: EOF stream tercapai atau posisi sudah di ujung.
    Ended,
    /// Putus di tengah: tampilkan error, jangan skip diam-diam.
    Failed(String),
}

pub fn track_end(
    pos_sec: f64,
    duration_sec: f64,
    reader_eof: bool,
    reader_error: Option<&str>,
) -> TrackEnd {
    if let Some(e) = reader_error {
        if !reader_eof {
            return TrackEnd::Failed(e.to_string());
        }
    }
    if reader_eof {
        return TrackEnd::Ended;
    }
    // Tanpa info reader (file lokal): posisi mendekati durasi = habis.
    // Toleransi 3 detik buat metadata yang meleset sedikit.
    if duration_sec > 0.0 && pos_sec >= duration_sec - 3.0 {
        return TrackEnd::Ended;
    }
    if duration_sec > 0.0 && pos_sec < duration_sec - 10.0 {
        return TrackEnd::Failed("Lagu berhenti sebelum habis. Coba putar lagi.".to_string());
    }
    TrackEnd::Ended
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_end_bedakan_habis_vs_putus() {
        // v0.1.55 R3: Ended = EOF / di ujung; Failed = putus
        // di tengah (error reader, posisi jauh dari ujung).
        // Vonis ini yang menentukan auto-recover vs auto-next.
        assert_eq!(track_end(300.0, 300.0, true, None), TrackEnd::Ended);
        assert_eq!(track_end(297.0, 300.0, false, None), TrackEnd::Ended);
        assert!(matches!(
            track_end(120.0, 300.0, false, Some("403")),
            TrackEnd::Failed(_)
        ));
        assert!(matches!(
            track_end(120.0, 300.0, false, None),
            TrackEnd::Failed(_)
        ));
        // Error reader + EOF bersamaan = habis, bukan gagal.
        assert_eq!(track_end(299.0, 300.0, true, Some("403")), TrackEnd::Ended);
        // Dekat ujung (<10 dtk dari durasi) tanpa info reader
        // = habis, bukan gagal.
        assert_eq!(track_end(295.0, 300.0, false, None), TrackEnd::Ended);
    }
}
