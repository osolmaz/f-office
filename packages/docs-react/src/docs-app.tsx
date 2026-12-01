import { DocsDialogs } from "./dialogs.js";
import { DocsCanvas } from "./docs-canvas.js";
import { DocsProvider, type DocsProviderProps } from "./docs-provider.js";
import { DocsFidelityBanner } from "./fidelity.js";
import { DocsHeader } from "./header.js";

export type DocsAppProps = Omit<DocsProviderProps, "children">;

/**
 * Batteries-included Google Docs-style React 19 application shell filling its parent container
 * (`h-full min-h-0`). For custom navigation or header layouts, compose {@link DocsProvider},
 * {@link DocsCanvas}, {@link DocsDialogs}, and header primitives directly.
 */
export function DocsApp(props: DocsAppProps) {
  return (
    <DocsProvider {...props}>
      <DocsHeader />
      <DocsFidelityBanner />
      <DocsCanvas />
      <DocsDialogs />
    </DocsProvider>
  );
}
