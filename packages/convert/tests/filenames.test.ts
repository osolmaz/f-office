import { describe, expect, it } from "vitest";
import {
  ACCEPTED_EXTENSIONS,
  allocateUniqueOutputPath,
  defaultZipFilename,
  fileExtension,
  isSupportedExtension,
  sanitizeFilenameSegment,
  sanitizeRelativePdfPath,
  toPdfFilename,
} from "../src/filenames.js";

describe("filenames", () => {
  it("recognizes accepted Word extensions case-insensitively", () => {
    expect(ACCEPTED_EXTENSIONS).toEqual([".docx", ".dotx", ".docm"]);
    expect(isSupportedExtension("report.docx")).toBe(true);
    expect(isSupportedExtension("TEMPLATE.DOTX")).toBe(true);
    expect(isSupportedExtension("Macros.DocM")).toBe(true);
    expect(isSupportedExtension("legacy.doc")).toBe(false);
    expect(isSupportedExtension("notes.rtf")).toBe(false);
    expect(isSupportedExtension("README")).toBe(false);
    expect(fileExtension(".hidden")).toBe("");
    expect(fileExtension("dir/sub/file.DOCX")).toBe(".docx");
  });

  it("sanitizes illegal Windows characters and reserved device names", () => {
    expect(sanitizeFilenameSegment('q4:2026*report?"v1"<1>|')).toBe(
      "q4_2026_report__v1__1__",
    );
    expect(sanitizeFilenameSegment("trailing.  ")).toBe("trailing");
    expect(sanitizeFilenameSegment("   ")).toBe("document");
    expect(sanitizeFilenameSegment("..")).toBe("document");
    expect(sanitizeFilenameSegment("CON")).toBe("CON_");
    expect(sanitizeFilenameSegment("lpt1.txt")).toBe("lpt1_.txt");
  });

  it("maps Word filenames to sanitized .pdf names", () => {
    expect(toPdfFilename("report.docx")).toBe("report.pdf");
    expect(toPdfFilename("template.dotx")).toBe("template.pdf");
    expect(toPdfFilename("budget.docm")).toBe("budget.pdf");
    expect(toPdfFilename("Q4: summary?.docx")).toBe("Q4_ summary_.pdf");
    expect(toPdfFilename("noext")).toBe("noext.pdf");
  });

  it("preserves sanitized relative folder paths and strips traversal", () => {
    expect(
      sanitizeRelativePdfPath("../Q4/2026:final/report.docx", "report.docx"),
    ).toEqual({
      outputName: "report.pdf",
      outputPath: "Q4/2026_final/report.pdf",
    });

    expect(
      sanitizeRelativePdfPath("sub\\nested\\deck.dotx", "deck.dotx"),
    ).toEqual({
      outputName: "deck.pdf",
      outputPath: "sub/nested/deck.pdf",
    });

    expect(sanitizeRelativePdfPath("/", "fallback.docx")).toEqual({
      outputName: "fallback.pdf",
      outputPath: "fallback.pdf",
    });
  });

  it("suffixes colliding filenames case-insensitively while preserving folders", () => {
    const used = new Set<string>();
    expect(allocateUniqueOutputPath("report.docx", null, used)).toEqual({
      outputName: "report.pdf",
      outputPath: "report.pdf",
    });
    expect(allocateUniqueOutputPath("Report.docx", null, used)).toEqual({
      outputName: "Report (2).pdf",
      outputPath: "Report (2).pdf",
    });
    expect(allocateUniqueOutputPath("report.docm", null, used)).toEqual({
      outputName: "report (3).pdf",
      outputPath: "report (3).pdf",
    });
    // Same filename in a different subfolder does not collide with root
    expect(
      allocateUniqueOutputPath("report.docx", "Q4/report.docx", used),
    ).toEqual({
      outputName: "report.pdf",
      outputPath: "Q4/report.pdf",
    });
    expect(
      allocateUniqueOutputPath("report.docx", "Q4/report.docx", used),
    ).toEqual({
      outputName: "report (2).pdf",
      outputPath: "Q4/report (2).pdf",
    });
  });

  it("formats default ZIP filename as f-office-pdfs-YYYY-MM-DD.zip", () => {
    expect(defaultZipFilename(new Date(2026, 11, 7))).toBe(
      "f-office-pdfs-2026-12-07.zip",
    );
    expect(defaultZipFilename(new Date(2026, 0, 5))).toBe(
      "f-office-pdfs-2026-01-05.zip",
    );
  });
});
