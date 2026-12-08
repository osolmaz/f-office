# `@f-office/convert`

Headless, framework-agnostic batch Word (`.docx`, `.dotx`, `.docm`) to PDF converter for browsers, backed by `@f-office/core` WebAssembly running inside dedicated Web Workers.

- **100% local in the browser**: files never leave the device; works under strict `connect-src 'self'` CSP when paired with self-hosted Compatifont files.
- **Device-aware worker pool**: `min(hardwareConcurrency - 1, 4)` on desktop, `1` on mobile, lowered automatically for low `deviceMemory`, with `mobile` resource limits by default, `createRecyclableWorkerRenderer` memory reclamation, and a 120-second per-file timeout that kills and recycles hung workers.
- **Persistent font caching**: caches Compatifont `catalog.json` and verified `.ttf` faces in browser Cache Storage and preloads common Office families (`Calibri`, `Arial`, `Times New Roman`, `Cambria`, `Aptos`).
- **Typed error classification**: inspects OLE magic bytes (`D0 CF 11 E0`) to distinguish legacy `.doc` and password-protected OOXML containers from damaged, oversized, or unsupported files before invoking WebAssembly.
- **Streaming ZIP and folder export**: bundles finished PDFs via `client-zip` (store-only, preserving folder paths and collision-free filenames like `report (2).pdf`) or writes directly into a chosen folder on Chromium via the File System Access API.

## Usage

```ts
import {
  createBatchConverter,
  defaultZipFilename,
  downloadBlob,
} from "@f-office/convert";

const converter = createBatchConverter({
  fontBaseUrl: "/fonts", // same-origin self-hosted Compatifont directory
  spawnWorker: () =>
    new Worker(new URL("@f-office/convert/worker", import.meta.url), {
      type: "module",
    }),
});

const unsubscribe = converter.subscribe(() => {
  const { items, summary } = converter.getSnapshot();
  console.log(`${summary.done} of ${summary.total} finished`);
});

converter.addFiles(fileInput.files ?? []);

// Download all completed PDFs as one ZIP:
const zip = await converter.buildZip();
downloadBlob(zip, defaultZipFilename());
```
