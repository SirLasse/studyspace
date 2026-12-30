# Contributing to StudySpace

Thank you for your interest in contributing to **StudySpace**!

## Development Setup

1. Install the Linux Tauri v2 system dependencies listed in [README.md](README.md#system-dependencies).
2. Install Rust via [rustup.rs](https://rustup.rs) and Node.js 20+.
3. Clone and start the app in development mode:
   ```bash
   git clone https://github.com/SirLasse/studyspace.git
   cd studyspace
   npm install
   npm run tauri dev
   ```

## Before Opening a Pull Request

- Keep StudySpace **100% offline-first** and lightweight (avoid adding heavy dependencies or network requirements).
- Run frontend type-checking and verify the Rust backend builds cleanly:
  ```bash
  npm run check
  npm run build
  (cd src-tauri && cargo check)
  ```
- Do not commit personal files, local databases (`*.db`), or copyrighted media assets.
- Write clear, concise commit messages and describe what your PR changes and why.

## Reporting Bugs & Suggesting Features

Please use the GitHub Issue templates in `.github/ISSUE_TEMPLATE/` and include your Linux distribution, desktop environment (e.g., KDE Plasma / GNOME), and display server (Wayland / X11).
