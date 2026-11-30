import type { TextRun } from "@f-office/core";

/**
 * Renders an invisible, selectable DOM text layer matching `runs` over a rendered page canvas.
 * Coordinates in `TextRun` are in typographic points (1/72 in) from the page top-left.
 */
export function mountTextLayer(
  layer: HTMLElement,
  runs: readonly TextRun[],
  pageWidthPt: number,
  pageHeightPt: number,
  cssWidth: number,
  cssHeight: number,
): void {
  layer.replaceChildren();
  if (runs.length === 0 || pageWidthPt <= 0 || pageHeightPt <= 0) {
    return;
  }
  const scaleX = cssWidth / pageWidthPt;
  const scaleY = cssHeight / pageHeightPt;
  const frag = layer.ownerDocument.createDocumentFragment();

  for (const run of runs) {
    if (run.text.length === 0) {
      continue;
    }
    const span = layer.ownerDocument.createElement("span");
    span.textContent = run.text;
    const style = span.style;
    style.position = "absolute";
    style.left = `${run.left * scaleX}px`;
    style.top = `${run.top * scaleY}px`;
    style.height = `${Math.max(1, run.height * scaleY)}px`;
    style.fontSize = `${Math.max(1, run.size * scaleY)}px`;
    style.lineHeight = "1";
    style.whiteSpace = "pre";
    style.color = "transparent";
    style.cursor = "text";
    style.userSelect = "text";
    style.transformOrigin = "0 0";
    if (run.width > 0) {
      style.width = `${run.width * scaleX}px`;
    }
    frag.appendChild(span);
  }
  layer.appendChild(frag);
}
