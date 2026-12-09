import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import Logo from "./Logo";

function appWindow() {
  try {
    return getCurrentWindow();
  } catch {
    return null;
  }
}

export default function TitleBar() {
  const [maximized, setMaximized] = useState(false);

  useEffect(() => {
    const win = appWindow();
    if (!win) return;
    const sync = () => win.isMaximized().then(setMaximized).catch(() => {});
    sync();
    const off = win.onResized(sync);
    return () => {
      off.then((fn) => fn()).catch(() => {});
    };
  }, []);

  return (
    <header data-tauri-drag-region className="flex h-[var(--titlebar-h)] shrink-0 items-center bg-ground">
      <div data-tauri-drag-region className="pointer-events-none flex items-center gap-2 pl-[19px]">
        <Logo size={16} className="text-accent" />
        <span className="text-sm font-[550] text-text-2">ZConvert</span>
      </div>
      <div data-tauri-drag-region className="h-full flex-1" />
      <div className="flex">
        <button type="button" className="win-btn" aria-label="Minimize" onClick={() => appWindow()?.minimize()}>
          <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden>
            <path d="M0 5.5H10" stroke="currentColor" strokeWidth="1.1" />
          </svg>
        </button>
        <button
          type="button"
          className="win-btn"
          aria-label={maximized ? "Restore" : "Maximize"}
          onClick={() => appWindow()?.toggleMaximize()}
        >
          {maximized ? (
            <svg width="10" height="10" viewBox="0 0 10 10" fill="none" aria-hidden>
              <path d="M2.55 2.55V0.55H9.45V7.45H7.45M0.55 2.55H7.45V9.45H0.55Z" stroke="currentColor" strokeWidth="1.1" />
            </svg>
          ) : (
            <svg width="10" height="10" viewBox="0 0 10 10" fill="none" aria-hidden>
              <rect x="0.55" y="0.55" width="8.9" height="8.9" stroke="currentColor" strokeWidth="1.1" />
            </svg>
          )}
        </button>
        <button type="button" className="win-btn" data-close aria-label="Close" onClick={() => appWindow()?.close()}>
          <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden>
            <path d="M0.5 0.5L9.5 9.5M9.5 0.5L0.5 9.5" stroke="currentColor" strokeWidth="1.1" />
          </svg>
        </button>
      </div>
    </header>
  );
}
