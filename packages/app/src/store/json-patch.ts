import type { PatchOp } from "./types.js";

/** Decodes one RFC 6901 JSON Pointer segment (`~1` -> `/`, `~0` -> `~`). */
export function unescapePointerSegment(segment: string): string {
  return segment.replace(/~1/g, "/").replace(/~0/g, "~");
}

/** Splits an RFC 6901 pointer into decoded path segments. */
export function parsePointer(pointer: string): string[] {
  if (pointer === "") {
    return [];
  }
  if (!pointer.startsWith("/")) {
    throw new Error(`Invalid JSON Pointer: ${pointer}`);
  }
  return pointer.slice(1).split("/").map(unescapePointerSegment);
}

function readAt(root: unknown, segments: readonly string[]): unknown {
  let cursor: unknown = root;
  for (const seg of segments) {
    if (Array.isArray(cursor)) {
      const idx = Number(seg);
      if (!Number.isInteger(idx) || idx < 0 || idx >= cursor.length) {
        throw new Error(`Array index out of bounds: ${seg}`);
      }
      cursor = cursor[idx];
    } else if (cursor !== null && typeof cursor === "object") {
      if (!Object.prototype.hasOwnProperty.call(cursor, seg)) {
        throw new Error(`Missing object key: ${seg}`);
      }
      cursor = (cursor as Record<string, unknown>)[seg];
    } else {
      throw new Error(`Cannot traverse non-container at ${seg}`);
    }
  }
  return cursor;
}

function setAt(
  node: unknown,
  segments: readonly string[],
  depth: number,
  mode: "add" | "replace",
  value: unknown,
): unknown {
  if (depth === segments.length) {
    return value;
  }
  const key = segments[depth]!;
  const isLeaf = depth === segments.length - 1;

  if (Array.isArray(node)) {
    const copy = node.slice();
    if (isLeaf && mode === "add") {
      if (key === "-") {
        copy.push(value);
      } else {
        const idx = Number(key);
        if (!Number.isInteger(idx) || idx < 0 || idx > copy.length) {
          throw new Error(`Invalid array add index: ${key}`);
        }
        copy.splice(idx, 0, value);
      }
      return copy;
    }
    const idx = Number(key);
    if (!Number.isInteger(idx) || idx < 0 || idx >= copy.length) {
      throw new Error(`Invalid array index: ${key}`);
    }
    copy[idx] = setAt(copy[idx], segments, depth + 1, mode, value);
    return copy;
  }

  if (node !== null && typeof node === "object") {
    const record = node as Record<string, unknown>;
    if (!isLeaf && !Object.prototype.hasOwnProperty.call(record, key)) {
      throw new Error(`Missing intermediate object key: ${key}`);
    }
    if (isLeaf && mode === "replace" && !Object.prototype.hasOwnProperty.call(record, key)) {
      throw new Error(`Cannot replace missing key: ${key}`);
    }
    const nextChild = isLeaf
      ? value
      : setAt(record[key], segments, depth + 1, mode, value);
    if (Object.is(nextChild, record[key]) && Object.prototype.hasOwnProperty.call(record, key)) {
      return node;
    }
    return { ...record, [key]: nextChild };
  }

  throw new Error(`Cannot set key '${key}' on non-container`);
}

function removeAt(node: unknown, segments: readonly string[], depth: number): unknown {
  const key = segments[depth]!;
  const isLeaf = depth === segments.length - 1;

  if (Array.isArray(node)) {
    const idx = Number(key);
    if (!Number.isInteger(idx) || idx < 0 || idx >= node.length) {
      throw new Error(`Invalid array remove index: ${key}`);
    }
    const copy = node.slice();
    if (isLeaf) {
      copy.splice(idx, 1);
    } else {
      copy[idx] = removeAt(copy[idx], segments, depth + 1);
    }
    return copy;
  }

  if (node !== null && typeof node === "object") {
    const record = node as Record<string, unknown>;
    if (!Object.prototype.hasOwnProperty.call(record, key)) {
      throw new Error(`Cannot remove missing key: ${key}`);
    }
    if (isLeaf) {
      const { [key]: _removed, ...rest } = record;
      return rest;
    }
    const nextChild = removeAt(record[key], segments, depth + 1);
    return { ...record, [key]: nextChild };
  }

  throw new Error(`Cannot remove key '${key}' from non-container`);
}

function deepEqual(a: unknown, b: unknown): boolean {
  if (Object.is(a, b)) {
    return true;
  }
  if (a === null || b === null || typeof a !== typeof b) {
    return false;
  }
  if (Array.isArray(a) && Array.isArray(b)) {
    return a.length === b.length && a.every((v, i) => deepEqual(v, b[i]));
  }
  if (typeof a === "object" && typeof b === "object" && !Array.isArray(a) && !Array.isArray(b)) {
    const ak = Object.keys(a as Record<string, unknown>);
    const bk = Object.keys(b as Record<string, unknown>);
    if (ak.length !== bk.length) {
      return false;
    }
    return ak.every(
      (k) =>
        Object.prototype.hasOwnProperty.call(b, k) &&
        deepEqual((a as Record<string, unknown>)[k], (b as Record<string, unknown>)[k]),
    );
  }
  return false;
}

/**
 * Applies a sequence of RFC 6902 JSON Patch operations immutably with copy-on-write structural
 * sharing: untouched subtrees keep their exact JS object references so React selectors skip work.
 */
export function applyJsonPatchImmutable<T>(doc: T, ops: readonly PatchOp[]): T {
  let current: unknown = doc;
  for (const op of ops) {
    const target = parsePointer(op.path);
    switch (op.op) {
      case "add":
        current = setAt(current, target, 0, "add", op.value);
        break;
      case "replace":
        current = setAt(current, target, 0, "replace", op.value);
        break;
      case "remove":
        if (target.length === 0) {
          throw new Error("Cannot remove root document");
        }
        current = removeAt(current, target, 0);
        break;
      case "copy": {
        const val = readAt(current, parsePointer(op.from));
        current = setAt(current, target, 0, "add", val);
        break;
      }
      case "move": {
        const from = parsePointer(op.from);
        const val = readAt(current, from);
        current = removeAt(current, from, 0);
        current = setAt(current, target, 0, "add", val);
        break;
      }
      case "test": {
        const actual = readAt(current, target);
        if (!deepEqual(actual, op.value)) {
          throw new Error(`JSON Patch test failed at ${op.path}`);
        }
        break;
      }
    }
  }
  return current as T;
}
