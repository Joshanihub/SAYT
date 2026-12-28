import type { CommandDispatcher, DeckId } from "./commands/commandRegistry";
import type { PlayerQueueState } from "./PlayerQueue";
import "./stage.css";

type StageDeck = {
  loaded: boolean;
  filename: string;
  playing: boolean;
  duration_seconds: number;
  position_seconds: number;
  loop_active: boolean;
};

type StageMixer = {
  deck_a: StageDeck;
  deck_b: StageDeck;
  master_volume: number;
  crossfader: number;
  master_meter: number;
  selected_device: string | null;
  output_error: boolean;
};

const STAGE_UNIT_MAX = 1;
const STAGE_UNIT_MIN = 0;

function unitValue(value: number) {
  return Number.isFinite(value)
    ? Math.max(STAGE_UNIT_MIN, Math.min(STAGE_UNIT_MAX, value))
    : STAGE_UNIT_MIN;
}

function nonnegativeSeconds(value: number) {
  return Number.isFinite(value) ? Math.max(0, value) : 0;
}

function timeLabel(seconds: number) {
  const whole = Math.floor(nonnegativeSeconds(seconds));
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, "0")}`;
}

export function StageWorkspace({
  mixer,
  connected,
  loading,
  queue,
  outputLabel,
  onCommand,
  onLoadTrack,
}: {
  mixer: StageMixer;
  connected: boolean;
  loading: number | null;
  queue: PlayerQueueState;
  outputLabel: string;
  onCommand: CommandDispatcher;
  onLoadTrack: (id: string, deck: DeckId, title: string) => Promise<boolean>;
}) {
  const decks: [DeckId, StageDeck][] = [
    [0, mixer.deck_a],
    [1, mixer.deck_b],
  ];
  const meter = unitValue(mixer.master_meter);
  const masterVolume = unitValue(mixer.master_volume);
  const crossfader = unitValue(mixer.crossfader);
  return (
    <section className="stage-workspace" aria-label="Live performance controls">
      <header className="stage-header">
        <div>
          <p className="eyebrow">LIVE PERFORMANCE</p>
          <h2>Stage controls</h2>
          <p role="status">
            {!connected
              ? "Audio engine unavailable"
              : mixer.output_error
                ? "Audio output needs attention"
                : `Output ${outputLabel}`}
          </p>
        </div>
        <button
          className="stage-stop"
          type="button"
          disabled={!connected}
          onClick={() => onCommand({ id: "mixer.stopAll", payload: {} })}
        >
          Stop both decks
        </button>
      </header>
      <div className="stage-decks">
        {decks.map(([id, deck]) => {
          const label = id === 0 ? "A" : "B";
          const duration = nonnegativeSeconds(deck.duration_seconds);
          const rawPosition = nonnegativeSeconds(deck.position_seconds);
          const position =
            duration > 0 ? Math.min(rawPosition, duration) : rawPosition;
          const remaining = duration > 0 ? Math.max(0, duration - position) : 0;
          const progress = duration > 0 ? unitValue(position / duration) : 0;
          return (
            <article
              key={id}
              className={`stage-deck stage-deck-${label.toLowerCase()}`}
            >
              <div className="stage-deck-heading">
                <span>DECK {label}</span>
                <strong>
                  {!deck.loaded
                    ? "Empty"
                    : deck.playing
                      ? "Playing"
                      : "Stopped / paused"}
                </strong>
              </div>
              <h3>{deck.loaded ? deck.filename : "No track loaded"}</h3>
              <div
                className="stage-progress"
                role="progressbar"
                aria-label={`Deck ${label} progress`}
                aria-valuemin={0}
                aria-valuemax={100}
                aria-valuenow={Math.round(progress * 100)}
              >
                <span style={{ width: `${progress * 100}%` }} />
              </div>
              <div className="stage-time">
                <span>{timeLabel(position)} elapsed</span>
                <span>{timeLabel(remaining)} remaining</span>
              </div>
              {deck.loop_active && <p className="stage-loop">Loop active</p>}
              <div className="stage-actions">
                <button
                  type="button"
                  disabled={!connected || !deck.loaded || loading !== null}
                  onClick={() =>
                    onCommand({ id: "deck.playPause", payload: { deck: id } })
                  }
                >
                  {deck.playing ? "Pause" : "Play"} {label}
                </button>
                <button
                  type="button"
                  disabled={!connected || !deck.loaded || loading !== null}
                  onClick={() =>
                    onCommand({ id: "deck.stop", payload: { deck: id } })
                  }
                >
                  Stop {label}
                </button>
              </div>
            </article>
          );
        })}
      </div>
      <section className="stage-output" aria-label="Stage mixer">
        <label>
          Master level <output>{Math.round(masterVolume * 100)}%</output>
          <input
            type="range"
            min={0}
            max={1}
            step={0.01}
            value={masterVolume}
            disabled={!connected}
            onChange={(event) =>
              onCommand({
                id: "mixer.setMaster",
                payload: { value: Number(event.target.value) },
              })
            }
          />
        </label>
        <div>
          <span>Master peak {Math.round(meter * 100)}%</span>
          <meter min={0} max={1} value={meter} aria-label="Master peak" />
        </div>
        <label>
          Crossfader <output>{Math.round(crossfader * 100)}%</output>
          <input
            type="range"
            min={0}
            max={1}
            step={0.01}
            value={crossfader}
            disabled={!connected}
            onChange={(event) =>
              onCommand({
                id: "mixer.setCrossfader",
                payload: { value: Number(event.target.value) },
              })
            }
          />
        </label>
      </section>
      <section className="stage-set" aria-label="Performance queue">
        <h3>Performance queue</h3>
        <p>
          Load the next local track into a stopped deck. Loading leaves playback
          paused.
        </p>
        {queue.tracks.length === 0 ? (
          <p>Add tracks to the player queue from Library.</p>
        ) : (
          <ol>
            {queue.tracks.map((track) => (
              <li key={track.id}>
                <strong>{track.title}</strong>
                <div className="stage-actions">
                  {decks.map(([id, deck]) => (
                    <button
                      key={id}
                      type="button"
                      disabled={!connected || loading !== null || deck.playing}
                      onClick={() => {
                        void onLoadTrack(track.id, id, track.title).then(
                          (loaded) => {
                            if (loaded) queue.remove(track.id);
                          },
                        );
                      }}
                    >
                      Load {id === 0 ? "A" : "B"}
                    </button>
                  ))}
                </div>
              </li>
            ))}
          </ol>
        )}
      </section>
    </section>
  );
}
