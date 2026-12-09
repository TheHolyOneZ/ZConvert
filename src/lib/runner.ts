import { open } from "@tauri-apps/plugin-dialog";
import { cancelJob, detectFiles, startJob } from "../ipc/commands";
import { pendingTargets, useJobStore, type BatchJob } from "../store/jobStore";
import type { Format, HistoryEntry, ProgressEvent } from "../types/conversion";

let tally = { done: 0, failed: 0, skipped: 0 };
export function handleDrop(paths: string[]): void {
  if (paths.length === 0) return;
  addPaths(paths);
}

function plural(n: number, one: string, many: string) {
  return `${n} ${n === 1 ? one : many}`;
}

export async function addPaths(paths: string[]): Promise<void> {
  if (paths.length === 0) return;
  const store = useJobStore.getState();
  store.setDetecting(paths.length);
  try {
    const entries = await detectFiles(paths);
    const added = useJobStore.getState().addFiles(entries);
    const skipped = paths.length - added;
    if (added === 0 && skipped > 0) {
      useJobStore.getState().addToast({
        tone: "info",
        message: skipped === 1 ? "That file is already in the list." : "Those files are already in the list.",
      });
    }
  } catch (err) {
    useJobStore.getState().addToast({ tone: "error", message: `Could not add files: ${String(err)}` });
  } finally {
    useJobStore.getState().setDetecting(0);
  }
}

export async function chooseFiles(): Promise<void> {
  const selected = await open({ multiple: true, title: "Choose files to convert" });
  if (!selected) return;
  await addPaths(Array.isArray(selected) ? selected : [selected]);
}

export async function convertAll(): Promise<void> {
  const store = useJobStore.getState();
  if (store.batch) return;

  const batchId = crypto.randomUUID();
  const jobs: Record<string, BatchJob> = {};
  for (const file of store.files) {
    const formats = pendingTargets(file, store.sidecars);
    if (formats.length > 0) jobs[`${batchId}:${file.id}`] = { fileId: file.id, formats };
  }
  if (Object.keys(jobs).length === 0) return;

  tally = { done: 0, failed: 0, skipped: 0 };
  store.beginBatch(batchId, jobs);
  for (const job of Object.values(jobs)) {
    for (const format of job.formats) {
      store.updateResult(job.fileId, format, { status: "pending", outputPath: null, error: null });
    }
  }

  const { settings } = store;
  for (const [jobId, job] of Object.entries(jobs)) {
    const file = useJobStore.getState().files.find((f) => f.id === job.fileId);
    if (!file) {
      handleDone(jobId);
      continue;
    }
    const outputDir = file.outputDir ?? settings.defaultOutputDir;
    startJob({
      id: jobId,
      files: [{ id: file.id, path: file.path, name: file.name, size: file.size, detectedFormat: file.detectedFormat }],
      outputTargets: job.formats.map((format) => ({
        id: format,
        format,
        quality: settings.defaultQuality,
        maxDimension: null,
        stripMetadata: settings.stripMetadataDefault,
        outputDir,
      })),
      conflictResolution: settings.conflictResolution,
      status: "running",
    }).catch((err: unknown) => {
      for (const format of job.formats) {
        useJobStore.getState().updateResult(job.fileId, format, { status: "failed", error: String(err) });
      }
      handleDone(jobId);
    });
  }
}

export function cancelAll(): void {
  const { batch, setCancelling } = useJobStore.getState();
  if (!batch || batch.cancelling) return;
  setCancelling();
  for (const jobId of Object.keys(batch.jobs)) {
    cancelJob(jobId).catch(() => {});
  }
}

export function handleProgress(event: ProgressEvent): void {
  useJobStore.getState().updateResult(event.fileId, event.targetId as Format, {
    status: event.status,
    outputPath: event.outputPath ?? null,
    error: event.error ?? null,
  });
}

export function handleDone(jobId: string): void {
  const store = useJobStore.getState();
  const job = store.batch?.jobs[jobId];
  if (!job) return;
  const cancelling = store.batch?.cancelling ?? false;
  const file = store.files.find((f) => f.id === job.fileId);

  if (file) {
    const now = Date.now();
    const entries: HistoryEntry[] = [];
    for (const format of job.formats) {
      const result = file.results[format];
      const status: HistoryEntry["status"] =
        result?.status === "done" ? "done" : result?.status === "failed" ? "failed" : "skipped";
      if (!result || result.status === "pending" || result.status === "converting") {
        store.updateResult(file.id, format, { status: "skipped", error: null });
      }
      tally[status] += 1;
      if (status === "skipped" && !result?.error) continue;
      entries.push({
        id: `${file.id}-${format}-${now}`,
        timestamp: now,
        fileName: file.name,
        sourcePath: file.path,
        detectedFormat: file.detectedFormat,
        targetFormat: format,
        outputPath: result?.outputPath ?? null,
        status,
        error: result?.error ?? null,
      });
    }
    if (entries.length > 0) store.addHistory(entries);
  }

  const { batchDone } = store.finishJob(jobId);
  if (batchDone) summarize(cancelling);
}

function summarize(cancelled: boolean): void {
  const { done, failed } = tally;
  const { addToast } = useJobStore.getState();
  const saved = plural(done, "file", "files");
  if (cancelled) {
    addToast({ tone: "info", message: done > 0 ? `Stopped. ${saved} saved before that.` : "Stopped. Nothing was saved." });
  } else if (failed > 0) {
    addToast({
      tone: "error",
      message: done > 0 ? `Saved ${saved}. ${failed} could not be converted, see the list.` : `${plural(failed, "conversion", "conversions")} failed, see the list.`,
    });
  } else if (done > 0) {
    addToast({ tone: "success", message: `Saved ${saved}.` });
  } else {
    addToast({ tone: "info", message: "Nothing was converted. The files already exist." });
  }
}
