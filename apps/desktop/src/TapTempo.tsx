import { useRef, useState } from "react";
import {
  createBeatPerformanceCommand,
  type CommandDispatcher,
  type DeckId,
} from "./commands/commandRegistry";

const MIN_BEAT_MS = 60_000 / 300;
const MAX_BEAT_MS = 60_000 / 30;
const MAX_TAPS = 5;

export function calculateTappedBpm(
  timestamps: readonly number[],
): number | null {
  if (timestamps.length < 2) return null;
  const intervals = timestamps
    .slice(1)
    .map((time, index) => time - timestamps[index]);
  if (
    intervals.some(
      (interval) =>
        !Number.isFinite(interval) ||
        interval < MIN_BEAT_MS ||
        interval > MAX_BEAT_MS,
    )
  )
    return null;
  const mean =
    intervals.reduce((sum, interval) => sum + interval, 0) / intervals.length;
  return Math.round((60_000 / mean) * 100) / 100;
}

export function TapTempo({
  deck,
  sourceTrackId,
  pitchPercent,
  manualBpm,
  disabled,
  onCommand,
}: {
  deck: DeckId;
  sourceTrackId: string | null;
  pitchPercent: number;
  manualBpm: number | null;
  disabled: boolean;
  onCommand: CommandDispatcher;
}) {
  const taps = useRef<number[]>([]);
  const lastSource = useRef(sourceTrackId);
  const [tappedBpm, setTappedBpm] = useState<number | null>(null);

  const tap = () => {
    if (disabled || !sourceTrackId) return;
    const now = performance.now();
    if (lastSource.current !== sourceTrackId) {
      taps.current = [];
      lastSource.current = sourceTrackId;
    }
    const previous = taps.current.at(-1);
    if (
      previous !== undefined &&
      (now - previous < MIN_BEAT_MS || now - previous > MAX_BEAT_MS)
    ) {
      taps.current = [];
    }
    taps.current = [...taps.current, now].slice(-MAX_TAPS);
    const bpm = calculateTappedBpm(taps.current);
    setTappedBpm(bpm);
    if (bpm === null) return;
    const sourceBpm = Math.round((bpm / (1 + pitchPercent / 100)) * 100) / 100;
    if (sourceBpm < 30 || sourceBpm > 300 || !Number.isFinite(sourceBpm))
      return;
    onCommand(
      createBeatPerformanceCommand(
        "setManualBpm",
        deck,
        sourceTrackId,
        sourceBpm,
      ),
    );
  };

  return (
    <div className="tap-tempo">
      <button
        type="button"
        disabled={disabled || !sourceTrackId}
        onClick={tap}
        aria-label={`Tap tempo for Deck ${deck === 0 ? "A" : "B"}`}
      >
        Tap
      </button>
      <output aria-label={`Deck ${deck === 0 ? "A" : "B"} manual tempo`}>
        {tappedBpm !== null && lastSource.current === sourceTrackId
          ? `${tappedBpm.toFixed(2)} BPM tapped`
          : manualBpm !== null
            ? `${manualBpm.toFixed(2)} BPM`
            : "— BPM"}
      </output>
    </div>
  );
}
