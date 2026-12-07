/** A fuzzy match of a query in a text: the matched letters and a rank (lower is better). */
export interface FuzzyMatch {
  readonly indices: readonly number[];
  readonly score: number;
}

/**
 * Finds the letters of `needle` in `haystack` in order, ignoring case. A contiguous run wins, and
 * the last one wins over earlier ones, so the file name beats a folder of the same letters.
 * Returns null when some letter is missing; an empty needle matches with no letters.
 */
export function subsequenceIndices(needle: string, haystack: string): number[] | null {
  const query = needle.toLowerCase();
  const text = haystack.toLowerCase();
  if (query.length === 0) {
    return [];
  }
  const run = text.lastIndexOf(query);
  if (run >= 0) {
    return Array.from({ length: query.length }, (_, i) => run + i);
  }
  const out: number[] = [];
  let j = 0;
  for (let i = 0; i < text.length && j < query.length; i += 1) {
    if (text[i] === query[j]) {
      out.push(i);
      j += 1;
    }
  }
  return j === query.length ? out : null;
}

/**
 * Ranks a match of `needle` in `haystack`, a slash-separated path. Gaps between letters cost the
 * most, then a match that starts outside the last path segment, then a late start and a long path.
 */
export function fuzzyMatch(needle: string, haystack: string): FuzzyMatch | null {
  const indices = subsequenceIndices(needle, haystack);
  if (indices === null) {
    return null;
  }
  const first = indices[0];
  const last = indices[indices.length - 1];
  if (first === undefined || last === undefined) {
    return { indices, score: haystack.length * 0.01 };
  }
  const gaps = last - first + 1 - indices.length;
  const nameStart = haystack.replace(/\\/g, "/").lastIndexOf("/") + 1;
  const outsideName = first < nameStart ? 1 : 0;
  const lateStart = Math.max(0, first - nameStart);
  const score = gaps * 2 + outsideName * 5 + lateStart * 0.1 + haystack.length * 0.01;
  return { indices, score };
}

/** One run of a text, matched or not, for drawing the matched letters in bold. */
export interface MatchSegment {
  readonly text: string;
  readonly hit: boolean;
}

/** Splits `text` into runs of matched and unmatched letters. */
export function matchSegments(text: string, indices: readonly number[]): MatchSegment[] {
  if (indices.length === 0) {
    return text.length > 0 ? [{ text, hit: false }] : [];
  }
  const hits = new Set(indices);
  const out: MatchSegment[] = [];
  let current = "";
  let currentHit = false;
  for (let i = 0; i < text.length; i += 1) {
    const hit = hits.has(i);
    if (current.length > 0 && hit !== currentHit) {
      out.push({ text: current, hit: currentHit });
      current = "";
    }
    current += text[i] ?? "";
    currentHit = hit;
  }
  if (current.length > 0) {
    out.push({ text: current, hit: currentHit });
  }
  return out;
}

/** The indices that fall in `text`'s last `length` letters, moved to count from that part's start. */
export function indicesInTail(
  indices: readonly number[],
  fullLength: number,
  tailLength: number,
): number[] {
  const offset = fullLength - tailLength;
  return indices.filter((i) => i >= offset).map((i) => i - offset);
}
