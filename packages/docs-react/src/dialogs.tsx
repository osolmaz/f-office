import { commandIsCmd, shortcutRows, TARGETS } from "@f-office/docs/chrome";
import logoDark from "./assets/logo-mark-dark.svg";
import logo from "./assets/logo-mark.svg";
import { useDocs } from "./docs-provider.js";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "./ui/dialog.js";

/** The F-Office mark with the wordmark beside it, switching automatically with theme. */
export function DocsWordmark({ className }: { className: string }) {
  return (
    <>
      <img
        src={logo}
        alt="F-Office"
        className={`f-office-logo-light ${className}`}
      />
      <img
        src={logoDark}
        alt="F-Office"
        className={`f-office-logo-dark ${className}`}
      />
    </>
  );
}

function Shortcuts() {
  const mac = commandIsCmd(navigator.userAgent);
  return (
    <>
      <DialogTitle>Keyboard shortcuts</DialogTitle>
      <DialogDescription>
        Click the pages first, so that the keys of the text reach the document.
      </DialogDescription>
      <table className="text-sm">
        <tbody>
          {shortcutRows(mac).map(([keys, action]) => (
            <tr key={keys} className="border-t border-border">
              <td className="py-1.5 pr-4 font-mono text-xs">{keys}</td>
              <td className="py-1.5">{action}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </>
  );
}

function About() {
  return (
    <>
      <DialogTitle className="sr-only">About F-Office</DialogTitle>
      <DocsWordmark className="h-8 w-auto self-start" />
      <DialogDescription>
        F-Office draws the pages of DOCX files as Word lays them out, in your
        browser. The file that you open stays in this browser.
      </DialogDescription>
    </>
  );
}

function FileProblem({ why }: { why: string }) {
  return (
    <>
      <DialogTitle>The file cannot be opened</DialogTitle>
      <DialogDescription>{why}</DialogDescription>
    </>
  );
}

function Advanced({
  target,
  setTarget,
}: {
  target: string;
  setTarget: (id: string) => void;
}) {
  return (
    <>
      <DialogTitle>Advanced settings</DialogTitle>
      <DialogDescription>
        Target: which Word the layout copies. Not ready yet: this setting exists
        only for testing.
      </DialogDescription>
      <label className="flex items-center gap-3 text-sm">
        Target
        <select
          className="h-9 rounded-md border border-border bg-transparent px-2"
          value={target}
          onChange={(event) => {
            setTarget(event.target.value);
          }}
        >
          {TARGETS.map((option) => (
            <option key={option.id} value={option.id}>
              {option.label}
            </option>
          ))}
        </select>
      </label>
    </>
  );
}

/** Dialogs opened from {@link DocsMenuBar} or file-open errors, bound to {@link useDocs}. */
export function DocsDialogs() {
  const { dialog, closeDialog, calls, target, setTarget } = useDocs();
  return (
    <Dialog
      open={dialog !== null}
      onOpenChange={(open) => {
        if (!open) {
          closeDialog();
        }
      }}
    >
      <DialogContent
        onCloseAutoFocus={(event) => {
          event.preventDefault();
          calls.focusPages();
        }}
      >
        {dialog === "shortcuts" && <Shortcuts />}
        {dialog === "about" && <About />}
        {dialog === "advanced" && (
          <Advanced target={target} setTarget={setTarget} />
        )}
        {typeof dialog === "object" && dialog !== null && (
          <FileProblem why={dialog.problem} />
        )}
      </DialogContent>
    </Dialog>
  );
}
