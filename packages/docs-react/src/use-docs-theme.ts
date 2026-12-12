import { useCallback, useEffect, useState } from "react";
import { useBrowserValue } from "./browser-value.js";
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

/**
 * Controlled/uncontrolled theme state with optional localStorage and document syncing.
 *
 * The kept theme is read after the first render: a render on a server, and the render that
 * hydrates its HTML, show `"system"`, and leave the page's `data-theme` as the page set it.
 */
export function useDocsTheme({
  controlledTheme,
  onThemeChange,
  applyDocumentTheme = true,
  themeStorageKey = DEFAULT_THEME_STORAGE_KEY,
}: UseDocsThemeOptions): readonly [Theme, (chosen: Theme) => void] {
  const kept = useBrowserValue<Theme | null>(
    () => loadTheme(undefined, themeStorageKey),
    null,
  );
  // A theme chosen here lasts until the page closes, also when the storage refuses it.
  const [chosen, setChosen] = useState<Theme | null>(null);
  const known = controlledTheme ?? chosen ?? kept;

  const setTheme = useCallback(
    (next: Theme) => {
      if (controlledTheme === undefined) {
        saveTheme(next, undefined, themeStorageKey);
        setChosen(next);
      }
      onThemeChange?.(next);
    },
    [controlledTheme, onThemeChange, themeStorageKey],
  );

  useEffect(() => {
    if (applyDocumentTheme && known !== null) {
      applyTheme(known);
    }
  }, [known, applyDocumentTheme]);

  return [known ?? "system", setTheme] as const;
}
