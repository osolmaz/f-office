import type { ComponentProps } from "react";
import { Popover as PopoverPrimitive } from "radix-ui";
import { cn } from "./utils.js";
import { themeAttribute } from "../theme.js";
import { usePortalTheme } from "./portal-theme.js";

const Popover = PopoverPrimitive.Root;
const PopoverTrigger = PopoverPrimitive.Trigger;
const PopoverClose = PopoverPrimitive.Close;

function PopoverContent({
  className,
  align = "start",
  sideOffset = 6,
  children,
  ...props
}: ComponentProps<typeof PopoverPrimitive.Content>) {
  const theme = usePortalTheme();
  return (
    <PopoverPrimitive.Portal>
      <PopoverPrimitive.Content
        data-slot="popover-content"
        data-f-office-theme={themeAttribute(theme)}
        align={align}
        sideOffset={sideOffset}
        className={cn(
          "f-office-docs-portal z-50 w-[min(28rem,calc(100vw-2rem))] rounded-xl border border-border bg-popover p-4 text-popover-foreground shadow-xl outline-none",
          className,
        )}
        {...props}
      >
        {children}
      </PopoverPrimitive.Content>
    </PopoverPrimitive.Portal>
  );
}

export { Popover, PopoverClose, PopoverContent, PopoverTrigger };
