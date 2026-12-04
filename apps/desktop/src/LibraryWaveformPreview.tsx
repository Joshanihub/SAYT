import { buildBeatgridMarkers } from "./libraryBeatgrid";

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
};

export function LibraryWaveformPreview({
  trackTitle,
  loading,
  peaks,
  durationSeconds,
  beatgrid,
}: LibraryWaveformPreviewProps) {
  return (
    <div className="library-track-waveform-state">
      {loading ? (
        <span role="status">Loading saved waveform…</span>
      ) : peaks || beatgrid ? (
        <div
          className="library-track-waveform"
          role="img"
          aria-label={
            beatgrid
              ? `${beatgrid.draft ? "Draft" : "Saved"} manual 4/4 beatgrid for ${trackTitle} at ${beatgrid.bpm.toFixed(1)} BPM, with first downbeat at ${(beatgrid.firstDownbeatMs / 1_000).toFixed(3)} seconds`
              : `Saved waveform for ${trackTitle}`
          }
        >
          {peaks === null ? (
            <span
              className="library-track-waveform-empty-label"
              aria-hidden="true"
            >
              No saved waveform summary
            </span>
          ) : null}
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
