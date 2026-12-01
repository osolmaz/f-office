import {
  createContext,
  use,
  useCallback,
  useEffect,
  useEffectEvent,
  useMemo,
  useRef,
  useState,
  type DragEvent,
  type ReactNode,
  type RefObject,
} from "react";
import {
  canReadInstalledFonts,
  compatifontCdnSource,
  DEFAULT_COMPATIFONT_CDN,
  defineFOfficeDocsElement,
  fontFolder,
  installedFonts,
  installedSource,
  urlFontMode,
  type DocsEvents,
  type FOfficeDocsElement,
  type FontMode,
  type FontSource,
  type LocalFont,
  type OpenProgress,
} from "@f-office/docs";
import {
  available,
  docxFile,
  fixedValue,
  NARROW,
  printTarget,
  readZoom,
  setUrlTarget,
  setUrlValue,
  urlTarget,
  type CommandId,
  type MenuRequest,
  type View,
  type ViewerFiles,
} from "@f-office/docs/chrome";
import type { ChromeCalls, ChromeState, ShownDialog } from "./chrome.js";
import { browserSlots, KEEP_NOTES, Keeper, type Kept } from "./keep.js";
import { useCommandKeys } from "./page-keys.js";
import {
  applyTheme,
  DEFAULT_THEME_STORAGE_KEY,
  loadTheme,
  saveTheme,
  type Theme,
} from "./theme.js";
import { cn } from "./ui/utils.js";
import { PortalThemeContext } from "./ui/portal-theme.js";
import * as urlFile from "./url-file.js";

let defaultKeeper: Keeper | null = null;
function getDefaultKeeper(): Keeper {
  if (!defaultKeeper) {
    defaultKeeper = new Keeper(browserSlots());
  }
  return defaultKeeper;
}

type Shown = {
  selected: boolean;
  outline: boolean;
  zoom: string;
  zoomSteps: readonly number[];
  page: number;
  pageCount: number;
  layoutComplete: boolean;
  progress: OpenProgress | null;
};

const NOTHING_SHOWN: Shown = {
  selected: false,
  outline: false,
  zoom: "fixed:1",
  zoomSteps: [],
  page: 0,
  pageCount: 0,
  layoutComplete: true,
  progress: null,
};

function zoomValue(view: View): string {
  return view.zoom === "fixed" ? fixedValue(view.factor) : view.zoom;
}

function fontsNote(error: unknown): string {
  const why = error instanceof Error ? error.message : String(error);
  return `The installed fonts cannot be read (${why}), so the pages use the open fonts.`;
}

function downloadBlob(blob: Blob, name: string): void {
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  link.click();
  URL.revokeObjectURL(url);
}

function exportFilename(sourceName: string, extension: string): string {
  return `${sourceName.replace(/\.docx$/i, "")}.${extension}`;
}

function saveExported(
  work: Promise<Blob>,
  outName: string,
  onError: (why: string) => void,
): void {
  void work.then(
    (blob) => {
      downloadBlob(blob, outName);
    },
    (err: unknown) => {
      onError(err instanceof Error ? err.message : String(err));
    },
  );
}

export type DocsProviderProps = {
  children: ReactNode;
  /** Optional persistence keeper; pass `null` to disable browser storage. */
  keeper?: Keeper | null;
  /** Compatifont CDN base URL for open fonts (defaults to verified v0.1.2 CDN). */
  fontCdnUrl?: string;
  /** Local font folder URL override (used by dev/QA builds serving local fonts). */
  fontFolderUrl?: string | URL;
  /** Full custom font source override. */
  fontSource?: FontSource;
  /** Optional custom WASM/glue/dictionaries URLs for self-hosted builds. */
  moduleUrls?: Partial<ViewerFiles>;
  /** Controlled theme value; omit for uncontrolled theme state. */
  theme?: Theme;
  /** Controlled theme change handler. */
  onThemeChange?: (theme: Theme) => void;
  /** Whether to mirror `data-theme` on `document.documentElement` (default `true`). */
  applyDocumentTheme?: boolean;
  /** localStorage key when theme is uncontrolled (default `"f-office-viewer:theme"`). */
  themeStorageKey?: string;
  /** Whether to update `document.title` with the opened file name (default `false`). */
  syncDocumentTitle?: boolean;
  /** Whether to read `?file=`, `?target=`, and `?fonts=` from `window.location.search` (default `true`). */
  readUrlParams?: boolean;
  /** Optional initial `File` to open on mount. */
  initialFile?: File;
  /** Optional initial same-origin document URL to fetch and open on mount. */
  initialUrl?: string;
  className?: string;
};

/** Public context value returned by {@link useDocs}. */
export type DocsContextValue = {
  readonly state: ChromeState;
  readonly calls: ChromeCalls;
  readonly openFile: (file: File | undefined) => void;
  readonly elementRef: RefObject<FOfficeDocsElement | null>;
  readonly target: string;
  readonly setTarget: (id: string) => void;
  readonly dialog: ShownDialog | null;
  readonly closeDialog: () => void;
};

/** Internal wiring shared between {@link DocsProvider} and {@link DocsCanvas}. */
export type DocsInternalValue = {
  readonly file: Kept | null;
  readonly dragging: boolean;
  readonly generation: number;
  readonly menu: MenuRequest | null;
  readonly moduleUrls: Partial<ViewerFiles> | undefined;
  readonly attachElement: (element: FOfficeDocsElement | null) => () => void;
};

type DocsStore = {
  readonly publicValue: DocsContextValue;
  readonly internal: DocsInternalValue;
};

const DocsContext = createContext<DocsStore | null>(null);

function useDocsStore(): DocsStore {
  const store = use(DocsContext);
  if (!store) {
    throw new Error("useDocs must be used inside a <DocsProvider>");
  }
  return store;
}

/** Reads the current F-Office Docs state and commands inside a {@link DocsProvider}. */
export function useDocs(): DocsContextValue {
  return useDocsStore().publicValue;
}

/** @internal Internal state for {@link DocsCanvas}. */
export function useDocsInternal(): DocsInternalValue {
  return useDocsStore().internal;
}

/**
 * Composable React 19 provider owning document state, commands, keyboard shortcuts, drag-and-drop,
 * file picker, optional OPFS persistence, and theme state. Pair with {@link DocsHeader},
 * {@link DocsMenuBar}, {@link DocsCanvas}, and {@link DocsDialogs} — or build your own header.
 */
export function DocsProvider({
  children,
  keeper: keeperProp,
  fontCdnUrl = DEFAULT_COMPATIFONT_CDN,
  fontFolderUrl,
  fontSource: customFontSource,
  moduleUrls,
  theme: controlledTheme,
  onThemeChange,
  applyDocumentTheme = true,
  themeStorageKey = DEFAULT_THEME_STORAGE_KEY,
  syncDocumentTitle = false,
  readUrlParams = true,
  initialFile,
  initialUrl,
  className,
}: DocsProviderProps) {
  defineFOfficeDocsElement();
  const keeper = keeperProp === undefined ? getDefaultKeeper() : keeperProp;
  const picker = useRef<HTMLInputElement>(null);
  const elementRef = useRef<FOfficeDocsElement | null>(null);
  const openFileSeqRef = useRef(0);

  const [target, setTargetState] = useState(() =>
    readUrlParams ? urlTarget(window.location.search) : "word-win",
  );
  const [asked] = useState<urlFile.AskedFile | null>(() => {
    if (initialUrl) {
      return urlFile.askedFile(
        `?${urlFile.FILE_PARAMETER}=${encodeURIComponent(initialUrl)}`,
        window.location.href,
      );
    }
    return readUrlParams
      ? urlFile.askedFile(window.location.search, window.location.href)
      : null;
  });
  const [file, setFile] = useState<Kept | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const [generation, setGeneration] = useState(0);
  const [dragging, setDragging] = useState(false);
  const [dialog, setDialog] = useState<ShownDialog | null>(null);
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

  const [fonts, setFonts] = useState<FontMode>(() =>
    readUrlParams ? urlFontMode(window.location.search) : "open",
  );
  const [installed, setInstalled] = useState<readonly LocalFont[] | null>(null);
  const [shown, setShown] = useState<Shown>(NOTHING_SHOWN);
  const [menu, setMenu] = useState<MenuRequest | null>(null);

  const resolvedFontSource = useMemo<FontSource>(() => {
    if (customFontSource) {
      return customFontSource;
    }
    const fallback = fontFolderUrl
      ? fontFolder(
          typeof fontFolderUrl === "string"
            ? new URL(fontFolderUrl, document.baseURI)
            : fontFolderUrl,
          fonts === "installed" ? "installed" : "open",
        )
      : compatifontCdnSource(fontCdnUrl);
    return fonts === "installed" && installed
      ? installedSource(installed, fallback)
      : fallback;
  }, [customFontSource, fontFolderUrl, fontCdnUrl, fonts, installed]);

  const take = useCallback(
    ({ name, bytes }: urlFile.FetchedFile) => {
      setFile({ name, bytes, view: null });
      setNote(null);
      if (keeper) {
        void keeper.keep(name, bytes).then((result) => {
          setNote(KEEP_NOTES[result]);
        });
      }
    },
    [keeper],
  );

  const refuse = useCallback((why: string) => {
    setDialog({ problem: why });
  }, []);

  urlFile.useAskedFile(asked, take, refuse);

  useEffect(() => {
    if (!initialFile) return;
    let active = true;
    void initialFile.arrayBuffer().then((bytes) => {
      if (active) {
        take({ name: initialFile.name, bytes });
      }
    });
    return () => {
      active = false;
    };
  }, [initialFile, take]);

  useEffect(() => {
    if (!keeper) return;
    void keeper.load().then((kept) => {
      if (kept && asked?.kind !== "address" && !initialFile) {
        setFile((opened) => opened ?? kept);
        setNote((before) => before ?? KEEP_NOTES.kept);
      }
    });
    const flush = () => void keeper.flush();
    window.addEventListener("pagehide", flush);
    return () => {
      window.removeEventListener("pagehide", flush);
    };
  }, [keeper, asked, initialFile]);

  useEffect(() => {
    if (fonts !== "installed" || installed) {
      return;
    }
    installedFonts().then(setInstalled, (error: unknown) => {
      setFonts("open");
      setNote(fontsNote(error));
    });
  }, [fonts, installed]);

  const [mountId, setMountId] = useState(0);

  // Event listeners attached via useEffect + React 19 useEffectEvent.
  const onViewChange = useEffectEvent((event: Event) => {
    const view = (event as CustomEvent<DocsEvents["viewchange"]>).detail;
    keeper?.keepView(view);
    setShown((before) => ({ ...before, zoom: zoomValue(view) }));
  });
  const onOpenEvent = useEffectEvent((event: Event) => {
    const { pageCount, zoomSteps, complete } = (
      event as CustomEvent<DocsEvents["open"]>
    ).detail;
    const isComplete = complete ?? true;
    setShown((before) => ({
      ...before,
      pageCount,
      zoomSteps,
      page: 0,
      layoutComplete: isComplete,
      progress: isComplete ? null : before.progress,
    }));
  });
  const onPagesChange = useEffectEvent((event: Event) => {
    const { pageCount, complete } = (
      event as CustomEvent<DocsEvents["pageschange"]>
    ).detail;
    setShown((before) => ({
      ...before,
      pageCount,
      layoutComplete: complete,
      progress: complete ? null : before.progress,
    }));
  });
  const onProgressEvent = useEffectEvent((event: Event) => {
    const progress = (event as CustomEvent<DocsEvents["progress"]>).detail;
    setShown((before) => ({
      ...before,
      progress: progress.complete ? null : progress,
    }));
  });
  const onErrorEvent = useEffectEvent(() => {
    setShown((before) =>
      before.progress === null ? before : { ...before, progress: null },
    );
  });
  const onPageChange = useEffectEvent((event: Event) => {
    const { page } = (event as CustomEvent<DocsEvents["pagechange"]>).detail;
    setShown((before) => ({ ...before, page }));
  });
  const onOutlineChange = useEffectEvent((event: Event) => {
    const { open } = (event as CustomEvent<DocsEvents["outlinechange"]>).detail;
    setShown((before) => ({ ...before, outline: open }));
  });
  const onSelectionChange = useEffectEvent((event: Event) => {
    const { selected } = (event as CustomEvent<DocsEvents["selectionchange"]>)
      .detail;
    setShown((before) => ({ ...before, selected }));
  });
  const onMenuEvent = useEffectEvent((event: Event) => {
    event.preventDefault();
    setMenu((event as CustomEvent<DocsEvents["menu"]>).detail);
  });

  const attachElement = useCallback((node: FOfficeDocsElement | null) => {
    elementRef.current = node;
    setMountId((n) => n + 1);
    return () => {
      elementRef.current = null;
      setShown(NOTHING_SHOWN);
    };
  }, []);

  useEffect(() => {
    const el = elementRef.current;
    if (!el) return;
    el.addEventListener("viewchange", onViewChange);
    el.addEventListener("open", onOpenEvent);
    el.addEventListener("pageschange", onPagesChange);
    el.addEventListener("progress", onProgressEvent);
    el.addEventListener("error", onErrorEvent);
    el.addEventListener("pagechange", onPageChange);
    el.addEventListener("outlinechange", onOutlineChange);
    el.addEventListener("selectionchange", onSelectionChange);
    el.addEventListener("menu", onMenuEvent);
    return () => {
      el.removeEventListener("viewchange", onViewChange);
      el.removeEventListener("open", onOpenEvent);
      el.removeEventListener("pageschange", onPagesChange);
      el.removeEventListener("progress", onProgressEvent);
      el.removeEventListener("error", onErrorEvent);
      el.removeEventListener("pagechange", onPageChange);
      el.removeEventListener("outlinechange", onOutlineChange);
      el.removeEventListener("selectionchange", onSelectionChange);
      el.removeEventListener("menu", onMenuEvent);
    };
  }, [mountId]);

  useEffect(() => {
    const el = elementRef.current;
    if (!el || (fonts === "installed" && !installed)) {
      return;
    }
    el.target = target;
    el.fontSource = resolvedFontSource;
    if (!file) {
      return;
    }
    let cancelled = false;
    const { view } = file;
    void el.open(file.bytes, file.name).then(
      () => {
        if (cancelled) {
          return;
        }
        if (view) {
          el.showView(view);
        } else if (el.clientWidth < NARROW) {
          el.setZoom("fit-width");
        }
      },
      () => undefined,
    );
    return () => {
      cancelled = true;
    };
  }, [mountId, target, file, generation, fonts, installed, resolvedFontSource]);

  useEffect(() => {
    if (!syncDocumentTitle) return;
    document.title = file ? `${file.name} — F-Office Docs` : "F-Office Docs";
  }, [file, syncDocumentTitle]);

  const openFile = useCallback(
    (picked: File | undefined) => {
      if (!picked) {
        return;
      }
      const seq = ++openFileSeqRef.current;
      void picked.arrayBuffer().then((bytes) => {
        if (seq !== openFileSeqRef.current) {
          return;
        }
        if (readUrlParams) {
          urlFile.dropFileParameter();
        }
        take({ name: picked.name, bytes });
      });
    },
    [readUrlParams, take],
  );

  const run = useCallback(
    (id: CommandId) => {
      const element = elementRef.current;
      switch (id) {
        case "open":
          picker.current?.click();
          return;
        case "print":
          if (element) {
            const targetPrint = printTarget();
            element.pdf().then(targetPrint.print, targetPrint.cancel);
          }
          return;
        case "download":
        case "export-docx":
          if (file) {
            downloadBlob(new Blob([file.bytes]), file.name);
          }
          return;
        case "export-pdf":
          if (element && file) {
            saveExported(
              element.exportPdf(),
              exportFilename(file.name, "pdf"),
              (problem) => {
                setDialog({ problem });
              },
            );
          }
          return;
        case "export-text":
          if (element && file) {
            saveExported(
              element.exportText(),
              exportFilename(file.name, "txt"),
              (problem) => {
                setDialog({ problem });
              },
            );
          }
          return;
        case "export-markdown":
          if (element && file) {
            saveExported(
              element.exportMarkdown(),
              exportFilename(file.name, "md"),
              (problem) => {
                setDialog({ problem });
              },
            );
          }
          return;
        case "close":
          if (readUrlParams) {
            urlFile.dropFileParameter();
          }
          void keeper?.forget();
          setFile(null);
          setNote(null);
          setGeneration((count) => count + 1);
          return;
        case "copy":
          element?.copyText(null);
          return;
        case "select-all":
          element?.selectAll();
          return;
        case "find":
          element?.find();
          return;
        case "zoom-in":
          element?.zoomStep(true);
          return;
        case "zoom-out":
          element?.zoomStep(false);
          return;
        case "actual-size":
          element?.setZoom("fixed", 1);
          return;
        case "advanced":
          setDialog("advanced");
          return;
        case "shortcuts":
          setDialog("shortcuts");
          return;
        case "about":
          setDialog("about");
          return;
        default:
          return;
      }
    },
    [file, keeper, readUrlParams],
  );

  const takes = (id: CommandId) => available(id, file !== null, shown.selected);
  useCommandKeys({ takes, run }, elementRef);

  const setTarget = useCallback(
    (id: string) => {
      setTargetState(id);
      if (readUrlParams) {
        setUrlTarget(id);
      }
    },
    [readUrlParams],
  );

  const closeDialog = useCallback(() => {
    setDialog(null);
  }, []);

  const calls = useMemo<ChromeCalls>(
    () => ({
      run,
      setOutline: (outline) => {
        if (elementRef.current) {
          elementRef.current.outlineOpen = outline;
        }
      },
      setZoom: (value) => {
        const { zoom, factor } = readZoom(value);
        elementRef.current?.setZoom(zoom, factor);
      },
      setTheme,
      setFonts: (mode) => {
        if (mode === "open") {
          if (readUrlParams) {
            setUrlValue("fonts", mode);
          }
          setFonts(mode);
          return;
        }
        installedFonts().then(
          (list) => {
            if (readUrlParams) {
              setUrlValue("fonts", mode);
            }
            setInstalled(list);
            setFonts(mode);
          },
          (error: unknown) => {
            setNote(fontsNote(error));
          },
        );
      },
      focusPages: () => {
        elementRef.current?.focus();
      },
    }),
    [run, setTheme, readUrlParams],
  );

  const state = useMemo<ChromeState>(
    () => ({
      ...shown,
      name: file?.name ?? null,
      note,
      theme,
      fonts,
      installedFonts: canReadInstalledFonts(),
    }),
    [shown, file, note, theme, fonts],
  );

  const store = useMemo<DocsStore>(
    () => ({
      publicValue: {
        state,
        calls,
        openFile,
        elementRef,
        target,
        setTarget,
        dialog,
        closeDialog,
      },
      internal: {
        file,
        dragging,
        generation,
        menu,
        moduleUrls,
        attachElement,
      },
    }),
    [
      state,
      calls,
      openFile,
      target,
      setTarget,
      dialog,
      closeDialog,
      file,
      dragging,
      generation,
      menu,
      moduleUrls,
      attachElement,
    ],
  );

  const drop = (event: DragEvent) => {
    event.preventDefault();
    setDragging(false);
    openFile(docxFile(event.dataTransfer.files));
  };

  return (
    <DocsContext value={store}>
      <PortalThemeContext value={theme}>
        <div
          data-f-office-theme={theme}
          className={cn(
            "f-office-docs-root flex h-full min-h-0 flex-col bg-background text-foreground",
            className,
          )}
          onDragOver={(event) => {
            event.preventDefault();
            setDragging(true);
          }}
          onDragLeave={() => {
            setDragging(false);
          }}
          onDrop={drop}
        >
          {children}
          <input
            ref={picker}
            className="hidden"
            type="file"
            accept=".docx"
            aria-label="DOCX file"
            onChange={(event) => {
              openFile(docxFile(event.target.files));
              event.target.value = "";
            }}
          />
        </div>
      </PortalThemeContext>
    </DocsContext>
  );
}
