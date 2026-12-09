import { ListX, Plus, TriangleAlert } from "lucide-react";
import { useJobStore } from "../store/jobStore";
import { canDecode, formatLabel, targetsFor, toolFor, toolReady, type Tool } from "../lib/formats";
import { chooseFiles } from "../lib/runner";
import type { Format } from "../types/conversion";
import FileRow from "./FileRow";
import SkeletonRow from "./SkeletonRow";
import Tooltip from "../ui/Tooltip";
import Kbd from "../ui/Kbd";

function listWords(items: string[]): string {
  if (items.length <= 1) return items.join("");
  return `${items.slice(0, -1).join(", ")} and ${items[items.length - 1]}`;
}

function useNotices(): string[] {
  const files = useJobStore((s) => s.files);
  const sidecars = useJobStore((s) => s.sidecars);
  if (!sidecars) return [];

  const blocked = new Map<Tool, Set<Format>>();
  const undecodable = new Set<Format>();
  for (const file of files) {
    const from = file.detectedFormat;
    if (!from) continue;
    if (!canDecode(from, sidecars)) {
      undecodable.add(from);
      continue;
    }
    for (const to of targetsFor(from)) {
      const tool = toolFor(from, to);
      if (tool && !toolReady(tool, sidecars)) {
        if (!blocked.has(tool)) blocked.set(tool, new Set());
        blocked.get(tool)?.add(to);
      }
    }
  }

  const notices: string[] = [];
  const lo = blocked.get("libreoffice");
  if (lo) {
    notices.push(
      `Converting to ${listWords([...lo].map(formatLabel))} needs LibreOffice, which is not installed. Install it from libreoffice.org, then come back to this window.`,
    );
  }
  const pandoc = blocked.get("pandoc");
  if (pandoc) {
    notices.push(
      `Converting to ${listWords([...pandoc].map(formatLabel))} needs Pandoc, which was not found. Install Pandoc, then come back to this window.`,
    );
  }
  if (undecodable.size > 0) {
    notices.push(
      `This computer has no decoder for ${listWords([...undecodable].map(formatLabel))} images. Install the libheif plugins for HEVC and AV1, then come back to this window.`,
    );
  }
  return notices;
}

export default function FileList() {
  const files = useJobStore((s) => s.files);
  const detecting = useJobStore((s) => s.detecting);
  const dragging = useJobStore((s) => s.dragging);
  const batch = useJobStore((s) => s.batch);
  const clearFiles = useJobStore((s) => s.clearFiles);
  const restoreFiles = useJobStore((s) => s.restoreFiles);
  const addToast = useJobStore((s) => s.addToast);
  const notices = useNotices();

  const results = files.flatMap((f) => Object.values(f.results));
  const saved = results.filter((r) => r?.status === "done").length;
  const failed = results.filter((r) => r?.status === "failed").length;

  function clear() {
    const snapshot = clearFiles();
    addToast({
      tone: "info",
      message: `Cleared ${snapshot.length} ${snapshot.length === 1 ? "file" : "files"} from the list. Nothing was deleted.`,
      action: { label: "Undo", onClick: () => restoreFiles(snapshot) },
    });
  }

  return (
    <section aria-label="Files to convert" className="drop-target relative flex min-h-0 flex-1 flex-col bg-panel" data-dragging={dragging > 0}>
      <div className="flex h-11 shrink-0 items-center gap-3 border-b border-line-1 pr-2 pl-4">
        <p className="num flex-1 text-sm text-text-2">
          <span className="font-[550] text-text-1">
            {files.length} {files.length === 1 ? "file" : "files"}
          </span>
          {saved > 0 && <span className="ml-3 text-ok">{saved} saved</span>}
          {failed > 0 && <span className="ml-3 text-danger">{failed} failed</span>}
        </p>
        <Tooltip
          label={
            <span className="flex items-center gap-2">
              Add more files <Kbd>Ctrl O</Kbd>
            </span>
          }
        >
          <button type="button" className="btn btn-sm btn-quiet" onClick={() => chooseFiles()}>
            <Plus size={14} strokeWidth={1.9} />
            Add files
          </button>
        </Tooltip>
        <button type="button" className="btn btn-sm btn-quiet" disabled={batch !== null} onClick={clear}>
          <ListX size={14} strokeWidth={1.9} />
          Clear list
        </button>
      </div>

      {notices.length > 0 && (
        <div className="shrink-0 border-b border-line-1 bg-[color-mix(in_oklab,var(--accent)_6%,transparent)] px-4 py-2.5">
          {notices.map((n) => (
            <p key={n} className="flex gap-2 text-xs text-text-2">
              <TriangleAlert size={14} strokeWidth={1.9} className="mt-px shrink-0 text-accent-text" aria-hidden />
              {n}
            </p>
          ))}
        </div>
      )}

      <div className="@container min-h-0 flex-1 overflow-y-auto">
        {files.map((file) => (
          <FileRow key={file.id} file={file} />
        ))}
        {Array.from({ length: Math.min(detecting, 4) }).map((_, i) => (
          <SkeletonRow key={`skeleton-${i}`} fade={1 - i * 0.18} />
        ))}
      </div>

      {dragging > 0 && (
        <div className="pointer-events-none absolute inset-0 z-10 grid place-items-center">
          <p className="rounded-pop bg-raised px-4 py-2.5 text-md font-[600] text-text-1 shadow-lift">
            Release to add {dragging} {dragging === 1 ? "file" : "files"}
          </p>
        </div>
      )}
    </section>
  );
}
