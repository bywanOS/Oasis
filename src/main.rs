#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(not(windows))]
fn main() {
    eprintln!("Music Player Bywan hanya untuk Windows. Probe: cargo run --bin probe-innertube");
}
#[cfg(windows)]
mod app;
#[cfg(windows)]
fn main() {
    app::run();
}
