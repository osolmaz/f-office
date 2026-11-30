import type { ReactNode } from "react";
import { useDocs, useDocsInternal } from "./docs-provider.js";
import { PageMenu } from "./page-menu.js";
import { DocsStart } from "./start.js";
import { cn } from "./ui/utils.js";

/**
 * Document canvas area inside {@link DocsProvider}: renders `<f-office-docs>` declaratively
 * using React 19 native custom-element support, plus the right-click context menu, empty state,
 * and drag-and-drop overlay.
 */
export function DocsCanvas({
  emptyState,
  className,
}: {
  /** Optional custom empty state shown before a document is opened (defaults to {@link DocsStart}). */
  emptyState?: ReactNode;
  className?: string;
}) {
  const { elementRef } = useDocs();
  const { file, dragging, generation, menu, moduleUrls, attachElement } =
    useDocsInternal();

  return (
    <main className={cn("relative min-h-0 flex-1", className)}>
      <div className={file !== null ? "f-office-docs-holder h-full" : "hidden"}>
        <f-office-docs
          key={generation}
          ref={attachElement}
          chrome="none"
          className="h-full"
          {...(moduleUrls?.module ? { module: moduleUrls.module } : {})}
          {...(moduleUrls?.wasm ? { wasm: moduleUrls.wasm } : {})}
          {...(moduleUrls?.dictionaries
            ? { dictionaries: moduleUrls.dictionaries }
            : {})}
        />
      </div>
      <PageMenu request={menu} elementRef={elementRef} />
      {file === null && (emptyState ?? <DocsStart />)}
      {dragging && (
        <div className="pointer-events-none absolute inset-0 grid place-items-center bg-background/85 text-lg font-medium">
          Drop the file to open it
        </div>
      )}
    </main>
  );
}
