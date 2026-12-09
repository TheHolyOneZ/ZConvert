import { FolderOpen } from "lucide-react";
import { useJobStore } from "../store/jobStore";
import { formatLabel, READABLE } from "../lib/formats";
import { chooseFiles } from "../lib/runner";
import Kbd from "../ui/Kbd";

export default function DropZone() {
  const dragging = useJobStore((s) => s.dragging);
  const detecting = useJobStore((s) => s.detecting);

  return (
    <section
      data-dragging={dragging > 0}
      aria-label="Add files"
      className="drop-target flex h-full flex-col overflow-y-auto bg-panel transition-[background-color,box-shadow] duration-[var(--dur-ui)]"
    >
      <div className="m-auto w-full max-w-[600px] px-8 py-10">
        <h1 className="text-xl font-[650] tracking-[-0.012em] text-text-1">
          {dragging > 0
            ? `Release to add ${dragging} ${dragging === 1 ? "file" : "files"}`
            : detecting > 0
              ? `Reading ${detecting} ${detecting === 1 ? "file" : "files"}…`
              : "Drop files here to convert them"}
        </h1>
        <p className="mt-1.5 max-w-[52ch] text-sm text-text-2">
          Photos, documents, spreadsheets and data files. You pick the new format for each file, and it is saved next
          to the original.
        </p>
        <div className="mt-5 flex flex-wrap items-center gap-x-3 gap-y-2">
          <button type="button" className="btn btn-primary" onClick={() => chooseFiles()}>
            <FolderOpen size={15} strokeWidth={1.9} />
            Choose files
            <Kbd>Ctrl O</Kbd>
          </button>
          <span className="text-xs text-text-3">or drag them anywhere into this window</span>
        </div>

        <div className="mt-9 grid grid-cols-[1.05fr_1.35fr_0.6fr] overflow-hidden rounded-pop shadow-[inset_0_0_0_1px_var(--line-2)]">
          {READABLE.map((group, i) => (
            <div key={group.label} className={`p-3.5 ${i > 0 ? "shadow-[inset_1px_0_0_var(--line-2)]" : ""}`}>
              <h2 className="mb-2.5 text-xs font-[550] text-text-3">{group.label}</h2>
              <ul className="flex flex-wrap gap-1.5" aria-label={`${group.label} ZConvert can read`}>
                {group.formats.map((format) => (
                  <li key={format} className="sort sort-source min-w-0 px-2">
                    {formatLabel(format)}
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </div>
        <p className="mt-2.5 text-xs text-text-3">
          Making PDFs, and opening DOC, PPT and PPTX files, needs LibreOffice on this computer.
        </p>
      </div>
    </section>
  );
}
