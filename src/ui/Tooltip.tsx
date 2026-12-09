import { cloneElement, useCallback, useEffect, useId, useRef, useState, type ReactElement } from "react";
import { createPortal } from "react-dom";

interface Props {
  label: React.ReactNode;
  children: ReactElement<Record<string, unknown>>;
  side?: "top" | "bottom" | "right";
}

export default function Tooltip({ label, children, side = "top" }: Props) {
  const id = useId();
  const [pos, setPos] = useState<{ x: number; y: number } | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const anchor = useRef<HTMLElement | null>(null);

  const place = useCallback(() => {
    const el = anchor.current;
    if (!el) return;
    const r = el.getBoundingClientRect();
    if (side === "right") setPos({ x: r.right + 8, y: r.top + r.height / 2 });
    else if (side === "bottom") setPos({ x: r.left + r.width / 2, y: r.bottom + 6 });
    else setPos({ x: r.left + r.width / 2, y: r.top - 6 });
  }, [side]);

  const show = (delay: number) => (e: { currentTarget: EventTarget }) => {
    anchor.current = e.currentTarget as HTMLElement;
    if (timer.current) clearTimeout(timer.current);
    timer.current = setTimeout(place, delay);
  };
  const hide = () => {
    if (timer.current) clearTimeout(timer.current);
    setPos(null);
  };

  useEffect(() => () => hide(), []);

  const transform =
    side === "right" ? "translate(0, -50%)" : side === "bottom" ? "translate(-50%, 0)" : "translate(-50%, -100%)";

  return (
    <>
      {cloneElement(children, {
        "aria-describedby": pos ? id : undefined,
        onPointerEnter: show(420),
        onPointerLeave: hide,
        onFocus: (e: React.FocusEvent<HTMLElement>) => {
          if (e.currentTarget.matches(":focus-visible")) show(0)(e);
        },
        onBlur: hide,
        onPointerDown: hide,
      })}
      {pos &&
        createPortal(
          <div
            id={id}
            role="tooltip"
            className="pointer-events-none fixed z-[80] max-w-[420px] rounded-control bg-raised px-2 py-1 text-xs font-[550] text-text-1 shadow-float"
            style={{ left: pos.x, top: pos.y, transform }}
          >
            {label}
          </div>,
          document.body,
        )}
    </>
  );
}
