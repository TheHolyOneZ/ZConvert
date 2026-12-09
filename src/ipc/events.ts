import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { ProgressEvent } from "../types/conversion";

function subscribe<T>(event: string, handler: (payload: T) => void): () => void {
  let stop: UnlistenFn | null = null;
  let closed = false;
  listen<T>(event, (e) => handler(e.payload))
    .then((fn) => {
      if (closed) fn();
      else stop = fn;
    })
    .catch(() => {});
  return () => {
    closed = true;
    stop?.();
  };
}

export const onJobProgress = (handler: (event: ProgressEvent) => void) =>
  subscribe<ProgressEvent>("job://progress", handler);

export const onJobDone = (handler: (jobId: string) => void) => subscribe<string>("job://done", handler);
