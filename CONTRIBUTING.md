# Contributing to QuickScan

Thanks for helping improve QuickScan!

## Prerequisites

Install Node.js 20+, Rust (`rustup`), and the Tauri v2 OS dependencies:

- **Windows:** Visual Studio C++ Build Tools & WebView2 Runtime
- **macOS:** Xcode Command Line Tools (`xcode-select --install`)
- **Linux (Ubuntu/Debian):**
  ```bash
  sudo apt-get update
  sudo apt-get install -y libwebkit2gtk-4.1-dev build-essential curl wget file \
    libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev \
    libxcb1-dev libxrandr-dev libdbus-1-dev libpipewire-0.3-dev
  ```

## Running Locally

```bash
npm install
npm run tauri dev
```

## Platform Notes

- **DPI / Retina scaling:** Test coordinate conversion across 100%, 125%/150%, and Retina 2x displays whenever changing `capture.rs` or `Overlay.tsx`.
- **Wayland vs. X11:** Background screen capture behaves differently under Wayland (`xdg-desktop-portal`). Document any Linux changes clearly in your PR.
- **Accessibility:** Keep keyboard navigation (`Tab`, `Enter`, `Esc`), visible focus states, and ARIA labels intact for both the app and `website/`.

## Releasing

Tagging a commit with `v*` (e.g., `git tag v0.1.0 && git push origin v0.1.0`) triggers `.github/workflows/release.yml` to build installers for Windows, macOS, and Linux and publish them to GitHub Releases.
