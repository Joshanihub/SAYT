import { BPM_CORRECTION_MAX, BPM_CORRECTION_MIN } from "./libraryTempo";

export const BEATS_PER_BAR = 4;
export const MAX_RENDERED_BEATGRID_BARS = 256;

export type BeatgridMarker = {
  positionPercent: number;
  beatInBar: number;
  barIndex: number;
};

/** Build bounded 4/4 beat markers from a saved BPM and manual downbeat anchor. */
export function buildBeatgridMarkers(
  durationSeconds: number,
  bpm: number,
  firstDownbeatMs: number,
): BeatgridMarker[] {
  if (
    !Number.isFinite(durationSeconds) ||
    durationSeconds <= 0 ||
    !Number.isFinite(bpm) ||
    bpm < BPM_CORRECTION_MIN ||
    bpm > BPM_CORRECTION_MAX ||
    !Number.isSafeInteger(firstDownbeatMs) ||
    firstDownbeatMs < 0
  ) {
    return [];
  }

  const durationMs = durationSeconds * 1_000;
  if (!Number.isFinite(durationMs) || firstDownbeatMs >= durationMs) return [];

  const beatDurationMs = 60_000 / bpm;
  const barDurationMs = beatDurationMs * BEATS_PER_BAR;
  const firstBarIndex = Math.floor(-firstDownbeatMs / barDurationMs);
  const lastBarIndex = Math.floor(
    (durationMs - firstDownbeatMs) / barDurationMs,
  );
  const barCount = lastBarIndex - firstBarIndex + 1;
  if (
    !Number.isSafeInteger(firstBarIndex) ||
    !Number.isSafeInteger(lastBarIndex) ||
    !Number.isSafeInteger(barCount) ||
    barCount <= 0
  ) {
    return [];
  }

  const barStride = Math.max(
    1,
    Math.ceil(barCount / MAX_RENDERED_BEATGRID_BARS),
  );
  const selectedBars = new Set<number>();
  for (
    let barIndex = firstBarIndex;
    barIndex <= lastBarIndex;
    barIndex += barStride
  ) {
    selectedBars.add(barIndex);
  }
  if (firstBarIndex <= 0 && lastBarIndex >= 0 && !selectedBars.has(0)) {
    const farthestBarFromAnchor = [...selectedBars].reduce(
      (farthest, candidate) =>
        Math.abs(candidate) > Math.abs(farthest) ? candidate : farthest,
    );
    selectedBars.delete(farthestBarFromAnchor);
    selectedBars.add(0);
  }

  return [...selectedBars]
    .sort((left, right) => left - right)
    .flatMap((barIndex) => {
      const barStartMs = firstDownbeatMs + barIndex * barDurationMs;
      return Array.from({ length: BEATS_PER_BAR }, (_, beatInBar) => {
        const beatTimeMs = barStartMs + beatInBar * beatDurationMs;
        return { beatTimeMs, beatInBar, barIndex };
      })
        .filter(({ beatTimeMs }) => beatTimeMs >= 0 && beatTimeMs < durationMs)
        .map(({ beatTimeMs, beatInBar, barIndex: markerBarIndex }) => ({
          positionPercent: (beatTimeMs / durationMs) * 100,
          beatInBar,
          barIndex: markerBarIndex,
        }));
    });
}
