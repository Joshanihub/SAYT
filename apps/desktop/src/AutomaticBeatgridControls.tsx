import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import {
  tempoRelationship,
  type CandidateGrid,
} from "./libraryCandidateBeatgrid";

type Estimate = {
  candidateBpm: number | null;
  intervalMs: number | null;
  phaseMs: number | null;
  downbeatMs: number | null;
  downbeatEvidence: {
    score: number;
    assessedBars: number;
    agreeingBars: number;
    reason: string;
  } | null;
  confidence: number;
  classification: string;
  alternatives: { bpm: number; score: number }[];
  status: string;
  reason: string;
};
type Record = {
  trackId: string;
  sourceSha256: string;
  algorithmVersion: string;
  analyzedAt: number;
  estimate: Estimate;
};
type Progress = {
  trackId: string;
  state: string;
  processedFrames: number;
  totalFrames: number | null;
  message: string;
};

type Props = {
  trackId: string;
  durationSeconds: number | null;
  effectiveBpm: number | null;
  hasCorrection: boolean;
  savedDownbeatMs: number | null;
  available: boolean;
  onPreview: (trackId: string, grid: CandidateGrid | null) => void;
  onChanged: (trackId: string, downbeatMs?: number) => void;
};

const running = (progress: Progress | null) =>
  progress?.state === "preparing" || progress?.state === "analyzing";
const message = (cause: unknown) =>
  cause instanceof Error ? cause.message : String(cause);

export function AutomaticBeatgridControls(props: Props) {
  const {
    trackId,
    durationSeconds,
    effectiveBpm,
    hasCorrection,
    savedDownbeatMs,
    available,
    onPreview,
    onChanged,
  } = props;
  const [record, setRecord] = useState<Record | null>(null);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [position, setPosition] = useState("");
  const alive = useRef(false);
  const request = useRef(0);
  const startedHere = useRef(false);
  const loadedAt = useRef<number | null>(null);

  const load = useCallback(async () => {
    const revision = ++request.current;
    try {
      const saved = await invoke<Record | null>("library_beatgrid_result", {
        trackId,
      });
      if (!alive.current || revision !== request.current) return;
      setRecord(saved);
      if ((saved?.analyzedAt ?? null) !== loadedAt.current) {
        loadedAt.current = saved?.analyzedAt ?? null;
        setPosition(
          saved?.estimate.downbeatMs == null
            ? ""
            : (saved.estimate.downbeatMs / 1000).toFixed(3),
        );
      }
    } catch (cause) {
      if (alive.current && revision === request.current) {
        setRecord(null);
        loadedAt.current = null;
        setError(message(cause));
      }
    } finally {
      if (alive.current && revision === request.current) setLoading(false);
    }
  }, [trackId]);

  useEffect(() => {
    alive.current = true;
    let active = true;
    let unsubscribe: (() => void) | undefined;
    const acceptProgress = (next: Progress) => {
      if (!active || next.trackId !== trackId) return;
      setProgress(next);
      if (!running(next)) {
        startedHere.current = false;
        if (next.state === "failed") setError(next.message);
        if (next.state === "candidate" || next.state === "uncertain") {
          void load();
          onChanged(trackId);
        }
      }
    };
    void listen<Progress>("library-beatgrid-progress", (event) =>
      acceptProgress(event.payload),
    )
      .then(async (stop) => {
        if (!active) {
          stop();
          return;
        }
        unsubscribe = stop;
        const current = await invoke<Progress | null>(
          "library_beatgrid_status",
          { trackId },
        );
        if (!active) return;
        if (current) acceptProgress(current);
        else void load();
      })
      .catch((cause: unknown) => {
        if (active) {
          setError(message(cause));
          void load();
        }
      });
    return () => {
      active = false;
      alive.current = false;
      request.current++;
      unsubscribe?.();
      if (startedHere.current) {
        void invoke("library_cancel_beatgrid_analysis", { trackId }).catch(
          () => undefined,
        );
        startedHere.current = false;
      }
    };
  }, [trackId, load, onChanged]);

  useEffect(() => {
    if (!running(progress)) return;
    let active = true;
    const timer = window.setInterval(() => {
      void invoke<Progress | null>("library_beatgrid_status", { trackId })
        .then((current) => {
          if (!active) return;
          if (current) setProgress(current);
          else {
            startedHere.current = false;
            setProgress(null);
            void load();
            onChanged(trackId);
          }
        })
        .catch((cause: unknown) => {
          if (active) setError(message(cause));
        });
    }, 1500);
    return () => {
      active = false;
      window.clearInterval(timer);
    };
  }, [progress, trackId, load, onChanged]);

  const isRunning = running(progress);
  useEffect(() => {
    if (isRunning) return;
    const recheck = () => {
      void load();
    };
    window.addEventListener("focus", recheck);
    return () => window.removeEventListener("focus", recheck);
  }, [isRunning, load]);

  const estimate = record?.estimate;
  useEffect(() => {
    const grid =
      !isRunning &&
      estimate?.candidateBpm != null &&
      estimate.phaseMs != null &&
      estimate.status !== "stale"
        ? {
            bpm: estimate.candidateBpm,
            phaseMs: estimate.phaseMs,
            downbeatMs: estimate.downbeatMs,
          }
        : null;
    onPreview(trackId, grid);
    return () => onPreview(trackId, null);
  }, [estimate, isRunning, onPreview, trackId]);

  async function start() {
    setError("");
    setBusy(true);
    setLoading(false);
    request.current++;
    setProgress({
      trackId,
      state: "preparing",
      processedFrames: 0,
      totalFrames: null,
      message: "Starting analysis",
    });
    startedHere.current = true;
    try {
      await invoke("library_start_beatgrid_analysis", { trackId });
      if (!alive.current)
        void invoke("library_cancel_beatgrid_analysis", { trackId }).catch(
          () => undefined,
        );
    } catch (cause) {
      startedHere.current = false;
      if (alive.current) {
        setError(message(cause));
        setProgress(null);
      }
    } finally {
      if (alive.current) setBusy(false);
    }
  }

  async function action(command: string, extra: { positionMs?: number } = {}) {
    setBusy(true);
    setError("");
    try {
      await invoke(command, { trackId, ...extra });
      if (!alive.current) return;
      if (command === "library_clear_beatgrid_candidate") {
        request.current++;
        loadedAt.current = null;
        setRecord(null);
        setProgress(null);
        setPosition("");
      } else {
        onChanged(trackId, extra.positionMs);
      }
    } catch (cause) {
      if (alive.current) setError(message(cause));
    } finally {
      if (alive.current) setBusy(false);
    }
  }

  const seconds = Number(position);
  const positionMs = Math.round(seconds * 1000);
  const validPosition =
    position.trim() !== "" &&
    Number.isFinite(seconds) &&
    seconds >= 0 &&
    Number.isSafeInteger(positionMs) &&
    durationSeconds !== null &&
    seconds < durationSeconds;
  const matchingTempo =
    estimate?.candidateBpm != null &&
    effectiveBpm !== null &&
    Math.abs(estimate.candidateBpm - effectiveBpm) < 0.05;

  return (
    <fieldset
      className="library-beatgrid-controls"
      aria-label="Automatic beatgrid analysis"
    >
      <legend>AUTOMATIC BEATGRID</legend>
      <p>
        Analyze rhythmic timing from the local WAV or MP3. Results remain
        separate from manual settings.
      </p>
      <div className="library-analysis-actions">
        <button
          type="button"
          className="library-button secondary compact"
          disabled={!available || busy || running(progress)}
          onClick={() => void start()}
        >
          Analyze beatgrid
        </button>
        {running(progress) && (
          <button
            type="button"
            className="library-button secondary compact"
            onClick={() =>
              void invoke("library_cancel_beatgrid_analysis", {
                trackId,
              }).catch((cause: unknown) => setError(message(cause)))
            }
          >
            Cancel analysis
          </button>
        )}
      </div>
      {loading && <p role="status">Checking saved candidate…</p>}
      {progress && <p role="status">{progress.message}</p>}
      {running(progress) &&
        progress?.totalFrames != null &&
        progress.totalFrames > 0 && (
          <progress
            aria-label="Beatgrid analysis progress"
            max={progress.totalFrames}
            value={Math.min(progress.processedFrames, progress.totalFrames)}
          />
        )}
      {error && <p role="alert">{error}</p>}
      {record && estimate && !running(progress) && (
        <>
          <p role="status">
            {estimate.status} · {estimate.reason}
          </p>
          <small>
            {estimate.classification} confidence · heuristic score{" "}
            {(estimate.confidence * 100).toFixed(0)} / 100 ·{" "}
            {record.algorithmVersion}
          </small>
          {estimate.candidateBpm != null && (
            <>
              <p>
                {estimate.candidateBpm.toFixed(2)} BPM ·{" "}
                {estimate.intervalMs?.toFixed(2)} ms interval · phase{" "}
                {estimate.phaseMs?.toFixed(2)} ms
              </p>
              <p>
                {estimate.downbeatMs == null
                  ? "Bar one unresolved · markers show beat phase only"
                  : "Estimated bar-one candidate at " +
                    (estimate.downbeatMs / 1000).toFixed(3) +
                    " s · not saved"}
              </p>
              {estimate.downbeatEvidence && (
                <small>
                  {estimate.downbeatEvidence.reason} ·{" "}
                  {estimate.downbeatEvidence.agreeingBars} /{" "}
                  {estimate.downbeatEvidence.assessedBars} agreeing bars
                  {" · metrical score "}
                  {(estimate.downbeatEvidence.score * 100).toFixed(0)} / 100
                  (heuristic)
                </small>
              )}
              {estimate.alternatives.length > 0 && (
                <p>
                  Other tempos ·{" "}
                  {estimate.alternatives
                    .map(
                      (alternative) =>
                        alternative.bpm.toFixed(2) +
                        " BPM " +
                        (tempoRelationship(
                          estimate.candidateBpm!,
                          alternative.bpm,
                        )
                          ? tempoRelationship(
                              estimate.candidateBpm!,
                              alternative.bpm,
                            ) + " "
                          : "") +
                        "(" +
                        (alternative.score * 100).toFixed(0) +
                        "% periodicity)",
                    )
                    .join(", ")}
                </p>
              )}
            </>
          )}
          <div className="library-analysis-actions">
            {estimate.status === "candidate" && (
              <button
                type="button"
                className="library-button secondary compact"
                disabled={busy}
                onClick={() => void action("library_apply_beatgrid_tempo")}
              >
                {hasCorrection
                  ? "Replace manual BPM with candidate"
                  : "Apply candidate BPM"}
              </button>
            )}
            <button
              type="button"
              className="library-button secondary compact"
              disabled={busy}
              onClick={() => void action("library_clear_beatgrid_candidate")}
            >
              Reject / clear candidate
            </button>
          </div>
          {estimate.status !== "stale" && estimate.phaseMs != null && (
            <div className="library-beatgrid-row">
              <label className="library-beatgrid-offset">
                Your first downbeat (seconds)
                <input
                  type="number"
                  min={0}
                  max={durationSeconds ?? undefined}
                  step={0.001}
                  value={position}
                  onChange={(event) => setPosition(event.target.value)}
                />
              </label>
              <button
                type="button"
                className="library-button secondary compact"
                disabled={
                  busy ||
                  !validPosition ||
                  effectiveBpm === null ||
                  (estimate.downbeatMs != null && !matchingTempo)
                }
                onClick={() =>
                  void action("library_apply_beatgrid_downbeat", { positionMs })
                }
              >
                {savedDownbeatMs === null
                  ? "Save my manual downbeat"
                  : "Replace manual downbeat"}
              </button>
              <small>
                Enter or adjust the bar-one position yourself. The saved manual
                grid uses the effective BPM.
                {estimate.downbeatMs != null && !matchingTempo
                  ? " Apply the candidate tempo first to use its downbeat."
                  : ""}
              </small>
            </div>
          )}
        </>
      )}
    </fieldset>
  );
}
