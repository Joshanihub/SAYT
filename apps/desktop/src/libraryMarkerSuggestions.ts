import {
  PREPARATION_CUE_POINT_LIMIT,
  PREPARATION_LOOP_REGION_LIMIT,
  PREPARATION_MARKER_NAME_LIMIT,
  preparationTimeToMilliseconds,
  type PreparationCuePoint,
  type PreparationLoopRegion,
} from "./libraryPreparationMarkers";
import type { PhraseAlignment } from "./libraryPhraseProposals";

export type MarkerSuggestionType = "cue" | "loop";
export type MarkerSuggestionStatus =
  "proposed" | "conflict" | "accepted" | "rejected";
export type MarkerConfidence = "low" | "moderate" | "strong";

export type MarkerEvidence = {
  transitionScore: number | null;
  repetitionScore: number | null;
  transientSimilarity: number | null;
  spectralSimilarity: number | null;
  energySimilarity: number | null;
};

export type MarkerSuggestion = {
  id: number;
  candidateKey: string;
  suggestionType: MarkerSuggestionType;
  suggestedName: string;
  suggestedPositionMs: number | null;
  suggestedStartMs: number | null;
  suggestedEndMs: number | null;
  name: string;
  positionMs: number | null;
  startMs: number | null;
  endMs: number | null;
  durationMs: number | null;
  heuristicScore: number;
  confidence: MarkerConfidence;
  evidence: MarkerEvidence;
  explanation: string;
  alignment: PhraseAlignment;
  sourceSectionId: number | null;
  sourcePhraseProposalId: number | null;
  sourceSectionKind: string | null;
  status: MarkerSuggestionStatus;
  reviewMessage: string | null;
  acceptedMarkerId: number | null;
};

export type MarkerAnalysis = {
  id: number;
  sourceSha256: string;
  algorithmVersion: string;
  analyzedAt: number;
  coverageMs: number;
  stale: boolean;
  suggestions: MarkerSuggestion[];
};

export type MarkerPreparation = { analysis: MarkerAnalysis | null };

export type MarkerAnalysisProgress = {
  trackId: string;
  state: string;
  processedFrames: number;
  totalFrames: number | null;
  message: string;
};

export type MarkerAcceptance = {
  suggestion: MarkerSuggestion;
  cuePoint: PreparationCuePoint | null;
  loopRegion: PreparationLoopRegion | null;
};

const ALIGNMENTS = new Set<PhraseAlignment>([
  "manual_bar_anchor",
  "estimated_downbeat",
  "estimated_beat_phase",
  "elapsed_time",
  "track_edge",
]);
const TYPES = new Set<MarkerSuggestionType>(["cue", "loop"]);
const STATUSES = new Set<MarkerSuggestionStatus>([
  "proposed",
  "conflict",
  "accepted",
  "rejected",
]);
const CONFIDENCES = new Set<MarkerConfidence>(["low", "moderate", "strong"]);
const MAX_SUGGESTIONS_PER_TYPE = 8;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isIdentifier(value: unknown): value is number {
  return Number.isSafeInteger(value) && (value as number) > 0;
}

function isOptionalTime(
  value: unknown,
  coverageMs: number,
): value is number | null {
  return (
    value === null ||
    (Number.isSafeInteger(value) &&
      (value as number) >= 0 &&
      (value as number) <= coverageMs)
  );
}

function isOptionalScore(value: unknown): value is number | null {
  return (
    value === null ||
    (typeof value === "number" &&
      Number.isFinite(value) &&
      value >= 0 &&
      value <= 1)
  );
}

function validateEvidence(value: unknown): value is MarkerEvidence {
  return (
    isRecord(value) &&
    isOptionalScore(value.transitionScore) &&
    isOptionalScore(value.repetitionScore) &&
    isOptionalScore(value.transientSimilarity) &&
    isOptionalScore(value.spectralSimilarity) &&
    isOptionalScore(value.energySimilarity)
  );
}

function validateSuggestion(
  value: unknown,
  coverageMs: number,
): value is MarkerSuggestion {
  if (
    !isRecord(value) ||
    typeof value.suggestionType !== "string" ||
    !TYPES.has(value.suggestionType as MarkerSuggestionType)
  ) {
    return false;
  }
  const cueShape =
    value.suggestionType === "cue" &&
    isOptionalTime(value.suggestedPositionMs, coverageMs) &&
    value.suggestedPositionMs !== null &&
    isOptionalTime(value.positionMs, coverageMs) &&
    value.positionMs !== null &&
    value.suggestedStartMs === null &&
    value.suggestedEndMs === null &&
    value.startMs === null &&
    value.endMs === null &&
    value.durationMs === null;
  const loopShape =
    value.suggestionType === "loop" &&
    value.suggestedPositionMs === null &&
    value.positionMs === null &&
    isOptionalTime(value.suggestedStartMs, coverageMs) &&
    isOptionalTime(value.suggestedEndMs, coverageMs) &&
    isOptionalTime(value.startMs, coverageMs) &&
    isOptionalTime(value.endMs, coverageMs) &&
    value.suggestedStartMs !== null &&
    value.suggestedEndMs !== null &&
    value.startMs !== null &&
    value.endMs !== null &&
    Number.isSafeInteger(value.durationMs) &&
    (value.durationMs as number) === value.endMs - value.startMs &&
    value.suggestedStartMs < value.suggestedEndMs &&
    value.startMs < value.endMs;
  return (
    isIdentifier(value.id) &&
    typeof value.candidateKey === "string" &&
    value.candidateKey.length > 0 &&
    typeof value.suggestedName === "string" &&
    value.suggestedName.trim().length > 0 &&
    typeof value.name === "string" &&
    value.name.trim().length > 0 &&
    (cueShape || loopShape) &&
    typeof value.heuristicScore === "number" &&
    Number.isFinite(value.heuristicScore) &&
    value.heuristicScore >= 0 &&
    value.heuristicScore <= 1 &&
    typeof value.confidence === "string" &&
    CONFIDENCES.has(value.confidence as MarkerConfidence) &&
    validateEvidence(value.evidence) &&
    typeof value.explanation === "string" &&
    value.explanation.length > 0 &&
    typeof value.alignment === "string" &&
    ALIGNMENTS.has(value.alignment as PhraseAlignment) &&
    (value.sourceSectionId === null || isIdentifier(value.sourceSectionId)) &&
    (value.sourcePhraseProposalId === null ||
      isIdentifier(value.sourcePhraseProposalId)) &&
    (value.sourceSectionKind === null ||
      typeof value.sourceSectionKind === "string") &&
    typeof value.status === "string" &&
    STATUSES.has(value.status as MarkerSuggestionStatus) &&
    (value.reviewMessage === null || typeof value.reviewMessage === "string") &&
    (value.acceptedMarkerId === null || isIdentifier(value.acceptedMarkerId))
  );
}

export function validateMarkerPreparation(value: unknown): MarkerPreparation {
  if (
    !isRecord(value) ||
    !(value.analysis === null || isRecord(value.analysis))
  ) {
    throw new Error(
      "Saved cue/loop analysis could not be read. Refresh and retry.",
    );
  }
  if (value.analysis === null) return { analysis: null };
  const analysis = value.analysis;
  if (
    !isIdentifier(analysis.id) ||
    typeof analysis.sourceSha256 !== "string" ||
    !/^[a-f0-9]{64}$/i.test(analysis.sourceSha256) ||
    typeof analysis.algorithmVersion !== "string" ||
    analysis.algorithmVersion.length === 0 ||
    !Number.isSafeInteger(analysis.analyzedAt) ||
    !Number.isSafeInteger(analysis.coverageMs) ||
    (analysis.coverageMs as number) < 0 ||
    typeof analysis.stale !== "boolean" ||
    !Array.isArray(analysis.suggestions) ||
    analysis.suggestions.length > MAX_SUGGESTIONS_PER_TYPE * 2 ||
    !analysis.suggestions.every((suggestion) =>
      validateSuggestion(suggestion, analysis.coverageMs as number),
    )
  ) {
    throw new Error(
      "Saved cue/loop suggestions contain invalid data. Refresh and retry.",
    );
  }
  const suggestions = analysis.suggestions as MarkerSuggestion[];
  if (
    new Set(suggestions.map((suggestion) => suggestion.id)).size !==
      suggestions.length ||
    suggestions.filter((suggestion) => suggestion.suggestionType === "cue")
      .length > MAX_SUGGESTIONS_PER_TYPE ||
    suggestions.filter((suggestion) => suggestion.suggestionType === "loop")
      .length > MAX_SUGGESTIONS_PER_TYPE
  ) {
    throw new Error(
      "Saved cue/loop suggestions contain duplicate or excessive candidates. Analyze again.",
    );
  }
  return {
    analysis: {
      ...analysis,
      suggestions: [...suggestions].sort((left, right) => {
        if (left.suggestionType !== right.suggestionType)
          return left.suggestionType === "cue" ? -1 : 1;
        return (
          (left.positionMs ?? left.startMs ?? 0) -
            (right.positionMs ?? right.startMs ?? 0) || left.id - right.id
        );
      }),
    } as MarkerAnalysis,
  };
}

export function markerAlignmentLabel(alignment: PhraseAlignment): string {
  switch (alignment) {
    case "manual_bar_anchor":
      return "Manual bar anchor";
    case "estimated_downbeat":
      return "Estimated bar one";
    case "estimated_beat_phase":
      return "Beat phase only; bar one unresolved";
    case "track_edge":
      return "Track edge";
    default:
      return "Elapsed time; alignment unresolved";
  }
}

export function markerDraftError(
  type: MarkerSuggestionType,
  name: string,
  position: string,
  start: string,
  end: string,
  durationSeconds: number | null,
  cuePoints: readonly PreparationCuePoint[],
  loopRegions: readonly PreparationLoopRegion[],
): string | null {
  const normalizedName = name.trim();
  if (!normalizedName) return "Enter a name before saving this suggestion.";
  if (
    normalizedName.length > PREPARATION_MARKER_NAME_LIMIT ||
    /[\u0000-\u001f\u007f]/u.test(normalizedName)
  ) {
    return `Use a marker name of ${PREPARATION_MARKER_NAME_LIMIT} characters or fewer without control characters.`;
  }
  if (type === "cue") {
    const positionMs = preparationTimeToMilliseconds(position, durationSeconds);
    if (positionMs === null)
      return "Enter a cue time within the known track duration.";
    if (cuePoints.length >= PREPARATION_CUE_POINT_LIMIT)
      return "Remove a saved cue point before accepting another.";
    if (cuePoints.some((cue) => cue.positionMs === positionMs))
      return "A cue point already exists at this time.";
    return null;
  }
  const startMs = preparationTimeToMilliseconds(start, durationSeconds);
  const endMs = preparationTimeToMilliseconds(end, durationSeconds);
  if (startMs === null || endMs === null || startMs >= endMs) {
    return "Enter ordered loop boundaries within the known track duration.";
  }
  if (loopRegions.length >= PREPARATION_LOOP_REGION_LIMIT)
    return "Remove a saved loop region before accepting another.";
  if (
    loopRegions.some((loop) => loop.startMs === startMs && loop.endMs === endMs)
  ) {
    return "A loop region already uses this exact range.";
  }
  return null;
}
