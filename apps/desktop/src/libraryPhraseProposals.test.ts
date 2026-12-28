import { describe, expect, it } from "vitest";
import {
  phraseProposalOverlapsManual,
  validatePhrasePreparation,
  type PhraseAnalysis,
  type PhraseProposal,
} from "./libraryPhraseProposals";

const evidence = {
  heuristicScore: 0.55,
  energyChange: 0.4,
  spectralChange: 0.5,
  transientChange: 0.3,
  fluxChange: 0.2,
  alignment: "estimated_beat_phase" as const,
};

const proposal: PhraseProposal = {
  id: 7,
  suggestedStartMs: 0,
  suggestedEndMs: 5_000,
  suggestedKind: "intro",
  startMs: 0,
  endMs: 5_000,
  kind: "intro",
  heuristicScore: 0.55,
  confidence: "moderate",
  startEvidence: evidence,
  endEvidence: { ...evidence, alignment: "track_edge" },
  explanation: "Lower energy at the opening.",
  status: "proposed",
  reviewMessage: null,
  acceptedSectionId: null,
};

const analysis: PhraseAnalysis = {
  id: 3,
  sourceSha256: "a".repeat(64),
  algorithmVersion: "multiscale-structure-v1",
  analyzedAt: 1_700_000_000_000,
  coverageMs: 10_000,
  stale: false,
  proposals: [proposal],
};

describe("automatic phrase proposal persistence contract", () => {
  it("validates and orders saved proposal data while retaining source and review state", () => {
    const saved = validatePhrasePreparation({
      analysis: {
        ...analysis,
        proposals: [
          {
            ...proposal,
            id: 9,
            startMs: 5_000,
            endMs: 10_000,
            suggestedStartMs: 5_000,
            suggestedEndMs: 10_000,
          },
          proposal,
        ],
      },
    }).analysis;
    expect(saved?.proposals.map((entry) => entry.id)).toEqual([7, 9]);
    expect(saved?.sourceSha256).toBe(analysis.sourceSha256);
  });

  it("rejects malformed identities, evidence, ranges and duplicate proposal IDs", () => {
    expect(() =>
      validatePhrasePreparation({
        analysis: { ...analysis, sourceSha256: "not-a-digest" },
      }),
    ).toThrow("invalid data");
    expect(() =>
      validatePhrasePreparation({
        analysis: { ...analysis, proposals: [{ ...proposal, endMs: 10_001 }] },
      }),
    ).toThrow("invalid data");
    expect(() =>
      validatePhrasePreparation({
        analysis: {
          ...analysis,
          proposals: [
            { ...proposal, startEvidence: { ...evidence, heuristicScore: 2 } },
          ],
        },
      }),
    ).toThrow("invalid data");
    expect(() =>
      validatePhrasePreparation({
        analysis: { ...analysis, proposals: [proposal, proposal] },
      }),
    ).toThrow("duplicate identifiers");
  });

  it("uses half-open ranges so adjacent manual sections do not conflict", () => {
    const manual = {
      id: 2,
      kind: "drop" as const,
      startMs: 5_000,
      endMs: 8_000,
    };
    expect(
      phraseProposalOverlapsManual({ startMs: 0, endMs: 5_000 }, [manual]),
    ).toBeNull();
    expect(
      phraseProposalOverlapsManual({ startMs: 4_999, endMs: 5_001 }, [manual]),
    ).toEqual(manual);
  });
});
