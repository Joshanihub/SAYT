import { describe, expect, it } from "vitest";
import {
  createPreparedMarkerLoadCommand,
  formatPreparationMarkerCount,
  getPreparationMarkerDisplayState,
  getPreparationCueDraftError,
  getPreparationLoopDraftError,
  preparationTimeToMilliseconds,
  validatePreparationCuePoints,
  validatePreparationLoopRegions,
} from "./libraryPreparationMarkers";

describe("manual track-preparation markers", () => {
  it("does not present an empty marker list until a load succeeds", () => {
    expect(getPreparationMarkerDisplayState(0, "loading")).toBe("loading");
    expect(getPreparationMarkerDisplayState(0, "failed")).toBe("failed");
    expect(getPreparationMarkerDisplayState(0, "loaded")).toBe("empty");
    expect(getPreparationMarkerDisplayState(1, "loaded")).toBe("items");
  });

  it("does not show zero counts while markers are loading or unavailable", () => {
    expect(formatPreparationMarkerCount(0, 8, "loading")).toBe("—/8");
    expect(formatPreparationMarkerCount(0, 8, "failed")).toBe("—/8");
    expect(formatPreparationMarkerCount(0, 8, "loaded")).toBe("0/8");
    expect(formatPreparationMarkerCount(3, 8, "loaded")).toBe("3/8");
  });

  it("maps cues and loops to either deck using the native command contract", () => {
    for (const { kind, deck, markerId } of [
      { kind: "cue", deck: 0, markerId: 3 },
      { kind: "cue", deck: 1, markerId: 4 },
      { kind: "loop", deck: 0, markerId: 7 },
      { kind: "loop", deck: 1, markerId: 8 },
    ]) {
      expect(
        createPreparedMarkerLoadCommand({
          trackId: "catalog-track",
          deck,
          kind,
          markerId,
        }),
      ).toEqual({
        command: "load_prepared_marker",
        args: {
          trackId: "catalog-track",
          deck,
          markerKind: kind,
          markerId,
        },
      });
    }
  });

  it("rejects invalid track, deck, marker kind, and marker identifiers", () => {
    const validLoad = {
      trackId: "catalog-track",
      deck: 0 as const,
      kind: "cue" as const,
      markerId: 1,
    };

    expect(() =>
      createPreparedMarkerLoadCommand({ ...validLoad, trackId: "  " }),
    ).toThrow("catalog track is required");
    expect(() =>
      createPreparedMarkerLoadCommand({
        ...validLoad,
        deck: 2,
      }),
    ).toThrow("Choose Deck A or Deck B");
    expect(() =>
      createPreparedMarkerLoadCommand({
        ...validLoad,
        kind: "stem",
      }),
    ).toThrow("Choose a saved cue or loop");
    for (const markerId of [
      0,
      -1,
      1.5,
      Number.NaN,
      Number.MAX_SAFE_INTEGER + 1,
    ]) {
      expect(() =>
        createPreparedMarkerLoadCommand({ ...validLoad, markerId }),
      ).toThrow("preparation marker is invalid");
    }
  });

  it("validates and sorts catalog cue points and loop regions", () => {
    expect(
      validatePreparationCuePoints(
        [
          { id: 2, name: "Drop", positionMs: 5_000 },
          { id: 1, name: "Intro", positionMs: 0 },
        ],
        10,
      ),
    ).toEqual([
      { id: 1, name: "Intro", positionMs: 0 },
      { id: 2, name: "Drop", positionMs: 5_000 },
    ]);
    expect(
      validatePreparationLoopRegions(
        [
          { id: 2, name: "Outro", startMs: 8_000, endMs: 10_000 },
          { id: 1, name: "Break", startMs: 2_000, endMs: 4_000 },
        ],
        10,
      ),
    ).toEqual([
      { id: 1, name: "Break", startMs: 2_000, endMs: 4_000 },
      { id: 2, name: "Outro", startMs: 8_000, endMs: 10_000 },
    ]);
  });

  it("keeps saved markers readable when the catalog has no duration", () => {
    expect(
      validatePreparationCuePoints(
        [{ id: 1, name: "Stored cue", positionMs: 5_000 }],
        null,
      ),
    ).toEqual([{ id: 1, name: "Stored cue", positionMs: 5_000 }]);
    expect(
      validatePreparationLoopRegions(
        [{ id: 2, name: "Stored loop", startMs: 2_000, endMs: 4_000 }],
        null,
      ),
    ).toEqual([{ id: 2, name: "Stored loop", startMs: 2_000, endMs: 4_000 }]);
  });

  it("rejects malformed, duplicate, over-limit, and out-of-duration saved markers", () => {
    expect(() => validatePreparationCuePoints({}, 10)).toThrow(
      "could not be read",
    );
    expect(() =>
      validatePreparationCuePoints(
        [{ id: 1, name: "Cue", positionMs: 10_001 }],
        10,
      ),
    ).toThrow("invalid");
    expect(() =>
      validatePreparationCuePoints(
        [
          { id: 1, name: "Cue A", positionMs: 1_000 },
          { id: 2, name: "Cue B", positionMs: 1_000 },
        ],
        10,
      ),
    ).toThrow("duplicate positions");
    expect(() =>
      validatePreparationCuePoints(
        Array.from({ length: 9 }, (_, id) => ({
          id: id + 1,
          name: `Cue ${id}`,
          positionMs: id,
        })),
        10,
      ),
    ).toThrow("could not be read");
    expect(() =>
      validatePreparationLoopRegions(
        [{ id: 1, name: "Loop", startMs: 5_000, endMs: 5_000 }],
        10,
      ),
    ).toThrow("invalid");
    expect(() =>
      validatePreparationLoopRegions(
        [
          { id: 1, name: "A", startMs: 0, endMs: 1_000 },
          { id: 2, name: "B", startMs: 0, endMs: 1_000 },
        ],
        10,
      ),
    ).toThrow("duplicate ranges");
    expect(() =>
      validatePreparationLoopRegions(
        Array.from({ length: 9 }, (_, id) => ({
          id: id + 1,
          name: `Loop ${id}`,
          startMs: id * 10,
          endMs: id * 10 + 5,
        })),
        10,
      ),
    ).toThrow("could not be read");
  });

  it("accepts millisecond precision at duration boundaries and rejects invalid time drafts", () => {
    expect(preparationTimeToMilliseconds("0", 10)).toBe(0);
    expect(preparationTimeToMilliseconds("10", 10)).toBe(10_000);
    expect(preparationTimeToMilliseconds("1.250", 10)).toBe(1_250);
    expect(preparationTimeToMilliseconds("1.2505", 10)).toBeNull();
    expect(preparationTimeToMilliseconds("-0.001", 10)).toBeNull();
    expect(preparationTimeToMilliseconds("10.001", 10)).toBeNull();
    expect(preparationTimeToMilliseconds("1", null)).toBeNull();
  });

  it("explains missing names, duplicate cue times, and invalid loop ranges", () => {
    expect(getPreparationCueDraftError(" ", "1", 10, [])).toBe(
      "Enter a name for the cue point.",
    );
    expect(
      getPreparationCueDraftError("Intro", "1", 10, [
        { id: 1, name: "Existing", positionMs: 1_000 },
      ]),
    ).toBe("A cue point already exists at this time.");
    expect(getPreparationLoopDraftError("Loop", "2", "2", 10, [])).toBe(
      "End time must be later than start time.",
    );
    expect(
      getPreparationLoopDraftError("Loop", "1", "2", 10, [
        { id: 1, name: "Existing", startMs: 1_000, endMs: 2_000 },
      ]),
    ).toBe("A loop region already uses this exact range.");
    expect(getPreparationCueDraftError("Cue", "1.0001", 10, [])).toContain(
      "millisecond precision",
    );
    expect(getPreparationCueDraftError("Cue\nname", "1", 10, [])).toContain(
      "control characters",
    );
    expect(
      getPreparationLoopDraftError("L".repeat(33), "1", "2", 10, []),
    ).toContain("32 characters or fewer");
    expect(getPreparationCueDraftError("Cue", "1", null, [])).toContain(
      "no known duration",
    );
    expect(getPreparationLoopDraftError("Loop", "1", "2", null, [])).toContain(
      "no known duration",
    );
  });
});
