<div align="center">

<img src="https://bywan.my.id/oasis/img/logo-oasis.png" alt="Oasis logo — a turquoise resonance wave, the wave ring is the O of Oasis" width="128">

# Oasis

**Open Audio Streaming & Internal Songs**

The music player I built to stay light — Rust + Win32/Direct2D on Windows,
no heavy framework, no WebView running all the time.

[![Windows](https://img.shields.io/badge/Windows-v0.1.57-0e7c86?style=flat-square)](https://github.com/bywanOS/Oasis/releases/latest)
![Android](https://img.shields.io/badge/Android-in%20the%20works-0e7c86?style=flat-square)
![Rust](https://img.shields.io/badge/Rust-Win32%20%2F%20Direct2D-123c40?style=flat-square)
[![Intro page](https://img.shields.io/badge/bywan.my.id-oasis-123c40?style=flat-square)](https://bywan.my.id/oasis/)

[Download](#download) · [Screenshots](#screenshots) · [Features](#what-oasis-can-do) ·
[Build](#running-it) · [Honest limits](#honest-limits) · [Bahasa Indonesia](README.id.md)

</div>

---

## Why Oasis exists

I built Oasis because I needed a music player that stays light. The player
I used before measured **358 MB WorkingSet / 676 MB private** on my laptop
just to play songs — way too heavy for an app whose only job is that.

So I built my own. My target is **under 80 MB of RAM while playing**. That's
a target, not a claim — the last number I measured on my own laptop was
**148.9 → 173.3 MB Private** while running (0.1.50). Still above target,
and I'm still chasing it.

I picked the name **Oasis** on December 10, 2026, together with the
Nomad–Caravan–Oasis trio. The full form is my own words: **Open Audio
Streaming & Internal Songs**. Its visual identity belongs to Oasis alone —
dark teal night, turquoise, sand — not the red-black branding of my other
work.

## Download

| Platform | Get it | Notes |
|---|---|---|
| **Windows** | [GitHub releases page](https://github.com/bywanOS/Oasis/releases/latest) | Grab the newest release there, not an old exe link floating around. Portable, no install needed. |
| **Android** | I'm still working on it | I haven't published the new Android version yet, so I'm not handing out a link I haven't decided on myself. |
| **Intro page** | [bywan.my.id/oasis](https://bywan.my.id/oasis/) | The short version, with pictures. |

## Screenshots

### Windows — real screenshots from my laptop

| Home | Browse |
|---|---|
| ![Home on Windows — real screenshot from my laptop](https://bywan.my.id/oasis/img/desktop-home.png) | ![Browse on Windows — real screenshot from my laptop](https://bywan.my.id/oasis/img/desktop-browse.png) |

![Tray flyout on Windows — real screenshot from my laptop](https://bywan.my.id/oasis/img/desktop-flyout.png)

### Android

<img src="https://bywan.my.id/oasis/img/apk-home-mock.png" alt="Home on Android — mock preview, not a device screenshot" width="320">

*Mock preview, not a device screenshot.*

### Video

Live screen recording from my laptop, 42 seconds, 0.1.50: Home → play a
song → seek the timeline → List/Card → slide the cards → hide/show Now
Playing.

<video src="https://raw.githubusercontent.com/bywanOS/Oasis/main/docs/rec50.mp4" controls width="640"></video>

[Watch the 0.1.50 recording](docs/rec50.mp4)

## What Oasis can do

| | |
|---|---|
| **YouTube Music** | Search + direct streaming, works without login too. YouTube login is optional and simple, like Resona: click Login, the Google window opens, sign in like normal, done. No Client ID, no Google Cloud. Guest mode is fully featured. I store the login session encrypted (DPAPI) on the laptop; logging out deletes it. |
| **Local songs** | Open folders/files, drag-and-drop, mp3/flac/ogg/wav/m4a/aac with metadata + embedded cover. |
| **Synced lyrics** | Line by line, auto-scroll, plus translation (9 languages) and manual lyric search when lyrics aren't found. |
| **Personal Home** | When logged in (50 songs + 11 playlists on my account), or general recommendations in guest mode. |
| **List/Card** | Home and detail pages switch between a numbered-row list and a 1:1 square-card grid. Clicking a card plays it directly — no play icon stuck on the cards. |
| **Seek timeline, 4 styles** | Solid Line, Wave, Bars, Flowing Wave. The waveform comes from real PCM peaks, not made up. |
| **Tray flyout** | Left-click the tray icon and a mini player pops up above the taskbar: cover, title, timeline, repeat/prev/play/next/heart. |
| **Queue** | Drag to reorder, repeat off/all/one, shuffle, Radio + autoplay when the queue runs out, sleep timer. |
| **Offline downloads** | Songs can be downloaded and played without internet. |
| **Real SMTC** | Title/artist/cover/position show up in the Windows overlay and media keys. |
| **Link submit, Library + deep link** | Paste a song link and it opens, my Library stays tidy, deep links work. |
| **Per-word lyric panel** | Lyrics move word by word, plus the Kinetic Wave Wall. |
| **In-app updates** | The path exists inside the app, but honestly: I've never tested it end to end. |

## Running it

Run `Oasis.exe` (Windows) — no install needed.

Build from source (cross-compile from Linux):

```bash
cargo test
cargo build --release --target x86_64-pc-windows-gnu --bin Oasis
```

Output: `target/x86_64-pc-windows-gnu/release/Oasis.exe`.

## Honest limits

> [!NOTE]
> What doesn't work yet, said plainly — version numbers are where each
> limit was last seen.

- **Innertube is YouTube Music's private interface**, not an official API.
  It can change any time and playback can break until the app is updated.
- **RAM while playing is still above the 80 MB target** (last measured
  148.9 → 173.3 MB Private on 0.1.50). I'm still working on it.
- **Video/MV mode on desktop doesn't play video yet** — still a dimmed
  cover + an honest status. On Android the MV plays.
- The seek timeline on Windows sometimes didn't show up or respond in some
  layouts — **fixed in 0.1.49**.
- Scrolling the Now Playing panel with the mouse wheel doesn't work yet
  (0.1.50).
- Picking List in the List/Card switch doesn't change the view yet (0.1.50).
- Dragging a card may start playing the song instead of just sliding it
  (0.1.50 — still being checked).
- Without login, songs that need an account/age/premium can be refused by
  YouTube.
- Streams sometimes stop around 1:05. I'm still hunting that one down.
- The lyric-source dropdown in the panel isn't proven in every condition.
- In-app updates have never been tested end to end by me.
- I haven't finished measuring RAM on the current live build (0.1.57-fix58
  on my laptop). The 0.1.50 number above is the last measurement I have.

On Linux, my own words when someone asked:

> untuk saat ini belum ada bang, nextnya lah InsyaAllah accross platform, jujur ini juga masih banyak yang perlu dioptimalin...

*(Not yet for now — next, God willing, across platforms. Honestly there's
still a lot I need to optimize.)*

## Credits

See [`CREDITS.md`](CREDITS.md).

<div align="center">

Part of the **Nomad–Caravan–Oasis** trio · [bywan.my.id](https://bywan.my.id)

</div>
