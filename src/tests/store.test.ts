import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { DEFAULT_SETTINGS, pendingTargets, useJobStore } from "../store/jobStore";
import { cancelAll, convertAll, handleDone, handleProgress } from "../lib/runner";
import { matches, when } from "../components/HistoryPanel";
import type { ConversionJob, FileEntry, HistoryEntry, SidecarStatus } from "../types/conversion";

const invokeMock = vi.mocked(invoke);
let seq = 0;

function entry(path: string, detectedFormat: FileEntry["detectedFormat"] = "jpeg"): FileEntry {
  return { id: `id-${seq++}`, path, name: path.split("/").pop() ?? path, size: 1024, detectedFormat };
}

const allTools: SidecarStatus = { pandoc: true, soffice: true, heic: true, avif: true, pandocPath: null, sofficePath: null };

function jobsStarted(): ConversionJob[] {
  return invokeMock.mock.calls.filter(([cmd]) => cmd === "start_job").map(([, args]) => (args as { job: ConversionJob }).job);
}

beforeEach(() => {
  invokeMock.mockReset();
  invokeMock.mockResolvedValue(undefined);
  localStorage.clear();
  useJobStore.setState({
    files: [],
    toasts: [],
    history: [],
    batch: null,
    detecting: 0,
    dragging: 0,
    panel: "convert",
    settings: DEFAULT_SETTINGS,
    sidecars: allTools,
  });
});

afterEach(() => {
  vi.useRealTimers();
});

describe("the file list", () => {
  it("adds new files and skips paths already listed", () => {
    const { addFiles } = useJobStore.getState();
    expect(addFiles([entry("/a/foo.jpg"), entry("/a/bar.png", "png")])).toBe(2);
    expect(addFiles([entry("/a/foo.jpg"), entry("/a/new.jpg")])).toBe(1);
    expect(useJobStore.getState().files.map((f) => f.name)).toEqual(["foo.jpg", "bar.png", "new.jpg"]);
  });

  it("toggles formats on and off and ignores formats the file can't become", () => {
    const { addFiles, toggleTarget } = useJobStore.getState();
    addFiles([entry("/a/photo.jpg")]);
    const id = useJobStore.getState().files[0].id;
    toggleTarget(id, "png");
    toggleTarget(id, "web_p");
    toggleTarget(id, "pdf");
    expect(useJobStore.getState().files[0].targets).toEqual(["png", "web_p"]);
    toggleTarget(id, "png");
    expect(useJobStore.getState().files[0].targets).toEqual(["web_p"]);
  });

  it("keeps a folder picked before any format and uses it for the job", async () => {
    const { addFiles, setFileOutputDir, toggleTarget } = useJobStore.getState();
    addFiles([entry("/a/photo.jpg")]);
    const id = useJobStore.getState().files[0].id;
    setFileOutputDir(id, "/exports");
    toggleTarget(id, "png");
    expect(useJobStore.getState().files[0].outputDir).toBe("/exports");
    await convertAll();
    expect(jobsStarted()[0].outputTargets[0].outputDir).toBe("/exports");
  });

  it("falls back to the default folder from Settings", async () => {
    useJobStore.setState({ settings: { ...DEFAULT_SETTINGS, defaultOutputDir: "/default" } });
    const { addFiles, toggleTarget } = useJobStore.getState();
    addFiles([entry("/a/photo.jpg")]);
    toggleTarget(useJobStore.getState().files[0].id, "png");
    await convertAll();
    expect(jobsStarted()[0].outputTargets[0].outputDir).toBe("/default");
  });

  it("clears the list and can bring it back", () => {
    const { addFiles, clearFiles, restoreFiles } = useJobStore.getState();
    addFiles([entry("/a/1.jpg"), entry("/a/2.jpg")]);
    const snapshot = clearFiles();
    expect(useJobStore.getState().files).toHaveLength(0);
    restoreFiles(snapshot);
    expect(useJobStore.getState().files).toHaveLength(2);
  });
});

describe("what gets converted", () => {
  it("skips done outputs and formats whose tool is missing", () => {
    useJobStore.setState({ sidecars: { ...allTools, soffice: false } });
    const { addFiles, toggleTarget, updateResult } = useJobStore.getState();
    addFiles([entry("/a/report.docx", "docx")]);
    const id = useJobStore.getState().files[0].id;
    toggleTarget(id, "pdf");
    toggleTarget(id, "html");
    toggleTarget(id, "txt");
    updateResult(id, "txt", { status: "done", outputPath: "/a/report.txt" });
    const file = useJobStore.getState().files[0];
    expect(pendingTargets(file, useJobStore.getState().sidecars)).toEqual(["html"]);
  });

  it("offers nothing for a HEIC photo when there is no HEIC decoder", () => {
    useJobStore.setState({ sidecars: { ...allTools, heic: false } });
    const { addFiles, toggleTarget } = useJobStore.getState();
    addFiles([entry("/a/IMG_1.heic", "heic")]);
    const id = useJobStore.getState().files[0].id;
    toggleTarget(id, "jpeg");
    expect(pendingTargets(useJobStore.getState().files[0], useJobStore.getState().sidecars)).toEqual([]);
  });

  it("sends one job per file with every picked format", async () => {
    const { addFiles, toggleTarget } = useJobStore.getState();
    addFiles([entry("/a/1.jpg"), entry("/a/2.png", "png"), entry("/a/3.jpg")]);
    const [a, b] = useJobStore.getState().files;
    toggleTarget(a.id, "png");
    toggleTarget(a.id, "avif");
    toggleTarget(b.id, "jpeg");
    await convertAll();
    const jobs = jobsStarted();
    expect(jobs).toHaveLength(2);
    expect(jobs[0].outputTargets.map((t) => t.format)).toEqual(["png", "avif"]);
    expect(jobs[0].outputTargets[0].quality).toBe(DEFAULT_SETTINGS.defaultQuality);
    expect(Object.keys(useJobStore.getState().batch?.jobs ?? {})).toHaveLength(2);
  });
});

describe("a running batch", () => {
  async function startTwo() {
    const { addFiles, toggleTarget } = useJobStore.getState();
    addFiles([entry("/a/1.jpg"), entry("/a/2.jpg")]);
    for (const f of useJobStore.getState().files) toggleTarget(f.id, "png");
    await convertAll();
    return jobsStarted().map((j) => j.id);
  }

  it("stays running after Stop until every job reports back", async () => {
    const [first, second] = await startTwo();
    cancelAll();
    expect(useJobStore.getState().batch?.cancelling).toBe(true);
    expect(invokeMock.mock.calls.filter(([c]) => c === "cancel_job")).toHaveLength(2);

    const fileId = useJobStore.getState().files[0].id;
    handleProgress({ jobId: first, fileId, targetId: "png", fileIndex: 0, fileTotal: 1, targetIndex: 0, targetTotal: 1, status: "done", outputPath: "/a/1.png", error: null });
    handleDone(first);
    expect(useJobStore.getState().batch).not.toBeNull();
    expect(useJobStore.getState().history.map((h) => h.outputPath)).toEqual(["/a/1.png"]);

    handleDone(second);
    expect(useJobStore.getState().batch).toBeNull();
    expect(useJobStore.getState().files[1].results.png?.status).toBe("skipped");
    expect(useJobStore.getState().toasts.at(-1)?.message).toBe("Stopped. 1 file saved before that.");
  });

  it("records failures with their reason and says so when done", async () => {
    const [first, second] = await startTwo();
    const [a, b] = useJobStore.getState().files;
    handleProgress({ jobId: first, fileId: a.id, targetId: "png", fileIndex: 0, fileTotal: 1, targetIndex: 0, targetTotal: 1, status: "done", outputPath: "/a/1.png", error: null });
    handleProgress({ jobId: second, fileId: b.id, targetId: "png", fileIndex: 0, fileTotal: 1, targetIndex: 0, targetTotal: 1, status: "failed", outputPath: null, error: "Could not read this image." });
    handleDone(first);
    handleDone(second);
    expect(useJobStore.getState().files[1].results.png?.error).toBe("Could not read this image.");
    expect(useJobStore.getState().history.find((h) => h.status === "failed")?.error).toBe("Could not read this image.");
    expect(useJobStore.getState().toasts.at(-1)?.tone).toBe("error");
  });

  it("ignores done events from jobs it did not start", async () => {
    await startTwo();
    handleDone("someone-else");
    expect(Object.keys(useJobStore.getState().batch?.jobs ?? {})).toHaveLength(2);
  });

  it("does not start a second batch while one runs", async () => {
    await startTwo();
    await convertAll();
    expect(jobsStarted()).toHaveLength(2);
  });
});

describe("history", () => {
  const sample = (over: Partial<HistoryEntry>): HistoryEntry => ({
    id: String(seq++),
    timestamp: Date.now(),
    fileName: "report.docx",
    sourcePath: "/a/report.docx",
    detectedFormat: "docx",
    targetFormat: "pdf",
    outputPath: "/a/report.pdf",
    status: "done",
    error: null,
    ...over,
  });

  it("is kept between sessions", () => {
    useJobStore.getState().addHistory([sample({})]);
    expect(localStorage.getItem("zconvert-history")).toContain("report.docx");
  });

  it("can be cleared and restored", () => {
    useJobStore.getState().addHistory([sample({}), sample({ fileName: "b.md" })]);
    const snapshot = useJobStore.getState().clearHistory();
    expect(useJobStore.getState().history).toHaveLength(0);
    useJobStore.getState().restoreHistory(snapshot);
    expect(useJobStore.getState().history).toHaveLength(2);
  });

  it("matches names, formats and failures", () => {
    const failed = sample({ status: "failed", error: "LibreOffice is not installed." });
    expect(matches(failed, "report pdf")).toBe(true);
    expect(matches(failed, "failed")).toBe(true);
    expect(matches(failed, "libreoffice")).toBe(true);
    expect(matches(failed, "png")).toBe(false);
    expect(matches(failed, "")).toBe(true);
  });

  it("says when in words", () => {
    const now = new Date(2026, 11, 9, 15, 0).getTime();
    expect(when(now - 20_000, now)).toBe("Just now");
    expect(when(now - 5 * 60_000, now)).toBe("5 min ago");
    expect(when(now - 3 * 3_600_000, now)).toMatch(/^Today /);
    expect(when(now - 24 * 3_600_000, now)).toMatch(/^Yesterday /);
  });
});

describe("settings", () => {
  it("saves once after a burst of changes", () => {
    vi.useFakeTimers();
    const { updateSettings } = useJobStore.getState();
    updateSettings({ defaultQuality: 60 });
    updateSettings({ defaultQuality: 70 });
    updateSettings({ theme: "light" });
    vi.advanceTimersByTime(400);
    const saves = invokeMock.mock.calls.filter(([c]) => c === "save_settings");
    expect(saves).toHaveLength(1);
    expect((saves[0][1] as { cfg: { defaultQuality: number; theme: string } }).cfg).toMatchObject({ defaultQuality: 70, theme: "light" });
  });
});
