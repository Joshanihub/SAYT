import { MAX_RENDERED_BEATGRID_BARS } from "./libraryBeatgrid";

export type CandidateGrid = {
  bpm: number;
  phaseMs: number;
  downbeatMs: number | null;
};

export function tempoRelationship(bpm: number, alternative: number): string {
  if (!Number.isFinite(bpm) || bpm <= 0 || !Number.isFinite(alternative))
    return "";
  const ratio = alternative / bpm;
  if (Math.abs(ratio - 0.5) < 0.03) return "half time";
  if (Math.abs(ratio - 2) < 0.06) return "double time";
  return "";
}

export function isCurrentBeatgridTrack(
  selectedId: string | null,
  responseId: string,
): boolean {
  return selectedId !== null && selectedId === responseId;
}

/** Candidate phase is periodic timing only. Mark bar one only when it was estimated. */
export function buildCandidateBeatMarkers(
  durationSeconds: number,
  grid: CandidateGrid,
) {
  const durationMs = durationSeconds * 1000;
  if (
    !Number.isFinite(durationMs) ||
    durationMs <= 0 ||
    !Number.isFinite(grid.bpm) ||
    grid.bpm < 60 ||
    grid.bpm > 200 ||
    !Number.isFinite(grid.phaseMs) ||
    grid.phaseMs < 0
  )
    return [];
  const interval = 60000 / grid.bpm;
  if (grid.phaseMs >= interval) return [];
  const count = Math.max(0, Math.ceil((durationMs - grid.phaseMs) / interval));
  if (!Number.isSafeInteger(count)) return [];
  const stride = Math.max(
    1,
    Math.ceil(count / (MAX_RENDERED_BEATGRID_BARS * 4)),
  );
  const rawDownbeatIndex =
    grid.downbeatMs !== null && Number.isFinite(grid.downbeatMs)
      ? (grid.downbeatMs - grid.phaseMs) / interval
      : null;
  const downbeatIndex =
    rawDownbeatIndex !== null &&
    rawDownbeatIndex >= -0.002 &&
    Math.abs(rawDownbeatIndex - Math.round(rawDownbeatIndex)) <= 0.002 &&
    Math.round(rawDownbeatIndex) < count
      ? Math.round(rawDownbeatIndex)
      : null;
  const markers: { positionPercent: number; downbeat: boolean }[] = [];
  for (let index = 0; index < count; index += stride) {
    const time = grid.phaseMs + index * interval;
    if (time < durationMs)
      markers.push({
        positionPercent: (time / durationMs) * 100,
        downbeat:
          downbeatIndex !== null &&
          index >= downbeatIndex &&
          (index - downbeatIndex) % 4 === 0,
      });
  }
  if (downbeatIndex !== null && downbeatIndex % stride !== 0) {
    if (markers.length >= MAX_RENDERED_BEATGRID_BARS * 4) markers.pop();
    markers.push({
      positionPercent:
        ((grid.phaseMs + downbeatIndex * interval) / durationMs) * 100,
      downbeat: true,
    });
    markers.sort((a, b) => a.positionPercent - b.positionPercent);
  }
  return markers;
}
