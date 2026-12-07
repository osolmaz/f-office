import type { Annotation } from "./types.js";

function normalizeBaseUrl(baseUrl: string): string {
  return baseUrl.replace(/\/+$/, "");
}

async function apiRequest<T>(baseUrl: string, path: string, init: RequestInit = {}): Promise<T> {
  const response = await fetch(`${baseUrl}${path}`, {
    ...init,
    credentials: "same-origin",
    headers: {
      ...(init.body ? { "Content-Type": "application/json" } : {}),
      ...(init.headers ?? {}),
    },
  });
  if (!response.ok) {
    const text = await response.text().catch(() => response.statusText);
    const err = new Error(text || `HTTP ${response.status}`) as Error & { status?: number };
    err.status = response.status;
    throw err;
  }
  const ct = response.headers.get("content-type") ?? "";
  if (ct.includes("application/json")) {
    return (await response.json()) as T;
  }
  return undefined as T;
}

/** Exchanges a single-use `#bootstrap=<token>` hash for an HttpOnly session cookie and strips it. */
export async function exchangeBootstrapFromHash(baseUrl = ""): Promise<void> {
  const hash = window.location.hash || "";
  const match = hash.match(/bootstrap=([a-f0-9]+)/i);
  if (!match || !match[1]) {
    return;
  }
  const root = normalizeBaseUrl(baseUrl);
  try {
    await apiRequest<{ ok: boolean }>(root, "/api/auth/session", {
      method: "POST",
      body: JSON.stringify({ token: match[1] }),
    });
  } finally {
    window.history.replaceState(null, "", window.location.pathname + window.location.search);
  }
}

export function createWorkspaceApi(baseUrl = "") {
  const root = normalizeBaseUrl(baseUrl);
  return {
    openPath(path: string, focus = true): Promise<{ doc_id: string }> {
      return apiRequest(root, "/api/workspace/open", {
        method: "POST",
        body: JSON.stringify({ path, focus }),
      });
    },
    openDocId(docId: string, focus = true): Promise<{ doc_id: string }> {
      return apiRequest(root, "/api/workspace/open", {
        method: "POST",
        body: JSON.stringify({ doc_id: docId, focus }),
      });
    },
    closeDoc(docId: string): Promise<{ ok: boolean }> {
      return apiRequest(root, "/api/workspace/close", {
        method: "POST",
        body: JSON.stringify({ doc_id: docId }),
      });
    },
    setActive(docId: string): Promise<{ ok: boolean }> {
      return apiRequest(root, "/api/workspace/active", {
        method: "POST",
        body: JSON.stringify({ doc_id: docId }),
      });
    },
    reorderTabs(tabOrder: readonly string[]): Promise<{ ok: boolean }> {
      return apiRequest(root, "/api/workspace/order", {
        method: "POST",
        body: JSON.stringify({ tab_order: tabOrder }),
      });
    },
    removeRecent(docId: string): Promise<{ ok: boolean }> {
      return apiRequest(root, `/api/workspace/recent/${encodeURIComponent(docId)}`, {
        method: "DELETE",
      });
    },
    mountFolder(path: string): Promise<{ folder_id: string }> {
      return apiRequest(root, "/api/workspace/folders", {
        method: "POST",
        body: JSON.stringify({ path }),
      });
    },
    unmountFolder(folderId: string): Promise<{ ok: boolean }> {
      return apiRequest(root, `/api/workspace/folders/${encodeURIComponent(folderId)}`, {
        method: "DELETE",
      });
    },
    updateSelection(
      docId: string,
      page: number,
      addresses: readonly string[],
      textPreview: string | null,
    ): Promise<{ ok: boolean }> {
      return apiRequest(root, `/api/docs/${encodeURIComponent(docId)}/state`, {
        method: "POST",
        body: JSON.stringify({ page, addresses, text_preview: textPreview }),
      });
    },
    addAnnotation(docId: string, addresses: readonly string[], note: string): Promise<Annotation> {
      return apiRequest(root, `/api/docs/${encodeURIComponent(docId)}/annotations`, {
        method: "POST",
        body: JSON.stringify({ addresses, note }),
      });
    },
    deleteAnnotation(docId: string, annId: string): Promise<{ ok: boolean }> {
      return apiRequest(
        root,
        `/api/docs/${encodeURIComponent(docId)}/annotations/${encodeURIComponent(annId)}`,
        { method: "DELETE" },
      );
    },
    pinRev(docId: string, rev: string | null): Promise<{ ok: boolean }> {
      return apiRequest(root, `/api/docs/${encodeURIComponent(docId)}/pin`, {
        method: "POST",
        body: JSON.stringify({ rev }),
      });
    },
    undo(docId: string): Promise<{ restored_rev: string }> {
      return apiRequest(root, `/api/docs/${encodeURIComponent(docId)}/undo`, {
        method: "POST",
        body: JSON.stringify({}),
      });
    },
    redo(docId: string): Promise<{ restored_rev: string }> {
      return apiRequest(root, `/api/docs/${encodeURIComponent(docId)}/redo`, {
        method: "POST",
        body: JSON.stringify({}),
      });
    },
    restoreRev(docId: string, rev: string): Promise<{ restored_rev: string }> {
      return apiRequest(root, `/api/docs/${encodeURIComponent(docId)}/restore`, {
        method: "POST",
        body: JSON.stringify({ rev }),
      });
    },
    reloadDoc(docId: string): Promise<{ ok: boolean }> {
      return apiRequest(root, `/api/docs/${encodeURIComponent(docId)}/reload`, {
        method: "POST",
        body: JSON.stringify({}),
      });
    },
  };
}

export type WorkspaceApi = ReturnType<typeof createWorkspaceApi>;

export const workspaceApi = createWorkspaceApi("");
