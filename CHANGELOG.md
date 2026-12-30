# Changelog

All notable changes to **StudySpace** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-30

### Added
- **Timer:** Pomodoro (configurable focus, short/long breaks, cycle counter, auto-start), custom Countdown, and open Stopwatch with auto-save for partial focus sessions (`>= 30s`).
- **Subjects:** Color-coded custom subjects with creation and deletion inside a dark glassmorphism dropdown.
- **Goals & Brain Dump:** Persistent SQLite-backed study goals (linkable to active timer) and quick brain-dump notes with 1-click Markdown (`.md`) export.
- **Scenes & Local Media:** 8 built-in animated Canvas scenes (*Lo-Fi Night, Rainy Window, Starfield, Warm Library, Ocean, Golden Hour, Forest, Storm*) and seamless local image/GIF/MP4/WebM background playback via an internal token-protected loopback HTTP Range server.
- **Ambient Audio Mixer:** Offline Web Audio synthesizer (*Rain, Brown/Pink/White Noise, Fireplace*) + local audio file/folder import with persisted mix levels.
- **Spotify / MPRIS Widget:** Local Linux D-Bus controller (`zbus`) with album art resolution (including browser MPRIS `file://` cache covers), track progress, and playback controls.
- **Breath Guide:** 10 guided breathwork & pranayama routines with pulsing orb, detailed benefits/instructions, and optional 432 Hz phase chimes.
- **Wisdom & Focus Quotes:** 36 offline quotes spanning Buddhism, Yoga, and Stoicism/Focus with category filters and auto-rotation.
- **Statistics:** Daily goal progress, streaks, 14-day chart, subject breakdown, full calendar-year activity heatmap, and CSV/JSON export.
- **Linux Integration & Performance:** System tray with live timer tooltip, live remaining time in window title, Mini Timer mode, draggable & content-aware resizable widgets, customizable keyboard shortcuts in Settings, and **Performance / Lite Mode** toggle.
- **Security Hardening:** Strict CSP (`assetProtocol` disabled, `img-src` restricted to `i.scdn.co`), constant-time token + extension-allowlisted loopback media server, MPRIS magic-byte cover validation, and CSV formula-injection sanitization.
