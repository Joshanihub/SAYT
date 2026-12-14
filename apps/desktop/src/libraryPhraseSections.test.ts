import { describe, expect, it } from "vitest";
import {
  applyPhraseMutationForSelectedTrack,
  formatPhraseTime,
  getPhraseDraftValidationMessage,
  phraseTimeToMilliseconds,
  validatePhraseSections,
} from "./libraryPhraseSections";

describe("manual phrase sections", () => {
  it("does not apply a mutation result after selection moves to another track", async () => {
    let selectedTrackId: string | null = "track-a";
    let resolveMutation!: (sectionId: number) => void;
    const mutation = new Promise<number>((resolve) => {
      resolveMutation = resolve;
    });
    const applied: number[] = [];
    const completion = applyPhraseMutationForSelectedTrack(
      "track-a",
      () => selectedTrackId,
      () => mutation,
      (sectionId) => applied.push(sectionId),
    );

    selectedTrackId = "track-b";
    resolveMutation(42);

    await expect(completion).resolves.toBe(false);
    expect(applied).toEqual([]);
  });

  it("applies the result when its track is still selected", async () => {
    const applied: number[] = [];
    const wasApplied = await applyPhraseMutationForSelectedTrack(
      "track-a",
      () => "track-a",
      async () => 42,
      (sectionId) => applied.push(sectionId),
    );

    expect(wasApplied).toBe(true);
    expect(applied).toEqual([42]);
  });

  it("preserves mutation failures for the caller to report", async () => {
    const failure = new Error("catalog write failed");

    await expect(
      applyPhraseMutationForSelectedTrack(
        "track-a",
        () => "track-a",
        async () => {
          throw failure;
        },
        () => undefined,
      ),
    ).rejects.toBe(failure);
  });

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

  it("accepts the track-duration boundary and adjacent saved sections", () => {
    expect(
      getPhraseDraftValidationMessage("2", "8", 8, [
        { id: 1, kind: "intro", startMs: 0, endMs: 2_000 },
      ]),
    ).toBeNull();
  });

  it("explains missing, reversed, and out-of-duration phrase ranges", () => {
    expect(getPhraseDraftValidationMessage("", "2", 8, [])).toBe(
      "Start time is required.",
    );
    expect(getPhraseDraftValidationMessage("4", "4", 8, [])).toBe(
      "End time must be later than start time.",
    );
    expect(getPhraseDraftValidationMessage("7", "9", 8, [])).toBe(
      "End time cannot exceed the track duration (0:08.000).",
    );
  });

  it("explains millisecond precision and named section overlaps", () => {
    expect(getPhraseDraftValidationMessage("0.0005", "1", 8, [])).toBe(
      "Start time must use millisecond precision (for example, 1.250).",
    );
    expect(
      getPhraseDraftValidationMessage("1", "3", 8, [
        { id: 1, kind: "drop", startMs: 2_500, endMs: 4_000 },
      ]),
    ).toBe(
      "This range overlaps the saved Drop section (0:02.500–0:04.000). Choose a non-overlapping range.",
    );
  });

  it("explains the per-track section limit", () => {
    const savedSections = Array.from({ length: 64 }, (_, index) => ({
      id: index + 1,
      kind: "intro" as const,
      startMs: index * 2,
      endMs: index * 2 + 1,
    }));
    expect(
      getPhraseDraftValidationMessage("0.5", "0.6", 1, savedSections),
    ).toBe("This track already has the 64-section limit.");
  });
});
