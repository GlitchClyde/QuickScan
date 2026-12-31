# QuickScan

Offline, accessible desktop QR scanner for **Windows**, **macOS**, and **Linux** — scan QR codes straight from your screen (Facebook posts, PDFs, browser tabs, images) without reaching for your phone.

- **Download page:** https://glitchclyde.github.io/QuickScan/
- **Releases:** https://github.com/GlitchClyde/QuickScan/releases

## Features

- **Controllable triggers:** System tray / menu bar icon, customizable global hotkey (`Ctrl+Shift+Q` on Windows/Linux, `Cmd+Shift+Q` on macOS), and a quick-search command palette.
- **Multiple scan modes:**
  - **Region snip:** Drag a box over any QR code on screen (multi-monitor & DPI aware).
  - **Full-screen auto-scan:** Detect every QR code visible on the active monitor.
  - **Clipboard & drag-and-drop:** Decode pasted or dropped images instantly.
- **100% local & privacy-first:** Screenshots are decoded in memory on your device and never uploaded.
- **Safe link preview:** Scanned URLs are never auto-opened—QuickScan displays the full destination and flags non-HTTPS links or common URL shorteners first.
- **Built for accessibility:** Full keyboard control (`Enter` to copy, `Esc` to close), `aria-live` screen-reader announcements, and an optional high-contrast selection overlay.

## Installation

Grab the installer for your OS from the [QuickScan Download Page](https://glitchclyde.github.io/QuickScan/) or [GitHub Releases](https://github.com/GlitchClyde/QuickScan/releases):

| OS | Package | First-run note |
| --- | --- | --- |
| **Windows** | `.exe` (NSIS) / `.msi` | Click **More info → Run anyway** if SmartScreen warns about an unsigned build. |
| **macOS** | `.dmg` (Apple Silicon & Intel) | Allow **Screen Recording** in System Settings → Privacy & Security. Right-click → **Open** on unsigned builds. |
| **Linux** | `.AppImage` / `.deb` / `.rpm` | For `.AppImage`, run `chmod +x QuickScan_*.AppImage`. X11 works directly; Wayland uses portal permissions. |

## Development

Prerequisites: Node.js 20+, Rust (stable), and the [Tauri v2 system dependencies](https://v2.tauri.app/start/prerequisites/) for your OS.

```bash
git clone https://github.com/GlitchClyde/QuickScan.git
cd QuickScan
npm install
npm run tauri dev
```

## Documentation

- [ARCHITECTURE.md](ARCHITECTURE.md) — Folder layout, IPC contract, and iteration roadmap
- [CONTRIBUTING.md](CONTRIBUTING.md) — Per-OS setup and pull request workflow
- [SECURITY.md](SECURITY.md) — Privacy model and vulnerability reporting

## License

MIT © [GlitchClyde](https://github.com/GlitchClyde)
