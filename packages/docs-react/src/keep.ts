import { parseView, type View } from "@f-office/docs/chrome";

/** The largest file kept across reloads, in bytes: 50 MB. */
export const KEEP_LIMIT = 50_000_000;

/** How long the view stays still before persisting it, in milliseconds. */
export const VIEW_DELAY = 400;

/** A document kept in browser-private storage: its name, bytes, and last view. */
export type Kept = {
  readonly name: string;
  readonly bytes: ArrayBuffer;
  readonly view: View | null;
};

/** Outcome of attempting to persist an opened file across reloads. */
export type KeepResult = "kept" | "too-large" | "failed";

/** User-facing note describing persistence status. */
export const KEEP_NOTES: Record<KeepResult, string> = {
  kept: "Kept in this browser until you close it",
  "too-large": `Not kept across a reload: larger than ${String(KEEP_LIMIT / 1_000_000)} MB`,
  failed: "Not kept across a reload: the browser's storage is blocked or full",
};

/** Storage slots for the persisted document. */
export type Slot = "name" | "bytes" | "view";

/** Storage adapter for reading, writing, and removing kept slots. */
export type Slots = {
  read: (slot: Slot) => Promise<ArrayBuffer | null>;
  write: (slot: Slot, data: ArrayBuffer) => Promise<void>;
  remove: (slot: Slot) => Promise<void>;
};

function encode(value: unknown): ArrayBuffer {
  return new TextEncoder().encode(JSON.stringify(value)).slice().buffer;
}

function decodeJson(data: ArrayBuffer | null): unknown {
  if (data === null) {
    return null;
  }
  return JSON.parse(new TextDecoder().decode(data)) as unknown;
}

function decodeName(data: ArrayBuffer | null): string | null {
  const value = decodeJson(data);
  return typeof value === "string" ? value : null;
}

function decodeView(data: ArrayBuffer | null): View | null {
  const value = decodeJson(data);
  return value === null ? null : parseView(value);
}

/**
 * Keeps the last opened file and its view in browser-private storage (OPFS with IndexedDB
 * fallback) so reloads reopen it locally. Calls never throw and execute in order.
 */
export class Keeper {
  readonly #slots: Promise<Slots | null>;
  readonly #delay: number;
  #queue: Promise<unknown> = Promise.resolve();
  #holds = false;
  #view: View | null = null;
  #timer: ReturnType<typeof setTimeout> | undefined = undefined;

  constructor(slots: Promise<Slots | null>, delay = VIEW_DELAY) {
    this.#slots = slots.catch(() => null);
    this.#delay = delay;
  }

  /** Loads the kept file, or `null` when none exists or storage cannot be read. */
  load(): Promise<Kept | null> {
    return this.#run(null, async (slots) => {
      const name = decodeName(await slots.read("name"));
      const bytes = await slots.read("bytes");
      if (name === null || bytes === null) {
        return null;
      }
      this.#holds = true;
      return {
        name,
        bytes,
        view: decodeView(await slots.read("view")),
      };
    });
  }

  /** Persists a newly opened file, replacing any previously kept file. */
  keep(name: string, bytes: ArrayBuffer): Promise<KeepResult> {
    this.#cancel();
    this.#holds = false;
    if (bytes.byteLength > KEEP_LIMIT) {
      return this.forget().then(() => "too-large");
    }
    return this.#run("failed", async (slots) => {
      await slots.remove("name");
      await slots.remove("view");
      await slots.write("bytes", bytes.slice(0));
      await slots.write("name", encode(name));
      this.#holds = true;
      return "kept" as const;
    });
  }

  /** Gives the kept file a new name, and keeps its bytes and its view. */
  rename(name: string): Promise<void> {
    return this.#run(undefined, async (slots) => {
      if (this.#holds) {
        await slots.write("name", encode(name));
      }
    });
  }

  /** Persists the current view once scrolling/zooming settles for the debounce delay. */
  keepView(view: View): void {
    this.#cancel();
    this.#view = view;
    this.#timer = setTimeout(() => void this.flush(), this.#delay);
  }

  /** Immediately flushes any pending view write (e.g. on `pagehide`). */
  flush(): Promise<void> {
    const view = this.#view;
    this.#cancel();
    return this.#run(undefined, async (slots) => {
      if (view && this.#holds) {
        await slots.write("view", encode(view));
      }
    });
  }

  /** Removes the kept file and view from browser storage. */
  forget(): Promise<void> {
    this.#cancel();
    this.#holds = false;
    return this.#run(undefined, async (slots) => {
      for (const slot of ["name", "view", "bytes"] as const) {
        await slots.remove(slot);
      }
    });
  }

  #cancel(): void {
    clearTimeout(this.#timer);
    this.#timer = undefined;
    this.#view = null;
  }

  #run<T>(fallback: T, work: (slots: Slots) => Promise<T>): Promise<T> {
    const run = this.#queue.then(async () => {
      const slots = await this.#slots;
      return slots ? await work(slots) : fallback;
    });
    const result = run.catch(() => fallback);
    this.#queue = result;
    return result;
  }
}

/** Minimal OPFS directory interface needed by {@link folderSlots}. */
export type Folder = {
  getFileHandle: (
    name: string,
    options?: { create?: boolean },
  ) => Promise<{
    getFile: () => Promise<Blob>;
    createWritable: () => Promise<{
      write: (data: ArrayBuffer) => Promise<void>;
      close: () => Promise<void>;
    }>;
  }>;
  removeEntry: (name: string) => Promise<void>;
};

function missing(error: unknown): boolean {
  return error instanceof DOMException && error.name === "NotFoundError";
}

/** Stores slots as `.bin` files in an OPFS folder. */
export function folderSlots(folder: Folder): Slots {
  const file = (slot: Slot) => `${slot}.bin`;
  return {
    read: async (slot) => {
      try {
        const handle = await folder.getFileHandle(file(slot));
        return await (await handle.getFile()).arrayBuffer();
      } catch (error) {
        if (missing(error)) {
          return null;
        }
        throw error;
      }
    },
    write: async (slot, data) => {
      const handle = await folder.getFileHandle(file(slot), { create: true });
      const writable = await handle.createWritable();
      await writable.write(data);
      await writable.close();
    },
    remove: async (slot) => {
      await folder.removeEntry(file(slot)).catch((error: unknown) => {
        if (!missing(error)) {
          throw error;
        }
      });
    },
  };
}

const DATABASE = "f-office-viewer";
const STORE = "kept";

/** Stores slots in an IndexedDB object store. */
export function databaseSlots(database: IDBDatabase): Slots {
  const run = <T>(
    mode: IDBTransactionMode,
    work: (store: IDBObjectStore) => IDBRequest<T>,
  ) =>
    new Promise<T>((resolve, reject) => {
      const transaction = database.transaction(STORE, mode);
      const request = work(transaction.objectStore(STORE));
      transaction.oncomplete = () => {
        resolve(request.result);
      };
      transaction.onerror = transaction.onabort = () => {
        reject(transaction.error ?? new Error("the browser's storage refused"));
      };
    });
  return {
    read: async (slot) => {
      const data: unknown = await run("readonly", (store) => store.get(slot));
      return data instanceof ArrayBuffer ? data : null;
    },
    write: async (slot, data) => {
      await run("readwrite", (store) => store.put(data, slot));
    },
    remove: async (slot) => {
      await run("readwrite", (store) => store.delete(slot));
    },
  };
}

/** Opens the IndexedDB database, returning `null` when blocked. */
export function openDatabase(factory: IDBFactory): Promise<IDBDatabase | null> {
  return new Promise((resolve) => {
    const request = factory.open(DATABASE, 1);
    request.onupgradeneeded = () => {
      request.result.createObjectStore(STORE);
    };
    request.onsuccess = () => {
      resolve(request.result);
    };
    request.onerror = () => {
      resolve(null);
    };
  });
}

/** Browser-private storage: OPFS when writable, IndexedDB fallback, or `null` when unavailable. */
export async function browserSlots(): Promise<Slots | null> {
  try {
    if (
      typeof FileSystemFileHandle !== "undefined" &&
      "createWritable" in FileSystemFileHandle.prototype
    ) {
      const root = await navigator.storage.getDirectory();
      return folderSlots(
        await root.getDirectoryHandle(DATABASE, { create: true }),
      );
    }
  } catch {
    // Fall through to IndexedDB.
  }
  try {
    if (typeof indexedDB !== "undefined") {
      const database = await openDatabase(indexedDB);
      return database && databaseSlots(database);
    }
  } catch {
    return null;
  }
  return null;
}
