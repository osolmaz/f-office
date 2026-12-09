import { fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { FOfficeDocsElement } from "@f-office/docs";
import { pageLinkElement } from "@f-office/docs/chrome";
import { must } from "./fake.js";
import { files, leavePage, shown } from "./page-mount.js";

function key(target: Element, init: KeyboardEventInit): boolean {
  const event = new KeyboardEvent("keydown", {
    bubbles: true,
    cancelable: true,
    composed: true,
    ...init,
  });
  target.dispatchEvent(event);
  return event.defaultPrevented;
}

const ctrl = (letter: string) => ({ key: letter, ctrlKey: true });

afterEach(leavePage);

describe("DocsMenuBar and keyboard commands", () => {
  it("runs table shortcuts globally and yields unavailable or dialog keys to browser", async () => {
    const { viewer, picker, open, menu } = shown();
    const click = vi
      .spyOn(picker(), "click")
      .mockImplementation(() => undefined);
    const find = vi
      .spyOn(FOfficeDocsElement.prototype, "find")
      .mockImplementation(() => undefined);
    expect(key(document.body, ctrl("o"))).toBe(true);
    expect(click).toHaveBeenCalledTimes(1);
    const theme = screen.getByRole("button", { name: "Theme: System" });
    expect(key(theme, ctrl("f"))).toBe(false);
    fireEvent.drop(viewer(), {
      dataTransfer: { files: files("report.docx") },
    });
    await waitFor(() => {
      expect(open).toHaveBeenCalled();
    });
    expect(key(theme, ctrl("f"))).toBe(true);
    expect(find).toHaveBeenCalledTimes(1);
    const select = document.createElement("select");
    document.body.appendChild(select);
    try {
      expect(key(select, ctrl("f"))).toBe(false);
      expect(key(select, ctrl("o"))).toBe(true);
    } finally {
      select.remove();
    }
    expect(click).toHaveBeenCalledTimes(2);
    await menu("Tools", "Advanced settings…");
    const dialog = await screen.findByRole("dialog");
    expect(key(dialog, ctrl("o"))).toBe(false);
    expect(click).toHaveBeenCalledTimes(2);
    expect(find).toHaveBeenCalledTimes(1);
  });

  it("provides one-tab-stop menubar with shortcuts and selection-aware Copy", async () => {
    const { viewer, user, open } = shown();
    const title = (name: string) => screen.getByRole("menuitem", { name });
    const bar = screen.getByRole("menubar", { name: "Menus" });
    expect(bar.getAttribute("tabindex")).toBe("0");
    for (const name of ["File", "Edit", "View", "Tools", "Help"]) {
      expect(title(name).getAttribute("tabindex")).toBe("-1");
    }
    fireEvent.drop(viewer(), {
      dataTransfer: { files: files("report.docx") },
    });
    await waitFor(() => {
      expect(open).toHaveBeenCalled();
    });
    await user.click(title("File"));
    const openItem = await screen.findByRole("menuitem", { name: "Open…" });
    expect(openItem.textContent).toBe("Open…Ctrl+O");
    expect(openItem.getAttribute("aria-keyshortcuts")).toBe("Control+O");
    await user.hover(title("Edit"));
    const copy = await screen.findByRole("menuitem", { name: "Copy" });
    expect(copy.getAttribute("aria-disabled")).toBe("true");
    viewer().dispatchEvent(
      new CustomEvent("selectionchange", { detail: { selected: true } }),
    );
    await waitFor(() => {
      expect(copy.getAttribute("aria-disabled")).toBeNull();
    });
    await user.keyboard("{ArrowRight}");
    expect(
      await screen.findByRole("menuitemcheckbox", { name: "Outline" }),
    ).toBeDefined();
    await user.keyboard("{Escape}");
    await waitFor(() => {
      expect(document.activeElement).toBe(title("View"));
    });
  });

  it("prints via File > Print and Ctrl+P when a document is open", async () => {
    const { viewer, user, open, menu } = shown();
    const pdf = vi
      .spyOn(FOfficeDocsElement.prototype, "pdf")
      .mockResolvedValue(new ArrayBuffer(4));
    const prints = () => document.querySelectorAll("iframe.print-frame");
    await user.click(screen.getByRole("menuitem", { name: "File" }));
    const item = await screen.findByRole("menuitem", { name: "Print…" });
    expect(item.getAttribute("aria-disabled")).toBe("true");
    expect(item.getAttribute("aria-keyshortcuts")).toBe("Control+P");
    await user.keyboard("{Escape}");
    expect(key(document.body, ctrl("p"))).toBe(false);
    fireEvent.drop(viewer(), {
      dataTransfer: { files: files("report.docx") },
    });
    await waitFor(() => {
      expect(open).toHaveBeenCalled();
    });
    await menu("File", "Print…");
    await waitFor(() => {
      expect(prints()).toHaveLength(1);
    });
    expect(key(document.body, ctrl("p"))).toBe(true);
    await waitFor(() => {
      expect(pdf).toHaveBeenCalledTimes(2);
    });
    for (const frame of prints()) {
      frame.remove();
    }
  });

  it("handles idle scroll keys and restores focus to pages after dialogs close", async () => {
    const { user } = shown();
    const scroll = vi
      .spyOn(FOfficeDocsElement.prototype, "scrollByKey")
      .mockReturnValue(true);
    const focus = vi.spyOn(FOfficeDocsElement.prototype, "focus");
    expect(key(document.body, { key: " ", shiftKey: true })).toBe(true);
    expect(scroll).toHaveBeenLastCalledWith(" ", true);
    expect(focus).toHaveBeenCalledTimes(1);
    expect(key(document.body, { key: "End", altKey: true })).toBe(false);
    const theme = screen.getByRole("button", { name: "Theme: System" });
    expect(key(theme, { key: " " })).toBe(false);
    scroll.mockReturnValue(false);
    expect(key(document.body, { key: "x" })).toBe(false);
    await user.click(screen.getByRole("menuitem", { name: "Help" }));
    await user.keyboard("{ArrowDown}{Enter}");
    expect(await screen.findByRole("dialog")).toBeDefined();
    focus.mockClear();
    await user.keyboard("{Escape}");
    await waitFor(() => {
      expect(focus).toHaveBeenCalled();
    });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("navigates menus and submenus with keyboard arrows, Home, End, and typeahead", async () => {
    const { viewer, user, open } = shown();
    fireEvent.drop(viewer(), {
      dataTransfer: { files: files("report.docx") },
    });
    await waitFor(() => {
      expect(open).toHaveBeenCalled();
    });
    viewer().dispatchEvent(
      new CustomEvent("outlinechange", { detail: { open: true } }),
    );
    const focused = () => document.activeElement?.textContent;
    await user.click(screen.getByRole("menuitem", { name: "View" }));
    await user.keyboard("{ArrowDown}");
    expect(focused()).toBe("Outline");
    const outline = screen.getByRole("menuitemcheckbox", { name: "Outline" });
    expect(outline.getAttribute("aria-checked")).toBe("true");
    await user.keyboard("{End}");
    expect(focused()).toBe("Theme");
    await user.keyboard("{Home}");
    expect(focused()).toBe("Outline");
    await user.keyboard("f");
    expect(focused()).toBe("Fonts");
    await user.keyboard("{ArrowRight}");
    await waitFor(() => {
      expect(focused()).toBe("Open fonts");
    });
    const fonts = screen.getByRole("menuitemradio", { name: "Open fonts" });
    expect(fonts.getAttribute("aria-checked")).toBe("true");
    await user.keyboard("{ArrowLeft}");
    await waitFor(() => {
      expect(focused()).toBe("Fonts");
    });
    await user.click(document.body);
    await waitFor(() => {
      expect(screen.queryByRole("menu")).toBeNull();
    });
  });

  it("restores focus to a page link after context menu closes, or falls back to pages", async () => {
    const { viewer, user } = shown();
    const root = must(viewer().shadowRoot);
    const link = {
      target: {
        kind: "external" as const,
        address: "https://example.com/",
      },
      tooltip: null,
      text: "Example",
      boxes: [{ left: 0.1, top: 0.1, width: 0.2, height: 0.05 }],
    };
    const linkEl = must(pageLinkElement(link, () => undefined));
    root.append(linkEl);
    const ask = () => {
      const detail = {
        x: 40,
        y: 50,
        link: { target: link.target, tooltip: link.tooltip },
        selected: false,
      };
      viewer().dispatchEvent(
        new CustomEvent("menu", { detail, cancelable: true }),
      );
    };
    linkEl.focus();
    ask();
    await screen.findByRole("menuitem", { name: "Open link" });
    await user.keyboard("{Escape}");
    await waitFor(() => {
      expect(root.activeElement).toBe(linkEl);
    });
    const pages = vi.spyOn(FOfficeDocsElement.prototype, "focus");
    ask();
    await screen.findByRole("menuitem", { name: "Open link" });
    linkEl.remove();
    await user.keyboard("{Escape}");
    await waitFor(() => {
      expect(pages).toHaveBeenCalled();
    });
  });
});
