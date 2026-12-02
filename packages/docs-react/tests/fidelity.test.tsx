import { act, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { FOfficeDocsElement, type FidelityReport } from "@f-office/docs";
import { FOfficeDocs } from "../src/index.js";
import { Keeper } from "../src/keep.js";
import { MemorySlots, must } from "./fake.js";
import { files, leavePage, shown, SilentWorker } from "./page-mount.js";

afterEach(leavePage);

const EXACT_REPORT: FidelityReport = {
  level: "exact",
  fonts: [
    {
      asked: "Aptos",
      used: "Intos CF",
      version: "2.01.1",
      matchKind: "metric-stand-in",
    },
    {
      asked: "Arial",
      used: "Arimo CF",
      version: null,
      matchKind: "exact-stand-in",
    },
    {
      asked: "Calibri",
      used: "Calibri",
      version: null,
      matchKind: "native",
    },
  ],
  missingGlyphs: [],
  omissions: [],
};

const APPROXIMATE_REPORT: FidelityReport = {
  level: "approximate",
  fonts: [
    {
      asked: "MyBrandFont",
      used: "Carlito CF",
      version: null,
      matchKind: "fallback",
    },
    {
      asked: "Calibri",
      used: "Carlito CF",
      version: null,
      matchKind: "exact-stand-in",
    },
  ],
  missingGlyphs: [],
  omissions: [],
};

const DEGRADED_REPORT: FidelityReport = {
  level: "degraded",
  fonts: [
    {
      asked: "MissingScript",
      used: null,
      version: null,
      matchKind: "missing",
    },
    {
      asked: "Calibri",
      used: "Carlito CF",
      version: null,
      matchKind: "exact-stand-in",
    },
  ],
  missingGlyphs: [
    {
      font: "Carlito CF",
      block: "arabic",
      blockLabel: "Arabic",
      count: 14,
    },
  ],
  omissions: [
    {
      kind: "chart-skipped",
      label: "Skipped charts",
      count: 2,
      degraded: true,
      details: [],
    },
    {
      kind: "feature-approximated",
      label: "Approximated styles or features",
      count: 3,
      degraded: false,
      details: [{ label: "Table-level shading", count: 3 }],
    },
  ],
};

function emitFidelity(
  viewer: FOfficeDocsElement,
  report: FidelityReport | null,
): void {
  act(() => {
    viewer.dispatchEvent(new CustomEvent("fidelitychange", { detail: report }));
  });
}

describe("Document Fidelity UI", () => {
  it("shows a quiet green check icon with no banner for exact matches and opens the font table from icon or View > Fonts", async () => {
    const keeper = new Keeper(Promise.resolve(new MemorySlots()));
    const { user, picker, viewer, container } = shown(keeper);

    await user.upload(picker(), files("contract.docx"));
    emitFidelity(viewer(), EXACT_REPORT);

    const pill = screen.getByRole("button", {
      name: "Document fidelity: All fonts matched",
    });
    expect(pill.dataset["fidelityLevel"]).toBe("exact");
    expect(pill.textContent).toBe("");
    expect(pill.className).toContain("text-fidelity-exact-fg");
    expect(container.querySelector("[data-fidelity-banner]")).toBeNull();

    await user.click(pill);

    const dialog = await screen.findByLabelText("Document Fidelity");
    expect(
      within(dialog).getByText(
        "All document fonts matched natively or with verified metric stand-ins.",
      ),
    ).toBeTruthy();

    const table = within(dialog).getByRole("table");
    const rows = within(table).getAllByRole("row");
    expect(rows).toHaveLength(4);
    const firstRow = must(rows[1]);
    const secondRow = must(rows[2]);
    const thirdRow = must(rows[3]);
    expect(within(firstRow).getByText("Aptos")).toBeTruthy();
    expect(within(firstRow).getByText("Intos CF")).toBeTruthy();
    expect(within(firstRow).getByText("Metric match")).toBeTruthy();
    expect(within(secondRow).getByText("Arial")).toBeTruthy();
    expect(within(secondRow).getByText("Arimo CF")).toBeTruthy();
    expect(within(secondRow).getByText("Exact layout")).toBeTruthy();
    expect(within(thirdRow).getAllByText("Calibri")).toHaveLength(2);
    expect(within(thirdRow).getByText("Native")).toBeTruthy();

    expect(within(dialog).queryByLabelText("Missing characters")).toBeNull();
    expect(within(dialog).queryByLabelText("Other render notes")).toBeNull();

    await user.click(
      within(dialog).getByRole("button", { name: "Close document fidelity" }),
    );

    // Also accessible from View -> Fonts -> Document fonts…
    await user.click(screen.getByRole("menuitem", { name: "View" }));
    await user.click(await screen.findByRole("menuitem", { name: "Fonts" }));
    fireEvent.click(
      await screen.findByRole("menuitem", { name: "Document fonts…" }),
    );
    expect(await screen.findByLabelText("Document Fidelity")).toBeTruthy();
  });

  it("shows a calm neutral question-mark icon with no banner for approximate fallback fonts and reveals details on click", async () => {
    const keeper = new Keeper(Promise.resolve(new MemorySlots()));
    const { user, picker, viewer, container } = shown(keeper);

    await user.upload(picker(), files("brand.docx"));
    emitFidelity(viewer(), APPROXIMATE_REPORT);

    const pill = screen.getByRole("button", {
      name: "Document fidelity: 1 fallback font",
    });
    expect(pill.dataset["fidelityLevel"]).toBe("approximate");
    expect(pill.textContent).toBe("");
    expect(pill.className).toContain("text-muted-foreground");
    expect(pill.className).not.toContain("fidelity-approx");
    expect(container.querySelector("[data-fidelity-banner]")).toBeNull();

    await user.click(pill);
    const popover = await screen.findByLabelText("Document Fidelity");
    expect(popover.textContent).toContain(
      "MyBrandFont rendered with Carlito CF — line breaks may differ.",
    );
    expect(within(popover).getByText("MyBrandFont")).toBeTruthy();
    expect(within(popover).getByText("Fallback")).toBeTruthy();
    await user.click(
      within(popover).getByRole("button", { name: "Close document fidelity" }),
    );
  });

  it("shows neutral question-mark icon with no banner for degraded reports and lists specific omission details in the popover", async () => {
    const keeper = new Keeper(Promise.resolve(new MemorySlots()));
    const { user, picker, viewer, container } = shown(keeper);

    await user.upload(picker(), files("arabic-charts.docx"));
    emitFidelity(viewer(), DEGRADED_REPORT);

    const pill = screen.getByRole("button", {
      name: /Document fidelity: 4 render notes/,
    });
    expect(pill.dataset["fidelityLevel"]).toBe("degraded");
    expect(pill.textContent).toBe("");
    expect(pill.className).toContain("text-muted-foreground");
    expect(pill.className).not.toContain("fidelity-degraded");
    expect(container.querySelector("[data-fidelity-banner]")).toBeNull();

    await user.click(pill);
    const popover = await screen.findByLabelText("Document Fidelity");
    expect(popover.textContent).toContain("missing font (MissingScript)");
    expect(popover.textContent).toContain("14 characters could not be drawn");

    const table = within(popover).getByRole("table");
    const rows = within(table).getAllByRole("row");
    const firstRow = must(rows[1]);
    expect(within(firstRow).getByText("MissingScript")).toBeTruthy();
    expect(within(firstRow).getByText("—")).toBeTruthy();
    expect(within(firstRow).getByText("Missing")).toBeTruthy();

    const missingSection = within(popover).getByLabelText("Missing characters");
    expect(missingSection.textContent).toContain("Carlito CF");
    expect(missingSection.textContent).toContain("Arabic");
    expect(missingSection.textContent).toContain("14 missing");

    const notesSection = within(popover).getByLabelText("Other render notes");
    expect(notesSection.textContent).toContain("Skipped charts");
    expect(notesSection.textContent).toContain("2");
    expect(notesSection.textContent).toContain("Table-level shading");
    expect(notesSection.textContent).toContain("3");
    expect(notesSection.textContent).not.toContain(
      "Approximated styles or features",
    );
  });

  it("handles multiple substituted fonts, specific feature-only notes, and missing-glyphs-only reports", async () => {
    const keeper = new Keeper(Promise.resolve(new MemorySlots()));
    const { user, picker, viewer, container } = shown(keeper);

    await user.upload(picker(), files("multi-fonts.docx"));
    emitFidelity(viewer(), {
      level: "approximate",
      fonts: [
        {
          asked: "FontA",
          used: "Carlito CF",
          version: null,
          matchKind: "widths",
        },
        {
          asked: "FontB",
          used: "Tinos CF",
          version: null,
          matchKind: "other-version",
        },
        {
          asked: "FontC",
          used: "Arimo CF",
          version: null,
          matchKind: "widths",
        },
      ],
      missingGlyphs: [],
      omissions: [],
    });

    const multiBtn = screen.getByRole("button", {
      name: "Document fidelity: 3 substituted fonts",
    });
    expect(container.querySelector("[data-fidelity-banner]")).toBeNull();
    await user.click(multiBtn);
    const multiPopover = await screen.findByLabelText("Document Fidelity");
    expect(multiPopover.textContent).toContain(
      "FontA, FontB and 1 more rendered with approximate stand-in fonts — line breaks may differ slightly.",
    );

    // Other-version fonts (single & multiple) get accurate version copy
    emitFidelity(viewer(), {
      level: "approximate",
      fonts: [
        {
          asked: "Arial",
          used: "Arimo CF",
          version: "7.06.1",
          matchKind: "other-version",
        },
      ],
      missingGlyphs: [],
      omissions: [],
    });
    expect(multiPopover.textContent).toContain(
      "Arial rendered with a different font version (Arimo CF) — line breaks may differ slightly.",
    );

    emitFidelity(viewer(), {
      level: "approximate",
      fonts: [
        {
          asked: "Arial",
          used: "Arimo CF",
          version: null,
          matchKind: "other-version",
        },
        {
          asked: "Times New Roman",
          used: "Tinos CF",
          version: null,
          matchKind: "other-version",
        },
      ],
      missingGlyphs: [],
      omissions: [],
    });
    expect(multiPopover.textContent).toContain(
      "Arial, Times New Roman rendered with different font versions — line breaks may differ slightly.",
    );

    // Multiple fallback fonts get fallback copy
    emitFidelity(viewer(), {
      level: "approximate",
      fonts: [
        {
          asked: "BrandA",
          used: "Celeborn CF",
          version: null,
          matchKind: "fallback",
        },
        {
          asked: "BrandB",
          used: "Celeborn CF",
          version: null,
          matchKind: "fallback",
        },
      ],
      missingGlyphs: [],
      omissions: [],
    });
    expect(multiPopover.textContent).toContain(
      "BrandA, BrandB rendered with fallback fonts — line breaks may differ.",
    );

    // Exact fonts + specific feature omission names the specific feature
    emitFidelity(viewer(), {
      level: "approximate",
      fonts: [
        {
          asked: "Arial",
          used: "Arimo CF",
          version: "7.06.1",
          matchKind: "exact-stand-in",
        },
      ],
      missingGlyphs: [],
      omissions: [
        {
          kind: "feature-approximated",
          label: "Approximated styles or features",
          count: 3,
          degraded: false,
          details: [{ label: "Table-level shading", count: 3 }],
        },
      ],
    });
    expect(multiPopover.textContent).toContain(
      "Table-level shading was approximated — layout may differ slightly.",
    );

    // Missing glyphs only -> "Missing glyphs" label
    emitFidelity(viewer(), {
      level: "degraded",
      fonts: [],
      missingGlyphs: [
        {
          font: null,
          block: "cjk",
          blockLabel: "CJK Unified Ideographs",
          count: 1,
        },
      ],
      omissions: [],
    });
    expect(
      screen.getByRole("button", { name: "Document fidelity: Missing glyphs" }),
    ).toBeTruthy();
    expect(multiPopover.textContent).toContain(
      "1 character could not be drawn",
    );

    // Empty exact report -> quiet check icon with no font rows
    emitFidelity(viewer(), {
      level: "exact",
      fonts: [],
      missingGlyphs: [],
      omissions: [],
    });
    expect(
      within(multiPopover).getByText("No font requests recorded."),
    ).toBeTruthy();
  });

  it("forwards fidelitychange on headless <FOfficeDocs />", () => {
    const worker = new SilentWorker();
    FOfficeDocsElement.createWorker = () => worker;
    vi.spyOn(FOfficeDocsElement.prototype, "openSource").mockResolvedValue(
      undefined,
    );

    const onFidelityChange = vi.fn();
    const { container } = render(
      <FOfficeDocs onFidelityChange={onFidelityChange} />,
    );
    const el = container.querySelector<FOfficeDocsElement>("f-office-docs")!;

    emitFidelity(el, APPROXIMATE_REPORT);
    expect(onFidelityChange).toHaveBeenCalledWith(APPROXIMATE_REPORT);

    emitFidelity(el, null);
    expect(onFidelityChange).toHaveBeenLastCalledWith(null);
  });
});
