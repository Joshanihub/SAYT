import type { CommandDispatcher } from "./commands/commandRegistry";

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
}: {
  label: string;
  accent: "lime" | "cyan";
  deck: StudioDeck;
}) {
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
      <div className="studio-insert-list" aria-label={`${label} insert slots`}>
        <span className="studio-insert-slot">M1 deck bus</span>
        <span className="studio-insert-slot studio-insert-slot-empty">
          + Insert unavailable
        </span>
      </div>
      <div
        className="studio-channel-meter"
        role="img"
        aria-label={`${label} per-channel meter unavailable`}
      >
        <div className="studio-meter-rail" aria-hidden="true">
          <span />
        </div>
        <span>Per-channel meter unavailable</span>
      </div>
      <div
        className="studio-channel-actions"
        aria-label={`${label} channel actions`}
      >
        <button type="button" disabled>
          M
        </button>
        <button type="button" disabled>
          S
        </button>
        <span className="studio-channel-pan">PAN CENTER</span>
      </div>
      <dl className="studio-channel-values">
        <div>
          <dt>GAIN</dt>
          <dd>{formatGain(deck.gain)}</dd>
        </div>
        <div>
          <dt>LOW</dt>
          <dd>{formatDb(deck.low)}</dd>
        </div>
        <div>
          <dt>MID</dt>
          <dd>{formatDb(deck.mid)}</dd>
        </div>
        <div>
          <dt>HIGH</dt>
          <dd>{formatDb(deck.high)}</dd>
        </div>
      </dl>
      <footer className="studio-channel-footer">
        <span className="studio-signal-line" aria-hidden="true" />
        <span>Controls live in DJ workspace</span>
      </footer>
    </article>
  );
}

export function StudioWorkspace({
  mixer,
  onCommand,
}: {
  mixer: StudioMixerSnapshot;
  onCommand: CommandDispatcher;
}) {
  const meterPercent = Math.round(
    Math.max(0, Math.min(1, mixer.master_meter)) * 100,
  );

  return (
    <section
      className="studio-workspace"
      aria-label="Studio professional mixing workspace"
    >
      <header className="studio-workspace-header">
        <div>
          <p className="eyebrow">PROFESSIONAL WORKSPACES</p>
          <h2>Studio Mixer</h2>
          <p className="studio-workspace-description">
            A Stitch-aligned control-room foundation connected to SAYT&apos;s
            real two-deck master bus.
          </p>
        </div>
        <div className="studio-workspace-badges">
          <span className="m1-pill">M1 BRIDGE</span>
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
          <small>Actual engine output</small>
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
        <ChannelStrip label="Deck A" accent="lime" deck={mixer.deck_a} />
        <ChannelStrip label="Deck B" accent="cyan" deck={mixer.deck_b} />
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
            <small>Real engine peak</small>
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
    </section>
  );
}
