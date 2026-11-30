// The viewer's Web Worker: it loads the WebAssembly module whose URL the element sends (or
// `@f-office/core` by default) and runs the element's messages on it with the host.
import { BROWSER_FETCH, Host } from "./host.js";
import { CopyQueue } from "./print-copies.js";
import type { Session } from "./session-calls.js";
import type { FromWorker, ToWorker } from "./protocol.js";
import type { ReadAt } from "./transfer.js";

/** Idle cooldown (ms) after scroll/zoom before background print-copy encoding resumes. */
const PRINT_COPY_IDLE_MS = 800;

type SessionCtor = {
  new (): Session;
  fontsNeeded: (docx: Uint8Array, target: string | null) => string;
  fontsNeededSource?: (
    byteLength: number,
    readAt: ReadAt,
    target: string | null,
  ) => string;
};

/** The parts of the module's JavaScript glue that the worker uses. */
type GlueModule = {
  default: (init?: {
    module_or_path: string;
  }) => Promise<{ memory?: WebAssembly.Memory } | undefined>;
  Session: SessionCtor;
};

/** The parts of `@f-office/core` used when `module` is `"@f-office/core"`. */
type CoreModule = {
  init: (source?: string) => Promise<void>;
  wasmMemoryBytes?: () => number;
  Session: SessionCtor;
};

const host = new Host(
  async (url, wasm) => {
    if (url === "@f-office/core") {
      const core = (await import("@f-office/core")) as unknown as CoreModule;
      await core.init(wasm ?? undefined);
      return {
        fontsNeeded: (docx, target) => core.Session.fontsNeeded(docx, target),
        ...(core.Session.fontsNeededSource
          ? {
              fontsNeededSource: (len, readAt, target) =>
                core.Session.fontsNeededSource!(len, readAt, target),
            }
          : {}),
        memoryBytes: () => core.wasmMemoryBytes?.() ?? 0,
        progressiveDraft: true,
        session: () => new core.Session(),
      };
    }
    const module = (await import(/* @vite-ignore */ url)) as GlueModule;
    const output = await module.default(
      wasm === null ? undefined : { module_or_path: wasm },
    );
    const memory = output?.memory;
    return {
      fontsNeeded: (docx, target) => module.Session.fontsNeeded(docx, target),
      ...(module.Session.fontsNeededSource
        ? {
            fontsNeededSource: (len, readAt, target) =>
              module.Session.fontsNeededSource!(len, readAt, target),
          }
        : {}),
      memoryBytes: () => memory?.buffer.byteLength ?? 0,
      progressiveDraft: true,
      session: () => new module.Session(),
    };
  },
  (message: FromWorker, transfer: Transferable[] = []) => {
    self.postMessage(message, { transfer });
  },
  (run) => setTimeout(run, 0),
  BROWSER_FETCH,
  new CopyQueue(),
  PRINT_COPY_IDLE_MS,
  true,
);

self.onmessage = (event: MessageEvent<ToWorker>) => {
  void host.handle(event.data);
};
