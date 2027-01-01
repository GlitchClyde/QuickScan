import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import ResultCard, { ScanResult } from "./components/ResultCard";

export default function App() {
  const [results, setResults] = useState<ScanResult[]>([]);
  const [status, setStatus] = useState("Press Ctrl/Cmd+Shift+Q, or paste an image here.");
  const show = (r: ScanResult[]) => {
    setResults(r);
    setStatus(r.length ? `Found ${r.length} QR code(s).` : "No QR code found. Try a tighter or larger box.");
  };
  const run = (cmd: string, args?: Record<string, unknown>) =>
    invoke(cmd, args).catch((e) => setStatus(String(e)));

  useEffect(() => {
    const subs = [
      listen<ScanResult[]>("scan-result", (e) => show(e.payload)),
      listen<string>("scan-error", (e) => { setResults([]); setStatus(e.payload); }),
    ];
    const paste = async (e: ClipboardEvent) => {
      const file = [...(e.clipboardData?.files ?? [])].find((f) => f.type.startsWith("image/"));
      if (!file) return;
      const bytes = Array.from(new Uint8Array(await file.arrayBuffer()));
      invoke<ScanResult[]>("decode_image_bytes", { bytes }).then(show).catch((x) => setStatus(String(x)));
    };
    const esc = (e: KeyboardEvent) => e.key === "Escape" && run("hide_main");
    addEventListener("paste", paste);
    addEventListener("keydown", esc);
    return () => {
      subs.forEach((s) => s.then((off) => off()));
      removeEventListener("paste", paste);
      removeEventListener("keydown", esc);
    };
  }, []);

  const btn = "rounded border-2 border-current px-3 py-2 font-medium";
  return (
    <main className="mx-auto max-w-2xl space-y-4 p-4">
      <div className="flex gap-2">
        <button className={btn} onClick={() => run("start_region_snip")}>Scan region</button>
        <button className={btn} onClick={() => run("capture_and_decode_fullscreen")}>Scan screen</button>
      </div>
      <p role="status" aria-live="polite">{status}</p>
      {results.map((r, i) => <ResultCard key={i + r.payload} result={r} />)}
    </main>
  );
}
