import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderOutput, RefreshCw, RotateCcw } from "lucide-react";
import { useJobStore } from "../store/jobStore";
import { checkSidecars, openUrl } from "../ipc/commands";
import type { ConflictResolution, SidecarStatus, ThemeSetting } from "../types/conversion";
import Dialog from "../ui/Dialog";
import Segmented from "../ui/Segmented";
import Slider from "../ui/Slider";
import Switch from "../ui/Switch";
import Tooltip from "../ui/Tooltip";
import { baseName } from "./FileRow";

const CONFLICT_HELP: Record<ConflictResolution, string> = {
  rename: "Adds a number to the new file, like report_1.pdf. Nothing is replaced.",
  overwrite: "Writes over the file that is already there.",
  skip: "Leaves the existing file alone and skips that conversion.",
};

function Row({ label, help, children }: { label: string; help: React.ReactNode; children: React.ReactNode }) {
  return (
    <div className="flex items-center gap-6 border-b border-line-1 py-3.5 last:border-b-0">
      <div className="min-w-0 flex-1">
        <h3 className="text-sm font-[600] text-text-1">{label}</h3>
        <p className="mt-0.5 text-xs text-text-2">{help}</p>
      </div>
      <div className="shrink-0">{children}</div>
    </div>
  );
}

function ToolState({ ready, path, missing }: { ready: boolean; path: string | null; missing: React.ReactNode }) {
  if (!ready) return <span className="text-xs text-text-3">{missing}</span>;
  return (
    <Tooltip label={<span className="mono text-2xs">{path ?? "Built in"}</span>}>
      <span tabIndex={0} className="inline-flex items-center gap-1.5 text-xs font-[550] text-ok">
        <span className="size-1.5 rounded-full bg-ok" aria-hidden />
        Ready
      </span>
    </Tooltip>
  );
}

function decoderText(s: SidecarStatus | null): string {
  if (!s || (s.heic && s.avif)) return "";
  if (!s.heic && !s.avif) return "Neither found";
  return s.heic ? "AVIF missing" : "HEIC missing";
}

export default function SettingsDialog() {
  const isOpen = useJobStore((s) => s.settingsOpen);
  const setOpen = useJobStore((s) => s.setSettingsOpen);
  const settings = useJobStore((s) => s.settings);
  const update = useJobStore((s) => s.updateSettings);
  const sidecars = useJobStore((s) => s.sidecars);
  const setSidecars = useJobStore((s) => s.setSidecars);
  const [checking, setChecking] = useState(false);

  async function pickFolder() {
    const dir = await open({
      directory: true,
      multiple: false,
      defaultPath: settings.defaultOutputDir ?? undefined,
      title: "Choose where converted files go",
    });
    if (typeof dir === "string") update({ defaultOutputDir: dir });
  }

  async function recheck() {
    setChecking(true);
    try {
      setSidecars(await checkSidecars());
    } finally {
      setChecking(false);
    }
  }

  return (
    <Dialog
      open={isOpen}
      onClose={() => setOpen(false)}
      title="Settings"
      description="Changes are saved as you make them."
      footer={
        <button type="button" className="btn btn-primary" onClick={() => setOpen(false)}>
          Done
        </button>
      }
    >
      <Row label="Theme" help="System follows the light or dark setting of your computer.">
        <Segmented<ThemeSetting>
          label="Theme"
          value={settings.theme}
          onChange={(theme) => update({ theme })}
          options={[
            { value: "system", label: "System" },
            { value: "dark", label: "Dark" },
            { value: "light", label: "Light" },
          ]}
        />
      </Row>

      <Row
        label="Output folder"
        help={
          settings.defaultOutputDir ? (
            <>
              New files go to <span className="mono text-2xs">{settings.defaultOutputDir}</span>, unless a file has
              its own folder.
            </>
          ) : (
            "New files are saved next to the original, unless a file has its own folder."
          )
        }
      >
        <div className="flex items-center gap-1">
          <button type="button" className="btn btn-sm btn-secondary max-w-[180px]" onClick={pickFolder}>
            <FolderOutput size={14} strokeWidth={1.75} className="shrink-0" />
            <span className="truncate">{settings.defaultOutputDir ? baseName(settings.defaultOutputDir) : "Choose folder"}</span>
          </button>
          {settings.defaultOutputDir && (
            <Tooltip label="Save next to the original again">
              <button
                type="button"
                className="icon-btn"
                aria-label="Save next to the original again"
                onClick={() => update({ defaultOutputDir: null })}
              >
                <RotateCcw size={13} strokeWidth={1.75} />
              </button>
            </Tooltip>
          )}
        </div>
      </Row>

      <Row label="If the file already exists" help={CONFLICT_HELP[settings.conflictResolution]}>
        <Segmented<ConflictResolution>
          label="If the file already exists"
          value={settings.conflictResolution}
          onChange={(conflictResolution) => update({ conflictResolution })}
          options={[
            { value: "rename", label: "Rename" },
            { value: "overwrite", label: "Replace" },
            { value: "skip", label: "Skip" },
          ]}
        />
      </Row>

      <Row label="Image quality" help="For JPEG and AVIF. Higher keeps more detail and makes bigger files. WebP is saved without loss.">
        <Slider
          label="Image quality"
          value={settings.defaultQuality}
          min={10}
          max={100}
          step={5}
          onChange={(defaultQuality) => update({ defaultQuality })}
        />
      </Row>

      <Row
        label="Remove metadata"
        help={
          settings.stripMetadataDefault
            ? "Removes camera details, location, author names and dates from the new files."
            : "Keeps photo details like camera and location in JPEG, PNG and WebP files, and authors in documents."
        }
      >
        <Switch
          label="Remove metadata"
          checked={settings.stripMetadataDefault}
          onChange={(stripMetadataDefault) => update({ stripMetadataDefault })}
        />
      </Row>

      <Row label="Files at the same time" help="How many files convert at once. Lower it if your computer slows down while converting.">
        <Slider
          label="Files at the same time"
          value={settings.maxParallelJobs}
          min={1}
          max={8}
          step={1}
          onChange={(maxParallelJobs) => update({ maxParallelJobs })}
        />
      </Row>

      <div className="mt-5 mb-1 flex items-center justify-between">
        <h3 className="text-sm font-[650] text-text-1">Document and photo tools</h3>
        <button type="button" className="btn btn-sm btn-quiet" disabled={checking} onClick={recheck}>
          <RefreshCw size={13} strokeWidth={1.9} className={checking ? "animate-spin" : ""} />
          Check again
        </button>
      </div>
      <Row label="LibreOffice" help="Makes PDFs, and opens DOC, PPT and PPTX files.">
        <ToolState
          ready={sidecars?.soffice ?? false}
          path={sidecars?.sofficePath ?? null}
          missing={
            <button type="button" className="link text-xs" onClick={() => openUrl("https://www.libreoffice.org/download/")}>
              Not installed, get it
            </button>
          }
        />
      </Row>
      <Row label="Pandoc" help="Converts between DOCX, ODT, HTML, Markdown and EPUB.">
        <ToolState ready={sidecars?.pandoc ?? false} path={sidecars?.pandocPath ?? null} missing="Not found" />
      </Row>
      <Row label="HEIC and AVIF decoders" help="Come from libheif and its plugins.">
        <ToolState ready={!!sidecars && sidecars.heic && sidecars.avif} path="libheif" missing={decoderText(sidecars)} />
      </Row>
    </Dialog>
  );
}
