import { createRef } from "react";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { FOfficeDocsElement } from "@f-office/docs";
import {
  DocsCanvas,
  DocsDialogs,
  DocsMark,
  DocsOpenButton,
  DocsProvider,
  DocsThemeButton,
  DocsTitle,
  FOfficeDocs,
  useDocs,
} from "../src/index.js";
import { leavePage, SilentWorker } from "./page-mount.js";

afterEach(leavePage);

describe("<FOfficeDocs /> headless React 19 wrapper", () => {
  it("mounts <f-office-docs>, forwards ref and props, and wires custom events with cleanup", async () => {
    const worker = new SilentWorker();
    FOfficeDocsElement.createWorker = () => worker;
    const openSource = vi
      .spyOn(FOfficeDocsElement.prototype, "openSource")
      .mockResolvedValue(undefined);
    const applyZoom = vi
      .spyOn(FOfficeDocsElement.prototype, "applyZoomSetting")
      .mockImplementation(() => undefined);
    const setHighlights = vi
      .spyOn(FOfficeDocsElement.prototype, "setDocsHighlights")
      .mockImplementation(() => undefined);

    const onOpen = vi.fn();
    const onViewChange = vi.fn();
    const onPageChange = vi.fn();
    const onOutlineChange = vi.fn();
    const onSelectionChange = vi.fn();
    const onMenu = vi.fn();
    const onError = vi.fn();
    const fontSource = vi.fn(() => Promise.resolve([]));
    const ref = createRef<FOfficeDocsElement | null>();
    const file = new File(["docx"], "sample.docx");

    const { unmount } = render(
      <FOfficeDocs
        ref={ref}
        source={file}
        zoom="fit-width"
        target="word-win"
        readOnly={false}
        outlineOpen={true}
        fontSource={fontSource}
        moduleUrls={{
          module: "pkg/mod.js",
          wasm: "pkg/mod.wasm",
          dictionaries: "pkg/dict.postcard",
        }}
        highlights={[
          { page: 0, rects: [{ left: 0, top: 0, width: 10, height: 10 }] },
        ]}
        onOpen={onOpen}
        onViewChange={onViewChange}
        onPageChange={onPageChange}
        onOutlineChange={onOutlineChange}
        onSelectionChange={onSelectionChange}
        onMenu={onMenu}
        onError={onError}
      />,
    );

    const el = ref.current;
    expect(el).toBeInstanceOf(FOfficeDocsElement);
    expect(el!.getAttribute("module")).toBe("pkg/mod.js");
    expect(el!.getAttribute("wasm")).toBe("pkg/mod.wasm");
    expect(el!.getAttribute("dictionaries")).toBe("pkg/dict.postcard");
    expect(el!.fontSource).toBe(fontSource);
    await waitFor(() => {
      expect(openSource).toHaveBeenCalledWith(file, undefined);
    });
    expect(applyZoom).toHaveBeenCalledWith("fit-width");
    expect(setHighlights).toHaveBeenCalledTimes(1);

    el!.dispatchEvent(
      new CustomEvent("open", {
        detail: { pageCount: 3, zoomSteps: [1], headings: 1 },
      }),
    );
    el!.dispatchEvent(
      new CustomEvent("viewchange", {
        detail: { zoom: "fixed", factor: 1.25, place: null },
      }),
    );
    el!.dispatchEvent(new CustomEvent("pagechange", { detail: { page: 2 } }));
    el!.dispatchEvent(
      new CustomEvent("outlinechange", { detail: { open: false } }),
    );
    el!.dispatchEvent(
      new CustomEvent("selectionchange", { detail: { selected: true } }),
    );
    el!.dispatchEvent(
      new CustomEvent("error", { detail: { message: "boom" } }),
    );
    const menuEvent = new CustomEvent("menu", {
      detail: { x: 10, y: 20, link: null, selected: true },
      cancelable: true,
    });
    el!.dispatchEvent(menuEvent);

    expect(onOpen).toHaveBeenCalledWith({
      pageCount: 3,
      zoomSteps: [1],
      headings: 1,
    });
    expect(onViewChange).toHaveBeenCalledWith({
      zoom: "fixed",
      factor: 1.25,
      place: null,
    });
    expect(onPageChange).toHaveBeenCalledWith({ page: 2 });
    expect(onOutlineChange).toHaveBeenCalledWith({ open: false });
    expect(onSelectionChange).toHaveBeenCalledWith({ selected: true });
    expect(onError).toHaveBeenCalledWith({ message: "boom" });
    expect(onMenu).toHaveBeenCalledWith({
      x: 10,
      y: 20,
      link: null,
      selected: true,
    });
    expect(menuEvent.defaultPrevented).toBe(true);

    unmount();
    expect(ref.current).toBeNull();
    expect(worker.sent).toContain("terminate");
  });

  it("supports function refs with cleanup and leaves menu uncanceled when onMenu is omitted", () => {
    const worker = new SilentWorker();
    FOfficeDocsElement.createWorker = () => worker;
    const cleanupSpy = vi.fn();
    let seen: FOfficeDocsElement | null = null;
    const { unmount } = render(
      <FOfficeDocs
        ref={(el) => {
          seen = el;
          return cleanupSpy;
        }}
      />,
    );
    expect(seen).toBeInstanceOf(FOfficeDocsElement);
    const menuEvent = new CustomEvent("menu", {
      detail: { x: 0, y: 0, link: null, selected: false },
      cancelable: true,
    });
    seen!.dispatchEvent(menuEvent);
    expect(menuEvent.defaultPrevented).toBe(false);
    unmount();
    expect(cleanupSpy).toHaveBeenCalledTimes(1);
  });
});

describe("<DocsProvider> composable custom header", () => {
  it("supports custom host navigation and controlled theme without site-specific props", async () => {
    const worker = new SilentWorker();
    FOfficeDocsElement.createWorker = () => worker;
    vi.spyOn(FOfficeDocsElement.prototype, "open").mockResolvedValue(1);
    const onThemeChange = vi.fn();
    const user = userEvent.setup();

    function StatusBadge() {
      const { state } = useDocs();
      return <span data-testid="doc-theme">{state.theme}</span>;
    }

    render(
      <DocsProvider
        keeper={null}
        readUrlParams={false}
        theme="dark"
        onThemeChange={onThemeChange}
        applyDocumentTheme={false}
      >
        <header>
          <a href="/">
            <DocsMark alt="Home" />
          </a>
          <DocsTitle fallback="Custom Host" />
          <StatusBadge />
          <DocsThemeButton />
          <DocsOpenButton />
        </header>
        <DocsCanvas />
        <DocsDialogs />
      </DocsProvider>,
    );

    expect(
      screen.getByRole("link", { name: "Home" }).getAttribute("href"),
    ).toBe("/");
    expect(screen.getByRole("heading", { name: "Custom Host" })).toBeDefined();
    expect(screen.getByTestId("doc-theme").textContent).toBe("dark");
    expect(document.documentElement.dataset["theme"]).toBeUndefined();
    expect(document.title).toBe("");

    await user.click(screen.getByRole("button", { name: "Theme: Dark" }));
    expect(onThemeChange).toHaveBeenCalledWith("system");
  });

  it("supports initialFile, fontFolderUrl, custom moduleUrls, and Edit/Zoom commands via useDocs", async () => {
    const worker = new SilentWorker();
    FOfficeDocsElement.createWorker = () => worker;
    const open = vi
      .spyOn(FOfficeDocsElement.prototype, "open")
      .mockResolvedValue(1);
    const copy = vi
      .spyOn(FOfficeDocsElement.prototype, "copyText")
      .mockImplementation(() => undefined);
    const selectAll = vi
      .spyOn(FOfficeDocsElement.prototype, "selectAll")
      .mockImplementation(() => undefined);
    const setZoom = vi
      .spyOn(FOfficeDocsElement.prototype, "setZoom")
      .mockImplementation(() => undefined);
    const user = userEvent.setup();
    const initial = new File(["bytes"], "initial.docx");

    function CommandButtons() {
      const { calls } = useDocs();
      return (
        <div>
          <button type="button" onClick={() => calls.run("copy")}>
            Run copy
          </button>
          <button type="button" onClick={() => calls.run("select-all")}>
            Run select-all
          </button>
          <button type="button" onClick={() => calls.run("actual-size")}>
            Run actual-size
          </button>
        </div>
      );
    }

    const { container } = render(
      <DocsProvider
        keeper={null}
        readUrlParams={false}
        initialFile={initial}
        fontFolderUrl="fonts/"
        moduleUrls={{
          module: "pkg/mod.js",
          wasm: "pkg/mod.wasm",
          dictionaries: "pkg/dict.postcard",
        }}
      >
        <CommandButtons />
        <DocsCanvas />
      </DocsProvider>,
    );

    await waitFor(() => {
      expect(open).toHaveBeenCalledWith(expect.anything(), "initial.docx");
    });
    const el = container.querySelector("f-office-docs");
    expect(el?.getAttribute("module")).toBe("pkg/mod.js");
    await user.click(screen.getByRole("button", { name: "Run copy" }));
    await user.click(screen.getByRole("button", { name: "Run select-all" }));
    await user.click(screen.getByRole("button", { name: "Run actual-size" }));
    expect(copy).toHaveBeenCalledWith(null);
    expect(selectAll).toHaveBeenCalledTimes(1);
    expect(setZoom).toHaveBeenCalledWith("fixed", 1);
  });

  it("throws a clear error when useDocs is called outside DocsProvider", () => {
    function Orphan() {
      useDocs();
      return null;
    }
    expect(() => render(<Orphan />)).toThrow(
      "useDocs must be used inside a <DocsProvider>",
    );
  });
});
