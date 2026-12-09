import type { ThemeSetting } from "../types/conversion";

const lightQuery = () => window.matchMedia("(prefers-color-scheme: light)");

export function resolveTheme(theme: ThemeSetting): "dark" | "light" {
  if (theme === "system") return lightQuery().matches ? "light" : "dark";
  return theme;
}

export function applyTheme(theme: ThemeSetting): () => void {
  const root = document.documentElement;
  const apply = () => {
    root.dataset.theme = resolveTheme(theme);
  };
  apply();
  if (theme !== "system") return () => {};
  const query = lightQuery();
  query.addEventListener("change", apply);
  return () => query.removeEventListener("change", apply);
}
