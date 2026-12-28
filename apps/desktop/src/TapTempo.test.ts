import { describe, expect, it } from "vitest";
import { calculateTappedBpm } from "./TapTempo";

describe("tap tempo", () => {
  it("averages valid beat intervals", () => {
    expect(calculateTappedBpm([0, 500, 1000, 1500])).toBe(120);
    expect(calculateTappedBpm([0, 400, 1000])).toBe(120);
  });

  it("rejects incomplete, out-of-range and non-finite taps", () => {
    expect(calculateTappedBpm([0])).toBeNull();
    expect(calculateTappedBpm([0, 100])).toBeNull();
    expect(calculateTappedBpm([0, 2001])).toBeNull();
    expect(calculateTappedBpm([0, Number.NaN])).toBeNull();
    expect(calculateTappedBpm([500, 0])).toBeNull();
  });
});
