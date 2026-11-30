import type { ComponentProps } from "react";
import { cn } from "./utils.js";

/** The key of a menu item, at its right edge, in the menu bar and in a context menu. Screen
 * readers read the item's `aria-keyshortcuts` in its place. */
function MenuShortcut({ className, ...props }: ComponentProps<"span">) {
  return (
    <span
      data-slot="menu-shortcut"
      aria-hidden="true"
      className={cn(
        "ml-auto pl-6 text-xs tracking-widest text-muted-foreground",
        className,
      )}
      {...props}
    />
  );
}

export { MenuShortcut };
