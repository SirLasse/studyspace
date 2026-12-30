# StudySpace

A lightweight, **100% offline solo study workspace for Linux**, inspired by StudyTogether and built with **Tauri v2 (Rust + Svelte 5)**.

Designed for calm, distraction-free deep work on Linux desktops (tested on KDE Plasma / Wayland) — no accounts, no telemetry, no cloud lock-in, and under 4 MiB packaged as `.deb`.

---

## Features

- **Study Timer:** Pomodoro (configurable focus, short/long breaks, cycle counter, auto-start), custom Countdown, and open Stopwatch. Partial focus blocks (`>= 30s`) are automatically saved on reset, mode switch, or app close.
- **Custom Colored Subjects:** Create and delete subjects with custom colors; track time and goals per subject.
- **Persistent Goals & Brain Dump:** Keep session/study goals and quick brain-dump notes stored locally in SQLite across sessions until you manually delete them — with 1-click **Markdown (`.md`) export** (great for Obsidian).
- **Animated Scenes & Local Video/Image Loops:** 8 built-in lightweight Canvas scenes (*Lo-Fi Night, Rainy Window, Starfield, Warm Library, Ocean, Golden Hour, Forest, Storm*) plus local image/GIF/MP4/WebM wallpaper loops streamed seamlessly via an internal loopback range server.
- **Offline Ambient Audio Mixer:** Built-in Web Audio synthesizer (Rain, Brown/Pink/White Noise, Fireplace) + import local audio files/folders (MP3/OGG/FLAC/WAV) with saved mix levels.
- **Local Spotify / Media Controls (Linux MPRIS):** Controls your running Spotify desktop/browser client (`spotify`, `spotifyd`, `ncspot`, Firefox, etc.) directly over D-Bus — including cover art, track metadata, progress bar, and playback controls without API keys or DRM issues.
- **Guided Breathwork (Pranayama & Breathwork):** 10 guided breathing techniques (*Nervous System Reset / Physiological Sigh, 4-6 Calming, 4-2-6 Focus Reset, Box Breathing, Sama Vritti, Coherent 5.5-5.5, Ujjayi, 4-7-8, Nadi Shodhana, Morning Energy & Retention*) with an animated breathing orb, technique benefits, and optional 432 Hz phase chimes.
- **Wisdom & Focus Quotes:** 36 offline quotes spanning Buddhism, Yoga, and Stoic/Deep-Work philosophy.
- **Statistics & Full-Year Heatmap:** Daily goal progress, streaks, 14-day bar chart, subject breakdown, full calendar-year activity heatmap, and CSV/JSON export.
- **Linux Desktop Integration:** System tray icon with live timer tooltip, live remaining time in window title / taskbar, desktop notifications, draggable & resizable floating widgets, **Performance / Lite Mode** (disables glass blur for maximum smoothness), and Mini Timer mode.

---

## XDG Data Paths

All user data stays strictly on your machine:

- **Config:** `~/.config/studyspace/config.json`
- **SQLite Database:** `~/.local/share/studyspace/studyspace.db`

---

## Keyboard Shortcuts

| Key | Action |
| --- | --- |
| `Space` | Start / Pause timer |
| `R` | Reset timer (saves focus time `>= 30s`) |
| `M` | Toggle Mini Timer mode |
| `F11` | Toggle Fullscreen |

---

## Building from Source (Debian / Ubuntu / Parrot OS)

### 1. Install Linux system dependencies
```bash
sudo apt update && sudo apt install -y \
  libwebkit2gtk-4.1-dev \
  build-essential \
  curl \
  wget \
  file \
  libxdo-dev \
  libssl-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev \
  nodejs \
  npm
```

Make sure Rust (`cargo`) is installed via [rustup.rs](https://rustup.rs).

### 2. Run in development or build `.deb`
```bash
npm install
npm run tauri dev      # Development mode
npm run tauri build    # Release binary + .deb package
```

The `.deb` package is created at:
`src-tauri/target/release/bundle/deb/StudySpace_<version>_amd64.deb`

---

## License

MIT License — see [LICENSE](LICENSE).
