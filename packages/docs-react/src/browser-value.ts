import { useSyncExternalStore } from "react";

/** No event tells of a change: the value is read again at each render. */
const NO_EVENTS = () => () => {};

/**
 * A value that only the browser has, such as the page's address or the kept theme. A render on a
 * server, and the render that hydrates its HTML in the browser, give `atServer`, so that both give
 * the same HTML; the renders after them give `read()`. `read` must give an equal value
 * (`Object.is`) while nothing changes, such as a string.
 */
export function useBrowserValue<T>(read: () => T, atServer: T): T {
  return useSyncExternalStore(NO_EVENTS, read, () => atServer);
}
