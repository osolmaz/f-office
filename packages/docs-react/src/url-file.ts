import { useEffect, useEffectEvent } from "react";

/** Query parameter naming a same-origin DOCX file to open (`?file=URL`). */
export const FILE_PARAMETER = "file";

/** Parsed URL file request: a validated same-origin URL, or a refusal reason. */
export type AskedFile =
  | { readonly kind: "address"; readonly address: URL }
  | { readonly kind: "refused"; readonly why: string };

/** Document fetched from a same-origin URL. */
export type FetchedFile = {
  readonly name: string;
  readonly bytes: ArrayBuffer;
};

function otherSite(address: URL, page: URL): string {
  return `The address names a file on ${address.origin}. F-Office Docs opens files only from ${page.origin}, the site of this page.`;
}

/** Parses `?file=URL` against `page`, allowing only same-origin URLs. */
export function askedFile(search: string, page: string): AskedFile | null {
  const value = new URLSearchParams(search).get(FILE_PARAMETER);
  if (value === null || value === "") {
    return null;
  }
  const site = new URL(page);
  let address: URL;
  try {
    address = new URL(value, site);
  } catch {
    return { kind: "refused", why: `"${value}" is not an address.` };
  }
  return address.origin === site.origin
    ? { kind: "address", address }
    : { kind: "refused", why: otherSite(address, site) };
}

/** Decoded filename from the last segment of `address`. */
export function fileName(address: URL): string {
  const last = address.pathname.split("/").pop() ?? "";
  let name = last;
  try {
    name = decodeURIComponent(last);
  } catch {
    // Keep broken escape sequences verbatim.
  }
  return name || "document.docx";
}

/** Fetches a same-origin document, rejecting cross-origin redirects and non-2xx responses. */
export async function fetchAskedFile(
  address: URL,
  signal?: AbortSignal,
  read: typeof fetch = fetch,
): Promise<FetchedFile> {
  const response = await read(address.href, signal ? { signal } : {});
  const reached = response.url ? new URL(response.url) : address;
  if (reached.origin !== address.origin) {
    throw new Error(otherSite(reached, address));
  }
  if (!response.ok) {
    throw new Error(
      `The file ${fileName(address)} cannot be read: the server answered HTTP ${String(response.status)}.`,
    );
  }
  return { name: fileName(address), bytes: await response.arrayBuffer() };
}

/** Removes the `file` query parameter from the current URL while preserving other params. */
export function dropFileParameter(): void {
  const params = new URLSearchParams(window.location.search);
  if (!params.has(FILE_PARAMETER)) {
    return;
  }
  params.delete(FILE_PARAMETER);
  const rest = params.toString();
  window.history.replaceState(
    null,
    "",
    rest ? `?${rest}` : window.location.pathname,
  );
}

function sentence(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/**
 * Fetches the file that `readAsked` gives, once, after the first render (using React 19
 * `useEffectEvent` so callbacks need not be memoized).
 */
export function useAskedFile(
  readAsked: () => AskedFile | null,
  take: (file: FetchedFile) => void,
  refuse: (why: string) => void,
): void {
  const onTake = useEffectEvent(take);
  const onRefuse = useEffectEvent(refuse);
  useEffect(() => {
    const asked = readAsked();
    if (asked?.kind === "refused") {
      onRefuse(asked.why);
    }
    if (asked?.kind !== "address") {
      return;
    }
    const stop = new AbortController();
    fetchAskedFile(asked.address, stop.signal).then(
      (fetched) => {
        onTake(fetched);
      },
      (error: unknown) => {
        if (!stop.signal.aborted) {
          onRefuse(sentence(error));
        }
      },
    );
    return () => {
      stop.abort();
    };
  }, [readAsked]);
}
