import { create } from "zustand";
import { createJSONStorage, persist } from "zustand/middleware";
import type {
  AppSettings,
  ConversionState,
  FileEntry,
  FileItem,
  Format,
  HistoryEntry,
  Preset,
  SidecarStatus,
} from "../types/conversion";
import { canDecode, targetsFor, toolFor, toolReady } from "../lib/formats";
import { saveSettings } from "../ipc/commands";

export type AppPanel = "convert" | "history" | "about";

export interface Toast {
  id: string;
  tone: "success" | "error" | "info";
  message: string;
  action?: { label: string; onClick: () => void };
}

export interface BatchJob {
  fileId: string;
  formats: Format[];
}

export interface Batch {
  id: string;
  jobs: Record<string, BatchJob>;
  items: { fileId: string; format: Format }[];
  cancelling: boolean;
}

export const DEFAULT_SETTINGS: AppSettings = {
  defaultOutputDir: null,
  stripMetadataDefault: true,
  maxParallelJobs: 4,
  conflictResolution: "rename",
  theme: "system",
  defaultQuality: 85,
};

interface JobStore {
  panel: AppPanel;
  settingsOpen: boolean;
  files: FileItem[];
  detecting: number;
  dragging: number;
  batch: Batch | null;
  settings: AppSettings;
  sidecars: SidecarStatus | null;
  presets: Preset[];
  toasts: Toast[];
  history: HistoryEntry[];

  setPanel: (p: AppPanel) => void;
  setSettingsOpen: (open: boolean) => void;

  setDetecting: (count: number) => void;
  setDragging: (count: number) => void;
  addFiles: (entries: FileEntry[]) => number;
  removeFile: (id: string) => void;
  clearFiles: () => FileItem[];
  restoreFiles: (files: FileItem[]) => void;
  toggleTarget: (fileId: string, format: Format) => void;
  setFileOutputDir: (fileId: string, dir: string | null) => void;

  beginBatch: (id: string, jobs: Record<string, BatchJob>) => void;
  setCancelling: () => void;
  finishJob: (jobId: string) => { known: boolean; batchDone: boolean };
  updateResult: (fileId: string, format: Format, update: Partial<ConversionState>) => void;

  applySettings: (s: Partial<AppSettings>) => void;
  updateSettings: (s: Partial<AppSettings>) => void;
  setSidecars: (s: SidecarStatus) => void;

  setPresets: (p: Preset[]) => void;
  applyPreset: (preset: Preset) => void;

  addToast: (t: Omit<Toast, "id">) => string;
  removeToast: (id: string) => void;

  addHistory: (entries: HistoryEntry[]) => void;
  clearHistory: () => HistoryEntry[];
  restoreHistory: (entries: HistoryEntry[]) => void;
}

let toastSeq = 0;
let saveTimer: ReturnType<typeof setTimeout> | null = null;

export function isRunnable(file: FileItem, format: Format, sidecars: SidecarStatus | null): boolean {
  if (!file.detectedFormat || !canDecode(file.detectedFormat, sidecars)) return false;
  const tool = toolFor(file.detectedFormat, format);
  if (tool && !toolReady(tool, sidecars)) return false;
  const status = file.results[format]?.status;
  return status !== "done" && status !== "converting";
}

export function pendingTargets(file: FileItem, sidecars: SidecarStatus | null): Format[] {
  return file.targets.filter((format) => isRunnable(file, format, sidecars));
}

export const useJobStore = create<JobStore>()(
  persist(
    (set, get) => ({
      panel: "convert",
      settingsOpen: false,
      files: [],
      detecting: 0,
      dragging: 0,
      batch: null,
      settings: DEFAULT_SETTINGS,
      sidecars: null,
      presets: [],
      toasts: [],
      history: [],

      setPanel: (panel) => set({ panel }),
      setSettingsOpen: (settingsOpen) => set({ settingsOpen }),

      setDetecting: (detecting) => set({ detecting }),
      setDragging: (dragging) => set({ dragging }),

      addFiles: (entries) => {
        const known = new Set(get().files.map((f) => f.path));
        const fresh: FileItem[] = [];
        for (const entry of entries) {
          if (known.has(entry.path)) continue;
          known.add(entry.path);
          fresh.push({ ...entry, targets: [], outputDir: null, results: {} });
        }
        if (fresh.length > 0) set((s) => ({ files: [...s.files, ...fresh], panel: "convert" }));
        return fresh.length;
      },

      removeFile: (id) => set((s) => ({ files: s.files.filter((f) => f.id !== id) })),

      clearFiles: () => {
        const snapshot = get().files;
        set({ files: [] });
        return snapshot;
      },

      restoreFiles: (files) =>
        set((s) => {
          const known = new Set(s.files.map((f) => f.path));
          return { files: [...files.filter((f) => !known.has(f.path)), ...s.files] };
        }),

      toggleTarget: (fileId, format) =>
        set((s) => ({
          files: s.files.map((f) => {
            if (f.id !== fileId) return f;
            if (!targetsFor(f.detectedFormat).includes(format)) return f;
            if (f.targets.includes(format)) {
              const results = { ...f.results };
              delete results[format];
              return { ...f, targets: f.targets.filter((t) => t !== format), results };
            }
            return { ...f, targets: [...f.targets, format] };
          }),
        })),

      setFileOutputDir: (fileId, dir) =>
        set((s) => ({ files: s.files.map((f) => (f.id === fileId ? { ...f, outputDir: dir } : f)) })),

      beginBatch: (id, jobs) =>
        set({
          batch: {
            id,
            jobs,
            items: Object.values(jobs).flatMap((j) => j.formats.map((format) => ({ fileId: j.fileId, format }))),
            cancelling: false,
          },
        }),

      setCancelling: () => set((s) => (s.batch ? { batch: { ...s.batch, cancelling: true } } : {})),

      finishJob: (jobId) => {
        const batch = get().batch;
        if (!batch || !batch.jobs[jobId]) return { known: false, batchDone: false };
        const jobs = { ...batch.jobs };
        delete jobs[jobId];
        const batchDone = Object.keys(jobs).length === 0;
        set({ batch: batchDone ? null : { ...batch, jobs } });
        return { known: true, batchDone };
      },

      updateResult: (fileId, format, update) =>
        set((s) => ({
          files: s.files.map((f) => {
            if (f.id !== fileId) return f;
            const prev = f.results[format] ?? { status: "pending", outputPath: null, error: null };
            return { ...f, results: { ...f.results, [format]: { ...prev, ...update } } };
          }),
        })),

      applySettings: (partial) => set((s) => ({ settings: { ...s.settings, ...partial } })),

      updateSettings: (partial) => {
        set((s) => ({ settings: { ...s.settings, ...partial } }));
        if (saveTimer) clearTimeout(saveTimer);
        saveTimer = setTimeout(() => {
          saveTimer = null;
          saveSettings(get().settings).catch(() => {
            get().addToast({ tone: "error", message: "Settings could not be saved. They apply until you close ZConvert." });
          });
        }, 250);
      },

      setSidecars: (sidecars) => set({ sidecars }),

      setPresets: (presets) => set({ presets }),

      applyPreset: (preset) =>
        set((s) => ({
          files: s.files.map((f) => {
            if (!targetsFor(f.detectedFormat).includes(preset.targetFormat)) return f;
            if (f.targets.includes(preset.targetFormat)) return f;
            return { ...f, targets: [...f.targets, preset.targetFormat] };
          }),
        })),

      addToast: (t) => {
        const id = String(++toastSeq);
        set((s) => ({ toasts: [...s.toasts.slice(-2), { ...t, id }] }));
        return id;
      },

      removeToast: (id) => set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) })),

      addHistory: (entries) => set((s) => ({ history: [...entries, ...s.history].slice(0, 500) })),

      clearHistory: () => {
        const snapshot = get().history;
        set({ history: [] });
        return snapshot;
      },

      restoreHistory: (entries) =>
        set((s) => ({ history: [...s.history, ...entries].sort((a, b) => b.timestamp - a.timestamp).slice(0, 500) })),
    }),
    {
      name: "zconvert-history",
      version: 1,
      storage: createJSONStorage(() => localStorage),
      partialize: (s) => ({ history: s.history }),
    },
  ),
);
