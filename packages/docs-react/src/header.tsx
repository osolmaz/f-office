import { ListIcon, MonitorIcon, MoonIcon, SunIcon } from "lucide-react";
import mark from "./assets/mark.svg";
import { zoomOptions } from "./chrome.js";
import { useDocs } from "./docs-provider.js";
import { DocsFidelityPill } from "./fidelity.js";
import { DocsMenuBar } from "./menus.js";
import { nextTheme, THEME_NAMES, type Theme } from "./theme.js";
import { cn } from "./ui/utils.js";

const THEME_ICONS: Record<Theme, typeof SunIcon> = {
  system: MonitorIcon,
  light: SunIcon,
  dark: MoonIcon,
};

/** The F-Office square mark icon, bundled cleanly inside `@f-office/docs-react`. */
export function DocsMark({
  className,
  alt = "",
}: {
  className?: string;
  alt?: string;
}) {
  return <img src={mark} alt={alt} className={cn("size-10 p-1", className)} />;
}

/** Mobile outline toggle button shown when a document is open and the outline panel is closed. */
export function DocsOutlineButton({ className }: { className?: string }) {
  const { state, calls } = useDocs();
  if (state.name === null || state.outline) {
    return null;
  }
  return (
    <button
      type="button"
      className={cn(
        "grid size-10 shrink-0 place-items-center rounded-full text-muted-foreground hover:bg-accent focus-visible:outline-2 focus-visible:outline-ring sm:hidden",
        className,
      )}
      aria-label="Show outline"
      title="Show outline"
      onClick={() => {
        calls.setOutline(true);
      }}
    >
      <ListIcon className="size-5" />
    </button>
  );
}

/** Document title heading + {@link DocsFidelityPill} + {@link DocsMenuBar}, bound to {@link useDocs}. */
export function DocsTitle({
  fallback = "F-Office Docs",
  className,
}: {
  fallback?: string;
  className?: string;
}) {
  const { state } = useDocs();
  return (
    <div className={cn("min-w-0 flex-1", className)}>
      <div className="flex min-w-0 items-center gap-2">
        <h1 className="truncate text-lg leading-6">{state.name ?? fallback}</h1>
        <DocsFidelityPill />
      </div>
      <DocsMenuBar />
    </div>
  );
}

/** Compact page indicator and zoom dropdown shown at medium+ viewports when a document is open. */
export function DocsPageControls({ className }: { className?: string }) {
  const { state, calls } = useDocs();
  if (state.name === null) {
    return null;
  }
  return (
    <div
      className={cn(
        "hidden shrink-0 items-center gap-3 text-sm text-muted-foreground md:flex",
        className,
      )}
    >
      <span>
        Page {state.page + 1} of {state.pageCount}
        {state.layoutComplete ? "" : "…"}
      </span>
      <select
        aria-label="Zoom"
        className="h-8 rounded-md border border-border bg-transparent px-2 text-foreground"
        value={state.zoom}
        onChange={(event) => {
          calls.setZoom(event.target.value);
        }}
      >
        {zoomOptions(state.zoomSteps, state.zoom).map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>
    </div>
  );
}

/** Cycles between System, Light, and Dark theme via {@link useDocs}. */
export function DocsThemeButton({ className }: { className?: string }) {
  const { state, calls } = useDocs();
  const Icon = THEME_ICONS[state.theme];
  const label = `Theme: ${THEME_NAMES[state.theme]}`;
  return (
    <button
      type="button"
      className={cn(
        "grid size-10 shrink-0 place-items-center rounded-full text-muted-foreground hover:bg-accent focus-visible:outline-2 focus-visible:outline-ring",
        className,
      )}
      aria-label={label}
      title={label}
      onClick={() => {
        calls.setTheme(nextTheme(state.theme));
      }}
    >
      <Icon className="size-5" />
    </button>
  );
}

/** Primary button triggering the local DOCX file picker via {@link useDocs}. */
export function DocsOpenButton({ className }: { className?: string }) {
  const { calls } = useDocs();
  return (
    <button
      type="button"
      className={cn(
        "h-10 shrink-0 rounded-full bg-primary px-4 text-sm font-medium text-primary-foreground hover:opacity-90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring sm:px-5",
        className,
      )}
      aria-label="Open a DOCX file"
      onClick={() => {
        calls.run("open");
      }}
    >
      <span className="hidden sm:inline">Open a DOCX file</span>
      <span className="sm:hidden">Open</span>
    </button>
  );
}

/**
 * Default Google Docs-style header assembled from the composable primitives.
 * Hosts wanting custom navigation or branding can render their own `<header>` inside
 * {@link DocsProvider} using {@link DocsOutlineButton}, {@link DocsTitle}, {@link DocsPageControls},
 * {@link DocsThemeButton}, and {@link DocsOpenButton}.
 */
export function DocsHeader({ className }: { className?: string }) {
  return (
    <header
      className={cn(
        "flex h-16 shrink-0 items-center gap-2 px-3 sm:gap-3 sm:px-4",
        className,
      )}
    >
      <DocsMark className="shrink-0" />
      <DocsOutlineButton />
      <DocsTitle />
      <DocsPageControls />
      <DocsThemeButton />
      <DocsOpenButton />
    </header>
  );
}
