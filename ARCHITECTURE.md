# QuickScan Architecture & Iteration Roadmap

## Planned Repository Layout

```text
QuickScan/
├── .github/workflows/
│   ├── release.yml          # Multi-OS Tauri builds -> GitHub Releases
│   └── pages.yml            # Deploys website/ -> GitHub Pages
├── src/                     # React + TypeScript + Tailwind frontend
│   ├── components/
│   │   ├── Overlay.tsx      # Transparent region-snip overlay
│   │   ├── ResultCard.tsx   # Decoded payload + safe URL preview
│   │   ├── QuickSearch.tsx  # Command palette + recent scan history
│   │   └── Settings.tsx     # Global hotkey & accessibility settings
│   ├── App.tsx
│   └── main.tsx
├── src-tauri/               # Rust backend (Tauri v2)
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs           # Plugins, system tray, global shortcut
│   │   ├── capture.rs       # Screen capture (xcap) + DPI coordinate math
│   │   └── decoder.rs       # Offline QR decode (rqrr / rxing)
│   ├── capabilities/default.json
│   ├── Cargo.toml
│   └── tauri.conf.json
├── website/                 # Accessible GitHub Pages download site
│   ├── index.html
│   ├── styles.css
│   └── app.js
├── ARCHITECTURE.md
├── CONTRIBUTING.md
├── SECURITY.md
├── README.md
└── LICENSE
```

## Rust ↔ Frontend IPC Contract

| Command | Input | Output | Purpose |
| --- | --- | --- | --- |
| `capture_and_decode_region` | `{ region: { x, y, width, height } }` (overlay CSS px) | `ScanResult[]` | Crop & decode QR codes inside user-selected screen box |
| `capture_and_decode_fullscreen` | `{ monitor_id? }` | `ScanResult[]` | Capture monitor and locate all visible QR codes with bounding boxes |
| `decode_image_bytes` | `{ bytes: number[] }` | `ScanResult[]` | Decode pasted clipboard image or dropped file |
| `get_history` / `clear_history` | — | `HistoryItem[]` | Local-only recent scan history (opt-in clearable) |

`ScanResult` shape:
```ts
type ScanResult = {
  payload: string;
  kind: "url" | "wifi" | "text" | "other";
  riskFlags: ("http-only" | "shortener" | "suspicious-tld")[];
  bounds?: { x: number; y: number; width: number; height: number };
};
```

## Iteration Plan

1. **Iteration 1 (Foundation — current scaffold):** Repo hygiene, MIT license, CI/CD workflows (`release.yml`, `pages.yml`), and accessible `website/` download portal wired to GitHub Releases.
2. **Iteration 2 (MVP App):** Tauri v2 init + Rust `capture.rs` (`xcap`) + `decoder.rs` (`rqrr`/`rxing`) + tray menu + `Ctrl/Cmd+Shift+Q` hotkey + `Overlay.tsx` + `ResultCard.tsx` with Copy/Open confirmation.
3. **Iteration 3 (Usability & Safety):** Full-screen auto-scan with clickable bounding boxes, clipboard paste + drag-and-drop, `QuickSearch.tsx` command palette, local scan history, and URL risk warnings.
4. **Iteration 4 (Polish & Accessibility):** Custom hotkey rebinding, high-contrast overlay toggle, screen-reader announcement tuning, Linux Wayland portal refinement, code signing/notarization, and v1.0.0 release.
