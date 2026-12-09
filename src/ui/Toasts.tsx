import { useEffect, useLayoutEffect, useRef } from "react";
import { CheckCircle2, CircleAlert, Info, X } from "lucide-react";
import { DUR, EASE, dur, gsap } from "../lib/motion";
import { useJobStore, type Toast } from "../store/jobStore";

export default function Toasts() {
  const toasts = useJobStore((s) => s.toasts);
  return (
    <div
      aria-live="polite"
      className="pointer-events-none fixed inset-x-0 bottom-[72px] z-[60] flex flex-col items-center gap-2 px-4"
    >
      {toasts.map((t) => (
        <ToastItem key={t.id} toast={t} />
      ))}
    </div>
  );
}

const TONE = {
  success: { icon: CheckCircle2, color: "text-ok" },
  error: { icon: CircleAlert, color: "text-danger" },
  info: { icon: Info, color: "text-text-3" },
} as const;

function ToastItem({ toast }: { toast: Toast }) {
  const removeToast = useJobStore((s) => s.removeToast);
  const el = useRef<HTMLDivElement>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const leaving = useRef(false);

  const dismiss = () => {
    if (leaving.current) return;
    leaving.current = true;
    gsap.to(el.current, {
      opacity: 0,
      y: 8,
      duration: dur(DUR.ui),
      ease: EASE.exit,
      onComplete: () => removeToast(toast.id),
    });
  };

  const arm = () => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = setTimeout(dismiss, toast.action ? 7000 : 4600);
  };

  useLayoutEffect(() => {
    gsap.fromTo(el.current, { opacity: 0, y: 14 }, { opacity: 1, y: 0, duration: dur(DUR.move), ease: EASE.settle });
  }, []);

  useEffect(() => {
    arm();
    return () => {
      if (timer.current) clearTimeout(timer.current);
    };
  }, []);

  const { icon: Icon, color } = TONE[toast.tone];

  return (
    <div
      ref={el}
      role={toast.tone === "error" ? "alert" : "status"}
      onPointerEnter={() => timer.current && clearTimeout(timer.current)}
      onPointerLeave={arm}
      className="pointer-events-auto flex w-full max-w-[400px] items-center gap-2.5 rounded-pop bg-raised py-2 pr-1.5 pl-3 shadow-lift"
    >
      <Icon size={16} strokeWidth={1.75} className={`shrink-0 ${color}`} />
      <p className="min-w-0 flex-1 text-sm text-text-1">{toast.message}</p>
      {toast.action && (
        <button
          type="button"
          className="btn btn-sm btn-quiet text-accent-text"
          onClick={() => {
            toast.action?.onClick();
            dismiss();
          }}
        >
          {toast.action.label}
        </button>
      )}
      <button type="button" className="icon-btn" aria-label="Dismiss" onClick={dismiss}>
        <X size={14} strokeWidth={1.75} />
      </button>
    </div>
  );
}
