import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import { applyTrackActionResultIfSelected } from "./libraryTrackAction";
import {
  formatPreparationTime,
  preparationTimeToMilliseconds,
  type PreparationCuePoint,
  type PreparationLoopRegion,
} from "./libraryPreparationMarkers";
import {
  markerAlignmentLabel,
  markerDraftError,
  validateMarkerPreparation,
  type MarkerAcceptance,
  type MarkerAnalysis,
  type MarkerAnalysisProgress,
  type MarkerSuggestion,
} from "./libraryMarkerSuggestions";

type Draft = { name: string; position: string; start: string; end: string };

function errorMessage(cause: unknown) {
  return cause instanceof Error ? cause.message : String(cause);
}

function suggestionDraft(suggestion: MarkerSuggestion): Draft {
  return {
    name: suggestion.name,
    position:
      suggestion.positionMs === null
        ? ""
        : (suggestion.positionMs / 1_000).toFixed(3),
    start:
      suggestion.startMs === null
        ? ""
        : (suggestion.startMs / 1_000).toFixed(3),
    end: suggestion.endMs === null ? "" : (suggestion.endMs / 1_000).toFixed(3),
  };
}

export function AutomaticMarkerControls({
  trackId,
  durationSeconds,
  available,
  cuePoints,
  loopRegions,
  markerAnalysisRefreshToken,
  onSuggestions,
  onAccepted,
}: {
  trackId: string;
  durationSeconds: number | null;
  available: boolean;
  cuePoints: readonly PreparationCuePoint[];
  loopRegions: readonly PreparationLoopRegion[];
  markerAnalysisRefreshToken: number;
  onSuggestions: (trackId: string, analysis: MarkerAnalysis | null) => void;
  onAccepted: (trackId: string, acceptance: MarkerAcceptance) => void;
}) {
  const [analysis, setAnalysis] = useState<MarkerAnalysis | null>(null);
  const [drafts, setDrafts] = useState<Record<number, Draft>>({});
  const [progress, setProgress] = useState<MarkerAnalysisProgress | null>(null);
  const [loading, setLoading] = useState(true);
  const [starting, setStarting] = useState(false);
  const [analyzing, setAnalyzing] = useState(false);
  const [busySuggestionId, setBusySuggestionId] = useState<number | null>(null);
  const [error, setError] = useState("");
  const alive = useRef(false);
  const running = useRef(false);
  const revision = useRef(0);
  const runGeneration = useRef(0);
  const finishedRun = useRef(false);
  const previousMarkerAnalysisRefreshToken = useRef(markerAnalysisRefreshToken);

  const applyAnalysis = useCallback(
    (next: MarkerAnalysis | null) => {
      setAnalysis(next);
      const nextDrafts: Record<number, Draft> = {};
      for (const suggestion of next?.suggestions ?? [])
        nextDrafts[suggestion.id] = suggestionDraft(suggestion);
      setDrafts(nextDrafts);
      onSuggestions(trackId, next);
    },
    [onSuggestions, trackId],
  );

  const load = useCallback(async () => {
    const request = ++revision.current;
    setLoading(true);
    try {
      await applyTrackActionResultIfSelected(
        trackId,
        () => (alive.current ? trackId : null),
        () => invoke<unknown>("library_marker_preparation", { trackId }),
        (payload) => {
          if (request !== revision.current) return;
          applyAnalysis(validateMarkerPreparation(payload).analysis);
        },
      );
    } finally {
      if (alive.current && request === revision.current) setLoading(false);
    }
  }, [applyAnalysis, trackId]);

  const complete = useCallback(
    (payload: MarkerAnalysisProgress) => {
      if (!alive.current || payload.trackId !== trackId) return;
      setProgress(payload);
      if (payload.state === "preparing" || payload.state === "analyzing") {
        running.current = true;
        setStarting(false);
        setAnalyzing(true);
        return;
      }
      if (
        !["complete", "cancelled", "failed"].includes(payload.state) ||
        finishedRun.current
      )
        return;
      finishedRun.current = true;
      running.current = false;
      setAnalyzing(false);
      if (payload.state === "failed") setError(payload.message);
      else if (payload.state === "cancelled")
        setError(
          "Cue and loop analysis was cancelled. No partial suggestions were saved.",
        );
      else {
        setError("");
        void load().catch((cause: unknown) => {
          if (alive.current) setError(errorMessage(cause));
        });
      }
    },
    [load, trackId],
  );

  useEffect(() => {
    alive.current = true;
    let active = true;
    let unsubscribe: (() => void) | undefined;
    void listen<MarkerAnalysisProgress>(
      "library-marker-progress",
      ({ payload }) => {
        if (active) complete(payload);
      },
    )
      .then((stop) => {
        if (active) unsubscribe = stop;
        else stop();
      })
      .catch(() => undefined);
    void load().catch((cause: unknown) => {
      if (alive.current) setError(errorMessage(cause));
    });
    const statusGeneration = runGeneration.current;
    void invoke<MarkerAnalysisProgress | null>(
      "library_marker_analysis_status",
      { trackId },
    )
      .then((saved) => {
        if (saved && active && statusGeneration === runGeneration.current)
          complete(saved);
      })
      .catch(() => undefined);
    return () => {
      active = false;
      alive.current = false;
      revision.current++;
      unsubscribe?.();
      if (running.current)
        void invoke("library_cancel_marker_analysis", { trackId }).catch(
          () => undefined,
        );
    };
  }, [complete, load, trackId]);

  useEffect(() => {
    if (
      previousMarkerAnalysisRefreshToken.current === markerAnalysisRefreshToken
    )
      return;
    previousMarkerAnalysisRefreshToken.current = markerAnalysisRefreshToken;
    void load().catch((cause: unknown) => {
      if (alive.current) setError(errorMessage(cause));
    });
  }, [load, markerAnalysisRefreshToken]);

  useEffect(() => {
    if (!analyzing) return;
    const timer = window.setInterval(() => {
      void invoke<MarkerAnalysisProgress | null>(
        "library_marker_analysis_status",
        { trackId },
      )
        .then((saved) => {
          if (saved) complete(saved);
        })
        .catch((cause: unknown) => {
          if (alive.current) setError(errorMessage(cause));
        });
    }, 500);
    return () => window.clearInterval(timer);
  }, [analyzing, complete, trackId]);

  async function startAnalysis() {
    setError("");
    setProgress({
      trackId,
      state: "preparing",
      processedFrames: 0,
      totalFrames: null,
      message: "Checking the selected library file",
    });
    setStarting(true);
    running.current = true;
    runGeneration.current++;
    finishedRun.current = false;
    try {
      await invoke("library_start_marker_analysis", { trackId });
      if (!alive.current) {
        await invoke("library_cancel_marker_analysis", { trackId }).catch(
          () => false,
        );
        return;
      }
      if (!finishedRun.current) setAnalyzing(true);
    } catch (cause) {
      running.current = false;
      setAnalyzing(false);
      if (alive.current) setError(errorMessage(cause));
    } finally {
      if (alive.current) setStarting(false);
    }
  }

  async function cancelAnalysis() {
    try {
      const cancelled = await invoke<boolean>(
        "library_cancel_marker_analysis",
        { trackId },
      );
      if (!cancelled && alive.current)
        setError(
          "There is no active cue/loop analysis for this track to cancel.",
        );
    } catch (cause) {
      if (alive.current) setError(errorMessage(cause));
    }
  }

  function updateDraft(
    suggestion: MarkerSuggestion,
    field: keyof Draft,
    value: string,
  ) {
    setDrafts((current) => ({
      ...current,
      [suggestion.id]: {
        ...(current[suggestion.id] ?? suggestionDraft(suggestion)),
        [field]: value,
      },
    }));
  }

  function savedTimes(suggestion: MarkerSuggestion, draft: Draft) {
    if (suggestion.suggestionType === "cue") {
      const positionMs = preparationTimeToMilliseconds(
        draft.position,
        durationSeconds,
      );
      return {
        positionMs,
        startMs: null,
        endMs: null,
        valid: positionMs !== null,
      };
    }
    const startMs = preparationTimeToMilliseconds(draft.start, durationSeconds);
    const endMs = preparationTimeToMilliseconds(draft.end, durationSeconds);
    return {
      positionMs: null,
      startMs,
      endMs,
      valid: startMs !== null && endMs !== null && startMs < endMs,
    };
  }

  async function saveEdits(suggestion: MarkerSuggestion) {
    const draft = drafts[suggestion.id] ?? suggestionDraft(suggestion);
    const time = savedTimes(suggestion, draft);
    const validation = markerDraftError(
      suggestion.suggestionType,
      draft.name,
      draft.position,
      draft.start,
      draft.end,
      durationSeconds,
      cuePoints,
      loopRegions,
    );
    if (validation || !time.valid) {
      setError(
        validation ??
          "Enter valid cue or loop times within the track duration.",
      );
      return;
    }
    setBusySuggestionId(suggestion.id);
    setError("");
    try {
      await applyTrackActionResultIfSelected(
        trackId,
        () => (alive.current ? trackId : null),
        () =>
          invoke<MarkerSuggestion>("library_edit_marker_suggestion", {
            trackId,
            suggestionId: suggestion.id,
            name: draft.name.trim(),
            positionMs: time.positionMs,
            startMs: time.startMs,
            endMs: time.endMs,
          }),
        (updated) =>
          applyAnalysis(
            analysis
              ? {
                  ...analysis,
                  suggestions: analysis.suggestions.map((entry) =>
                    entry.id === updated.id ? updated : entry,
                  ),
                }
              : null,
          ),
      );
    } catch (cause) {
      if (alive.current) setError(errorMessage(cause));
    } finally {
      if (alive.current) setBusySuggestionId(null);
    }
  }

  async function rejectSuggestion(suggestion: MarkerSuggestion) {
    setBusySuggestionId(suggestion.id);
    setError("");
    try {
      await applyTrackActionResultIfSelected(
        trackId,
        () => (alive.current ? trackId : null),
        () =>
          invoke<MarkerSuggestion>("library_reject_marker_suggestion", {
            trackId,
            suggestionId: suggestion.id,
          }),
        (updated) =>
          applyAnalysis(
            analysis
              ? {
                  ...analysis,
                  suggestions: analysis.suggestions.map((entry) =>
                    entry.id === updated.id ? updated : entry,
                  ),
                }
              : null,
          ),
      );
    } catch (cause) {
      if (alive.current) setError(errorMessage(cause));
    } finally {
      if (alive.current) setBusySuggestionId(null);
    }
  }

  async function acceptSuggestion(suggestion: MarkerSuggestion) {
    setBusySuggestionId(suggestion.id);
    setError("");
    try {
      await applyTrackActionResultIfSelected(
        trackId,
        () => (alive.current ? trackId : null),
        () =>
          invoke<MarkerAcceptance>("library_accept_marker_suggestion", {
            trackId,
            suggestionId: suggestion.id,
          }),
        (acceptance) => {
          applyAnalysis(
            analysis
              ? {
                  ...analysis,
                  suggestions: analysis.suggestions.map((entry) =>
                    entry.id === acceptance.suggestion.id
                      ? acceptance.suggestion
                      : entry,
                  ),
                }
              : null,
          );
          onAccepted(trackId, acceptance);
        },
      );
    } catch (cause) {
      if (alive.current) {
        setError(errorMessage(cause));
        void load().catch(() => undefined);
      }
    } finally {
      if (alive.current) setBusySuggestionId(null);
    }
  }

  const suggestions = analysis?.suggestions ?? [];
  const reviewable = suggestions.filter(
    (suggestion) =>
      suggestion.status === "proposed" || suggestion.status === "conflict",
  ).length;
  return (
    <section
      className="library-marker-suggestion-panel"
      aria-label="Automatic cue and loop suggestions"
    >
      <div className="library-analysis-heading">
        <p className="library-eyebrow">
          CUE &amp; LOOP · AUTOMATIC SUGGESTIONS
        </p>
        {analysis && <span>{reviewable} to review</span>}
      </div>
      <p>
        PCM transitions suggest cue points; repeated adjacent audio suggests
        loop regions. Suggestions are review-only until you accept them into the
        saved preparation list.
      </p>
      <div className="library-analysis-actions">
        <button
          type="button"
          className="library-button secondary compact"
          disabled={
            !available ||
            loading ||
            starting ||
            analyzing ||
            busySuggestionId !== null
          }
          onClick={() => void startAnalysis()}
        >
          Analyze cues &amp; loops
        </button>
        {analyzing && (
          <button
            type="button"
            className="library-button secondary compact"
            onClick={() => void cancelAnalysis()}
          >
            Cancel analysis
          </button>
        )}
      </div>
      {!available && (
        <p role="status">
          Cue and loop analysis requires an available, supported local integer
          PCM WAV track.
        </p>
      )}
      {loading && <p role="status">Loading saved cue and loop suggestions…</p>}
      {progress &&
        (starting ||
          analyzing ||
          ["complete", "cancelled", "failed"].includes(progress.state)) && (
          <p role="status" aria-live="polite">
            {progress.message}
          </p>
        )}
      {progress?.totalFrames !== null &&
        progress?.totalFrames !== undefined &&
        progress.totalFrames > 0 && (
          <progress
            aria-label="Cue and loop analysis progress"
            max={progress.totalFrames}
            value={Math.min(progress.processedFrames, progress.totalFrames)}
          />
        )}
      {error && <p role="alert">{error}</p>}
      {analysis?.stale && (
        <p role="status">
          Saved suggestions are stale because the source file or analyzer
          version changed. Analyze again before reviewing them.
        </p>
      )}
      {!loading && !analysis && !error && (
        <p role="status">
          No automatic cue or loop analysis is saved for this track.
        </p>
      )}
      {!loading && analysis && suggestions.length === 0 && !analysis.stale && (
        <p role="status">
          No transitions or repeated regions met the heuristic thresholds. SAYT
          did not create guessed markers.
        </p>
      )}
      {suggestions.length > 0 && (
        <ol className="library-marker-suggestion-list">
          {suggestions.map((suggestion) => {
            const draft = drafts[suggestion.id] ?? suggestionDraft(suggestion);
            const time = savedTimes(suggestion, draft);
            const isEditable =
              !analysis?.stale &&
              (suggestion.status === "proposed" ||
                suggestion.status === "conflict");
            const isDraftSaved =
              draft.name === suggestion.name &&
              time.valid &&
              time.positionMs === suggestion.positionMs &&
              time.startMs === suggestion.startMs &&
              time.endMs === suggestion.endMs;
            const markerTime =
              suggestion.suggestionType === "cue"
                ? `at ${formatPreparationTime(suggestion.positionMs ?? 0)}`
                : `${formatPreparationTime(suggestion.startMs ?? 0)}–${formatPreparationTime(suggestion.endMs ?? 0)} · ${((suggestion.durationMs ?? 0) / 1_000).toFixed(2)} s`;
            return (
              <li
                className="library-marker-suggestion-card"
                data-status={suggestion.status}
                data-type={suggestion.suggestionType}
                key={suggestion.id}
              >
                <div className="library-marker-suggestion-heading">
                  <strong>
                    {suggestion.suggestionType === "cue"
                      ? "Cue point"
                      : "Loop region"}{" "}
                    · {markerTime}
                  </strong>
                  <span>{suggestion.status}</span>
                </div>
                <p>{suggestion.explanation}</p>
                <p className="library-marker-evidence">
                  Heuristic score {(suggestion.heuristicScore * 100).toFixed(0)}{" "}
                  / 100 · {suggestion.confidence} ·{" "}
                  {markerAlignmentLabel(suggestion.alignment)}
                </p>
                <small>
                  {suggestion.evidence.transitionScore !== null
                    ? `PCM transition score ${(suggestion.evidence.transitionScore * 100).toFixed(0)}%.`
                    : `Repeated region: transient ${(100 * (suggestion.evidence.transientSimilarity ?? 0)).toFixed(0)}%, spectral ${(100 * (suggestion.evidence.spectralSimilarity ?? 0)).toFixed(0)}%, energy ${(100 * (suggestion.evidence.energySimilarity ?? 0)).toFixed(0)}% similarity.`}{" "}
                  Scores are heuristics, not probabilities.
                </small>
                {suggestion.reviewMessage && (
                  <p role="status">{suggestion.reviewMessage}</p>
                )}
                {suggestion.status === "accepted" && (
                  <p role="status">
                    Accepted into saved preparation markers
                    {suggestion.acceptedMarkerId
                      ? ` · #${suggestion.acceptedMarkerId}`
                      : ""}
                    .
                  </p>
                )}
                {isEditable && (
                  <div className="library-marker-suggestion-editor">
                    <label>
                      Name
                      <input
                        maxLength={32}
                        value={draft.name}
                        disabled={busySuggestionId !== null}
                        onChange={(event) =>
                          updateDraft(suggestion, "name", event.target.value)
                        }
                      />
                    </label>
                    {suggestion.suggestionType === "cue" ? (
                      <label>
                        Time (seconds)
                        <input
                          type="number"
                          min={0}
                          max={durationSeconds ?? undefined}
                          step={0.001}
                          value={draft.position}
                          disabled={busySuggestionId !== null}
                          onChange={(event) =>
                            updateDraft(
                              suggestion,
                              "position",
                              event.target.value,
                            )
                          }
                        />
                      </label>
                    ) : (
                      <>
                        <label>
                          Start (seconds)
                          <input
                            type="number"
                            min={0}
                            max={durationSeconds ?? undefined}
                            step={0.001}
                            value={draft.start}
                            disabled={busySuggestionId !== null}
                            onChange={(event) =>
                              updateDraft(
                                suggestion,
                                "start",
                                event.target.value,
                              )
                            }
                          />
                        </label>
                        <label>
                          End (seconds)
                          <input
                            type="number"
                            min={0}
                            max={durationSeconds ?? undefined}
                            step={0.001}
                            value={draft.end}
                            disabled={busySuggestionId !== null}
                            onChange={(event) =>
                              updateDraft(suggestion, "end", event.target.value)
                            }
                          />
                        </label>
                      </>
                    )}
                    <div className="library-analysis-actions">
                      <button
                        type="button"
                        className="library-button secondary compact"
                        disabled={busySuggestionId !== null || isDraftSaved}
                        onClick={() => void saveEdits(suggestion)}
                      >
                        Save edits
                      </button>
                      <button
                        type="button"
                        className="library-button primary compact"
                        disabled={
                          busySuggestionId !== null ||
                          !isDraftSaved ||
                          !time.valid
                        }
                        onClick={() => void acceptSuggestion(suggestion)}
                      >
                        Accept into preparation
                      </button>
                      <button
                        type="button"
                        className="library-button secondary compact"
                        disabled={busySuggestionId !== null}
                        onClick={() => void rejectSuggestion(suggestion)}
                      >
                        Reject
                      </button>
                    </div>
                    {!isDraftSaved && (
                      <small>
                        Save the edited name or times before accepting this
                        suggestion.
                      </small>
                    )}
                  </div>
                )}
              </li>
            );
          })}
        </ol>
      )}
      <small>
        Suggestions use the shared local PCM analysis pass and do not change a
        deck, playback position, or live loop. Audition every proposed boundary
        before DJ use.
      </small>
    </section>
  );
}
