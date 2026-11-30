import { commandOfKey, type CommandId, type KeyPress } from "./commands.js";

/** What the viewer element's own commands do. */
export type ElementCommands = {
  readonly zoomStep: (inward: boolean) => void;
  readonly actualSize: () => void;
  /** Opens the page menu from the keyboard, and returns whether it did. */
  readonly pageMenu: () => boolean;
};

/** The commands of the command table whose keys the viewer element takes itself, each with what
 * it does and whether it took the key. */
const ELEMENT_KEYS: Partial<
  Record<CommandId, (run: ElementCommands) => boolean>
> = {
  "zoom-in": (run) => {
    run.zoomStep(true);
    return true;
  },
  "zoom-out": (run) => {
    run.zoomStep(false);
    return true;
  },
  "actual-size": (run) => {
    run.actualSize();
    return true;
  },
  "page-menu": (run) => run.pageMenu(),
};

/**
 * Runs the command of the command table whose key `event` is, when the viewer element takes it:
 * zoom in, zoom out, zoom to 100% and the page menu; returns whether it took the key. The keys
 * of the text, such as Find and Select all, are the text shell's.
 */
export function takeKey(event: KeyPress, run: ElementCommands): boolean {
  const id = commandOfKey(event);
  const take = id === null ? undefined : ELEMENT_KEYS[id];
  return take?.(run) ?? false;
}
