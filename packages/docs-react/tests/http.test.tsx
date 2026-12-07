import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import type {
  BackendLineBox,
  BackendPageWords,
  DocumentBackend,
} from "@f-office/docs/backend";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  applyZoomAnchor,
  captureViewportCenterAnchor,
  captureZoomAnchor,
  centeredScrollTop,
  clampZoom,
  CrispPageImage,
  DocsMark,
  DocsWordmark,
  edgeHintArrow,
  edgeHintFor,
  edgeHintLabel,
  edgeHintText,
  extractSelectionFromDom,
  FidelityPill,
  formatAddresses,
  HttpDocumentCanvas,
  lineCopySeparator,
  measureLineScaleX,
  numericZoomOptions,
  PageControls,
  PageHud,
  targetRenderDpi,
  textLayerFontSizePx,
  ThemeButton,
  wheelZoomScale,
  ZoomHud,
  type HttpCanvasDocument,
} from "../src/http.js";

afterEach(cleanup);

function makeBackend(
  overrides: Partial<DocumentBackend> = {},
): DocumentBackend {
  const words: BackendPageWords = {
    page: 1,
    widthPt: 612,
    heightPt: 792,
    lines: [
      {
        address: "p1",
        story: "body",
        text: "Quarterly revenue grew by 18 percent.",
        rect: { left: 72, top: 72, width: 320, height: 14 },
      },
      {
        address: "p2",
        story: "body",
        text: "Margin expanded cleanly.",
        rect: { left: 72, top: 100, width: 220, height: 14 },
      },
    ],
  };
  return {
    kind: "local-http",
    capabilities: {
      supportsFontsDialog: false,
      supportsTargetSwitch: false,
      supportsExport: true,
    },
    loadMeta: vi.fn(),
    pageImageUrl: (docId, page, dpi, rev) =>
      `/api/docs/${docId}/pages/${page}.png?dpi=${dpi}&rev=${rev ?? ""}`,
    loadPageWords: vi.fn().mockResolvedValue(words),
    resolveHighlights: vi.fn().mockResolvedValue([
      {
        id: "p1",
        page: 0,
        rects: [{ left: 72, top: 72, width: 320, height: 14 }],
        kind: "point",
      },
    ]),
    search: vi.fn().mockResolvedValue([
      {
        page: 0,
        address: "p1",
        snippet: "Quarterly revenue",
        rects: [{ left: 72, top: 72, width: 120, height: 14 }],
      },
    ]),
    downloadUrl: (docId) => `/api/docs/${docId}/download`,
    exportUrl: (docId, format) => `/api/docs/${docId}/export?format=${format}`,
    ...overrides,
  };
}

function makeDoc(
  overrides: Partial<HttpCanvasDocument> = {},
): HttpCanvasDocument {
  return {
    docId: "d1",
    name: "report.docx",
    rev: "rev1",
    status: "ready",
    error: null,
    pages: [{ width_pt: 612, height_pt: 792 }],
    selection: null,
    ...overrides,
  };
}

describe("@f-office/docs-react/http helpers", () => {
  it("formats addresses concisely", () => {
    expect(formatAddresses([])).toBe("");
    expect(formatAddresses(["p3"])).toBe("p3");
    expect(formatAddresses(["p2", "p3", "p4"])).toBe("p2–p4");
    expect(formatAddresses(["p2", "p5"])).toBe("p2, p5");
    expect(formatAddresses(["p1", "t1/r1/c1/p1", "p4", "p9"])).toBe(
      "p1, t1/r1/c1/p1 +2",
    );
  });

  it("computes edge hints and scroll targets", () => {
    const above = { page: 1, top: 40, bottom: 80 };
    const below = { page: 3, top: 900, bottom: 940 };
    expect(edgeHintFor([], 200, 600)).toBeNull();
    expect(
      edgeHintFor([{ page: 2, top: 250, bottom: 300 }], 200, 600),
    ).toBeNull();

    const hintAbove = edgeHintFor([above], 200, 600)!;
    expect(edgeHintArrow(hintAbove)).toBe("↑");
    expect(edgeHintText(hintAbove)).toBe("Edited above · p1");
    expect(edgeHintLabel(hintAbove)).toBe("↑ Edited above · p1");

    const hintBelow = edgeHintFor([below], 200, 600)!;
    expect(edgeHintArrow(hintBelow)).toBe("↓");
    expect(edgeHintLabel(hintBelow)).toBe("↓ Edited below · p3");

    expect(
      edgeHintFor(
        [
          { page: 1, top: 10, bottom: 30 },
          above,
          below,
          { page: 4, top: 1200, bottom: 1250 },
        ],
        200,
        600,
      )?.direction,
    ).toBe("above");
    expect(
      edgeHintFor(
        [
          { page: 1, top: 10, bottom: 30 },
          { page: 3, top: 610, bottom: 640 },
        ],
        200,
        600,
      )?.direction,
    ).toBe("below");
    expect(centeredScrollTop(below, 400)).toBe(720);
  });

  it("handles text-layer separators, font size, canvas width measurement, and DOM range extraction", () => {
    const lines: BackendLineBox[] = [
      {
        address: "p1",
        story: "body",
        text: "First line",
        rect: { left: 0, top: 0, width: 100, height: 14 },
      },
      {
        address: "p1",
        story: "body",
        text: "second-",
        rect: { left: 0, top: 16, width: 100, height: 14 },
      },
      {
        address: "p1",
        story: "body",
        text: "third",
        rect: { left: 0, top: 32, width: 100, height: 14 },
      },
      {
        address: "p2",
        story: "body",
        text: "next block",
        rect: { left: 0, top: 48, width: 100, height: 14 },
      },
    ];
    expect(lineCopySeparator(lines, 0)).toBe(" ");
    expect(lineCopySeparator(lines, 1)).toBe("");
    expect(lineCopySeparator(lines, 2)).toBe("\n");
    expect(lineCopySeparator(lines, 3)).toBe("");
    expect(textLayerFontSizePx(2)).toBe(4);
    expect(measureLineScaleX("", 12, 100)).toBe(1);
    expect(measureLineScaleX("Hello", 0, 100)).toBe(1);
    expect(measureLineScaleX("Hello", 12, 0)).toBe(1);
    const getContextSpy = vi
      .spyOn(HTMLCanvasElement.prototype, "getContext")
      .mockReturnValue({
        font: "",
        measureText: (t: string) => ({ width: t.length * 10 }),
      } as unknown as CanvasRenderingContext2D);
    expect(measureLineScaleX("Hello", 12, 100)).toBe(2);
    // Cache hit returns identical scale factor.
    expect(measureLineScaleX("Hello", 12, 100)).toBe(2);
    // Clamps extremes cleanly.
    expect(measureLineScaleX("Hi", 12, 1000)).toBe(4);
    expect(measureLineScaleX("A very long sentence indeed", 12, 10)).toBe(0.25);
    getContextSpy.mockRestore();

    expect(extractSelectionFromDom(null, null)).toBeNull();
    const root = document.createElement("div");
    const outside = document.createElement("span");
    outside.textContent = "Outside";
    const s1 = document.createElement("span");
    s1.dataset.fofficeLine = "1";
    s1.dataset.fofficePage = "1";
    s1.dataset.fofficeAddress = "p1";
    s1.textContent = "Quarterly revenue";
    const s2 = document.createElement("span");
    s2.dataset.fofficeLine = "1";
    s2.dataset.fofficePage = "1";
    s2.dataset.fofficeAddress = "p1";
    s2.textContent = "   ";
    root.append(s1, s2);
    document.body.append(root, outside);
    try {
      const sel = window.getSelection()!;
      sel.removeAllRanges();
      expect(extractSelectionFromDom(sel, root)).toBeNull();

      const outRange = document.createRange();
      outRange.selectNodeContents(outside);
      sel.addRange(outRange);
      expect(extractSelectionFromDom(sel, root)).toBeNull();

      const blankRange = document.createRange();
      blankRange.selectNodeContents(s2);
      sel.removeAllRanges();
      sel.addRange(blankRange);
      expect(extractSelectionFromDom(sel, root)).toBeNull();

      const range = document.createRange();
      range.setStart(s1.firstChild!, 0);
      range.setEnd(s1.firstChild!, 9);
      sel.removeAllRanges();
      sel.addRange(range);
      expect(extractSelectionFromDom(sel, root)).toEqual({
        page: 1,
        addresses: ["p1"],
        preview: "Quarterly",
      });
    } finally {
      window.getSelection()?.removeAllRanges();
      root.remove();
      outside.remove();
    }
  });

  it("builds numeric zoom options including custom zoom", () => {
    const opts = numericZoomOptions([0.5, 1, 1.5], 1.15);
    expect(opts.map((o) => o.label)).toEqual(["50%", "100%", "115%", "150%"]);
  });
});

describe("@f-office/docs-react/http shared controls", () => {
  it("renders DocsMark, DocsWordmark, PageControls, ThemeButton, and FidelityPill", () => {
    const onZoom = vi.fn();
    const onTheme = vi.fn();
    render(
      <div>
        <DocsMark />
        <DocsWordmark className="h-7" />
        <PageControls
          currentPage={2}
          pageCount={5}
          zoomValue="1"
          zoomOptions={numericZoomOptions([0.5, 1, 1.5], 1)}
          onZoomChange={onZoom}
        />
        <ThemeButton theme="light" onThemeChange={onTheme} />
        <FidelityPill
          report={{
            level: "exact",
            fonts: [
              {
                asked: "Calibri",
                used: "Carlito",
                version: null,
                matchKind: "metric-stand-in",
              },
            ],
            missingGlyphs: [],
            omissions: [],
          }}
        />
      </div>,
    );
    expect(screen.getByText("Page 2 of 5")).toBeTruthy();
    fireEvent.change(screen.getByLabelText("Zoom"), {
      target: { value: "1.5" },
    });
    expect(onZoom).toHaveBeenCalledWith("1.5");
    fireEvent.click(screen.getByLabelText("Theme: Light"));
    fireEvent.click(screen.getByRole("menuitemradio", { name: "Dark" }));
    expect(onTheme).toHaveBeenCalledWith("dark");
    expect(
      screen.getByLabelText("Document fidelity: All fonts matched"),
    ).toBeTruthy();
  });

  it("tracks system prefers-color-scheme changes for ThemeButton", () => {
    let listener: ((event: MediaQueryListEvent) => void) | null = null;
    const origMatchMedia = window.matchMedia;
    window.matchMedia = vi.fn().mockReturnValue({
      matches: true,
      addEventListener: (
        _event: string,
        fn: (event: MediaQueryListEvent) => void,
      ) => {
        listener = fn;
      },
      removeEventListener: vi.fn(),
    });
    try {
      const { rerender } = render(
        <ThemeButton theme="system" onThemeChange={vi.fn()} />,
      );
      expect(screen.getByLabelText("Theme: System")).toBeTruthy();
      act(() => {
        listener?.({ matches: false } as MediaQueryListEvent);
      });
      rerender(<ThemeButton theme="dark" onThemeChange={vi.fn()} />);
      expect(screen.getByLabelText("Theme: Dark")).toBeTruthy();
    } finally {
      window.matchMedia = origMatchMedia;
    }
  });
});

describe("HttpDocumentCanvas", () => {
  it("renders pages, text layer, search, Alt+Click selection, and note composer", async () => {
    const backend = makeBackend();
    const onSelectBlock = vi.fn();
    const onClearSelection = vi.fn();
    const onAddAnnotation = vi.fn().mockResolvedValue(undefined);
    const onCloseSearch = vi.fn();
    const onComposerOpenChange = vi.fn();

    const { rerender } = render(
      <HttpDocumentCanvas
        doc={makeDoc({
          selection: {
            addresses: ["p1"],
            textPreview: "Quarterly revenue",
          },
        })}
        backend={backend}
        zoom={1}
        hasAgent
        searchOpen
        onCloseSearch={onCloseSearch}
        onCurrentPageChange={vi.fn()}
        onScrolledChange={vi.fn()}
        onSelectBlock={onSelectBlock}
        onClearSelection={onClearSelection}
        onAddAnnotation={onAddAnnotation}
        onReloadDoc={vi.fn()}
        onCloseDoc={vi.fn()}
        activePulseHighlights={[
          {
            id: "p1",
            page: 0,
            rects: [{ left: 72, top: 72, width: 320, height: 14 }],
            kind: "agent-edit",
          },
        ]}
        persistentEditBars={[
          {
            id: "p1",
            page: 0,
            rects: [{ left: 72, top: 72, width: 320, height: 14 }],
            kind: "agent-edit",
          },
        ]}
        pulseKey={1}
        pulseDurationMs={2400}
        onReplayPulse={vi.fn()}
        composerOpen
        onComposerOpenChange={onComposerOpenChange}
        scrollToPageRequest={null}
      />,
    );

    await waitFor(() => {
      expect(screen.getByTestId("doc-text-layer-1")).toBeTruthy();
    });

    // Search triggers backend.search and displays match count.
    const findInput = screen.getByLabelText("Find in document");
    fireEvent.change(findInput, { target: { value: "Quarterly" } });
    await waitFor(() => {
      expect(screen.getByText("1 of 1")).toBeTruthy();
    });
    fireEvent.click(screen.getByLabelText("Previous match"));
    fireEvent.click(screen.getByLabelText("Next match"));
    fireEvent.keyDown(findInput, { key: "Enter", shiftKey: true });
    fireEvent.keyDown(findInput, { key: "Enter" });
    fireEvent.keyDown(findInput, { key: "Escape" });
    expect(onCloseSearch).toHaveBeenCalled();

    // Native browser drag selection syncs selected text and addresses on mouseup, then clears.
    const lineEl = screen
      .getByTestId("doc-text-layer-1")
      .querySelector<HTMLElement>("[data-foffice-line]")!;
    const range = document.createRange();
    range.setStart(lineEl.firstChild!, 0);
    range.setEnd(lineEl.firstChild!, 9);
    const sel = window.getSelection()!;
    sel.removeAllRanges();
    sel.addRange(range);
    fireEvent.mouseUp(
      screen.getByTestId("doc-page-1").parentElement!.parentElement!,
    );
    expect(onSelectBlock).toHaveBeenCalledWith(1, ["p1"], "Quarterly");
    sel.removeAllRanges();
    fireEvent.mouseUp(
      screen.getByTestId("doc-page-1").parentElement!.parentElement!,
    );
    expect(onClearSelection).toHaveBeenCalled();

    // Selection chip copy and note toggle buttons.
    fireEvent.click(screen.getByLabelText("Copy the file and address"));
    fireEvent.click(screen.getByLabelText("Add a note for agents"));
    expect(onComposerOpenChange).toHaveBeenCalledWith(false);
    fireEvent.click(screen.getByLabelText("Cancel the note"));
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));

    // Alt+Click points at the closest block address; far Alt+Click clears selection.
    const pageEl = screen.getByTestId("doc-page-1");
    vi.spyOn(pageEl, "getBoundingClientRect").mockReturnValue({
      left: 0,
      top: 0,
      width: 816,
      height: 1056,
      right: 816,
      bottom: 1056,
      x: 0,
      y: 0,
      toJSON: () => ({}),
    });
    fireEvent.click(pageEl, { altKey: true, clientX: 120, clientY: 100 });
    await waitFor(() => {
      expect(onSelectBlock).toHaveBeenCalledWith(
        1,
        ["p1"],
        "Quarterly revenue grew by 18 percent.",
      );
    });
    fireEvent.click(pageEl, { altKey: true, clientX: 800, clientY: 1040 });
    expect(onClearSelection).toHaveBeenCalled();

    // Submitting a note calls onAddAnnotation.
    const textarea = screen.getByLabelText("Note text");
    fireEvent.change(textarea, { target: { value: "Shorten this sentence" } });
    fireEvent.click(screen.getByRole("button", { name: "Add note" }));
    await waitFor(() => {
      expect(onAddAnnotation).toHaveBeenCalledWith(
        ["p1"],
        "Shorten this sentence",
      );
    });

    // Clearing selection works cleanly.
    fireEvent.click(screen.getByLabelText("Clear the selection"));
    expect(onClearSelection).toHaveBeenCalled();

    // Error state renders recovery card and copy error action.
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, "clipboard", {
      value: { writeText },
      configurable: true,
    });
    rerender(
      <HttpDocumentCanvas
        doc={makeDoc({
          docId: "d2",
          status: "error",
          error: "Corrupt archive",
        })}
        backend={backend}
        zoom={1}
        hasAgent={false}
        searchOpen={false}
        onCloseSearch={onCloseSearch}
        onCurrentPageChange={vi.fn()}
        onScrolledChange={vi.fn()}
        onSelectBlock={onSelectBlock}
        onClearSelection={onClearSelection}
        onAddAnnotation={onAddAnnotation}
        onReloadDoc={vi.fn()}
        onCloseDoc={vi.fn()}
        activePulseHighlights={[]}
        persistentEditBars={[]}
        pulseKey={0}
        pulseDurationMs={2400}
        onReplayPulse={vi.fn()}
        composerOpen={false}
        onComposerOpenChange={onComposerOpenChange}
        scrollToPageRequest={null}
      />,
    );
    expect(screen.getByText("This file cannot be shown")).toBeTruthy();
    expect(screen.getByText("Corrupt archive")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Copy error" }));
    await waitFor(() => {
      expect(writeText).toHaveBeenCalledWith("Corrupt archive");
    });
  });

  it("handles loading/missing states, empty search, scroll tracking, edge hint click, and composer shortcuts", async () => {
    const backend = makeBackend({
      search: vi.fn().mockResolvedValue([]),
    });
    const onCurrentPageChange = vi.fn();
    const onScrolledChange = vi.fn();
    const onReplayPulse = vi.fn();
    const onComposerOpenChange = vi.fn();
    const onClearSelection = vi.fn();
    const onAddAnnotation = vi.fn().mockResolvedValue(undefined);

    const { rerender } = render(
      <HttpDocumentCanvas
        doc={makeDoc({
          status: "loading",
          pages: [
            { width_pt: 612, height_pt: 792 },
            { width_pt: 612, height_pt: 792 },
          ],
          selection: { addresses: ["p1"], textPreview: "Quarterly" },
        })}
        backend={backend}
        zoom={1}
        hasAgent={false}
        searchOpen
        onCloseSearch={vi.fn()}
        onCurrentPageChange={onCurrentPageChange}
        onScrolledChange={onScrolledChange}
        onSelectBlock={vi.fn()}
        onClearSelection={onClearSelection}
        onAddAnnotation={onAddAnnotation}
        onReloadDoc={vi.fn()}
        onCloseDoc={vi.fn()}
        activePulseHighlights={[]}
        persistentEditBars={[
          {
            id: "p9",
            page: 1,
            rects: [{ left: 72, top: 600, width: 200, height: 14 }],
            kind: "agent-edit",
          },
        ]}
        pulseKey={0}
        pulseDurationMs={2400}
        onReplayPulse={onReplayPulse}
        composerOpen
        onComposerOpenChange={onComposerOpenChange}
        scrollToPageRequest={{ page: 2, seq: 1 }}
      />,
    );

    expect(screen.getByRole("progressbar")).toBeTruthy();

    // Empty search shows "None".
    fireEvent.change(screen.getByLabelText("Find in document"), {
      target: { value: "no-such-term" },
    });
    await waitFor(() => {
      expect(screen.getByText("None")).toBeTruthy();
    });

    // Ctrl+Enter submits note; Escape closes composer.
    const textarea = screen.getByLabelText("Note text");
    fireEvent.change(textarea, { target: { value: "Tighten wording" } });
    fireEvent.keyDown(textarea, { key: "Enter", ctrlKey: true });
    await waitFor(() => {
      expect(onAddAnnotation).toHaveBeenCalledWith(["p1"], "Tighten wording");
    });
    fireEvent.keyDown(textarea, { key: "Escape" });
    expect(onComposerOpenChange).toHaveBeenCalledWith(false);

    // Plain click on page clears selection instead of hijacking into block selection.
    fireEvent.click(screen.getByTestId("doc-page-1"));
    expect(onClearSelection).toHaveBeenCalled();

    // Missing banner + off-viewport edge hint click.
    const page2 = screen.getByTestId("doc-page-2");
    Object.defineProperty(page2, "offsetTop", {
      value: 1100,
      configurable: true,
    });
    const scroller = page2.parentElement!.parentElement!;
    Object.defineProperty(scroller, "clientHeight", {
      value: 400,
      configurable: true,
    });
    scroller.scrollTo = vi.fn();

    rerender(
      <HttpDocumentCanvas
        doc={makeDoc({
          status: "missing",
          rev: "rev2",
          pages: [
            { width_pt: 612, height_pt: 792 },
            { width_pt: 612, height_pt: 792 },
          ],
          selection: null,
        })}
        backend={backend}
        zoom={1}
        hasAgent
        searchOpen={false}
        onCloseSearch={vi.fn()}
        onCurrentPageChange={onCurrentPageChange}
        onScrolledChange={onScrolledChange}
        onSelectBlock={vi.fn()}
        onClearSelection={onClearSelection}
        onAddAnnotation={onAddAnnotation}
        onReloadDoc={vi.fn()}
        onCloseDoc={vi.fn()}
        activePulseHighlights={[]}
        persistentEditBars={[
          {
            id: "p9",
            page: 1,
            rects: [{ left: 72, top: 600, width: 200, height: 14 }],
            kind: "agent-edit",
          },
        ]}
        pulseKey={2}
        pulseDurationMs={2400}
        onReplayPulse={onReplayPulse}
        composerOpen={false}
        onComposerOpenChange={onComposerOpenChange}
        scrollToPageRequest={null}
      />,
    );

    expect(
      screen.getByText("report.docx was moved or deleted on disk."),
    ).toBeTruthy();
    const hintBtn = await screen.findByRole("button", {
      name: /Edited below/,
    });
    fireEvent.click(hintBtn);
    expect(onReplayPulse).toHaveBeenCalled();

    Object.defineProperty(scroller, "scrollTop", {
      value: 50,
      configurable: true,
    });
    fireEvent.scroll(scroller);
    expect(onScrolledChange).toHaveBeenCalledWith(true);
    expect(onCurrentPageChange).toHaveBeenCalled();
  });

  it("shows transient PageHud on page change and ZoomHud on zoom change with manual input", async () => {
    const onJumpToPage = vi.fn();
    const onZoomChange = vi.fn();
    const { rerender } = render(
      <div>
        <PageHud currentPage={1} pageCount={5} onJumpToPage={onJumpToPage} />
        <ZoomHud zoom={1} onZoomChange={onZoomChange} />
      </div>,
    );
    // Hidden by default at rest.
    expect(screen.queryByTestId("page-hud")).toBeNull();
    expect(screen.queryByTestId("zoom-hud")).toBeNull();

    // Appears when page and zoom change.
    rerender(
      <div>
        <PageHud currentPage={2} pageCount={5} onJumpToPage={onJumpToPage} />
        <ZoomHud zoom={1.25} onZoomChange={onZoomChange} />
      </div>,
    );
    const pageHud = await screen.findByTestId("page-hud");
    const zoomHud = await screen.findByTestId("zoom-hud");
    expect(pageHud.textContent).toContain("Page 2");
    expect(zoomHud.textContent).toContain("125%");

    // Hover keeps visible; clicking page HUD opens manual page input.
    fireEvent.mouseEnter(pageHud);
    fireEvent.click(screen.getByLabelText(/Page 2 of 5/));
    const pageInput = screen.getByLabelText("Go to page");
    fireEvent.keyDown(pageInput, { key: "Escape" });
    fireEvent.click(screen.getByLabelText(/Page 2 of 5/));
    const pageInput2 = screen.getByLabelText("Go to page");
    fireEvent.change(pageInput2, { target: { value: "4" } });
    fireEvent.submit(pageInput2.closest("form")!);
    expect(onJumpToPage).toHaveBeenCalledWith(4);
    fireEvent.click(screen.getByLabelText(/Page 2 of 5/));
    fireEvent.blur(screen.getByLabelText("Go to page"));
    fireEvent.mouseLeave(pageHud);

    // Clicking zoom HUD opens manual input + presets + +/- buttons + Escape.
    fireEvent.mouseEnter(zoomHud);
    fireEvent.click(screen.getByLabelText(/Zoom 125%/));
    fireEvent.click(screen.getByLabelText("Zoom in"));
    expect(onZoomChange).toHaveBeenCalledWith(1.35);
    expect(
      screen.getByLabelText<HTMLInputElement>("Zoom percentage").value,
    ).toBe("135");
    fireEvent.click(screen.getByLabelText("Zoom out"));
    expect(onZoomChange).toHaveBeenCalledWith(1.15);
    expect(
      screen.getByLabelText<HTMLInputElement>("Zoom percentage").value,
    ).toBe("115");
    fireEvent.click(screen.getByRole("button", { name: "150%" }));
    expect(onZoomChange).toHaveBeenCalledWith(1.5);
    fireEvent.click(screen.getByLabelText(/Zoom 125%/));
    const zoomInput = screen.getByLabelText("Zoom percentage");
    fireEvent.keyDown(zoomInput, { key: "Escape" });
    fireEvent.click(screen.getByLabelText(/Zoom 125%/));
    const zoomInput2 = screen.getByLabelText("Zoom percentage");
    fireEvent.change(zoomInput2, { target: { value: "140" } });
    fireEvent.submit(zoomInput2.closest("form")!);
    expect(onZoomChange).toHaveBeenCalledWith(1.4);
    fireEvent.click(screen.getByLabelText(/Zoom 125%/));
    fireEvent.blur(screen.getByLabelText("Zoom percentage"));
    fireEvent.mouseLeave(zoomHud);
  });

  it("auto-hides PageHud and ZoomHud after idle timeout and ignores invalid inputs", () => {
    vi.useFakeTimers();
    try {
      const onJumpToPage = vi.fn();
      const onZoomChange = vi.fn();
      const { rerender } = render(
        <div>
          <PageHud
            currentPage={1}
            pageCount={1}
            offsetTop
            onJumpToPage={onJumpToPage}
          />
          <ZoomHud zoom={1} offsetBottom onZoomChange={onZoomChange} />
        </div>,
      );
      // Single-page doc never shows PageHud even when props update.
      rerender(
        <div>
          <PageHud
            currentPage={2}
            pageCount={1}
            offsetTop
            onJumpToPage={onJumpToPage}
          />
          <ZoomHud zoom={1.5} offsetBottom onZoomChange={onZoomChange} />
        </div>,
      );
      act(() => {
        vi.advanceTimersByTime(10);
      });
      expect(screen.queryByTestId("page-hud")).toBeNull();
      const zoomHud = screen.getByTestId("zoom-hud");
      expect(zoomHud.className).toContain("bottom-14");

      // Invalid zoom input is ignored cleanly; Escape / non-Escape keydown handled.
      fireEvent.click(screen.getByLabelText(/Zoom 150%/));
      const zoomInput = screen.getByLabelText("Zoom percentage");
      fireEvent.keyDown(zoomInput, { key: "a" });
      fireEvent.change(zoomInput, { target: { value: "not-a-number" } });
      fireEvent.submit(zoomInput.closest("form")!);
      expect(onZoomChange).not.toHaveBeenCalled();

      // Auto-hides after idle timeout.
      act(() => {
        vi.advanceTimersByTime(3000);
      });
      expect(screen.queryByTestId("zoom-hud")).toBeNull();

      // Multi-page PageHud with offsetTop + invalid page + auto-hide.
      rerender(
        <PageHud
          currentPage={1}
          pageCount={3}
          offsetTop
          onJumpToPage={onJumpToPage}
        />,
      );
      rerender(
        <PageHud
          currentPage={3}
          pageCount={3}
          offsetTop
          onJumpToPage={onJumpToPage}
        />,
      );
      act(() => {
        vi.advanceTimersByTime(10);
      });
      const pageHud = screen.getByTestId("page-hud");
      expect(pageHud.className).toContain("top-16");
      fireEvent.click(screen.getByLabelText(/Page 3 of 3/));
      const pageInput = screen.getByLabelText("Go to page");
      fireEvent.keyDown(pageInput, { key: "1" });
      fireEvent.change(pageInput, { target: { value: "nope" } });
      fireEvent.submit(pageInput.closest("form")!);
      expect(onJumpToPage).not.toHaveBeenCalled();
      act(() => {
        vi.advanceTimersByTime(3000);
      });
      expect(screen.queryByTestId("page-hud")).toBeNull();
    } finally {
      vi.useRealTimers();
    }
  });

  it("computes smooth wheel zoom scale, DPI, and cursor-anchored scroll offsets", () => {
    expect(clampZoom(0.1)).toBe(0.5);
    expect(clampZoom(4)).toBe(2.5);
    expect(clampZoom(1.23456)).toBe(1.235);

    expect(wheelZoomScale(-10, 0, 800)).toBeCloseTo(Math.exp(0.1), 5);
    expect(wheelZoomScale(-100, 0, 800)).toBeCloseTo(Math.exp(0.25), 5);
    expect(wheelZoomScale(100, 0, 800)).toBeCloseTo(Math.exp(-0.25), 5);
    expect(wheelZoomScale(-1, 1, 800)).toBeCloseTo(Math.exp(0.16), 5);
    expect(wheelZoomScale(-1, 2, 800)).toBeCloseTo(Math.exp(0.25), 5);

    expect(targetRenderDpi(1, 1)).toBe(96);
    expect(targetRenderDpi(1.5, 2)).toBe(288);
    expect(targetRenderDpi(2.5, 2)).toBe(300);

    const scroller = document.createElement("div");
    const page1 = document.createElement("div");
    const page2 = document.createElement("div");
    const emptyPage = document.createElement("div");
    const makeRect = (
      left: number,
      top: number,
      width: number,
      height: number,
    ): DOMRect => ({
      left,
      top,
      width,
      height,
      right: left + width,
      bottom: top + height,
      x: left,
      y: top,
      toJSON: () => ({}),
    });

    vi.spyOn(scroller, "getBoundingClientRect").mockReturnValue(
      makeRect(0, 0, 1000, 800),
    );
    const pages = new Map<number, HTMLElement>([
      [1, page1],
      [2, page2],
      [3, emptyPage],
    ]);
    expect(captureZoomAnchor(scroller, new Map(), 500, 400)).toBeNull();

    // Zero-size pages produce no anchor.
    vi.spyOn(page1, "getBoundingClientRect").mockReturnValue(
      makeRect(0, 0, 0, 0),
    );
    vi.spyOn(page2, "getBoundingClientRect").mockReturnValue(
      makeRect(0, 0, 0, 0),
    );
    vi.spyOn(emptyPage, "getBoundingClientRect").mockReturnValue(
      makeRect(0, 0, 0, 0),
    );
    expect(captureZoomAnchor(scroller, pages, 500, 400)).toBeNull();

    // Before zoom (1x): page 1 sits at top=-68, left=100, 800x1000; page 2 sits below it.
    let p1Rect = makeRect(100, -68, 800, 1000);
    let p2Rect = makeRect(100, 948, 800, 1000);
    vi.spyOn(page1, "getBoundingClientRect").mockImplementation(() => p1Rect);
    vi.spyOn(page2, "getBoundingClientRect").mockImplementation(() => p2Rect);

    // Pointer in page 1 at (700, 400) -> normX=0.75, normY=0.468.
    const cursorAnchor = captureZoomAnchor(scroller, pages, 700, 400)!;
    expect(cursorAnchor.pageNum).toBe(1);
    expect(cursorAnchor.normX).toBeCloseTo(0.75, 5);
    expect(cursorAnchor.normY).toBeCloseTo(0.468, 5);

    // Pointer closer to page 2 in the gap picks page 2.
    expect(captureZoomAnchor(scroller, pages, 500, 944)?.pageNum).toBe(2);
    // Pointer above page 1 picks page 1.
    expect(captureZoomAnchor(scroller, pages, 500, -200)?.pageNum).toBe(1);
    // Viewport center anchor uses (500, 400).
    expect(captureViewportCenterAnchor(scroller, pages)?.viewportX).toBe(500);

    // After zoom to 2x: page 1 expands to 1600x2000 at left=24, top=-68 while scroll is still (0, 100).
    scroller.scrollLeft = 0;
    scroller.scrollTop = 100;
    p1Rect = makeRect(24, -68, 1600, 2000);
    p2Rect = makeRect(24, 1948, 1600, 2000);
    applyZoomAnchor(scroller, pages, cursorAnchor);
    // 24 + 0.75*1600 - 700 = +524; -68 + 0.468*2000 - 400 = +468.
    expect(scroller.scrollLeft).toBeCloseTo(524, 1);
    expect(scroller.scrollTop).toBeCloseTo(568, 1);

    // Missing or zero-size target page is a safe no-op.
    applyZoomAnchor(scroller, pages, { ...cursorAnchor, pageNum: 99 });
    p1Rect = makeRect(0, 0, 0, 0);
    applyZoomAnchor(scroller, pages, cursorAnchor);
    vi.spyOn(scroller, "getBoundingClientRect").mockReturnValue(
      makeRect(0, 0, 0, 0),
    );
    expect(captureViewportCenterAnchor(scroller, pages)).toBeNull();
  });

  it("handles continuous Ctrl+wheel, Safari gesture, touch pinch, and debounced DPI on HttpDocumentCanvas", async () => {
    vi.useFakeTimers();
    try {
      const backend = makeBackend();
      const onZoomChange = vi.fn();
      const makeCanvas = (zoom: number) => (
        <HttpDocumentCanvas
          doc={makeDoc()}
          backend={backend}
          zoom={zoom}
          currentPage={1}
          onZoomChange={onZoomChange}
          hasAgent={false}
          searchOpen={false}
          onCloseSearch={vi.fn()}
          onCurrentPageChange={vi.fn()}
          onScrolledChange={vi.fn()}
          onSelectBlock={vi.fn()}
          onClearSelection={vi.fn()}
          onAddAnnotation={vi.fn().mockResolvedValue(undefined)}
          onReloadDoc={vi.fn()}
          onCloseDoc={vi.fn()}
          activePulseHighlights={[]}
          persistentEditBars={[]}
          pulseKey={0}
          pulseDurationMs={2400}
          onReplayPulse={vi.fn()}
          composerOpen={false}
          onComposerOpenChange={vi.fn()}
          scrollToPageRequest={null}
        />
      );
      const { rerender } = render(makeCanvas(1));
      const pageEl = screen.getByTestId("doc-page-1");
      const scroller = pageEl.parentElement!.parentElement!;

      // Plain wheel without Ctrl/Meta is ignored.
      scroller.dispatchEvent(
        Object.assign(new Event("wheel", { cancelable: true }), {
          ctrlKey: false,
          deltaY: -10,
          deltaMode: 0,
        }),
      );
      expect(onZoomChange).not.toHaveBeenCalled();

      // Zero deltaY is ignored.
      scroller.dispatchEvent(
        Object.assign(new Event("wheel", { cancelable: true }), {
          ctrlKey: true,
          deltaY: 0,
          deltaMode: 0,
        }),
      );
      expect(onZoomChange).not.toHaveBeenCalled();

      // Smooth Ctrl+wheel zoom in and out.
      scroller.dispatchEvent(
        Object.assign(new Event("wheel", { cancelable: true }), {
          ctrlKey: true,
          deltaY: -10,
          deltaMode: 0,
          clientX: 400,
          clientY: 300,
        }),
      );
      const firstZoom = onZoomChange.mock.calls.at(-1)?.[0] as number;
      expect(firstZoom).toBeGreaterThan(1.08);
      expect(firstZoom).toBeLessThan(1.13);

      // Rapid second tick accumulates smoothly against wantedZoomRef before rerender.
      scroller.dispatchEvent(
        Object.assign(new Event("wheel", { cancelable: true }), {
          ctrlKey: true,
          deltaY: -10,
          deltaMode: 0,
          clientX: 400,
          clientY: 300,
        }),
      );
      const secondZoom = onZoomChange.mock.calls.at(-1)?.[0] as number;
      expect(secondZoom).toBeGreaterThan(firstZoom);

      // Rerendering at 2x debounces DPI upgrade by 150ms, and zooming back out keeps the sharper DPI.
      rerender(makeCanvas(2));
      expect(pageEl.querySelector("img")?.getAttribute("src")).toContain(
        "dpi=96",
      );
      act(() => {
        vi.advanceTimersByTime(160);
      });
      const imgsAfterZoomIn = pageEl.querySelectorAll("img");
      expect(imgsAfterZoomIn.length).toBe(2);
      expect(imgsAfterZoomIn[1]?.getAttribute("src")).toContain("dpi=192");
      // Once incoming image finishes decoding, it promotes without ever clearing the base image.
      await act(async () => {
        fireEvent.load(imgsAfterZoomIn[1]!);
        await Promise.resolve();
      });
      expect(pageEl.querySelectorAll("img").length).toBe(1);
      expect(pageEl.querySelector("img")?.getAttribute("src")).toContain(
        "dpi=192",
      );

      // Zooming OUT to 0.75x keeps the already-loaded 192dpi bitmap (zero downgrade/swap).
      rerender(makeCanvas(0.75));
      act(() => {
        vi.advanceTimersByTime(200);
      });
      expect(pageEl.querySelectorAll("img").length).toBe(1);
      expect(pageEl.querySelector("img")?.getAttribute("src")).toContain(
        "dpi=192",
      );

      // Zoom back to 2x for Safari / touch gesture assertions below.
      rerender(makeCanvas(2));
      act(() => {
        vi.advanceTimersByTime(10);
      });

      // Safari gesturestart / gesturechange / gestureend.
      scroller.dispatchEvent(
        Object.assign(new Event("gesturestart", { cancelable: true }), {
          scale: 1,
          clientX: 400,
          clientY: 300,
        }),
      );
      scroller.dispatchEvent(
        Object.assign(new Event("gesturechange", { cancelable: true }), {
          scale: 0.75,
          clientX: 400,
          clientY: 300,
        }),
      );
      expect(onZoomChange.mock.calls.at(-1)?.[0]).toBeCloseTo(1.5, 2);
      scroller.dispatchEvent(
        Object.assign(new Event("gestureend", { cancelable: true }), {
          scale: 0.75,
          clientX: 400,
          clientY: 300,
        }),
      );

      // 2-finger touch pinch (single touch ignored).
      scroller.dispatchEvent(
        Object.assign(new Event("touchstart", { cancelable: true }), {
          touches: [{ clientX: 100, clientY: 100 }],
        }),
      );
      scroller.dispatchEvent(
        Object.assign(new Event("touchstart", { cancelable: true }), {
          touches: [
            { clientX: 100, clientY: 200 },
            { clientX: 200, clientY: 200 },
          ],
        }),
      );
      scroller.dispatchEvent(
        Object.assign(new Event("touchmove", { cancelable: true }), {
          touches: [
            { clientX: 50, clientY: 200 },
            { clientX: 250, clientY: 200 },
          ],
        }),
      );
      expect(onZoomChange.mock.calls.at(-1)?.[0]).toBe(2.5);
      scroller.dispatchEvent(
        Object.assign(new Event("touchend", { cancelable: true }), {
          touches: [],
        }),
      );
    } finally {
      vi.useRealTimers();
    }
  });

  it("double-buffers CrispPageImage via img.decode() and ignores stale loads", async () => {
    const { container, rerender } = render(
      <CrispPageImage
        src="/p1?dpi=96"
        alt="Page 1"
        widthPx={612}
        heightPx={792}
      />,
    );
    expect(container.querySelectorAll("img").length).toBe(1);

    rerender(
      <CrispPageImage
        src="/p1?dpi=192"
        alt="Page 1"
        widthPx={1224}
        heightPx={1584}
      />,
    );
    const imgs = container.querySelectorAll("img");
    expect(imgs.length).toBe(2);
    const pendingImg = imgs[1]!;
    let resolveDecode!: () => void;
    pendingImg.decode = vi.fn(
      () =>
        new Promise<void>((resolve) => {
          resolveDecode = resolve;
        }),
    );
    fireEvent.load(pendingImg);
    // Base image stays visible while decode() is in flight.
    expect(container.querySelectorAll("img").length).toBe(2);
    resolveDecode();
    await waitFor(() => {
      expect(container.querySelectorAll("img").length).toBe(1);
    });
    expect(container.querySelector("img")?.getAttribute("src")).toBe(
      "/p1?dpi=192",
    );
  });
});
