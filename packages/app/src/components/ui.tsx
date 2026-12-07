import {
  cn,
  Popover as RadixPopover,
  PopoverContent,
  PopoverTrigger,
} from "@f-office/docs-react/http";
import { CheckIcon, CopyIcon } from "lucide-react";
import type { ReactNode } from "react";
import { matchSegments } from "../utils/match.js";
import { useCopy } from "./hooks.js";

/** Re-export `@f-office/docs-react`'s class-name merger so app code shares one helper. */
export { cn as cx };

/** The focus ring of @f-office/docs-react: the ring color, 2 px, outside the control. */
export const FOCUS_RING =
  "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring";

/** The focus ring inside the control, for controls in a clipping scroller (tabs, rows). */
export const FOCUS_RING_INSET =
  "outline-none focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring";

/** The look of a pressed toggle or an open menu's button. */
export const PRESSED = "bg-accent text-foreground";

/** The sizes of round icon buttons: 40, 32, 28 and 24 px. */
export type RoundSize = "size-10" | "size-8" | "size-7" | "size-6";

/** A round icon button: muted at rest, the accent on hover, and pressed when `pressed`. */
export function roundButton(size: RoundSize, pressed = false): string {
  return cn(
    "grid shrink-0 place-items-center rounded-full transition-colors duration-150 disabled:pointer-events-none disabled:opacity-40",
    size,
    pressed ? PRESSED : "text-muted-foreground hover:bg-accent hover:text-foreground",
    FOCUS_RING,
  );
}

/** A 40 px round icon button, as `DocsThemeButton`. */
export const ROUND_BUTTON = roundButton("size-10");
/** A 32 px round icon button, for the tab bar and toolbars. */
export const ROUND_BUTTON_SM = roundButton("size-8");
/** A 28 px round icon button, for pane heads and footers. */
export const ROUND_BUTTON_XS = roundButton("size-7");
/** A 24 px round icon button, inside chips, cards and rows. */
export const ROUND_BUTTON_2XS = roundButton("size-6");

/** The small bordered button of the fidelity popover. */
export const QUIET_BUTTON = cn(
  "inline-flex h-7 shrink-0 items-center gap-1.5 rounded-md border border-border px-2.5 text-xs font-medium text-foreground transition-colors duration-150 hover:bg-accent disabled:pointer-events-none disabled:opacity-40",
  FOCUS_RING,
);

/** The one strong button of a form: ink on the background, never the agent color. */
export const STRONG_BUTTON = cn(
  "inline-flex h-7 shrink-0 items-center gap-1.5 rounded-md bg-foreground px-3 text-xs font-medium text-background transition-opacity duration-150 hover:opacity-90 disabled:pointer-events-none disabled:opacity-40",
  FOCUS_RING,
);

/** A borderless text button for toolbars and rows. */
export const GHOST_BUTTON = cn(
  "inline-flex h-7 shrink-0 items-center gap-1.5 rounded-full px-2.5 text-xs font-medium text-muted-foreground transition-colors duration-150 hover:bg-accent hover:text-foreground disabled:pointer-events-none disabled:opacity-40",
  FOCUS_RING,
);

/** A section head, as the fidelity popover's `h3`. */
export const SECTION_HEAD = "text-xs font-medium tracking-wide text-muted-foreground uppercase";

/** An element address such as `p12`, in a quiet monospace chip. */
export const ADDRESS_CHIP =
  "inline-flex shrink-0 items-center rounded bg-muted px-1.5 py-0.5 font-mono text-[11px] font-medium leading-none text-foreground";

/** A thin vertical divider inside toolbars. */
export function ToolbarDivider() {
  return <span aria-hidden="true" className="mx-1 h-4 w-px shrink-0 bg-border" />;
}

/** A key cap. */
export function Kbd({ children, className }: { readonly children: ReactNode; readonly className?: string }) {
  return (
    <kbd
      className={cn(
        "inline-flex h-5 min-w-5 items-center justify-center rounded border border-border bg-card px-1 font-sans text-[11px] font-medium leading-none text-muted-foreground",
        className,
      )}
    >
      {children}
    </kbd>
  );
}

/** Text with its matched letters in semibold ink. */
export function Highlighted({ text, indices }: { readonly text: string; readonly indices: readonly number[] }) {
  if (indices.length === 0) {
    return <>{text}</>;
  }
  return (
    <>
      {matchSegments(text, indices).map((segment, index) =>
        segment.hit ? (
          <span key={index} className="font-semibold text-foreground">
            {segment.text}
          </span>
        ) : (
          <span key={index}>{segment.text}</span>
        ),
      )}
    </>
  );
}

/** A copy button that shows a check mark for a moment after it copied. */
export function CopyButton({
  text,
  label,
  className,
}: {
  readonly text: string;
  readonly label: string;
  readonly className?: string;
}) {
  const [copied, copy] = useCopy();
  return (
    <button
      type="button"
      onClick={() => copy(text)}
      aria-label={copied ? "Copied" : label}
      title={copied ? "Copied" : label}
      className={cn(ROUND_BUTTON_2XS, className)}
    >
      {copied ? (
        <CheckIcon className="size-3.5 text-fidelity-exact-fg" aria-hidden="true" />
      ) : (
        <CopyIcon className="size-3.5" aria-hidden="true" />
      )}
    </button>
  );
}

/** A terminal command in a quiet monospace row with a copy button. */
export function CommandLine({ command, note }: { readonly command: string; readonly note?: string }) {
  return (
    <div className="flex min-w-0 items-center gap-2">
      <div className="flex h-9 min-w-0 flex-1 items-center gap-2 rounded-lg bg-muted pl-3 pr-1 font-mono text-xs text-foreground">
        <span aria-hidden="true" className="select-none text-muted-foreground">
          $
        </span>
        <code className="min-w-0 flex-1 truncate">{command}</code>
        <CopyButton text={command} label={`Copy ${command}`} />
      </div>
      {note ? <span className="hidden shrink-0 text-xs text-muted-foreground sm:inline">{note}</span> : null}
    </div>
  );
}

/** Radix popover adapter sharing `@f-office/docs-react`'s portal + theme + dismiss behavior. */
export function Popover({
  open,
  onOpenChange,
  trigger,
  children,
  label,
  align = "end",
  className,
}: {
  readonly open: boolean;
  readonly onOpenChange: (open: boolean) => void;
  readonly trigger: ReactNode;
  readonly children: ReactNode;
  readonly label: string;
  readonly align?: "start" | "end" | "center";
  readonly className?: string;
}) {
  return (
    <RadixPopover open={open} onOpenChange={onOpenChange}>
      <PopoverTrigger asChild>{trigger}</PopoverTrigger>
      <PopoverContent align={align} aria-label={label} className={cn("p-3", className)}>
        {children}
      </PopoverContent>
    </RadixPopover>
  );
}
