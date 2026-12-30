# Security Policy

## Security Model

StudySpace is designed as a **100% offline, local-only** desktop application:

- **No network telemetry or external APIs:** All user data is stored locally in `~/.config/studyspace/config.json` and `~/.local/share/studyspace/studyspace.db`.
- **Loopback media server:** Local video/image/audio files are streamed to WebKitGTK via an internal HTTP server bound strictly to `127.0.0.1` on an ephemeral port and protected by a random per-launch UUID token.
- **Local MPRIS control:** Media player integration communicates exclusively over the user's local Linux D-Bus session bus.

## Reporting a Vulnerability

If you discover a security issue in StudySpace, please report it responsibly via GitHub's private Security Advisory feature on this repository rather than opening a public issue. Please include reproduction steps and your Linux environment details.
