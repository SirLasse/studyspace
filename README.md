<div align="center">
  <img src="src-tauri/icons/icon.svg" alt="StudySpace Logo" width="88" height="88" />
  <h1>StudySpace</h1>
  <p><strong>A lightweight, 100% offline solo study workspace for Linux.</strong></p>
  <p>Inspired by StudyTogether · Built with Tauri v2, Rust, and Svelte 5.</p>

  <p>
    <a href="https://github.com/SirLasse/studyspace/actions/workflows/ci.yml">
      <img src="https://github.com/SirLasse/studyspace/actions/workflows/ci.yml/badge.svg" alt="Linux CI" />
    </a>
    <a href="LICENSE">
      <img src="https://img.shields.io/badge/license-MIT-f0a868?style=flat" alt="MIT License" />
    </a>
    <img src="https://img.shields.io/badge/platform-Linux%20(Wayland%20%2F%20X11)-2c1f1a?style=flat&logo=linux&logoColor=f6efe8" alt="Linux" />
    <img src="https://img.shields.io/badge/Tauri-v2-24C8DB?style=flat&logo=tauri&logoColor=white" alt="Tauri v2" />
    <img src="https://img.shields.io/badge/Rust-Backend-dea584?style=flat&logo=rust&logoColor=14100f" alt="Rust" />
    <img src="https://img.shields.io/badge/Svelte-5-ff3e00?style=flat&logo=svelte&logoColor=white" alt="Svelte 5" />
  </p>
</div>

<p align="center">
  <img src="docs/screenshot.png" alt="StudySpace UI Screenshot" width="900" />
</p>

---

## Why StudySpace?

Most virtual study-room tools are heavy web apps or Electron wrappers that require accounts, cloud sync, and an active internet connection. **StudySpace** brings the calm, customizable solo-study atmosphere natively to Linux:

- **100% Offline & Private** — No accounts, no telemetry, no cloud lock-in. All data lives locally in XDG directories (`~/.config` & `~/.local/share`).
- **Lightweight Native Binary** — Packaged as a **~3.7 MiB `.deb`** with bundled SQLite and pure-Rust D-Bus integration.
- **Linux-First Integration** — Native MPRIS media controls (Spotify desktop, browser, `spotifyd`, `ncspot`), System Tray with live timer tooltip, live taskbar timer title, desktop notifications, and a **Lite Mode** toggle for smooth performance on WebKitGTK.

---

## Features

| Module | What it does |
| --- | --- |
| **Timer** | Pomodoro (custom focus / short & long breaks / cycles / auto-start), custom Countdown, and open Stopwatch. Auto-saves partial focus blocks (`>= 30s`) on reset, mode switch, or app close. |
| **Subjects** | Custom color-coded subjects (create & delete directly from the dark glass dropdown) for tracking focus time and tagging goals/notes. |
| **Goals & Brain Dump** | Persistent session/study checklist (linkable to the active timer) + persistent Brain-Dump scratchpad with **1-click Markdown (`.md`) export** (great for Obsidian). |
| **Scenes & Video Loops** | 8 built-in lightweight Canvas scenes (*Lo-Fi Night, Rainy Window, Starfield, Warm Library, Ocean, Golden Hour, Forest, Storm*) + local image/GIF/MP4/WebM wallpaper loops streamed seamlessly via an internal loopback HTTP range server. |
| **Ambient Audio Mixer** | Offline Web Audio synthesizer (*Rain, Brown/Pink/White Noise, Fireplace*) + local audio file/folder import (MP3/OGG/FLAC/WAV) with persisted mix levels. |
| **Spotify / MPRIS** | Local D-Bus controller for Spotify and any MPRIS-compatible Linux player — displays album art (including local browser cache covers), track info, progress, and playback controls without API keys or DRM issues. |
| **Breath Guide** | 10 guided breathwork & pranayama routines (*Nervous System Reset / Physiological Sigh, 4-6 Calming, 4-2-6 Focus Reset, Box Breathing, Sama Vritti, Coherent 5.5-5.5, Ujjayi, 4-7-8, Nadi Shodhana, Morning Energy & Retention*) with a pulsing orb, technique benefits, and optional 432 Hz chimes. |
| **Wisdom & Focus Quotes** | 36 offline quotes spanning Buddhism, Yoga, and Stoic/Deep-Work philosophy with category filters and 5-minute auto-rotation. |
| **Statistics & Heatmap** | Daily goal progress, current & best streaks, 14-day bar chart, subject breakdown, full calendar-year activity heatmap, and CSV/JSON export. |
| **Workspace & UX** | Draggable & content-aware resizable floating widgets, **Performance / Lite Mode** (disables glass blur), Mini Timer mode (`M`), Fullscreen (`F11`), and live remaining time in window title & tray tooltip. |

---

## Installation

### Option 1: Download `.deb` from GitHub Actions / Releases
1. Open the [Releases](https://github.com/SirLasse/studyspace/releases) or [Linux CI](https://github.com/SirLasse/studyspace/actions/workflows/ci.yml) artifacts.
2. Install the package:
   ```bash
   sudo apt install ./StudySpace_0.1.0_amd64.deb
   ```

### Option 2: Build from Source

#### System Dependencies

**Debian / Ubuntu / Parrot OS:**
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

**Arch Linux:**
```bash
sudo pacman -S --needed webkit2gtk-4.1 base-devel curl wget file openssl appmenu-gtk-module libappindicator-gtk3 librsvg nodejs npm
```

**Fedora:**
```bash
sudo dnf install webkit2gtk4.1-devel openssl-devel curl wget file libappindicator-gtk3-devel librsvg2-devel nodejs npm
```

Make sure Rust (`cargo`) is installed via [rustup.rs](https://rustup.rs).

#### Build & Run
```bash
git clone https://github.com/SirLasse/studyspace.git
cd studyspace
npm install
npm run tauri dev      # Development mode
npm run tauri build    # Release binary + .deb package
```

The built `.deb` package will be located at:
`src-tauri/target/release/bundle/deb/StudySpace_<version>_amd64.deb`

---

## Keyboard Shortcuts

All shortcuts can be customized in **Settings → Keyboard Shortcuts** (click any binding to record a new key or modifier combination):

| Default Shortcut | Action |
| --- | --- |
| `Space` | Start / Pause timer |
| `R` | Reset timer (auto-saves focus time `>= 30s`) |
| `M` | Toggle Mini Timer mode |
| `F11` | Toggle Fullscreen |
| `S` | Open / Close Statistics |
| `,` | Open Settings |
| `Esc` | Close active modal |

---

## Architecture & Data Paths

```text
src/                        # Svelte 5 + TypeScript frontend
├── components/             # Floating widgets, Canvas scenes, Audio mixer, Breath guide, Modals
└── lib/                    # Reactive Svelte store, Tauri API bridge, Web Audio synth, Notifications
src-tauri/src/              # Rust backend (Tauri v2)
├── db.rs                   # Bundled SQLite storage (subjects, sessions, goals, notes, stats)
├── config.rs               # XDG JSON config (settings, widget positions/sizes, audio mix)
├── mpris.rs                # Pure-Rust D-Bus MPRIS client (zbus) + local cover art resolver
├── media_server.rs         # Token-protected 127.0.0.1 HTTP Range server for local MP4/WebM loops
└── tray.rs                 # Linux StatusNotifier system tray integration
```

**XDG Storage Locations:**
- Configuration: `~/.config/studyspace/config.json`
- SQLite Database: `~/.local/share/studyspace/studyspace.db`

---

## Roadmap

- [ ] Saved workspace profiles / "Spaces" (switch scene + widgets + audio mix in one click)
- [ ] Session history viewer with manual add/delete in Stats modal
- [ ] AppImage & Flatpak packaging alongside `.deb`
- [ ] Optional i18n language selector (English / German)

---

## Contributing

Contributions, bug reports, and feature ideas are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request.

---

## Security

See [SECURITY.md](SECURITY.md) for StudySpace's offline security model and how to report vulnerabilities.

---

## License

Released under the [MIT License](LICENSE) © 2026 [SirLasse](https://github.com/SirLasse).
