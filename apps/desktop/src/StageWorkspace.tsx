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

function timeLabel(seconds: number) {
  const whole = Number.isFinite(seconds) ? Math.max(0, Math.floor(seconds)) : 0;
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, "0")}`;
}

export function StageWorkspace({
  mixer,
  connected,
  loading,
  queue,
  onCommand,
  onLoadTrack,
}: {
  mixer: StageMixer;
  connected: boolean;
  loading: number | null;
  queue: PlayerQueueState;
  onCommand: CommandDispatcher;
  onLoadTrack: (id: string, deck: DeckId, title: string) => Promise<boolean>;
}) {
  const decks: [DeckId, StageDeck][] = [
    [0, mixer.deck_a],
    [1, mixer.deck_b],
  ];
  const meter = Math.max(0, Math.min(1, mixer.master_meter));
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
                : `Output ${mixer.selected_device ?? "not selected"}`}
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
          const remaining = Math.max(
            0,
            deck.duration_seconds - deck.position_seconds,
          );
          const progress =
            deck.duration_seconds > 0
              ? Math.min(1, deck.position_seconds / deck.duration_seconds)
              : 0;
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
                <span>{timeLabel(deck.position_seconds)} elapsed</span>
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
          Master level <output>{Math.round(mixer.master_volume * 100)}%</output>
          <input
            type="range"
            min={0}
            max={1}
            step={0.01}
            value={mixer.master_volume}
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
          Crossfader <output>{Math.round(mixer.crossfader * 100)}%</output>
          <input
            type="range"
            min={0}
            max={1}
            step={0.01}
            value={mixer.crossfader}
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
