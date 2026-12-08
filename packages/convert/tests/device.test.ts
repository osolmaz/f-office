import { describe, expect, it } from "vitest";
import {
  DEFAULT_DESKTOP_RECYCLE_BYTES,
  DEFAULT_MOBILE_RECYCLE_BYTES,
  detectDeviceProfile,
} from "../src/device.js";

describe("detectDeviceProfile", () => {
  it("caps desktop concurrency at min(hardwareConcurrency - 1, 4) with mobile limits default", () => {
    const profile = detectDeviceProfile({
      userAgent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0) Chrome/131.0",
      hardwareConcurrency: 12,
      deviceMemory: 16,
      coarsePointer: false,
    });
    expect(profile).toEqual({
      isMobile: false,
      hardwareConcurrency: 12,
      deviceMemoryGiB: 16,
      poolSize: 4,
      limits: "mobile",
      recycleAboveBytes: DEFAULT_DESKTOP_RECYCLE_BYTES,
      recycleAfterEveryFile: false,
      saveData: false,
    });
  });

  it("reduces desktop pool size on low-core or low-memory machines", () => {
    expect(
      detectDeviceProfile({ hardwareConcurrency: 2, deviceMemory: 8 }).poolSize,
    ).toBe(1);
    expect(
      detectDeviceProfile({ hardwareConcurrency: 4, deviceMemory: 8 }).poolSize,
    ).toBe(3);
    expect(
      detectDeviceProfile({ hardwareConcurrency: 8, deviceMemory: 4 }).poolSize,
    ).toBe(2);
    expect(
      detectDeviceProfile({ hardwareConcurrency: 8, deviceMemory: 2 }).poolSize,
    ).toBe(1);
  });

  it("forces single worker and per-file recycling on mobile devices", () => {
    const iphone = detectDeviceProfile({
      userAgent: "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)",
      hardwareConcurrency: 6,
      maxTouchPoints: 5,
      coarsePointer: true,
    });
    expect(iphone.isMobile).toBe(true);
    expect(iphone.poolSize).toBe(1);
    expect(iphone.recycleAfterEveryFile).toBe(true);
    expect(iphone.recycleAboveBytes).toBe(DEFAULT_MOBILE_RECYCLE_BYTES);
  });

  it("detects saveData and slow connections and respects limits override", () => {
    const slow = detectDeviceProfile(
      {
        hardwareConcurrency: 8,
        effectiveType: "2g",
      },
      "default",
    );
    expect(slow.saveData).toBe(true);
    expect(slow.limits).toBe("default");

    // Reads defaults from globalThis.navigator without throwing
    const live = detectDeviceProfile();
    expect(live.poolSize).toBeGreaterThanOrEqual(1);
    expect(live.limits).toBe("mobile");
  });
});
