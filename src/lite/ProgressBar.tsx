import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";

export interface Progress {
  done: number;
  total: number;
  /** The file in flight; empty once the last one is finished. */
  name: string;
}

/** The latest "n of total" from an upload or download, or null while none is running. */
export function useProgress(active: boolean): Progress | null {
  const [progress, setProgress] = useState<Progress | null>(null);
  useEffect(() => {
    if (!active) {
      setProgress(null);
      return;
    }
    const un = listen<Progress>("lite-progress", (e) => setProgress(e.payload));
    return () => void un.then((f) => f());
  }, [active]);
  return progress;
}

function Label({ progress }: { progress: Progress | null }) {
  if (!progress) return <span className="lite-bar-label">Getting ready…</span>;
  if (!progress.name) return <span className="lite-bar-label">Finishing up…</span>;
  const n = Math.min(progress.done + 1, progress.total);
  return (
    <span className="lite-bar-label">
      <span className="lite-bar-count">
        {n} of {progress.total}
      </span>
      <span className="lite-bar-name">: {progress.name}</span>
    </span>
  );
}

/**
 * Fill is files finished over files total. The label is drawn twice, once in
 * the page's text colour and once in the fill's, the second clipped to the
 * fill, so it stays readable on both sides of the edge.
 */
export function ProgressBar({ progress, verb }: { progress: Progress | null; verb: string }) {
  const frac = progress && progress.total > 0 ? (progress.name ? progress.done / progress.total : 1) : 0;
  const text = !progress ? "Getting ready" : progress.name ? `${Math.min(progress.done + 1, progress.total)} of ${progress.total}: ${progress.name}` : "Finishing up";
  return (
    <div
      className="lite-bar"
      role="progressbar"
      aria-label={verb}
      aria-valuemin={0}
      aria-valuemax={progress?.total ?? 1}
      aria-valuenow={progress ? progress.done : 0}
      aria-valuetext={text}
      style={{ ["--frac" as string]: frac }}
    >
      <div className="lite-bar-fill" />
      <div className="lite-bar-layer" aria-hidden>
        <Label progress={progress} />
      </div>
      <div className="lite-bar-layer lite-bar-layer-on" aria-hidden>
        <Label progress={progress} />
      </div>
    </div>
  );
}
