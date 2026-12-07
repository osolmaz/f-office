/**
 * Computes the shortest distinct folder disambiguator suffix for documents sharing a filename.
 *
 * Example: `~/a/q4` and `~/b/q4` both named `report.docx` yield `a/q4` and `b/q4`.
 * Unique filenames receive an empty string `""`.
 */
export function disambiguateLabels(
  items: readonly { readonly id: string; readonly name: string; readonly dir_label: string }[],
): Record<string, string> {
  const byName = new Map<string, { id: string; segs: string[] }[]>();
  for (const item of items) {
    const segs = item.dir_label
      .replace(/\\/g, "/")
      .split("/")
      .filter((s) => s.length > 0 && s !== "~");
    const list = byName.get(item.name) ?? [];
    list.push({ id: item.id, segs });
    byName.set(item.name, list);
  }

  const out: Record<string, string> = {};
  for (const group of byName.values()) {
    if (group.length <= 1) {
      const only = group[0];
      if (only) {
        out[only.id] = "";
      }
      continue;
    }
    const maxLen = Math.max(1, ...group.map((g) => g.segs.length));
    let k = 1;
    for (; k <= maxLen; k++) {
      const labels = group.map((g) => g.segs.slice(-k).join("/"));
      if (new Set(labels).size === labels.length) {
        break;
      }
    }
    for (const g of group) {
      out[g.id] = g.segs.slice(-Math.min(k, Math.max(1, g.segs.length))).join("/");
    }
  }
  return out;
}

const CLIENT_NAMES: Readonly<Record<string, string>> = {
  "claude-code": "Claude Code",
  codex: "Codex",
  cursor: "Cursor",
  pi: "Pi",
  opencode: "OpenCode",
  "gemini-cli": "Gemini CLI",
  "foffice-cli": "foffice CLI",
};

export function formatClientName(raw: string | null | undefined): string {
  if (!raw || !raw.trim()) {
    return "Agent";
  }
  const key = raw.trim().toLowerCase();
  return CLIENT_NAMES[key] ?? raw.trim();
}

export { formatAddresses } from "@f-office/docs-react/http";

/** Formats an ISO timestamp into a compact relative label (`now`, `4m`, `2h`, `3d`). */
export function formatAge(iso: string): string {
  const ms = Date.now() - Date.parse(iso);
  if (!Number.isFinite(ms) || ms < 45_000) {
    return "now";
  }
  const mins = Math.floor(ms / 60_000);
  if (mins < 60) {
    return `${mins}m`;
  }
  const hours = Math.floor(mins / 60);
  if (hours < 24) {
    return `${hours}h`;
  }
  return `${Math.floor(hours / 24)}d`;
}
