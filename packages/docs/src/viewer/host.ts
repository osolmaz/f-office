import {
  fontNeedsSchema,
  frameSchema,
  openedSchema,
  reason,
  type Frame,
  type FromWorker,
  type ToWorker,
} from "./protocol.js";
import { CopyQueue } from "./print-copies.js";
import {
  VIEW_CALLS,
  type Reply,
  type Session,
  type ViewMessage,
} from "./session-calls.js";
import { blobReader, encodeDrawing, type ReadAt } from "./transfer.js";

/** The loaded WebAssembly module. */
export type Engine = {
  fontsNeeded: (docx: Uint8Array, target: string | null) => string;
  fontsNeededSource?: (
    byteLength: number,
    readAt: ReadAt,
    target: string | null,
  ) => string;
  memoryBytes?: () => number;
  progressiveDraft?: boolean;
  session: () => Session;
};

/** Posts a message to the element, with the buffers or bitmaps that it hands over. */
export type Post = (message: FromWorker, transfer?: Transferable[]) => void;

/** Loads the module from the URL of its glue, with the URL of its WebAssembly file when it is
 * not the glue's own. */
export type Load = (module: string, wasm: string | null) => Promise<Engine>;

/** Fetches the bytes at a URL. */
export type Fetch = (url: string) => Promise<ArrayBuffer>;

/** Fetches with the browser's `fetch`, which keeps the data in its HTTP cache. */
export const BROWSER_FETCH: Fetch = async (url) => {
  const response = await fetch(url);
  if (!response.ok) {
    throw new Error(`${url}: ${String(response.status)}`);
  }
  return response.arrayBuffer();
};

/** The word dictionaries: not asked for, being fetched, held, or failed to load. */
type Dictionaries =
  | { readonly state: "none" | "fetching" | "failed" }
  | { readonly state: "held"; readonly blob: Uint8Array };

const NOT_LOADED = "the WebAssembly module is not loaded";
const NO_DICTIONARIES: Dictionaries = { state: "none" };
const NOT_OPEN = "no document is open";

/**
 * The worker's side of the viewer: it runs the messages of the element one after the other on
 * the session of the WebAssembly module, posts a frame after each, and then draws the pages
 * that the frames asked for, one at a time, so that a new message can come between two pages.
 * The core asks for each drawing once, so the host keeps the asks in a queue: a new ask of a
 * page replaces the older one, and the asks of pages that a frame no longer shows go, after
 * which the core forgets them and asks again when it shows them. A zoom gesture empties the
 * queue, as the core forgets its asks then. When a frame says that the document's text needs
 * the word dictionaries, the host fetches their blob once, outside the queue, gives it to the
 * session in the queue, and keeps it for the documents that open later.
 */
export class Host {
  readonly #load: Load;
  readonly #post: Post;
  readonly #later: (run: () => void) => void;
  readonly #fetch: Fetch;
  #dictionariesUrl = "";
  #dictionaries = NO_DICTIONARIES;
  #queue: Promise<void> = Promise.resolve();
  #engine: Engine | null = null;
  #session: Session | null = null;
  #docx: Uint8Array | Blob | null = null;
  #target: string | null = null;
  #drawing = false;
  #copying = false;
  #gesturing = false;
  #copyIdleTimer: ReturnType<typeof setTimeout> | null = null;
  #asked: Frame["draw"] = [];
  readonly #failed = new Set<string>();
  readonly #copies: CopyQueue;
  readonly #copyIdleMs: number;
  readonly #useImageBitmap: boolean;

  constructor(
    load: Load,
    post: Post,
    later: (run: () => void) => void = (run) => setTimeout(run, 0),
    fetchData: Fetch = BROWSER_FETCH,
    copies = new CopyQueue(),
    copyIdleMs = 0,
    useImageBitmap = false,
  ) {
    this.#load = load;
    this.#post = post;
    this.#later = later;
    this.#fetch = fetchData;
    this.#copies = copies;
    this.#copyIdleMs = copyIdleMs;
    this.#useImageBitmap = useImageBitmap;
  }

  /** Runs a message after the ones before it, and resolves when it ran. */
  handle(message: ToWorker): Promise<void> {
    return this.#run(() => this.#apply(message));
  }

  /** Runs `work` after the work before it, and posts the error that it throws. */
  #run(work: () => Promise<void> | void): Promise<void> {
    this.#queue = this.#queue.then(async () => {
      try {
        await work();
      } catch (error: unknown) {
        this.#post({ kind: "error", message: reason(error) });
      }
    });
    return this.#queue;
  }

  async #apply(message: ToWorker): Promise<void> {
    if (message.kind === "init") {
      this.#dictionariesUrl = message.dictionaries;
      this.#engine = await this.#load(message.module, message.wasm);
      this.#post({ kind: "ready" });
    } else if (message.kind === "needs") {
      await this.#needs(message.docx, message.target);
    } else if (message.kind === "open") {
      await this.#open(message.fonts);
      this.#update();
    } else if (message.kind === "close") {
      this.#close();
    } else {
      const reply = this.#view(message);
      if (reply?.post) {
        this.#post(reply.post, reply.transfer);
      }
      if (reply?.frame !== false) {
        this.#update();
      }
    }
  }

  async #needs(docx: ArrayBuffer | Blob, target: string | null): Promise<void> {
    if (!this.#engine) {
      throw new Error(NOT_LOADED);
    }
    this.#target = target;
    let rawNeeds: string;
    if (docx instanceof Blob) {
      const reader = this.#engine.fontsNeededSource ? blobReader(docx) : null;
      if (reader && this.#engine.fontsNeededSource) {
        this.#docx = docx;
        rawNeeds = this.#engine.fontsNeededSource(docx.size, reader, target);
      } else {
        const bytes = new Uint8Array(await docx.arrayBuffer());
        this.#docx = bytes;
        rawNeeds = this.#engine.fontsNeeded(bytes, target);
      }
    } else {
      const bytes = new Uint8Array(docx);
      this.#docx = bytes;
      rawNeeds = this.#engine.fontsNeeded(bytes, target);
    }
    const needs = fontNeedsSchema.parse(JSON.parse(rawNeeds));
    this.#post({ kind: "needs", needs });
  }

  #resetSession(): void {
    this.#session?.free?.();
    this.#session = null;
    this.#asked = [];
    this.#gesturing = false;
    this.#clearCopyTimer();
    this.#copies.stop();
    this.#failed.clear();
  }

  #close(): void {
    this.#resetSession();
    this.#docx = null;
    this.#post({
      kind: "closed",
      memoryBytes: this.#engine?.memoryBytes?.() ?? 0,
    });
  }

  async #open(fonts: ArrayBuffer[]): Promise<void> {
    if (!this.#engine || !this.#docx) {
      throw new Error(NOT_LOADED);
    }
    this.#resetSession();
    const session = this.#engine.session();
    if (this.#engine.progressiveDraft) {
      session.setProgressiveDraft?.(true);
    }
    if (this.#dictionaries.state === "held") {
      session.addDictionaries(this.#dictionaries.blob);
    }
    let fontsSkipped = 0;
    for (const font of fonts) {
      try {
        session.addFont(new Uint8Array(font));
      } catch {
        fontsSkipped += 1;
      }
    }
    const rawOpened = await this.#openDocx(session, this.#docx, this.#target);
    const opened = openedSchema.parse(JSON.parse(rawOpened));
    this.#session = session;
    const memoryBytes = this.#engine.memoryBytes?.();
    this.#post({
      kind: "opened",
      fontsSkipped,
      ...(memoryBytes !== undefined ? { memoryBytes } : {}),
      ...opened,
    });
  }

  async #openDocx(
    session: Session,
    docx: Uint8Array | Blob,
    target: string | null,
  ): Promise<string> {
    if (docx instanceof Blob) {
      const reader = session.openSource ? blobReader(docx) : null;
      if (reader && session.openSource) {
        return session.openSource(docx.size, reader, target);
      }
      return session.open(new Uint8Array(await docx.arrayBuffer()), target);
    }
    return session.open(docx, target);
  }

  #view(message: ViewMessage): Reply {
    const session = this.#openSession();
    this.#trackCopyActivity(message);
    const call = VIEW_CALLS[message.kind] as (
      session: Session,
      message: ViewMessage,
    ) => Reply;
    return call(session, message);
  }

  #trackCopyActivity(message: ViewMessage): void {
    if (message.kind === "gesture") {
      this.#asked = [];
      this.#gesturing = true;
      this.#deferCopies();
    } else if (message.kind === "gesture-end") {
      this.#gesturing = false;
      this.#deferCopies();
    } else if (
      message.kind === "scroll" ||
      message.kind === "zoom" ||
      message.kind === "step"
    ) {
      this.#deferCopies();
    } else if (message.kind === "print-copies") {
      this.#copies.start(message.pages, message.limit);
      this.#deferCopies();
      this.#kick();
    }
  }

  #deferCopies(): void {
    if (this.#copyIdleMs <= 0) {
      return;
    }
    this.#clearCopyTimer();
    this.#copyIdleTimer = setTimeout(() => {
      this.#copyIdleTimer = null;
      this.#kick();
    }, this.#copyIdleMs);
  }

  #clearCopyTimer(): void {
    if (this.#copyIdleTimer !== null) {
      clearTimeout(this.#copyIdleTimer);
      this.#copyIdleTimer = null;
    }
  }

  #openSession(): Session {
    if (!this.#session) {
      throw new Error(NOT_OPEN);
    }
    return this.#session;
  }

  /** Posts the frame, takes its asks, and starts drawing when one waits. */
  #update(): void {
    const session = this.#openSession();
    const frame = frameSchema.parse(JSON.parse(session.frame()));
    this.#post({ kind: "frame", frame });
    if (frame.needsDictionaries) {
      this.#fetchDictionaries();
    }
    const shown = new Set(frame.pages.map((page) => page.index));
    const asked = frame.draw.map((request) => request.page);
    const older = this.#asked.filter(
      (request) => !asked.includes(request.page),
    );
    const kept = older.filter((request) => shown.has(request.page));
    if (kept.length < older.length) {
      session.forgetRequests();
    }
    this.#asked = [...frame.draw, ...kept].filter(
      (request) => !this.#failed.has(key(request)),
    );
    this.#kick();
  }

  /** Draws the next drawing for the screen, or else the next print copy, a moment later,
   * unless one is on its way. */
  #kick(): void {
    const wantsScreen = this.#asked.length > 0;
    const canCopy =
      !wantsScreen &&
      !this.#copying &&
      !this.#gesturing &&
      this.#copyIdleTimer === null &&
      this.#copies.waiting;
    if (this.#drawing || (!wantsScreen && !canCopy)) {
      return;
    }
    this.#drawing = true;
    this.#later(() => {
      this.#drawing = false;
      this.#drawNext();
    });
  }

  /** Draws the next print copy outside the message queue while no screen drawing waits, so
   * background PNG encoding never blocks scroll, zoom or screen redraws. */
  #copyNext(session: Session): void {
    if (this.#copying) {
      return;
    }
    this.#copying = true;
    void this.#copies
      .next(session)
      .then((copy) => {
        if (copy && this.#session === session) {
          this.#post(copy);
        }
      })
      .finally(() => {
        this.#copying = false;
        this.#kick();
      });
  }

  /** Fetches the word dictionaries once, and gives them to the session in the queue. */
  #fetchDictionaries(): void {
    if (this.#dictionaries.state !== "none") {
      return;
    }
    this.#dictionaries = { state: "fetching" };
    const url = this.#dictionariesUrl;
    void this.#fetch(url).then(
      (buffer) =>
        this.#run(() => {
          const blob = new Uint8Array(buffer);
          this.#session?.addDictionaries(blob);
          this.#dictionaries = { state: "held", blob };
        }),
      (error: unknown) => {
        this.#dictionaries = { state: "failed" };
        this.#post({ kind: "error", message: reason(error) });
      },
    );
  }

  #drawNext(): void {
    const session = this.#session;
    const next = this.#asked.shift();
    if (!session) {
      return;
    }
    if (!next) {
      this.#copyNext(session);
      return;
    }
    try {
      const encoded = encodeDrawing(
        next.page,
        next.dpi,
        session.draw(next.page, next.dpi),
        this.#useImageBitmap,
      );
      if (encoded instanceof Promise) {
        this.#drawing = true;
        void encoded
          .then(({ message, transfer }) => {
            if (this.#session === session) this.#post(message, transfer);
            else message.bitmap?.close();
          })
          .catch((error: unknown) => {
            this.#failed.add(key(next));
            this.#post({ kind: "error", message: reason(error) });
          })
          .finally(() => {
            this.#drawing = false;
            if (this.#session === session) this.#update();
          });
        return;
      }
      this.#post(encoded.message, encoded.transfer);
    } catch (error) {
      this.#failed.add(key(next));
      this.#post({ kind: "error", message: reason(error) });
    }
    this.#update();
  }
}

function key(request: Frame["draw"][number]): string {
  return `${String(request.page)}@${String(request.dpi)}`;
}
