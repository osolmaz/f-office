/**
 * Dedicated Web Worker entry point for `@f-office/convert`.
 *
 * Consumers using Vite or similar bundlers can spawn workers cleanly with:
 *
 * ```ts
 * new Worker(new URL("@f-office/convert/worker", import.meta.url), {
 *   type: "module",
 * });
 * ```
 */
import "@f-office/core/worker";
