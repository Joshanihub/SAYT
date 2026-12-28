import {
  DECK_CONTROL_LIMITS,
  type CommandDispatcher,
  type DeckControlId,
  type DeckId,
} from "./commands/commandRegistry";
import {
  StudioArrangement,
  type StudioArrangementState,
} from "./StudioArrangement";

type StudioDeck = {
  loaded: boolean;
  filename: string;
  playing: boolean;
  gain: number;
  low: number;
  mid: number;
  high: number;
};

export type StudioMixerSnapshot = {
  deck_a: StudioDeck;
  deck_b: StudioDeck;
  master_volume: number;
  crossfader: number;
  master_meter: number;
};

function formatGain(value: number) {
  return `${Math.round(value * 100)}%`;
}

function normalizedPeak(value: number) {
  return Number.isFinite(value) ? Math.max(0, Math.min(1, value)) : 0;
}

function formatDb(value: number) {
  return `${value > 0 ? "+" : ""}${value.toFixed(1)} dB`;
}

function sourceLabel(deck: StudioDeck) {
  return deck.loaded ? deck.filename : "No WAV loaded";
}

function ChannelStrip({
  label,
  accent,
  deck,
  deckId,
  onCommand,
}: {
  label: string;
  accent: "lime" | "cyan";
  deck: StudioDeck;
  deckId: DeckId;
  onCommand: CommandDispatcher;
}) {
  const controls: { id: DeckControlId; label: string }[] = [
    { id: "gain", label: "Gain" },
    { id: "low", label: "Low EQ" },
    { id: "mid", label: "Mid EQ" },
    { id: "high", label: "High EQ" },
  ];
  return (
    <article className={`studio-channel studio-channel-${accent}`}>
      <header className="studio-channel-header">
        <div>
          <p className="studio-channel-kicker">AUDIO TRACK</p>
          <h3>{label}</h3>
        </div>
        <span className="studio-channel-state">
          {deck.loaded ? (deck.playing ? "PLAYING" : "READY") : "EMPTY"}
        </span>
      </header>
      <p className="studio-channel-source" title={sourceLabel(deck)}>
        {sourceLabel(deck)}
      </p>
      <div
        className="studio-channel-actions"
        aria-label={`${label} channel actions`}
      >
        <button
          type="button"
          disabled={!deck.loaded}
          onClick={() =>
            onCommand({ id: "deck.playPause", payload: { deck: deckId } })
          }
        >
          {deck.playing ? "Pause" : "Play"}
        </button>
        <button
          type="button"
          disabled={!deck.loaded}
          onClick={() =>
            onCommand({ id: "deck.stop", payload: { deck: deckId } })
          }
        >
          Stop
        </button>
      </div>
      <div
        className="studio-channel-controls"
        aria-label={`${label} channel controls`}
      >
        {controls.map(({ id, label: controlLabel }) => (
          <label key={id} className="studio-range-control">
            <span>{controlLabel}</span>
            <output>
              {id === "gain" ? formatGain(deck[id]) : formatDb(deck[id])}
            </output>
            <input
              type="range"
              aria-label={`${label} ${controlLabel}`}
              min={DECK_CONTROL_LIMITS[id].min}
              max={DECK_CONTROL_LIMITS[id].max}
              step={DECK_CONTROL_LIMITS[id].step}
              value={deck[id]}
              onChange={(event) =>
                onCommand({
                  id: "deck.setControl",
                  payload: {
                    deck: deckId,
                    control: id,
                    value: Number(event.target.value),
                  },
                })
              }
            />
          </label>
        ))}
      </div>
      <footer className="studio-channel-footer">
        <span className="studio-signal-line" aria-hidden="true" />
        <span>Shared with DJ workspace</span>
      </footer>
    </article>
  );
}

export function StudioWorkspace({
  mixer,
  onCommand,
  arrangement,
}: {
  mixer: StudioMixerSnapshot;
  onCommand: CommandDispatcher;
  arrangement?: StudioArrangementState;
}) {
  const meterPercent = Math.round(normalizedPeak(mixer.master_meter) * 100);

  return (
    <section className="studio-workspace" aria-label="Studio mixing workspace">
      <header className="studio-workspace-header">
        <div>
          <p className="eyebrow">BASE MIXING WORKSPACE</p>
          <h2>Studio Mixer</h2>
          <p className="studio-workspace-description">
            A Stitch-aligned control-room foundation connected to SAYT&apos;s
            real two-deck master bus.
          </p>
        </div>
        <div className="studio-workspace-badges">
          <span className="m1-pill">M1 AUDIO</span>
          <span className="studio-badge-muted">2-DECK MASTER BUS</span>
        </div>
      </header>

      <div className="studio-honesty" role="note">
        <span className="studio-honesty-mark" aria-hidden="true">
          i
        </span>
        <div>
          <strong>Professional routing is not enabled yet.</strong>
          <span>
            This workspace exposes only the real Deck A, Deck B, and master-bus
            state. Empty inserts, per-channel meters, automation, and multitrack
            routing are intentionally unavailable.
          </span>
        </div>
      </div>

      <div
        className="studio-signal-path"
        aria-label="Current studio signal path"
      >
        <div className="studio-path-node studio-path-node-lime">
          <span>01</span>
          <strong>Deck A</strong>
          <small>{sourceLabel(mixer.deck_a)}</small>
        </div>
        <span className="studio-path-arrow" aria-hidden="true">
          →
        </span>
        <div className="studio-path-node studio-path-node-master">
          <span>BUS</span>
          <strong>Master</strong>
          <small>Shared engine master signal</small>
        </div>
        <span className="studio-path-arrow" aria-hidden="true">
          ←
        </span>
        <div className="studio-path-node studio-path-node-cyan">
          <span>02</span>
          <strong>Deck B</strong>
          <small>{sourceLabel(mixer.deck_b)}</small>
        </div>
      </div>

      <div className="studio-channel-rack">
        <ChannelStrip
          label="Deck A"
          accent="lime"
          deck={mixer.deck_a}
          deckId={0}
          onCommand={onCommand}
        />
        <ChannelStrip
          label="Deck B"
          accent="cyan"
          deck={mixer.deck_b}
          deckId={1}
          onCommand={onCommand}
        />
        <aside className="studio-master-panel" aria-label="Studio master bus">
          <header className="studio-channel-header">
            <div>
              <p className="studio-channel-kicker">MASTER BUS</p>
              <h3>SAYT OUT</h3>
            </div>
            <span className="studio-channel-state studio-channel-state-live">
              LIVE
            </span>
          </header>
          <div
            className="studio-master-meter"
            aria-label="Master output peak level"
          >
            <div className="studio-master-meter-track">
              <span style={{ width: `${meterPercent}%` }} />
            </div>
            <strong>{meterPercent}%</strong>
            <small>Engine signal peak</small>
          </div>
          <label className="studio-range-control">
            <span>Master level</span>
            <output>{formatGain(mixer.master_volume)}</output>
            <input
              type="range"
              min="0"
              max="1"
              step="0.01"
              value={mixer.master_volume}
              aria-label="Studio master level"
              onChange={(event) =>
                onCommand({
                  id: "mixer.setMaster",
                  payload: { value: Number(event.target.value) },
                })
              }
            />
          </label>
          <label className="studio-range-control">
            <span>Crossfader</span>
            <output>
              {mixer.crossfader < 0.45
                ? "A"
                : mixer.crossfader > 0.55
                  ? "B"
                  : "CENTER"}
            </output>
            <input
              type="range"
              min="0"
              max="1"
              step="0.01"
              value={mixer.crossfader}
              aria-label="Studio crossfader"
              onChange={(event) =>
                onCommand({
                  id: "mixer.setCrossfader",
                  payload: { value: Number(event.target.value) },
                })
              }
            />
          </label>
          <footer className="studio-master-footer">
            <span>A</span>
            <span>Center</span>
            <span>B</span>
          </footer>
        </aside>
      </div>
      {arrangement && <StudioArrangement arrangement={arrangement} />}
    </section>
  );
}
