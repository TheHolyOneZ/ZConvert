import { useLayoutEffect, useRef } from "react";
import { ArrowRightLeft, History, Info, SlidersHorizontal, type LucideIcon } from "lucide-react";
import { useJobStore, type AppPanel } from "../store/jobStore";
import { DUR, EASE, dur, gsap } from "../lib/motion";
import Tooltip from "../ui/Tooltip";
import Kbd from "../ui/Kbd";

interface Item {
  id: AppPanel;
  label: string;
  icon: LucideIcon;
  keys?: string;
}

const TOP: Item[] = [
  { id: "convert", label: "Convert", icon: ArrowRightLeft, keys: "Ctrl 1" },
  { id: "history", label: "History", icon: History, keys: "Ctrl 2" },
];

export default function Rail() {
  const panel = useJobStore((s) => s.panel);
  const setPanel = useJobStore((s) => s.setPanel);
  const settingsOpen = useJobStore((s) => s.settingsOpen);
  const setSettingsOpen = useJobStore((s) => s.setSettingsOpen);
  const nav = useRef<HTMLElement>(null);
  const pip = useRef<HTMLSpanElement>(null);
  const placed = useRef(false);

  useLayoutEffect(() => {
    const el = nav.current?.querySelector<HTMLElement>(`[data-panel="${panel}"]`);
    if (!el || !pip.current) return;
    const y = el.offsetTop + el.offsetHeight / 2 - 9;
    if (!placed.current) {
      gsap.set(pip.current, { y });
      placed.current = true;
    } else {
      gsap.to(pip.current, { y, duration: dur(DUR.move), ease: EASE.settle });
    }
  }, [panel]);

  const button = (item: Item) => {
    const active = panel === item.id;
    const Icon = item.icon;
    return (
      <Tooltip
        key={item.id}
        side="right"
        label={
          <span className="flex items-center gap-2">
            {item.label}
            {item.keys && <Kbd>{item.keys}</Kbd>}
          </span>
        }
      >
        <button
          type="button"
          data-panel={item.id}
          aria-label={item.label}
          aria-current={active ? "page" : undefined}
          onClick={() => setPanel(item.id)}
          className={`grid size-10 place-items-center rounded-pop transition-[background-color,color] duration-[var(--dur-ui)] ${
            active ? "bg-raised text-accent-text shadow-[inset_0_0_0_1px_var(--line-1)]" : "text-text-3 hover:bg-hover hover:text-text-1"
          }`}
        >
          <Icon size={19} strokeWidth={1.75} />
        </button>
      </Tooltip>
    );
  };

  return (
    <nav ref={nav} aria-label="Views" className="relative flex w-[var(--rail-w)] shrink-0 flex-col items-center gap-1 bg-ground pt-1 pb-3">
      <span ref={pip} aria-hidden className="absolute top-0 left-0 h-[18px] w-[3px] rounded-r-[2px] bg-accent" />
      {TOP.map(button)}
      <div className="flex-1" />
      <Tooltip
        side="right"
        label={
          <span className="flex items-center gap-2">
            Settings <Kbd>Ctrl ,</Kbd>
          </span>
        }
      >
        <button
          type="button"
          aria-label="Settings"
          aria-haspopup="dialog"
          aria-expanded={settingsOpen}
          onClick={() => setSettingsOpen(true)}
          className={`grid size-10 place-items-center rounded-pop transition-[background-color,color] duration-[var(--dur-ui)] ${
            settingsOpen ? "bg-raised text-text-1" : "text-text-3 hover:bg-hover hover:text-text-1"
          }`}
        >
          <SlidersHorizontal size={19} strokeWidth={1.75} />
        </button>
      </Tooltip>
      {button({ id: "about", label: "About", icon: Info })}
    </nav>
  );
}
