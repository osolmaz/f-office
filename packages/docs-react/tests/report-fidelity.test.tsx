import { act, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { FidelityReport } from "@f-office/docs";
import {
  DEFAULT_FIDELITY_ENDPOINT,
  Keeper,
  resolveReportFidelity,
  submitFidelityCheck,
  type ReportFidelityContext,
} from "../src/index.js";
import { MemorySlots } from "./fake.js";
import { files, leavePage, shown } from "./page-mount.js";

afterEach(leavePage);

const EXACT_REPORT: FidelityReport = {
  level: "exact",
  fonts: [
    {
      asked: "Calibri",
      used: "Celeborn CF",
      version: null,
      matchKind: "exact-stand-in",
    },
  ],
  missingGlyphs: [],
  omissions: [],
};

describe("in-app Fidelity Check reporting", () => {
  it("opens from the Document Fidelity popover, submits FormData, and opens the #token= manage URL", async () => {
    const keeper = new Keeper(Promise.resolve(new MemorySlots()));
    const { user, picker, viewer } = shown(keeper);

    await user.upload(picker(), files("contract.docx"));
    act(() => {
      viewer().dispatchEvent(
        new CustomEvent("open", {
          detail: { pageCount: 4, zoomSteps: [1], complete: true },
        }),
      );
      viewer().dispatchEvent(
        new CustomEvent("pagechange", { detail: { page: 2 } }),
      );
      viewer().dispatchEvent(
        new CustomEvent("fidelitychange", { detail: EXACT_REPORT }),
      );
    });

    const received: { url: string; form: FormData }[] = [];
    const fetchMock = vi.fn(
      (input: string | URL | Request, init?: RequestInit) => {
        const url =
          typeof input === "string"
            ? input
            : input instanceof URL
              ? input.href
              : input.url;
        received.push({ url, form: init?.body as FormData });
        return Promise.resolve(
          new Response(
            JSON.stringify({
              id: "0194abcd-0000",
              manage_token: "chk_secret123",
            }),
            {
              status: 201,
              headers: { "Content-Type": "application/json" },
            },
          ),
        );
      },
    );
    vi.stubGlobal("fetch", fetchMock);
    const openSpy = vi.spyOn(window, "open").mockReturnValue(null);

    await user.click(
      screen.getByRole("button", {
        name: "Document fidelity: All fonts matched",
      }),
    );
    const popover = await screen.findByLabelText("Document Fidelity");
    await user.click(
      within(popover).getByRole("button", { name: "Compare with Word…" }),
    );

    const dialog = await screen.findByRole("dialog");
    expect(dialog.textContent).toContain("contract.docx");
    const pagesInput =
      within(dialog).getByLabelText<HTMLInputElement>(/Affected pages/);
    expect(pagesInput.value).toBe("3");

    await user.clear(pagesInput);
    await user.type(pagesInput, "2-3");
    await user.type(
      within(dialog).getByLabelText(/What looks different/),
      "Table breaks early on page 3",
    );
    await user.click(within(dialog).getByLabelText(/Public link/));
    await user.click(
      within(dialog).getByRole("button", { name: "Compare with Word" }),
    );

    await waitFor(() => {
      expect(screen.getByText("Fidelity Check started")).toBeTruthy();
    });

    expect(received).toHaveLength(1);
    const first = received[0]!;
    expect(first.url).toBe(DEFAULT_FIDELITY_ENDPOINT);
    expect(first.form.get("page_count")).toBe("4");
    expect(first.form.get("affected_pages")).toBe("2-3");
    expect(first.form.get("issue_note")).toBe("Table breaks early on page 3");
    expect(first.form.get("access_mode")).toBe("public_link");
    expect(first.form.get("retention_policy")).toBe("delete_after_30_days");
    expect(first.form.get("document")).toBeInstanceOf(File);
    expect(
      JSON.parse(first.form.get("diagnostics_json") as string),
    ).toMatchObject({
      target: "word-win",
      fonts: "open",
      fidelity: EXACT_REPORT,
    });

    const expectedUrl =
      "https://f-office.org/check/0194abcd-0000#token=chk_secret123";
    expect(openSpy).toHaveBeenCalledWith(
      expectedUrl,
      "_blank",
      "noopener,noreferrer",
    );
    const link = screen.getByRole<HTMLAnchorElement>("link", {
      name: "Open Fidelity Check",
    });
    expect(link.href).toBe(expectedUrl);

    await user.click(screen.getByRole("button", { name: "Done" }));
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
  });

  it("opens from Help > Compare with Word… and surfaces submission errors cleanly", async () => {
    const keeper = new Keeper(Promise.resolve(new MemorySlots()));
    const { user, picker, menu } = shown(keeper);

    // Disabled before any document is opened
    await user.click(screen.getByRole("menuitem", { name: "Help" }));
    const disabledItem = await screen.findByRole("menuitem", {
      name: "Compare with Word…",
    });
    expect(disabledItem.getAttribute("aria-disabled")).toBe("true");
    await user.keyboard("{Escape}");

    await user.upload(picker(), files("brief.docx"));
    await menu("Help", "Compare with Word…");

    const dialog = await screen.findByRole("dialog");
    expect(
      within(dialog).getByLabelText<HTMLInputElement>(/Private/).checked,
    ).toBe(true);

    vi.stubGlobal(
      "fetch",
      vi.fn(() =>
        Promise.resolve(
          new Response(JSON.stringify({ message: "Daily limit reached." }), {
            status: 429,
          }),
        ),
      ),
    );
    await user.click(
      within(dialog).getByRole("button", { name: "Compare with Word" }),
    );
    expect((await screen.findByRole("alert")).textContent).toBe(
      "Daily limit reached.",
    );

    await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
  });

  it("hides all reporting controls when reportFidelity is false", async () => {
    const keeper = new Keeper(Promise.resolve(new MemorySlots()));
    const { user, picker, viewer } = shown(keeper, { reportFidelity: false });

    await user.upload(picker(), files("private.docx"));
    act(() => {
      viewer().dispatchEvent(
        new CustomEvent("fidelitychange", { detail: EXACT_REPORT }),
      );
    });

    await user.click(
      screen.getByRole("button", {
        name: "Document fidelity: All fonts matched",
      }),
    );
    const popover = await screen.findByLabelText("Document Fidelity");
    expect(
      within(popover).queryByRole("button", { name: "Compare with Word…" }),
    ).toBeNull();

    await user.click(screen.getByRole("menuitem", { name: "Help" }));
    expect(
      screen.queryByRole("menuitem", { name: "Compare with Word…" }),
    ).toBeNull();
  });

  it("delegates to a custom onReport callback without calling fetch", async () => {
    const keeper = new Keeper(Promise.resolve(new MemorySlots()));
    const received: ReportFidelityContext[] = [];
    const onReport = vi.fn((ctx: ReportFidelityContext) => {
      received.push(ctx);
    });
    const fetchMock = vi.fn();
    vi.stubGlobal("fetch", fetchMock);

    const { user, picker, menu } = shown(keeper, {
      reportFidelity: { defaultAccessMode: "public_link", onReport },
    });

    await user.upload(picker(), files("memo.docx"));
    await menu("Help", "Compare with Word…");

    const dialog = await screen.findByRole("dialog");
    expect(
      within(dialog).getByLabelText<HTMLInputElement>(/Public link/).checked,
    ).toBe(true);
    await user.click(within(dialog).getByLabelText(/Private/));
    await user.click(
      within(dialog).getByRole("button", { name: "Compare with Word" }),
    );

    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(fetchMock).not.toHaveBeenCalled();
    expect(onReport).toHaveBeenCalledTimes(1);
    expect(received[0]).toMatchObject({
      name: "memo.docx",
      accessMode: "private",
    });
  });

  it("resolves options and rejects malformed or non-JSON server responses", async () => {
    expect(resolveReportFidelity(false)).toBeNull();
    expect(resolveReportFidelity(true)?.endpoint).toBe(
      DEFAULT_FIDELITY_ENDPOINT,
    );
    expect(
      resolveReportFidelity({ endpoint: "https://checks.acme.test/api/checks" })
        ?.checkUrlBase,
    ).toBe("https://checks.acme.test");
    expect(
      resolveReportFidelity({ endpoint: "not-a-valid-url" })?.checkUrlBase,
    ).toBe("https://f-office.org");

    const cfg = resolveReportFidelity(true)!;
    const ctx: ReportFidelityContext = {
      name: "doc.docx",
      bytes: new Uint8Array([0x50, 0x4b]),
      pageCount: 1,
      currentPage: 1,
      affectedPages: "1",
      note: "",
      accessMode: "private",
      fidelity: null,
      target: "word-win",
      fonts: "open",
    };

    await expect(
      submitFidelityCheck(cfg, ctx, () =>
        Promise.resolve(new Response("boom", { status: 500 })),
      ),
    ).rejects.toThrow("Submission failed (HTTP 500).");

    await expect(
      submitFidelityCheck(cfg, ctx, () =>
        Promise.resolve(new Response("null", { status: 201 })),
      ),
    ).rejects.toThrow("Unexpected response from Fidelity Check.");

    await expect(
      submitFidelityCheck(cfg, ctx, () =>
        Promise.resolve(
          new Response(JSON.stringify({ id: "only-id" }), { status: 201 }),
        ),
      ),
    ).rejects.toThrow("missing id or manage_token");
  });
});
