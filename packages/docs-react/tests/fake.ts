import type { Slot, Slots } from "../src/keep.js";

/** Asserts that `value` is neither null nor undefined. */
export function must<T>(value: T | null | undefined): T {
  if (value === null || value === undefined) {
    throw new Error("expected a value");
  }
  return value;
}

/** In-memory storage slots for Keeper tests. */
export class MemorySlots implements Slots {
  readonly data = new Map<Slot, ArrayBuffer>();
  blocked = false;

  read = (slot: Slot): Promise<ArrayBuffer | null> => {
    if (this.blocked) {
      return Promise.reject(new Error("blocked"));
    }
    return Promise.resolve(this.data.get(slot)?.slice(0) ?? null);
  };

  write = (slot: Slot, data: ArrayBuffer): Promise<void> => {
    if (this.blocked) {
      return Promise.reject(new Error("blocked"));
    }
    this.data.set(slot, data.slice(0));
    return Promise.resolve();
  };

  remove = (slot: Slot): Promise<void> => {
    if (this.blocked) {
      return Promise.reject(new Error("blocked"));
    }
    this.data.delete(slot);
    return Promise.resolve();
  };
}
