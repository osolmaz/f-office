import { commandIsCmd } from "./commands.js";
import type { Link, ToWorker } from "./protocol.js";

/** The schemes of the external addresses that a link opens in a new tab. */
const OPENED_SCHEMES: readonly string[] = ["http:", "https:", "mailto:"];

/** The keys of a pointer or key event that the follow key is read from. */
type Keys = { readonly ctrlKey: boolean; readonly metaKey: boolean };

/** Whether `keys` hold the key that follows a link, as in Word: Cmd on a Mac, Ctrl elsewhere. */
export function followKey(keys: Keys, mac: boolean): boolean {
  return mac ? keys.metaKey : keys.ctrlKey;
}

/**
 * The address that a link to `address` opens in a new tab: an absolute http, https or mailto
 * address; null for any other, such as a file on the reader's computer, a relative address or
 * a script, which a web page must not open.
 */
export function openedAddress(address: string): string | null {
  try {
    const url = new URL(address);
    return OPENED_SCHEMES.includes(url.protocol) ? url.href : null;
  } catch {
    return null;
  }
}

/** The address that Copy link copies: the link's external address, none for a bookmark. */
export function copiedAddress(link: Link): string | null {
  return link.target.kind === "external" ? link.target.address : null;
}

/** The tooltip of `link`, as Word's: its own tooltip or else its external address, and the
 * key that follows it. */
export function linkTip(link: Link, mac: boolean): string {
  const first = link.tooltip ?? copiedAddress(link);
  const hint = `${mac ? "⌘" : "Ctrl"}+Click to follow link`;
  return first === null ? hint : `${first}\n${hint}`;
}

/** Opens `url` in a new tab, which gets no handle to the viewer's page. */
function openTab(url: string): void {
  window.open(url, "_blank", "noopener,noreferrer");
}

/**
 * The hyperlinks of the viewer's shell: the link under the pointer, which the worker gives for
 * each hover, whose tooltip the pages show and over which the pointer is a hand while the
 * follow key is down, and the following of a link: a link to a bookmark scrolls to its line,
 * and a link to a web or mail address opens it in a new tab.
 */
export class LinkShell {
  readonly #scroller: HTMLElement;
  readonly #send: (message: ToWorker) => void;
  readonly #open: (url: string) => void;
  readonly #mac: boolean;
  #hovered: Link | null = null;
  #held = false;

  /** The links of the pages that scroll in `scroller`; tests give their own `open` and
   * platform. */
  constructor(
    scroller: HTMLElement,
    send: (message: ToWorker) => void,
    open: (url: string) => void = openTab,
    mac: boolean = commandIsCmd(navigator.userAgent),
  ) {
    this.#scroller = scroller;
    this.#send = send;
    this.#open = open;
    this.#mac = mac;
  }

  /** The link under the pointer, or null. */
  get hovered(): Link | null {
    return this.#hovered;
  }

  /** Takes the link under the pointer from the worker's answer to a hover. */
  take(link: Link | null): void {
    this.#hovered = link;
    this.#show();
  }

  /** Takes whether the follow key is down from a pointer or key event, or false when the
   * window loses the focus. */
  hold(keys: Keys | false): void {
    const held = keys !== false && followKey(keys, this.#mac);
    if (held !== this.#held) {
      this.#held = held;
      this.#show();
    }
  }

  /** Follows the link under the pointer for a press of the main button with the follow key
   * down, and returns whether it did. */
  press(keys: Keys): boolean {
    const link = this.#hovered;
    if (!link || !followKey(keys, this.#mac)) {
      return false;
    }
    this.follow(link);
    return true;
  }

  /** Follows `link`: to its bookmark, or to its address in a new tab when that is a web or
   * mail address. */
  follow(link: Link): void {
    const { target } = link;
    if (target.kind === "bookmark") {
      this.#send({ kind: "bookmark", name: target.name });
      return;
    }
    const url = openedAddress(target.address);
    if (url !== null) {
      this.#open(url);
    }
  }

  /** Forgets the link under the pointer, for a new document. */
  reset(): void {
    this.take(null);
  }

  #show(): void {
    const link = this.#hovered;
    this.#scroller.classList.toggle("over-link", link !== null && this.#held);
    if (link) {
      this.#scroller.title = linkTip(link, this.#mac);
    } else {
      this.#scroller.removeAttribute("title");
    }
  }
}
