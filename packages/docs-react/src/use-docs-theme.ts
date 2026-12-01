import { useCallback, useEffect, useState } from "react";
import {
  applyTheme,
  DEFAULT_THEME_STORAGE_KEY,
  loadTheme,
  saveTheme,
  type Theme,
} from "./theme.js";

export type UseDocsThemeOptions = {
  controlledTheme?: Theme;
  onThemeChange?: (theme: Theme) => void;
  applyDocumentTheme?: boolean;
  themeStorageKey?: string;
};

/** Controlled/uncontrolled theme state with optional localStorage and document syncing. */
export function useDocsTheme({
  controlledTheme,
  onThemeChange,
  applyDocumentTheme = true,
  themeStorageKey = DEFAULT_THEME_STORAGE_KEY,
}: UseDocsThemeOptions): readonly [Theme, (chosen: Theme) => void] {
  const [uncontrolledTheme, setUncontrolledTheme] = useState<Theme>(() =>
    loadTheme(undefined, themeStorageKey),
  );
  const theme = controlledTheme ?? uncontrolledTheme;

  const setTheme = useCallback(
    (chosen: Theme) => {
      if (controlledTheme === undefined) {
        saveTheme(chosen, undefined, themeStorageKey);
        setUncontrolledTheme(chosen);
      }
      onThemeChange?.(chosen);
    },
    [controlledTheme, onThemeChange, themeStorageKey],
  );

  useEffect(() => {
    if (applyDocumentTheme) {
      applyTheme(theme);
    }
  }, [theme, applyDocumentTheme]);

  return [theme, setTheme] as const;
}
