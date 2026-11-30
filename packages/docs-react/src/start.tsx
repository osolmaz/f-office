import { FileUpIcon } from "lucide-react";
import { DocsWordmark } from "./dialogs.js";
import { useDocs } from "./docs-provider.js";

/** Empty start view shown when no document is open, with a drop zone and file picker button. */
export function DocsStart() {
  const { calls } = useDocs();
  return (
    <div className="flex h-full flex-col items-center justify-center gap-10 overflow-auto p-6">
      <DocsWordmark className="h-10 w-auto sm:h-14" />
      <button
        type="button"
        className="flex w-full max-w-xl flex-col items-center gap-3 rounded-2xl border-2 border-dashed border-border bg-[var(--f-office-drop)] px-6 py-14 text-center hover:border-primary focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
        onClick={() => {
          calls.run("open");
        }}
      >
        <FileUpIcon className="size-10 text-primary" aria-hidden="true" />
        <span className="text-lg font-medium">
          Open a DOCX file or drop it here
        </span>
        <span className="text-sm text-muted-foreground">
          The file stays in this browser.
        </span>
      </button>
    </div>
  );
}
