import { useLayoutEffect, useRef } from "react";
import { ArrowRightLeft, Square } from "lucide-react";
import { pendingTargets, useJobStore } from "../store/jobStore";
import { convertAll, cancelAll } from "../lib/runner";
import { DUR, EASE, dur, gsap } from "../lib/motion";
import { baseName } from "./FileRow";
import Kbd from "../ui/Kbd";

function plural(n: number, one: string, many: string) {
  return `${n} ${n === 1 ? one : many}`;
}

export default function ConvertBar() {
  const files = useJobStore((s) => s.files);
  const sidecars = useJobStore((s) => s.sidecars);
  const batch = useJobStore((s) => s.batch);
  const defaultDir = useJobStore((s) => s.settings.defaultOutputDir);
  const line = useRef<HTMLSpanElement>(null);

  const ready = files.map((f) => pendingTargets(f, sidecars).length).filter((n) => n > 0);
  const outputs = ready.reduce((a, b) => a + b, 0);
  const retries = files.reduce(
    (a, f) => a + pendingTargets(f, sidecars).filter((format) => f.results[format]?.status === "failed").length,
    0,
  );
  const selected = files.reduce((a, f) => a + f.targets.length, 0);
  const finished = batch
    ? batch.items.filter(({ fileId, format }) => {
        const status = files.find((f) => f.id === fileId)?.results[format]?.status;
        return status === "done" || status === "failed" || status === "skipped";
      }).length
    : 0;
  const total = batch?.items.length ?? 0;
  const progress = total > 0 ? finished / total : 0;

  useLayoutEffect(() => {
    if (!line.current) return;
    if (!batch) {
      gsap.to(line.current, { opacity: 0, duration: dur(DUR.ui), delay: dur(0.3) });
      return;
    }
    gsap.to(line.current, { opacity: 1, scaleX: Math.max(progress, 0.02), duration: dur(DUR.move), ease: EASE.settle });
  }, [batch !== null, progress]);

  useLayoutEffect(() => {
    if (batch && line.current) gsap.set(line.current, { scaleX: 0.02 });
  }, [batch?.id]);

  let message: React.ReactNode;
  if (batch?.cancelling) {
    message = "Stopping after the file that is converting now…";
  } else if (batch) {
    message = (
      <>
        Converting <span className="num text-text-1">{Math.min(finished + 1, total)}</span> of{" "}
        <span className="num">{total}</span>
      </>
    );
  } else if (outputs > 0 && retries === outputs) {
    message = `${plural(retries, "conversion", "conversions")} failed. Convert again to retry, or click a failed format to remove it.`;
  } else if (outputs > 0) {
    message = (
      <>
        <span className="num text-text-1">{plural(outputs, "new file", "new files")}</span> from{" "}
        <span className="num">{plural(ready.length, "original", "originals")}</span>
        {defaultDir ? (
          <>
            , saved to <span className="mono text-xs">{baseName(defaultDir)}</span> unless a file has its own folder
          </>
        ) : (
          ", saved next to each original"
        )}
      </>
    );
  } else if (selected > 0) {
    message = "Everything you picked is converted. Pick another format to make more copies.";
  } else {
    message = "Pick a format on a file to convert it. You can pick more than one.";
  }

  return (
    <footer className="relative flex h-14 shrink-0 items-center gap-3 border-t border-line-1 bg-panel px-4">
      <span
        ref={line}
        aria-hidden
        className="absolute -top-px left-0 h-[2px] w-full origin-left bg-accent opacity-0"
        style={{ transform: "scaleX(0)" }}
      />
      <p className="min-w-0 flex-1 truncate text-sm text-text-2" aria-live="polite">
        {message}
      </p>
      {batch ? (
        <button type="button" className="btn btn-secondary" disabled={batch.cancelling} onClick={cancelAll}>
          <Square size={12} strokeWidth={2.4} />
          {batch.cancelling ? "Stopping…" : "Stop"}
        </button>
      ) : (
        <button type="button" className="btn btn-primary" disabled={outputs === 0} onClick={() => convertAll()}>
          <ArrowRightLeft size={15} strokeWidth={1.9} />
          {outputs > 0 ? `Convert ${outputs}` : "Convert"}
          <Kbd>Ctrl Enter</Kbd>
        </button>
      )}
    </footer>
  );
}
