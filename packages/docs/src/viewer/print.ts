/** Whether the browser of `userAgent` prints a PDF file in a frame of the page: Chrome, Edge and
 * Firefox do; Safari prints an empty page or the page around the frame. */
export function framePrintsPdf(userAgent: string): boolean {
  const safari =
    userAgent.includes("Safari/") &&
    !/Chrome\/|Chromium\/|Edg\//.test(userAgent);
  return !safari;
}

/** Where a print of the pages goes, chosen at the reader's click. */
export type PrintTarget = {
  /** Prints the PDF file `bytes` there. */
  readonly print: (bytes: ArrayBuffer) => void;
  /** Gives the print up, when the PDF could not be written. */
  readonly cancel: () => void;
};

/** The frame and the address of the file of the last print, which the next print replaces. */
let last: { readonly frame: HTMLIFrameElement | null; readonly url: string } = {
  frame: null,
  url: "",
};

/** The address of the PDF file `bytes` for a print, in place of the last print's file. */
function fileUrl(bytes: ArrayBuffer): string {
  last.frame?.remove();
  if (last.url !== "") {
    URL.revokeObjectURL(last.url);
  }
  const url = URL.createObjectURL(
    new Blob([bytes], { type: "application/pdf" }),
  );
  last = { frame: null, url };
  return url;
}

/** Prints the PDF file `bytes` from a hidden frame of the page, once the frame has loaded it. */
function printInFrame(bytes: ArrayBuffer): void {
  const url = fileUrl(bytes);
  const frame = document.createElement("iframe");
  frame.className = "print-frame";
  frame.title = "Print";
  frame.tabIndex = -1;
  frame.setAttribute("aria-hidden", "true");
  frame.style.cssText =
    "position: fixed; right: 0; bottom: 0; width: 0; height: 0; border: 0;";
  frame.addEventListener("load", () => {
    frame.contentWindow?.focus();
    frame.contentWindow?.print();
  });
  frame.src = url;
  document.body.append(frame);
  last = { frame, url };
}

/**
 * The target of a print of the document's pages only, as F-Office's PDF draws them, without
 * the viewer's controls around them: a hidden frame of the page, whose print opens the
 * browser's print dialog, or, in a browser that cannot print a PDF in a frame, a new tab that
 * opens now, while the reader's click lets the page open one, and shows the PDF, whose own
 * Print prints it.
 */
export function printTarget(userAgent = navigator.userAgent): PrintTarget {
  if (framePrintsPdf(userAgent)) {
    return { print: printInFrame, cancel: () => undefined };
  }
  const tab = window.open("", "_blank");
  return {
    print: (bytes) => {
      if (tab) {
        tab.location.href = fileUrl(bytes);
      }
    },
    cancel: () => {
      tab?.close();
    },
  };
}
