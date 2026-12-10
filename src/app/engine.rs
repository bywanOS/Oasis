//! Engine playback satu untuk lokal + stream: rodio (symphonia) di thread sendiri.
use mpb::range_reader::HttpRangeReader;
use std::io::BufReader;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub enum Cmd {
    PlayLocal(String),
    PlayStream { url: String, content_length: Option<u64> },
    Toggle,
    Pause,
    Resume,
    Stop,
    Seek(f64),
    Volume(f32),
}

#[derive(Clone, Default)]
pub struct EngineState {
    pub playing: bool,
    pub loaded: bool,
    pub pos_sec: f64,
    pub ended_seq: u64,
    pub error: Option<String>,
}

pub struct Engine {
    tx: Sender<Cmd>,
    pub state: Arc<Mutex<EngineState>>,
}

impl Engine {
    pub fn spawn() -> Engine {
        let (tx, rx) = channel::<Cmd>();
        let state = Arc::new(Mutex::new(EngineState::default()));
        let st = state.clone();
        // Stack 1 MiB (default Rust 2 MiB): decoder symphonia butuh
        // ruang, tapi tidak sedalam itu. Commit stack ikut Private.
        let _ = std::thread::Builder::new()
            .name("engine".into())
            .stack_size(1024 * 1024)
            .spawn(move || run(rx, st));
        Engine { tx, state }
    }
    pub fn send(&self, cmd: Cmd) {
        let _ = self.tx.send(cmd);
    }
    pub fn snapshot(&self) -> EngineState {
        self.state.lock().map(|s| s.clone()).unwrap_or_default()
    }
}

fn run(rx: Receiver<Cmd>, state: Arc<Mutex<EngineState>>) {
    // Sink audio dibuka LAZY saat lagu pertama diputar, bukan saat app
    // launch: WASAPI/COM audio tidak perlu hidup selama idle
    // (audit RAM 2026-12-10; ini nurunin idle, bukan angka streaming).
    let mut sink: Option<(rodio::MixerDeviceSink, rodio::Player)> = None;
    let mut volume = 0.8f32;
    let mut was_loaded = false;
    loop {
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(cmd) => match cmd {
                Cmd::PlayLocal(path) => {
                    let Some(player) = ensure_player(&mut sink, &state, volume) else {
                        continue;
                    };
                    player.stop();
                    match std::fs::File::open(&path) {
                        Ok(f) => match rodio::Decoder::try_from(BufReader::with_capacity(32 * 1024, f)) {
                            Ok(src) => {
                                player.append(src);
                                player.set_volume(volume);
                                player.play();
                                set(&state, true, true, None);
                            }
                            Err(e) => set(&state, false, false, Some(format!("File tidak bisa diputar: {e}"))),
                        },
                        Err(e) => set(&state, false, false, Some(format!("File tidak kebuka: {e}"))),
                    }
                }
                Cmd::PlayStream { url, content_length } => {
                    let Some(player) = ensure_player(&mut sink, &state, volume) else {
                        continue;
                    };
                    player.stop();
                    match HttpRangeReader::new(url, content_length) {
                        Ok(reader) => match rodio::Decoder::try_from(BufReader::with_capacity(32 * 1024, reader)) {
                            Ok(src) => {
                                player.append(src);
                                player.set_volume(volume);
                                player.play();
                                set(&state, true, true, None);
                            }
                            Err(e) => set(&state, false, false, Some(format!("Stream tidak bisa diputar: {e}"))),
                        },
                        Err(e) => set(&state, false, false, Some(format!("Stream tidak kebuka: {e}"))),
                    }
                }
                Cmd::Toggle => {
                    if let Some((_, player)) = &sink {
                        if player.is_paused() {
                            player.play();
                        } else {
                            player.pause();
                        }
                    }
                }
                Cmd::Pause => {
                    if let Some((_, player)) = &sink {
                        player.pause();
                    }
                }
                Cmd::Resume => {
                    if let Some((_, player)) = &sink {
                        player.play();
                    }
                }
                Cmd::Stop => {
                    if let Some((_, player)) = &sink {
                        player.stop();
                    }
                    set(&state, false, false, None);
                }
                Cmd::Seek(sec) => {
                    if let Some((_, player)) = &sink {
                        let _ = player.try_seek(Duration::from_secs_f64(sec.max(0.0)));
                    }
                }
                Cmd::Volume(v) => {
                    volume = v.clamp(0.0, 1.0);
                    if let Some((_, player)) = &sink {
                        player.set_volume(volume);
                    }
                }
            },
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
        }
        // Deteksi lagu habis: tadinya loaded, sekarang antrean player kosong.
        let loaded_now = sink.as_ref().map(|(_, p)| !p.empty()).unwrap_or(false);
        if let Ok(mut s) = state.lock() {
            if was_loaded && !loaded_now && s.loaded {
                s.ended_seq += 1;
                s.playing = false;
                s.loaded = false;
                s.pos_sec = 0.0;
            } else if loaded_now {
                if let Some((_, player)) = &sink {
                    s.loaded = true;
                    s.playing = !player.is_paused();
                    s.pos_sec = player.get_pos().as_secs_f64();
                }
            }
        }
        was_loaded = loaded_now;
    }
}

fn ensure_player<'a>(
    sink: &'a mut Option<(rodio::MixerDeviceSink, rodio::Player)>,
    state: &Arc<Mutex<EngineState>>,
    volume: f32,
) -> Option<&'a rodio::Player> {
    if sink.is_none() {
        match rodio::DeviceSinkBuilder::open_default_sink() {
            Ok(handle) => {
                let player = rodio::Player::connect_new(&handle.mixer());
                player.set_volume(volume);
                *sink = Some((handle, player));
            }
            Err(e) => {
                set(
                    state,
                    false,
                    false,
                    Some(format!("Perangkat audio tidak kebuka: {e}")),
                );
                return None;
            }
        }
    }
    sink.as_ref().map(|(_, p)| p)
}

fn set(state: &Arc<Mutex<EngineState>>, playing: bool, loaded: bool, error: Option<String>) {
    if let Ok(mut s) = state.lock() {
        s.playing = playing;
        s.loaded = loaded;
        s.pos_sec = 0.0;
        s.error = error;
    }
}
