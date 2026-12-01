import {
  AlertCircleIcon,
  AlertTriangleIcon,
  CheckIcon,
  XIcon,
} from "lucide-react";
import type {
  FidelityLevel,
  FidelityReport,
  FontMatchKind,
  FontStatus,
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
  "other-version": "text-fidelity-approx-fg bg-fidelity-approx-bg",
  widths: "text-fidelity-approx-fg bg-fidelity-approx-bg",
  fallback: "text-fidelity-approx-fg bg-fidelity-approx-bg",
  missing: "text-fidelity-degraded-fg bg-fidelity-degraded-bg",
};

const PILL_CLASS: Record<Exclude<FidelityLevel, "exact">, string> = {
  approximate:
    "border-fidelity-approx-border bg-fidelity-approx-bg text-fidelity-approx-fg",
  degraded:
    "border-fidelity-degraded-border bg-fidelity-degraded-bg text-fidelity-degraded-fg",
};

const BANNER_CLASS: Record<Exclude<FidelityLevel, "exact">, string> = {
  approximate:
    "border-fidelity-approx-border bg-fidelity-approx-bg text-fidelity-approx-fg",
  degraded:
    "border-fidelity-degraded-border bg-fidelity-degraded-bg text-fidelity-degraded-fg",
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

function pillLabel(report: FidelityReport): string {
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
  return plural(Math.max(1, issues), "render issue", "render issues");
}

function bannerSummary(report: FidelityReport): string {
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
    parts.push(
      `${firstOmission.label.toLowerCase()} (${String(firstOmission.count)})`,
    );
  }
  return parts.length > 0
    ? `Document rendered with issues: ${parts.join(", ")}.`
    : "Some document content could not be rendered faithfully.";
}

function LevelIcon({
  level,
  className,
}: {
  level: Exclude<FidelityLevel, "exact">;
  className?: string;
}) {
  if (level === "approximate") {
    return <AlertTriangleIcon className={className} aria-hidden="true" />;
  }
  return <AlertCircleIcon className={className} aria-hidden="true" />;
}

/**
 * Document Fidelity indicator in the header beside the document title:
 * a quiet check icon when everything matches exactly, or a warning pill when
 * fonts are substituted or content is degraded. Clicking opens the Document Fidelity popover.
 */
export function DocsFidelityPill({ className }: { className?: string }) {
  const { state, fidelityOpen, setFidelityOpen } = useDocs();
  const report = state.fidelity;
  if (state.name === null || report === null) {
    return null;
  }

  const label = pillLabel(report);

  return (
    <Popover open={fidelityOpen} onOpenChange={setFidelityOpen}>
      <PopoverTrigger asChild>
        {report.level === "exact" ? (
          <button
            type="button"
            data-fidelity-level="exact"
            className={cn(
              "inline-flex size-6 shrink-0 items-center justify-center rounded-full text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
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
              "inline-flex h-6 shrink-0 items-center gap-1.5 rounded-full border px-2.5 text-xs font-medium transition-opacity hover:opacity-90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
              PILL_CLASS[report.level],
              className,
            )}
            aria-label={`Document fidelity: ${label}`}
          >
            <LevelIcon level={report.level} className="size-3.5 shrink-0" />
            <span>{label}</span>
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
                : bannerSummary(report)}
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
                    <span className="shrink-0 font-medium text-fidelity-degraded-fg">
                      {group.count} missing
                    </span>
                  </li>
                ))}
              </ul>
            </section>
          )}

          {report.omissions.length > 0 && (
            <section aria-label="Other render notes">
              <h3 className="mb-1.5 text-xs font-medium tracking-wide text-muted-foreground uppercase">
                Other render notes
              </h3>
              <ul className="space-y-1 text-xs">
                {report.omissions.map((omission) => (
                  <li
                    key={omission.kind}
                    className="flex items-center justify-between gap-2 rounded-md border border-border px-2.5 py-1.5"
                  >
                    <span>{omission.label}</span>
                    <span className="shrink-0 font-medium text-muted-foreground">
                      {omission.count}
                    </span>
                  </li>
                ))}
              </ul>
            </section>
          )}
        </div>
      </PopoverContent>
    </Popover>
  );
}

/**
 * Dismissible single-line fidelity banner directly below the header.
 * Shown ONLY for `approximate` and `degraded` documents — never for `exact` stand-ins.
 */
export function DocsFidelityBanner({ className }: { className?: string }) {
  const {
    state,
    fidelityBannerDismissed,
    dismissFidelityBanner,
    setFidelityOpen,
  } = useDocs();
  const report = state.fidelity;
  if (
    state.name === null ||
    report === null ||
    report.level === "exact" ||
    fidelityBannerDismissed
  ) {
    return null;
  }

  const actionLabel = report.level === "approximate" ? "View fonts" : "Details";

  return (
    <div
      role="status"
      data-fidelity-banner={report.level}
      className={cn(
        "flex shrink-0 items-center justify-between gap-3 border-y px-3 py-1.5 text-xs sm:px-4",
        BANNER_CLASS[report.level],
        className,
      )}
    >
      <div className="flex min-w-0 items-center gap-2">
        <LevelIcon level={report.level} className="size-3.5 shrink-0" />
        <p className="truncate">{bannerSummary(report)}</p>
      </div>
      <div className="flex shrink-0 items-center gap-2">
        <button
          type="button"
          className="rounded-md px-2 py-0.5 font-medium underline underline-offset-2 hover:opacity-80 focus-visible:outline-2 focus-visible:outline-ring"
          onClick={() => {
            setFidelityOpen(true);
          }}
        >
          {actionLabel}
        </button>
        <button
          type="button"
          className="rounded-md px-2 py-0.5 font-medium hover:opacity-80 focus-visible:outline-2 focus-visible:outline-ring"
          onClick={dismissFidelityBanner}
        >
          Dismiss
        </button>
      </div>
    </div>
  );
}
