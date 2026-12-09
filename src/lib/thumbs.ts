import { useEffect, useState } from "react";
import { thumbnail } from "../ipc/commands";

const cache = new Map<string, string | null>();
const waiting: (() => void)[] = [];
let active = 0;
const LIMIT = 3;

function queued<T>(task: () => Promise<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    const go = () => {
      active += 1;
      task()
        .then(resolve, reject)
        .finally(() => {
          active -= 1;
          waiting.shift()?.();
        });
    };
    if (active < LIMIT) go();
    else waiting.push(go);
  });
}

export function useThumbnail(path: string, enabled: boolean): string | null {
  const [url, setUrl] = useState<string | null>(() => cache.get(path) ?? null);

  useEffect(() => {
    if (!enabled) return;
    if (cache.has(path)) {
      setUrl(cache.get(path) ?? null);
      return;
    }
    let live = true;
    queued(() => thumbnail(path))
      .then((buffer) => {
        const made = URL.createObjectURL(new Blob([buffer], { type: "image/png" }));
        cache.set(path, made);
        if (live) setUrl(made);
      })
      .catch(() => cache.set(path, null));
    return () => {
      live = false;
    };
  }, [path, enabled]);

  return url;
}
