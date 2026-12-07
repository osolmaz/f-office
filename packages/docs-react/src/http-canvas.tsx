import type {
  BackendLineBox,
  BackendPageSize,
  BackendPageWords,
  BackendSearchHit,
  DocumentBackend,
} from "@f-office/docs/backend";
import type { HighlightItem } from "@f-office/docs";
import {
  CheckIcon,
  ChevronDownIcon,
  ChevronUpIcon,
  CopyIcon,
  CrosshairIcon,
  FileWarningIcon,
  MessageSquarePlusIcon,
  RefreshCwIcon,
  SearchIcon,
  XIcon,
} from "lucide-react";
import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type MouseEvent,
  type SyntheticEvent,
} from "react";
import {
  centeredScrollTop,
  edgeHintArrow,
  edgeHintFor,
  edgeHintLabel,
  edgeHintText,
  type EdgeHint,
  type EditSpan,
} from "./edge-hint.js";
import { PageHud, ZoomHud } from "./page-zoom-hud.js";
import {
  extractSelectionFromDom,
  lineCopySeparator,
  measureLineScaleX,
  textLayerFontSizePx,
} from "./text-layer.js";
import { cn } from "./ui/utils.js";
import { useAnchoredZoom, useDebouncedDpi } from "./zoom-anchor.js";

const CSS_PX_PER_PT = 96 / 72;
const EDGE_HINT_MS = 8_000;
const PENDING_SELECTION_MS = 2_500;
const NOTE_LIMIT = 2_000;

const FOCUS_RING =
  "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring";
const ROUND_2XS = cn(
  "inline-flex size-6 shrink-0 items-center justify-center rounded-full text-muted-foreground transition-colors hover:bg-accent hover:text-foreground disabled:pointer-events-none disabled:opacity-40",
  FOCUS_RING,
);
const QUIET_BUTTON = cn(
  "inline-flex h-8 items-center justify-center gap-1.5 rounded-full border border-border bg-card px-3.5 text-sm font-medium text-foreground transition-colors hover:bg-accent disabled:pointer-events-none disabled:opacity-40",
  FOCUS_RING,
);
const STRONG_BUTTON = cn(
  "inline-flex h-8 items-center justify-center gap-1.5 rounded-full bg-primary px-3.5 text-sm font-medium text-primary-foreground transition-opacity hover:opacity-90 disabled:pointer-events-none disabled:opacity-40",
  FOCUS_RING,
);
const ADDRESS_CHIP =
  "inline-flex items-center rounded bg-secondary px-1.5 py-0.5 font-mono text-[11px] font-medium text-foreground";

export interface HttpCanvasSelection {
  readonly addresses: readonly string[];
  readonly textPreview: string | null;
}

export interface HttpCanvasDocument {
  readonly docId: string;
  readonly name: string;
  readonly rev: string;
  readonly status: "loading" | "ready" | "error" | "missing";
  readonly error: string | null;
  readonly pages: readonly BackendPageSize[];
  readonly selection: HttpCanvasSelection | null;
}

export interface HttpDocumentCanvasProps {
  readonly doc: HttpCanvasDocument;
  readonly backend: DocumentBackend;
  readonly zoom: number;
  readonly currentPage?: number;
  readonly onZoomChange?: (zoom: number) => void;
  readonly hasAgent: boolean;
  readonly searchOpen: boolean;
  readonly onCloseSearch: () => void;
  readonly onCurrentPageChange: (page1Based: number) => void;
  readonly onScrolledChange: (scrolled: boolean) => void;
  readonly onSelectBlock: (
    page1Based: number,
    addresses: string[],
    preview: string | null,
  ) => void;
  readonly onClearSelection: () => void;
  readonly onAddAnnotation: (
    addresses: readonly string[],
    note: string,
  ) => Promise<void>;
  readonly onReloadDoc: () => void;
  readonly onCloseDoc: () => void;
  readonly activePulseHighlights: readonly HighlightItem[];
  readonly persistentEditBars: readonly HighlightItem[];
  readonly pulseKey: number;
  readonly pulseDurationMs: number;
  readonly onReplayPulse: () => void;
  readonly composerOpen: boolean;
  readonly onComposerOpenChange: (open: boolean) => void;
  readonly scrollToPageRequest: {
    readonly page: number;
    readonly seq: number;
  } | null;
}

/** Formats a list of `foffice` addresses concisely (e.g. `p12–p14`, or `p4, t1/r2 +2`). */
export function formatAddresses(addresses: readonly string[]): string {
  if (addresses.length === 0) {
    return "";
  }
  const first = addresses[0];
  if (addresses.length === 1) {
    return first ?? "";
  }
  const nums: number[] = [];
  let allParas = true;
  for (const addr of addresses) {
    const match = /^p(\d+)$/.exec(addr);
    if (!match) {
      allParas = false;
      break;
    }
    nums.push(Number(match[1]));
  }
  if (allParas && nums.length > 1) {
    nums.sort((a, b) => a - b);
    let contiguous = true;
    for (let i = 1; i < nums.length; i += 1) {
      const prev = nums[i - 1];
      const curr = nums[i];
      if (prev === undefined || curr === undefined || curr !== prev + 1) {
        contiguous = false;
        break;
      }
    }
    const start = nums[0];
    const end = nums[nums.length - 1];
    if (contiguous && start !== undefined && end !== undefined) {
      return `p${start}–p${end}`;
    }
  }
  if (addresses.length <= 2) {
    return addresses.join(", ");
  }
  const second = addresses[1] ?? "";
  return `${first ?? ""}, ${second} +${addresses.length - 2}`;
}

function useBriefCopy(resetMs = 1200): [boolean, (text: string) => void] {
  const [copied, setCopied] = useState(false);
  const timerRef = useRef<number | undefined>(undefined);
  useEffect(() => () => window.clearTimeout(timerRef.current), []);
  const copy = useCallback(
    (text: string) => {
      if (typeof navigator === "undefined") {
        return;
      }
      void navigator.clipboard.writeText(text).then(
        () => {
          setCopied(true);
          window.clearTimeout(timerRef.current);
          timerRef.current = window.setTimeout(() => setCopied(false), resetMs);
        },
        () => {},
      );
    },
    [resetMs],
  );
  return [copied, copy];
}

/**
 * Double-buffered page image that never mutates `src` on a live `<img>` element:
 * keeps the currently painted image opaque underneath while the incoming URL downloads and
 * decodes (`img.decode()`) in a keyed `<img>`, then promotes that exact DOM node to avoid the
 * 1–2 frame white flash browsers produce on `src` swaps.
 */
export function CrispPageImage({
  src,
  alt,
  widthPx,
  heightPx,
}: {
  readonly src: string;
  readonly alt: string;
  readonly widthPx?: number;
  readonly heightPx?: number;
}) {
  const [baseSrc, setBaseSrc] = useState(src);
  const latestSrcRef = useRef(src);
  useEffect(() => {
    latestSrcRef.current = src;
  }, [src]);

  const pendingSrc = src !== baseSrc ? src : null;

  const promote = (loadedSrc: string, img: HTMLImageElement) => {
    const finish = () => {
      if (latestSrcRef.current === loadedSrc) {
        setBaseSrc((prev) => (prev === loadedSrc ? prev : loadedSrc));
      }
    };
    if (typeof img.decode === "function") {
      void img.decode().then(finish, finish);
    } else {
      finish();
    }
  };

  const w = widthPx !== undefined ? Math.round(widthPx) : undefined;
  const h = heightPx !== undefined ? Math.round(heightPx) : undefined;

  return (
    <>
      <img
        key={baseSrc}
        src={baseSrc}
        alt={alt}
        width={w}
        height={h}
        loading="lazy"
        decoding="sync"
        draggable={false}
        className="block h-full w-full select-none bg-white"
      />
      {pendingSrc !== null ? (
        <img
          key={pendingSrc}
          src={pendingSrc}
          alt=""
          aria-hidden="true"
          width={w}
          height={h}
          loading="eager"
          decoding="sync"
          draggable={false}
          onLoad={(event) => promote(pendingSrc, event.currentTarget)}
          className="pointer-events-none absolute inset-0 block h-full w-full select-none opacity-0"
        />
      ) : null}
    </>
  );
}

function PageTextLayer({
  lines,
  pageNum,
  scale,
}: {
  readonly lines: readonly BackendLineBox[];
  readonly pageNum: number;
  readonly scale: number;
}) {
  return (
    <div
      data-testid={`doc-text-layer-${pageNum}`}
      className="f-office-text-layer absolute inset-0 z-[2]"
    >
      {lines.map((line, index) => {
        if (!line.text) {
          return null;
        }
        const leftPx = line.rect.left * scale;
        const topPx = line.rect.top * scale;
        const widthPx = line.rect.width * scale;
        const heightPx = line.rect.height * scale;
        const fontSizePx = textLayerFontSizePx(heightPx);
        const scaleX = measureLineScaleX(line.text, fontSizePx, widthPx);
        const sep = lineCopySeparator(lines, index);
        return (
          <span key={`tl-${index}`} className="contents">
            <span
              data-foffice-line="1"
              data-foffice-page={pageNum}
              data-foffice-address={line.address ?? ""}
              style={{
                left: `${leftPx}px`,
                top: `${topPx}px`,
                height: `${heightPx}px`,
                fontSize: `${fontSizePx}px`,
                ...(Math.abs(scaleX - 1) > 0.005
                  ? { transform: `scaleX(${scaleX})` }
                  : {}),
              }}
              className="f-office-text-line"
            >
              {line.text}
            </span>
            {sep ? (
              <span
                aria-hidden="true"
                style={{
                  left: `${leftPx + widthPx}px`,
                  top: `${topPx}px`,
                }}
                className="pointer-events-none absolute h-px w-px overflow-hidden opacity-0"
              >
                {sep}
              </span>
            ) : null}
          </span>
        );
      })}
    </div>
  );
}

function sameAddresses(a: readonly string[], b: readonly string[]): boolean {
  return a.length === b.length && a.every((value, index) => value === b[index]);
}

function boundsOf(
  item: HighlightItem,
): { left: number; top: number; bottom: number } | null {
  if (item.rects.length === 0) {
    return null;
  }
  let left = Number.POSITIVE_INFINITY;
  let top = Number.POSITIVE_INFINITY;
  let bottom = Number.NEGATIVE_INFINITY;
  for (const rect of item.rects) {
    left = Math.min(left, rect.left);
    top = Math.min(top, rect.top);
    bottom = Math.max(bottom, rect.top + rect.height);
  }
  return { left, top, bottom };
}

function findClosestAddressLine(
  lines: readonly BackendLineBox[],
  xPt: number,
  yPt: number,
): BackendLineBox | null {
  let best: BackendLineBox | null = null;
  let bestDist = 28;
  for (const line of lines) {
    if (!line.address) {
      continue;
    }
    const dx =
      xPt < line.rect.left
        ? line.rect.left - xPt
        : xPt > line.rect.left + line.rect.width
          ? xPt - (line.rect.left + line.rect.width)
          : 0;
    const dy =
      yPt < line.rect.top
        ? line.rect.top - yPt
        : yPt > line.rect.top + line.rect.height
          ? yPt - (line.rect.top + line.rect.height)
          : 0;
    const dist = Math.hypot(dx, dy);
    if (dist < bestDist) {
      bestDist = dist;
      best = line;
    }
  }
  return best;
}

/**
 * HTTP-backed multi-page document canvas powered by {@link DocumentBackend}.
 * Shared in `@f-office/docs-react/http` with zero Wasm dependencies.
 */
export function HttpDocumentCanvas(props: HttpDocumentCanvasProps) {
  return <HttpDocumentCanvasInner key={props.doc.docId} {...props} />;
}

function HttpDocumentCanvasInner(props: HttpDocumentCanvasProps) {
  const {
    doc,
    backend,
    zoom,
    currentPage = 1,
    onZoomChange,
    hasAgent,
    searchOpen,
    onCloseSearch,
    onCurrentPageChange,
    onScrolledChange,
    onSelectBlock,
    onClearSelection,
    onAddAnnotation,
    onReloadDoc,
    onCloseDoc,
    activePulseHighlights,
    persistentEditBars,
    pulseKey,
    pulseDurationMs,
    onReplayPulse,
    composerOpen,
    onComposerOpenChange,
    scrollToPageRequest,
  } = props;

  const scrollerRef = useRef<HTMLDivElement | null>(null);
  const pageRefs = useRef<Map<number, HTMLDivElement>>(new Map());
  const wordsCache = useRef<Map<string, BackendPageWords>>(new Map());
  const scrolledRef = useRef(false);
  const hintArmed = useRef(false);
  const replayFromHint = useRef(false);
  const lastSyncedSelectionRef = useRef("");
  const hasNativeSelectionRef = useRef(false);

  const [selectedHighlightsState, setSelectedHighlightsState] = useState<{
    readonly key: string;
    readonly items: readonly HighlightItem[];
  }>({ key: "", items: [] });
  const [pageWordsByKey, setPageWordsByKey] = useState<
    Readonly<Record<string, BackendPageWords>>
  >({});
  const [hasNativeSelection, setHasNativeSelection] = useState(false);
  const [pending, setPending] = useState<{
    addresses: string[];
    preview: string | null;
  } | null>(null);
  const [searchQuery, setSearchQuery] = useState("");
  const [searchState, setSearchState] = useState<{
    readonly queryKey: string;
    readonly hits: readonly BackendSearchHit[];
  }>({ queryKey: "", hits: [] });
  const [searchIdx, setSearchIdx] = useState(0);
  const [noteDraft, setNoteDraft] = useState("");
  const [noteSaving, setNoteSaving] = useState(false);
  const [hint, setHint] = useState<EdgeHint | null>(null);
  const [copied, copy] = useBriefCopy();

  const renderDpi = useDebouncedDpi(zoom, `${doc.docId}:${doc.rev}`);
  const scale = CSS_PX_PER_PT * zoom;

  const serverAddresses = useMemo(
    () => doc.selection?.addresses ?? [],
    [doc.selection],
  );
  const serverKey = serverAddresses.join(",");
  const effectivePending =
    pending !== null && pending.addresses.join(",") !== serverKey
      ? pending
      : null;

  useEffect(() => {
    if (effectivePending === null) {
      return;
    }
    const timer = window.setTimeout(
      () => setPending(null),
      PENDING_SELECTION_MS,
    );
    return () => window.clearTimeout(timer);
  }, [effectivePending]);

  useEffect(() => {
    if (doc.pages.length === 0) {
      return;
    }
    const controller = new AbortController();
    let cancelled = false;
    const missing: number[] = [];
    for (let page = 1; page <= doc.pages.length; page += 1) {
      const key = `${doc.docId}:${doc.rev}:${page}`;
      if (!wordsCache.current.has(key)) {
        missing.push(page);
      }
    }
    if (missing.length > 0) {
      void Promise.all(
        missing.map(async (page) => {
          try {
            const loaded = await backend.loadPageWords(
              doc.docId,
              page,
              controller.signal,
            );
            const key = `${doc.docId}:${doc.rev}:${page}`;
            wordsCache.current.set(key, loaded);
            if (!cancelled) {
              setPageWordsByKey((prev) => ({ ...prev, [key]: loaded }));
            }
          } catch {
            // Aborted or unavailable page; page stays renderable without text overlay.
          }
        }),
      );
    }
    return () => {
      cancelled = true;
      controller.abort();
    };
  }, [backend, doc.docId, doc.rev, doc.pages.length]);

  const syncNativeSelection = useCallback(() => {
    const summary = extractSelectionFromDom(
      window.getSelection(),
      scrollerRef.current,
    );
    if (summary) {
      hasNativeSelectionRef.current = true;
      setHasNativeSelection(true);
      if (summary.addresses.length > 0) {
        const key = `${summary.page}|${summary.addresses.join(",")}|${summary.preview}`;
        if (key !== lastSyncedSelectionRef.current) {
          lastSyncedSelectionRef.current = key;
          setPending({
            addresses: summary.addresses,
            preview: summary.preview,
          });
          onSelectBlock(summary.page, summary.addresses, summary.preview);
        }
      }
      return;
    }
    if (hasNativeSelectionRef.current) {
      hasNativeSelectionRef.current = false;
      lastSyncedSelectionRef.current = "";
      setHasNativeSelection(false);
      setPending(null);
      onClearSelection();
    }
  }, [onClearSelection, onSelectBlock]);

  useEffect(() => {
    let timer: number | undefined;
    const onSelectionChange = () => {
      if (timer !== undefined) {
        window.clearTimeout(timer);
      }
      timer = window.setTimeout(() => {
        syncNativeSelection();
      }, 80);
    };
    document.addEventListener("selectionchange", onSelectionChange);
    return () => {
      document.removeEventListener("selectionchange", onSelectionChange);
      if (timer !== undefined) {
        window.clearTimeout(timer);
      }
    };
  }, [syncNativeSelection]);

  const shownAddresses = effectivePending?.addresses ?? serverAddresses;
  const shownKey = shownAddresses.join(",");
  const highlightLookupKey = `${doc.docId}:${doc.rev}:${shownKey}`;
  useEffect(() => {
    const addresses = shownKey.length > 0 ? shownKey.split(",") : [];
    if (addresses.length === 0 || hasNativeSelection) {
      return;
    }
    const controller = new AbortController();
    backend
      .resolveHighlights(doc.docId, addresses, "point", controller.signal)
      .then((items) =>
        setSelectedHighlightsState({ key: highlightLookupKey, items }),
      )
      .catch(() => {});
    return () => controller.abort();
  }, [
    backend,
    doc.docId,
    doc.rev,
    shownKey,
    hasNativeSelection,
    highlightLookupKey,
  ]);
  const selectedHighlights = useMemo(
    () =>
      !hasNativeSelection &&
      shownKey.length > 0 &&
      selectedHighlightsState.key === highlightLookupKey
        ? selectedHighlightsState.items
        : [],
    [hasNativeSelection, shownKey, selectedHighlightsState, highlightLookupKey],
  );

  const scrollToPage = useCallback(
    (page1Based: number, block: ScrollLogicalPosition = "start") => {
      pageRefs.current
        .get(page1Based)
        ?.scrollIntoView({ behavior: "smooth", block });
    },
    [],
  );

  const trimmedQuery = searchQuery.trim();
  const searchQueryKey = `${doc.docId}:${doc.rev}:${trimmedQuery}`;
  useEffect(() => {
    if (!searchOpen || !trimmedQuery) {
      return;
    }
    const controller = new AbortController();
    const timer = window.setTimeout(() => {
      backend
        .search(doc.docId, searchQuery, controller.signal)
        .then((hits) => {
          setSearchState({ queryKey: searchQueryKey, hits });
          setSearchIdx(0);
          if (hits[0]) {
            scrollToPage(hits[0].page + 1, "center");
          }
        })
        .catch(() => {});
    }, 150);
    return () => {
      window.clearTimeout(timer);
      controller.abort();
    };
  }, [
    backend,
    doc.docId,
    doc.rev,
    searchOpen,
    searchQuery,
    trimmedQuery,
    searchQueryKey,
    scrollToPage,
  ]);
  const searchHits = useMemo(
    () =>
      searchOpen && trimmedQuery && searchState.queryKey === searchQueryKey
        ? searchState.hits
        : [],
    [searchOpen, trimmedQuery, searchState, searchQueryKey],
  );

  useEffect(() => {
    if (scrollToPageRequest) {
      scrollToPage(scrollToPageRequest.page);
    }
  }, [scrollToPageRequest, scrollToPage]);

  const stepSearch = (delta: number) => {
    if (searchHits.length === 0) {
      return;
    }
    const next = (searchIdx + delta + searchHits.length) % searchHits.length;
    setSearchIdx(next);
    const hit = searchHits[next];
    if (hit) {
      scrollToPage(hit.page + 1, "center");
    }
  };

  const editSpans = useCallback((): EditSpan[] => {
    const spans: EditSpan[] = [];
    for (const item of persistentEditBars) {
      const page = pageRefs.current.get(item.page + 1);
      const bounds = boundsOf(item);
      if (!page || !bounds) {
        continue;
      }
      spans.push({
        page: item.page + 1,
        top: page.offsetTop + bounds.top * scale,
        bottom: page.offsetTop + bounds.bottom * scale,
      });
    }
    return spans;
  }, [persistentEditBars, scale]);

  const evaluateHint = useCallback(() => {
    const scroller = scrollerRef.current;
    if (!hintArmed.current || !scroller) {
      return;
    }
    const next = edgeHintFor(
      editSpans(),
      scroller.scrollTop,
      scroller.scrollTop + scroller.clientHeight,
    );
    if (next === null) {
      hintArmed.current = false;
      setHint(null);
      return;
    }
    setHint((prev) =>
      prev && prev.direction === next.direction && prev.page === next.page
        ? prev
        : next,
    );
  }, [editSpans]);

  useEffect(() => {
    if (replayFromHint.current) {
      replayFromHint.current = false;
      return;
    }
    if (pulseKey === 0 || persistentEditBars.length === 0) {
      return;
    }
    hintArmed.current = true;
    evaluateHint();
    const timer = window.setTimeout(() => {
      hintArmed.current = false;
      setHint(null);
    }, EDGE_HINT_MS);
    return () => window.clearTimeout(timer);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [pulseKey]);

  const followHint = () => {
    const scroller = scrollerRef.current;
    if (!hint || !scroller) {
      return;
    }
    scroller.scrollTo({
      top: centeredScrollTop(hint.target, scroller.clientHeight),
      behavior: "smooth",
    });
    hintArmed.current = false;
    setHint(null);
    replayFromHint.current = true;
    onReplayPulse();
  };

  const { refreshCenterAnchor } = useAnchoredZoom({
    scrollerRef,
    pageRefs,
    zoom,
    onZoomChange,
    pageCount: doc.pages.length,
  });

  const handleScroll = useCallback(() => {
    const scroller = scrollerRef.current;
    if (!scroller) {
      return;
    }
    const scrolled = scroller.scrollTop > 0;
    if (scrolled !== scrolledRef.current) {
      scrolledRef.current = scrolled;
      onScrolledChange(scrolled);
    }
    const mark = scroller.scrollTop + scroller.clientHeight * 0.35;
    let current = 1;
    for (let page = 1; page <= doc.pages.length; page += 1) {
      const element = pageRefs.current.get(page);
      if (!element) {
        continue;
      }
      if (element.offsetTop <= mark) {
        current = page;
      } else {
        break;
      }
    }
    onCurrentPageChange(current);
    evaluateHint();
    refreshCenterAnchor();
  }, [
    doc.pages.length,
    evaluateHint,
    onCurrentPageChange,
    onScrolledChange,
    refreshCenterAnchor,
  ]);

  useEffect(() => {
    scrolledRef.current = false;
    onScrolledChange(false);
  }, [onScrolledChange]);

  const clearSelection = () => {
    window.getSelection()?.removeAllRanges();
    hasNativeSelectionRef.current = false;
    lastSyncedSelectionRef.current = "";
    setHasNativeSelection(false);
    setPending(null);
    onClearSelection();
  };

  const handlePageClick = async (
    event: MouseEvent<HTMLDivElement>,
    page1Based: number,
    widthPt: number,
    heightPt: number,
  ) => {
    if (window.getSelection()?.toString()) {
      return;
    }
    if (!event.altKey) {
      if (
        serverAddresses.length > 0 ||
        effectivePending !== null ||
        hasNativeSelectionRef.current
      ) {
        clearSelection();
      }
      return;
    }
    const rect = event.currentTarget.getBoundingClientRect();
    const xPt = ((event.clientX - rect.left) / rect.width) * widthPt;
    const yPt = ((event.clientY - rect.top) / rect.height) * heightPt;

    const cacheKey = `${doc.docId}:${doc.rev}:${page1Based}`;
    let words = wordsCache.current.get(cacheKey);
    if (!words) {
      try {
        words = await backend.loadPageWords(doc.docId, page1Based);
        wordsCache.current.set(cacheKey, words);
      } catch {
        return;
      }
    }

    const hit = findClosestAddressLine(words.lines, xPt, yPt);
    if (hit?.address) {
      const preview = hit.text.trim().slice(0, 120) || null;
      hasNativeSelectionRef.current = false;
      lastSyncedSelectionRef.current = "";
      setHasNativeSelection(false);
      setPending({ addresses: [hit.address], preview });
      onSelectBlock(page1Based, [hit.address], preview);
    } else {
      clearSelection();
    }
  };

  const handleSubmitNote = async (
    event: SyntheticEvent | { preventDefault: () => void },
  ) => {
    event.preventDefault();
    const trimmed = noteDraft.trim();
    if (!trimmed || serverAddresses.length === 0 || noteSaving) {
      return;
    }
    setNoteSaving(true);
    try {
      await onAddAnnotation(serverAddresses, trimmed);
      setNoteDraft("");
      onComposerOpenChange(false);
    } finally {
      setNoteSaving(false);
    }
  };

  const marksByPage = useMemo(() => {
    const map = new Map<
      number,
      {
        pulse: HighlightItem[];
        bars: HighlightItem[];
        selected: HighlightItem[];
        search: { hit: BackendSearchHit; current: boolean }[];
      }
    >();
    const ensure = (page: number) => {
      let entry = map.get(page);
      if (!entry) {
        entry = { pulse: [], bars: [], selected: [], search: [] };
        map.set(page, entry);
      }
      return entry;
    };
    for (const item of activePulseHighlights) {
      ensure(item.page).pulse.push(item);
    }
    for (const item of persistentEditBars) {
      ensure(item.page).bars.push(item);
    }
    for (const item of selectedHighlights) {
      ensure(item.page).selected.push(item);
    }
    searchHits.forEach((hit, index) => {
      ensure(hit.page).search.push({ hit, current: index === searchIdx });
    });
    return map;
  }, [
    activePulseHighlights,
    persistentEditBars,
    selectedHighlights,
    searchHits,
    searchIdx,
  ]);

  if (doc.status === "error") {
    return (
      <div
        id="doc-canvas"
        role="tabpanel"
        className="flex flex-1 items-center justify-center bg-background p-6"
      >
        <div className="w-full max-w-md rounded-xl border border-border bg-card p-6 text-center">
          <FileWarningIcon
            className="mx-auto mb-3 size-8 text-fidelity-degraded-fg"
            aria-hidden="true"
          />
          <h2 className="text-lg text-foreground">This file cannot be shown</h2>
          <p className="mt-1.5 break-words text-sm text-muted-foreground">
            {doc.error ?? "The document could not be laid out."}
          </p>
          <div className="mt-5 flex flex-wrap items-center justify-center gap-2">
            <button
              type="button"
              onClick={onReloadDoc}
              className={STRONG_BUTTON}
            >
              <RefreshCwIcon className="size-3.5" aria-hidden="true" />
              Try again
            </button>
            <button type="button" onClick={onCloseDoc} className={QUIET_BUTTON}>
              Close tab
            </button>
            {doc.error ? (
              <button
                type="button"
                onClick={() => copy(doc.error ?? "")}
                className={QUIET_BUTTON}
              >
                {copied ? "Copied" : "Copy error"}
              </button>
            ) : null}
          </div>
        </div>
      </div>
    );
  }

  const chipAddresses = effectivePending?.addresses ?? serverAddresses;
  const chipPreview = effectivePending
    ? effectivePending.preview
    : (doc.selection?.textPreview ?? null);
  const chipPending =
    effectivePending !== null &&
    !sameAddresses(effectivePending.addresses, serverAddresses);
  const hasSelection = chipAddresses.length > 0;
  const formattedSelection = formatAddresses(chipAddresses);
  const serverSelection = formatAddresses(serverAddresses);

  return (
    <div
      id="doc-canvas"
      role="tabpanel"
      aria-labelledby={`doc-tab-button-${doc.docId}`}
      className="relative flex min-h-0 min-w-0 flex-1 flex-col bg-background"
    >
      {doc.status === "loading" ? (
        <div
          role="progressbar"
          aria-label="Laying out the document"
          className="pointer-events-none absolute inset-x-0 top-0 z-10 h-0.5 overflow-hidden bg-border"
        >
          <div className="h-full w-1/3 bg-foreground/40 animate-indeterminate" />
        </div>
      ) : null}

      {doc.status === "missing" ? (
        <div
          role="status"
          className="absolute left-1/2 top-3 z-20 flex max-w-[calc(100%-1.5rem)] -translate-x-1/2 items-center gap-3 rounded-full border border-fidelity-approx-border bg-fidelity-approx-bg py-1 pl-4 pr-1 text-sm text-fidelity-approx-fg shadow-sm animate-pop-in"
        >
          <span className="min-w-0 truncate">
            {doc.name} was moved or deleted on disk.
          </span>
          <button
            type="button"
            onClick={onCloseDoc}
            className={cn(
              "h-7 shrink-0 rounded-full px-3 text-xs font-medium transition-colors hover:bg-fidelity-approx-border/60",
              FOCUS_RING,
            )}
          >
            Close tab
          </button>
        </div>
      ) : null}

      {searchOpen ? (
        <div
          role="search"
          className="absolute right-4 top-3 z-30 flex h-10 items-center gap-0.5 rounded-full border border-border bg-popover pl-3.5 pr-1 shadow-xl animate-pop-in"
        >
          <SearchIcon
            className="mr-1.5 size-4 shrink-0 text-muted-foreground"
            aria-hidden="true"
          />
          <input
            type="text"
            autoFocus
            value={searchQuery}
            onChange={(event) => setSearchQuery(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === "Escape") {
                event.preventDefault();
                event.stopPropagation();
                onCloseSearch();
              } else if (event.key === "Enter") {
                event.preventDefault();
                stepSearch(event.shiftKey ? -1 : 1);
              }
            }}
            placeholder="Find in document"
            aria-label="Find in document"
            spellCheck={false}
            className="w-44 bg-transparent text-sm text-foreground placeholder:text-muted-foreground focus:outline-none sm:w-52"
          />
          <span
            aria-live="polite"
            className="min-w-12 px-1 text-right text-xs tabular-nums text-muted-foreground"
          >
            {searchQuery.trim()
              ? searchHits.length > 0
                ? `${searchIdx + 1} of ${searchHits.length}`
                : "None"
              : ""}
          </span>
          <span
            aria-hidden="true"
            className="mx-1 h-4 w-px shrink-0 bg-border"
          />
          <button
            type="button"
            disabled={searchHits.length === 0}
            onClick={() => stepSearch(-1)}
            aria-label="Previous match"
            title="Previous match (Shift+Enter)"
            className={ROUND_2XS}
          >
            <ChevronUpIcon className="size-4" aria-hidden="true" />
          </button>
          <button
            type="button"
            disabled={searchHits.length === 0}
            onClick={() => stepSearch(1)}
            aria-label="Next match"
            title="Next match (Enter)"
            className={ROUND_2XS}
          >
            <ChevronDownIcon className="size-4" aria-hidden="true" />
          </button>
          <button
            type="button"
            onClick={onCloseSearch}
            aria-label="Close the find bar"
            title="Close (Escape)"
            className={ROUND_2XS}
          >
            <XIcon className="size-4" aria-hidden="true" />
          </button>
        </div>
      ) : null}

      {hint ? (
        <button
          type="button"
          onClick={followHint}
          aria-label={`${edgeHintLabel(hint)}. Show the edit`}
          className={cn(
            "absolute left-1/2 z-20 inline-flex h-7 -translate-x-1/2 items-center gap-1.5 rounded-full border border-border bg-card px-3 text-xs font-medium text-foreground shadow-sm transition-colors animate-pop-in hover:bg-accent",
            hint.direction === "above"
              ? "top-3"
              : hasSelection
                ? "bottom-14"
                : "bottom-3",
            FOCUS_RING,
          )}
        >
          <span aria-hidden="true" className="text-primary">
            {edgeHintArrow(hint)}
          </span>
          {edgeHintText(hint)}
        </button>
      ) : null}

      <div
        ref={scrollerRef}
        onScroll={handleScroll}
        onMouseUp={syncNativeSelection}
        onClick={(event) => {
          if (event.target === event.currentTarget) {
            clearSelection();
          }
        }}
        className="relative min-h-0 flex-1 overflow-auto px-4 py-6 sm:px-6 sm:py-8"
      >
        <div
          className="mx-auto flex w-max min-w-full flex-col items-center gap-4"
          onClick={(event) => {
            if (event.target === event.currentTarget) {
              clearSelection();
            }
          }}
        >
          {doc.pages.map((size, idx) => {
            const pageNum = idx + 1;
            const widthPx = size.width_pt * scale;
            const heightPx = size.height_pt * scale;
            const pageUrl = backend.pageImageUrl(
              doc.docId,
              pageNum,
              renderDpi,
              doc.rev,
            );
            const marks = marksByPage.get(idx);
            const wordsKey = `${doc.docId}:${doc.rev}:${pageNum}`;
            const words = pageWordsByKey[wordsKey];

            return (
              <div
                key={`${doc.docId}-p${pageNum}`}
                ref={(element) => {
                  if (element) {
                    pageRefs.current.set(pageNum, element);
                  } else {
                    pageRefs.current.delete(pageNum);
                  }
                }}
                data-testid={`doc-page-${pageNum}`}
                onClick={(event) => {
                  void handlePageClick(
                    event,
                    pageNum,
                    size.width_pt,
                    size.height_pt,
                  );
                }}
                style={{ width: `${widthPx}px`, height: `${heightPx}px` }}
                className="relative shrink-0 cursor-text overflow-hidden bg-white shadow-[0_0_0_1px_var(--f-office-page-line)]"
              >
                <CrispPageImage
                  src={pageUrl}
                  alt={`${doc.name}, page ${pageNum}`}
                  widthPx={widthPx}
                  heightPx={heightPx}
                />

                {words ? (
                  <PageTextLayer
                    lines={words.lines}
                    pageNum={pageNum}
                    scale={scale}
                  />
                ) : null}

                <div className="pointer-events-none absolute inset-0 z-[1]">
                  {marks?.search.flatMap(({ hit, current }, hitIndex) =>
                    hit.rects.map((rect, rectIndex) => (
                      <div
                        key={`s-${hitIndex}-${rectIndex}`}
                        style={{
                          left: `${rect.left * scale}px`,
                          top: `${rect.top * scale}px`,
                          width: `${rect.width * scale}px`,
                          height: `${rect.height * scale}px`,
                          background: current
                            ? "var(--f-office-paper-match-current)"
                            : "var(--f-office-paper-match)",
                        }}
                        className="absolute rounded-[2px] mix-blend-multiply"
                      />
                    )),
                  )}

                  {marks?.selected.flatMap((item, itemIndex) => {
                    const bounds = boundsOf(item);
                    if (!bounds) {
                      return [];
                    }
                    return [
                      <div
                        key={`sel-bar-${itemIndex}`}
                        style={{
                          left: `${Math.max(2, bounds.left - 6) * scale}px`,
                          top: `${bounds.top * scale}px`,
                          width: `${Math.max(2, 2 * scale)}px`,
                          height: `${(bounds.bottom - bounds.top) * scale}px`,
                          background: "var(--f-office-paper-edit-bar)",
                        }}
                        className={cn(
                          "absolute rounded-full transition-opacity duration-150",
                          chipPending ? "opacity-25" : "opacity-40",
                        )}
                      />,
                      ...item.rects.map((rect, rectIndex) => (
                        <div
                          key={`sel-${itemIndex}-${rectIndex}`}
                          style={{
                            left: `${rect.left * scale}px`,
                            top: `${rect.top * scale}px`,
                            width: `${rect.width * scale}px`,
                            height: `${rect.height * scale}px`,
                            background: "var(--f-office-paper-point)",
                          }}
                          className="absolute rounded-[2px]"
                        />
                      )),
                    ];
                  })}

                  {marks?.bars.map((item, itemIndex) => {
                    const bounds = boundsOf(item);
                    if (!bounds) {
                      return null;
                    }
                    return (
                      <div
                        key={`edit-bar-${itemIndex}`}
                        data-testid="edit-highlight-bar"
                        style={{
                          left: `${Math.max(2, bounds.left - 6) * scale}px`,
                          top: `${bounds.top * scale}px`,
                          width: `${Math.max(2, 2 * scale)}px`,
                          height: `${(bounds.bottom - bounds.top) * scale}px`,
                          background: "var(--f-office-paper-edit-bar)",
                        }}
                        className="absolute rounded-full opacity-50"
                      />
                    );
                  })}

                  {marks?.pulse.flatMap((item, itemIndex) =>
                    item.rects.map((rect, rectIndex) => (
                      <div
                        key={`pulse-${pulseKey}-${itemIndex}-${rectIndex}`}
                        data-testid="edit-highlight-pulse"
                        style={{
                          left: `${rect.left * scale}px`,
                          top: `${rect.top * scale}px`,
                          width: `${rect.width * scale}px`,
                          height: `${rect.height * scale}px`,
                          background: "var(--f-office-paper-edit)",
                          animationDuration: `${pulseDurationMs}ms`,
                        }}
                        className="absolute rounded-[2px] animate-edit-pulse"
                      />
                    )),
                  )}
                </div>
              </div>
            );
          })}
        </div>
      </div>

      {composerOpen && serverAddresses.length > 0 ? (
        <div
          role="dialog"
          aria-label="Note for agents"
          className="absolute bottom-14 left-1/2 z-30 w-[min(28rem,calc(100%-2rem))] -translate-x-1/2 rounded-xl border border-border bg-popover p-3 text-popover-foreground shadow-xl animate-pop-in"
        >
          <form
            onSubmit={(event) => {
              void handleSubmitNote(event);
            }}
            className="space-y-2.5"
          >
            <div className="flex items-center justify-between gap-2">
              <span className="flex min-w-0 items-center gap-1.5 text-xs text-muted-foreground">
                Note for agents on{" "}
                <span className={ADDRESS_CHIP}>{serverSelection}</span>
              </span>
              <button
                type="button"
                onClick={() => onComposerOpenChange(false)}
                aria-label="Cancel the note"
                className={ROUND_2XS}
              >
                <XIcon className="size-3.5" aria-hidden="true" />
              </button>
            </div>
            <textarea
              autoFocus
              rows={3}
              maxLength={NOTE_LIMIT}
              value={noteDraft}
              onChange={(event) => setNoteDraft(event.target.value)}
              onKeyDown={(event) => {
                if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
                  void handleSubmitNote(event);
                } else if (event.key === "Escape") {
                  event.preventDefault();
                  event.stopPropagation();
                  onComposerOpenChange(false);
                }
              }}
              placeholder="Tell the agent what to change here"
              aria-label="Note text"
              className="block w-full resize-none rounded-md border border-border bg-transparent p-2.5 text-sm text-foreground placeholder:text-muted-foreground focus:outline-2 focus:-outline-offset-1 focus:outline-ring"
            />
            <div className="flex items-center justify-between gap-2">
              <span className="text-[11px] tabular-nums text-muted-foreground">
                {noteDraft.length > NOTE_LIMIT - 200
                  ? `${NOTE_LIMIT - noteDraft.length} characters left`
                  : "Ctrl+Enter adds the note"}
              </span>
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  onClick={() => onComposerOpenChange(false)}
                  className={QUIET_BUTTON}
                >
                  Cancel
                </button>
                <button
                  type="submit"
                  disabled={noteSaving || !noteDraft.trim()}
                  className={STRONG_BUTTON}
                >
                  Add note
                </button>
              </div>
            </div>
          </form>
        </div>
      ) : null}

      <PageHud
        currentPage={currentPage}
        pageCount={doc.pages.length}
        offsetTop={searchOpen}
        onJumpToPage={(page) => {
          scrollToPage(page);
          onCurrentPageChange(page);
        }}
      />

      {onZoomChange ? (
        <ZoomHud
          zoom={zoom}
          offsetBottom={hasSelection}
          onZoomChange={onZoomChange}
        />
      ) : null}

      {hasSelection ? (
        <div
          data-testid="selection-chip"
          data-pending={chipPending || undefined}
          className={cn(
            "absolute bottom-3 left-1/2 z-20 flex h-8 max-w-[min(40rem,calc(100%-1.5rem))] -translate-x-1/2 items-center gap-2 rounded-full border border-border bg-card pl-3 pr-1 text-xs shadow-sm transition-opacity duration-150 animate-pop-in",
            chipPending ? "opacity-60" : "opacity-100",
          )}
        >
          <CrosshairIcon
            className="size-3.5 shrink-0 text-muted-foreground"
            aria-hidden="true"
          />
          <span className="shrink-0 text-muted-foreground">
            {hasAgent ? "Agents see" : "Selected"}
          </span>
          <span className={ADDRESS_CHIP}>{formattedSelection}</span>
          {chipPreview ? (
            <span className="min-w-0 max-w-[24ch] truncate text-muted-foreground">
              “{chipPreview}”
            </span>
          ) : null}
          <span className="flex shrink-0 items-center">
            <button
              type="button"
              title={copied ? "Copied" : "Copy the file and address"}
              aria-label="Copy the file and address"
              onClick={() => copy(`${doc.name} ${formattedSelection}`)}
              className={ROUND_2XS}
            >
              {copied ? (
                <CheckIcon
                  className="size-3.5 text-fidelity-exact-fg"
                  aria-hidden="true"
                />
              ) : (
                <CopyIcon className="size-3.5" aria-hidden="true" />
              )}
            </button>
            <button
              type="button"
              title="Add a note for agents (Ctrl+Alt+M)"
              aria-label="Add a note for agents"
              aria-pressed={composerOpen}
              disabled={chipPending}
              onClick={() => onComposerOpenChange(!composerOpen)}
              className={ROUND_2XS}
            >
              <MessageSquarePlusIcon className="size-3.5" aria-hidden="true" />
            </button>
            <button
              type="button"
              title="Clear (Escape)"
              aria-label="Clear the selection"
              onClick={clearSelection}
              className={ROUND_2XS}
            >
              <XIcon className="size-3.5" aria-hidden="true" />
            </button>
          </span>
        </div>
      ) : null}
    </div>
  );
}
