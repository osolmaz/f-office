import { fileURLToPath } from "node:url";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

const EXTERNAL = [
  "react",
  "react-dom",
  "react/jsx-runtime",
  "react/jsx-dev-runtime",
  "@f-office/docs",
  "@f-office/docs/backend",
  "@f-office/docs/chrome",
  "@f-office/docs/element",
  "@f-office/docs/worker",
  "@f-office/core",
  "clsx",
  "lucide-react",
  "radix-ui",
  "tailwind-merge",
];

export default defineConfig({
  plugins: [react(), tailwindcss()],
  build: {
    outDir: "dist",
    emptyOutDir: false,
    assetsInlineLimit: 65536,
    cssCodeSplit: true,
    lib: {
      entry: {
        index: fileURLToPath(new URL("./src/index.ts", import.meta.url)),
        http: fileURLToPath(new URL("./src/http.ts", import.meta.url)),
        styles: fileURLToPath(new URL("./src/styles.css", import.meta.url)),
      },
      formats: ["es"],
    },
    rolldownOptions: {
      external: (id) =>
        EXTERNAL.some((pkg) => id === pkg || id.startsWith(`${pkg}/`)),
      output: {
        entryFileNames: "[name].js",
        assetFileNames: "[name][extname]",
      },
    },
  },
  test: {
    environment: "happy-dom",
    include: ["tests/**/*.test.{ts,tsx}"],
    coverage: {
      provider: "v8",
      reporter: ["text", "json-summary"],
      include: ["src/**/*.{ts,tsx}"],
      exclude: ["src/ui/**", "src/assets/**", "src/vite-env.d.ts"],
      thresholds: { lines: 85, functions: 85, branches: 85, statements: 85 },
    },
  },
});
