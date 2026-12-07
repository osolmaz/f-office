import logoDark from "./assets/logo-mark-dark.svg";
import logo from "./assets/logo-mark.svg";
import mark from "./assets/mark.svg";
import { cn } from "./ui/utils.js";

/** The F-Office square mark icon, bundled cleanly inside `@f-office/docs-react`. */
export function DocsMark({
  className,
  alt = "",
}: {
  className?: string;
  alt?: string;
}) {
  return (
    <img
      src={mark}
      alt={alt}
      aria-hidden={alt ? undefined : true}
      draggable={false}
      className={cn("size-10 shrink-0 select-none p-1", className)}
    />
  );
}

/** The F-Office mark with the wordmark beside it, switching automatically with theme. */
export function DocsWordmark({ className }: { className: string }) {
  return (
    <>
      <img
        src={logo}
        alt="F-Office"
        draggable={false}
        className={cn("f-office-logo-light select-none", className)}
      />
      <img
        src={logoDark}
        alt="F-Office"
        draggable={false}
        className={cn("f-office-logo-dark select-none", className)}
      />
    </>
  );
}
