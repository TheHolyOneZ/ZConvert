import { useMemo, useState } from "react";
import { ArrowRight, Check, CircleAlert, CircleMinus, FolderSearch, History, Search, SearchX, Trash2, X } from "lucide-react";
import { useJobStore } from "../store/jobStore";
import { formatLabel } from "../lib/formats";
import { revealFile } from "../ipc/commands";
import type { HistoryEntry } from "../types/conversion";
import Empty from "../ui/Empty";
import Tooltip from "../ui/Tooltip";

export function when(ts: number, now = Date.now()): string {
  const seconds = Math.floor((now - ts) / 1000);
  if (seconds < 60) return "Just now";
  if (seconds < 3600) return `${Math.floor(seconds / 60)} min ago`;
  const date = new Date(ts);
  const time = date.toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit" });
  const today = new Date(now);
  const yesterday = new Date(now - 86_400_000);
  if (date.toDateString() === today.toDateString()) return `Today ${time}`;
  if (date.toDateString() === yesterday.toDateString()) return `Yesterday ${time}`;
  return `${date.toLocaleDateString(undefined, { month: "short", day: "numeric" })}, ${time}`;
}

export function matches(entry: HistoryEntry, query: string): boolean {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  if (words.length === 0) return true;
  const haystack = [
    entry.fileName,
    formatLabel(entry.detectedFormat),
    formatLabel(entry.targetFormat),
    entry.status === "done" ? "saved done" : entry.status,
    entry.error ?? "",
  ]
    .join(" ")
    .toLowerCase();
  return words.every((w) => haystack.includes(w));
}

const STATUS = {
  done: { icon: Check, color: "text-ok", label: "Saved" },
  failed: { icon: CircleAlert, color: "text-danger", label: "Failed" },
  skipped: { icon: CircleMinus, color: "text-text-3", label: "Skipped" },
} as const;

export default function HistoryPanel() {
  const history = useJobStore((s) => s.history);
  const clearHistory = useJobStore((s) => s.clearHistory);
  const restoreHistory = useJobStore((s) => s.restoreHistory);
  const addToast = useJobStore((s) => s.addToast);
  const setPanel = useJobStore((s) => s.setPanel);
  const [query, setQuery] = useState("");

  const shown = useMemo(() => history.filter((e) => matches(e, query)), [history, query]);

  function clear() {
    const snapshot = clearHistory();
    addToast({
      tone: "info",
      message: `Cleared ${snapshot.length} ${snapshot.length === 1 ? "entry" : "entries"}. Your files were not touched.`,
      action: { label: "Undo", onClick: () => restoreHistory(snapshot) },
    });
  }

  return (
    <section aria-labelledby="history-title" className="flex min-h-0 flex-1 flex-col bg-panel">
      <div className="flex h-14 shrink-0 items-center gap-3 border-b border-line-1 pr-2 pl-5">
        <h1 id="history-title" className="text-lg font-[650] text-text-1">
          History
        </h1>
        {history.length > 0 && <span className="num text-sm text-text-3">{history.length}</span>}
        <div className="flex-1" />
        {history.length > 0 && (
          <>
            <label className="well flex w-[min(260px,40vw)] items-center gap-2 px-2.5">
              <Search size={14} strokeWidth={1.75} className="shrink-0 text-text-3" aria-hidden />
              <input
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                onKeyDown={(e) => e.key === "Escape" && setQuery("")}
                placeholder="Filter, like report or pdf"
                aria-label="Filter history"
                className="min-w-0 flex-1 bg-transparent text-sm"
              />
              {query && (
                <button type="button" className="text-text-3 hover:text-text-1" aria-label="Clear filter" onClick={() => setQuery("")}>
                  <X size={13} strokeWidth={1.9} />
                </button>
              )}
            </label>
            <button type="button" className="btn btn-sm btn-quiet" onClick={clear}>
              <Trash2 size={14} strokeWidth={1.75} />
              Clear history
            </button>
          </>
        )}
      </div>

      <div className="min-h-0 flex-1 overflow-y-auto">
        {history.length === 0 ? (
          <Empty
            icon={History}
            title="Nothing converted yet"
            body="Every file you convert is listed here, with a way to find the new file. The list stays on this computer."
            action={
              <button type="button" className="btn btn-secondary" onClick={() => setPanel("convert")}>
                Go to Convert
              </button>
            }
          />
        ) : shown.length === 0 ? (
          <Empty
            icon={SearchX}
            title="No match"
            body="Nothing in your history matches that. Try part of a file name, a format like png, or failed."
          />
        ) : (
          <ol aria-label="Conversions, newest first">
            {shown.map((entry) => {
              const status = STATUS[entry.status];
              const StatusIcon = status.icon;
              return (
                <li key={entry.id} className="row flex items-center gap-3 px-5 py-2.5">
                  <StatusIcon size={15} strokeWidth={2} className={`shrink-0 ${status.color}`} aria-label={status.label} />
                  <div className="min-w-0 flex-1">
                    <Tooltip label={<span className="mono text-2xs">{entry.sourcePath}</span>}>
                      <p tabIndex={-1} className="selectable truncate text-sm font-[550] text-text-1">
                        {entry.fileName}
                      </p>
                    </Tooltip>
                    <div className="mt-1 flex items-center gap-1.5">
                      <span className="sort sort-source h-[22px] min-w-0 px-1.5 text-2xs">{formatLabel(entry.detectedFormat)}</span>
                      <ArrowRight size={12} strokeWidth={1.75} className="text-text-4" aria-label="to" />
                      <span
                        className="sort h-[22px] min-w-0 px-1.5 text-2xs"
                        data-state={entry.status === "done" ? "done" : entry.status === "failed" ? "failed" : "skipped"}
                      >
                        {formatLabel(entry.targetFormat)}
                      </span>
                      <time dateTime={new Date(entry.timestamp).toISOString()} className="num ml-1.5 text-xs text-text-3">
                        {when(entry.timestamp)}
                      </time>
                    </div>
                    {entry.error && (
                      <p className={`selectable mt-1 text-xs ${entry.status === "failed" ? "text-danger" : "text-text-3"}`}>
                        {entry.error}
                      </p>
                    )}
                  </div>
                  {entry.status === "done" && entry.outputPath && (
                    <button
                      type="button"
                      className="btn btn-sm btn-quiet reveal-on-row"
                      onClick={() => revealFile(entry.outputPath as string)}
                    >
                      <FolderSearch size={14} strokeWidth={1.75} />
                      Show in folder
                    </button>
                  )}
                </li>
              );
            })}
          </ol>
        )}
      </div>
    </section>
  );
}
