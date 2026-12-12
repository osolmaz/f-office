/** The themes of F-Office Docs: system, light, or dark. */
export const THEMES = ["system", "light", "dark"] as const;
export type Theme = (typeof THEMES)[number];

/** The names of the themes in menus and labels. */
export const THEME_NAMES: Record<Theme, string> = {
  system: "System",
  light: "Light",
  dark: "Dark",
};

/** Default localStorage key shared with f-office.org so theme stays consistent across pages. */
export const DEFAULT_THEME_STORAGE_KEY = "f-office-viewer:theme";

/** Browser storage subset that may throw in private windows or restricted iframes. */
export type StorageLike = () => Pick<globalThis.Storage, "getItem" | "setItem">;

const BROWSER_STORAGE: StorageLike = () => window.localStorage;

function isTheme(value: string | null): value is Theme {
  return (THEMES as readonly (string | null)[]).includes(value);
}

/** Loads the persisted theme from storage, or `"system"` when absent or blocked. */
export function loadTheme(
  storage: StorageLike = BROWSER_STORAGE,
  key = DEFAULT_THEME_STORAGE_KEY,
): Theme {
  try {
    const kept = storage().getItem(key);
    return isTheme(kept) ? kept : "system";
  } catch {
    return "system";
  }
}

/** Persists `theme` to storage when available. */
export function saveTheme(
  theme: Theme,
  storage: StorageLike = BROWSER_STORAGE,
  key = DEFAULT_THEME_STORAGE_KEY,
): void {
  try {
    storage().setItem(key, theme);
  } catch {
    // Without storage the theme lasts until the page closes.
  }
}

/** Applies `theme` via `data-theme` on `root` (`"system"` clears the attribute). */
export function applyTheme(
  theme: Theme,
  root: HTMLElement = document.documentElement,
): void {
  if (theme === "system") {
    delete root.dataset["theme"];
  } else {
    root.dataset["theme"] = theme;
  }
}

/**
 * The value of `data-f-office-theme` for `theme`: none for `"system"`, so that the colors follow
 * the page's `data-theme` and, without it, the system setting.
 */
export function themeAttribute(
  theme: Theme | undefined,
): "light" | "dark" | undefined {
  return theme === "system" ? undefined : theme;
}

/** Cycles to the next theme: system -> light -> dark -> system. */
export function nextTheme(theme: Theme): Theme {
  return THEMES[(THEMES.indexOf(theme) + 1) % THEMES.length] ?? "system";
}
