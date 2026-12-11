import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { FOfficeDocsElement } from "@f-office/docs";
import { DocsCanvas } from "../src/docs-canvas.js";
import { DocsProvider, useDocs } from "../src/docs-provider.js";
import { must } from "./fake.js";
import { files, leavePage, SilentWorker } from "./page-mount.js";

beforeEach(() => {
  FOfficeDocsElement.createWorker = () => new SilentWorker();
});

afterEach(leavePage);

function EmptyProbe() {
  const { state } = useDocs();
  return <output>{state.empty ? "empty" : "content"}</output>;
}

describe("DocsCanvas emptyDocument", () => {
  it("puts the hint in the viewer's slot and follows whether the open document is empty", async () => {
    const open = vi
      .spyOn(FOfficeDocsElement.prototype, "open")
      .mockResolvedValue(1);
    render(
      <DocsProvider keeper={null} readUrlParams={false}>
        <EmptyProbe />
        <DocsCanvas emptyDocument={<p>Your agent writes here.</p>} />
      </DocsProvider>,
    );
    const viewer = must(
      document.querySelector<FOfficeDocsElement>("f-office-docs"),
    );
    const hint = must(viewer.querySelector('[slot="empty-document"]'));
    expect(hint.parentElement).toBe(viewer);
    expect(hint.textContent).toBe("Your agent writes here.");
    expect(screen.getByRole("status").textContent).toBe("content");
    fireEvent.drop(viewer, { dataTransfer: { files: files("new.docx") } });
    await waitFor(() => {
      expect(open).toHaveBeenCalled();
    });
    act(() => {
      viewer.dispatchEvent(
        new CustomEvent("open", {
          detail: {
            pageCount: 1,
            zoomSteps: [1],
            headings: 0,
            complete: true,
            empty: true,
          },
        }),
      );
    });
    expect(screen.getByRole("status").textContent).toBe("empty");
    act(() => {
      viewer.dispatchEvent(
        new CustomEvent("pageschange", {
          detail: { pageCount: 1, headings: 0, complete: true, empty: false },
        }),
      );
    });
    expect(screen.getByRole("status").textContent).toBe("content");
  });

  it("adds nothing to the viewer without a hint", () => {
    render(
      <DocsProvider keeper={null} readUrlParams={false}>
        <DocsCanvas />
      </DocsProvider>,
    );
    const viewer = must(document.querySelector("f-office-docs"));
    expect(viewer.children).toHaveLength(0);
  });
});
