import { describe, expect, it } from "vitest";
import {
  buildCandidateBeatMarkers,
  isCurrentBeatgridTrack,
  tempoRelationship,
} from "./libraryCandidateBeatgrid";

describe("automatic beat phase markers", () => {
  it("ignores responses after selection changes or clears", () => {
    expect(isCurrentBeatgridTrack("a", "a")).toBe(true);
    expect(isCurrentBeatgridTrack("b", "a")).toBe(false);
    expect(isCurrentBeatgridTrack(null, "a")).toBe(false);
  });

  it("labels octave alternatives without changing the candidate", () => {
    expect(tempoRelationship(120, 60)).toBe("half time");
    expect(tempoRelationship(90, 180)).toBe("double time");
    expect(tempoRelationship(120, 135)).toBe("");
  });

  it("renders phase without inventing a downbeat", () => {
    const markers = buildCandidateBeatMarkers(2, {
      bpm: 120,
      phaseMs: 125,
      downbeatMs: null,
    });
    expect(markers).toHaveLength(4);
    expect(markers[0].positionPercent).toBeCloseTo(6.25);
    expect(markers.every((marker) => !marker.downbeat)).toBe(true);
  });

  it("marks only the estimated bar position and stays within the timeline", () => {
    const markers = buildCandidateBeatMarkers(4, {
      bpm: 120,
      phaseMs: 125,
      downbeatMs: 625,
    });
    expect(markers.filter((marker) => marker.downbeat)).toHaveLength(2);
    expect(
      markers.every(
        (marker) => marker.positionPercent >= 0 && marker.positionPercent < 100,
      ),
    ).toBe(true);
  });

  it("does not project bar one backwards before the supported section", () => {
    const markers = buildCandidateBeatMarkers(6, {
      bpm: 120,
      phaseMs: 125,
      downbeatMs: 2625,
    });
    expect(
      markers
        .filter((marker) => marker.downbeat)
        .every((marker) => marker.positionPercent >= 43.75),
    ).toBe(true);
    expect(markers.some((marker) => marker.downbeat)).toBe(true);
    expect(
      buildCandidateBeatMarkers(6, {
        bpm: 120,
        phaseMs: 125,
        downbeatMs: 700,
      }).every((marker) => !marker.downbeat),
    ).toBe(true);
  });

  it("rejects invalid input and bounds long timelines", () => {
    expect(
      buildCandidateBeatMarkers(0, { bpm: 120, phaseMs: 0, downbeatMs: null }),
    ).toEqual([]);
    expect(
      buildCandidateBeatMarkers(5, { bpm: 0, phaseMs: 0, downbeatMs: null }),
    ).toEqual([]);
    expect(
      buildCandidateBeatMarkers(1e9, { bpm: 120, phaseMs: 0, downbeatMs: null })
        .length,
    ).toBeLessThanOrEqual(1024);
  });
});
