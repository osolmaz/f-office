import { copiedAddress } from "./links.js";
import type { Link, PageLink, Rect } from "./protocol.js";

/** The link of each element that {@link pageLinkElement} made. */
const LINKS = new WeakMap<Element, Link>();

/** A share of a width or a height as a CSS percentage. */
function percent(share: number): string {
  return `${String(share * 100)}%`;
}

/** Places `element` at `box`, in shares of its parent's width and height. */
function placeShare(element: HTMLElement, box: Rect): void {
  Object.assign(element.style, {
    left: percent(box.left),
    top: percent(box.top),
    width: percent(box.width),
    height: percent(box.height),
  });
}

/** The box around all of `boxes`. */
function around(boxes: readonly Rect[]): Rect {
  const left = Math.min(...boxes.map((box) => box.left));
  const top = Math.min(...boxes.map((box) => box.top));
  const right = Math.max(...boxes.map((box) => box.left + box.width));
  const bottom = Math.max(...boxes.map((box) => box.top + box.height));
  return { left, top, width: right - left, height: bottom - top };
}

/** `box` in shares of `outer`, for an element inside an element at `outer`. */
function within(box: Rect, outer: Rect): Rect {
  const share = (length: number, size: number) =>
    size > 0 ? length / size : 0;
  return {
    left: share(box.left - outer.left, outer.width),
    top: share(box.top - outer.top, outer.height),
    width: share(box.width, outer.width),
    height: share(box.height, outer.height),
  };
}

/** The address of a link element: the link's external address, or its bookmark after a `#`. */
function href(link: Link): string {
  const { target } = link;
  return target.kind === "external" ? target.address : `#${target.name}`;
}

/**
 * The element of a hyperlink of a page, which Tab reaches and Enter follows, as in a browser's
 * PDF viewer: a link at the box around the link's text, in shares of the page, with a box for
 * each of its lines, around which the focus ring shows. It is named by its text, or by its
 * tooltip or address when it shows no text, and described by its tooltip or address. Enter,
 * or a screen reader's click, calls `follow` in place of the browser's own follow. A page link
 * without a box gives none.
 */
export function pageLinkElement(
  shown: PageLink,
  follow: (link: Link) => void,
): HTMLAnchorElement | null {
  if (shown.boxes.length === 0) {
    return null;
  }
  const link: Link = { target: shown.target, tooltip: shown.tooltip };
  const element = document.createElement("a");
  element.className = "link";
  element.href = href(link);
  const tip = link.tooltip ?? copiedAddress(link);
  element.setAttribute(
    "aria-label",
    shown.text === "" ? (tip ?? href(link)) : shown.text,
  );
  if (tip !== null && tip !== shown.text) {
    element.setAttribute("aria-description", tip);
  }
  const outer = around(shown.boxes);
  placeShare(element, outer);
  element.append(
    ...shown.boxes.map((box) => {
      const line = document.createElement("span");
      placeShare(line, within(box, outer));
      return line;
    }),
  );
  element.addEventListener("click", (event) => {
    event.preventDefault();
    follow(link);
  });
  LINKS.set(element, link);
  return element;
}

/** The link of `element` when it is the element of a page's hyperlink, else null. */
export function linkOfElement(element: Element | null): Link | null {
  return element === null ? null : (LINKS.get(element) ?? null);
}
