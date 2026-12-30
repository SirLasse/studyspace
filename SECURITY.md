# Security Policy

## Security Model

StudySpace is designed as a **100% offline, local-only** desktop application with defense-in-depth hardening:

- **No network telemetry or external APIs:** All user data is stored locally in `~/.config/studyspace/config.json` and `~/.local/share/studyspace/studyspace.db`.
- **Strict Content Security Policy (CSP):** `assetProtocol` is disabled; external image requests are restricted strictly to `https://i.scdn.co` (for Spotify Desktop album art), and no inline scripts or `{@html}` rendering are used.
- **Hardened loopback media server:** Local video/image/audio files are streamed to WebKitGTK via an internal HTTP server bound strictly to `127.0.0.1` on an ephemeral port, protected by:
  - Constant-time verification of a random per-launch UUID token
  - Path canonicalization (`fs::canonicalize`) + strict media file extension allowlist (blocks arbitrary file reads and symlink traversal)
  - 5-second request read timeout, `X-Content-Type-Options: nosniff`, and no wildcard CORS headers
- **Safe MPRIS cover handling:** Local `file://` cover art paths are validated against PNG/JPEG/WebP magic bytes before Base64 encoding; non-HTTPS URLs (`javascript:`, `data:`, `http:`) are rejected.
- **CSV export sanitization:** Subject names exported to CSV are sanitized against spreadsheet formula injection (`=`, `+`, `-`, `@`).

## Reporting a Vulnerability

If you discover a security issue in StudySpace, please report it responsibly via GitHub's private Security Advisory feature on this repository rather than opening a public issue. Please include reproduction steps and your Linux environment details.
