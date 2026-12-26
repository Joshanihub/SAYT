import { useRef, useState } from "react";

type QueuedTrack = { id: string; title: string };

const QUEUE_STORAGE_KEY = "sayt.player.queue.v1";
const MAX_QUEUE_TRACKS = 500;

function readQueue(): QueuedTrack[] {
  try {
    const saved: unknown = JSON.parse(
      window.localStorage.getItem(QUEUE_STORAGE_KEY) ?? "[]",
    );
    if (!Array.isArray(saved)) return [];
    const seen = new Set<string>();
    return saved
      .filter((entry): entry is QueuedTrack => {
        if (
          !entry ||
          typeof entry.id !== "string" ||
          !entry.id ||
          typeof entry.title !== "string" ||
          !entry.title ||
          seen.has(entry.id)
        )
          return false;
        seen.add(entry.id);
        return true;
      })
      .slice(0, MAX_QUEUE_TRACKS);
  } catch {
    return [];
  }
}

export function usePlayerQueue() {
  const [tracks, setTracks] = useState<QueuedTrack[]>(readQueue);
  const tracksRef = useRef(tracks);
  const [message, setMessage] = useState("");
  const [open, setOpen] = useState(false);

  function save(next: QueuedTrack[]) {
    tracksRef.current = next;
    setTracks(next);
    try {
      window.localStorage.setItem(QUEUE_STORAGE_KEY, JSON.stringify(next));
    } catch {
      setMessage("Queue changes could not be saved on this device.");
    }
  }

  function add(id: string, title: string) {
    if (tracksRef.current.some((track) => track.id === id)) {
      setMessage(`${title} is already in the queue.`);
      return;
    }
    if (tracksRef.current.length >= MAX_QUEUE_TRACKS) {
      setMessage("The player queue is full.");
      return;
    }
    setMessage(`Added ${title} to the queue.`);
    save([...tracksRef.current, { id, title }]);
  }

  function remove(id: string) {
    setMessage("Removed track from queue.");
    save(tracksRef.current.filter((track) => track.id !== id));
  }

  function move(index: number, direction: -1 | 1) {
    const target = index + direction;
    const current = tracksRef.current;
    if (
      index < 0 ||
      target < 0 ||
      index >= current.length ||
      target >= current.length
    )
      return;
    const next = [...current];
    [next[index], next[target]] = [next[target], next[index]];
    setMessage("Queue order updated.");
    save(next);
  }

  return { tracks, message, setMessage, open, setOpen, add, remove, move };
}

export type PlayerQueueState = ReturnType<typeof usePlayerQueue>;

export function PlayerQueuePanel({
  queue,
  deckLabel,
  deckPlaying,
  loading,
  onLoad,
}: {
  queue: PlayerQueueState;
  deckLabel: string;
  deckPlaying: boolean;
  loading: boolean;
  onLoad: (id: string, title: string) => Promise<boolean>;
}) {
  if (!queue.open) return null;
  return (
    <section className="player-queue-panel" aria-label="Player queue">
      <header>
        <div>
          <span className="global-player-kicker">LOCAL PLAYBACK</span>
          <h2>Player queue</h2>
        </div>
        <button type="button" onClick={() => queue.setOpen(false)}>
          Close
        </button>
      </header>
      <p>
        Load a queued track to Deck {deckLabel}. Playback remains under your
        control.
      </p>
      {deckPlaying && <p>Pause Deck {deckLabel} before replacing its track.</p>}
      {queue.tracks.length === 0 ? (
        <p>Use the + button in Library to add local tracks.</p>
      ) : (
        <ol>
          {queue.tracks.map((track, index) => (
            <li key={track.id}>
              <strong title={track.title}>{track.title}</strong>
              <div className="player-queue-actions">
                <button
                  type="button"
                  disabled={index === 0}
                  aria-label={`Move ${track.title} up`}
                  onClick={() => queue.move(index, -1)}
                >
                  ↑
                </button>
                <button
                  type="button"
                  disabled={index === queue.tracks.length - 1}
                  aria-label={`Move ${track.title} down`}
                  onClick={() => queue.move(index, 1)}
                >
                  ↓
                </button>
                <button
                  type="button"
                  disabled={loading || deckPlaying}
                  onClick={() =>
                    void onLoad(track.id, track.title).then((loaded) => {
                      if (loaded) queue.remove(track.id);
                    })
                  }
                >
                  Load
                </button>
                <button
                  type="button"
                  aria-label={`Remove ${track.title} from queue`}
                  onClick={() => queue.remove(track.id)}
                >
                  Remove
                </button>
              </div>
            </li>
          ))}
        </ol>
      )}
    </section>
  );
}
