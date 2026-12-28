import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { LibraryWaveformPreview } from "./LibraryWaveformPreview";

describe("LibraryWaveformPreview", () => {
  it("exposes loading and not-yet-analyzed states", () => {
    const loadingMarkup = renderToStaticMarkup(
      <LibraryWaveformPreview
        trackTitle="Track"
        loading
        peaks={null}
        durationSeconds={null}
        beatgrid={null}
      />,
    );
    const emptyMarkup = renderToStaticMarkup(
      <LibraryWaveformPreview
        trackTitle="Track"
        loading={false}
        peaks={null}
        durationSeconds={null}
        beatgrid={null}
      />,
    );
    const gridWithoutWaveformMarkup = renderToStaticMarkup(
      <LibraryWaveformPreview
        trackTitle="Track"
        loading={false}
        peaks={null}
        durationSeconds={10}
        beatgrid={{ bpm: 120, firstDownbeatMs: 500, draft: true }}
      />,
    );

    expect(loadingMarkup).toContain('role="status"');
    expect(loadingMarkup).toContain("Loading saved waveform");
    expect(emptyMarkup).toContain("No saved waveform");
    expect(gridWithoutWaveformMarkup).toContain("No saved waveform summary");
    expect(gridWithoutWaveformMarkup).toContain('data-draft="true"');
  });

  it("renders an accessible waveform from the normalized saved peaks", () => {
    const markup = renderToStaticMarkup(
      <LibraryWaveformPreview
        trackTitle="Glass Lines"
        loading={false}
        peaks={[0, 0.5, 1]}
        durationSeconds={null}
        beatgrid={null}
      />,
    );

    expect(markup).toContain('role="img"');
    expect(markup).toContain('aria-label="Saved waveform for Glass Lines"');
    expect(markup.match(/aria-hidden="true"/g)).toHaveLength(3);
    expect(markup).toContain("height:3%");
    expect(markup).toContain("height:50%");
    expect(markup).toContain("height:100%");
  });

  it("renders only user-supplied phrase boundaries over the saved waveform", () => {
    const markup = renderToStaticMarkup(
      <LibraryWaveformPreview
        trackTitle="Glass Lines"
        loading={false}
        peaks={[0.4, 0.8]}
        durationSeconds={10}
        beatgrid={null}
        phraseSections={[
          { id: 7, kind: "intro", startMs: 0, endMs: 2_500 },
          { id: 8, kind: "drop", startMs: 2_500, endMs: 10_000 },
        ]}
      />,
    );

    expect(markup).toContain(
      'aria-label="Saved waveform for Glass Lines; manual phrase sections: Intro 0:00.000 to 0:02.500, Drop 0:02.500 to 0:10.000"',
    );
    expect(markup).toContain('data-kind="intro"');
    expect(markup).toContain('data-kind="drop"');
    expect(markup).toContain("left:0%;width:25%");
    expect(markup).toContain("left:25%;width:75%");
  });

  it("renders automatic phrase proposals with a distinct review-only overlay", () => {
    const markup = renderToStaticMarkup(
      <LibraryWaveformPreview
        trackTitle="Glass Lines"
        loading={false}
        peaks={[0.4, 0.8]}
        durationSeconds={10}
        beatgrid={null}
        phraseProposals={[
          {
            id: 19,
            suggestedStartMs: 2_000,
            suggestedEndMs: 7_000,
            suggestedKind: "build",
            startMs: 2_000,
            endMs: 7_000,
            kind: "build",
            heuristicScore: 0.4,
            confidence: "moderate",
            startEvidence: {
              heuristicScore: 0.4,
              energyChange: 0.3,
              spectralChange: 0.5,
              transientChange: 0.2,
              fluxChange: 0.1,
              alignment: "elapsed_time",
            },
            endEvidence: {
              heuristicScore: 0.4,
              energyChange: 0.3,
              spectralChange: 0.5,
              transientChange: 0.2,
              fluxChange: 0.1,
              alignment: "track_edge",
            },
            explanation: "A possible build.",
            status: "conflict",
            reviewMessage: "Overlaps manual section.",
            acceptedSectionId: null,
          },
        ]}
      />,
    );

    expect(markup).toContain(
      "automatic phrase proposals, not saved: Build 0:02.000 to 0:07.000 (conflict)",
    );
    expect(markup).toContain('class="library-track-phrase-proposal-region"');
    expect(markup).toContain('data-status="conflict"');
    expect(markup).toContain("left:20%;width:50%");
  });

  it("renders user-authored preparation cues and loop regions over a known duration", () => {
    const markup = renderToStaticMarkup(
      <LibraryWaveformPreview
        trackTitle="Glass Lines"
        loading={false}
        peaks={[0.4, 0.8]}
        durationSeconds={10}
        beatgrid={null}
        preparationCuePoints={[{ id: 7, name: "Drop", positionMs: 5_000 }]}
        preparationLoopRegions={[
          { id: 8, name: "Build", startMs: 2_000, endMs: 4_000 },
        ]}
      />,
    );

    expect(markup).toContain(
      'aria-label="Saved waveform for Glass Lines; manual cue points: Drop at 0:05.000; manual loop regions: Build from 0:02.000 to 0:04.000"',
    );
    expect(markup).toContain(
      'class="library-track-preparation-cue-marker" aria-hidden="true" style="left:50%"',
    );
    expect(markup).toContain(
      'class="library-track-preparation-loop-region" aria-hidden="true" style="left:20%;width:20%"',
    );
  });

  it("renders unsaved cue and loop suggestions with distinct dashed markers", () => {
    const markup = renderToStaticMarkup(
      <LibraryWaveformPreview
        trackTitle="Glass Lines"
        loading={false}
        peaks={[0.4, 0.8]}
        durationSeconds={10}
        beatgrid={null}
        markerSuggestions={[
          {
            id: 21,
            candidateKey: "cue:5000",
            suggestionType: "cue",
            suggestedName: "Drop entry",
            suggestedPositionMs: 5_000,
            suggestedStartMs: null,
            suggestedEndMs: null,
            name: "Drop entry",
            positionMs: 5_000,
            startMs: null,
            endMs: null,
            durationMs: null,
            heuristicScore: 0.7,
            confidence: "strong",
            evidence: {
              transitionScore: 0.7,
              repetitionScore: null,
              transientSimilarity: null,
              spectralSimilarity: null,
              energySimilarity: null,
            },
            explanation: "Measured transition",
            alignment: "elapsed_time",
            sourceSectionId: null,
            sourcePhraseProposalId: null,
            sourceSectionKind: null,
            status: "proposed",
            reviewMessage: null,
            acceptedMarkerId: null,
          },
          {
            id: 22,
            candidateKey: "loop:2000:4000",
            suggestionType: "loop",
            suggestedName: "Repeated region",
            suggestedPositionMs: null,
            suggestedStartMs: 2_000,
            suggestedEndMs: 4_000,
            name: "Repeated region",
            positionMs: null,
            startMs: 2_000,
            endMs: 4_000,
            durationMs: 2_000,
            heuristicScore: 0.8,
            confidence: "strong",
            evidence: {
              transitionScore: null,
              repetitionScore: 0.8,
              transientSimilarity: 0.8,
              spectralSimilarity: 0.8,
              energySimilarity: 0.8,
            },
            explanation: "Repeated PCM region",
            alignment: "estimated_beat_phase",
            sourceSectionId: null,
            sourcePhraseProposalId: null,
            sourceSectionKind: null,
            status: "conflict",
            reviewMessage: "Existing marker",
            acceptedMarkerId: null,
          },
        ]}
      />,
    );

    expect(markup).toContain("automatic cue/loop suggestions, not saved");
    expect(markup).toContain(
      'class="library-track-marker-proposal-cue" data-status="proposed"',
    );
    expect(markup).toContain(
      'class="library-track-marker-proposal-loop" data-status="conflict"',
    );
    expect(markup).toContain("left:50%");
    expect(markup).toContain("left:20%;width:20%");
  });

  it("does not draw time markers when duration is unavailable", () => {
    const markup = renderToStaticMarkup(
      <LibraryWaveformPreview
        trackTitle="Unavailable duration"
        loading={false}
        peaks={null}
        durationSeconds={null}
        beatgrid={null}
        preparationCuePoints={[{ id: 1, name: "Cue", positionMs: 500 }]}
        preparationLoopRegions={[
          { id: 2, name: "Loop", startMs: 1_000, endMs: 2_000 },
        ]}
      />,
    );

    expect(markup).toContain("Cue at 0:00.500");
    expect(markup).not.toContain("library-track-preparation-cue-marker");
    expect(markup).not.toContain("library-track-preparation-loop-region");
  });
});
