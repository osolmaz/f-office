import { z } from "zod";

/** The names of the files of the module folder `pkg/`, with the content hash that the viewer's
 * build puts in each, so that a new build never mixes with a file that a browser cached. */
export const viewerFilesSchema = z.object({
  module: z.string(),
  wasm: z.string(),
  dictionaries: z.string(),
});
export type ViewerFiles = z.infer<typeof viewerFilesSchema>;

/** The default module specifier that resolves `@f-office/core` natively through bundlers. */
export const CORE_MODULE_SPECIFIER = "@f-office/core";

/** Default unhashed filenames emitted by `wasm-bindgen` and `f-office-docs-data`. */
export const UNHASHED: ViewerFiles = {
  module: "f_office_wasm.js",
  wasm: "f_office_wasm_bg.wasm",
  dictionaries: "dictionaries.postcard",
};

/** The URL of the bundled lazy ICU4X word-break dictionaries asset shipped in `@f-office/docs`. */
export function defaultDictionariesUrl(): string {
  return new URL("../dictionaries.postcard", import.meta.url).href;
}

/** The hashed names that the build gives as JSON, none for a build without them. */
export function viewerFiles(json: unknown): ViewerFiles | null {
  if (typeof json !== "string" || json === "") {
    return null;
  }
  return viewerFilesSchema.parse(JSON.parse(json));
}

/**
 * The URLs of the module's glue, of its WebAssembly file when an attribute names one, and of
 * the word dictionaries, from the element's attributes. When `module` is `"@f-office/core"`,
 * it is preserved as a bundler-resolvable specifier and `dictionaries` defaults to the bundled
 * `dictionaries.postcard` asset via `import.meta.url`. Otherwise explicit attributes resolve
 * against `base`, and `dictionaries` resolves next to the glue.
 */
export function moduleUrls(
  attribute: (name: keyof ViewerFiles) => string | null,
  base: string,
): { module: string; wasm: string | null; dictionaries: string } {
  const rawModule = attribute("module");
  const wasmAttr = attribute("wasm");
  const dictAttr = attribute("dictionaries");
  if (rawModule === CORE_MODULE_SPECIFIER) {
    return {
      module: CORE_MODULE_SPECIFIER,
      wasm: wasmAttr === null ? null : new URL(wasmAttr, base).href,
      dictionaries:
        dictAttr === null
          ? defaultDictionariesUrl()
          : new URL(dictAttr, base).href,
    };
  }
  const module = new URL(rawModule ?? `pkg/${UNHASHED.module}`, base);
  return {
    module: module.href,
    wasm: wasmAttr === null ? null : new URL(wasmAttr, base).href,
    dictionaries:
      dictAttr === null
        ? new URL(UNHASHED.dictionaries, module).href
        : new URL(dictAttr, base).href,
  };
}

/** The attributes of `<f-office-viewer>` that name the files of `files` in the folder `pkg/`. */
export function fileAttributes(files: ViewerFiles): [string, string][] {
  return Object.entries(files).map(([key, name]) => [key, `pkg/${name}`]);
}
