import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import { applyTrackActionResultIfSelected } from "./libraryTrackAction";
import {
  formatPhraseTime,
  phraseTimeToMilliseconds,
  PHRASE_SECTION_KINDS,
  PHRASE_SECTION_LABELS,
  type PhraseSection,
} from "./libraryPhraseSections";
import {
  phraseProposalOverlapsManual,
  validatePhrasePreparation,
  type PhraseAnalysis,
  type PhrasePreparation,
  type PhraseProposal,
} from "./libraryPhraseProposals";

type Progress = {
  trackId: string;
  state: string;
  processedFrames: number;
  totalFrames: number | null;
  message: string;
};
type Draft = { start: string; end: string; kind: string };

function errorMessage(cause: unknown) {
  return cause instanceof Error ? cause.message : String(cause);
}

function alignmentLabel(value: string) {
  switch (value) {
    case "manual_bar_anchor":
      return "Manual 4/4 anchor";
    case "estimated_downbeat":
      return "Estimated bar one";
    case "estimated_beat_phase":
      return "Estimated beat phase only";
    case "track_edge":
      return "Track edge";
    default:
      return "Elapsed time; bar alignment unresolved";
  }
}

export function AutomaticPhraseControls({
  trackId,
  durationSeconds,
  available,
  manualSections,
  onProposals,
  onAccepted,
}: {
  trackId: string;
  durationSeconds: number | null;
  available: boolean;
  manualSections: readonly PhraseSection[];
  onProposals: (trackId: string, analysis: PhraseAnalysis | null) => void;
  onAccepted: (trackId: string, section: PhraseSection) => void;
}) {
  const [analysis, setAnalysis] = useState<PhraseAnalysis | null>(null);
  const [drafts, setDrafts] = useState<Record<number, Draft>>({});
  const [progress, setProgress] = useState<Progress | null>(null);
  const [starting, setStarting] = useState(false);
  const [analyzing, setAnalyzing] = useState(false);
  const [busyProposalId, setBusyProposalId] = useState<number | null>(null);
  const [error, setError] = useState("");
  const alive = useRef(false);
  const running = useRef(false);
  const revision = useRef(0);
  const runGeneration = useRef(0);
  const finishedRun = useRef(false);

  const applyAnalysis = useCallback(
    (next: PhraseAnalysis | null) => {
      setAnalysis(next);
      const nextDrafts: Record<number, Draft> = {};
      for (const proposal of next?.proposals ?? []) {
        nextDrafts[proposal.id] = {
          start: (proposal.startMs / 1_000).toFixed(3),
          end: (proposal.endMs / 1_000).toFixed(3),
          kind: proposal.kind ?? "",
        };
      }
      setDrafts(nextDrafts);
      onProposals(trackId, next);
    },
    [onProposals, trackId],
  );

  const load = useCallback(async () => {
    const request = ++revision.current;
    await applyTrackActionResultIfSelected(
      trackId,
      () => (alive.current ? trackId : null),
      () =>
        invoke<PhrasePreparation>("library_phrase_preparation", { trackId }),
      (payload) => {
        if (request !== revision.current) return;
        const saved = validatePhrasePreparation(payload);
        applyAnalysis(saved.analysis);
      },
    );
  }, [applyAnalysis, trackId]);

  const complete = useCallback(
    (payload: Progress) => {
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
          "Phrase analysis was cancelled. No partial proposals were saved.",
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
    void listen<Progress>("library-phrase-progress", ({ payload }) => {
      if (active) complete(payload);
    })
      .then((stop) => {
        if (active) unsubscribe = stop;
        else stop();
      })
      .catch(() => undefined);
    void load().catch((cause: unknown) => {
      if (alive.current) setError(errorMessage(cause));
    });
    const statusGeneration = runGeneration.current;
    void invoke<Progress | null>("library_phrase_analysis_status", { trackId })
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
        void invoke("library_cancel_phrase_analysis", { trackId }).catch(
          () => undefined,
        );
    };
  }, [complete, load, trackId]);

  useEffect(() => {
    if (!analyzing) return;
    const timer = window.setInterval(() => {
      void invoke<Progress | null>("library_phrase_analysis_status", {
        trackId,
      })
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
      await invoke("library_start_phrase_analysis", { trackId });
      if (!alive.current) {
        await invoke("library_cancel_phrase_analysis", { trackId }).catch(
          () => false,
        );
        return;
      }
      if (alive.current && !finishedRun.current) setAnalyzing(true);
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
        "library_cancel_phrase_analysis",
        { trackId },
      );
      if (!cancelled && alive.current)
        setError(
          "There is no active phrase analysis for this track to cancel.",
        );
    } catch (cause) {
      if (alive.current) setError(errorMessage(cause));
    }
  }

  function updateDraft(
    proposal: PhraseProposal,
    field: keyof Draft,
    value: string,
  ) {
    setDrafts((current) => {
      const existing = current[proposal.id] ?? {
        start: (proposal.startMs / 1_000).toFixed(3),
        end: (proposal.endMs / 1_000).toFixed(3),
        kind: proposal.kind ?? "",
      };
      return { ...current, [proposal.id]: { ...existing, [field]: value } };
    });
  }

  async function editProposal(proposal: PhraseProposal) {
    const draft = drafts[proposal.id];
    if (!draft) return;
    const startMs = phraseTimeToMilliseconds(draft.start, durationSeconds);
    const endMs = phraseTimeToMilliseconds(draft.end, durationSeconds);
    if (startMs === null || endMs === null || startMs >= endMs) {
      setError(
        "Use a positive start/end range within the known track duration, with millisecond precision.",
      );
      return;
    }
    const kind =
      draft.kind === ""
        ? null
        : (PHRASE_SECTION_KINDS.find((entry) => entry === draft.kind) ?? null);
    setBusyProposalId(proposal.id);
    setError("");
    try {
      await applyTrackActionResultIfSelected(
        trackId,
        () => (alive.current ? trackId : null),
        () =>
          invoke<PhraseProposal>("library_edit_phrase_proposal", {
            trackId,
            proposalId: proposal.id,
            startMs,
            endMs,
            kind,
          }),
        (updated) =>
          applyAnalysis(
            analysis
              ? {
                  ...analysis,
                  proposals: analysis.proposals.map((entry) =>
                    entry.id === updated.id ? updated : entry,
                  ),
                }
              : null,
          ),
      );
    } catch (cause) {
      if (alive.current) setError(errorMessage(cause));
    } finally {
      if (alive.current) setBusyProposalId(null);
    }
  }

  async function rejectProposal(proposal: PhraseProposal) {
    setBusyProposalId(proposal.id);
    setError("");
    try {
      await applyTrackActionResultIfSelected(
        trackId,
        () => (alive.current ? trackId : null),
        () =>
          invoke<PhraseProposal>("library_reject_phrase_proposal", {
            trackId,
            proposalId: proposal.id,
          }),
        (updated) =>
          applyAnalysis(
            analysis
              ? {
                  ...analysis,
                  proposals: analysis.proposals.map((entry) =>
                    entry.id === updated.id ? updated : entry,
                  ),
                }
              : null,
          ),
      );
    } catch (cause) {
      if (alive.current) setError(errorMessage(cause));
    } finally {
      if (alive.current) setBusyProposalId(null);
    }
  }

  async function acceptProposal(proposal: PhraseProposal) {
    setBusyProposalId(proposal.id);
    setError("");
    try {
      await applyTrackActionResultIfSelected(
        trackId,
        () => (alive.current ? trackId : null),
        () =>
          invoke<PhraseSection>("library_accept_phrase_proposal", {
            trackId,
            proposalId: proposal.id,
          }),
        (section) => {
          onAccepted(trackId, section);
          void load().catch((cause: unknown) => {
            if (alive.current) setError(errorMessage(cause));
          });
        },
      );
    } catch (cause) {
      if (alive.current) {
        setError(errorMessage(cause));
        void load().catch(() => undefined);
      }
    } finally {
      if (alive.current) setBusyProposalId(null);
    }
  }

  const proposals = analysis?.proposals ?? [];
  return (
    <section
      className="library-phrase-proposal-panel"
      aria-label="Automatic phrase proposals"
    >
      <div className="library-analysis-heading">
        <p className="library-eyebrow">
          MUSICAL STRUCTURE · AUTOMATIC PROPOSALS
        </p>
        {analysis && (
          <span>
            {
              proposals.filter(
                (proposal) =>
                  proposal.status === "proposed" ||
                  proposal.status === "conflict",
              ).length
            }{" "}
            to review
          </span>
        )}
      </div>
      <p>
        Audio changes and repetition suggest sections. Labels are tentative;
        accepting a proposal creates a separate manual section.
      </p>
      <div className="library-analysis-actions">
        <button
          type="button"
          className="library-button secondary compact"
          disabled={
            !available || starting || analyzing || busyProposalId !== null
          }
          onClick={() => void startAnalysis()}
        >
          Analyze phrases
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
          Phrase analysis requires an available, supported local integer PCM WAV
          track.
        </p>
      )}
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
            aria-label="Phrase analysis progress"
            max={progress.totalFrames}
            value={Math.min(progress.processedFrames, progress.totalFrames)}
          />
        )}
      {error && <p role="alert">{error}</p>}
      {analysis?.stale && (
        <p role="status">
          Saved proposals are stale because the source or analyzer version
          changed. Analyze again before reviewing them.
        </p>
      )}
      {!analysis && !error && (
        <p role="status">No automatic phrase analysis saved for this track.</p>
      )}
      {analysis && proposals.length === 0 && !analysis.stale && (
        <p role="status">
          No structural changes met the heuristic threshold. SAYT did not create
          guessed sections.
        </p>
      )}
      {proposals.length > 0 && (
        <ol className="library-phrase-proposal-list">
          {proposals.map((proposal) => {
            const draft = drafts[proposal.id] ?? {
              start: (proposal.startMs / 1_000).toFixed(3),
              end: (proposal.endMs / 1_000).toFixed(3),
              kind: proposal.kind ?? "",
            };
            const overlap = phraseProposalOverlapsManual(
              proposal,
              manualSections,
            );
            const isEditable =
              !analysis?.stale &&
              (proposal.status === "proposed" ||
                proposal.status === "conflict");
            const startMs = phraseTimeToMilliseconds(
              draft.start,
              durationSeconds,
            );
            const endMs = phraseTimeToMilliseconds(draft.end, durationSeconds);
            const draftOverlaps =
              startMs !== null &&
              endMs !== null &&
              phraseProposalOverlapsManual({ startMs, endMs }, manualSections);
            const draftIsSaved =
              startMs === proposal.startMs &&
              endMs === proposal.endMs &&
              draft.kind === (proposal.kind ?? "");
            return (
              <li
                className="library-phrase-proposal-card"
                data-status={proposal.status}
                key={proposal.id}
              >
                <div className="library-phrase-proposal-heading">
                  <strong>
                    {proposal.kind
                      ? PHRASE_SECTION_LABELS[proposal.kind]
                      : "Unclassified structural passage"}
                  </strong>
                  <span>{proposal.status}</span>
                </div>
                <p>{proposal.explanation}</p>
                <p className="library-phrase-evidence">
                  Heuristic boundary score{" "}
                  {(proposal.heuristicScore * 100).toFixed(0)} / 100 ·{" "}
                  {proposal.confidence} ·{" "}
                  {alignmentLabel(proposal.startEvidence.alignment)} →{" "}
                  {alignmentLabel(proposal.endEvidence.alignment)}
                </p>
                <small>
                  Start boundary: energy{" "}
                  {(proposal.startEvidence.energyChange * 100).toFixed(0)}%,
                  spectral balance{" "}
                  {(proposal.startEvidence.spectralChange * 100).toFixed(0)}%,
                  transient{" "}
                  {(proposal.startEvidence.transientChange * 100).toFixed(0)}%,
                  flux {(proposal.startEvidence.fluxChange * 100).toFixed(0)}%.
                  End boundary: energy{" "}
                  {(proposal.endEvidence.energyChange * 100).toFixed(0)}%,
                  spectral balance{" "}
                  {(proposal.endEvidence.spectralChange * 100).toFixed(0)}%,
                  transient{" "}
                  {(proposal.endEvidence.transientChange * 100).toFixed(0)}%,
                  flux {(proposal.endEvidence.fluxChange * 100).toFixed(0)}%.
                  Scores are heuristics, not probabilities.
                </small>
                {proposal.reviewMessage && (
                  <p role="status">{proposal.reviewMessage}</p>
                )}
                {overlap && (
                  <p className="library-phrase-validation" role="status">
                    Overlaps saved manual {PHRASE_SECTION_LABELS[overlap.kind]}{" "}
                    ({formatPhraseTime(overlap.startMs)}–
                    {formatPhraseTime(overlap.endMs)}). Adjust the proposal
                    range to resolve the conflict.
                  </p>
                )}
                {proposal.status === "accepted" && (
                  <p role="status">
                    {proposal.acceptedSectionId
                      ? `Accepted as a saved manual phrase section · #${proposal.acceptedSectionId}.`
                      : "This accepted proposal's manual section was removed. Re-analyze to review it again."}
                  </p>
                )}
                {isEditable && (
                  <div className="library-phrase-proposal-editor">
                    <label>
                      Start (seconds)
                      <input
                        type="number"
                        min={0}
                        max={durationSeconds ?? undefined}
                        step={0.001}
                        value={draft.start}
                        disabled={busyProposalId !== null}
                        onChange={(event) =>
                          updateDraft(proposal, "start", event.target.value)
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
                        disabled={busyProposalId !== null}
                        onChange={(event) =>
                          updateDraft(proposal, "end", event.target.value)
                        }
                      />
                    </label>
                    <label>
                      Proposed label
                      <select
                        value={draft.kind}
                        disabled={busyProposalId !== null}
                        onChange={(event) =>
                          updateDraft(proposal, "kind", event.target.value)
                        }
                      >
                        <option value="">Unclassified</option>
                        {PHRASE_SECTION_KINDS.map((kind) => (
                          <option key={kind} value={kind}>
                            {PHRASE_SECTION_LABELS[kind]}
                          </option>
                        ))}
                      </select>
                    </label>
                    <div className="library-analysis-actions">
                      <button
                        type="button"
                        className="library-button secondary compact"
                        disabled={busyProposalId !== null}
                        onClick={() => void editProposal(proposal)}
                      >
                        Save edits
                      </button>
                      <button
                        type="button"
                        className="library-button primary compact"
                        disabled={
                          busyProposalId !== null ||
                          !draft.kind ||
                          !draftIsSaved ||
                          startMs === null ||
                          endMs === null ||
                          startMs >= endMs ||
                          Boolean(draftOverlaps)
                        }
                        onClick={() => void acceptProposal(proposal)}
                      >
                        Accept into manual map
                      </button>
                      <button
                        type="button"
                        className="library-button secondary compact"
                        disabled={busyProposalId !== null}
                        onClick={() => void rejectProposal(proposal)}
                      >
                        Reject
                      </button>
                    </div>
                    {!draftIsSaved && (
                      <small>
                        Save boundary or label edits before accepting this
                        proposal.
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
        Analysis uses the complete supported PCM WAV up to the repository
        frame/file limits. Beat phase is shown as beat timing only unless a
        manual anchor or estimated bar-one candidate exists.
      </small>
    </section>
  );
}
