import { IDBFactory } from "fake-indexeddb";
import { describe, expect, it, vi } from "vitest";
import type { View } from "@f-office/docs/chrome";
import {
  browserSlots,
  databaseSlots,
  folderSlots,
  KEEP_LIMIT,
  Keeper,
  openDatabase,
  type Folder,
  type Slots,
} from "../src/keep.js";
import { MemorySlots, must } from "./fake.js";

const VIEW: View = {
  zoom: "fixed",
  factor: 1.5,
  place: { page: 3, x: -12, y: 40.5 },
};

function bytes(...values: number[]): ArrayBuffer {
  return new Uint8Array(values).buffer;
}

function notFound(): DOMException {
  return new DOMException("missing", "NotFoundError");
}

class MemoryFolder implements Folder {
  readonly files = new Map<string, ArrayBuffer>();

  getFileHandle = (name: string, options?: { create?: boolean }) => {
    if (!this.files.has(name) && !options?.create) {
      return Promise.reject(notFound());
    }
    return Promise.resolve({
      getFile: () => Promise.resolve(new Blob([must(this.files.get(name))])),
      createWritable: () =>
        Promise.resolve({
          write: (data: ArrayBuffer) => {
            this.files.set(name, data);
            return Promise.resolve();
          },
          close: () => Promise.resolve(),
        }),
    });
  };

  removeEntry = (name: string) =>
    this.files.delete(name) ? Promise.resolve() : Promise.reject(notFound());
}

async function roundTrip(slots: Slots): Promise<unknown[]> {
  await slots.write("bytes", bytes(1, 2, 3));
  const read = await slots.read("bytes");
  await slots.remove("bytes");
  await slots.remove("bytes");
  return [read && [...new Uint8Array(read)], await slots.read("bytes")];
}

describe("Keeper persistence", () => {
  it("keeps a file and its last view, and forgets them", async () => {
    const slots = new MemorySlots();
    const keeper = new Keeper(Promise.resolve(slots), 0);
    expect(await keeper.load()).toBeNull();
    expect(await keeper.keep("a.docx", bytes(1, 2))).toBe("kept");
    keeper.keepView({ ...VIEW, factor: 3 });
    keeper.keepView(VIEW);
    await vi.waitFor(() => {
      expect(slots.data.has("view")).toBe(true);
    });
    const kept = must(await new Keeper(Promise.resolve(slots)).load());
    expect([kept.name, [...new Uint8Array(kept.bytes)], kept.view]).toEqual([
      "a.docx",
      [1, 2],
      VIEW,
    ]);
    expect(await keeper.keep("b.docx", bytes(3))).toBe("kept");
    expect((await keeper.load())?.view).toBeNull();
    await keeper.forget();
    expect(slots.data.size).toBe(0);
    keeper.keepView(VIEW);
    await keeper.flush();
    expect(slots.data.size).toBe(0);
  });

  it("renames the kept file and keeps its bytes and view, and renames nothing it does not keep", async () => {
    const slots = new MemorySlots();
    const keeper = new Keeper(Promise.resolve(slots), 0);
    await keeper.rename("none.docx");
    expect(slots.data.size).toBe(0);
    await keeper.keep("a.docx", bytes(1, 2));
    keeper.keepView(VIEW);
    await keeper.flush();
    await keeper.rename("Plan.docx");
    const kept = must(await new Keeper(Promise.resolve(slots)).load());
    expect([kept.name, [...new Uint8Array(kept.bytes)], kept.view]).toEqual([
      "Plan.docx",
      [1, 2],
      VIEW,
    ]);
  });

  it("refuses files above limit and survives storage failures", async () => {
    const slots = new MemorySlots();
    const keeper = new Keeper(Promise.resolve(slots));
    await keeper.keep("a.docx", bytes(1));
    expect(await keeper.keep("big.docx", new ArrayBuffer(KEEP_LIMIT + 1))).toBe(
      "too-large",
    );
    expect(slots.data.size).toBe(0);
    slots.blocked = true;
    expect(await keeper.keep("a.docx", bytes(1))).toBe("failed");
    expect(await keeper.load()).toBeNull();
    await expect(keeper.forget()).resolves.toBeUndefined();
    const none = new Keeper(Promise.reject(new Error("no storage")));
    expect(await none.keep("a.docx", bytes(1))).toBe("failed");
    expect(await none.load()).toBeNull();
  });

  it("treats unparseable view payload as null", async () => {
    const slots = new MemorySlots();
    const keeper = new Keeper(Promise.resolve(slots));
    await keeper.keep("a.docx", bytes(1));
    slots.data.set("view", new TextEncoder().encode('{"zoom":"odd"}').buffer);
    expect((await keeper.load())?.view).toBeNull();
  });
});

describe("browser storage slots", () => {
  it("stores slots in an OPFS folder", async () => {
    const folder = new MemoryFolder();
    expect(await roundTrip(folderSlots(folder))).toEqual([[1, 2, 3], null]);
    const failing = folderSlots({
      getFileHandle: () => Promise.reject(new Error("blocked")),
      removeEntry: () => Promise.reject(new Error("blocked")),
    });
    await expect(failing.read("name")).rejects.toThrow("blocked");
    await expect(failing.remove("name")).rejects.toThrow("blocked");
  });

  it("stores slots in IndexedDB and returns null on version errors", async () => {
    const database = must(await openDatabase(new IDBFactory()));
    expect(await roundTrip(databaseSlots(database))).toEqual([[1, 2, 3], null]);
    database.close();
    await expect(databaseSlots(database).read("name")).rejects.toThrow();
    const newer = new IDBFactory();
    await new Promise((resolve) => {
      const request = newer.open("f-office-viewer", 2);
      request.onsuccess = () => {
        request.result.close();
        resolve(null);
      };
    });
    expect(await openDatabase(newer)).toBeNull();
  });

  it("falls back cleanly when storage APIs are absent", async () => {
    expect(await browserSlots()).toBeNull();
    vi.stubGlobal("indexedDB", new IDBFactory());
    expect(await browserSlots()).not.toBeNull();
    vi.unstubAllGlobals();
  });
});
