import { useLayoutEffect, useRef } from "react";
import { DUR, EASE, dur, gsap } from "../lib/motion";

interface Option<T> {
  value: T;
  label: string;
}

interface Props<T extends string | number> {
  value: T;
  options: Option<T>[];
  onChange: (value: T) => void;
  label: string;
}

export default function Segmented<T extends string | number>({ value, options, onChange, label }: Props<T>) {
  const wrap = useRef<HTMLDivElement>(null);
  const thumb = useRef<HTMLSpanElement>(null);
  const placed = useRef(false);

  useLayoutEffect(() => {
    const move = (animate: boolean) => {
      const el = wrap.current?.querySelector<HTMLElement>(`[data-value="${String(value)}"]`);
      if (!el || !thumb.current) return;
      const to = { x: el.offsetLeft, width: el.offsetWidth };
      if (!animate) gsap.set(thumb.current, to);
      else gsap.to(thumb.current, { ...to, duration: dur(DUR.move), ease: EASE.settle });
    };
    move(placed.current);
    placed.current = true;
    document.fonts?.ready.then(() => move(false)).catch(() => {});
  }, [value, options]);

  function onKeyDown(e: React.KeyboardEvent) {
    const index = options.findIndex((o) => o.value === value);
    if (e.key === "ArrowRight" || e.key === "ArrowDown") {
      e.preventDefault();
      const next = options[(index + 1) % options.length];
      onChange(next.value);
      wrap.current?.querySelector<HTMLElement>(`[data-value="${String(next.value)}"]`)?.focus();
    } else if (e.key === "ArrowLeft" || e.key === "ArrowUp") {
      e.preventDefault();
      const prev = options[(index - 1 + options.length) % options.length];
      onChange(prev.value);
      wrap.current?.querySelector<HTMLElement>(`[data-value="${String(prev.value)}"]`)?.focus();
    }
  }

  return (
    <div
      ref={wrap}
      role="radiogroup"
      aria-label={label}
      onKeyDown={onKeyDown}
      className="relative inline-flex h-8 shrink-0 rounded-control bg-sunken p-[3px] shadow-[inset_0_0_0_1px_var(--line-1)]"
    >
      <span
        ref={thumb}
        aria-hidden
        className="absolute top-[3px] bottom-[3px] left-0 rounded-[4px] bg-raised shadow-[inset_0_0_0_1px_var(--line-2),0_1px_2px_rgb(0_0_0/0.22)]"
      />
      {options.map((o) => {
        const active = o.value === value;
        return (
          <button
            key={String(o.value)}
            type="button"
            role="radio"
            aria-checked={active}
            tabIndex={active ? 0 : -1}
            data-value={String(o.value)}
            onClick={() => onChange(o.value)}
            className={`relative z-[1] rounded-[4px] px-3 text-xs font-[550] transition-colors duration-[var(--dur-ui)] focus-visible:outline-offset-0 ${
              active ? "text-text-1" : "text-text-3 hover:text-text-1"
            }`}
          >
            {o.label}
          </button>
        );
      })}
    </div>
  );
}
