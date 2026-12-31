import { useState } from "react";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { openUrl } from "@tauri-apps/plugin-opener";

export type ScanResult = { payload: string; kind: "url" | "wifi" | "text"; riskFlags: string[] };
const WARNINGS: Record<string, string> = {
  "http-only": "Not encrypted (http, not https).",
  shortener: "Shortened link: the real destination is hidden.",
  "hidden-host": "Contains “@”: the real site may differ from what it looks like.",
};

export default function ResultCard({ result }: { result: ScanResult }) {
  const [note, setNote] = useState("");
  const copy = () => writeText(result.payload).then(() => setNote("Copied"), (e) => setNote(String(e)));
  const btn = "rounded border-2 border-current px-3 py-1";
  return (
    <section aria-label="Decoded QR code" className="space-y-2 rounded border p-3">
      <p className="break-all font-mono select-text">{result.payload}</p>
      {result.riskFlags.map((f) => <p key={f} className="font-bold">⚠ {WARNINGS[f]}</p>)}
      <div className="flex gap-2">
        <button autoFocus className={btn} onClick={copy}>Copy</button>
        {result.kind === "url" && (
          <button className={btn} onClick={() => openUrl(result.payload).catch((e) => setNote(String(e)))}>Open in browser</button>
        )}
      </div>
      <p aria-live="polite">{note}</p>
    </section>
  );
}
