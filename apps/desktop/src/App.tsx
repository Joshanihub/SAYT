import { invoke } from "@tauri-apps/api/core";
import { GlobalSearch, type GlobalSearchTrack } from "./GlobalSearch";
import { HomeWorkspace } from "./HomeWorkspace";
import { ConnectWorkspace } from "./ConnectWorkspace";
import { DjCatalogBrowser } from "./DjCatalogBrowser";
import { TapTempo } from "./TapTempo";
import { useDeckJog, type JogMode } from "./useDeckJog";
import {
  readAudioOutputDevicePreference,
  resolveAudioOutputDevicePreference,
  saveAudioOutputDevicePreference,
} from "./audioOutputPreference";
import {
  AppearanceSettings,
  useAppearance,
  type AppearanceState,
} from "./AppearanceSettings";
import { readSetupStatus, saveSetupStatus, SetupGuide } from "./SetupGuide";
import {
  useEffect,
  useMemo,
  useRef,
  useState,
  type CSSProperties,
  type ReactNode,
} from "react";
import { MaterialIcon } from "./MaterialIcon";
import { MusicLibrary } from "./MusicLibrary";
import { createPreparedMarkerLoadCommand } from "./libraryPreparationMarkers";
import {
  PlayerQueuePanel,
  usePlayerQueue,
  type PlayerQueueState,
} from "./PlayerQueue";
import {
  searchSettingsCategories,
  type SettingsCategoryId,
} from "./settingsSearch";
import { ShortcutOverlay } from "./ShortcutOverlay";
import { StudioWorkspace } from "./StudioWorkspace";
import { StageWorkspace } from "./StageWorkspace";
import { useStudioArrangement } from "./StudioArrangement";
import {
  DECK_CONTROL_LIMITS,
  createHotCueCommand,
  createBeatPerformanceCommand,
  createManualLoopCommand,
  detectShortcutPlatform,
  dispatchShortcutKeydown,
  formatShortcut,
  getHotCueShortcutId,
  getEffectiveShortcutBindings,
  loadShortcutOverrides,
  MIXER_CONTROL_LIMITS,
  saveShortcutOverrides,
  validateShortcutBinding,
  type AppCommand,
  type BeatPerformanceAction,
  type CommandDispatcher,
  type DeckControlId,
  type DeckId,
  type HotCueAction,
  type HotCueColor,
  type HotCueSlot,
  type ManualLoopAction,
  type ShortcutBindings,
  type ShortcutBinding,
  type ShortcutContext,
  type ShortcutId,
  type ShortcutOverrides,
  type ShortcutPlatform,
  type WorkspaceId,
} from "./commands/commandRegistry";

type DeckSnapshot = {
  loaded: boolean;
  filename: string;
  source_track_id: string | null;
  track_generation?: number;
  duration_seconds: number;
  position_seconds: number;
  playing: boolean;
  sample_rate: number;
  channels: number;
  gain: number;
  low: number;
  mid: number;
  high: number;
  color_filter?: number;
  waveform: number[];
  hot_cues: (HotCueSnapshot | null)[];
  hot_cue_warning: string | null;
  active_hot_cue_slot: number | null;
  loop_in_seconds: number | null;
  loop_out_seconds: number | null;
  loop_size_seconds: number;
  loop_active: boolean;
  loop_release_pending: boolean;
  manual_bpm: number | null;
  loop_roll_active: boolean;
  pitch_percent?: number;
  stream_state?:
    | "buffering"
    | "ready"
    | "rebuffering"
    | "ended"
    | "failed"
    | "cancelled"
    | null;
  stream_error?: string | null;
  source_provider?: string | null;
  source_licensor?: string | null;
  source_copyright_line?: string | null;
  source_url?: string | null;
  source_license_notice?: string | null;
  capabilities?: {
    source_kind:
      "local_pcm_wav" | "local_mp3" | "audius_stream" | "provider_stream";
    can_play: boolean;
    can_seek: boolean;
    can_jog: boolean;
    can_scratch: boolean;
    can_pitch: boolean;
    can_time_stretch: boolean;
    can_cue: boolean;
    can_loop: boolean;
    duration_known: boolean;
  } | null;
};

type DeckLoadProgress = {
  cancelled: boolean;
  completed: number;
  total: number;
  stage: "decoding" | "analyzing";
};

type HotCueSnapshot = {
  name: string;
  color: HotCueColor;
  position_seconds: number;
};

type MixerSnapshot = {
  deck_a: DeckSnapshot;
  deck_b: DeckSnapshot;
  master_volume: number;
  crossfader: number;
  master_meter: number;
  selected_device: string | null;
  output_error: boolean;
};

type DeviceInfo = { id: string; name: string };
type DeviceListStatus = "loading" | "loaded" | "error";
type Page = WorkspaceId;

const SNAPSHOT_INTERVAL_MS = 100;
const MASTER_METER_SILENCE_THRESHOLD = 0.000001;

const emptyDeck = (): DeckSnapshot => ({
  loaded: false,
  filename: "",
  source_track_id: null,
  duration_seconds: 0,
  position_seconds: 0,
  playing: false,
  sample_rate: 0,
  channels: 0,
  gain: 1,
  low: 0,
  mid: 0,
  high: 0,
  waveform: [],
  hot_cues: Array.from({ length: 8 }, () => null),
  hot_cue_warning: null,
  active_hot_cue_slot: null,
  loop_in_seconds: null,
  loop_out_seconds: null,
  loop_size_seconds: 1,
  loop_active: false,
  loop_release_pending: false,
  manual_bpm: null,
  loop_roll_active: false,
  pitch_percent: 0,
});

const emptyMixer = (): MixerSnapshot => ({
  deck_a: emptyDeck(),
  deck_b: emptyDeck(),
  master_volume: 0.8,
  crossfader: 0.5,
  master_meter: 0,
  selected_device: null,
  output_error: false,
});

const getErrorMessage = (cause: unknown) =>
  cause instanceof Error ? cause.message : String(cause);

function formatTime(seconds: number) {
  if (!Number.isFinite(seconds)) return "0:00";
  const whole = Math.max(0, Math.floor(seconds));
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, "0")}`;
}

function formatLoopTime(seconds: number | null) {
  if (seconds === null || !Number.isFinite(seconds) || seconds < 0) {
    return "—:—.---";
  }
  const wholeSeconds = Math.floor(seconds);
  const milliseconds = Math.floor((seconds - wholeSeconds) * 1_000);
  return `${Math.floor(wholeSeconds / 60)}:${String(wholeSeconds % 60).padStart(2, "0")}.${String(milliseconds).padStart(3, "0")}`;
}

function clampValue(value: number, minimum: number, maximum: number) {
  return Math.max(minimum, Math.min(maximum, value));
}

export function Waveform({
  deck,
  deckIndex,
}: {
  deck: DeckSnapshot;
  deckIndex: number;
}) {
  if (!deck.loaded) {
    return (
      <div className="waveform empty-waveform" aria-label="No audio loaded">
        <span>No audio loaded</span>
      </div>
    );
  }

  const progress =
    deck.duration_seconds > 0
      ? Math.min(1, Math.max(0, deck.position_seconds / deck.duration_seconds))
      : 0;
  const deckName = deckIndex === 0 ? "A" : "B";

  return (
    <div
      className={`waveform deck-waveform deck-waveform-${deckName.toLowerCase()}`}
      role="img"
      aria-label={`Deck ${deckName} waveform`}
    >
      {deck.waveform.length === 0 ? (
        <span className="waveform-empty-label">Waveform unavailable</span>
      ) : (
        deck.waveform.map((peak, index) => {
          const amplitude = Number.isFinite(peak)
            ? Math.min(1, Math.max(0, peak))
            : 0;
          return (
            <span
              key={index}
              className={
                index / deck.waveform.length <= progress ? "played" : ""
              }
              style={{ height: `${Math.max(5, amplitude * 88)}%` }}
            />
          );
        })
      )}
      {deck.waveform.length > 0 && (
        <span className="playhead" style={{ left: `${progress * 100}%` }} />
      )}
    </div>
  );
}

const HOT_CUE_COLORS: readonly HotCueColor[] = [
  "coral",
  "orange",
  "amber",
  "lime",
  "cyan",
  "blue",
  "violet",
  "pink",
];

const HOT_CUE_SLOT_IDS: readonly HotCueSlot[] = [0, 1, 2, 3, 4, 5, 6, 7];
const MANUAL_LOOP_SIZE_PRESETS_SECONDS = [0.25, 0.5, 1, 2, 4, 8] as const;
const MANUAL_BPM_MIN = 30;
const MANUAL_BPM_MAX = 300;
const BEAT_JUMP_PRESETS = [1, 2, 4, 8, 16] as const;
const LOOP_ROLL_PRESETS_BEATS = [0.25, 0.5, 1, 2, 4, 8, 16] as const;

function formatBeats(beats: number) {
  if (beats === 0.25) return "1/4";
  if (beats === 0.5) return "1/2";
  return String(beats);
}

export function ManualLoopControls({
  deck,
  deckIndex,
  loading,
  shortcutText,
  onCommand,
}: {
  deck: DeckSnapshot;
  deckIndex: DeckId;
  loading: boolean;
  shortcutText: (shortcutId: ShortcutId) => string;
  onCommand: CommandDispatcher;
}) {
  const deckLabel = deckIndex === 0 ? "A" : "B";
  const dispatchLoop = (action: ManualLoopAction, sizeSeconds?: number) =>
    onCommand(
      createManualLoopCommand(
        action,
        deckIndex,
        deck.source_track_id,
        sizeSeconds,
      ),
    );
  const loopStatus = deck.loop_release_pending
    ? "Releasing at loop boundary"
    : deck.loop_active
      ? "Loop active"
      : "Loop inactive";
  const loopLength =
    deck.loop_in_seconds === null || deck.loop_out_seconds === null
      ? null
      : deck.loop_out_seconds - deck.loop_in_seconds;

  return (
    <div
      className="manual-loop-controls"
      aria-label={`Deck ${deckLabel} manual loop controls`}
    >
      <div
        className="manual-loop-readout"
        aria-label={`Deck ${deckLabel} loop region`}
      >
        <span>
          <small>IN</small>
          <output>{formatLoopTime(deck.loop_in_seconds)}</output>
        </span>
        <span>
          <small>OUT</small>
          <output>{formatLoopTime(deck.loop_out_seconds)}</output>
        </span>
        <span>
          <small>LENGTH</small>
          <output>{formatLoopTime(loopLength)}</output>
        </span>
        <span
          className={`manual-loop-status${deck.loop_active ? " is-active" : ""}`}
          role="status"
        >
          {loopStatus}
        </span>
      </div>

      <div
        className="manual-loop-size-grid"
        aria-label={`Deck ${deckLabel} loop sizes in seconds`}
      >
        {MANUAL_LOOP_SIZE_PRESETS_SECONDS.map((sizeSeconds) => (
          <button
            key={sizeSeconds}
            className={`manual-loop-size${deck.loop_active && Math.abs(deck.loop_size_seconds - sizeSeconds) < 0.001 ? " is-active" : ""}`}
            type="button"
            disabled={!deck.loaded || loading}
            aria-pressed={
              deck.loop_active &&
              Math.abs(deck.loop_size_seconds - sizeSeconds) < 0.001
            }
            aria-label={`Set ${sizeSeconds} second loop from the current position on Deck ${deckLabel}`}
            title={`Start a ${sizeSeconds} second loop at the current position`}
            onClick={() => dispatchLoop("setSize", sizeSeconds)}
          >
            {sizeSeconds < 1 ? `${sizeSeconds * 1_000} ms` : `${sizeSeconds} s`}
          </button>
        ))}
      </div>

      <div className="manual-loop-actions">
        <button
          type="button"
          aria-label={`Set Loop In on Deck ${deckLabel} at the current position`}
          disabled={!deck.loaded || loading}
          title={`Set Loop In at the current position · ${shortcutText("setLoopIn")}`}
          onClick={() => dispatchLoop("setIn")}
        >
          Set In <kbd>{shortcutText("setLoopIn")}</kbd>
        </button>
        <button
          type="button"
          aria-label={`Set Loop Out on Deck ${deckLabel} at the current position`}
          disabled={!deck.loaded || loading || deck.loop_in_seconds === null}
          title={`Set Loop Out at the current position · ${shortcutText("setLoopOut")}`}
          onClick={() => dispatchLoop("setOut")}
        >
          Set Out <kbd>{shortcutText("setLoopOut")}</kbd>
        </button>
        <button
          className="manual-loop-release"
          type="button"
          aria-label={`Release Deck ${deckLabel} loop at the next boundary`}
          disabled={!deck.loop_active || deck.loop_release_pending || loading}
          title={`Release at the next boundary while playing · ${shortcutText("releaseLoop")}`}
          onClick={() => dispatchLoop("release")}
        >
          {deck.loop_release_pending ? "Releasing…" : "Release"}{" "}
          <kbd>{shortcutText("releaseLoop")}</kbd>
        </button>
      </div>

      <p className="manual-loop-note">
        Manual loop sizes use seconds. Beatgrids and quantized loop placement
        are not implemented.
      </p>
    </div>
  );
}

export function BeatPerformanceControls({
  deck,
  deckIndex,
  loading,
  onCommand,
}: {
  deck: DeckSnapshot;
  deckIndex: DeckId;
  loading: boolean;
  onCommand: CommandDispatcher;
}) {
  const deckLabel = deckIndex === 0 ? "A" : "B";
  const [bpmDraft, setBpmDraft] = useState(deck.manual_bpm?.toString() ?? "");
  const [rollHeld, setRollHeld] = useState(false);
  const rollHeldRef = useRef(false);
  const rollSourceTrackIdRef = useRef<string | null>(null);
  const rollBeatsRef = useRef<number | null>(null);
  const suppressKeyboardClickRef = useRef(false);
  const commandRef = useRef(onCommand);
  const endRollRef = useRef<() => void>(() => undefined);
  commandRef.current = onCommand;

  useEffect(() => {
    setBpmDraft(deck.manual_bpm?.toString() ?? "");
  }, [deck.source_track_id, deck.manual_bpm]);

  const dispatchPerformance = (
    action: BeatPerformanceAction,
    value?: number,
    sourceTrackId = deck.source_track_id,
  ) => {
    onCommand(
      createBeatPerformanceCommand(action, deckIndex, sourceTrackId, value),
    );
  };

  const endRoll = (force = false) => {
    const sourceTrackId = rollSourceTrackIdRef.current ?? deck.source_track_id;
    if (!rollHeldRef.current && !(force && deck.loop_roll_active)) return;
    rollHeldRef.current = false;
    rollBeatsRef.current = null;
    rollSourceTrackIdRef.current = null;
    setRollHeld(false);
    if (sourceTrackId) {
      dispatchPerformance("endLoopRoll", undefined, sourceTrackId);
    }
  };
  endRollRef.current = endRoll;

  const beginRoll = (beats: number) => {
    if (rollHeldRef.current || !deck.loaded || !deck.playing || loading) return;
    if (!deck.source_track_id || deck.manual_bpm === null) return;
    rollHeldRef.current = true;
    rollSourceTrackIdRef.current = deck.source_track_id;
    rollBeatsRef.current = beats;
    setRollHeld(true);
    dispatchPerformance("beginLoopRoll", beats);
  };

  useEffect(() => {
    rollHeldRef.current = false;
    rollSourceTrackIdRef.current = null;
    rollBeatsRef.current = null;
    setRollHeld(false);
  }, [deck.source_track_id]);

  useEffect(() => {
    if (deck.playing || !rollHeldRef.current) return;
    rollHeldRef.current = false;
    rollSourceTrackIdRef.current = null;
    rollBeatsRef.current = null;
    setRollHeld(false);
  }, [deck.playing]);

  useEffect(() => {
    const releaseOnWindowBlur = () => endRollRef.current();
    window.addEventListener("blur", releaseOnWindowBlur);
    return () => window.removeEventListener("blur", releaseOnWindowBlur);
  }, []);

  useEffect(
    () => () => {
      if (rollHeldRef.current && rollSourceTrackIdRef.current) {
        commandRef.current(
          createBeatPerformanceCommand(
            "endLoopRoll",
            deckIndex,
            rollSourceTrackIdRef.current,
          ),
        );
      }
    },
    [deckIndex],
  );

  const parsedBpm = Number(bpmDraft);
  const canApplyBpm =
    deck.loaded &&
    !loading &&
    bpmDraft.trim() !== "" &&
    Number.isFinite(parsedBpm) &&
    parsedBpm >= MANUAL_BPM_MIN &&
    parsedBpm <= MANUAL_BPM_MAX;

  return (
    <div
      className="beat-performance-controls"
      aria-label={`Deck ${deckLabel} Loop Roll and Beat Jump controls`}
    >
      <div className="manual-bpm-control">
        <label htmlFor={`deck-${deckLabel}-manual-bpm`}>Manual BPM</label>
        <input
          id={`deck-${deckLabel}-manual-bpm`}
          type="number"
          min={MANUAL_BPM_MIN}
          max={MANUAL_BPM_MAX}
          step="0.1"
          value={bpmDraft}
          disabled={!deck.loaded || loading}
          aria-label={`Deck ${deckLabel} manual BPM`}
          onChange={(event) => setBpmDraft(event.target.value)}
        />
        <button
          type="button"
          disabled={!canApplyBpm}
          onClick={() => dispatchPerformance("setManualBpm", parsedBpm)}
        >
          Apply BPM
        </button>
        <span className="beat-performance-bpm-state" role="status">
          {deck.manual_bpm === null
            ? "Required for beat controls"
            : `${deck.manual_bpm.toFixed(1)} BPM · manual`}
        </span>
      </div>

      <section
        className="beat-control-section"
        aria-label={`Deck ${deckLabel} Beat Jump`}
      >
        <div className="beat-control-heading">
          <strong>Beat Jump</strong>
          <span>Move the playhead by beats</span>
        </div>
        <div className="beat-jump-grid">
          {BEAT_JUMP_PRESETS.flatMap((beats) => [-beats, beats]).map(
            (beats) => (
              <button
                key={beats}
                type="button"
                disabled={!deck.loaded || loading || deck.manual_bpm === null}
                aria-label={`${beats > 0 ? "Forward" : "Back"} ${Math.abs(beats)} ${Math.abs(beats) === 1 ? "beat" : "beats"} on Deck ${deckLabel}`}
                onClick={() => dispatchPerformance("beatJump", beats)}
              >
                {beats > 0 ? "+" : "−"}
                {Math.abs(beats)}
              </button>
            ),
          )}
        </div>
      </section>

      <section
        className="beat-control-section"
        aria-label={`Deck ${deckLabel} Loop Roll`}
      >
        <div className="beat-control-heading">
          <strong>Loop Roll</strong>
          <span>Hold a pad; playback resumes at the advancing position</span>
        </div>
        <div className="loop-roll-grid">
          {LOOP_ROLL_PRESETS_BEATS.map((beats) => (
            <button
              key={beats}
              type="button"
              className={
                rollHeld && rollBeatsRef.current === beats ? "is-held" : ""
              }
              disabled={
                !deck.loaded ||
                !deck.playing ||
                loading ||
                deck.manual_bpm === null
              }
              aria-label={`Hold ${formatBeats(beats)} beat${beats > 1 ? "s" : ""} Loop Roll on Deck ${deckLabel}`}
              aria-pressed={rollHeld && rollBeatsRef.current === beats}
              onPointerDown={(event) => {
                if (event.button !== 0) return;
                event.currentTarget.setPointerCapture(event.pointerId);
                beginRoll(beats);
              }}
              onPointerUp={() => endRoll()}
              onPointerCancel={() => endRoll()}
              onLostPointerCapture={() => endRoll()}
              onBlur={() => endRoll()}
              onKeyDown={(event) => {
                if (
                  event.repeat ||
                  (event.key !== " " && event.key !== "Enter")
                ) {
                  return;
                }
                event.preventDefault();
                suppressKeyboardClickRef.current = true;
                beginRoll(beats);
              }}
              onKeyUp={(event) => {
                if (event.key !== " " && event.key !== "Enter") return;
                event.preventDefault();
                endRoll();
                window.setTimeout(() => {
                  suppressKeyboardClickRef.current = false;
                }, 0);
              }}
              onClick={(event) => {
                if (event.detail !== 0) return;
                if (suppressKeyboardClickRef.current) {
                  suppressKeyboardClickRef.current = false;
                  return;
                }
                if (rollHeldRef.current) endRoll();
                else beginRoll(beats);
              }}
            >
              {formatBeats(beats)} beat{beats > 1 ? "s" : ""}
            </button>
          ))}
        </div>
        <p className="manual-loop-note" role="status">
          {deck.loop_roll_active
            ? "Loop Roll active · release the pad to resume the track"
            : "Library correction, confident analysis, or a file BPM tag loads into the deck. Manual deck edits clear when its track changes; no beatgrid is used."}
        </p>
        {deck.loop_roll_active && !rollHeld && (
          <button
            className="loop-roll-release"
            type="button"
            onClick={() => endRoll(true)}
          >
            Release active Loop Roll
          </button>
        )}
      </section>
    </div>
  );
}

export function HotCueControls({
  deck,
  deckIndex,
  loading,
  shortcutText,
  onCommand,
}: {
  deck: DeckSnapshot;
  deckIndex: DeckId;
  loading: boolean;
  shortcutText: (shortcutId: ShortcutId) => string;
  onCommand: CommandDispatcher;
}) {
  const deckLabel = deckIndex === 0 ? "A" : "B";
  const [selectedMode, setSelectedMode] = useState<"hotCue" | "loop" | "roll">(
    "hotCue",
  );
  const [selectedSlot, setSelectedSlot] = useState<HotCueSlot | null>(null);
  const selectedCue =
    selectedSlot === null ? null : (deck.hot_cues[selectedSlot] ?? null);
  const [nameDraft, setNameDraft] = useState(selectedCue?.name ?? "");

  useEffect(() => {
    setNameDraft(selectedCue?.name ?? "");
  }, [deck.source_track_id, selectedSlot, selectedCue?.name]);

  const dispatchCue = (action: HotCueAction, slot: HotCueSlot) => {
    onCommand(
      createHotCueCommand(action, deckIndex, slot, deck.source_track_id),
    );
  };

  const saveCueName = () => {
    if (
      selectedSlot === null ||
      !selectedCue ||
      !deck.source_track_id ||
      nameDraft.trim() === selectedCue.name
    ) {
      return;
    }
    onCommand({
      id: "cue.rename",
      payload: {
        deck: deckIndex,
        slot: selectedSlot,
        sourceTrackId: deck.source_track_id,
        name: nameDraft,
      },
    });
  };

  if (
    deck.capabilities?.can_cue === false &&
    deck.capabilities?.can_loop === false
  ) {
    return (
      <p className="hot-cue-track-state">
        Performance pads are unavailable for this source.
      </p>
    );
  }

  return (
    <section
      className="hot-cue-section"
      aria-label={`Deck ${deckLabel} performance pads`}
      aria-describedby={`deck-${deckLabel}-hot-cue-description`}
    >
      <div className="hot-cue-heading">
        <div>
          <h3>
            {selectedMode === "hotCue"
              ? "Hot Cues"
              : selectedMode === "loop"
                ? "Manual Loop"
                : "Loop Roll & Beat Jump"}
          </h3>
          <p id={`deck-${deckLabel}-hot-cue-description`}>
            {selectedMode === "hotCue"
              ? "8 per-track positions · click an empty pad to set, an assigned pad to trigger"
              : selectedMode === "loop"
                ? "Set boundaries at the playhead or start a sized loop · sizes shown in seconds"
                : "Enter BPM, jump by beats, or hold a slip Loop Roll pad"}
          </p>
        </div>
        <span className="hot-cue-track-state">
          {selectedMode === "hotCue"
            ? deck.loaded
              ? "Saved with track"
              : "Load a track to begin"
            : selectedMode === "loop" && deck.loaded
              ? "Deck-local · not persisted"
              : deck.loaded
                ? "Deck-local · manual BPM"
                : "Load a track to begin"}
        </span>
      </div>

      <div
        className="performance-mode-switch"
        aria-label={`Deck ${deckLabel} performance mode`}
      >
        <button
          type="button"
          aria-pressed={selectedMode === "hotCue"}
          className={selectedMode === "hotCue" ? "is-selected" : ""}
          onClick={() => setSelectedMode("hotCue")}
        >
          Hot Cue
        </button>
        <button
          type="button"
          aria-pressed={selectedMode === "loop"}
          className={selectedMode === "loop" ? "is-selected" : ""}
          onClick={() => setSelectedMode("loop")}
        >
          Loop
        </button>
        <button
          type="button"
          aria-pressed={selectedMode === "roll"}
          className={selectedMode === "roll" ? "is-selected" : ""}
          onClick={() => setSelectedMode("roll")}
        >
          Roll / Jump
        </button>
      </div>

      <div
        className="performance-content"
        key={selectedMode}
        role="region"
        aria-label={`Deck ${deckLabel} ${selectedMode === "hotCue" ? "hot cue" : selectedMode === "loop" ? "loop" : "roll and jump"} controls`}
        tabIndex={0}
      >
        {selectedMode === "hotCue" && deck.hot_cue_warning && (
          <p className="hot-cue-warning" role="status">
            {deck.hot_cue_warning}
          </p>
        )}

        {selectedMode === "hotCue" ? (
          <div className="hot-cue-grid">
            {HOT_CUE_SLOT_IDS.map((slot) => {
              const cue = deck.hot_cues[slot] ?? null;
              const slotNumber = slot + 1;
              const active = deck.active_hot_cue_slot === slot;
              const padAction = cue ? "trigger" : "set";
              const padShortcut = getHotCueShortcutId(padAction, slot);
              return (
                <button
                  key={slot}
                  type="button"
                  className={`hot-cue-pad${cue ? ` hot-cue-color-${cue.color} is-assigned` : " is-empty"}${active ? " is-active" : ""}${selectedSlot === slot ? " is-selected" : ""}`}
                  disabled={!deck.loaded || loading}
                  aria-label={
                    cue
                      ? `Trigger Deck ${deckLabel} hot cue ${slotNumber}, ${cue.name}, at ${formatTime(cue.position_seconds)}`
                      : `Set Deck ${deckLabel} hot cue ${slotNumber} at the current position`
                  }
                  aria-pressed={active}
                  title={
                    cue
                      ? `Trigger ${cue.name} at ${formatTime(cue.position_seconds)} · ${shortcutText(padShortcut)}`
                      : `Set Hot Cue ${slotNumber} at the current playback position · ${shortcutText(padShortcut)}`
                  }
                  onClick={() => {
                    setSelectedSlot(slot);
                    dispatchCue(cue ? "trigger" : "set", slot);
                  }}
                >
                  <span className="hot-cue-slot-number">{slotNumber}</span>
                  <strong>{cue?.name ?? "EMPTY"}</strong>
                  <small>
                    {cue ? formatTime(cue.position_seconds) : "SET POSITION"}
                    <kbd>{shortcutText(padShortcut)}</kbd>
                  </small>
                </button>
              );
            })}
          </div>
        ) : selectedMode === "loop" ? (
          <ManualLoopControls
            deck={deck}
            deckIndex={deckIndex}
            loading={loading}
            shortcutText={shortcutText}
            onCommand={onCommand}
          />
        ) : (
          <BeatPerformanceControls
            deck={deck}
            deckIndex={deckIndex}
            loading={loading}
            onCommand={onCommand}
          />
        )}

        {selectedMode === "hotCue" && selectedSlot !== null && (
          <div
            className="hot-cue-editor"
            aria-label="Selected hot cue controls"
          >
            <span className="hot-cue-editor-title">Cue {selectedSlot + 1}</span>
            {selectedCue ? (
              <>
                <label>
                  <span className="sr-only">
                    Deck {deckLabel} cue {selectedSlot + 1} name
                  </span>
                  <input
                    type="text"
                    aria-label={`Deck ${deckLabel} hot cue ${selectedSlot + 1} name`}
                    value={nameDraft}
                    maxLength={64}
                    disabled={loading}
                    onChange={(event) =>
                      setNameDraft(
                        Array.from(event.target.value).slice(0, 32).join(""),
                      )
                    }
                    onBlur={saveCueName}
                    onKeyDown={(event) => {
                      if (event.key === "Enter") event.currentTarget.blur();
                      if (event.key === "Escape")
                        setNameDraft(selectedCue.name);
                    }}
                  />
                </label>
                <label className="hot-cue-color-control">
                  <span className="sr-only">
                    Deck {deckLabel} cue {selectedSlot + 1} color
                  </span>
                  <select
                    aria-label={`Deck ${deckLabel} hot cue ${selectedSlot + 1} color`}
                    value={selectedCue.color}
                    disabled={loading}
                    onChange={(event) =>
                      onCommand({
                        id: "cue.setColor",
                        payload: {
                          deck: deckIndex,
                          slot: selectedSlot,
                          sourceTrackId: deck.source_track_id,
                          color: event.target.value as HotCueColor,
                        },
                      })
                    }
                  >
                    {HOT_CUE_COLORS.map((color) => (
                      <option key={color} value={color}>
                        {color[0]?.toUpperCase()}
                        {color.slice(1)}
                      </option>
                    ))}
                  </select>
                </label>
                <button
                  type="button"
                  disabled={!deck.loaded || loading}
                  title={`Reassign at current position · ${shortcutText(getHotCueShortcutId("set", selectedSlot))}`}
                  onClick={() => dispatchCue("set", selectedSlot)}
                >
                  Reassign{" "}
                  <kbd>
                    {shortcutText(getHotCueShortcutId("set", selectedSlot))}
                  </kbd>
                </button>
                <button
                  type="button"
                  disabled={loading}
                  title={`Clear this saved cue · ${shortcutText(getHotCueShortcutId("clear", selectedSlot))}`}
                  onClick={() => dispatchCue("clear", selectedSlot)}
                >
                  Clear{" "}
                  <kbd>
                    {shortcutText(getHotCueShortcutId("clear", selectedSlot))}
                  </kbd>
                </button>
              </>
            ) : (
              <span className="hot-cue-empty-selection">
                Empty · setting uses the real engine position
              </span>
            )}
          </div>
        )}
      </div>
    </section>
  );
}

const PITCH_LIMIT_PERCENT = 16;
const PITCH_UPDATE_INTERVAL_MS = 33;

type PitchChange = (
  deck: DeckId,
  sourceTrackId: string,
  percent: number,
) => Promise<void>;

function PitchControl({
  deck,
  deckIndex,
  loading,
  onChange,
}: {
  deck: DeckSnapshot;
  deckIndex: DeckId;
  loading: boolean;
  onChange?: PitchChange;
}) {
  const [draft, setDraft] = useState(deck.pitch_percent ?? 0);
  const queued = useRef<number | null>(null);
  const inFlight = useRef(false);
  const timer = useRef<number | null>(null);
  const mounted = useRef(true);
  const latest = useRef({ pitch: deck.pitch_percent ?? 0, onChange });
  latest.current = { pitch: deck.pitch_percent ?? 0, onChange };

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
      if (timer.current !== null) window.clearTimeout(timer.current);
    };
  }, []);
  useEffect(() => {
    if (
      queued.current === null &&
      !inFlight.current &&
      timer.current === null
    ) {
      setDraft(deck.pitch_percent ?? 0);
    }
  }, [deck.pitch_percent]);

  const schedule = () => {
    if (timer.current !== null || inFlight.current) return;
    timer.current = window.setTimeout(() => {
      timer.current = null;
      const value = queued.current;
      const change = latest.current.onChange;
      if (
        !mounted.current ||
        value === null ||
        !change ||
        !deck.source_track_id
      )
        return;
      queued.current = null;
      inFlight.current = true;
      void change(deckIndex, deck.source_track_id, value)
        .catch(() => {
          queued.current = null;
          if (mounted.current) setDraft(latest.current.pitch);
        })
        .finally(() => {
          inFlight.current = false;
          if (mounted.current && queued.current !== null) schedule();
        });
    }, PITCH_UPDATE_INTERVAL_MS);
  };

  const update = (value: number) => {
    setDraft(value);
    queued.current = value;
    schedule();
  };
  return (
    <label className="channel-control pitch-control">
      <span>Pitch / tempo</span>
      <input
        type="range"
        aria-label={`Deck ${deckIndex === 0 ? "A" : "B"} pitch and tempo`}
        min={-PITCH_LIMIT_PERCENT}
        max={PITCH_LIMIT_PERCENT}
        step={0.1}
        value={draft}
        disabled={
          !deck.loaded || loading || !onChange || !deck.capabilities?.can_pitch
        }
        onChange={(event) => update(Number(event.target.value))}
      />
      <output>
        {draft > 0 ? "+" : ""}
        {draft.toFixed(1)}%
      </output>
    </label>
  );
}

type DeckPresentation = {
  sourceTrackId: string;
  trackId: string;
  title: string;
};

function DeckArtwork({ presentation }: { presentation?: DeckPresentation }) {
  const [artwork, setArtwork] = useState<{
    trackId: string;
    dataUrl: string | null;
  } | null>(null);
  const trackId = presentation?.trackId;
  useEffect(() => {
    if (!trackId) return;
    let active = true;
    void invoke<string | null>("library_track_artwork", { trackId })
      .then((dataUrl) => {
        if (active) setArtwork({ trackId, dataUrl });
      })
      .catch(() => {
        if (active) setArtwork({ trackId, dataUrl: null });
      });
    return () => {
      active = false;
    };
  }, [trackId]);
  if (trackId && artwork?.trackId === trackId && artwork.dataUrl) {
    return (
      <img
        className="deck-artwork"
        src={artwork.dataUrl}
        alt={`Artwork for ${presentation?.title || "loaded track"}`}
        onError={() => setArtwork({ trackId, dataUrl: null })}
      />
    );
  }
  return (
    <span
      className="deck-artwork deck-artwork-placeholder"
      role="img"
      aria-label={
        trackId && artwork?.trackId !== trackId
          ? "Loading track artwork"
          : "No artwork available"
      }
    >
      <MaterialIcon name="library_music" />
    </span>
  );
}

function DeckCapabilityDetails({ deck }: { deck: DeckSnapshot }) {
  const capabilities = deck.capabilities;
  if (!deck.loaded || !capabilities) return null;
  const unavailable =
    capabilities.source_kind === "local_mp3"
      ? "This file exceeds the local PCM cache limit and uses incremental playback."
      : "This streaming source does not support random access.";
  return (
    <details className="deck-capability-details">
      <summary>Capabilities</summary>
      <dl>
        <dt>Seek</dt>
        <dd>{capabilities.can_seek ? "Available" : unavailable}</dd>
        <dt>Cue</dt>
        <dd>{capabilities.can_cue ? "Available" : unavailable}</dd>
        <dt>Loop</dt>
        <dd>{capabilities.can_loop ? "Available" : unavailable}</dd>
        <dt>Jog</dt>
        <dd>
          {capabilities.can_jog ? "Vinyl or CDJ interaction" : unavailable}
        </dd>
        <dt>Scratch</dt>
        <dd>
          {capabilities.can_scratch ? "Available in Vinyl mode" : unavailable}
        </dd>
        <dt>Pitch</dt>
        <dd>
          {capabilities.can_pitch
            ? "Varispeed fader available"
            : "Unavailable for this source"}
        </dd>
        <dt>Pitch bend</dt>
        <dd>{capabilities.can_jog ? "Available in CDJ mode" : unavailable}</dd>
      </dl>
    </details>
  );
}

function DeckVisualizer({
  deck,
  deckIndex,
  loading,
  outputSelected,
  onCommand,
}: {
  deck: DeckSnapshot;
  deckIndex: DeckId;
  loading: boolean;
  outputSelected: boolean;
  onCommand: CommandDispatcher;
}) {
  const label = deckIndex === 0 ? "A" : "B";
  const [view, setView] = useState<"jog" | "waveform">("jog");
  const [jogSize, setJogSize] = useState<"small" | "medium" | "large">("large");
  const [jogMode, setJogMode] = useState<JogMode>("vinyl");
  const canSeek =
    deck.loaded &&
    !loading &&
    deck.capabilities?.can_jog === true &&
    deck.capabilities?.can_seek === true &&
    deck.duration_seconds > 0;
  const jog = useDeckJog({
    deck: deckIndex,
    sourceTrackId: deck.source_track_id,
    generation: deck.track_generation,
    enabled:
      view === "jog" && canSeek && deck.capabilities?.can_scratch === true,
    mode: jogMode,
    position: deck.position_seconds,
    duration: deck.duration_seconds,
    playing: deck.playing,
    prepareAudio: outputSelected
      ? undefined
      : () =>
          invoke("select_device", { deviceId: "default" }).then(
            () => undefined,
          ),
  });
  const position = jog.preview ?? deck.position_seconds;
  const seek = (next: number) => {
    if (canSeek)
      onCommand({
        id: "deck.seekTo",
        payload: {
          deck: deckIndex,
          position: clampValue(next, 0, deck.duration_seconds),
        },
      });
  };
  return (
    <section
      className="deck-visualizer"
      aria-label={`Deck ${label} visualizer`}
    >
      <div
        className="visualizer-switch"
        aria-label={`Deck ${label} visualizer view`}
      >
        {view === "jog" && (
          <label className="jog-size-control">
            Size
            <select
              aria-label={`Deck ${label} jog wheel size`}
              value={jogSize}
              onChange={(event) =>
                setJogSize(event.target.value as "small" | "medium" | "large")
              }
            >
              <option value="small">Small</option>
              <option value="medium">Medium</option>
              <option value="large">Large</option>
            </select>
          </label>
        )}
        {view === "jog" && deck.capabilities?.can_scratch && (
          <label className="jog-size-control">
            Mode
            <select
              aria-label={`Deck ${label} platter mode`}
              value={jogMode}
              onChange={(event) => setJogMode(event.target.value as JogMode)}
            >
              <option value="vinyl">Vinyl</option>
              <option value="cdj">CDJ</option>
            </select>
          </label>
        )}
        <button
          type="button"
          aria-pressed={view === "jog"}
          onClick={() => setView("jog")}
        >
          Jog wheel
        </button>
        <button
          type="button"
          aria-pressed={view === "waveform"}
          onClick={() => setView("waveform")}
        >
          Waveform
        </button>
        <DeckCapabilityDetails deck={deck} />
      </div>
      {view === "waveform" ? (
        <div className="waveform-frame">
          <div className="waveform-ruler" aria-hidden="true">
            <span>00:00</span>
            <span>
              {deck.capabilities?.duration_known === false
                ? "—"
                : formatTime(deck.duration_seconds / 2)}
            </span>
            <span>
              {deck.capabilities?.duration_known === false
                ? "—"
                : formatTime(deck.duration_seconds)}
            </span>
          </div>
          <Waveform deck={deck} deckIndex={deckIndex} />
        </div>
      ) : (
        <div
          className="deck-platter-bay"
          style={
            {
              "--jog-size-scale":
                jogSize === "small" ? 0.72 : jogSize === "medium" ? 0.86 : 1,
            } as CSSProperties
          }
        >
          <div
            className="deck-platter"
            style={
              { "--platter-position": `${position * 200}deg` } as CSSProperties
            }
            role={canSeek ? "slider" : "img"}
            aria-label={`Deck ${label} jog wheel`}
            aria-valuemin={canSeek ? 0 : undefined}
            aria-valuemax={canSeek ? deck.duration_seconds : undefined}
            aria-valuenow={canSeek ? position : undefined}
            aria-valuetext={canSeek ? formatTime(position) : undefined}
            tabIndex={canSeek ? 0 : undefined}
            onPointerDown={jog.onPointerDown}
            onPointerMove={jog.onPointerMove}
            onPointerUp={jog.onPointerUp}
            onPointerCancel={jog.onPointerCancel}
            onLostPointerCapture={jog.onLostPointerCapture}
            onKeyDown={(event) => {
              if (!canSeek || !["ArrowLeft", "ArrowRight"].includes(event.key))
                return;
              event.preventDefault();
              seek(
                deck.position_seconds +
                  (event.key === "ArrowRight" ? 0.25 : -0.25),
              );
            }}
          >
            <span className="deck-platter-center">{label}</span>
          </div>
          <span className="deck-platter-caption">DECK {label}</span>
        </div>
      )}
      {jog.error && (
        <p role="status" className="hot-cue-warning">
          {jog.error}
        </p>
      )}
    </section>
  );
}

export function DeckPanel({
  deck,
  presentation,
  referenceDeck,
  deckIndex,
  loading,
  outputSelected = false,
  loadProgress,
  onCancelLoad,
  focused,
  shortcutText,
  onCommand,
  onPitchChange,
}: {
  deck: DeckSnapshot;
  presentation?: DeckPresentation;
  referenceDeck?: DeckSnapshot;
  deckIndex: DeckId;
  loading: boolean;
  outputSelected?: boolean;
  loadProgress?: DeckLoadProgress | null;
  onCancelLoad?: () => void;
  focused: boolean;
  shortcutText: (shortcutId: ShortcutId) => string;
  onCommand: CommandDispatcher;
  onPitchChange?: PitchChange;
}) {
  const label = deckIndex === 0 ? "A" : "B";
  const color = label === "A" ? "lime" : "cyan";
  const currentPresentation =
    presentation?.sourceTrackId === deck.source_track_id
      ? presentation
      : undefined;
  const controls = [
    {
      key: "gain",
      label: "Gain",
      value: deck.gain,
      min: 0,
      max: 1.5,
      step: 0.01,
    },
    {
      key: "low",
      label: "Low EQ",
      value: deck.low,
      min: -12,
      max: 12,
      step: 0.1,
    },
    {
      key: "mid",
      label: "Mid EQ",
      value: deck.mid,
      min: -12,
      max: 12,
      step: 0.1,
    },
    {
      key: "high",
      label: "High EQ",
      value: deck.high,
      min: -12,
      max: 12,
      step: 0.1,
    },
  ] as const;
  const controlShortcuts: Record<
    DeckControlId,
    { decrease: ShortcutId; increase: ShortcutId }
  > = {
    gain: { decrease: "gainDown", increase: "gainUp" },
    low: { decrease: "lowEqDown", increase: "lowEqUp" },
    mid: { decrease: "midEqDown", increase: "midEqUp" },
    high: { decrease: "highEqDown", increase: "highEqUp" },
  };

  return (
    <section
      className={`deck-panel deck-${label.toLowerCase()}${focused ? " keyboard-focused" : ""}`}
      aria-labelledby={`deck-${label}-heading`}
      onFocusCapture={() =>
        onCommand({ id: "deck.focus", payload: { deck: deckIndex } })
      }
      onPointerDownCapture={() =>
        onCommand({ id: "deck.focus", payload: { deck: deckIndex } })
      }
    >
      <header className="deck-heading">
        <div className="deck-identity">
          <span className={`deck-badge ${color}`}>DECK {label}</span>
          <DeckArtwork presentation={currentPresentation} />
          <div>
            <h2
              id={`deck-${label}-heading`}
              title={currentPresentation?.title || deck.filename || undefined}
            >
              {currentPresentation?.title ||
                deck.filename ||
                "Waiting for audio"}
            </h2>
            <p>
              {deck.loaded
                ? deck.capabilities?.source_kind === "audius_stream"
                  ? "Audius · Public MP3 stream"
                  : deck.capabilities?.source_kind === "provider_stream"
                    ? (deck.source_provider || "Provider") + " · Stream"
                    : deck.capabilities?.source_kind === "local_mp3"
                      ? "Local audio · MP3"
                      : "Local audio · PCM WAV"
                : "Load local or online audio from the crate below"}
            </p>
            <p className="deck-keyboard-hint">
              Focus{" "}
              <kbd>
                {shortcutText(deckIndex === 0 ? "focusDeckA" : "focusDeckB")}
              </kbd>
            </p>
          </div>
        </div>
        <span className={`deck-state ${deck.playing ? "is-playing" : ""}`}>
          <span aria-hidden="true" />
          {deck.stream_state === "failed"
            ? "Stream failed"
            : deck.stream_state === "cancelled"
              ? "Stopped"
              : deck.stream_state === "ended"
                ? "Ended"
                : deck.playing && deck.stream_state === "rebuffering"
                  ? "Rebuffering"
                  : deck.playing && deck.stream_state === "buffering"
                    ? "Buffering"
                    : deck.playing
                      ? "Playing"
                      : deck.loaded
                        ? "Ready"
                        : "Empty"}
        </span>
        <button
          className="deck-load-action"
          type="button"
          disabled={loading}
          onClick={() =>
            onCommand({ id: "deck.loadTrack", payload: { deck: deckIndex } })
          }
        >
          <MaterialIcon name="library_music" />
          {loading ? "Opening…" : "Load"}
        </button>
        {loading && loadProgress && (
          <div className="deck-load-progress" role="status">
            <span>
              {loadProgress.stage === "analyzing"
                ? "Analyzing waveform"
                : "Decoding audio"}
            </span>
            <progress
              aria-label={`Deck ${label} track loading progress`}
              max={loadProgress.total || undefined}
              value={loadProgress.total ? loadProgress.completed : undefined}
            />
            <button
              type="button"
              onClick={onCancelLoad}
              disabled={loadProgress.cancelled}
            >
              {loadProgress.cancelled ? "Cancelling…" : "Cancel"}
            </button>
          </div>
        )}
      </header>

      {deck.stream_error && <p role="alert">{deck.stream_error}</p>}
      {deck.source_provider && deck.source_provider !== "audius" && (
        <p className="deck-keyboard-hint" aria-label="Source attribution">
          {deck.source_provider}
          {deck.source_licensor ? ` · ${deck.source_licensor}` : ""}
          {deck.source_copyright_line ? ` · ${deck.source_copyright_line}` : ""}
          {deck.source_license_notice ? ` · ${deck.source_license_notice}` : ""}
        </p>
      )}
      {deck.source_provider === "audius" && (
        <p className="deck-keyboard-hint" aria-label="Audius track attribution">
          {deck.source_licensor || "Audius creator"}
          {deck.source_copyright_line ? ` · ${deck.source_copyright_line}` : ""}
          {deck.source_license_notice ? ` · ${deck.source_license_notice}` : ""}
          {deck.source_url ? (
            <>
              {" · "}
              <a
                href={deck.source_url}
                target="_blank"
                rel="noopener noreferrer"
              >
                Open on Audius
              </a>
            </>
          ) : null}
          {" · "}
          <a
            href="https://redirect.audius.co/documents/ApiTerms.pdf"
            target="_blank"
            rel="noopener noreferrer"
          >
            Audius API Terms
          </a>
          {" · "}
          <a
            href="https://redirect.audius.co/documents/PrivacyPolicy.pdf"
            target="_blank"
            rel="noopener noreferrer"
          >
            Audius Privacy Policy
          </a>
          {" · "}
          <a
            href="https://openaudiofoundation.org/open-music-license.pdf"
            target="_blank"
            rel="noopener noreferrer"
          >
            Open Music License
          </a>
        </p>
      )}
      <div className="deck-meta" aria-label={`Deck ${label} audio details`}>
        <span>
          {deck.loaded && deck.capabilities?.duration_known !== false
            ? formatTime(deck.duration_seconds)
            : "—:—"}{" "}
          duration
        </span>
        <span>
          {deck.sample_rate
            ? `${(deck.sample_rate / 1000).toFixed(deck.sample_rate % 1000 ? 1 : 0)} kHz`
            : "— kHz"}
        </span>
        <span>{deck.channels ? `${deck.channels} ch` : "— ch"}</span>
      </div>

      <div className="deck-transport">
        <button
          className={`transport-primary ${color}`}
          type="button"
          disabled={
            !deck.loaded || loading || deck.capabilities?.can_play === false
          }
          onClick={() =>
            onCommand({ id: "deck.playPause", payload: { deck: deckIndex } })
          }
        >
          <MaterialIcon name={deck.playing ? "pause" : "play_arrow"} />
          {deck.playing ? "Pause" : "Play"}
          <kbd>{shortcutText("togglePlayback")}</kbd>
        </button>
        <button
          className="transport-secondary"
          type="button"
          disabled={!deck.loaded || loading}
          onClick={() =>
            onCommand({ id: "deck.stop", payload: { deck: deckIndex } })
          }
        >
          <MaterialIcon name="stop" />
          Stop
          <kbd>{shortcutText("stopFocusedDeck")}</kbd>
        </button>
        <output
          className="position-readout"
          aria-label={`Deck ${label} playback position`}
        >
          {formatTime(deck.position_seconds)} <span>/</span>{" "}
          {deck.capabilities?.duration_known === false
            ? "—:—"
            : formatTime(deck.duration_seconds)}
        </output>
        <TapTempo
          key={`tap-${deck.source_track_id ?? `empty-${deckIndex}`}`}
          deck={deckIndex}
          sourceTrackId={deck.source_track_id}
          pitchPercent={deck.pitch_percent ?? 0}
          manualBpm={deck.manual_bpm}
          disabled={!deck.loaded || loading}
          onCommand={onCommand}
        />
        <button
          className="deck-sync-action"
          type="button"
          disabled={
            loading ||
            !deck.source_track_id ||
            !referenceDeck?.source_track_id ||
            !deck.manual_bpm ||
            !referenceDeck.manual_bpm ||
            !deck.capabilities?.can_seek ||
            !deck.capabilities?.can_pitch
          }
          title="Align tempo and beat phase once using both decks’ manual BPM grids"
          aria-label={`Sync Deck ${label} to the other deck`}
          onClick={() => {
            if (deck.source_track_id && referenceDeck?.source_track_id) {
              onCommand({
                id: "deck.sync",
                payload: {
                  deck: deckIndex,
                  sourceTrackId: deck.source_track_id,
                  referenceTrackId: referenceDeck.source_track_id,
                },
              });
            }
          }}
        >
          Sync
        </button>
      </div>

      <label className="seek-control">
        <span className="sr-only">Deck {label} position</span>
        <input
          aria-label={`Deck ${label} position`}
          type="range"
          min="0"
          max={deck.duration_seconds || 1}
          step="0.01"
          value={
            deck.capabilities?.can_seek === false ? 0 : deck.position_seconds
          }
          disabled={
            !deck.loaded || loading || deck.capabilities?.can_seek === false
          }
          onChange={(event) =>
            onCommand({
              id: "deck.seekTo",
              payload: {
                deck: deckIndex,
                position: Number(event.target.value),
              },
            })
          }
        />
      </label>

      <DeckVisualizer
        deck={deck}
        deckIndex={deckIndex}
        loading={loading}
        outputSelected={outputSelected}
        onCommand={onCommand}
      />

      <PitchControl
        key={`pitch-${deck.source_track_id ?? `empty-${deckIndex}`}`}
        deck={deck}
        deckIndex={deckIndex}
        loading={loading}
        onChange={onPitchChange}
      />

      <HotCueControls
        key={`hot-cues-${deck.source_track_id ?? `empty-${deckIndex}`}`}
        deck={deck}
        deckIndex={deckIndex}
        loading={loading}
        shortcutText={shortcutText}
        onCommand={onCommand}
      />

      <div className="deck-controls" aria-label={`Deck ${label} controls`}>
        {controls.map(({ key, label: controlLabel, value, min, max, step }) => (
          <label
            className="channel-control"
            key={key}
            style={
              {
                "--control-angle": `${((value - min) / (max - min)) * 270 - 135}deg`,
              } as CSSProperties
            }
          >
            <span>
              {controlLabel}
              <small className="shortcut-inline-hint">
                <kbd>{shortcutText(controlShortcuts[key].decrease)}</kbd>
                <span aria-hidden="true"> / </span>
                <kbd>{shortcutText(controlShortcuts[key].increase)}</kbd>
              </small>
            </span>
            <input
              aria-label={`Deck ${label} ${controlLabel}`}
              type="range"
              min={min}
              max={max}
              step={step}
              value={value}
              disabled={loading}
              onChange={(event) => {
                const next = Number(event.target.value);
                onCommand({
                  id: "deck.setControl",
                  payload: { deck: deckIndex, control: key, value: next },
                });
              }}
            />
            <span className="rotary-display" aria-hidden="true" />
            <output>
              {key === "gain"
                ? `${Math.round(value * 100)}%`
                : `${value.toFixed(1)} dB`}
            </output>
          </label>
        ))}
        <label
          className="channel-control color-filter-control"
          style={
            {
              "--control-angle": `${(deck.color_filter ?? 0) * 135}deg`,
            } as CSSProperties
          }
        >
          <span>Color filter</span>
          <input
            aria-label={`Deck ${label} color filter`}
            type="range"
            min="-1"
            max="1"
            step="0.01"
            value={deck.color_filter ?? 0}
            disabled={loading}
            onDoubleClick={() =>
              onCommand({
                id: "deck.setColorFilter",
                payload: { deck: deckIndex, value: 0 },
              })
            }
            onChange={(event) =>
              onCommand({
                id: "deck.setColorFilter",
                payload: { deck: deckIndex, value: Number(event.target.value) },
              })
            }
          />
          <span className="rotary-display" aria-hidden="true" />
          <output>
            {(deck.color_filter ?? 0) < 0
              ? "HPF"
              : (deck.color_filter ?? 0) > 0
                ? "LPF"
                : "Center"}
          </output>
        </label>
      </div>
    </section>
  );
}

export function MixerConsole({
  mixer,
  shortcutText,
  onCommand,
}: {
  mixer: MixerSnapshot;
  shortcutText: (shortcutId: ShortcutId) => string;
  onCommand: CommandDispatcher;
}) {
  const meter = Math.min(1, Math.max(0, mixer.master_meter));
  return (
    <section className="mixer-console" aria-labelledby="mixer-heading">
      <div className="console-heading">
        <div>
          <p className="eyebrow">MASTER BUS</p>
          <h2 id="mixer-heading">Mixer</h2>
        </div>
        <span className="signal-label">
          <span /> Live engine meter
        </span>
      </div>

      <div className="master-meter-block">
        <div className="meter-caption">
          <span>MASTER PEAK</span>
          <output>{Math.round(meter * 100)}%</output>
        </div>
        <div
          className="master-meter"
          role="meter"
          aria-label="Master output peak level"
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={Math.round(meter * 100)}
        >
          <span
            style={
              {
                width: `${meter * 100}%`,
                "--meter-level": `${meter * 100}%`,
              } as CSSProperties
            }
          />
        </div>
        <div className="meter-scale" aria-hidden="true">
          <span>−∞</span>
          <span>−12</span>
          <span>−6</span>
          <span>0 dB</span>
        </div>
      </div>

      <label className="mixer-control master-control">
        <span>
          <strong>Master level</strong>
          <output>{Math.round(mixer.master_volume * 100)}%</output>
        </span>
        <small className="shortcut-inline-hint">
          <kbd>{shortcutText("masterLevelDown")}</kbd>
          <span aria-hidden="true"> / </span>
          <kbd>{shortcutText("masterLevelUp")}</kbd>
        </small>
        <input
          aria-label="Master level"
          type="range"
          min={MIXER_CONTROL_LIMITS.master.min}
          max={MIXER_CONTROL_LIMITS.master.max}
          step={MIXER_CONTROL_LIMITS.master.step}
          value={mixer.master_volume}
          onChange={(event) =>
            onCommand({
              id: "mixer.setMaster",
              payload: { value: Number(event.target.value) },
            })
          }
        />
      </label>

      <div
        className="channel-presence"
        aria-label="Decks routed to master output"
      >
        <div>
          <span className="deck-badge lime">A</span>
          <span>{mixer.deck_a.loaded ? "Loaded" : "Empty"}</span>
          <span>{mixer.deck_a.playing ? "Playing" : "Stopped"}</span>
        </div>
        <div>
          <span className="deck-badge cyan">B</span>
          <span>{mixer.deck_b.loaded ? "Loaded" : "Empty"}</span>
          <span>{mixer.deck_b.playing ? "Playing" : "Stopped"}</span>
        </div>
      </div>

      <label className="mixer-control crossfader-control">
        <span>
          <strong>Crossfader</strong>
          <output>
            {mixer.crossfader <= 0.02
              ? "A"
              : mixer.crossfader >= 0.98
                ? "B"
                : "Center"}
          </output>
        </span>
        <small className="shortcut-inline-hint">
          <kbd>{shortcutText("crossfaderLeft")}</kbd>
          <span aria-hidden="true"> / </span>
          <kbd>{shortcutText("crossfaderRight")}</kbd>
          <span aria-hidden="true"> · </span>
          <kbd>{shortcutText("crossfaderCenter")}</kbd>
        </small>
        <input
          aria-label="Crossfader"
          type="range"
          min={MIXER_CONTROL_LIMITS.crossfader.min}
          max={MIXER_CONTROL_LIMITS.crossfader.max}
          step={MIXER_CONTROL_LIMITS.crossfader.step}
          value={mixer.crossfader}
          onChange={(event) =>
            onCommand({
              id: "mixer.setCrossfader",
              payload: { value: Number(event.target.value) },
            })
          }
        />
        <span className="fader-ends">
          <span>A</span>
          <span>Center</span>
          <span>B</span>
        </span>
      </label>
      <p className="mixer-note">
        One real master meter is available in this milestone. Per-deck meters
        are not exposed by the engine.
      </p>
    </section>
  );
}

export function QuickCrateBrowser({
  mixer,
  loadingDeck,
  onLoad,
}: {
  mixer: MixerSnapshot;
  loadingDeck: number | null;
  onLoad: (deck: DeckId) => void;
}) {
  const decks = [mixer.deck_a, mixer.deck_b];
  return (
    <section className="quick-crate" aria-labelledby="crate-heading">
      <header className="section-heading">
        <div>
          <p className="eyebrow">LOCAL FILES ONLY</p>
          <h2 id="crate-heading">Quick crate</h2>
        </div>
        <span className="crate-count">
          {decks.filter((deck) => deck.loaded).length} / 2 decks loaded
        </span>
      </header>
      <div className="crate-slots">
        {decks.map((deck, index) => {
          const label = index === 0 ? "A" : "B";
          const deckId: DeckId = index === 0 ? 0 : 1;
          return (
            <article
              className={`crate-slot crate-slot-${label.toLowerCase()}`}
              key={label}
            >
              <span className={`deck-badge ${label === "A" ? "lime" : "cyan"}`}>
                DECK {label}
              </span>
              <div className="crate-track">
                <strong title={deck.filename || undefined}>
                  {deck.filename || "No audio selected"}
                </strong>
                <span>
                  {deck.loaded
                    ? `${deck.capabilities?.duration_known === false ? "Duration unknown" : formatTime(deck.duration_seconds)} · ${deck.sample_rate / 1000} kHz · ${deck.channels} ch`
                    : "Choose a local WAV or MP3 file"}
                </span>
              </div>
              <button
                type="button"
                className="load-button"
                disabled={loadingDeck === index}
                onClick={() => onLoad(deckId)}
              >
                {loadingDeck === index
                  ? "Opening…"
                  : deck.loaded
                    ? "Replace audio"
                    : "Load audio"}
              </button>
            </article>
          );
        })}
      </div>
      <p className="crate-footnote">
        Music stays in its source folders. The library catalog stores file
        references and does not copy or edit your audio.
      </p>
    </section>
  );
}

export function AudioSettings({
  devices,
  deviceListStatus,
  selectedDevice,
  outputError,
  masterMeter,
  onSelectDevice,
  onRefresh,
  onRetry,
}: {
  devices: DeviceInfo[];
  deviceListStatus: DeviceListStatus;
  selectedDevice: string | null;
  outputError: boolean;
  masterMeter: number;
  onSelectDevice: (deviceId: string) => void;
  onRefresh: () => void;
  onRetry: () => void;
}) {
  const selectedName = devices.find(
    (device) => device.id === selectedDevice,
  )?.name;
  const isSystemDefault = selectedDevice === "default";
  const selectedDeviceNotListed =
    deviceListStatus === "loaded" &&
    selectedDevice !== null &&
    !isSystemDefault &&
    !devices.some((device) => device.id === selectedDevice) &&
    !outputError;
  const noOutputDevices =
    deviceListStatus === "loaded" &&
    devices.length === 0 &&
    (!selectedDevice || outputError);
  const deviceListFailed = deviceListStatus === "error";
  const masterPeak = Number.isFinite(masterMeter)
    ? Math.max(0, Math.min(1, masterMeter))
    : 0;
  const masterPeakDb =
    masterPeak <= MASTER_METER_SILENCE_THRESHOLD
      ? "−∞ dBFS"
      : `${(20 * Math.log10(masterPeak)).toFixed(1)} dBFS`;
  const outputMessage = noOutputDevices
    ? outputError
      ? "No output devices are listed, and audio output is in an error state. Connect or enable an output, then refresh the device list."
      : "No audio output devices are listed. Connect or enable an output, then refresh the device list."
    : deviceListFailed
      ? `Could not refresh the audio device list.${devices.length > 0 ? " Listed outputs may be out of date." : ""} Refresh to try again.`
      : outputError
        ? "Audio output stopped. Re-select an output device to retry."
        : selectedDeviceNotListed
          ? devices.length === 0
            ? "The selected output device is not listed. Connect or enable an output, then refresh the device list."
            : "The selected output device is not listed. Choose an available output or refresh the device list."
          : null;
  const selectedOutputName =
    deviceListStatus === "loading" && devices.length === 0
      ? "Checking for audio output devices…"
      : noOutputDevices
        ? "No audio output devices found"
        : deviceListFailed && devices.length === 0
          ? "Audio device list unavailable"
          : selectedDeviceNotListed
            ? "Selected output not listed"
            : selectedName ||
              (isSystemDefault
                ? "System default output"
                : selectedDevice === null
                  ? "No output selected"
                  : "Current output selection");
  const statusLabel =
    outputError && !noOutputDevices
      ? "Output error"
      : deviceListStatus === "loading"
        ? "Checking devices"
        : deviceListFailed
          ? "List error"
          : noOutputDevices
            ? "No devices"
            : selectedDeviceNotListed
              ? "Not listed"
              : selectedDevice === null
                ? "No output selected"
                : isSystemDefault
                  ? "System default"
                  : "Selected";
  return (
    <section className="settings-layout" aria-labelledby="settings-heading">
      <div className="settings-intro">
        <p className="eyebrow">M1 AUDIO ENGINE</p>
        <h2 id="settings-heading">Audio &amp; device settings</h2>
        <p>
          Choose the output used by both decks. Sample rate, buffer size, cue
          routing, and latency controls are not available in this milestone.
        </p>
      </div>
      <div className="settings-card">
        <div className="settings-card-heading">
          <div>
            <span className="settings-icon" aria-hidden="true">
              <MaterialIcon name="volume_up" />
            </span>
            <div>
              <h3>Output device</h3>
              <p>One shared master output</p>
            </div>
          </div>
          <span
            className={`settings-state ${outputError || noOutputDevices || deviceListFailed || selectedDeviceNotListed ? "error" : ""}`}
          >
            <span />
            {statusLabel}
          </span>
        </div>
        <label className="settings-device-picker">
          <span>Output device</span>
          <select
            aria-label="Audio output device"
            value={selectedDevice ?? ""}
            onChange={(event) => onSelectDevice(event.target.value)}
          >
            <option value="" disabled>
              No output selected
            </option>
            <option value="default">System default</option>
            {selectedDevice &&
              selectedDevice !== "default" &&
              !devices.some((device) => device.id === selectedDevice) && (
                <option value={selectedDevice}>
                  Current selection (not listed)
                </option>
              )}
            {devices.map((device) => (
              <option key={device.id} value={device.id}>
                {device.name}
              </option>
            ))}
          </select>
        </label>
        <p className="selected-device-name">
          Current output: {selectedOutputName}
        </p>
        {outputMessage && (
          <p className="settings-error" role="alert">
            {outputMessage}
          </p>
        )}
        {deviceListStatus === "loading" && devices.length === 0 && (
          <p className="settings-help" role="status" aria-live="polite">
            Searching for audio output devices…
          </p>
        )}
        <div className="settings-actions">
          <button
            className="transport-secondary"
            type="button"
            onClick={onRefresh}
            disabled={deviceListStatus === "loading"}
          >
            {deviceListStatus === "loading"
              ? "Checking devices…"
              : "Refresh device list"}
          </button>
          <button className="load-button" type="button" onClick={onRetry}>
            {isSystemDefault || selectedDevice === null
              ? "Retry system default"
              : "Retry selected output"}
          </button>
        </div>
        <div className="settings-output-meter">
          <div>
            <span>Engine master peak</span>
            <strong>{masterPeakDb}</strong>
          </div>
          <meter
            aria-label="Engine master signal peak"
            min={0}
            max={1}
            value={masterPeak}
          />
          <p className="settings-help">
            Meter reads the application signal before device output. It does not
            measure hardware level, latency, or dropouts.
          </p>
        </div>
      </div>
      <div className="settings-card capabilities-card">
        <p className="eyebrow">ENGINE CAPABILITIES</p>
        <ul>
          <li>Native output-device enumeration and selection</li>
          <li>Deck A and Deck B routed through one master bus</li>
          <li>Real master signal peak telemetry from the audio engine</li>
          <li>Retry and refresh actions after an output error</li>
        </ul>
        <div className="settings-unavailable">
          <h4>Unavailable in this engine</h4>
          <ul>
            <li>Manual sample-rate and buffer-size selection</li>
            <li>Input, headphone-cue, and multichannel routing</li>
            <li>Output test tone and hardware latency diagnostics</li>
          </ul>
        </div>
      </div>
    </section>
  );
}

export function SettingsWorkspace({
  children,
  onShortcuts,
  onSetup,
  appearance,
}: {
  children: ReactNode;
  onShortcuts: () => void;
  onSetup?: () => void;
  appearance?: AppearanceState;
}) {
  const [query, setQuery] = useState("");
  const [selectedCategoryId, setSelectedCategoryId] =
    useState<SettingsCategoryId>("audio");
  const matchingCategories = searchSettingsCategories(query);
  const selectedCategory =
    matchingCategories.find(({ id }) => id === selectedCategoryId) ??
    matchingCategories[0];

  return (
    <section className="settings-workspace" aria-labelledby="settings-title">
      <header className="settings-workspace-heading">
        <div>
          <p className="eyebrow">PREFERENCES</p>
          <h2 id="settings-title">Settings</h2>
        </div>
        <label className="settings-search">
          <MaterialIcon name="search" />
          <span className="sr-only">Search settings</span>
          <input
            type="search"
            aria-label="Search settings"
            value={query}
            maxLength={96}
            onChange={(event) => setQuery(event.target.value)}
            placeholder="Search settings…"
          />
          <kbd>Type to filter</kbd>
        </label>
        {onSetup && (
          <button type="button" onClick={onSetup}>
            Setup guide
          </button>
        )}
      </header>

      <nav className="settings-category-list" aria-label="Settings categories">
        {matchingCategories.map((category) => (
          <button
            key={category.id}
            className={
              selectedCategory?.id === category.id
                ? "settings-category active"
                : "settings-category"
            }
            type="button"
            aria-pressed={selectedCategory?.id === category.id}
            onClick={() => setSelectedCategoryId(category.id)}
          >
            <strong>{category.label}</strong>
            <span>{category.description}</span>
          </button>
        ))}
      </nav>

      {selectedCategory?.id === "audio" && (
        <div className="settings-category-panel">{children}</div>
      )}
      {selectedCategory?.id === "appearance" && appearance && (
        <AppearanceSettings state={appearance} />
      )}
      {selectedCategory?.id === "keyboard" && (
        <section className="settings-category-panel settings-keyboard-panel">
          <div className="settings-intro">
            <p className="eyebrow">INPUT &amp; ACCESSIBILITY</p>
            <h3>Keyboard shortcuts</h3>
            <p>
              Search, review, and edit the commands currently available in SAYT.
            </p>
          </div>
          <div className="settings-card">
            <div className="settings-card-heading">
              <div>
                <span className="settings-icon" aria-hidden="true">
                  <MaterialIcon name="tune" />
                </span>
                <div>
                  <h3>Command bindings</h3>
                  <p>Application navigation and deck controls</p>
                </div>
              </div>
            </div>
            <button className="load-button" type="button" onClick={onShortcuts}>
              Open shortcut controls
            </button>
            <p className="settings-help">
              Shortcut overrides are saved in this app profile. Unavailable
              commands are not listed as active controls.
            </p>
          </div>
        </section>
      )}
      {matchingCategories.length === 0 && (
        <p className="settings-search-empty" role="status">
          No settings match “{query.trim()}”. Try audio, output, device, or
          keyboard.
        </p>
      )}
    </section>
  );
}

function GlobalPlayer({
  mixer,
  deckId,
  loadingDeck,
  onCommand,
  queue,
  onLoadQueuedTrack,
}: {
  mixer: MixerSnapshot;
  deckId: DeckId;
  loadingDeck: number | null;
  onCommand: CommandDispatcher;
  queue: PlayerQueueState;
  onLoadQueuedTrack: (id: string, title: string) => Promise<boolean>;
}) {
  const deck = deckId === 0 ? mixer.deck_a : mixer.deck_b;
  const deckLabel = deckId === 0 ? "A" : "B";
  const unavailable = !deck.loaded || loadingDeck === deckId;
  return (
    <section className="global-player" aria-label="Global deck player">
      <div className="global-player-source">
        <span
          className={`global-player-mark deck-badge ${deckId === 0 ? "lime" : "cyan"}`}
          aria-hidden="true"
        >
          <MaterialIcon name="graphic_eq" />
        </span>
        <div>
          <span className="global-player-kicker">DECK {deckLabel} PLAYER</span>
          <strong title={deck.filename || undefined}>
            {deck.loaded ? deck.filename : "No track loaded"}
          </strong>
        </div>
      </div>
      <div className="global-player-transport">
        <div
          className="global-player-decks"
          role="group"
          aria-label="Player deck"
        >
          {([0, 1] as const).map((id) => (
            <button
              type="button"
              key={id}
              aria-label={`Select Deck ${id === 0 ? "A" : "B"} for player`}
              aria-pressed={deckId === id}
              onClick={() =>
                onCommand({ id: "deck.focus", payload: { deck: id } })
              }
            >
              {id === 0 ? "A" : "B"}
            </button>
          ))}
        </div>
        <button
          className="global-player-play"
          type="button"
          disabled={unavailable}
          aria-label={`${deck.playing ? "Pause" : "Play"} Deck ${deckLabel}`}
          onClick={() =>
            onCommand({ id: "deck.playPause", payload: { deck: deckId } })
          }
        >
          <MaterialIcon name={deck.playing ? "pause" : "play_arrow"} />
        </button>
        <button
          className="global-player-stop"
          type="button"
          disabled={unavailable}
          aria-label={`Stop Deck ${deckLabel}`}
          onClick={() =>
            onCommand({ id: "deck.stop", payload: { deck: deckId } })
          }
        >
          <MaterialIcon name="stop" />
        </button>
        <div className="global-player-progress">
          <span>{formatTime(deck.position_seconds)}</span>
          <input
            type="range"
            aria-label={`Player position for Deck ${deckLabel}`}
            min="0"
            max={deck.duration_seconds || 1}
            step="0.01"
            value={
              deck.capabilities?.can_seek === false ? 0 : deck.position_seconds
            }
            disabled={unavailable || deck.capabilities?.can_seek === false}
            onChange={(event) =>
              onCommand({
                id: "deck.seekTo",
                payload: { deck: deckId, position: Number(event.target.value) },
              })
            }
          />
          <span>
            {deck.capabilities?.duration_known === false
              ? "—:—"
              : formatTime(deck.duration_seconds)}
          </span>
        </div>
      </div>
      <label className="global-player-volume">
        <MaterialIcon name="volume_up" />
        <span className="sr-only">Master level</span>
        <input
          type="range"
          min="0"
          max="1"
          step="0.01"
          value={mixer.master_volume}
          onChange={(event) =>
            onCommand({
              id: "mixer.setMaster",
              payload: { value: Number(event.target.value) },
            })
          }
        />
        <output>{Math.round(mixer.master_volume * 100)}%</output>
      </label>
      <button
        className="global-player-workspace"
        type="button"
        onClick={() =>
          onCommand({ id: "workspace.navigate", payload: { workspace: "dj" } })
        }
      >
        DJ workspace
      </button>
      <button
        type="button"
        className="global-player-queue"
        aria-expanded={queue.open}
        onClick={() => queue.setOpen(!queue.open)}
      >
        Queue ({queue.tracks.length})
      </button>
      {queue.message && (
        <div className="player-queue-message" role="status">
          <span>{queue.message}</span>
          <button
            type="button"
            aria-label="Dismiss queue message"
            onClick={() => queue.setMessage("")}
          >
            ×
          </button>
        </div>
      )}
      <PlayerQueuePanel
        queue={queue}
        deckLabel={deckLabel}
        deckPlaying={deck.playing}
        loading={loadingDeck !== null}
        onLoad={onLoadQueuedTrack}
      />
    </section>
  );
}

export function AppShell({
  page,
  onNavigate,
  devices,
  selectedDevice,
  onSelectDevice,
  engineConnected,
  onShortcuts,
  shortcutHelpHint,
  search,
  player,
  children,
}: {
  page: Page;
  onNavigate: (nextPage: Page) => void;
  devices: DeviceInfo[];
  selectedDevice: string | null;
  onSelectDevice: (deviceId: string) => void;
  engineConnected: boolean;
  onShortcuts: () => void;
  shortcutHelpHint: string;
  search?: ReactNode;
  player?: ReactNode;
  children: ReactNode;
}) {
  const pages: {
    id: Page;
    label: string;
    icon:
      | "home"
      | "cable"
      | "graphic_eq"
      | "library_music"
      | "tune"
      | "piano"
      | "settings"
      | "volume_up";
  }[] = [
    { id: "home", label: "Home", icon: "home" },
    { id: "dj", label: "DJ", icon: "graphic_eq" },
    { id: "library", label: "Library", icon: "library_music" },
    { id: "preparation", label: "Preparation", icon: "tune" },
    { id: "studio", label: "Studio", icon: "piano" },
    { id: "stage", label: "Stage", icon: "volume_up" },
    { id: "connect", label: "Connect", icon: "cable" },
    { id: "settings", label: "Settings", icon: "settings" },
  ];
  const currentPageLabel = pages.find(({ id }) => id === page)?.label ?? "SAYT";
  const currentDeviceExists = devices.some(
    (device) => device.id === selectedDevice,
  );

  return (
    <div className="app-shell">
      <aside className="app-rail" aria-label="SAYT navigation rail">
        <nav className="primary-nav" aria-label="Main navigation">
          <p className="nav-section-label">WORKSPACES</p>
          {pages.map(({ id, label, icon }) => (
            <button
              key={id}
              type="button"
              className={page === id ? "nav-item active" : "nav-item"}
              title={label}
              aria-label={label}
              aria-current={page === id ? "page" : undefined}
              onClick={() => onNavigate(id)}
            >
              <MaterialIcon name={icon} className="nav-icon" />
              <span className="nav-label">{label}</span>
            </button>
          ))}
        </nav>
        <div className="app-rail-footer">
          <span className="local-status-led" aria-hidden="true" />
          <span>LOCAL FIRST</span>
        </div>
      </aside>
      <div className="app-frame">
        <header className="topbar">
          <a
            className="brand"
            href="#workspace"
            onClick={(event) => {
              event.preventDefault();
              onNavigate("home");
            }}
            aria-label="SAYT home"
          >
            <span className="brand-mark" aria-hidden="true">
              S
            </span>
            <span>SAYT</span>
          </a>
          <div
            className="topbar-context"
            aria-label={`${currentPageLabel} workspace`}
          >
            <span className="topbar-kicker">SAYT WORKSPACE</span>
            <span className="topbar-current-page">{currentPageLabel}</span>
          </div>
          {search}
          <div className="topbar-status">
            <span
              className={`engine-indicator ${engineConnected ? "connected" : ""}`}
              aria-hidden="true"
            />
            <span className="engine-status-text">
              {engineConnected ? "Audio engine" : "Connecting"}
            </span>
            <label className="header-device-picker">
              <span className="sr-only">Output device</span>
              <select
                aria-label="Output device"
                value={selectedDevice ?? ""}
                onChange={(event) => onSelectDevice(event.target.value)}
              >
                <option value="" disabled>
                  No output selected
                </option>
                <option value="default">System default</option>
                {selectedDevice &&
                  selectedDevice !== "default" &&
                  !currentDeviceExists && (
                    <option value={selectedDevice}>Current selection</option>
                  )}
                {devices.map((device) => (
                  <option key={device.id} value={device.id}>
                    {device.name}
                  </option>
                ))}
              </select>
            </label>
          </div>
        </header>
        {children}
        {page === "dj" ? (
          <details className="dj-global-player">
            <summary>Player &amp; queue</summary>
            {player}
          </details>
        ) : (
          player
        )}
        <footer className="statusbar">
          <span>
            <i
              className={engineConnected ? "status-light on" : "status-light"}
            />{" "}
            {engineConnected
              ? "Engine snapshot connected"
              : "Waiting for audio engine"}
          </span>
          <span>Local files · Persistent catalog · WAV and MP3 decks</span>
          <button
            className="shortcut-help-button"
            type="button"
            onClick={onShortcuts}
          >
            Keyboard shortcuts <kbd>{shortcutHelpHint}</kbd>
          </button>
        </footer>
      </div>
    </div>
  );
}

export function App() {
  const appearance = useAppearance();
  const playerQueue = usePlayerQueue();
  const studioArrangement = useStudioArrangement();
  const [libraryDestination, setLibraryDestination] = useState<{
    track?: GlobalSearchTrack;
    view?: "bridge";
    request: number;
  } | null>(null);
  const [mixer, setMixer] = useState<MixerSnapshot>(emptyMixer);
  const [deckPresentations, setDeckPresentations] = useState<
    [DeckPresentation | null, DeckPresentation | null]
  >([null, null]);
  const rememberDeckPresentation = (
    snapshot: MixerSnapshot,
    deck: DeckId,
    trackId: string,
    title: string,
  ) => {
    const sourceTrackId = (deck === 0 ? snapshot.deck_a : snapshot.deck_b)
      .source_track_id;
    setDeckPresentations((previous) => {
      const next: typeof previous = [...previous];
      next[deck] = sourceTrackId ? { sourceTrackId, trackId, title } : null;
      return next;
    });
  };
  const [devices, setDevices] = useState<DeviceInfo[]>([]);
  const [deviceListStatus, setDeviceListStatus] =
    useState<DeviceListStatus>("loading");
  const [page, setPage] = useState<Page>("home");
  const [error, setError] = useState("");
  const [outputErrorMessage, setOutputErrorMessage] = useState("");
  const [loadingDeck, setLoadingDeck] = useState<number | null>(null);
  const [loadProgress, setLoadProgress] = useState<DeckLoadProgress | null>(
    null,
  );
  const [loadingLibraryTrack, setLoadingLibraryTrack] = useState<{
    trackId: string;
    title: string;
    deck: DeckId;
  } | null>(null);
  const [engineConnected, setEngineConnected] = useState(false);
  const [focusedDeck, setFocusedDeck] = useState<DeckId>(0);
  const [shortcutOverlayOpen, setShortcutOverlayOpen] = useState(false);
  const [setupOpen, setSetupOpen] = useState(false);
  const [setupStep, setSetupStep] = useState(0);
  const [setupStatus, setSetupStatus] = useState(readSetupStatus);
  const [shortcutPlatform, setShortcutPlatform] =
    useState<ShortcutPlatform>("other");
  const [shortcutOverrides, setShortcutOverrides] = useState<ShortcutOverrides>(
    {},
  );
  const [shortcutPreferenceMessage, setShortcutPreferenceMessage] = useState<
    string | null
  >(null);
  const effectiveShortcutBindings = useMemo(
    () => getEffectiveShortcutBindings(shortcutOverrides, shortcutPlatform),
    [shortcutOverrides, shortcutPlatform],
  );
  const shortcutText = (shortcutId: ShortcutId) =>
    formatShortcut(effectiveShortcutBindings[shortcutId], shortcutPlatform);
  const shortcutBindingsRef = useRef<ShortcutBindings>(
    effectiveShortcutBindings,
  );
  const initialFocusedTrackId =
    focusedDeck === 0
      ? mixer.deck_a.source_track_id
      : mixer.deck_b.source_track_id;
  const shortcutContextRef = useRef<ShortcutContext>({
    focusedDeck,
    focusedTrackId: initialFocusedTrackId,
  });
  const shortcutOverlayOpenRef = useRef(shortcutOverlayOpen);
  const commandDispatcherRef = useRef<CommandDispatcher>(() => undefined);
  shortcutBindingsRef.current = effectiveShortcutBindings;
  shortcutContextRef.current = {
    focusedDeck,
    focusedTrackId:
      focusedDeck === 0
        ? mixer.deck_a.source_track_id
        : mixer.deck_b.source_track_id,
  };
  shortcutOverlayOpenRef.current = shortcutOverlayOpen;

  useEffect(() => {
    const platform = detectShortcutPlatform(navigator.userAgent);
    setShortcutPlatform(platform);
    try {
      const loaded = loadShortcutOverrides(window.localStorage, platform);
      setShortcutOverrides(loaded.overrides);
      setShortcutPreferenceMessage(loaded.warning);
    } catch {
      setShortcutPreferenceMessage(
        "Shortcut settings could not be read; built-in shortcuts are active.",
      );
    }
  }, []);

  useEffect(() => {
    let active = true;
    let timer = 0;

    const pollSnapshot = async () => {
      try {
        const snapshot = await invoke<MixerSnapshot>("engine_snapshot");
        if (active) {
          setMixer(snapshot);
          setEngineConnected(true);
        }
      } catch (cause) {
        if (active) {
          setError(getErrorMessage(cause));
          setEngineConnected(false);
        }
      }
      if (active)
        timer = window.setTimeout(
          () => void pollSnapshot(),
          SNAPSHOT_INTERVAL_MS,
        );
    };

    const initialize = async () => {
      let outputDevices: DeviceInfo[] = [];
      let deviceEnumerationSucceeded = false;
      try {
        outputDevices = await invoke<DeviceInfo[]>("list_devices");
        deviceEnumerationSucceeded = true;
        if (active) {
          setDevices(outputDevices);
          setDeviceListStatus("loaded");
        }
      } catch (cause) {
        if (active) {
          setError(getErrorMessage(cause));
          setDeviceListStatus("error");
        }
      }
      if (!active) return;
      let savedDeviceId: string | null = null;
      try {
        savedDeviceId = readAudioOutputDevicePreference(window.localStorage);
      } catch {
        savedDeviceId = null;
      }
      const outputPreference = resolveAudioOutputDevicePreference(
        savedDeviceId,
        outputDevices,
        deviceEnumerationSucceeded,
      );
      try {
        const snapshot = await invoke<MixerSnapshot>("select_device", {
          deviceId: outputPreference.deviceId,
        });
        if (active) {
          setMixer(snapshot);
          setEngineConnected(true);
          if (outputPreference.savedDeviceUnavailable) {
            setError(
              "The saved output device is unavailable. System default is selected.",
            );
          }
        }
      } catch (cause) {
        if (!active) return;
        if (outputPreference.deviceId !== "default") {
          try {
            const snapshot = await invoke<MixerSnapshot>("select_device", {
              deviceId: "default",
            });
            if (active) {
              setMixer(snapshot);
              setEngineConnected(true);
              setError(
                "The saved output device could not be opened. System default is selected.",
              );
            }
          } catch (fallbackCause) {
            if (active) {
              setOutputErrorMessage(
                `The saved output device and system default could not be opened. ${getErrorMessage(fallbackCause)}`,
              );
            }
          }
        } else if (active) {
          setOutputErrorMessage(getErrorMessage(cause));
        }
      }
      if (active) void pollSnapshot();
    };

    void initialize();
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, []);

  useEffect(() => {
    if (loadingDeck === null) {
      setLoadProgress(null);
      return;
    }
    let active = true;
    let timer = 0;
    const poll = async () => {
      try {
        const progress = await invoke<DeckLoadProgress | null>(
          "deck_load_progress",
          {
            deck: loadingDeck,
          },
        );
        if (active) setLoadProgress(progress);
      } catch {
        if (active) setLoadProgress(null);
      }
      if (active) timer = window.setTimeout(() => void poll(), 200);
    };
    void poll();
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [loadingDeck]);

  const cancelDeckLoad = (deck: DeckId) => {
    void invoke("cancel_deck_load", { deck }).catch((cause) =>
      setError(getErrorMessage(cause)),
    );
  };

  const runMixerCommand = (command: string, args: Record<string, unknown>) => {
    const isOutputCommand = command === "select_device";
    setError("");
    if (isOutputCommand) setOutputErrorMessage("");
    const ready =
      command === "set_playing" &&
      args.playing === true &&
      !mixer.selected_device
        ? invoke("select_device", { deviceId: "default" })
        : Promise.resolve();
    void ready
      .then(() => invoke<MixerSnapshot>(command, args))
      .then((snapshot) => {
        setMixer(snapshot);
        if (isOutputCommand) {
          setOutputErrorMessage("");
          const deviceId = args.deviceId;
          if (typeof deviceId === "string") {
            let saved = false;
            try {
              saved = saveAudioOutputDevicePreference(
                window.localStorage,
                deviceId,
              );
            } catch {
              saved = false;
            }
            if (!saved) {
              setError(
                "Output is selected, but its preference could not be saved for the next launch.",
              );
            }
          }
        }
      })
      .catch((cause) => {
        const message = getErrorMessage(cause);
        if (isOutputCommand) setOutputErrorMessage(message);
        else setError(message);
      });
  };

  const changeDeckPitch: PitchChange = async (deck, sourceTrackId, percent) => {
    try {
      const snapshot = await invoke<MixerSnapshot>("set_deck_pitch", {
        deck,
        sourceTrackId,
        percent,
      });
      setMixer(snapshot);
    } catch (cause) {
      setError(getErrorMessage(cause));
      throw cause;
    }
  };

  const loadTrack = async (deck: DeckId) => {
    setLoadingDeck(deck);
    setError("");
    try {
      const snapshot = await invokeNativeTrackPicker(deck);
      setMixer(snapshot);
    } catch (cause) {
      setError(getErrorMessage(cause));
    } finally {
      setLoadingDeck(null);
    }
  };

  const loadLibraryTrack = async (
    trackId: string,
    deck: DeckId,
    title: string,
  ) => {
    setLoadingLibraryTrack({ trackId, title, deck });
    setLoadingDeck(deck);
    setError("");
    try {
      const snapshot = await invoke<MixerSnapshot>("load_library_track", {
        trackId,
        deck,
      });
      setMixer(snapshot);
      rememberDeckPresentation(snapshot, deck, trackId, title);
      setFocusedDeck(deck);
      return true;
    } catch (cause) {
      setError(getErrorMessage(cause));
      return false;
    } finally {
      setLoadingLibraryTrack(null);
      setLoadingDeck(null);
    }
  };

  const loadPreparedMarker = async (
    trackId: string,
    title: string,
    kind: "cue" | "loop",
    markerId: number,
    deck: DeckId,
  ) => {
    setLoadingLibraryTrack({ trackId, title, deck });
    setLoadingDeck(deck);
    setError("");
    try {
      const request = createPreparedMarkerLoadCommand({
        trackId,
        deck,
        kind,
        markerId,
      });
      const snapshot = await invoke<MixerSnapshot>(
        request.command,
        request.args,
      );
      setMixer(snapshot);
      rememberDeckPresentation(snapshot, deck, trackId, title);
      setFocusedDeck(deck);
      return true;
    } catch (cause) {
      setError(getErrorMessage(cause));
      return false;
    } finally {
      setLoadingLibraryTrack(null);
      setLoadingDeck(null);
    }
  };

  const refreshDevices = async () => {
    setDeviceListStatus("loading");
    setError("");
    try {
      setDevices(await invoke<DeviceInfo[]>("list_devices"));
      setDeviceListStatus("loaded");
    } catch (cause) {
      setError(getErrorMessage(cause));
      setDeviceListStatus("error");
    }
  };

  const setDeckControl = (
    deckIndex: DeckId,
    control: DeckControlId,
    requestedValue: number,
  ) => {
    const limits = DECK_CONTROL_LIMITS[control];
    const value = Math.max(limits.min, Math.min(limits.max, requestedValue));
    runMixerCommand("set_deck_control", {
      deck: deckIndex,
      gain: control === "gain" ? value : null,
      low: control === "low" ? value : null,
      mid: control === "mid" ? value : null,
      high: control === "high" ? value : null,
    });
  };

  const dispatchCommand: CommandDispatcher = (command: AppCommand) => {
    switch (command.id) {
      case "deck.focus":
        setFocusedDeck(command.payload.deck);
        break;
      case "deck.playPause": {
        const deck = command.payload.deck === 0 ? mixer.deck_a : mixer.deck_b;
        if (!deck.loaded || loadingDeck === command.payload.deck) {
          setError(
            `Load a WAV into Deck ${command.payload.deck === 0 ? "A" : "B"} before using transport shortcuts.`,
          );
          return;
        }
        runMixerCommand("set_playing", {
          deck: command.payload.deck,
          playing: !deck.playing,
        });
        break;
      }
      case "deck.stop": {
        const deck = command.payload.deck === 0 ? mixer.deck_a : mixer.deck_b;
        if (!deck.loaded || loadingDeck === command.payload.deck) {
          setError(
            `Load a WAV into Deck ${command.payload.deck === 0 ? "A" : "B"} before stopping it.`,
          );
          return;
        }
        runMixerCommand("stop_track", { deck: command.payload.deck });
        break;
      }
      case "deck.loadTrack":
        setFocusedDeck(command.payload.deck);
        void loadTrack(command.payload.deck);
        break;
      case "deck.seekTo":
        runMixerCommand("seek_track", {
          deck: command.payload.deck,
          position: command.payload.position,
        });
        break;
      case "deck.seekBy": {
        const deck = command.payload.deck === 0 ? mixer.deck_a : mixer.deck_b;
        if (!deck.loaded) {
          setError(
            `Load a WAV into Deck ${command.payload.deck === 0 ? "A" : "B"} before seeking.`,
          );
          return;
        }
        if (deck.capabilities?.can_seek === false) {
          setError("Seeking is unavailable for this source.");
          return;
        }
        const position = Math.max(
          0,
          Math.min(
            deck.duration_seconds,
            deck.position_seconds + command.payload.delta,
          ),
        );
        runMixerCommand("seek_track", {
          deck: command.payload.deck,
          position,
        });
        break;
      }
      case "deck.setControl": {
        const {
          deck: deckIndex,
          control,
          value: requestedValue,
        } = command.payload;
        setDeckControl(deckIndex, control, requestedValue);
        break;
      }
      case "deck.adjustControl": {
        const { deck: deckIndex, control, delta } = command.payload;
        const deck = deckIndex === 0 ? mixer.deck_a : mixer.deck_b;
        setDeckControl(deckIndex, control, deck[control] + delta);
        break;
      }
      case "cue.set":
      case "cue.trigger":
      case "cue.clear":
      case "cue.rename":
      case "cue.setColor": {
        const { deck, slot, sourceTrackId } = command.payload;
        if (!sourceTrackId) {
          setError(
            `Load a WAV into Deck ${deck === 0 ? "A" : "B"} before using hot cues.`,
          );
          return;
        }
        const nativeCommand = {
          "cue.set": "set_hot_cue",
          "cue.trigger": "trigger_hot_cue",
          "cue.clear": "clear_hot_cue",
          "cue.rename": "rename_hot_cue",
          "cue.setColor": "set_hot_cue_color",
        }[command.id];
        const cueArgs: Record<string, unknown> = {
          deck,
          slot,
          sourceTrackId,
        };
        if (command.id === "cue.rename") cueArgs.name = command.payload.name;
        if (command.id === "cue.setColor")
          cueArgs.color = command.payload.color;
        runMixerCommand(nativeCommand, cueArgs);
        break;
      }
      case "loop.setIn":
      case "loop.setOut":
      case "loop.setSize":
      case "loop.release": {
        const { deck, sourceTrackId } = command.payload;
        if (!sourceTrackId) {
          setError(
            `Load a WAV into Deck ${deck === 0 ? "A" : "B"} before using manual loops.`,
          );
          return;
        }
        const nativeCommand = {
          "loop.setIn": "set_loop_in",
          "loop.setOut": "set_loop_out",
          "loop.setSize": "set_loop_size",
          "loop.release": "release_loop",
        }[command.id];
        const loopArgs: Record<string, unknown> = { deck, sourceTrackId };
        if (command.id === "loop.setSize") {
          loopArgs.sizeSeconds = command.payload.sizeSeconds;
        }
        runMixerCommand(nativeCommand, loopArgs);
        break;
      }
      case "performance.setManualBpm":
      case "performance.beatJump":
      case "performance.beginLoopRoll":
      case "performance.endLoopRoll": {
        const { deck, sourceTrackId } = command.payload;
        if (!sourceTrackId) {
          setError(
            `Load a WAV into Deck ${deck === 0 ? "A" : "B"} before using beat performance controls.`,
          );
          return;
        }
        const nativeCommand = {
          "performance.setManualBpm": "set_manual_bpm",
          "performance.beatJump": "beat_jump",
          "performance.beginLoopRoll": "begin_loop_roll",
          "performance.endLoopRoll": "end_loop_roll",
        }[command.id];
        const performanceArgs: Record<string, unknown> = {
          deck,
          sourceTrackId,
        };
        if (command.id === "performance.setManualBpm") {
          performanceArgs.bpm = command.payload.bpm;
        }
        if (
          command.id === "performance.beatJump" ||
          command.id === "performance.beginLoopRoll"
        ) {
          performanceArgs.beats = command.payload.beats;
        }
        runMixerCommand(nativeCommand, performanceArgs);
        break;
      }
      case "deck.sync":
        runMixerCommand("sync_deck", command.payload);
        break;
      case "deck.setColorFilter":
        runMixerCommand("set_deck_color_filter", {
          deck: command.payload.deck,
          amount: clampValue(command.payload.value, -1, 1),
        });
        break;
      case "mixer.setMaster":
        runMixerCommand("set_mixer", {
          master: clampValue(
            command.payload.value,
            MIXER_CONTROL_LIMITS.master.min,
            MIXER_CONTROL_LIMITS.master.max,
          ),
          crossfader: null,
        });
        break;
      case "mixer.stopAll":
        runMixerCommand("stop_all", {});
        break;
      case "mixer.adjustMaster":
        runMixerCommand("set_mixer", {
          master: clampValue(
            mixer.master_volume + command.payload.delta,
            MIXER_CONTROL_LIMITS.master.min,
            MIXER_CONTROL_LIMITS.master.max,
          ),
          crossfader: null,
        });
        break;
      case "mixer.setCrossfader":
        runMixerCommand("set_mixer", {
          master: null,
          crossfader: clampValue(
            command.payload.value,
            MIXER_CONTROL_LIMITS.crossfader.min,
            MIXER_CONTROL_LIMITS.crossfader.max,
          ),
        });
        break;
      case "mixer.adjustCrossfader":
        runMixerCommand("set_mixer", {
          master: null,
          crossfader: clampValue(
            mixer.crossfader + command.payload.delta,
            MIXER_CONTROL_LIMITS.crossfader.min,
            MIXER_CONTROL_LIMITS.crossfader.max,
          ),
        });
        break;
      case "workspace.navigate":
        setLibraryDestination(null);
        setPage(command.payload.workspace);
        break;
      case "output.select":
        runMixerCommand("select_device", {
          deviceId: command.payload.deviceId,
        });
        break;
      case "output.refreshDevices":
        void refreshDevices();
        break;
      case "output.retry":
        runMixerCommand("select_device", {
          deviceId: mixer.selected_device ?? "default",
        });
        break;
      case "shortcuts.open":
        setShortcutOverlayOpen(true);
        break;
      default: {
        const unreachable: never = command;
        return unreachable;
      }
    }
  };
  commandDispatcherRef.current = dispatchCommand;

  useEffect(() => {
    const handleShortcut = (event: KeyboardEvent) => {
      dispatchShortcutKeydown(event, {
        bindings: shortcutBindingsRef.current,
        context: shortcutContextRef.current,
        overlayOpen: shortcutOverlayOpenRef.current,
        dispatch: commandDispatcherRef.current,
      });
    };
    window.addEventListener("keydown", handleShortcut);
    return () => window.removeEventListener("keydown", handleShortcut);
  }, []);

  const bindShortcut = (shortcutId: ShortcutId, binding: ShortcutBinding) => {
    const validation = validateShortcutBinding(
      shortcutId,
      binding,
      effectiveShortcutBindings,
      shortcutPlatform,
    );
    if (validation) {
      setShortcutPreferenceMessage(validation);
      return validation;
    }
    const nextOverrides = { ...shortcutOverrides, [shortcutId]: binding };
    try {
      const saveError = saveShortcutOverrides(
        window.localStorage,
        nextOverrides,
      );
      if (saveError) {
        setShortcutPreferenceMessage(saveError);
        return saveError;
      }
    } catch {
      const saveError =
        "Shortcut settings could not be saved. Check local app storage and retry.";
      setShortcutPreferenceMessage(saveError);
      return saveError;
    }
    setShortcutOverrides(nextOverrides);
    setShortcutPreferenceMessage(null);
    return null;
  };

  const resetShortcuts = () => {
    try {
      const saveError = saveShortcutOverrides(window.localStorage, {});
      if (saveError) {
        setShortcutPreferenceMessage(saveError);
        return;
      }
    } catch {
      setShortcutPreferenceMessage(
        "Shortcut settings could not be saved. Check local app storage and retry.",
      );
      return;
    }
    setShortcutOverrides({});
    setShortcutPreferenceMessage(null);
  };

  const selectedDeviceName = devices.find(
    (device) => device.id === mixer.selected_device,
  )?.name;
  const outputSummary =
    selectedDeviceName ||
    (mixer.selected_device === "default"
      ? "System default output"
      : mixer.selected_device
        ? "Current selection"
        : deviceListStatus === "loading"
          ? "Checking output devices…"
          : deviceListStatus === "error"
            ? "Output device list unavailable"
            : devices.length === 0
              ? "No output device listed"
              : "No output selected");

  const openLibraryTrack = (track: GlobalSearchTrack) => {
    setLibraryDestination((previous) => ({
      track,
      request: (previous?.request ?? 0) + 1,
    }));
    setPage("library");
  };

  const openBridge = () => {
    setLibraryDestination((previous) => ({
      view: "bridge",
      request: (previous?.request ?? 0) + 1,
    }));
    setPage("library");
  };

  return (
    <>
      <AppShell
        page={page}
        onNavigate={(workspace) =>
          dispatchCommand({ id: "workspace.navigate", payload: { workspace } })
        }
        devices={devices}
        selectedDevice={mixer.selected_device}
        onSelectDevice={(deviceId) =>
          dispatchCommand({ id: "output.select", payload: { deviceId } })
        }
        engineConnected={engineConnected}
        onShortcuts={() =>
          dispatchCommand({ id: "shortcuts.open", payload: {} })
        }
        shortcutHelpHint={shortcutText("openShortcutHelp")}
        search={
          <GlobalSearch
            onNavigate={(workspace) =>
              dispatchCommand({
                id: "workspace.navigate",
                payload: { workspace },
              })
            }
            onTrack={openLibraryTrack}
          />
        }
        player={
          <GlobalPlayer
            mixer={mixer}
            deckId={focusedDeck}
            loadingDeck={loadingDeck}
            onCommand={dispatchCommand}
            queue={playerQueue}
            onLoadQueuedTrack={(id, title) =>
              loadLibraryTrack(id, focusedDeck, title)
            }
          />
        }
      >
        <main className="main-content" id="workspace">
          <div className="page-heading">
            <div>
              <p className="eyebrow">
                {page === "connect"
                  ? "LOCAL CONNECTIONS"
                  : page === "home"
                    ? "YOUR WORKSPACE"
                    : page === "stage"
                      ? "LIVE PERFORMANCE"
                      : page === "preparation"
                        ? "LOCAL TRACK PREPARATION"
                        : page === "library"
                          ? "YOUR LOCAL MUSIC"
                          : page === "studio"
                            ? "STUDIO WORKSPACE"
                            : page === "settings"
                              ? "PREFERENCES"
                              : "DJ PERFORMANCE"}
              </p>
              <h1>
                {page === "connect"
                  ? "Connect"
                  : page === "home"
                    ? "Home"
                    : page === "dj"
                      ? "DJ Workspace"
                      : page === "library"
                        ? "Music Library"
                        : page === "preparation"
                          ? "Track Preparation"
                          : page === "studio"
                            ? "Studio Mixer"
                            : page === "stage"
                              ? "Stage"
                              : "Settings"}
              </h1>
            </div>
            <div className="page-context">
              <span className="m1-pill">
                {page === "connect"
                  ? "AUDIO + IMPORTS"
                  : page === "home"
                    ? "LOCAL FIRST"
                    : page === "library"
                      ? "LOCAL CATALOG"
                      : page === "stage"
                        ? "LIVE · TWO DECKS"
                        : page === "preparation"
                          ? "LOCAL WAV ANALYSIS"
                          : page === "studio"
                            ? "M1 · SHARED MIXER STATE"
                            : page === "settings"
                              ? "AUDIO + SHORTCUTS"
                              : "M1 · TWO DECKS"}
              </span>
              <span className="output-summary">Output: {outputSummary}</span>
            </div>
          </div>

          <CommandErrorBanner
            error={error}
            outputError={mixer.output_error}
            outputErrorMessage={outputErrorMessage}
            onRetry={() => dispatchCommand({ id: "output.retry", payload: {} })}
            onRefresh={() =>
              dispatchCommand({ id: "output.refreshDevices", payload: {} })
            }
          />

          {page === "home" && (
            <HomeWorkspace
              decks={[mixer.deck_a, mixer.deck_b]}
              queue={playerQueue}
              loading={loadingDeck}
              onNavigate={(workspace) =>
                dispatchCommand({
                  id: "workspace.navigate",
                  payload: { workspace },
                })
              }
              onTrack={openLibraryTrack}
              onLoadTrack={loadLibraryTrack}
              onSetup={() => setSetupOpen(true)}
              setupSuggested={setupStatus === "new"}
            />
          )}

          {page === "dj" && (
            <div className="dj-workspace">
              <section
                className="performance-overview"
                aria-label="Deck waveform overview"
              >
                {([0, 1] as const).map((deckIndex) => (
                  <div className="overview-lane" key={deckIndex}>
                    <span
                      className={`overview-label ${deckIndex === 0 ? "lime" : "cyan"}`}
                    >
                      Deck {deckIndex === 0 ? "A" : "B"}
                    </span>
                    <Waveform
                      deck={deckIndex === 0 ? mixer.deck_a : mixer.deck_b}
                      deckIndex={deckIndex}
                    />
                  </div>
                ))}
              </section>
              <div className="dj-grid">
                <DeckPanel
                  deck={mixer.deck_a}
                  presentation={deckPresentations[0] ?? undefined}
                  referenceDeck={mixer.deck_b}
                  deckIndex={0}
                  loading={loadingDeck === 0}
                  outputSelected={Boolean(mixer.selected_device)}
                  loadProgress={loadingDeck === 0 ? loadProgress : null}
                  onCancelLoad={() => cancelDeckLoad(0)}
                  focused={focusedDeck === 0}
                  shortcutText={shortcutText}
                  onCommand={dispatchCommand}
                  onPitchChange={changeDeckPitch}
                />
                <MixerConsole
                  mixer={mixer}
                  shortcutText={shortcutText}
                  onCommand={dispatchCommand}
                />
                <DeckPanel
                  deck={mixer.deck_b}
                  presentation={deckPresentations[1] ?? undefined}
                  referenceDeck={mixer.deck_a}
                  deckIndex={1}
                  loading={loadingDeck === 1}
                  outputSelected={Boolean(mixer.selected_device)}
                  loadProgress={loadingDeck === 1 ? loadProgress : null}
                  onCancelLoad={() => cancelDeckLoad(1)}
                  focused={focusedDeck === 1}
                  shortcutText={shortcutText}
                  onCommand={dispatchCommand}
                  onPitchChange={changeDeckPitch}
                />
              </div>
              <DjCatalogBrowser
                loadingDeck={loadingDeck}
                onLoadTrack={loadLibraryTrack}
                onOpenLibrary={() =>
                  dispatchCommand({
                    id: "workspace.navigate",
                    payload: { workspace: "library" },
                  })
                }
              >
                <QuickCrateBrowser
                  mixer={mixer}
                  loadingDeck={loadingDeck}
                  onLoad={(deck) =>
                    dispatchCommand({ id: "deck.loadTrack", payload: { deck } })
                  }
                />
              </DjCatalogBrowser>
            </div>
          )}

          {(page === "library" || page === "preparation") && (
            <MusicLibrary
              key={libraryDestination?.request ?? 0}
              initialSelection={libraryDestination?.track}
              initialView={libraryDestination?.view}
              workspace={page}
              loadingDeck={loadingDeck}
              loadingTrack={loadingLibraryTrack}
              onLoadTrack={(trackId, deck, trackTitle) =>
                loadLibraryTrack(trackId, deck, trackTitle)
              }
              onQueueTrack={playerQueue.add}
              onLoadPreparedMarker={loadPreparedMarker}
              onAddStudioTrack={studioArrangement.addTrack}
            />
          )}

          {page === "studio" && (
            <StudioWorkspace
              mixer={mixer}
              onCommand={dispatchCommand}
              arrangement={studioArrangement}
            />
          )}

          {page === "stage" && (
            <StageWorkspace
              mixer={mixer}
              connected={engineConnected}
              loading={loadingDeck}
              queue={playerQueue}
              outputLabel={outputSummary}
              onCommand={dispatchCommand}
              onLoadTrack={loadLibraryTrack}
            />
          )}

          {page === "connect" && (
            <ConnectWorkspace
              devices={devices}
              selectedDevice={mixer.selected_device}
              status={deviceListStatus}
              outputError={mixer.output_error || Boolean(outputErrorMessage)}
              onCommand={dispatchCommand}
              onOpenBridge={openBridge}
            />
          )}

          {page === "settings" && (
            <SettingsWorkspace
              onSetup={() => setSetupOpen(true)}
              appearance={appearance}
              onShortcuts={() =>
                dispatchCommand({ id: "shortcuts.open", payload: {} })
              }
            >
              <AudioSettings
                devices={devices}
                deviceListStatus={deviceListStatus}
                selectedDevice={mixer.selected_device}
                outputError={mixer.output_error}
                masterMeter={mixer.master_meter}
                onSelectDevice={(deviceId) =>
                  dispatchCommand({
                    id: "output.select",
                    payload: { deviceId },
                  })
                }
                onRefresh={() =>
                  dispatchCommand({ id: "output.refreshDevices", payload: {} })
                }
                onRetry={() =>
                  dispatchCommand({ id: "output.retry", payload: {} })
                }
              />
            </SettingsWorkspace>
          )}
        </main>
      </AppShell>
      {setupOpen && (
        <SetupGuide
          step={setupStep}
          onStepChange={setSetupStep}
          onClose={() => setSetupOpen(false)}
          onFinish={(status) => {
            saveSetupStatus(status);
            setSetupStatus(status);
            setSetupStep(0);
            setSetupOpen(false);
          }}
          onNavigate={(workspace) =>
            dispatchCommand({
              id: "workspace.navigate",
              payload: { workspace },
            })
          }
        />
      )}
      {shortcutOverlayOpen && (
        <ShortcutOverlay
          bindings={effectiveShortcutBindings}
          platform={shortcutPlatform}
          warning={shortcutPreferenceMessage}
          onClose={() => setShortcutOverlayOpen(false)}
          onBind={bindShortcut}
          onReset={resetShortcuts}
        />
      )}
    </>
  );
}

export function CommandErrorBanner({
  error,
  outputError,
  outputErrorMessage,
  onRetry,
  onRefresh,
}: {
  error: string;
  outputError: boolean;
  outputErrorMessage: string;
  onRetry: () => void;
  onRefresh: () => void;
}) {
  return (
    <>
      {error && (
        <div className="error-banner" role="alert">
          <span>{error}</span>
        </div>
      )}
      {(outputError || outputErrorMessage) && (
        <div className="error-banner" role="alert">
          <span>
            {outputErrorMessage ||
              "Audio output stopped. Re-select an output device to retry."}
          </span>
          <button type="button" onClick={onRetry}>
            Retry output
          </button>
          <button type="button" onClick={onRefresh}>
            Refresh devices
          </button>
        </div>
      )}
    </>
  );
}

export function invokeNativeTrackPicker(deck: number) {
  return invoke<MixerSnapshot>("pick_track", { deck });
}
