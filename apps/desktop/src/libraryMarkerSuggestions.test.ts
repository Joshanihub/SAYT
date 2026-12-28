import { describe, expect, it } from "vitest";
import {
  markerAlignmentLabel,
  markerDraftError,
  validateMarkerPreparation,
  type MarkerSuggestion,
} from "./libraryMarkerSuggestions";

function cue(
  id: number,
  positionMs: number,
  status: MarkerSuggestion["status"] = "proposed",
): MarkerSuggestion {
  return {
    id,
    candidateKey: `cue:${positionMs}`,
    suggestionType: "cue",
    suggestedName: "Drop entry",
    suggestedPositionMs: positionMs,
    suggestedStartMs: null,
    suggestedEndMs: null,
    name: "Drop entry",
    positionMs,
    startMs: null,
    endMs: null,
    durationMs: null,
    heuristicScore: 0.72,
    confidence: "strong",
    evidence: {
      transitionScore: 0.72,
      repetitionScore: null,
      transientSimilarity: null,
      spectralSimilarity: null,
      energySimilarity: null,
    },
    explanation:
      "A measured PCM transition is near a reviewed section boundary.",
    alignment: "elapsed_time",
    sourceSectionId: 9,
    sourcePhraseProposalId: null,
    sourceSectionKind: "drop",
    status,
    reviewMessage: null,
    acceptedMarkerId: null,
  };
}

const analysis = {
  id: 12,
  sourceSha256: "a".repeat(64),
  algorithmVersion: "pcm-cue-loop-suggestions-v1",
  analyzedAt: 1_700_000_000_000,
  coverageMs: 40_000,
  stale: false,
};

describe("automatic marker suggestion contracts", () => {
  it("validates and sorts persisted cue and loop suggestions without changing review state", () => {
    const loop: MarkerSuggestion = {
      ...cue(4, 0),
      candidateKey: "loop:1000:5000",
      suggestionType: "loop",
      suggestedName: "Repeated region",
      suggestedPositionMs: null,
      suggestedStartMs: 1_000,
      suggestedEndMs: 5_000,
      positionMs: null,
      startMs: 1_000,
      endMs: 5_000,
      durationMs: 4_000,
      evidence: {
        transitionScore: null,
        repetitionScore: 0.88,
        transientSimilarity: 0.9,
        spectralSimilarity: 0.87,
        energySimilarity: 0.86,
      },
      sourceSectionId: null,
      sourceSectionKind: null,
    };
    const saved = validateMarkerPreparation({
      analysis: {
        ...analysis,
        suggestions: [loop, cue(3, 12_000, "conflict")],
      },
    });
    expect(saved.analysis?.suggestions.map((entry) => entry.id)).toEqual([
      3, 4,
    ]);
    expect(saved.analysis?.suggestions[0].status).toBe("conflict");
    expect(saved.analysis?.suggestions[1].suggestionType).toBe("loop");
  });

  it("rejects malformed bounds, duplicate identifiers, and excessive proposal counts", () => {
    expect(() =>
      validateMarkerPreparation({
        analysis: { ...analysis, suggestions: [cue(1, 40_001)] },
      }),
    ).toThrow("invalid data");
    expect(() =>
      validateMarkerPreparation({
        analysis: { ...analysis, suggestions: [cue(1, 4_000), cue(1, 8_000)] },
      }),
    ).toThrow("duplicate");
    expect(() =>
      validateMarkerPreparation({
        analysis: {
          ...analysis,
          suggestions: Array.from({ length: 17 }, (_, index) =>
            cue(index + 1, 100 + index),
          ),
        },
      }),
    ).toThrow("invalid data");
  });

  it("keeps draft validation aligned with existing cue and loop limits", () => {
    expect(
      markerDraftError("cue", "Drop", "3.500", "", "", 40, [], []),
    ).toBeNull();
    expect(markerDraftError("cue", "", "3.500", "", "", 40, [], [])).toContain(
      "Enter a name",
    );
    expect(
      markerDraftError(
        "cue",
        "Drop",
        "3.500",
        "",
        "",
        40,
        [{ id: 2, name: "Existing", positionMs: 3_500 }],
        [],
      ),
    ).toContain("already exists");
    expect(
      markerDraftError("loop", "Loop", "", "5", "4", 40, [], []),
    ).toContain("ordered");
    expect(
      markerDraftError(
        "loop",
        "Loop",
        "",
        "1",
        "4",
        40,
        [],
        Array.from({ length: 8 }, (_, id) => ({
          id: id + 1,
          name: "Saved",
          startMs: id * 5_000,
          endMs: id * 5_000 + 2_000,
        })),
      ),
    ).toContain("Remove a saved loop");
  });

  it("labels bar alignment conservatively", () => {
    expect(markerAlignmentLabel("manual_bar_anchor")).toBe("Manual bar anchor");
    expect(markerAlignmentLabel("estimated_beat_phase")).toContain(
      "bar one unresolved",
    );
    expect(markerAlignmentLabel("elapsed_time")).toContain("unresolved");
  });
});
