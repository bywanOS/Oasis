//! Registrasi SystemMediaTransportControls asli ke HWND.
//! Ini yang bikin Nomad (dan overlay Windows) membaca lagu yang diputar,
//! menggantikan akal-akalan baca player.json Resona.
use std::sync::mpsc::Sender;
use windows::core::{Interface, HSTRING};
use windows::Foundation::{TimeSpan, TypedEventHandler};
use windows::Media::{
    MediaPlaybackStatus, MediaPlaybackType, PlaybackPositionChangeRequestedEventArgs,
    SystemMediaTransportControls, SystemMediaTransportControlsButton,
    SystemMediaTransportControlsButtonPressedEventArgs,
    SystemMediaTransportControlsTimelineProperties,
};
use windows::Storage::Streams::{
    DataWriter, InMemoryRandomAccessStream, RandomAccessStreamReference,
};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::WinRT::ISystemMediaTransportControlsInterop;

#[derive(Clone, Debug)]
pub enum SmtcEvent {
    Play,
    Pause,
    Next,
    Previous,
    Seek(f64),
}

pub struct Smtc {
    controls: SystemMediaTransportControls,
}

impl Smtc {
    pub fn register(hwnd: HWND, tx: Sender<SmtcEvent>) -> Option<Smtc> {
        unsafe {
            let interop: ISystemMediaTransportControlsInterop =
                windows::core::factory::<SystemMediaTransportControls, _>().ok()?;
            let controls: SystemMediaTransportControls = interop.GetForWindow(hwnd).ok()?;
            let _ = controls.SetIsEnabled(true);
            let _ = controls.SetIsPlayEnabled(true);
            let _ = controls.SetIsPauseEnabled(true);
            let _ = controls.SetIsNextEnabled(true);
            let _ = controls.SetIsPreviousEnabled(true);
            let tx_btn = tx.clone();
            let handler = TypedEventHandler::<
                SystemMediaTransportControls,
                SystemMediaTransportControlsButtonPressedEventArgs,
            >::new(move |_, args| {
                if let Some(args) = args.as_ref() {
                    if let Ok(btn) = args.Button() {
                        let ev = match btn {
                            SystemMediaTransportControlsButton::Play => Some(SmtcEvent::Play),
                            SystemMediaTransportControlsButton::Pause => Some(SmtcEvent::Pause),
                            SystemMediaTransportControlsButton::Next => Some(SmtcEvent::Next),
                            SystemMediaTransportControlsButton::Previous => {
                                Some(SmtcEvent::Previous)
                            }
                            _ => None,
                        };
                        if let Some(ev) = ev {
                            let _ = tx_btn.send(ev);
                        }
                    }
                }
                Ok(())
            });
            let _ = controls.ButtonPressed(&handler);
            let tx_seek = tx;
            let seek_handler = TypedEventHandler::<
                SystemMediaTransportControls,
                PlaybackPositionChangeRequestedEventArgs,
            >::new(move |_, args| {
                if let Some(args) = args.as_ref() {
                    if let Ok(pos) = args.RequestedPlaybackPosition() {
                        let _ = tx_seek.send(SmtcEvent::Seek(pos.Duration as f64 / 10_000_000.0));
                    }
                }
                Ok(())
            });
            let _ = controls.PlaybackPositionChangeRequested(&seek_handler);
            Some(Smtc { controls })
        }
    }

    pub fn update_track(&self, title: &str, artist: &str, album: &str, cover: Option<&[u8]>) {
        {
            if let Ok(updater) = self.controls.DisplayUpdater() {
                let _ = updater.SetType(MediaPlaybackType::Music);
                if let Ok(music) = updater.MusicProperties() {
                    let _ = music.SetTitle(&HSTRING::from(title));
                    let _ = music.SetArtist(&HSTRING::from(artist));
                    let _ = music.SetAlbumTitle(&HSTRING::from(album));
                }
                if let Some(bytes) = cover {
                    if let Some(reference) = stream_reference(bytes) {
                        let _ = updater.SetThumbnail(&reference);
                    }
                }
                let _ = updater.Update();
            }
        }
    }

    pub fn update_state(
        &self,
        state: oasis::playback::PlaybackState,
        pos_sec: f64,
        duration_sec: f64,
    ) {
        use oasis::playback::PlaybackState;
        let _ = self.controls.SetPlaybackStatus(match state {
            PlaybackState::Playing => MediaPlaybackStatus::Playing,
            PlaybackState::Paused => MediaPlaybackStatus::Paused,
            PlaybackState::Stopped => MediaPlaybackStatus::Stopped,
        });
        // Rate 0 saat pause/stop supaya Windows/Nomad tidak mengira
        // posisi tetap jalan (bug status bohong 2026-12-10).
        let _ = self.controls.SetPlaybackRate(state.rate());
        if duration_sec > 0.0 {
            if let Ok(timeline) = SystemMediaTransportControlsTimelineProperties::new() {
                let end = (duration_sec * 10_000_000.0) as i64;
                let _ = timeline.SetStartTime(TimeSpan { Duration: 0 });
                let _ = timeline.SetEndTime(TimeSpan { Duration: end });
                let _ = timeline.SetMinSeekTime(TimeSpan { Duration: 0 });
                let _ = timeline.SetMaxSeekTime(TimeSpan { Duration: end });
                let _ = timeline.SetPosition(TimeSpan {
                    Duration: (pos_sec.clamp(0.0, duration_sec) * 10_000_000.0) as i64,
                });
                let _ = self.controls.UpdateTimelineProperties(&timeline);
            }
        }
    }
}

fn stream_reference(bytes: &[u8]) -> Option<RandomAccessStreamReference> {
    {
        let stream = InMemoryRandomAccessStream::new().ok()?;
        let writer = DataWriter::CreateDataWriter(&stream.GetOutputStreamAt(0).ok()?).ok()?;
        writer.WriteBytes(bytes).ok()?;
        writer.StoreAsync().ok()?.get().ok()?;
        writer.FlushAsync().ok()?.get().ok()?;
        let _ = writer.DetachStream();
        stream.Seek(0).ok()?;
        RandomAccessStreamReference::CreateFromStream(
            &stream
                .cast::<windows::Storage::Streams::IRandomAccessStream>()
                .ok()?,
        )
        .ok()
    }
}
