import { useEffect } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import TitleBar from "./components/TitleBar";
import Rail from "./components/Rail";
import DropZone from "./components/DropZone";
import FileList from "./components/FileList";
import ConvertBar from "./components/ConvertBar";
import SettingsDialog from "./components/SettingsDialog";
import HistoryPanel from "./components/HistoryPanel";
import AboutPanel from "./components/AboutPanel";
import Toasts from "./ui/Toasts";
import { useJobStore } from "./store/jobStore";
import { checkSidecars, listPresets, loadSettings } from "./ipc/commands";
import { onJobDone, onJobProgress } from "./ipc/events";
import { chooseFiles, convertAll, handleDone, handleDrop, handleProgress } from "./lib/runner";
import { applyTheme } from "./lib/theme";

function refreshSidecars() {
  checkSidecars()
    .then((s) => useJobStore.getState().setSidecars(s))
    .catch(() => {});
}

export default function App() {
  const panel = useJobStore((s) => s.panel);
  const hasFiles = useJobStore((s) => s.files.length > 0 || s.detecting > 0);
  const theme = useJobStore((s) => s.settings.theme);

  useEffect(() => applyTheme(theme), [theme]);

  useEffect(() => {
    const store = useJobStore.getState();
    listPresets().then(store.setPresets).catch(() => {});
    loadSettings().then(store.applySettings).catch(() => {});
    refreshSidecars();
    window.addEventListener("focus", refreshSidecars);
    const offProgress = onJobProgress(handleProgress);
    const offDone = onJobDone(handleDone);
    return () => {
      window.removeEventListener("focus", refreshSidecars);
      offProgress();
      offDone();
    };
  }, []);

  useEffect(() => {
    let stop: (() => void) | null = null;
    let closed = false;
    try {
      getCurrentWebview()
        .onDragDropEvent((event) => {
          const { setDragging } = useJobStore.getState();
          const payload = event.payload;
          if (payload.type === "enter") setDragging(Math.max(payload.paths.length, 1));
          else if (payload.type === "leave") setDragging(0);
          else if (payload.type === "drop") {
            setDragging(0);
            handleDrop(payload.paths);
          }
        })
        .then((fn) => {
          if (closed) fn();
          else stop = fn;
        })
        .catch(() => {});
    } catch {
      return;
    }
    return () => {
      closed = true;
      stop?.();
    };
  }, []);

  useEffect(() => {
    function onKey(e: KeyboardEvent) {
      const store = useJobStore.getState();
      if (!(e.ctrlKey || e.metaKey) || e.altKey) return;
      if (e.key === "o" || e.key === "O") {
        e.preventDefault();
        chooseFiles();
      } else if (e.key === "Enter" && store.panel === "convert" && !store.settingsOpen) {
        e.preventDefault();
        convertAll();
      } else if (e.key === ",") {
        e.preventDefault();
        store.setSettingsOpen(true);
      } else if (e.key === "1") {
        e.preventDefault();
        store.setPanel("convert");
      } else if (e.key === "2") {
        e.preventDefault();
        store.setPanel("history");
      }
    }
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  return (
    <div className="flex h-screen flex-col overflow-hidden bg-ground">
      <TitleBar />
      <div className="flex min-h-0 flex-1">
        <Rail />
        <main className="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden rounded-tl-[var(--radius-pop)] bg-panel shadow-[inset_0_1px_0_var(--line-1),inset_1px_0_0_var(--line-1)]">
          {panel === "convert" &&
            (hasFiles ? (
              <>
                <FileList />
                <ConvertBar />
              </>
            ) : (
              <DropZone />
            ))}
          {panel === "history" && <HistoryPanel />}
          {panel === "about" && <AboutPanel />}
        </main>
      </div>
      <SettingsDialog />
      <Toasts />
    </div>
  );
}
