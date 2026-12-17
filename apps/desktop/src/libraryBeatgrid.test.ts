import { describe, expect, it } from "vitest";
import {
  buildBeatgridMarkers,
  MAX_RENDERED_BEATGRID_BARS,
} from "./libraryBeatgrid";

describe("manual beatgrid preview", () => {
  it("places 4/4 beat markers relative to the saved downbeat", () => {
    const markers = buildBeatgridMarkers(4, 120, 500);

    expect(markers.slice(0, 8)).toEqual([
      { positionPercent: 0, beatInBar: 3, barIndex: -1 },
      { positionPercent: 12.5, beatInBar: 0, barIndex: 0 },
      { positionPercent: 25, beatInBar: 1, barIndex: 0 },
      { positionPercent: 37.5, beatInBar: 2, barIndex: 0 },
      { positionPercent: 50, beatInBar: 3, barIndex: 0 },
      { positionPercent: 62.5, beatInBar: 0, barIndex: 1 },
      { positionPercent: 75, beatInBar: 1, barIndex: 1 },
      { positionPercent: 87.5, beatInBar: 2, barIndex: 1 },
    ]);
  });

  it("keeps the grid preview bounded for long, fast tracks", () => {
    const markers = buildBeatgridMarkers(24 * 60 * 60, 300, 0);

    expect(
      new Set(markers.map((marker) => marker.barIndex)).size,
    ).toBeLessThanOrEqual(MAX_RENDERED_BEATGRID_BARS);
    expect(
      markers.some((marker) => marker.barIndex === 0 && marker.beatInBar === 0),
    ).toBe(true);
  });

  it.each([
    [0, 120, 0],
    [10, 29.9, 0],
    [10, 300.1, 0],
    [10, 120, -1],
    [10, 120, Number.NaN],
    [10, 120, 10_000],
    [Number.POSITIVE_INFINITY, 120, 0],
  ])("rejects invalid grid input %s/%s/%s", (duration, bpm, anchor) => {
    expect(buildBeatgridMarkers(duration, bpm, anchor)).toEqual([]);
  });
});
