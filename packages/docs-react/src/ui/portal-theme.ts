import { createContext, use } from "react";
import type { Theme } from "../theme.js";

/** Theme forwarded from `DocsProvider` to Radix portals mounted outside `.f-office-docs-root`. */
export const PortalThemeContext = createContext<Theme | undefined>(undefined);

/** Reads the active provider theme for portal elements (`undefined` outside `DocsProvider`). */
export function usePortalTheme(): Theme | undefined {
  return use(PortalThemeContext);
}
