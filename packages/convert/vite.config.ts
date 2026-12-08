import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

const EXTERNAL = ["@f-office/core", "client-zip", "zod"];

export default defineConfig({
  build: {
    outDir: "dist",
    emptyOutDir: false,
    lib: {
      entry: {
        index: fileURLToPath(new URL("./src/index.ts", import.meta.url)),
      },
      formats: ["es"],
    },
    rolldownOptions: {
      external: (id) =>
        EXTERNAL.some((pkg) => id === pkg || id.startsWith(`${pkg}/`)),
      output: {
        entryFileNames: "[name].js",
      },
    },
  },
  test: {
    environment: "happy-dom",
    include: ["tests/**/*.test.ts"],
    coverage: {
      provider: "v8",
      reporter: ["text", "json-summary"],
      include: ["src/**/*.ts"],
      thresholds: { lines: 85, functions: 85, branches: 80, statements: 85 },
    },
  },
});
