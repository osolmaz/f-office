import {
  CircleAlertIcon,
  CornerDownLeftIcon,
  SearchIcon,
  TriangleAlertIcon,
  UnplugIcon,
  XIcon,
} from "lucide-react";
import { useEffect, useId, useMemo, useRef, useState, type ReactNode, type RefObject } from "react";
import type { AgentState, FolderState, RecentEntry, ServerMeta } from "../store/types.js";
import { formatAge, formatClientName } from "../utils/disambiguate.js";
import { isApplePlatform, lastSegment, modKey } from "../utils/format.js";
import { quickOpenItems, type QuickOpenItem } from "../utils/quick-open.js";
import type { ToastAction, ToastItem } from "../utils/toasts.js";
import { DocsMark, DocsWordmark } from "@f-office/docs-react/http";
import { useDelayedFlag, useDialogFocus } from "./hooks.js";
import {
  CommandLine,
  cx,
  FOCUS_RING_INSET,
  Highlighted,
  Kbd,
  QUIET_BUTTON,
  ROUND_BUTTON_2XS,
  ROUND_BUTTON_XS,
  SECTION_HEAD,
} from "./ui.js";

const APPLE = typeof navigator !== "undefined" && isApplePlatform(navigator.userAgent);

function Section({
  title,
  aside,
  children,
}: {
  readonly title: string;
  readonly aside?: ReactNode;
  readonly children: ReactNode;
}) {
  return (
    <section aria-label={title} className="rounded-xl border border-border bg-card p-4">
      <div className="mb-3 flex items-center justify-between gap-3">
        <h2 className={SECTION_HEAD}>{title}</h2>
        {aside}
      </div>
      {children}
    </section>
  );
}

function AgentStatus({ agents }: { readonly agents: readonly AgentState[] }) {
  if (agents.length === 0) {
    return <span className="text-xs text-muted-foreground">No agent connected</span>;
  }
  const first = formatClientName(agents[0]?.client_name);
  const text = agents.length === 1 ? `${first} is connected` : `${first} and ${String(agents.length - 1)} more are connected`;
  return (
    <span className="inline-flex min-w-0 items-center gap-1.5 text-xs text-foreground">
      <span aria-hidden="true" className="size-2 shrink-0 rounded-full bg-fidelity-exact-fg" />
      <span className="truncate">{text}</span>
    </span>
  );
}

/** How an agent reaches this server: a command that finds it, or its URL. */
function ConnectRows({ server }: { readonly server: ServerMeta | null }) {
  return (
    <div className="space-y-3">
      <div className="space-y-1.5">
        <p className="text-xs text-muted-foreground">Agents that start a command find this server by themselves:</p>
        <CommandLine command="foffice mcp" />
        <CommandLine command="claude mcp add foffice -- foffice mcp" />
      </div>
      {server?.mcp_url ? (
        <div className="space-y-1.5">
          <p className="text-xs text-muted-foreground">Agents that take a URL use Streamable HTTP:</p>
          <CommandLine command={server.mcp_url} />
        </div>
      ) : null}
      {server?.discovery_label ? (
        <p className="text-xs text-muted-foreground">
          The bearer token stays in <code className="font-mono text-foreground">{server.discovery_label}</code>; this
          page never sees it.
        </p>
      ) : null}
    </div>
  );
}

/** The start view with no open document: the wordmark, quick open, and how to open files and connect agents. */
export function WelcomeView({
  server,
  agents,
  recent,
  onOpenRecent,
  onQuickOpen,
}: {
  readonly server: ServerMeta | null;
  readonly agents: readonly AgentState[];
  readonly recent: readonly RecentEntry[];
  readonly onOpenRecent: (docId: string) => void;
  readonly onQuickOpen: () => void;
}) {
  return (
    <div className="flex h-full min-h-0 flex-1 flex-col items-center overflow-auto p-6">
      <div className="my-auto flex w-full max-w-xl flex-col items-center gap-8 py-6">
        <DocsWordmark className="h-10 w-auto sm:h-14" />

        <div className="w-full space-y-3">
          <div className="overflow-hidden rounded-xl border border-border bg-card">
            <button
              type="button"
              onClick={onQuickOpen}
              className={cx(
                "flex h-11 w-full items-center gap-3 px-4 text-left text-sm text-muted-foreground transition-colors hover:bg-accent",
                FOCUS_RING_INSET,
              )}
            >
              <SearchIcon className="size-4 shrink-0" aria-hidden="true" />
              <span className="min-w-0 flex-1 truncate">Search your folders and recent files</span>
              <Kbd>{modKey("O", APPLE)}</Kbd>
            </button>
            {recent.length > 0 ? (
              <ul className="border-t border-border p-1.5">
                {recent.slice(0, 5).map((entry) => (
                  <li key={entry.doc_id}>
                    <button
                      type="button"
                      onClick={() => onOpenRecent(entry.doc_id)}
                      title={`${entry.dir_label}/${entry.name}`}
                      className={cx(
                        "flex h-9 w-full items-center gap-3 rounded-lg px-2.5 text-left text-sm transition-colors hover:bg-accent",
                        FOCUS_RING_INSET,
                      )}
                    >
                      <span className="min-w-0 flex-1 truncate text-foreground">{entry.name}</span>
                      <span className="max-w-[40%] shrink-0 truncate text-xs text-muted-foreground">
                        {entry.dir_label}
                      </span>
                      <span className="w-6 shrink-0 text-right text-xs tabular-nums text-muted-foreground">
                        {formatAge(entry.last_opened_at)}
                      </span>
                    </button>
                  </li>
                ))}
              </ul>
            ) : null}
          </div>

          <Section title="Open from a terminal">
            <div className="space-y-2">
              <CommandLine command="foffice open report.docx" note="opens the file" />
              <CommandLine command="foffice open ~/Documents/q4" note="adds the folder" />
            </div>
          </Section>

          <Section title="Connect an agent" aside={<AgentStatus agents={agents} />}>
            <ConnectRows server={server} />
          </Section>
        </div>
      </div>
    </div>
  );
}

/** The quiet start before the first snapshot: the mark and a thin progress line. */
export function BootView() {
  const slow = useDelayedFlag(true, 3000);
  return (
    <div className="flex flex-1 flex-col items-center justify-center gap-5 animate-fade-in">
      <DocsMark className="size-12" />
      <div
        role="progressbar"
        aria-label="Connecting to foffice"
        className="h-0.5 w-40 overflow-hidden rounded-full bg-border"
      >
        <div className="h-full w-1/3 rounded-full bg-foreground/40 animate-indeterminate" />
      </div>
      <p className={cx("h-5 text-sm text-muted-foreground transition-opacity duration-300", slow ? "opacity-100" : "opacity-0")}>
        Connecting to foffice…
      </p>
    </div>
  );
}

function ModalFrame({
  open,
  label,
  onClose,
  placement,
  className,
  initialFocusRef,
  children,
}: {
  readonly open: boolean;
  readonly label: string;
  readonly onClose: () => void;
  readonly placement: "top" | "center";
  readonly className?: string;
  readonly initialFocusRef?: RefObject<HTMLElement | null>;
  readonly children: ReactNode;
}) {
  const panelRef = useRef<HTMLDivElement | null>(null);
  useDialogFocus(open, panelRef, initialFocusRef);
  if (!open) {
    return null;
  }
  return (
    <div
      className={cx(
        "fixed inset-0 z-50 flex justify-center bg-black/40 p-4 animate-fade-in",
        placement === "top" ? "items-start pt-[15vh]" : "items-center",
      )}
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) {
          onClose();
        }
      }}
    >
      <div
        ref={panelRef}
        role="dialog"
        aria-modal="true"
        aria-label={label}
        onKeyDown={(event) => {
          if (event.key === "Escape") {
            event.preventDefault();
            event.stopPropagation();
            onClose();
          }
        }}
        className={cx(
          "relative w-full overflow-hidden rounded-xl border border-border bg-popover text-popover-foreground shadow-xl animate-rise-in",
          className,
        )}
      >
        {children}
      </div>
    </div>
  );
}

/** Quick open: files of the mounted folders, recent files and typed paths, by the keyboard. */
export function QuickOpenDialog({
  open,
  folders,
  recent,
  onClose,
  onOpenDocId,
  onOpenPath,
}: {
  readonly open: boolean;
  readonly folders: Readonly<Record<string, FolderState>>;
  readonly recent: readonly RecentEntry[];
  readonly onClose: () => void;
  readonly onOpenDocId: (docId: string, focus: boolean) => void;
  readonly onOpenPath: (path: string) => Promise<void>;
}) {
  const [query, setQuery] = useState("");
  const [active, setActive] = useState(0);
  const [error, setError] = useState<string | null>(null);
  const inputRef = useRef<HTMLInputElement | null>(null);
  const listRef = useRef<HTMLUListElement | null>(null);
  const listId = useId();

  useEffect(() => {
    if (open) {
      setQuery("");
      setActive(0);
      setError(null);
    }
  }, [open]);

  const items = useMemo(
    () =>
      quickOpenItems(query, {
        folders: Object.values(folders).map((folder) => ({ name: folder.name, files: Object.values(folder.files) })),
        recent,
      }),
    [query, folders, recent],
  );
  const activeIndex = items.length === 0 ? -1 : Math.min(active, items.length - 1);
  const activeItem = activeIndex >= 0 ? items[activeIndex] : undefined;

  useEffect(() => {
    if (activeIndex >= 0) {
      listRef.current
        ?.querySelector<HTMLElement>(`[data-index="${String(activeIndex)}"]`)
        ?.scrollIntoView?.({ block: "nearest" });
    }
  }, [activeIndex]);

  const choose = async (item: QuickOpenItem | undefined, focus: boolean) => {
    if (!item) {
      return;
    }
    if (item.kind === "path") {
      setError(null);
      try {
        await onOpenPath(item.title);
        onClose();
      } catch (cause) {
        setError(cause instanceof Error ? cause.message : "The path could not be opened.");
      }
      return;
    }
    onOpenDocId(item.id, focus);
    onClose();
  };

  const groupTitle = (item: QuickOpenItem) =>
    item.kind === "path" ? "Open" : item.kind === "recent" ? "Recent" : "Folders";

  return (
    <ModalFrame
      open={open}
      label="Quick open"
      onClose={onClose}
      placement="top"
      className="max-w-xl"
      initialFocusRef={inputRef}
    >
      <div className="flex items-center gap-3 border-b border-border px-4">
        <SearchIcon className="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
        <input
          ref={inputRef}
          type="text"
          role="combobox"
          aria-expanded={items.length > 0}
          aria-controls={listId}
          aria-activedescendant={activeItem ? `${listId}-${String(activeIndex)}` : undefined}
          aria-autocomplete="list"
          value={query}
          onChange={(event) => {
            setQuery(event.target.value);
            setActive(0);
            setError(null);
          }}
          onKeyDown={(event) => {
            if (event.key === "ArrowDown") {
              event.preventDefault();
              setActive(items.length === 0 ? 0 : (activeIndex + 1) % items.length);
            } else if (event.key === "ArrowUp") {
              event.preventDefault();
              setActive(items.length === 0 ? 0 : (activeIndex - 1 + items.length) % items.length);
            } else if (event.key === "Enter") {
              event.preventDefault();
              void choose(activeItem, !(event.ctrlKey || event.metaKey));
            }
          }}
          placeholder="Open a file or type a path"
          spellCheck={false}
          autoComplete="off"
          className="h-12 min-w-0 flex-1 bg-transparent text-base text-foreground placeholder:text-muted-foreground focus:outline-none"
        />
        <Kbd className="max-sm:hidden">Esc</Kbd>
      </div>

      {error ? (
        <div role="alert" className="mx-2 mt-2 rounded-lg bg-fidelity-degraded-bg px-3 py-2 text-xs text-fidelity-degraded-fg">
          {error}
        </div>
      ) : null}

      <ul ref={listRef} id={listId} role="listbox" aria-label="Files" className="max-h-80 overflow-y-auto p-1.5">
        {items.length === 0 ? (
          <li role="none" className="px-3 py-6 text-center text-sm text-muted-foreground">
            {query.trim() ? "No file matches. Type a path to open a file that no folder holds." : "No folders or recent files yet."}
          </li>
        ) : (
          items.map((item, index) => {
            const previous = items[index - 1];
            const showGroup = previous === undefined || groupTitle(previous) !== groupTitle(item);
            const selected = index === activeIndex;
            return (
              <li key={`${item.kind}:${item.id}`} role="none">
                {showGroup ? (
                  <div
                    aria-hidden="true"
                    className={cx(
                      "px-3 pb-1 text-[11px] font-medium tracking-wide text-muted-foreground uppercase",
                      index > 0 ? "pt-3" : "pt-1",
                    )}
                  >
                    {groupTitle(item)}
                  </div>
                ) : null}
                <div
                  id={`${listId}-${String(index)}`}
                  role="option"
                  aria-selected={selected}
                  data-index={index}
                  onMouseMove={() => {
                    if (!selected) {
                      setActive(index);
                    }
                  }}
                  onClick={(event) => void choose(item, !(event.ctrlKey || event.metaKey))}
                  className={cx(
                    "flex h-9 cursor-pointer items-center gap-3 rounded-lg px-3 text-sm",
                    selected ? "bg-accent text-foreground" : "text-popover-foreground",
                  )}
                >
                  {item.kind === "path" ? (
                    <span className="min-w-0 flex-1 truncate">
                      Open <span className="font-mono text-xs">{item.title}</span>
                    </span>
                  ) : (
                    <>
                      <span className="min-w-0 shrink truncate">
                        <Highlighted text={item.title} indices={item.titleMatch} />
                      </span>
                      <span className="min-w-0 flex-1 truncate text-xs text-muted-foreground">
                        {item.kind === "recent" ? lastSegment(item.sub) : item.sub}
                      </span>
                    </>
                  )}
                  <CornerDownLeftIcon
                    aria-hidden="true"
                    className={cx("size-3.5 shrink-0 text-muted-foreground", selected ? "opacity-100" : "opacity-0")}
                  />
                </div>
              </li>
            );
          })
        )}
      </ul>

      <div className="flex items-center gap-4 border-t border-border px-4 py-2 text-[11px] text-muted-foreground max-sm:hidden">
        <span>
          <Kbd>↑</Kbd> <Kbd>↓</Kbd> move
        </span>
        <span>
          <Kbd>Enter</Kbd> open
        </span>
        <span>
          <Kbd>{modKey("Enter", APPLE)}</Kbd> open in the background
        </span>
      </div>
    </ModalFrame>
  );
}

/** How to connect an agent to this server. */
export function ConnectDialog({
  open,
  server,
  agents,
  onClose,
}: {
  readonly open: boolean;
  readonly server: ServerMeta | null;
  readonly agents: readonly AgentState[];
  readonly onClose: () => void;
}) {
  return (
    <ModalFrame open={open} label="Connect an agent" onClose={onClose} placement="center" className="max-w-lg">
      <div className="grid gap-4 p-6">
        <div className="pr-8">
          <h2 className="text-lg font-medium text-foreground">Connect an agent</h2>
          <p className="mt-1 text-sm text-muted-foreground">
            Agents read and edit the open files through this server, and you see their edits here as they land.
          </p>
        </div>
        <AgentStatus agents={agents} />
        <ConnectRows server={server} />
        {server ? (
          <p className="text-[11px] text-muted-foreground">
            foffice {server.version} · session {server.session}
          </p>
        ) : null}
      </div>
      <button type="button" onClick={onClose} aria-label="Close" className={cx(ROUND_BUTTON_XS, "absolute right-3 top-3")}>
        <XIcon className="size-4" aria-hidden="true" />
      </button>
    </ModalFrame>
  );
}

/** The banner under the tab bar after the server stopped answering for a while. */
export function ConnectionBanner({ show, onRetry }: { readonly show: boolean; readonly onRetry: () => void }) {
  if (!show) {
    return null;
  }
  return (
    <div
      role="status"
      className="flex h-9 shrink-0 items-center gap-2 border-b border-border bg-muted px-4 text-sm text-muted-foreground animate-fade-in"
    >
      <UnplugIcon className="size-4 shrink-0" aria-hidden="true" />
      <span className="min-w-0 flex-1 truncate">foffice serve is not answering. The pages show the last version.</span>
      <button type="button" onClick={onRetry} className={cx(QUIET_BUTTON, "bg-card")}>
        Try now
      </button>
    </div>
  );
}

/** The card that replaces the canvas when the page lost its session with the server. */
export function LinkLostOverlay() {
  return (
    <div className="flex flex-1 items-center justify-center p-6">
      <div className="w-full max-w-md space-y-4 rounded-xl border border-border bg-card p-6 text-center animate-rise-in">
        <DocsMark className="mx-auto block size-12" />
        <div>
          <h2 className="text-lg text-foreground">This page lost its link to foffice</h2>
          <p className="mt-1 text-sm text-muted-foreground">
            Run foffice link (or foffice open) in a terminal to pair this browser.
          </p>
        </div>
        <CommandLine command="foffice link" />
      </div>
    </div>
  );
}

const ACTION_WORDS: Readonly<Record<ToastAction, string>> = {
  undo: "Undo",
  redo: "Redo",
  compare: "Compare",
};

/**
 * The toasts at the bottom right, newest at the bottom, at most three. They pause while the
 * pointer or the focus is on them.
 */
export function ToastViewport({
  toasts,
  onDismiss,
  onAction,
  onPauseChange,
}: {
  readonly toasts: readonly ToastItem[];
  readonly onDismiss: (id: string) => void;
  readonly onAction: (toast: ToastItem, action: ToastAction) => void;
  readonly onPauseChange: (paused: boolean) => void;
}) {
  const hovered = useRef(false);
  const focused = useRef(false);
  const update = () => onPauseChange(hovered.current || focused.current);

  useEffect(() => {
    if (toasts.length === 0 && (hovered.current || focused.current)) {
      hovered.current = false;
      focused.current = false;
      onPauseChange(false);
    }
  }, [toasts.length, onPauseChange]);

  if (toasts.length === 0) {
    return null;
  }
  return (
    <section
      aria-label="Notifications"
      onMouseEnter={() => {
        hovered.current = true;
        update();
      }}
      onMouseLeave={() => {
        hovered.current = false;
        update();
      }}
      onFocus={() => {
        focused.current = true;
        update();
      }}
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget as Node | null)) {
          focused.current = false;
          update();
        }
      }}
      className="fixed bottom-14 right-4 z-50 flex w-[min(24rem,calc(100vw-2rem))] flex-col gap-2"
    >
      {toasts.map((toast) => (
        <div
          key={toast.id}
          data-testid="toast-item"
          data-level={toast.level}
          role={toast.level === "error" ? "alert" : "status"}
          className="flex items-start gap-3 rounded-xl border border-border bg-popover py-3 pl-4 pr-2 text-sm text-popover-foreground shadow-lg animate-rise-in"
        >
          {toast.level === "warning" ? (
            <TriangleAlertIcon className="mt-0.5 size-4 shrink-0 text-fidelity-approx-fg" aria-hidden="true" />
          ) : toast.level === "error" ? (
            <CircleAlertIcon className="mt-0.5 size-4 shrink-0 text-fidelity-degraded-fg" aria-hidden="true" />
          ) : null}
          <div className="min-w-0 flex-1 py-0.5">
            <p key={toast.count} className="break-words leading-5 text-foreground animate-fade-in">
              {toast.title}
            </p>
            {toast.meta ? <p className="mt-0.5 truncate text-xs text-muted-foreground">{toast.meta}</p> : null}
          </div>
          <div className="flex shrink-0 items-center gap-1">
            {toast.docId
              ? toast.actions.map((action) => (
                  <button
                    key={action}
                    type="button"
                    onClick={() => {
                      onAction(toast, action);
                      onDismiss(toast.id);
                    }}
                    className={QUIET_BUTTON}
                  >
                    {ACTION_WORDS[action]}
                  </button>
                ))
              : null}
            <button
              type="button"
              onClick={() => onDismiss(toast.id)}
              aria-label="Dismiss"
              title="Dismiss"
              className={ROUND_BUTTON_2XS}
            >
              <XIcon className="size-3.5" aria-hidden="true" />
            </button>
          </div>
        </div>
      ))}
    </section>
  );
}
