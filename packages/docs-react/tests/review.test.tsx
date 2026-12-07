import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as docsPkg from "@f-office/docs";
import type { CommentInfo, Revision } from "@f-office/docs";
import { FOfficeDocs } from "../src/f-office-docs.js";
import { MarkupModeSwitcher } from "../src/markup-mode-switcher.js";
import {
  acceptAllRevisionsOp,
  acceptRevisionOp,
  applyReviewOperations,
  buildCommentThreads,
  collectReviewAuthors,
  deleteCommentOp,
  groupReviewItems,
  highlightForBox,
  markupModeLabel,
  rejectAllRevisionsOp,
  rejectRevisionOp,
  replyCommentOp,
  revisionKindLabel,
  toggleResolveCommentOp,
} from "../src/review-actions.js";
import { ReviewSidebar } from "../src/review-sidebar.js";
import { MemorySlots, must } from "./fake.js";
import { files, leavePage, shown, SilentWorker } from "./page-mount.js";
import { Keeper } from "../src/keep.js";

const SAMPLE_REVISIONS: Revision[] = [
  {
    id: "1",
    kind: "insert",
    author: "Alice",
    date: "2026-12-07T00:00:00Z",
    address: "p1",
    text: "five (5) years",
    boxes: [{ page: 0, left: 72, top: 140, width: 84, height: 14 }],
  },
  {
    id: "2",
    kind: "delete",
    author: "Bob",
    date: "not-a-date",
    address: "p2",
    text: "two (2) years",
    boxes: [{ page: 1, left: 72, top: 220, width: 80, height: 14 }],
  },
  {
    id: "3",
    kind: "format-change",
    author: "",
    date: null,
    address: null,
    text: "",
    boxes: [],
  },
];

const SAMPLE_COMMENTS: CommentInfo[] = [
  {
    id: "10",
    parentId: null,
    author: "Alice",
    initials: "AL",
    date: "2026-12-07T01:00:00Z",
    text: "Please confirm the extended term.",
    anchorAddress: "p1",
    anchorText: "five (5) years",
    resolved: false,
    boxes: [{ page: 0, left: 72, top: 140, width: 84, height: 14 }],
  },
  {
    id: "11",
    parentId: "10",
    author: "Bob",
    initials: "BO",
    date: "2026-12-07T02:00:00Z",
    text: "Confirmed by legal.",
    anchorAddress: "p1",
    anchorText: null,
    resolved: false,
    boxes: [],
  },
  {
    id: "12",
    parentId: null,
    author: "Carol",
    initials: null,
    date: null,
    text: "Typo fixed earlier.",
    anchorAddress: "p3",
    anchorText: null,
    resolved: true,
    boxes: [{ page: 1, left: 90, top: 300, width: 40, height: 12 }],
  },
];

afterEach(() => {
  cleanup();
  leavePage();
});

describe("review-actions", () => {
  it("formats markup modes, revision kinds, highlights, and operations", () => {
    expect(markupModeLabel("no-markup")).toBe("No Markup");
    expect(markupModeLabel("simple-markup")).toBe("Simple Markup");
    expect(markupModeLabel("all-markup")).toBe("All Markup");
    expect(markupModeLabel("original")).toBe("Original");

    expect(revisionKindLabel("insert")).toBe("Inserted");
    expect(revisionKindLabel("delete")).toBe("Deleted");
    expect(revisionKindLabel("format-change")).toBe("Formatting");
    expect(revisionKindLabel("row-delete")).toBe("Row deleted");

    const revHighlight = highlightForBox(
      "revision:1",
      { page: 0, left: 10, top: 20, width: 30, height: 12 },
      "revision",
    );
    expect(revHighlight.kind).toBe("review-revision");
    expect(revHighlight.page).toBe(0);

    const commentHighlight = highlightForBox(
      "comment:10",
      { page: 2, left: 5, top: 6, width: 7, height: 8 },
      "comment",
    );
    expect(commentHighlight.kind).toBe("review-comment");
    expect(commentHighlight.page).toBe(2);

    expect(acceptRevisionOp("1")).toEqual({
      op: "accept",
      at: "revision:1",
    });
    expect(rejectRevisionOp("2")).toEqual({
      op: "reject",
      at: "revision:2",
    });
    expect(acceptAllRevisionsOp()).toEqual({
      op: "accept",
      at: "revisions",
    });
    expect(rejectAllRevisionsOp()).toEqual({
      op: "reject",
      at: "revisions",
    });
    expect(replyCommentOp("10", "Agreed", "Lead")).toEqual({
      op: "add",
      at: "comment:10",
      comment: { author: "Lead", value: "Agreed" },
    });
    expect(toggleResolveCommentOp("10", true)).toEqual({
      op: "replace",
      at: "comment:10",
      resolved: true,
    });
    expect(deleteCommentOp("10")).toEqual({
      op: "remove",
      at: "comment:10",
    });
  });

  it("builds nested comment threads, collects sorted authors, and groups by page", () => {
    const deepComments: CommentInfo[] = [
      ...SAMPLE_COMMENTS,
      {
        id: "13",
        parentId: "11",
        author: "Alice",
        initials: null,
        date: null,
        text: "Thanks!",
        anchorAddress: null,
        anchorText: null,
        resolved: false,
        boxes: [],
      },
    ];
    const threads = buildCommentThreads(deepComments);
    expect(threads).toHaveLength(2);
    expect(threads[0]?.root.id).toBe("10");
    expect(threads[0]?.replies.map((r) => r.id)).toEqual(["11", "13"]);

    expect(collectReviewAuthors(SAMPLE_REVISIONS, SAMPLE_COMMENTS)).toEqual([
      "Alice",
      "Bob",
      "Carol",
    ]);

    const allGroups = groupReviewItems(SAMPLE_REVISIONS, SAMPLE_COMMENTS, {
      kind: "all",
      author: "",
      showResolved: true,
    });
    expect(allGroups.map((g) => g.page)).toEqual([0, 1, null]);

    const openOnly = groupReviewItems(SAMPLE_REVISIONS, SAMPLE_COMMENTS, {
      kind: "comments",
      author: "",
      showResolved: false,
    });
    expect(openOnly).toHaveLength(1);
    expect(openOnly[0]?.threads.map((t) => t.root.id)).toEqual(["10"]);

    const bobOnly = groupReviewItems(SAMPLE_REVISIONS, SAMPLE_COMMENTS, {
      kind: "all",
      author: "Bob",
      showResolved: true,
    });
    expect(bobOnly.map((g) => g.page)).toEqual([0, 1]);
    expect(bobOnly[0]?.threads[0]?.root.id).toBe("10");
    expect(bobOnly[1]?.revisions[0]?.id).toBe("2");
  });

  it("delegates applyReviewOperations to init + applyEdits", async () => {
    const out = new Uint8Array([1, 2, 3]);
    const initSpy = vi.spyOn(docsPkg, "init").mockResolvedValue(undefined);
    const spy = vi.spyOn(docsPkg, "applyEdits").mockReturnValue({
      docx: out,
      warnings: [],
    });
    const result = await applyReviewOperations(new Uint8Array([9]), [
      acceptAllRevisionsOp(),
    ]);
    expect(initSpy).toHaveBeenCalledOnce();
    expect(spy).toHaveBeenCalledOnce();
    expect(result).toBe(out);
  });
});

describe("MarkupModeSwitcher", () => {
  it("opens menu, reflects active mode, and selects another mode", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(<MarkupModeSwitcher value="no-markup" onChange={onChange} />);

    const trigger = screen.getByRole("button", {
      name: "Markup mode: No Markup",
    });
    await user.click(trigger);

    const menu = screen.getByRole("menu", { name: "Markup mode" });
    expect(
      within(menu)
        .getByRole("menuitemradio", { name: /No Markup/i })
        .getAttribute("aria-checked"),
    ).toBe("true");

    await user.click(
      within(menu).getByRole("menuitemradio", { name: /All Markup/i }),
    );
    expect(onChange).toHaveBeenCalledWith("all-markup");
  });
});

describe("ReviewSidebar", () => {
  it("groups items by page, filters by kind/author/resolved, and wires all actions", async () => {
    const user = userEvent.setup();
    const onMarkupModeChange = vi.fn();
    const onSelectRevision = vi.fn();
    const onSelectComment = vi.fn();
    const onAcceptRevision = vi.fn();
    const onRejectRevision = vi.fn();
    const onAcceptAll = vi.fn();
    const onRejectAll = vi.fn();
    const onReplyComment = vi.fn();
    const onToggleResolveComment = vi.fn();
    const onDeleteComment = vi.fn();
    const onClose = vi.fn();

    render(
      <ReviewSidebar
        revisions={SAMPLE_REVISIONS}
        comments={SAMPLE_COMMENTS}
        markupMode="all-markup"
        activeItemId="revision:1"
        onMarkupModeChange={onMarkupModeChange}
        onSelectRevision={onSelectRevision}
        onSelectComment={onSelectComment}
        onAcceptRevision={onAcceptRevision}
        onRejectRevision={onRejectRevision}
        onAcceptAll={onAcceptAll}
        onRejectAll={onRejectAll}
        onReplyComment={onReplyComment}
        onToggleResolveComment={onToggleResolveComment}
        onDeleteComment={onDeleteComment}
        onClose={onClose}
      />,
    );

    expect(screen.getByText("3 changes · 3 comments")).not.toBeNull();
    expect(screen.getByRole("region", { name: "Page 1" })).not.toBeNull();
    expect(screen.getByRole("region", { name: "Page 2" })).not.toBeNull();
    expect(screen.getByRole("region", { name: "Document" })).not.toBeNull();

    // Select revision & comment
    await user.click(screen.getByText("five (5) years", { selector: "p" }));
    expect(onSelectRevision).toHaveBeenCalledWith(SAMPLE_REVISIONS[0]);

    await user.click(screen.getByText("Please confirm the extended term."));
    expect(onSelectComment).toHaveBeenCalledWith(SAMPLE_COMMENTS[0]);

    // Accept / Reject single + bulk
    await user.click(screen.getByRole("button", { name: "Accept change 1" }));
    expect(onAcceptRevision).toHaveBeenCalledWith("1");

    await user.click(screen.getByRole("button", { name: "Reject change 2" }));
    expect(onRejectRevision).toHaveBeenCalledWith("2");

    await user.click(screen.getByRole("button", { name: "Accept all" }));
    expect(onAcceptAll).toHaveBeenCalledOnce();

    await user.click(screen.getByRole("button", { name: "Reject all" }));
    expect(onRejectAll).toHaveBeenCalledOnce();

    // Reply composer: Enter submits, Escape cancels
    await user.click(
      screen.getByRole("button", { name: "Reply to comment 10" }),
    );
    const replyBox = screen.getByRole("textbox", {
      name: "Reply text for comment 10",
    });
    await user.type(replyBox, "Looks good{Enter}");
    expect(onReplyComment).toHaveBeenCalledWith("10", "Looks good");

    // Re-open reply composer and cancel with Escape
    await user.click(
      screen.getByRole("button", { name: "Reply to comment 10" }),
    );
    const secondBox = screen.getByRole("textbox", {
      name: "Reply text for comment 10",
    });
    await user.type(secondBox, "draft{Escape}");
    expect(
      screen.queryByRole("textbox", { name: "Reply text for comment 10" }),
    ).toBeNull();

    // Resolve / Reopen & Delete
    await user.click(
      screen.getByRole("button", { name: "Resolve comment 10" }),
    );
    expect(onToggleResolveComment).toHaveBeenCalledWith("10", true);

    await user.click(screen.getByRole("button", { name: "Reopen comment 12" }));
    expect(onToggleResolveComment).toHaveBeenCalledWith("12", false);

    await user.click(screen.getByRole("button", { name: "Delete reply 11" }));
    expect(onDeleteComment).toHaveBeenCalledWith("11");

    await user.click(screen.getByRole("button", { name: "Delete comment 10" }));
    expect(onDeleteComment).toHaveBeenCalledWith("10");

    // Filter by kind = Comments + hide resolved + filter by Carol => empty + reset
    await user.click(screen.getByRole("tab", { name: "Comments" }));
    await user.click(screen.getByRole("checkbox", { name: "Resolved" }));
    await user.selectOptions(
      screen.getByRole("combobox", { name: "Filter by author" }),
      "Carol",
    );
    expect(
      screen.getByText("No review items match the active filters."),
    ).not.toBeNull();

    await user.click(screen.getByRole("button", { name: "Reset filters" }));
    expect(screen.getByText("Typo fixed earlier.")).not.toBeNull();

    // Close button
    await user.click(
      screen.getByRole("button", { name: "Close review panel" }),
    );
    expect(onClose).toHaveBeenCalledOnce();
  });

  it("renders empty document state when there are no revisions or comments", () => {
    render(
      <ReviewSidebar revisions={[]} comments={[]} markupMode="no-markup" />,
    );
    expect(screen.getByText("0 changes · 0 comments")).not.toBeNull();
    expect(
      screen.getByText("No tracked changes or comments in this document."),
    ).not.toBeNull();
  });
});

describe("FOfficeDocs markupMode prop & DocsApp opt-in review", () => {
  it("forwards markupMode to <f-office-docs>", async () => {
    docsPkg.FOfficeDocsElement.createWorker = () => new SilentWorker();
    const setMarkupMode = vi
      .spyOn(docsPkg.FOfficeDocsElement.prototype, "setMarkupMode")
      .mockResolvedValue(undefined);
    vi.spyOn(
      docsPkg.FOfficeDocsElement.prototype,
      "openSource",
    ).mockResolvedValue(undefined);

    const { rerender } = render(
      <FOfficeDocs
        source={new Uint8Array([1, 2])}
        markupMode="simple-markup"
      />,
    );
    await waitFor(() => {
      expect(setMarkupMode).toHaveBeenCalledWith("simple-markup");
    });

    rerender(
      <FOfficeDocs source={new Uint8Array([1, 2])} markupMode="all-markup" />,
    );
    await waitFor(() => {
      expect(setMarkupMode).toHaveBeenCalledWith("all-markup");
    });
  });

  it("keeps review controls hidden by default and wires them when review.enabled is true", async () => {
    const defaultView = shown(new Keeper(Promise.resolve(new MemorySlots())));
    expect(screen.queryByRole("button", { name: /review panel/i })).toBeNull();
    defaultView.unmount();
    cleanup();

    const onDocumentChange = vi.fn();
    vi.spyOn(docsPkg, "init").mockResolvedValue(undefined);
    const setMarkupMode = vi
      .spyOn(docsPkg.FOfficeDocsElement.prototype, "setMarkupMode")
      .mockResolvedValue(undefined);
    const revisionsSpy = vi
      .spyOn(docsPkg.FOfficeDocsElement.prototype, "revisions")
      .mockResolvedValue(SAMPLE_REVISIONS);
    const commentsSpy = vi
      .spyOn(docsPkg.FOfficeDocsElement.prototype, "comments")
      .mockResolvedValue(SAMPLE_COMMENTS);
    const highlightSpy = vi
      .spyOn(docsPkg.FOfficeDocsElement.prototype, "setDocsHighlights")
      .mockImplementation(() => undefined);
    const scrollSpy = vi
      .spyOn(docsPkg.FOfficeDocsElement.prototype, "scrollToRect")
      .mockImplementation(() => undefined);
    const nextBytes = new Uint8Array([7, 8, 9]);
    const applySpy = vi
      .spyOn(docsPkg, "applyEdits")
      .mockReturnValue({ docx: nextBytes, warnings: [] });

    const page = shown(new Keeper(Promise.resolve(new MemorySlots())), {
      review: {
        enabled: true,
        defaultOpen: true,
        initialMarkupMode: "all-markup",
        author: "Lead Counsel",
        onDocumentChange,
      },
    });

    fireEvent.change(page.picker(), {
      target: { files: files("agreement.docx") },
    });

    await waitFor(() => {
      expect(setMarkupMode).toHaveBeenCalledWith("all-markup");
      expect(revisionsSpy).toHaveBeenCalled();
      expect(commentsSpy).toHaveBeenCalled();
    });

    const sidebar = await screen.findByRole("complementary", {
      name: "Review panel",
    });
    expect(
      within(sidebar).getByText("five (5) years", { selector: "p" }),
    ).not.toBeNull();

    // Click revision to jump + highlight
    await page.user.click(
      within(sidebar).getByText("five (5) years", { selector: "p" }),
    );
    expect(highlightSpy).toHaveBeenCalledWith([
      expect.objectContaining({
        id: "revision:1",
        page: 0,
        kind: "review-revision",
      }),
    ]);
    expect(scrollSpy).toHaveBeenCalledWith(
      0,
      { left: 72, top: 140, width: 84, height: 14 },
      { block: "center" },
    );

    // Click comment to jump + highlight
    await page.user.click(
      within(sidebar).getByText("Please confirm the extended term."),
    );
    expect(highlightSpy).toHaveBeenLastCalledWith([
      expect.objectContaining({
        id: "comment:10",
        page: 0,
        kind: "review-comment",
      }),
    ]);

    // Switch markup mode from header switcher
    const switchers = screen.getAllByRole("button", {
      name: "Markup mode: All Markup",
    });
    await page.user.click(must(switchers[0]));
    await page.user.click(
      screen.getByRole("menuitemradio", { name: /Simple Markup/i }),
    );
    await waitFor(() => {
      expect(setMarkupMode).toHaveBeenCalledWith("simple-markup");
    });

    // Accept / Reject / Accept all / Reject all -> invokes applyEdits + onDocumentChange
    await page.user.click(
      within(sidebar).getByRole("button", { name: "Accept change 1" }),
    );
    await waitFor(() => {
      expect(applySpy).toHaveBeenCalledWith(expect.any(Uint8Array), [
        { op: "accept", at: "revision:1" },
      ]);
      expect(onDocumentChange).toHaveBeenCalledWith(nextBytes);
    });

    await page.user.click(
      within(sidebar).getByRole("button", { name: "Reject change 2" }),
    );
    await waitFor(() => {
      expect(applySpy).toHaveBeenLastCalledWith(expect.any(Uint8Array), [
        { op: "reject", at: "revision:2" },
      ]);
    });

    await page.user.click(
      within(sidebar).getByRole("button", { name: "Accept all" }),
    );
    await waitFor(() => {
      expect(applySpy).toHaveBeenLastCalledWith(expect.any(Uint8Array), [
        { op: "accept", at: "revisions" },
      ]);
    });

    await page.user.click(
      within(sidebar).getByRole("button", { name: "Reject all" }),
    );
    await waitFor(() => {
      expect(applySpy).toHaveBeenLastCalledWith(expect.any(Uint8Array), [
        { op: "reject", at: "revisions" },
      ]);
    });

    // Reply, Resolve, and Delete comment -> invokes applyEdits
    await page.user.click(
      within(sidebar).getByRole("button", { name: "Reply to comment 10" }),
    );
    await page.user.type(
      within(sidebar).getByRole("textbox", {
        name: "Reply text for comment 10",
      }),
      "Approved{Enter}",
    );
    await waitFor(() => {
      expect(applySpy).toHaveBeenLastCalledWith(expect.any(Uint8Array), [
        {
          op: "add",
          at: "comment:10",
          comment: { author: "Lead Counsel", value: "Approved" },
        },
      ]);
    });

    await page.user.click(
      within(sidebar).getByRole("button", { name: "Resolve comment 10" }),
    );
    await waitFor(() => {
      expect(applySpy).toHaveBeenLastCalledWith(expect.any(Uint8Array), [
        { op: "replace", at: "comment:10", resolved: true },
      ]);
    });

    await page.user.click(
      within(sidebar).getByRole("button", { name: "Delete comment 10" }),
    );
    await waitFor(() => {
      expect(applySpy).toHaveBeenLastCalledWith(expect.any(Uint8Array), [
        { op: "remove", at: "comment:10" },
      ]);
    });

    // Toggle sidebar closed via header Review button
    await page.user.click(
      screen.getByRole("button", { name: "Hide review panel" }),
    );
    expect(
      screen.queryByRole("complementary", { name: "Review panel" }),
    ).toBeNull();
  });
});
