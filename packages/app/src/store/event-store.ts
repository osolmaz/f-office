import { useSyncExternalStore } from "react";
import { applyJsonPatchImmutable } from "./json-patch.js";
import type { AppState, ConnectionStatus, PatchOp, Signal } from "./types.js";

export interface StoreSnapshot {
  readonly state: AppState | null;
  readonly seq: number;
  readonly connection: ConnectionStatus;
  readonly reconnectAttempt: number;
}

type Listener = () => void;
type SignalListener = (signal: Signal) => void;

const BACKOFF_MS = [1500, 3000, 6000, 15000] as const;

/**
 * Live SSE store synchronizing server-owned [`AppState`] via RFC 6902 JSON Patch.
 *
 * Detects sequence gaps or patch application errors and automatically resyncs with a fresh
 * snapshot, while fanning out transient [`Signal`]s (`focus`, `highlight`, `toast`) to listeners.
 */
export class LocalEventStore {
  private readonly baseUrl: string;
  private snapshot: StoreSnapshot = {
    state: null,
    seq: -1,
    connection: "booting",
    reconnectAttempt: 0,
  };
  private readonly listeners = new Set<Listener>();
  private readonly signalListeners = new Set<SignalListener>();
  private source: EventSource | null = null;
  private reconnectTimer: number | null = null;
  private stopped = false;

  constructor(baseUrl = "") {
    this.baseUrl = baseUrl.replace(/\/+$/, "");
  }

  getSnapshot = (): StoreSnapshot => this.snapshot;

  subscribe = (listener: Listener): (() => void) => {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  };

  onSignal(listener: SignalListener): () => void {
    this.signalListeners.add(listener);
    return () => {
      this.signalListeners.delete(listener);
    };
  }

  start(): void {
    this.stopped = false;
    this.connect(false);
  }

  stop(): void {
    this.stopped = true;
    this.closeSource();
    if (this.reconnectTimer !== null) {
      window.clearTimeout(this.reconnectTimer);
      this.reconnectTimer = null;
    }
  }

  reconnectNow(): void {
    if (this.reconnectTimer !== null) {
      window.clearTimeout(this.reconnectTimer);
      this.reconnectTimer = null;
    }
    this.connect(false);
  }

  /** Exposed for deterministic unit testing of snapshot/patch/gap handling. */
  handleSnapshot(seq: number, state: AppState): void {
    this.updateSnapshot({
      state,
      seq,
      connection: "connected",
      reconnectAttempt: 0,
    });
  }

  /** Returns `false` if a sequence gap or invalid patch requires a full resync. */
  handlePatch(seq: number, ops: readonly PatchOp[]): boolean {
    if (this.snapshot.state === null) {
      return false;
    }
    if (seq <= this.snapshot.seq) {
      return true;
    }
    if (seq !== this.snapshot.seq + 1) {
      return false;
    }
    try {
      const nextState = applyJsonPatchImmutable(this.snapshot.state, ops);
      this.updateSnapshot({
        state: nextState,
        seq,
        connection: "connected",
        reconnectAttempt: 0,
      });
      return true;
    } catch {
      return false;
    }
  }

  handleSignal(signal: Signal): void {
    for (const listener of this.signalListeners) {
      listener(signal);
    }
  }

  private connect(useLastEventId: boolean): void {
    if (this.stopped) {
      return;
    }
    this.closeSource();
    const url =
      useLastEventId && this.snapshot.seq >= 0
        ? `${this.baseUrl}/api/events?lastEventId=${this.snapshot.seq}`
        : `${this.baseUrl}/api/events`;
    const es = new EventSource(url, { withCredentials: true });
    this.source = es;

    es.addEventListener("snapshot", (ev) => {
      const msg = ev as MessageEvent<string>;
      const seq = Number.parseInt(msg.lastEventId || "0", 10);
      try {
        const parsed = JSON.parse(msg.data) as AppState;
        this.handleSnapshot(Number.isNaN(seq) ? 0 : seq, parsed);
      } catch {
        this.scheduleReconnect(false);
      }
    });

    es.addEventListener("patch", (ev) => {
      const msg = ev as MessageEvent<string>;
      const seq = Number.parseInt(msg.lastEventId || "-1", 10);
      try {
        const ops = JSON.parse(msg.data) as PatchOp[];
        const ok = this.handlePatch(seq, ops);
        if (!ok) {
          this.connect(false);
        }
      } catch {
        this.connect(false);
      }
    });

    es.addEventListener("signal", (ev) => {
      const msg = ev as MessageEvent<string>;
      try {
        const parsed = JSON.parse(msg.data) as Signal;
        this.handleSignal(parsed);
      } catch {
        // Ignore malformed transient signal
      }
    });

    es.onerror = () => {
      this.closeSource();
      void this.probeAuthOrReconnect();
    };
  }

  private async probeAuthOrReconnect(): Promise<void> {
    if (this.stopped) {
      return;
    }
    try {
      const probe = await fetch(`${this.baseUrl}/api/workspace/active`, {
        method: "POST",
        credentials: "same-origin",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ doc_id: "" }),
      });
      if (probe.status === 401 || probe.status === 403) {
        this.updateSnapshot({
          ...this.snapshot,
          connection: "auth-lost",
        });
        return;
      }
    } catch {
      // Server unreachable; fall through to reconnect backoff.
    }
    this.scheduleReconnect(true);
  }

  private scheduleReconnect(useLastEventId: boolean): void {
    if (this.stopped) {
      return;
    }
    const nextAttempt = this.snapshot.reconnectAttempt + 1;
    const delay = BACKOFF_MS[Math.min(nextAttempt - 1, BACKOFF_MS.length - 1)] ?? 15000;
    this.updateSnapshot({
      ...this.snapshot,
      connection: "reconnecting",
      reconnectAttempt: nextAttempt,
    });
    this.reconnectTimer = window.setTimeout(() => {
      this.reconnectTimer = null;
      this.connect(useLastEventId);
    }, delay);
  }

  private closeSource(): void {
    if (this.source) {
      this.source.close();
      this.source = null;
    }
  }

  private updateSnapshot(next: StoreSnapshot): void {
    this.snapshot = next;
    for (const listener of this.listeners) {
      listener();
    }
  }
}

export const eventStore = new LocalEventStore();

export function useStoreSnapshot(store: LocalEventStore = eventStore): StoreSnapshot {
  return useSyncExternalStore(store.subscribe, store.getSnapshot, store.getSnapshot);
}
