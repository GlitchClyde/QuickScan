# Security Policy

## Privacy Guarantee

QuickScan processes all screen captures and QR images **strictly locally in memory**. No screenshots, decoded payloads, or telemetry are sent to external servers.

## Safe QR Handling ("Quishing" Protection)

- Scanned URLs are **never** opened automatically.
- The decoded destination URL is shown in full before the user clicks **Open in Browser**.
- Non-HTTPS URLs and known URL shorteners should be visually flagged with a caution indicator.

## Reporting a Vulnerability

Please do not open a public issue for security vulnerabilities. Report them privately via GitHub Security Advisories on `GlitchClyde/QuickScan`.
