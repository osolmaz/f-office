// @vitest-environment node
import { renderToString } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { DocsApp } from "../src/docs-app.js";

describe("a render on a server", () => {
  it("reads nothing of the browser and leaves the theme to the page", () => {
    expect(typeof window).toBe("undefined");
    const html = renderToString(<DocsApp />);
    expect(html).toContain("f-office-docs-root");
    // The system theme gives no attribute, so the colors follow the page's own data-theme.
    expect(html).not.toContain("data-f-office-theme");
    // Both icons of the theme button are in the HTML, and the page's style shows one of them.
    expect(html).toContain("f-office-light-only");
    expect(html).toContain("f-office-dark-only");
  });
});
