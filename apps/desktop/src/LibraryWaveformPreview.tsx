import { buildBeatgridMarkers } from "./libraryBeatgrid";
import {
  buildCandidateBeatMarkers,
  type CandidateGrid,
} from "./libraryCandidateBeatgrid";
import {
  formatPhraseTime,
  MILLISECONDS_PER_SECOND,
  PHRASE_SECTION_LABELS,
  type PhraseSection,
} from "./libraryPhraseSections";
import type { PhraseProposal } from "./libraryPhraseProposals";
import type { MarkerSuggestion } from "./libraryMarkerSuggestions";
import {
  formatPreparationTime,
  type PreparationCuePoint,
  type PreparationLoopRegion,
} from "./libraryPreparationMarkers";

export type LibraryWaveformPreviewProps = {
  trackTitle: string;
  loading: boolean;
  peaks: number[] | null;
  durationSeconds: number | null;
  beatgrid: {
    bpm: number;
    firstDownbeatMs: number;
    draft: boolean;
  } | null;
  candidateGrid?: CandidateGrid | null;
  phraseSections?: PhraseSection[];
  phraseProposals?: readonly PhraseProposal[];
  markerSuggestions?: readonly MarkerSuggestion[];
  preparationCuePoints?: PreparationCuePoint[];
  preparationLoopRegions?: PreparationLoopRegion[];
};

export function LibraryWaveformPreview({
  trackTitle,
  loading,
  peaks,
  durationSeconds,
  beatgrid,
  candidateGrid = null,
  phraseSections = [],
  phraseProposals = [],
  markerSuggestions = [],
  preparationCuePoints = [],
  preparationLoopRegions = [],
}: LibraryWaveformPreviewProps) {
  const phraseMapLabel = phraseSections.length
    ? `; manual phrase sections: ${phraseSections
        .map(
          (section) =>
            `${PHRASE_SECTION_LABELS[section.kind]} ${formatPhraseTime(section.startMs)} to ${formatPhraseTime(section.endMs)}`,
        )
        .join(", ")}`
    : "";
  const preparationMarkerLabel = [
    preparationCuePoints.length
      ? `; manual cue points: ${preparationCuePoints
          .map(
            (cuePoint) =>
              `${cuePoint.name} at ${formatPreparationTime(cuePoint.positionMs)}`,
          )
          .join(", ")}`
      : "",
    preparationLoopRegions.length
      ? `; manual loop regions: ${preparationLoopRegions
          .map(
            (loopRegion) =>
              `${loopRegion.name} from ${formatPreparationTime(loopRegion.startMs)} to ${formatPreparationTime(loopRegion.endMs)}`,
          )
          .join(", ")}`
      : "",
  ].join("");
  const phraseProposalLabel = phraseProposals.length
    ? `; automatic phrase proposals, not saved: ${phraseProposals
        .map(
          (proposal) =>
            `${proposal.kind ? PHRASE_SECTION_LABELS[proposal.kind] : "unclassified"} ${formatPhraseTime(proposal.startMs)} to ${formatPhraseTime(proposal.endMs)} (${proposal.status})`,
        )
        .join(", ")}`
    : "";
  const markerSuggestionLabel = markerSuggestions.length
    ? `; automatic cue/loop suggestions, not saved: ${markerSuggestions
        .map((suggestion) =>
          suggestion.suggestionType === "cue"
            ? `${suggestion.name} at ${formatPreparationTime(suggestion.positionMs ?? 0)} (${suggestion.status})`
            : `${suggestion.name} from ${formatPreparationTime(suggestion.startMs ?? 0)} to ${formatPreparationTime(suggestion.endMs ?? 0)} (${suggestion.status})`,
        )
        .join(", ")}`
    : "";
  return (
    <div className="library-track-waveform-state">
      {loading ? (
        <span role="status">Loading saved waveform…</span>
      ) : peaks ||
        beatgrid ||
        candidateGrid ||
        phraseSections.length > 0 ||
        phraseProposals.length > 0 ||
        markerSuggestions.length > 0 ||
        preparationCuePoints.length > 0 ||
        preparationLoopRegions.length > 0 ? (
        <div
          className="library-track-waveform"
          role="img"
          aria-label={`${
            beatgrid
              ? `${beatgrid.draft ? "Draft" : "Saved"} manual 4/4 beatgrid for ${trackTitle} at ${beatgrid.bpm.toFixed(1)} BPM, with first downbeat at ${(beatgrid.firstDownbeatMs / MILLISECONDS_PER_SECOND).toFixed(3)} seconds`
              : `Saved waveform for ${trackTitle}`
          }${
            candidateGrid
              ? candidateGrid.downbeatMs === null
                ? "; automatic beat phase candidate, bar one unresolved"
                : "; automatic beat phase and estimated bar-one candidate, not saved"
              : ""
          }${phraseMapLabel}${phraseProposalLabel}${markerSuggestionLabel}${preparationMarkerLabel}`}
        >
          {peaks === null ? (
            <span
              className="library-track-waveform-empty-label"
              aria-hidden="true"
            >
              No saved waveform summary
            </span>
          ) : null}
          {durationSeconds !== null &&
          Number.isFinite(durationSeconds) &&
          durationSeconds > 0
            ? phraseSections.map((section) => {
                const left = Math.min(
                  100,
                  Math.max(
                    0,
                    (section.startMs /
                      (durationSeconds * MILLISECONDS_PER_SECOND)) *
                      100,
                  ),
                );
                const right = Math.min(
                  100,
                  Math.max(
                    0,
                    (section.endMs /
                      (durationSeconds * MILLISECONDS_PER_SECOND)) *
                      100,
                  ),
                );
                if (right <= left) return null;
                return (
                  <span
                    className="library-track-phrase-region"
                    key={`phrase-${section.id}`}
                    data-kind={section.kind}
                    aria-hidden="true"
                    style={{ left: `${left}%`, width: `${right - left}%` }}
                  />
                );
              })
            : null}
          {durationSeconds !== null &&
          Number.isFinite(durationSeconds) &&
          durationSeconds > 0
            ? phraseProposals
                .filter((proposal) => proposal.status !== "accepted")
                .map((proposal) => {
                  const left = Math.min(
                    100,
                    Math.max(
                      0,
                      (proposal.startMs /
                        (durationSeconds * MILLISECONDS_PER_SECOND)) *
                        100,
                    ),
                  );
                  const right = Math.min(
                    100,
                    Math.max(
                      0,
                      (proposal.endMs /
                        (durationSeconds * MILLISECONDS_PER_SECOND)) *
                        100,
                    ),
                  );
                  if (right <= left) return null;
                  return (
                    <span
                      className="library-track-phrase-proposal-region"
                      key={`phrase-proposal-${proposal.id}`}
                      data-status={proposal.status}
                      aria-hidden="true"
                      style={{ left: `${left}%`, width: `${right - left}%` }}
                    />
                  );
                })
            : null}
          {durationSeconds !== null &&
          Number.isFinite(durationSeconds) &&
          durationSeconds > 0
            ? markerSuggestions
                .filter((suggestion) => suggestion.status !== "accepted")
                .map((suggestion) => {
                  if (
                    suggestion.suggestionType === "cue" &&
                    suggestion.positionMs !== null
                  ) {
                    const left = Math.min(
                      100,
                      Math.max(
                        0,
                        (suggestion.positionMs /
                          (durationSeconds * MILLISECONDS_PER_SECOND)) *
                          100,
                      ),
                    );
                    return (
                      <span
                        className="library-track-marker-proposal-cue"
                        key={`marker-cue-${suggestion.id}`}
                        data-status={suggestion.status}
                        aria-hidden="true"
                        style={{ left: `${left}%` }}
                      />
                    );
                  }
                  if (
                    suggestion.suggestionType === "loop" &&
                    suggestion.startMs !== null &&
                    suggestion.endMs !== null
                  ) {
                    const left = Math.min(
                      100,
                      Math.max(
                        0,
                        (suggestion.startMs /
                          (durationSeconds * MILLISECONDS_PER_SECOND)) *
                          100,
                      ),
                    );
                    const right = Math.min(
                      100,
                      Math.max(
                        0,
                        (suggestion.endMs /
                          (durationSeconds * MILLISECONDS_PER_SECOND)) *
                          100,
                      ),
                    );
                    if (right <= left) return null;
                    return (
                      <span
                        className="library-track-marker-proposal-loop"
                        key={`marker-loop-${suggestion.id}`}
                        data-status={suggestion.status}
                        aria-hidden="true"
                        style={{ left: `${left}%`, width: `${right - left}%` }}
                      />
                    );
                  }
                  return null;
                })
            : null}
          {durationSeconds !== null &&
          Number.isFinite(durationSeconds) &&
          durationSeconds > 0
            ? preparationLoopRegions.map((loopRegion) => {
                const left = Math.min(
                  100,
                  Math.max(
                    0,
                    (loopRegion.startMs /
                      (durationSeconds * MILLISECONDS_PER_SECOND)) *
                      100,
                  ),
                );
                const right = Math.min(
                  100,
                  Math.max(
                    0,
                    (loopRegion.endMs /
                      (durationSeconds * MILLISECONDS_PER_SECOND)) *
                      100,
                  ),
                );
                if (right <= left) return null;
                return (
                  <span
                    className="library-track-preparation-loop-region"
                    key={`prep-loop-${loopRegion.id}`}
                    aria-hidden="true"
                    style={{ left: `${left}%`, width: `${right - left}%` }}
                  />
                );
              })
            : null}
          {peaks?.map((peak, index) => (
            <span
              className="library-track-waveform-peak"
              key={index}
              aria-hidden="true"
              style={{ height: `${Math.max(3, peak * 100)}%` }}
            />
          ))}
          {beatgrid && durationSeconds !== null
            ? buildBeatgridMarkers(
                durationSeconds,
                beatgrid.bpm,
                beatgrid.firstDownbeatMs,
              ).map((marker, index) => (
                <span
                  className="library-track-beatgrid-marker"
                  key={`${marker.barIndex}:${marker.beatInBar}:${index}`}
                  data-downbeat={marker.beatInBar === 0}
                  data-draft={beatgrid.draft}
                  aria-hidden="true"
                  style={{ left: `${marker.positionPercent}%` }}
                />
              ))
            : null}
          {candidateGrid && durationSeconds !== null
            ? buildCandidateBeatMarkers(durationSeconds, candidateGrid).map(
                (marker, index) => (
                  <span
                    className="library-track-beatgrid-marker library-track-candidate-beat"
                    key={"candidate-" + index}
                    data-downbeat={marker.downbeat}
                    data-draft="true"
                    aria-hidden="true"
                    style={{ left: marker.positionPercent + "%" }}
                  />
                ),
              )
            : null}
          {durationSeconds !== null &&
          Number.isFinite(durationSeconds) &&
          durationSeconds > 0
            ? preparationCuePoints.map((cuePoint) => {
                const positionPercent = Math.min(
                  100,
                  Math.max(
                    0,
                    (cuePoint.positionMs /
                      (durationSeconds * MILLISECONDS_PER_SECOND)) *
                      100,
                  ),
                );
                return (
                  <span
                    className="library-track-preparation-cue-marker"
                    key={`prep-cue-${cuePoint.id}`}
                    aria-hidden="true"
                    style={{ left: `${positionPercent}%` }}
                  />
                );
              })
            : null}
        </div>
      ) : (
        <span>No saved waveform · analyze this PCM WAV to create one</span>
      )}
    </div>
  );
}
