import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import { applyTrackActionResultIfSelected } from "./libraryTrackAction";

type MusicalKey = { tonic: number; mode: "major" | "minor" };
type KeyEstimate = {
  candidate: MusicalKey | null;
  confident: boolean;
  score: number;
  analyzedWindows: number;
  alternatives: { key: MusicalKey; correlation: number }[];
  reason: string;
};
type KeyPreparation = {
  analysis: {
    algorithmVersion: string;
    stale: boolean;
    estimate: KeyEstimate | null;
  } | null;
  correction: MusicalKey | null;
};
type Progress = {
  trackId: string;
  message: string;
  processedFrames: number;
  totalFrames: number | null;
};

const PITCHES = [
  "C",
  "C♯ / D♭",
  "D",
  "D♯ / E♭",
  "E",
  "F",
  "F♯ / G♭",
  "G",
  "G♯ / A♭",
  "A",
  "A♯ / B♭",
  "B",
];
const KEYS: MusicalKey[] = PITCHES.flatMap((_, tonic) =>
  (["major", "minor"] as const).map((mode) => ({ tonic, mode })),
);
const valueOf = (key: MusicalKey | null) =>
  key ? `${key.tonic}:${key.mode}` : "";
const labelOf = (key: MusicalKey) => `${PITCHES[key.tonic]} ${key.mode}`;
const message = (cause: unknown) =>
  cause instanceof Error ? cause.message : String(cause);

export function AutomaticKeyControls({
  trackId,
  available,
  metadataKey,
}: {
  trackId: string;
  available: boolean;
  metadataKey: string | null;
}) {
  const [preparation, setPreparation] = useState<KeyPreparation | null>(null);
  const [draft, setDraft] = useState("");
  const [busy, setBusy] = useState(false);
  const [analyzing, setAnalyzing] = useState(false);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [error, setError] = useState("");
  const alive = useRef(false);
  const running = useRef(false);
  const revision = useRef(0);

  const load = useCallback(async () => {
    const request = ++revision.current;
    await applyTrackActionResultIfSelected(
      trackId,
      () => (alive.current ? trackId : null),
      () => invoke<KeyPreparation>("library_key_preparation", { trackId }),
      (saved) => {
        if (request !== revision.current) return;
        setPreparation(saved);
        setDraft(valueOf(saved.correction));
      },
    );
  }, [trackId]);

  useEffect(() => {
    alive.current = true;
    let active = true;
    let unsubscribe: (() => void) | undefined;
    void listen<Progress>("library-key-progress", ({ payload }) => {
      if (active && running.current && payload.trackId === trackId)
        setProgress(payload);
    })
      .then((stop) => {
        if (active) unsubscribe = stop;
        else stop();
      })
      .catch(() => undefined);
    void load().catch((cause: unknown) => {
      if (alive.current) setError(message(cause));
    });
    return () => {
      active = false;
      alive.current = false;
      revision.current++;
      unsubscribe?.();
      if (running.current)
        void invoke("library_cancel_key_analysis", { trackId }).catch(
          () => undefined,
        );
    };
  }, [trackId, load]);

  async function analyze() {
    setError("");
    setBusy(true);
    setAnalyzing(true);
    running.current = true;
    setProgress({
      trackId,
      message: "Checking the selected file",
      processedFrames: 0,
      totalFrames: null,
    });
    try {
      const completed = await invoke<boolean>("library_analyze_key", {
        trackId,
      });
      if (alive.current && completed) await load();
      if (alive.current && !completed) setError("Key analysis cancelled.");
    } catch (cause) {
      if (alive.current) setError(message(cause));
    } finally {
      running.current = false;
      if (alive.current) {
        setBusy(false);
        setAnalyzing(false);
        setProgress(null);
      }
    }
  }

  async function save(clear: boolean) {
    const key = clear ? null : KEYS.find((entry) => valueOf(entry) === draft);
    if (key === undefined) return;
    setBusy(true);
    setError("");
    try {
      await invoke("library_set_key_correction", { trackId, key });
      if (alive.current) await load();
    } catch (cause) {
      if (alive.current) setError(message(cause));
    } finally {
      if (alive.current) setBusy(false);
    }
  }

  async function retry() {
    setError("");
    setBusy(true);
    try {
      await load();
    } catch (cause) {
      if (alive.current) setError(message(cause));
    } finally {
      if (alive.current) setBusy(false);
    }
  }

  const estimate = preparation?.analysis?.estimate;
  return (
    <fieldset
      className="library-beatgrid-controls"
      aria-label="Musical key analysis"
    >
      <legend>MUSICAL KEY</legend>
      <p>
        Estimate pitch classes from the local WAV or MP3, then review the key
        before saving a correction.
      </p>
      <p>File metadata key · {metadataKey || "Not tagged"}</p>
      <div className="library-analysis-actions">
        <button
          type="button"
          className="library-button secondary compact"
          disabled={!available || busy || !preparation}
          onClick={() => void analyze()}
        >
          Analyze key
        </button>
        {analyzing && (
          <button
            type="button"
            className="library-button secondary compact"
            onClick={() =>
              void invoke("library_cancel_key_analysis", { trackId }).catch(
                (cause: unknown) => setError(message(cause)),
              )
            }
          >
            Cancel analysis
          </button>
        )}
      </div>
      {progress && <p role="status">{progress.message}</p>}
      {progress?.totalFrames != null && progress.totalFrames > 0 && (
        <progress
          aria-label="Key analysis progress"
          max={progress.totalFrames}
          value={Math.min(progress.processedFrames, progress.totalFrames)}
        />
      )}
      {error && <p role="alert">{error}</p>}
      {!preparation && error && (
        <button
          type="button"
          className="library-button secondary compact"
          disabled={busy}
          onClick={() => void retry()}
        >
          Retry key preparation
        </button>
      )}
      {!preparation && !error && <p role="status">Loading key preparation…</p>}
      {preparation?.analysis?.stale && (
        <p role="status">Saved analysis is stale. Analyze again.</p>
      )}
      {estimate && (
        <>
          <p role="status">
            {estimate.candidate
              ? `${estimate.confident ? "Estimated" : "Uncertain candidate"} · ${labelOf(estimate.candidate)}`
              : "No key candidate"}
          </p>
          <small>
            {estimate.reason} · heuristic score{" "}
            {(estimate.score * 100).toFixed(0)} / 100
            {" · "}
            {estimate.analyzedWindows} tonal windows ·{" "}
            {preparation?.analysis?.algorithmVersion}
          </small>
          {estimate.alternatives.length > 0 && (
            <p>
              Other matches ·{" "}
              {estimate.alternatives
                .map(
                  (entry) =>
                    `${labelOf(entry.key)} (${entry.correlation.toFixed(2)})`,
                )
                .join(", ")}
            </p>
          )}
          {estimate.candidate && (
            <button
              type="button"
              className="library-button secondary compact"
              disabled={busy}
              onClick={() => setDraft(valueOf(estimate.candidate))}
            >
              Review candidate
            </button>
          )}
        </>
      )}
      <label className="library-beatgrid-offset">
        Manual key
        <select
          value={draft}
          disabled={busy || !preparation}
          onChange={(event) => setDraft(event.target.value)}
        >
          <option value="">Choose a key</option>
          {KEYS.map((key) => (
            <option key={valueOf(key)} value={valueOf(key)}>
              {labelOf(key)}
            </option>
          ))}
        </select>
      </label>
      <div className="library-analysis-actions">
        <button
          type="button"
          className="library-button secondary compact"
          disabled={busy || !draft}
          onClick={() => void save(false)}
        >
          Save key correction
        </button>
        <button
          type="button"
          className="library-button secondary compact"
          disabled={busy || !preparation?.correction}
          onClick={() => void save(true)}
        >
          Clear correction
        </button>
      </div>
      {preparation?.correction && (
        <small>Saved correction · {labelOf(preparation.correction)}</small>
      )}
    </fieldset>
  );
}
