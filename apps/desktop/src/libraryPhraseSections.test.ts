import { describe, expect, it } from "vitest";
import {
  formatPhraseTime,
  phraseTimeToMilliseconds,
  validatePhraseSections,
} from "./libraryPhraseSections";

describe("manual phrase sections", () => {
  it("validates and orders catalog-backed sections by start time", () => {
    expect(
      validatePhraseSections([
        { id: 2, kind: "build", startMs: 20_000, endMs: 30_000 },
        { id: 1, kind: "intro", startMs: 0, endMs: 20_000 },
      ]),
    ).toEqual([
      { id: 1, kind: "intro", startMs: 0, endMs: 20_000 },
      { id: 2, kind: "build", startMs: 20_000, endMs: 30_000 },
    ]);
  });

  it("rejects malformed, over-limit, and overlapping saved sections", () => {
    expect(() => validatePhraseSections({})).toThrow("could not be read");
    expect(() =>
      validatePhraseSections([{ id: 0, kind: "intro", startMs: 0, endMs: 1 }]),
    ).toThrow("invalid data");
    expect(() =>
      validatePhraseSections([
        { id: 1, kind: "intro", startMs: 0, endMs: 10 },
        { id: 2, kind: "drop", startMs: 9, endMs: 20 },
      ]),
    ).toThrow("overlap");
    expect(() => validatePhraseSections(Array.from({ length: 65 }))).toThrow(
      "could not be read",
    );
  });

  it("accepts millisecond boundaries within duration and rejects invalid precision or bounds", () => {
    expect(phraseTimeToMilliseconds("0", 1.25)).toBe(0);
    expect(phraseTimeToMilliseconds("1.25", 1.25)).toBe(1_250);
    expect(phraseTimeToMilliseconds("1.251", 1.25)).toBeNull();
    expect(phraseTimeToMilliseconds("0.0005", 1.25)).toBeNull();
    expect(phraseTimeToMilliseconds("-0.001", 1.25)).toBeNull();
    expect(phraseTimeToMilliseconds("0.001", null)).toBeNull();
  });

  it("formats boundaries to millisecond precision", () => {
    expect(formatPhraseTime(3_254_850)).toBe("54:14.850");
  });
});
