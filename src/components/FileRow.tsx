import { useRef } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import {
  ArrowRight,
  Braces,
  Check,
  CircleAlert,
  FileText,
  FolderOutput,
  Image as ImageIcon,
  RotateCcw,
  X,
} from "lucide-react";
import type { FileItem, Format } from "../types/conversion";
import {
  TOOL_NAME,
  canDecode,
  formatFileSize,
  formatLabel,
  getFormatInfo,
  targetsFor,
  toolFor,
  toolReady,
} from "../lib/formats";
import { revealFile } from "../ipc/commands";
import { useJobStore } from "../store/jobStore";
import { useThumbnail } from "../lib/thumbs";
import { DUR, EASE, dur, gsap } from "../lib/motion";
import Tooltip from "../ui/Tooltip";

type ChipState = "idle" | "set" | "running" | "done" | "failed" | "skipped" | "unavailable";

export function baseName(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).pop() ?? path;
}

export function parentDir(path: string): string {
  const cut = Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\"));
  return cut > 0 ? path.slice(0, cut) : path;
}

function joinWords(items: React.ReactNode[]): React.ReactNode[] {
  return items.flatMap((item, i) => {
    if (i === 0) return [item];
    return [i === items.length - 1 ? " and " : ", ", item];
  });
}

const CATEGORY_ICON = { image: ImageIcon, document: FileText, data: Braces };

export default function FileRow({ file }: { file: FileItem }) {
  const sidecars = useJobStore((s) => s.sidecars);
  const batch = useJobStore((s) => s.batch);
  const defaultDir = useJobStore((s) => s.settings.defaultOutputDir);
  const toggleTarget = useJobStore((s) => s.toggleTarget);
  const setFileOutputDir = useJobStore((s) => s.setFileOutputDir);
  const removeFile = useJobStore((s) => s.removeFile);
  const rowRef = useRef<HTMLDivElement>(null);

  const running = batch !== null;
  const from = file.detectedFormat;
  const info = from ? getFormatInfo(from) : undefined;
  const offered = targetsFor(from);
  const decodable = from ? canDecode(from, sidecars) : false;
  const thumb = useThumbnail(file.path, info?.category === "image" && decodable);
  const Icon = info ? CATEGORY_ICON[info.category] : FileText;
  const folder = file.outputDir ?? defaultDir;

  function stateOf(format: Format): ChipState {
    if (!from || !decodable) return "unavailable";
    const tool = toolFor(from, format);
    if (tool && !toolReady(tool, sidecars)) return "unavailable";
    const result = file.results[format];
    if (result?.status === "converting") return "running";
    if (result?.status === "done") return "done";
    if (result?.status === "failed") return "failed";
    if (result?.status === "skipped" && file.targets.includes(format)) return "skipped";
    return file.targets.includes(format) ? "set" : "idle";
  }

  async function pickFolder() {
    const dir = await open({
      directory: true,
      multiple: false,
      defaultPath: folder ?? parentDir(file.path),
      title: `Choose where converted copies of ${file.name} go`,
    });
    if (typeof dir === "string") setFileOutputDir(file.id, dir);
  }

  function remove() {
    const el = rowRef.current;
    if (!el) return removeFile(file.id);
    gsap.to(el, {
      height: 0,
      opacity: 0,
      paddingTop: 0,
      paddingBottom: 0,
      duration: dur(DUR.ui),
      ease: EASE.exit,
      onComplete: () => removeFile(file.id),
    });
  }

  const saved = offered.filter((f) => file.results[f]?.status === "done" && file.results[f]?.outputPath);
  const failed = offered.filter((f) => file.results[f]?.status === "failed");
  const skipped = offered.filter((f) => file.results[f]?.status === "skipped" && file.results[f]?.error);

  return (
    <div ref={rowRef} className="row flex gap-3 overflow-hidden px-4 py-3">
      <div className="grid size-9 shrink-0 place-items-center overflow-hidden rounded-control bg-sunken text-text-3 shadow-[inset_0_0_0_1px_var(--line-1)]">
        {thumb ? <img src={thumb} alt="" className="size-full object-cover" draggable={false} /> : <Icon size={16} strokeWidth={1.75} />}
      </div>

      <div className="min-w-0 flex-1">
        <div className="flex min-w-0 items-baseline gap-2.5">
          <Tooltip label={<span className="mono text-2xs">{file.path}</span>}>
            <span tabIndex={-1} className="selectable truncate text-sm font-[550] text-text-1">
              {file.name}
            </span>
          </Tooltip>
          <span className="mono num shrink-0 text-2xs text-text-3">{formatFileSize(file.size)}</span>
        </div>

        {offered.length > 0 ? (
          <div className="mt-2 flex flex-wrap items-center gap-1.5" role="group" aria-label={`Convert ${file.name} to`}>
            <span className="sort sort-source" aria-label={`From ${formatLabel(from)}`}>
              {formatLabel(from)}
            </span>
            <ArrowRight size={14} strokeWidth={1.75} className="mx-0.5 text-text-4" aria-hidden />
            {offered.map((format) => (
              <Chip
                key={format}
                file={file}
                format={format}
                state={stateOf(format)}
                running={running}
                onToggle={() => toggleTarget(file.id, format)}
              />
            ))}
          </div>
        ) : (
          <p className="mt-1.5 text-xs text-text-3">ZConvert can't read this kind of file, so there is nothing to convert it to.</p>
        )}

        {saved.length > 0 && (
          <p className="mt-2 text-xs text-text-2">
            Saved{" "}
            {joinWords(
              saved.map((f) => {
                const path = file.results[f]?.outputPath ?? "";
                return (
                  <Tooltip key={f} label="Show in folder">
                    <button type="button" className="link mono text-xs" onClick={() => revealFile(path)}>
                      {baseName(path)}
                    </button>
                  </Tooltip>
                );
              }),
            )}
          </p>
        )}
        {failed.map((f) => (
          <p key={f} className="selectable mt-1.5 flex gap-1.5 text-xs text-danger">
            <CircleAlert size={13} strokeWidth={2} className="mt-[1.5px] shrink-0" aria-hidden />
            <span>
              <span className="mono font-[600]">{formatLabel(f)}</span> {file.results[f]?.error ?? "Failed for an unknown reason."}
            </span>
          </p>
        ))}
        {skipped.map((f) => (
          <p key={f} className="mt-1.5 text-xs text-text-3">
            <span className="mono font-[600]">{formatLabel(f)}</span> {file.results[f]?.error}
          </p>
        ))}
      </div>

      <div className="flex shrink-0 items-start gap-0.5">
        <Tooltip
          label={
            folder ? (
              <span>
                Saves to <span className="mono text-2xs">{folder}</span>
              </span>
            ) : (
              <span>
                Saves next to the original in <span className="mono text-2xs">{parentDir(file.path)}</span>
              </span>
            )
          }
        >
          <button type="button" className="btn btn-sm btn-quiet max-w-[200px] px-2" disabled={running} onClick={pickFolder}>
            <FolderOutput size={14} strokeWidth={1.75} className="shrink-0" />
            <span className="hidden truncate @[620px]:inline">{folder ? baseName(folder) : "Next to original"}</span>
          </button>
        </Tooltip>
        {file.outputDir && !running && (
          <Tooltip label="Save next to the original again">
            <button
              type="button"
              className="icon-btn"
              aria-label="Save next to the original again"
              onClick={() => setFileOutputDir(file.id, null)}
            >
              <RotateCcw size={13} strokeWidth={1.75} />
            </button>
          </Tooltip>
        )}
        <Tooltip label="Remove from the list">
          <button
            type="button"
            className="icon-btn reveal-on-row"
            aria-label={`Remove ${file.name} from the list`}
            disabled={running}
            onClick={remove}
          >
            <X size={15} strokeWidth={1.75} />
          </button>
        </Tooltip>
      </div>
    </div>
  );
}

interface ChipProps {
  file: FileItem;
  format: Format;
  state: ChipState;
  running: boolean;
  onToggle: () => void;
}

function Chip({ file, format, state, running, onToggle }: ChipProps) {
  const label = formatLabel(format);
  const from = file.detectedFormat;
  const tool = from ? toolFor(from, format) : null;
  const result = file.results[format];

  let tip: React.ReactNode;
  let action: (() => void) | undefined = onToggle;
  switch (state) {
    case "unavailable":
      tip = tool ? `${label} needs ${TOOL_NAME[tool]}` : `This computer can't read ${formatLabel(from)} files`;
      action = undefined;
      break;
    case "running":
      tip = `Converting to ${label}`;
      action = undefined;
      break;
    case "done":
      tip = `Show ${baseName(result?.outputPath ?? "")} in its folder`;
      action = result?.outputPath ? () => revealFile(result.outputPath as string) : undefined;
      break;
    case "failed":
      tip = running ? `${label} failed` : `${label} failed. Convert again to retry, or click to remove it`;
      break;
    case "set":
      tip = running ? `Waiting to convert to ${label}` : `Don't convert to ${label}`;
      break;
    default:
      tip = `Convert to ${label}`;
  }
  if (running && state !== "done") action = undefined;

  return (
    <Tooltip label={tip}>
      <button
        type="button"
        className="sort"
        data-state={state}
        aria-pressed={state === "set" || state === "running" || state === "done"}
        aria-disabled={!action}
        onClick={action}
      >
        {state === "done" && <Check size={13} strokeWidth={2.4} aria-hidden />}
        {state === "failed" && <CircleAlert size={13} strokeWidth={2.2} aria-hidden />}
        {label}
        {state === "running" && <span className="roller" aria-hidden />}
      </button>
    </Tooltip>
  );
}
