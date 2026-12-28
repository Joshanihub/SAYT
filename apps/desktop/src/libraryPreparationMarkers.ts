import {
  formatPhraseTime,
  MILLISECONDS_PER_SECOND,
} from "./libraryPhraseSections";
import type { DeckId } from "./commands/commandRegistry";

export const PREPARATION_CUE_POINT_LIMIT = 8;
export const PREPARATION_LOOP_REGION_LIMIT = 8;
export const PREPARATION_MARKER_NAME_LIMIT = 32;
const MAXIMUM_MILLISECOND_ROUNDING_ERROR_MS = 0.000_001;

export type PreparationCuePoint = {
  id: number;
  name: string;
  positionMs: number;
};

export type PreparationLoopRegion = {
  id: number;
  name: string;
  startMs: number;
  endMs: number;
};

export type PreparationMarkerKind = "cue" | "loop";

export type PreparedMarkerLoadCommand = {
  command: "load_prepared_marker";
  args: {
    trackId: string;
    deck: DeckId;
    markerKind: PreparationMarkerKind;
    markerId: number;
  };
};

export function createPreparedMarkerLoadCommand(input: {
  trackId: string;
  deck: number;
  kind: string;
  markerId: number;
}): PreparedMarkerLoadCommand {
  if (typeof input.trackId !== "string" || input.trackId.trim().length === 0) {
    throw new Error(
      "A catalog track is required to load a preparation marker.",
    );
  }
  if (input.deck !== 0 && input.deck !== 1) {
    throw new Error("Choose Deck A or Deck B to load a preparation marker.");
  }
  if (input.kind !== "cue" && input.kind !== "loop") {
    throw new Error("Choose a saved cue or loop before loading it.");
  }
  if (!Number.isSafeInteger(input.markerId) || input.markerId <= 0) {
    throw new Error(
      "The preparation marker is invalid. Refresh the Library and retry.",
    );
  }

  return {
    command: "load_prepared_marker",
    args: {
      trackId: input.trackId,
      deck: input.deck,
      markerKind: input.kind,
      markerId: input.markerId,
    },
  };
}

export type PreparationMarkerLoadStatus = "loading" | "failed" | "loaded";
export type PreparationMarkerDisplayState =
  "loading" | "failed" | "empty" | "items";

export function getPreparationMarkerDisplayState(
  markerCount: number,
  loadStatus: PreparationMarkerLoadStatus,
): PreparationMarkerDisplayState {
  if (loadStatus === "loading") return "loading";
  if (loadStatus === "failed") return "failed";
  return markerCount === 0 ? "empty" : "items";
}

export function formatPreparationMarkerCount(
  markerCount: number,
  markerLimit: number,
  loadStatus: PreparationMarkerLoadStatus,
): string {
  return loadStatus === "loaded"
    ? `${markerCount}/${markerLimit}`
    : `—/${markerLimit}`;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isValidMarkerName(value: unknown): value is string {
  return (
    typeof value === "string" &&
    value === value.trim() &&
    Array.from(value).length > 0 &&
    Array.from(value).length <= PREPARATION_MARKER_NAME_LIMIT &&
    !Array.from(value).some((character) => /\p{Cc}/u.test(character))
  );
}

function isValidIdentifier(value: unknown): value is number {
  return typeof value === "number" && Number.isSafeInteger(value) && value > 0;
}

function isValidTime(
  value: unknown,
  durationSeconds: number | null,
): value is number {
  return (
    typeof value === "number" &&
    Number.isSafeInteger(value) &&
    value >= 0 &&
    (durationSeconds === null ||
      (Number.isFinite(durationSeconds) &&
        durationSeconds > 0 &&
        value / MILLISECONDS_PER_SECOND <= durationSeconds))
  );
}

export function validatePreparationCuePoints(
  value: unknown,
  durationSeconds: number | null,
): PreparationCuePoint[] {
  if (!Array.isArray(value) || value.length > PREPARATION_CUE_POINT_LIMIT) {
    throw new Error(
      "Saved preparation cue points could not be read. Refresh and retry.",
    );
  }
  const cuePoints = value.map((item): PreparationCuePoint => {
    if (
      !isRecord(item) ||
      !isValidIdentifier(item.id) ||
      !isValidMarkerName(item.name) ||
      !isValidTime(item.positionMs, durationSeconds)
    ) {
      throw new Error(
        "Saved preparation cue-point data is invalid. Refresh and retry.",
      );
    }
    return { id: item.id, name: item.name, positionMs: item.positionMs };
  });
  const positions = new Set(cuePoints.map((cuePoint) => cuePoint.positionMs));
  if (positions.size !== cuePoints.length) {
    throw new Error(
      "Saved preparation cue points contain duplicate positions. Refresh and retry.",
    );
  }
  return cuePoints.sort(
    (left, right) => left.positionMs - right.positionMs || left.id - right.id,
  );
}

export function validatePreparationLoopRegions(
  value: unknown,
  durationSeconds: number | null,
): PreparationLoopRegion[] {
  if (!Array.isArray(value) || value.length > PREPARATION_LOOP_REGION_LIMIT) {
    throw new Error(
      "Saved preparation loop regions could not be read. Refresh and retry.",
    );
  }
  const loopRegions = value.map((item): PreparationLoopRegion => {
    if (
      !isRecord(item) ||
      !isValidIdentifier(item.id) ||
      !isValidMarkerName(item.name) ||
      !isValidTime(item.startMs, durationSeconds) ||
      !isValidTime(item.endMs, durationSeconds) ||
      item.startMs >= item.endMs
    ) {
      throw new Error(
        "Saved preparation loop-region data is invalid. Refresh and retry.",
      );
    }
    return {
      id: item.id,
      name: item.name,
      startMs: item.startMs,
      endMs: item.endMs,
    };
  });
  const ranges = new Set(
    loopRegions.map((loop) => `${loop.startMs}:${loop.endMs}`),
  );
  if (ranges.size !== loopRegions.length) {
    throw new Error(
      "Saved preparation loop regions contain duplicate ranges. Refresh and retry.",
    );
  }
  return loopRegions.sort(
    (left, right) =>
      left.startMs - right.startMs ||
      left.endMs - right.endMs ||
      left.id - right.id,
  );
}

export function preparationTimeToMilliseconds(
  value: string,
  durationSeconds: number | null,
): number | null {
  if (
    value.trim().length === 0 ||
    durationSeconds === null ||
    !Number.isFinite(durationSeconds) ||
    durationSeconds <= 0
  ) {
    return null;
  }
  const seconds = Number(value);
  if (!Number.isFinite(seconds) || seconds < 0 || seconds > durationSeconds) {
    return null;
  }
  const milliseconds = Math.round(seconds * MILLISECONDS_PER_SECOND);
  if (
    !Number.isSafeInteger(milliseconds) ||
    Math.abs(seconds * MILLISECONDS_PER_SECOND - milliseconds) >
      MAXIMUM_MILLISECOND_ROUNDING_ERROR_MS
  ) {
    return null;
  }
  return milliseconds;
}

function markerNameError(
  nameDraft: string,
  label: "Cue point" | "Loop region",
) {
  const name = nameDraft.trim();
  if (!name) return `Enter a name for the ${label.toLowerCase()}.`;
  if (Array.from(name).length > PREPARATION_MARKER_NAME_LIMIT) {
    return `The ${label.toLowerCase()} name must be ${PREPARATION_MARKER_NAME_LIMIT} characters or fewer.`;
  }
  if (Array.from(name).some((character) => /\p{Cc}/u.test(character))) {
    return `${label} names cannot contain control characters.`;
  }
  return null;
}

function timeDraftError(
  timeDraft: string,
  label: "Cue time" | "Start time" | "End time",
  durationSeconds: number | null,
) {
  if (timeDraft.trim().length === 0) return `${label} is required.`;
  const seconds = Number(timeDraft);
  if (!Number.isFinite(seconds)) return `${label} must be a finite number.`;
  if (seconds < 0) return `${label} cannot be negative.`;
  if (
    durationSeconds === null ||
    !Number.isFinite(durationSeconds) ||
    durationSeconds <= 0
  ) {
    return "This track has no known duration. Rescan its folder before adding a marker.";
  }
  if (seconds > durationSeconds) {
    return `${label} cannot exceed the track duration (${formatPhraseTime(Math.floor(durationSeconds * MILLISECONDS_PER_SECOND))}).`;
  }
  if (preparationTimeToMilliseconds(timeDraft, durationSeconds) === null) {
    return `${label} must use millisecond precision (for example, 1.250).`;
  }
  return null;
}

export function getPreparationCueDraftError(
  nameDraft: string,
  timeDraft: string,
  durationSeconds: number | null,
  cuePoints: PreparationCuePoint[],
): string | null {
  const nameError = markerNameError(nameDraft, "Cue point");
  if (nameError) return nameError;
  const timeError = timeDraftError(timeDraft, "Cue time", durationSeconds);
  if (timeError) return timeError;
  const positionMs = preparationTimeToMilliseconds(timeDraft, durationSeconds);
  if (positionMs === null)
    return "Cue time is invalid. Check the time and retry.";
  if (cuePoints.some((cuePoint) => cuePoint.positionMs === positionMs)) {
    return "A cue point already exists at this time.";
  }
  return null;
}

export function getPreparationLoopDraftError(
  nameDraft: string,
  startDraft: string,
  endDraft: string,
  durationSeconds: number | null,
  loopRegions: PreparationLoopRegion[],
): string | null {
  const nameError = markerNameError(nameDraft, "Loop region");
  if (nameError) return nameError;
  const startError = timeDraftError(startDraft, "Start time", durationSeconds);
  if (startError) return startError;
  const endError = timeDraftError(endDraft, "End time", durationSeconds);
  if (endError) return endError;
  const startMs = preparationTimeToMilliseconds(startDraft, durationSeconds);
  const endMs = preparationTimeToMilliseconds(endDraft, durationSeconds);
  if (startMs === null || endMs === null) {
    return "Loop range is invalid. Check its start and end times.";
  }
  if (startMs >= endMs) return "End time must be later than start time.";
  if (
    loopRegions.some((loop) => loop.startMs === startMs && loop.endMs === endMs)
  ) {
    return "A loop region already uses this exact range.";
  }
  return null;
}

export function formatPreparationTime(milliseconds: number) {
  return formatPhraseTime(milliseconds);
}
