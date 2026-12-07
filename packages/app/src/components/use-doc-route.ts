import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import type { WorkspaceApi } from "../store/api.js";
import type { AppState } from "../store/types.js";
import {
  claimLeadTab,
  isLeadTab,
  locationWithDoc,
  readDocRoute,
  resolveDocRoute,
  type LeadStorage,
  type ParsedDocRoute,
} from "../utils/doc-route.js";

export interface DocRouteOptions {
  readonly state: AppState | null;
  readonly workspaceApi: Pick<WorkspaceApi, "openDocId" | "setActive">;
  /** Called when the server could not open the document that this browser tab asked for. */
  readonly onOpenError: (docId: string, error: unknown) => void;
  /** Local storage for the record of the browser tab used last; the window's by default. */
  readonly storage?: LeadStorage | null;
}

export interface DocRoute {
  /** The document that this browser tab shows, or null for the start view. */
  readonly shownDocId: string | null;
  /** True while this browser tab waits for the server to open the document it asked for. */
  readonly opening: boolean;
  /** Shows a document in this browser tab, opens it when needed, and makes it the workspace's active one. */
  readonly showDoc: (docId: string) => void;
  /** Whether this browser tab is the one that the person used last. */
  readonly isLead: () => boolean;
}

function windowStorage(): LeadStorage | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

function newTabId(): string {
  return typeof crypto !== "undefined" && typeof crypto.randomUUID === "function"
    ? crypto.randomUUID()
    : `${Date.now().toString(36)}-${Math.random().toString(36).slice(2)}`;
}

/**
 * The document of one browser tab, addressed by a readable `/d/<workspace-path>` URL (with
 * backwards-compatible support for legacy `/?doc=<doc_id>` links). Each browser tab keeps its
 * own document so the server's `active_doc_id` moves no other tab, while the last-used ("lead")
 * tab follows `foffice open` and agent focus signals.
 */
export function useDocRoute({ state, workspaceApi, onOpenError, storage }: DocRouteOptions): DocRoute {
  const [tabId] = useState(newTabId);
  const [pendingRoute, setPendingRoute] = useState<ParsedDocRoute | null>(() => readDocRoute(window.location));
  const [viewDocId, setViewDocId] = useState<string | null>(() => {
    const initial = readDocRoute(window.location);
    return initial?.kind === "id" ? initial.docId : null;
  });

  const store = storage === undefined ? windowStorage() : storage;
  const storeRef = useRef(store);
  const stateRef = useRef(state);
  const viewRef = useRef(viewDocId);
  const errorRef = useRef(onOpenError);
  /** True when the next URL sync should push a new history entry (explicit user navigation). */
  const pushNextUrlRef = useRef(false);
  useEffect(() => {
    storeRef.current = store;
    stateRef.current = state;
    viewRef.current = viewDocId;
    errorRef.current = onOpenError;
  });

  /** Documents that this tab asked the server to open and that have not arrived yet. */
  const pending = useRef(new Set<string>());
  /** The document of `viewDocId` once the state held it, to tell a closed document from a pending one. */
  const seenOpen = useRef<string | null>(null);
  /** The server's active document at the last state, or undefined before the first state. */
  const lastActive = useRef<string | null | undefined>(undefined);

  // Resolve a `/d/<path>` route from the address bar as soon as the first workspace snapshot arrives.
  useLayoutEffect(() => {
    if (!state || !pendingRoute) {
      return;
    }
    const resolved = resolveDocRoute(pendingRoute, state);
    setPendingRoute(null);
    if (resolved) {
      setViewDocId(resolved);
    }
  }, [pendingRoute, state]);

  const activeDocId = state?.workspace.active_doc_id ?? null;
  const shownDocId = pendingRoute?.kind === "path" && state === null ? null : (viewDocId ?? activeDocId);
  const opening =
    (pendingRoute !== null && state === null) ||
    (viewDocId !== null && state !== null && state.docs[viewDocId] === undefined);

  const isLead = useCallback(() => isLeadTab(storeRef.current, tabId), [tabId]);

  const requestOpen = useCallback(
    (docId: string, focus: boolean) => {
      pending.current.add(docId);
      workspaceApi.openDocId(docId, focus).catch((error: unknown) => {
        pending.current.delete(docId);
        setViewDocId((current) => (current === docId ? null : current));
        errorRef.current(docId, error);
      });
    },
    [workspaceApi],
  );

  const showDoc = useCallback(
    (docId: string) => {
      claimLeadTab(storeRef.current, tabId);
      setPendingRoute(null);
      if (docId !== viewRef.current) {
        pushNextUrlRef.current = true;
      }
      setViewDocId(docId);
      const snapshot = stateRef.current;
      if (snapshot?.docs[docId]) {
        if (snapshot.workspace.active_doc_id !== docId) {
          void workspaceApi.setActive(docId).catch(() => {});
        }
      } else if (!pending.current.has(docId)) {
        requestOpen(docId, true);
      }
    },
    [requestOpen, tabId, workspaceApi],
  );

  // Browser Back / Forward navigates across previously viewed `/d/<path>` documents.
  useEffect(() => {
    const onPopState = () => {
      const parsed = readDocRoute(window.location);
      const snapshot = stateRef.current;
      if (!parsed) {
        setPendingRoute(null);
        setViewDocId(null);
        return;
      }
      if (!snapshot) {
        setPendingRoute(parsed);
        if (parsed.kind === "id") {
          setViewDocId(parsed.docId);
        }
        return;
      }
      const resolved = resolveDocRoute(parsed, snapshot);
      setPendingRoute(null);
      setViewDocId(resolved);
      if (resolved && snapshot.docs[resolved] && snapshot.workspace.active_doc_id !== resolved) {
        void workspaceApi.setActive(resolved).catch(() => {});
      }
    };
    window.addEventListener("popstate", onPopState);
    return () => window.removeEventListener("popstate", onPopState);
  }, [workspaceApi]);

  // The tab that the person brings to the front claims the lead and tells the server what it shows.
  useEffect(() => {
    const claim = () => {
      claimLeadTab(storeRef.current, tabId);
      const snapshot = stateRef.current;
      const shown = viewRef.current ?? snapshot?.workspace.active_doc_id ?? null;
      if (snapshot && shown && snapshot.docs[shown] && snapshot.workspace.active_doc_id !== shown) {
        void workspaceApi.setActive(shown).catch(() => {});
      }
    };
    const onVisibility = () => {
      if (document.visibilityState === "visible") {
        claim();
      }
    };
    // A tab that loads in the background, such as from a middle click, leaves the lead where it is.
    if (document.visibilityState === "visible") {
      claimLeadTab(storeRef.current, tabId);
    }
    window.addEventListener("focus", claim);
    document.addEventListener("visibilitychange", onVisibility);
    return () => {
      window.removeEventListener("focus", claim);
      document.removeEventListener("visibilitychange", onVisibility);
    };
  }, [tabId, workspaceApi]);

  // The lead tab follows a change of the workspace's active document; the first state only sets the mark.
  useEffect(() => {
    if (!state) {
      return;
    }
    const previous = lastActive.current;
    lastActive.current = activeDocId;
    if (previous === undefined || previous === activeDocId || activeDocId === null) {
      return;
    }
    if (isLead()) {
      setViewDocId(activeDocId);
    }
  }, [activeDocId, isLead, state]);

  // A document of a link that is not open yet opens without focus; one that closed gives way to the
  // active document. A layout effect, so that no frame shows a closed document as opening.
  useLayoutEffect(() => {
    if (!state || viewDocId === null) {
      return;
    }
    if (state.docs[viewDocId]) {
      seenOpen.current = viewDocId;
      pending.current.delete(viewDocId);
      return;
    }
    if (seenOpen.current === viewDocId) {
      seenOpen.current = null;
      setViewDocId(null);
      return;
    }
    if (!pending.current.has(viewDocId)) {
      requestOpen(viewDocId, false);
    }
  }, [requestOpen, state, viewDocId]);

  // Keep the address bar synced to `/d/<readable-path>` so reloads and copied links stay readable.
  const ready = state !== null && pendingRoute === null;
  useEffect(() => {
    if (!ready) {
      return;
    }
    const current = `${window.location.pathname}${window.location.search}${window.location.hash}`;
    const next = locationWithDoc(window.location, shownDocId, state);
    const shouldPush = pushNextUrlRef.current;
    pushNextUrlRef.current = false;
    if (next !== current) {
      if (shouldPush) {
        window.history.pushState(window.history.state, "", next);
      } else {
        window.history.replaceState(window.history.state, "", next);
      }
    }
  }, [ready, shownDocId, state]);

  return { shownDocId, opening, showDoc, isLead };
}
