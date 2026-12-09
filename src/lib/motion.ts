import gsap from "gsap";

export const EASE = {
  settle: "power3.out",
  exit: "power2.in",
  lock: "back.out(1.6)",
} as const;

export const DUR = {
  tap: 0.09,
  ui: 0.16,
  move: 0.24,
  view: 0.42,
} as const;

export function reducedMotion(): boolean {
  return typeof window !== "undefined" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

export function dur(seconds: number): number {
  return reducedMotion() ? 0 : seconds;
}

gsap.defaults({ ease: EASE.settle, duration: DUR.move, overwrite: "auto" });

export { gsap };
