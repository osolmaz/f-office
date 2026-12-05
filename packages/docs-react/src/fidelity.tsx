import { CheckIcon, CircleHelpIcon, XIcon } from "lucide-react";
import type {
  FidelityReport,
  FontMatchKind,
  FontStatus,
  Omission,
} from "@f-office/docs";
import { useDocs } from "./docs-provider.js";
import {
  Popover,
  PopoverClose,
  PopoverContent,
  PopoverTrigger,
} from "./ui/popover.js";
import { cn } from "./ui/utils.js";

const MATCH_LABELS: Record<FontMatchKind, string> = {
  native: "Native",
  "exact-stand-in": "Exact layout",
  "metric-stand-in": "Metric match",
  "other-version": "Other version",
  widths: "Approximate match",
  fallback: "Fallback",
  missing: "Missing",
};

const MATCH_BADGE_CLASS: Record<FontMatchKind, string> = {
  native: "text-fidelity-exact-fg bg-fidelity-exact-bg",
  "exact-stand-in": "text-fidelity-exact-fg bg-fidelity-exact-bg",
  "metric-stand-in": "text-fidelity-exact-fg bg-fidelity-exact-bg",
  "other-version": "text-muted-foreground bg-muted",
  widths: "text-muted-foreground bg-muted",
  fallback: "text-muted-foreground bg-muted",
  missing: "text-muted-foreground bg-muted",
};

function isApproximateFont(font: FontStatus): boolean {
  return (
    font.matchKind === "fallback" ||
    font.matchKind === "widths" ||
    font.matchKind === "other-version"
  );
}

function plural(count: number, singular: string, pluralWord: string): string {
  return `${String(count)} ${count === 1 ? singular : pluralWord}`;
}

function indicatorLabel(report: FidelityReport): string {
  if (report.level === "exact") {
    return "All fonts matched";
  }
  if (report.level === "approximate") {
    const fallbacks = report.fonts.filter((f) => f.matchKind === "fallback");
    if (fallbacks.length > 0) {
      return plural(fallbacks.length, "fallback font", "fallback fonts");
    }
    const approxFonts = report.fonts.filter(isApproximateFont);
    if (approxFonts.length > 0) {
      return plural(
        approxFonts.length,
        "substituted font",
        "substituted fonts",
      );
    }
    return "Approximate layout";
  }
  const missingFonts = report.fonts.filter(
    (f) => f.matchKind === "missing",
  ).length;
  const degradedOmissions = report.omissions.filter((o) => o.degraded).length;
  if (
    missingFonts === 0 &&
    degradedOmissions === 0 &&
    report.missingGlyphs.length > 0
  ) {
    return "Missing glyphs";
  }
  const issues =
    missingFonts +
    report.missingGlyphs.length +
    report.omissions
      .filter((o) => o.degraded)
      .reduce((sum, o) => sum + o.count, 0);
  return plural(Math.max(1, issues), "render note", "render notes");
}

function omissionRows(
  omissions: readonly Omission[],
): Array<{ key: string; label: string; count: number }> {
  const rows: Array<{ key: string; label: string; count: number }> = [];
  for (const omission of omissions) {
    if (omission.details.length > 0) {
      for (const detail of omission.details) {
        rows.push({
          key: `${omission.kind}:${detail.label}`,
          label: detail.label,
          count: detail.count,
        });
      }
    } else {
      rows.push({
        key: omission.kind,
        label: omission.label,
        count: omission.count,
      });
    }
  }
  return rows;
}

function fidelitySummary(report: FidelityReport): string {
  if (report.level === "approximate") {
    const approxFonts = report.fonts.filter(isApproximateFont);
    if (approxFonts.length === 1) {
      const only = approxFonts[0];
      if (only) {
        const asked = only.asked ?? "Document font";
        const used = only.used ?? "a substitute font";
        if (only.matchKind === "other-version") {
          return `${asked} rendered with a different font version (${used}) — line breaks may differ slightly.`;
        }
        return `${asked} rendered with ${used} — line breaks may differ.`;
      }
    }
    if (approxFonts.length > 1) {
      const names = approxFonts
        .slice(0, 2)
        .map((f) => f.asked ?? "Document font")
        .join(", ");
      const extra = approxFonts.length - 2;
      const list = extra > 0 ? `${names} and ${String(extra)} more` : names;
      const hasFallback = approxFonts.some((f) => f.matchKind === "fallback");
      const allOtherVersion = approxFonts.every(
        (f) => f.matchKind === "other-version",
      );
      if (hasFallback) {
        return `${list} rendered with fallback fonts — line breaks may differ.`;
      }
      if (allOtherVersion) {
        return `${list} rendered with different font versions — line breaks may differ slightly.`;
      }
      return `${list} rendered with approximate stand-in fonts — line breaks may differ slightly.`;
    }
    const rows = omissionRows(report.omissions);
    const first = rows[0];
    if (first) {
      return rows.length === 1
        ? `${first.label} was approximated — layout may differ slightly.`
        : `${first.label} and ${String(rows.length - 1)} more ${rows.length - 1 === 1 ? "style was" : "styles were"} approximated — layout may differ slightly.`;
    }
    return "Some document styles were approximated — layout may differ slightly.";
  }

  const parts: string[] = [];
  const missingFonts = report.fonts.filter((f) => f.matchKind === "missing");
  if (missingFonts.length > 0) {
    const first = missingFonts[0]?.asked ?? "default font";
    parts.push(
      missingFonts.length === 1
        ? `missing font (${first})`
        : `${String(missingFonts.length)} missing fonts`,
    );
  }
  const totalMissingGlyphs = report.missingGlyphs.reduce(
    (sum, g) => sum + g.count,
    0,
  );
  if (totalMissingGlyphs > 0) {
    parts.push(
      `${plural(totalMissingGlyphs, "character", "characters")} could not be drawn`,
    );
  }
  const firstOmission = report.omissions.find((o) => o.degraded);
  if (firstOmission) {
    const detail = firstOmission.details[0];
    const label = detail?.label ?? firstOmission.label;
    parts.push(`${label.toLowerCase()} (${String(firstOmission.count)})`);
  }
  return parts.length > 0
    ? `Rendering notes: ${parts.join(", ")}.`
    : "Some document content was approximated or omitted.";
}

/**
 * Quiet Document Fidelity indicator beside the document title:
 * a subtle green checkmark when everything matches cleanly, or a neutral question mark
 * when fonts or styles were approximated. Never alarms the user; clicking opens the
 * Document Fidelity popover with full details.
 */
export function DocsFidelityPill({ className }: { className?: string }) {
  const {
    state,
    fidelityOpen,
    setFidelityOpen,
    reportFidelityEnabled,
    openReportDialog,
  } = useDocs();
  const report = state.fidelity;
  if (state.name === null || report === null) {
    return null;
  }

  const label = indicatorLabel(report);
  const notes = omissionRows(report.omissions);

  return (
    <Popover open={fidelityOpen} onOpenChange={setFidelityOpen}>
      <PopoverTrigger asChild>
        {report.level === "exact" ? (
          <button
            type="button"
            data-fidelity-level="exact"
            className={cn(
              "inline-flex size-6 shrink-0 items-center justify-center rounded-full text-fidelity-exact-fg transition-colors hover:bg-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
              className,
            )}
            aria-label={`Document fidelity: ${label}`}
            title="All fonts matched — click for details"
          >
            <CheckIcon className="size-4" aria-hidden="true" />
          </button>
        ) : (
          <button
            type="button"
            data-fidelity-level={report.level}
            className={cn(
              "inline-flex size-6 shrink-0 items-center justify-center rounded-full text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
              className,
            )}
            aria-label={`Document fidelity: ${label}`}
            title="Document rendering notes — click for details"
          >
            <CircleHelpIcon className="size-4" aria-hidden="true" />
          </button>
        )}
      </PopoverTrigger>
      <PopoverContent aria-label="Document Fidelity">
        <div className="mb-3 flex items-start justify-between gap-2">
          <div>
            <h2 className="text-sm font-semibold">Document Fidelity</h2>
            <p className="mt-0.5 text-xs text-muted-foreground">
              {report.level === "exact"
                ? "All document fonts matched natively or with verified metric stand-ins."
                : fidelitySummary(report)}
            </p>
          </div>
          <PopoverClose
            className="rounded-full p-1 text-muted-foreground hover:bg-accent"
            aria-label="Close document fidelity"
          >
            <XIcon className="size-4" />
          </PopoverClose>
        </div>

        <div className="space-y-4">
          <section aria-label="Fonts">
            <h3 className="mb-1.5 text-xs font-medium tracking-wide text-muted-foreground uppercase">
              Fonts
            </h3>
            {report.fonts.length === 0 ? (
              <p className="text-xs text-muted-foreground">
                No font requests recorded.
              </p>
            ) : (
              <div className="max-h-56 overflow-auto rounded-lg border border-border">
                <table className="w-full border-collapse text-left text-xs">
                  <thead className="bg-muted/60 text-muted-foreground">
                    <tr>
                      <th className="px-2.5 py-1.5 font-medium">
                        Document font
                      </th>
                      <th className="px-2.5 py-1.5 font-medium">
                        Rendered with
                      </th>
                      <th className="px-2.5 py-1.5 font-medium">Match</th>
                    </tr>
                  </thead>
                  <tbody>
                    {report.fonts.map((font, index) => (
                      <tr
                        key={`${font.asked ?? "default"}-${font.used ?? "none"}-${font.matchKind}-${String(index)}`}
                        className="border-t border-border"
                      >
                        <td className="px-2.5 py-1.5 font-medium">
                          {font.asked ?? "Default font"}
                        </td>
                        <td className="px-2.5 py-1.5 text-muted-foreground">
                          {font.used ?? "—"}
                        </td>
                        <td className="px-2.5 py-1.5">
                          <span
                            className={cn(
                              "inline-block rounded-full px-2 py-0.5 text-[11px] font-medium whitespace-nowrap",
                              MATCH_BADGE_CLASS[font.matchKind],
                            )}
                          >
                            {MATCH_LABELS[font.matchKind]}
                          </span>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </section>

          {report.missingGlyphs.length > 0 && (
            <section aria-label="Missing characters">
              <h3 className="mb-1.5 text-xs font-medium tracking-wide text-muted-foreground uppercase">
                Missing characters
              </h3>
              <ul className="space-y-1 text-xs">
                {report.missingGlyphs.map((group) => (
                  <li
                    key={`${group.font ?? "unknown"}-${group.block}`}
                    className="flex items-center justify-between gap-2 rounded-md border border-border px-2.5 py-1.5"
                  >
                    <span>
                      <span className="font-medium">
                        {group.font ?? "Unknown font"}
                      </span>
                      <span className="text-muted-foreground">
                        {" · "}
                        {group.blockLabel}
                      </span>
                    </span>
                    <span className="shrink-0 font-medium text-muted-foreground">
                      {group.count} missing
                    </span>
                  </li>
                ))}
              </ul>
            </section>
          )}

          {notes.length > 0 && (
            <section aria-label="Other render notes">
              <h3 className="mb-1.5 text-xs font-medium tracking-wide text-muted-foreground uppercase">
                Other render notes
              </h3>
              <ul className="space-y-1 text-xs">
                {notes.map((row) => (
                  <li
                    key={row.key}
                    className="flex items-center justify-between gap-2 rounded-md border border-border px-2.5 py-1.5"
                  >
                    <span>{row.label}</span>
                    <span className="shrink-0 font-medium text-muted-foreground">
                      {row.count}
                    </span>
                  </li>
                ))}
              </ul>
            </section>
          )}
        </div>
        {reportFidelityEnabled && (
          <div className="mt-4 flex items-center justify-between gap-2 border-t border-border pt-3">
            <span className="text-xs text-muted-foreground">
              Looks different from Word?
            </span>
            <button
              type="button"
              onClick={openReportDialog}
              className="rounded-md border border-border px-2.5 py-1 text-xs font-medium text-foreground transition-colors hover:bg-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
            >
              Compare with Word…
            </button>
          </div>
        )}
      </PopoverContent>
    </Popover>
  );
}
