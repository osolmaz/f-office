export interface PageSizePt {
  readonly width_pt: number;
  readonly height_pt: number;
}

export interface FidelitySummary {
  readonly level: "exact" | "approximate" | "degraded" | string;
  readonly warning_count: number;
}

export interface RevisionEntry {
  readonly rev: string;
  readonly at: string;
  readonly source: string;
  readonly client_name: string | null;
  readonly summary: string;
}

export interface PinnedRevision {
  readonly rev: string;
  readonly at: string;
  readonly summary: string;
  readonly page_count: number;
  readonly pages: readonly PageSizePt[];
}

export interface LastChange {
  readonly source: string;
  readonly client_name: string | null;
  readonly at: string;
  readonly changed_pages: readonly number[];
  readonly changed_addresses: readonly string[];
  readonly summary: string;
}

export interface SelectionState {
  readonly page: number;
  readonly addresses: readonly string[];
  readonly text_preview: string | null;
  readonly updated_at: string;
}

export interface Annotation {
  readonly id: string;
  readonly addresses: readonly string[];
  readonly note: string;
  readonly created_at: string;
}

export interface DocState {
  readonly doc_id: string;
  readonly name: string;
  readonly dir_label: string;
  readonly rev: string;
  readonly size_bytes: number;
  readonly modified_at: string;
  readonly page_count: number;
  readonly pages: readonly PageSizePt[];
  readonly status: "loading" | "ready" | "error" | "missing" | string;
  readonly error: string | null;
  readonly fidelity: FidelitySummary;
  readonly undo: readonly RevisionEntry[];
  readonly redo: readonly RevisionEntry[];
  readonly last_change: LastChange | null;
  readonly unread_update: boolean;
  readonly selection: SelectionState | null;
  readonly annotations: Readonly<Record<string, Annotation>>;
  readonly pinned: PinnedRevision | null;
}

export interface FolderFile {
  readonly doc_id: string;
  readonly name: string;
  readonly rel_path: string;
  readonly modified_at: string;
  readonly size_bytes: number;
}

export interface FolderState {
  readonly folder_id: string;
  readonly name: string;
  readonly path_label: string;
  readonly status: "ready" | "missing" | string;
  readonly truncated: boolean;
  readonly files: Readonly<Record<string, FolderFile>>;
}

export interface RecentEntry {
  readonly doc_id: string;
  readonly name: string;
  readonly dir_label: string;
  readonly last_opened_at: string;
}

export interface WorkspaceState {
  readonly tab_order: readonly string[];
  readonly active_doc_id: string | null;
  readonly recent: readonly RecentEntry[];
}

export interface AgentState {
  readonly agent_id: string;
  readonly client_name: string;
  readonly state: "idle" | "reading" | "editing" | string;
  readonly doc_id: string | null;
  readonly action: string | null;
  readonly updated_at: string;
}

export interface ServerMeta {
  readonly version: string;
  readonly protocol_version: number;
  readonly session: string;
  readonly pid: number;
  readonly base_url: string;
  readonly mcp_url: string;
  readonly discovery_label: string;
  readonly network_mode: string;
  readonly allowed_roots: readonly string[];
}

export interface AppState {
  readonly server: ServerMeta;
  readonly workspace: WorkspaceState;
  readonly docs: Readonly<Record<string, DocState>>;
  readonly folders: Readonly<Record<string, FolderState>>;
  readonly agents: Readonly<Record<string, AgentState>>;
}

export type Signal =
  | {
      readonly kind: "focus";
      readonly doc_id: string;
      readonly page: number | null;
      readonly address: string | null;
      readonly source: string;
      readonly client_name: string | null;
    }
  | {
      readonly kind: "highlight";
      readonly doc_id: string;
      readonly rev: string;
      readonly addresses: readonly string[];
      readonly duration_ms: number;
    }
  | {
      readonly kind: "toast";
      readonly level: "info" | "warning" | "error" | string;
      readonly message: string;
      readonly doc_id: string | null;
    };

export type PatchOp =
  | { readonly op: "add"; readonly path: string; readonly value: unknown }
  | { readonly op: "replace"; readonly path: string; readonly value: unknown }
  | { readonly op: "remove"; readonly path: string }
  | { readonly op: "move"; readonly from: string; readonly path: string }
  | { readonly op: "copy"; readonly from: string; readonly path: string }
  | { readonly op: "test"; readonly path: string; readonly value: unknown };

export type ConnectionStatus = "booting" | "connected" | "reconnecting" | "auth-lost";
