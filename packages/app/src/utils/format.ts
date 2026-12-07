import { formatClientName } from "./disambiguate.js";

/** The local wall-clock time of an ISO timestamp as `HH:MM`, or an empty string. */
export function formatClock(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) {
    return "";
  }
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

/** Who made a revision of the undo list, for the compare view's revision list. */
export function revisionAuthor(entry: {
  readonly source: string;
  readonly client_name: string | null;
}): string {
  if (entry.client_name) {
    return formatClientName(entry.client_name);
  }
  switch (entry.source) {
    case "cli":
      return "foffice edit";
    case "disk":
      return "On disk";
    case "undo":
      return "Undo";
    case "redo":
      return "Redo";
    case "restore":
      return "Restore";
    default:
      return "Agent";
  }
}

/** One line for a revision: `01:31 · Claude Code · Replaced paragraph p12`. */
export function revisionLabel(entry: {
  readonly at: string;
  readonly source: string;
  readonly client_name: string | null;
  readonly summary: string;
}): string {
  return [formatClock(entry.at), revisionAuthor(entry), entry.summary]
    .filter((part) => part.length > 0)
    .join(" · ");
}

/** The last segment of a folder label such as `~/Documents/q4`, or the label itself. */
export function lastSegment(label: string): string {
  const segments = label.replace(/\\/g, "/").split("/").filter((s) => s.length > 0);
  return segments[segments.length - 1] ?? label;
}

/** The port of the server's base URL as `:4190`, its host without a port, or "". */
export function portLabel(baseUrl: string | null | undefined): string {
  if (!baseUrl) {
    return "";
  }
  try {
    const url = new URL(baseUrl);
    return url.port ? `:${url.port}` : url.host;
  } catch {
    return baseUrl;
  }
}

/** Whether the platform names its command key ⌘ (macOS and iOS). */
export function isApplePlatform(userAgent: string): boolean {
  return /Mac|iPhone|iPad|iPod/.test(userAgent);
}

/** A key in the platform's form: `⌘O` on Apple platforms, `Ctrl+O` elsewhere. */
export function modKey(key: string, apple: boolean): string {
  return apple ? `⌘${key}` : `Ctrl+${key}`;
}

/** Whether `text` looks like a path that the server can open, rather than a filter. */
export function looksLikePath(text: string): boolean {
  const trimmed = text.trim();
  return (
    trimmed.startsWith("/") ||
    trimmed.startsWith("~") ||
    trimmed.startsWith("./") ||
    trimmed.startsWith("../") ||
    trimmed.startsWith("\\\\") ||
    /^[a-zA-Z]:[\\/]/.test(trimmed)
  );
}

/** A document's full place for a tooltip, such as `~/Documents/q4/report.docx`, and its trouble. */
export function docTooltip(doc: {
  readonly name: string;
  readonly dir_label: string;
  readonly status: string;
}): string {
  const place = doc.dir_label ? `${doc.dir_label}/${doc.name}` : doc.name;
  if (doc.status === "missing") {
    return `${place}\nMoved or deleted on disk`;
  }
  if (doc.status === "error") {
    return `${place}\nThis file cannot be shown`;
  }
  return place;
}
