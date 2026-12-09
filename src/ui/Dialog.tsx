import { useEffect, useId, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { X } from "lucide-react";
import { DUR, EASE, dur, gsap } from "../lib/motion";

interface Props {
  open: boolean;
  onClose: () => void;
  title: string;
  description?: React.ReactNode;
  children: React.ReactNode;
  footer?: React.ReactNode;
  width?: number;
}

const FOCUSABLE = 'button:not([disabled]), input:not([disabled]), [tabindex]:not([tabindex="-1"])';

export default function Dialog({ open, onClose, title, description, children, footer, width = 520 }: Props) {
  const [mounted, setMounted] = useState(open);
  const scrim = useRef<HTMLDivElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  const returnFocus = useRef<HTMLElement | null>(null);
  const titleId = useId();
  const descId = useId();

  useEffect(() => {
    if (open) {
      returnFocus.current = document.activeElement as HTMLElement | null;
      setMounted(true);
      return;
    }
    if (!mounted) return;
    const tl = gsap.timeline({ onComplete: () => setMounted(false) });
    tl.to(panel.current, { opacity: 0, y: 6, scale: 0.985, duration: dur(DUR.ui), ease: EASE.exit }, 0);
    tl.to(scrim.current, { opacity: 0, duration: dur(DUR.ui) }, 0);
    returnFocus.current?.focus?.();
    return () => {
      tl.kill();
    };
  }, [open]);

  useLayoutEffect(() => {
    if (!mounted || !open) return;
    gsap.fromTo(scrim.current, { opacity: 0 }, { opacity: 1, duration: dur(DUR.ui) });
    gsap.fromTo(
      panel.current,
      { opacity: 0, y: 10, scale: 0.98 },
      { opacity: 1, y: 0, scale: 1, duration: dur(DUR.move), ease: EASE.settle },
    );
    const first = panel.current?.querySelector<HTMLElement>("[data-autofocus]") ?? panel.current;
    first?.focus();
  }, [mounted, open]);

  function onKeyDown(e: React.KeyboardEvent) {
    if (e.key === "Escape") {
      e.stopPropagation();
      onClose();
      return;
    }
    if (e.key !== "Tab" || !panel.current) return;
    const items = Array.from(panel.current.querySelectorAll<HTMLElement>(FOCUSABLE));
    if (items.length === 0) return;
    const first = items[0];
    const last = items[items.length - 1];
    if (e.shiftKey && document.activeElement === first) {
      e.preventDefault();
      last.focus();
    } else if (!e.shiftKey && document.activeElement === last) {
      e.preventDefault();
      first.focus();
    }
  }

  if (!mounted) return null;

  return createPortal(
    <div className="fixed inset-x-0 bottom-0 top-[var(--titlebar-h)] z-50 grid place-items-center p-6" onKeyDown={onKeyDown}>
      <div ref={scrim} className="absolute inset-0 bg-[var(--scrim)]" onClick={onClose} />
      <div
        ref={panel}
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        aria-describedby={description ? descId : undefined}
        tabIndex={-1}
        className="relative flex max-h-full w-full flex-col overflow-hidden rounded-dialog bg-panel shadow-lift outline-none"
        style={{ maxWidth: width }}
      >
        <div className="flex items-start gap-3 px-5 pt-5 pb-3">
          <div className="min-w-0 flex-1">
            <h2 id={titleId} className="text-lg font-[650] text-text-1">
              {title}
            </h2>
            {description && (
              <p id={descId} className="mt-0.5 text-sm text-text-2">
                {description}
              </p>
            )}
          </div>
          <button type="button" className="icon-btn -mr-1.5 -mt-0.5" aria-label="Close" onClick={onClose}>
            <X size={16} strokeWidth={1.75} />
          </button>
        </div>
        <div className="min-h-0 flex-1 overflow-y-auto px-5 pb-2">{children}</div>
        {footer && (
          <div className="flex items-center justify-end gap-2 border-t border-line-1 bg-[color-mix(in_oklab,var(--ground)_45%,transparent)] px-5 py-3">
            {footer}
          </div>
        )}
      </div>
    </div>,
    document.body,
  );
}
