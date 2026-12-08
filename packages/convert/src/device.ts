import type { LimitProfile } from "@f-office/core";
import type { DeviceProfile } from "./types.js";

const MOBILE_UA_RE = /Android|iPhone|iPad|iPod|Mobile|IEMobile|Opera Mini/i;

/** Default WASM linear memory threshold above which a desktop worker is recycled (128 MiB). */
export const DEFAULT_DESKTOP_RECYCLE_BYTES = 128 * 1024 * 1024;

/** Lower WASM memory recycle threshold on mobile devices (64 MiB). */
export const DEFAULT_MOBILE_RECYCLE_BYTES = 64 * 1024 * 1024;

/** Injectable browser environment subset for deterministic unit testing. */
export interface DeviceEnvironment {
  readonly userAgent?: string;
  readonly hardwareConcurrency?: number;
  readonly deviceMemory?: number;
  readonly maxTouchPoints?: number;
  readonly coarsePointer?: boolean;
  readonly saveData?: boolean;
  readonly effectiveType?: string;
}

interface NavigatorLike {
  userAgent?: string;
  hardwareConcurrency?: number;
  deviceMemory?: number;
  maxTouchPoints?: number;
  connection?: {
    saveData?: boolean;
    effectiveType?: string;
  };
}

function readDefaultEnvironment(): DeviceEnvironment {
  const nav = (globalThis as { navigator?: NavigatorLike }).navigator;
  const matchMedia = (
    globalThis as { matchMedia?: (query: string) => { matches: boolean } }
  ).matchMedia;
  const coarsePointer =
    typeof matchMedia === "function"
      ? matchMedia("(pointer: coarse)").matches
      : false;

  const env: DeviceEnvironment = {
    coarsePointer,
  };
  return {
    ...env,
    ...(nav?.userAgent !== undefined ? { userAgent: nav.userAgent } : {}),
    ...(nav?.hardwareConcurrency !== undefined
      ? { hardwareConcurrency: nav.hardwareConcurrency }
      : {}),
    ...(nav?.deviceMemory !== undefined
      ? { deviceMemory: nav.deviceMemory }
      : {}),
    ...(nav?.maxTouchPoints !== undefined
      ? { maxTouchPoints: nav.maxTouchPoints }
      : {}),
    ...(nav?.connection?.saveData !== undefined
      ? { saveData: nav.connection.saveData }
      : {}),
    ...(nav?.connection?.effectiveType !== undefined
      ? { effectiveType: nav.connection.effectiveType }
      : {}),
  };
}

/**
 * Computes the recommended worker pool size and memory policy for the current device:
 * - Mobile (phone/tablet): `1` worker, `"mobile"` limits, recycle after every file.
 * - Desktop: `min(max(1, hardwareConcurrency - 1), 4)`, capped to `1` when `deviceMemory <= 2`
 *   and `2` when `deviceMemory <= 4`.
 * - Limits profile defaults to `"mobile"` everywhere in v1 for safe 32-bit WASM headroom.
 */
export function detectDeviceProfile(
  env?: DeviceEnvironment,
  limitsOverride?: LimitProfile,
): DeviceProfile {
  const info = env ?? readDefaultEnvironment();
  const ua = info.userAgent ?? "";
  const isMobile =
    MOBILE_UA_RE.test(ua) ||
    (Boolean(info.coarsePointer) && (info.maxTouchPoints ?? 0) > 0);

  const hardwareConcurrency =
    typeof info.hardwareConcurrency === "number" &&
    Number.isFinite(info.hardwareConcurrency) &&
    info.hardwareConcurrency >= 1
      ? Math.floor(info.hardwareConcurrency)
      : 2;

  const deviceMemoryGiB =
    typeof info.deviceMemory === "number" &&
    Number.isFinite(info.deviceMemory) &&
    info.deviceMemory > 0
      ? info.deviceMemory
      : null;

  let poolSize: number;
  if (isMobile) {
    poolSize = 1;
  } else {
    poolSize = Math.min(Math.max(1, hardwareConcurrency - 1), 4);
    if (deviceMemoryGiB !== null) {
      if (deviceMemoryGiB <= 2) {
        poolSize = 1;
      } else if (deviceMemoryGiB <= 4) {
        poolSize = Math.min(poolSize, 2);
      }
    }
  }

  const slowNet =
    info.effectiveType === "slow-2g" || info.effectiveType === "2g";
  const saveData = Boolean(info.saveData) || slowNet;

  return {
    isMobile,
    hardwareConcurrency,
    deviceMemoryGiB,
    poolSize,
    limits: limitsOverride ?? "mobile",
    recycleAboveBytes: isMobile
      ? DEFAULT_MOBILE_RECYCLE_BYTES
      : DEFAULT_DESKTOP_RECYCLE_BYTES,
    recycleAfterEveryFile: isMobile,
    saveData,
  };
}
