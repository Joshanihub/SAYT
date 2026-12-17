import { buildBeatgridMarkers } from "./libraryBeatgrid";
import {
  formatPhraseTime,
  MILLISECONDS_PER_SECOND,
  PHRASE_SECTION_LABELS,
  type PhraseSection,
} from "./libraryPhraseSections";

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
  phraseSections?: PhraseSection[];
};

export function LibraryWaveformPreview({
  trackTitle,
  loading,
  peaks,
  durationSeconds,
  beatgrid,
  phraseSections = [],
}: LibraryWaveformPreviewProps) {
  const phraseMapLabel = phraseSections.length
    ? `; manual phrase sections: ${phraseSections
        .map(
          (section) =>
            `${PHRASE_SECTION_LABELS[section.kind]} ${formatPhraseTime(section.startMs)} to ${formatPhraseTime(section.endMs)}`,
        )
        .join(", ")}`
    : "";
  return (
    <div className="library-track-waveform-state">
      {loading ? (
        <span role="status">Loading saved waveform…</span>
      ) : peaks || beatgrid || phraseSections.length > 0 ? (
        <div
          className="library-track-waveform"
          role="img"
          aria-label={`${
            beatgrid
              ? `${beatgrid.draft ? "Draft" : "Saved"} manual 4/4 beatgrid for ${trackTitle} at ${beatgrid.bpm.toFixed(1)} BPM, with first downbeat at ${(beatgrid.firstDownbeatMs / MILLISECONDS_PER_SECOND).toFixed(3)} seconds`
              : `Saved waveform for ${trackTitle}`
          }${phraseMapLabel}`}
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
        </div>
      ) : (
        <span>No saved waveform · analyze this PCM WAV to create one</span>
      )}
    </div>
  );
}
