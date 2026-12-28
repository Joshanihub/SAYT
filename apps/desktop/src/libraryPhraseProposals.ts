import type { PhraseSection, PhraseSectionKind } from "./libraryPhraseSections";

export type PhraseProposalStatus =
  "proposed" | "conflict" | "accepted" | "rejected";
export type PhraseAlignment =
  | "manual_bar_anchor"
  | "estimated_downbeat"
  | "estimated_beat_phase"
  | "elapsed_time"
  | "track_edge";
export type PhraseConfidence = "low" | "moderate" | "strong";

export type PhraseBoundaryEvidence = {
  heuristicScore: number;
  energyChange: number;
  spectralChange: number;
  transientChange: number;
  fluxChange: number;
  alignment: PhraseAlignment;
};

export type PhraseProposal = {
  id: number;
  suggestedStartMs: number;
  suggestedEndMs: number;
  suggestedKind: PhraseSectionKind | null;
  startMs: number;
  endMs: number;
  kind: PhraseSectionKind | null;
  heuristicScore: number;
  confidence: PhraseConfidence;
  startEvidence: PhraseBoundaryEvidence;
  endEvidence: PhraseBoundaryEvidence;
  explanation: string;
  status: PhraseProposalStatus;
  reviewMessage: string | null;
  acceptedSectionId: number | null;
};

export type PhraseAnalysis = {
  id: number;
  sourceSha256: string;
  algorithmVersion: string;
  analyzedAt: number;
  coverageMs: number;
  stale: boolean;
  proposals: PhraseProposal[];
};

export type PhrasePreparation = { analysis: PhraseAnalysis | null };

const KINDS = new Set<PhraseSectionKind>([
  "intro",
  "groove",
  "build",
  "drop",
  "break",
  "climax",
  "extension",
  "outro",
]);
const ALIGNMENTS = new Set<PhraseAlignment>([
  "manual_bar_anchor",
  "estimated_downbeat",
  "estimated_beat_phase",
  "elapsed_time",
  "track_edge",
]);
const STATUSES = new Set<PhraseProposalStatus>([
  "proposed",
  "conflict",
  "accepted",
  "rejected",
]);
const CONFIDENCES = new Set<PhraseConfidence>(["low", "moderate", "strong"]);
const MAX_PROPOSALS = 25;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function finiteScore(value: unknown): value is number {
  return (
    typeof value === "number" &&
    Number.isFinite(value) &&
    value >= 0 &&
    value <= 1
  );
}

function optionalKind(value: unknown): value is PhraseSectionKind | null {
  return (
    value === null ||
    (typeof value === "string" && KINDS.has(value as PhraseSectionKind))
  );
}

function validateEvidence(value: unknown): value is PhraseBoundaryEvidence {
  return (
    isRecord(value) &&
    finiteScore(value.heuristicScore) &&
    finiteScore(value.energyChange) &&
    finiteScore(value.spectralChange) &&
    finiteScore(value.transientChange) &&
    finiteScore(value.fluxChange) &&
    typeof value.alignment === "string" &&
    ALIGNMENTS.has(value.alignment as PhraseAlignment)
  );
}

function validateProposal(
  value: unknown,
  coverageMs: number,
): value is PhraseProposal {
  return (
    isRecord(value) &&
    Number.isSafeInteger(value.id) &&
    (value.id as number) > 0 &&
    Number.isSafeInteger(value.suggestedStartMs) &&
    Number.isSafeInteger(value.suggestedEndMs) &&
    Number.isSafeInteger(value.startMs) &&
    Number.isSafeInteger(value.endMs) &&
    (value.suggestedStartMs as number) >= 0 &&
    (value.suggestedEndMs as number) > (value.suggestedStartMs as number) &&
    (value.startMs as number) >= 0 &&
    (value.endMs as number) > (value.startMs as number) &&
    (value.endMs as number) <= coverageMs &&
    optionalKind(value.suggestedKind) &&
    optionalKind(value.kind) &&
    finiteScore(value.heuristicScore) &&
    typeof value.confidence === "string" &&
    CONFIDENCES.has(value.confidence as PhraseConfidence) &&
    validateEvidence(value.startEvidence) &&
    validateEvidence(value.endEvidence) &&
    typeof value.explanation === "string" &&
    typeof value.status === "string" &&
    STATUSES.has(value.status as PhraseProposalStatus) &&
    (value.reviewMessage === null || typeof value.reviewMessage === "string") &&
    (value.acceptedSectionId === null ||
      (Number.isSafeInteger(value.acceptedSectionId) &&
        (value.acceptedSectionId as number) > 0))
  );
}

export function validatePhrasePreparation(value: unknown): PhrasePreparation {
  if (
    !isRecord(value) ||
    !(value.analysis === null || isRecord(value.analysis))
  ) {
    throw new Error(
      "Saved automatic phrase analysis could not be read. Refresh and retry.",
    );
  }
  if (value.analysis === null) return { analysis: null };
  const analysisValue: unknown = value.analysis;
  if (!isRecord(analysisValue)) {
    throw new Error(
      "Saved automatic phrase analysis could not be read. Refresh and retry.",
    );
  }
  const analysis = analysisValue;
  if (
    !Number.isSafeInteger(analysis.id) ||
    (analysis.id as number) <= 0 ||
    typeof analysis.sourceSha256 !== "string" ||
    !/^[a-f0-9]{64}$/i.test(analysis.sourceSha256) ||
    typeof analysis.algorithmVersion !== "string" ||
    analysis.algorithmVersion.length === 0 ||
    !Number.isSafeInteger(analysis.analyzedAt) ||
    !Number.isSafeInteger(analysis.coverageMs) ||
    (analysis.coverageMs as number) < 0 ||
    typeof analysis.stale !== "boolean" ||
    !Array.isArray(analysis.proposals) ||
    analysis.proposals.length > MAX_PROPOSALS ||
    !analysis.proposals.every((proposal) =>
      validateProposal(proposal, analysis.coverageMs as number),
    )
  ) {
    throw new Error(
      "Saved automatic phrase proposals contain invalid data. Refresh and retry.",
    );
  }
  const proposals = analysis.proposals as PhraseProposal[];
  if (
    new Set(proposals.map((proposal) => proposal.id)).size !== proposals.length
  ) {
    throw new Error(
      "Saved automatic phrase proposals contain duplicate identifiers. Refresh and retry.",
    );
  }
  return {
    analysis: {
      ...analysis,
      proposals: [...proposals].sort(
        (left, right) => left.startMs - right.startMs || left.id - right.id,
      ),
    } as PhraseAnalysis,
  };
}

export function phraseProposalOverlapsManual(
  proposal: Pick<PhraseProposal, "startMs" | "endMs">,
  sections: readonly PhraseSection[],
): PhraseSection | null {
  return (
    sections.find(
      (section) =>
        proposal.startMs < section.endMs && proposal.endMs > section.startMs,
    ) ?? null
  );
}
