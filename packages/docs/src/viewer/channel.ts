import type { FromWorker, ToWorker } from "./protocol.js";

/** The calls of a worker that the element makes. */
export type WorkerLike = {
  postMessage: (message: ToWorker, transfer: Transferable[]) => void;
  terminate: () => void;
  onmessage: ((event: MessageEvent<FromWorker>) => void) | null;
};

/** A message of the worker that answers an ask. */
export type Answer = Extract<
  FromWorker,
  { kind: "ready" | "needs" | "opened" | "closed" | "pdf" | "text" | "markdown" }
>;

/** A message to the worker that carries a correlation request ID. */
export type AskMessage = Extract<
  ToWorker,
  { kind: "init" | "needs" | "open" | "close" | "pdf" | "text" | "markdown" }
>;

const ANSWER_KINDS: ReadonlySet<FromWorker["kind"]> = new Set<Answer["kind"]>([
  "ready",
  "needs",
  "opened",
  "closed",
  "pdf",
  "text",
  "markdown",
]);

/** Whether `message` answers an ask. */
export function isAnswer(message: FromWorker): message is Answer {
  return ANSWER_KINDS.has(message.kind);
}

/** The ask that waits for the worker's correlated answer of a kind. */
type Waiting = {
  readonly id: number;
  readonly kind: Answer["kind"];
  readonly resolve: (message: FromWorker) => void;
  readonly reject: (error: Error) => void;
};

/**
 * The element's talk with its worker: the messages that it posts, and the one ask at a time
 * that waits for the worker's correlated answer (`reqId`) of a kind, which a newer ask, a
 * correlated error, or the removal of the element rejects.
 */
export class WorkerChannel {
  #worker: WorkerLike | null = null;
  #waiting: Waiting | null = null;
  #nextId = 1;

  /** Talks with `worker`, whose messages go to `receive`. */
  connect(worker: WorkerLike, receive: (message: FromWorker) => void): void {
    worker.onmessage = (event) => {
      receive(event.data);
    };
    this.#worker = worker;
  }

  /** Ends the talk: terminates the worker and rejects the waiting ask. */
  disconnect(): void {
    this.#worker?.terminate();
    this.#worker = null;
    this.#waiting?.reject(new Error("the viewer was removed"));
    this.#waiting = null;
  }

  /** Posts `message` with a fresh `reqId`, and resolves with the worker's matching answer. */
  ask(
    kind: Waiting["kind"],
    message: AskMessage,
    transfer: Transferable[] = [],
  ): Promise<FromWorker> {
    return new Promise((resolve, reject) => {
      this.#waiting?.reject(new Error("a newer file was opened"));
      const id = this.#nextId++;
      this.#waiting = { id, kind, resolve, reject };
      this.post({ ...message, reqId: id }, transfer);
    });
  }

  /** Posts `message` with the buffers `transfer`, which it hands over. */
  post(message: ToWorker, transfer: Transferable[] = []): void {
    if (!this.#worker) {
      throw new Error("the viewer is not in a document");
    }
    this.#worker.postMessage(message, transfer);
  }

  /** Resolves the waiting ask when `message` matches its kind and `reqId`. */
  answer(message: Answer): void {
    if (
      this.#waiting &&
      this.#waiting.kind === message.kind &&
      (message.reqId === undefined || message.reqId === this.#waiting.id)
    ) {
      this.#waiting.resolve(message);
      this.#waiting = null;
    }
  }

  /**
   * Rejects the waiting ask when `reqId` matches it (excluding unsolicited background errors
   * whose `reqId` is undefined, and never consuming `"ready"` failures silently), returning
   * whether an ask consumed the error.
   */
  reject(message: string, reqId?: number): boolean {
    if (!this.#waiting || this.#waiting.kind === "ready") {
      return false;
    }
    if (reqId !== undefined && reqId !== this.#waiting.id) {
      return false;
    }
    if (reqId === undefined) {
      return false;
    }
    this.#waiting.reject(new Error(message));
    this.#waiting = null;
    return true;
  }
}
