import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

export default function Overlay() {
  const [start, setStart] = useState<[number, number] | null>(null);
  const [end, setEnd] = useState<[number, number]>([0, 0]);
  const canvas = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    invoke<ArrayBuffer>("snip_background").then((buf) => {
      const view = new DataView(buf);
      const c = canvas.current!;
      c.width = view.getUint32(0, true);
      c.height = view.getUint32(4, true);
      c.getContext("2d")!.putImageData(new ImageData(new Uint8ClampedArray(buf, 8), c.width, c.height), 0, 0);
      invoke("show_overlay");
    }).catch(() => invoke("cancel_snip"));
  }, []);
  useEffect(() => {
    const esc = (e: KeyboardEvent) => e.key === "Escape" && invoke("cancel_snip");
    addEventListener("keydown", esc);
    return () => removeEventListener("keydown", esc);
  }, []);
  const box = start && {
    x: Math.min(start[0], end[0]), y: Math.min(start[1], end[1]),
    width: Math.abs(end[0] - start[0]), height: Math.abs(end[1] - start[1]),
  };
  return (
    <div
      role="application" aria-label="Drag a box around a QR code. Press Escape to cancel."
      className="fixed inset-0 cursor-crosshair select-none"
      onPointerDown={(e) => { setStart([e.clientX, e.clientY]); setEnd([e.clientX, e.clientY]); }}
      onPointerMove={(e) => start && setEnd([e.clientX, e.clientY])}
      onPointerUp={() => {
        setStart(null);
        if (box && box.width > 8 && box.height > 8) invoke("capture_and_decode_region", { region: { ...box, viewportWidth: innerWidth, viewportHeight: innerHeight } });
      }}
    >
      <canvas ref={canvas} className="pointer-events-none absolute inset-0 h-full w-full" />
      <div className="pointer-events-none absolute inset-0 bg-black/25" />
      {box && <div className="absolute border-2 border-white outline-2 outline-black" style={{ left: box.x, top: box.y, width: box.width, height: box.height }} />}
    </div>
  );
}
