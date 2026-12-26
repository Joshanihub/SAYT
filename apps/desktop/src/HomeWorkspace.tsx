import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import type { DeckId, WorkspaceId } from "./commands/commandRegistry";
import type { GlobalSearchTrack } from "./GlobalSearch";
import {
  LibraryTrackArtwork,
  type TrackArtworkPreview,
} from "./LibraryTrackArtwork";
import type { PlayerQueueState } from "./PlayerQueue";
import "./home.css";

type HomeTrack = GlobalSearchTrack & {
  artwork_available: boolean;
  missing: boolean;
  load_supported: boolean;
};

type HomePage = { items: HomeTrack[]; total: number };
type HomeDeck = { loaded: boolean; playing: boolean; filename: string };

function HomeTrackCard({
  track,
  decks,
  loading,
  onTrack,
  onLoadTrack,
}: {
  track: HomeTrack;
  decks: [HomeDeck, HomeDeck];
  loading: number | null;
  onTrack: (track: GlobalSearchTrack) => void;
  onLoadTrack: (id: string, deck: DeckId, title: string) => Promise<boolean>;
}) {
  const [preview, setPreview] = useState<TrackArtworkPreview | null>(null);
  useEffect(() => {
    if (!track.artwork_available || track.missing) return;
    let active = true;
    void invoke<string | null>("library_track_artwork", { trackId: track.id })
      .then((dataUrl) => {
        if (active)
          setPreview({
            trackId: track.id,
            status: dataUrl ? "available" : "unavailable",
            dataUrl,
          });
      })
      .catch(() => {
        if (active)
          setPreview({ trackId: track.id, status: "failed", dataUrl: null });
      });
    return () => {
      active = false;
    };
  }, [track.id, track.artwork_available, track.missing]);
  return (
    <article className="home-track-card">
      <button
        className="home-track-open"
        type="button"
        onClick={() => onTrack(track)}
      >
        <LibraryTrackArtwork
          track={track}
          preview={preview}
          onArtworkError={() =>
            setPreview({ trackId: track.id, status: "failed", dataUrl: null })
          }
        />
        <strong>{track.title}</strong>
        <span>{track.artist ?? "Unknown artist"}</span>
      </button>
      <div className="home-track-actions">
        {([0, 1] as const).map((deck) => (
          <button
            key={deck}
            type="button"
            disabled={
              loading !== null ||
              decks[deck].playing ||
              track.missing ||
              !track.load_supported
            }
            onClick={() => void onLoadTrack(track.id, deck, track.title)}
          >
            Load {deck === 0 ? "A" : "B"}
          </button>
        ))}
      </div>
      {track.missing && <small>Source file missing</small>}
      {!track.missing && !track.load_supported && (
        <small>Deck format unsupported</small>
      )}
    </article>
  );
}

export function HomeWorkspace({
  decks,
  queue,
  loading,
  onNavigate,
  onTrack,
  onLoadTrack,
  onSetup,
  setupSuggested,
}: {
  decks: [HomeDeck, HomeDeck];
  queue: PlayerQueueState;
  loading: number | null;
  onNavigate: (workspace: WorkspaceId) => void;
  onTrack: (track: GlobalSearchTrack) => void;
  onLoadTrack: (id: string, deck: DeckId, title: string) => Promise<boolean>;
  onSetup: () => void;
  setupSuggested: boolean;
}) {
  const [recent, setRecent] = useState<HomePage | null>(null);
  const [favorites, setFavorites] = useState<HomePage | null>(null);
  const [error, setError] = useState("");
  const [revision, setRevision] = useState(0);
  useEffect(() => {
    let active = true;
    setError("");
    const query = {
      search: "",
      sort: "recent",
      descending: true,
      offset: 0,
      limit: 6,
    };
    void Promise.all([
      invoke<HomePage>("library_tracks", {
        query: { ...query, filter: "all" },
      }),
      invoke<HomePage>("library_tracks", {
        query: { ...query, filter: "favorites" },
      }),
    ])
      .then(([all, saved]) => {
        if (active) {
          setRecent(all);
          setFavorites(saved);
        }
      })
      .catch(() => {
        if (active) setError("The local catalog could not be loaded.");
      });
    return () => {
      active = false;
    };
  }, [revision]);
  return (
    <section className="home-workspace" aria-label="SAYT home">
      <header className="home-hero">
        <div>
          <p className="eyebrow">YOUR MUSIC WORKSPACE</p>
          <h2>Ready for your next session</h2>
          <p>
            {recent
              ? `${recent.total} tracks in your local Library`
              : "Your local music and performance controls"}
          </p>
        </div>
        <div className="home-actions">
          {(
            [
              ["library", "Open Library"],
              ["dj", "Open DJ"],
              ["studio", "Open Studio"],
              ["stage", "Open Stage"],
            ] as const
          ).map(([id, label]) => (
            <button key={id} type="button" onClick={() => onNavigate(id)}>
              {label}
            </button>
          ))}
        </div>
      </header>
      {setupSuggested && (
        <section className="home-session" aria-label="Getting started">
          <h3>Set up SAYT</h3>
          <p>Choose music folders and an audio output when you are ready.</p>
          <button type="button" onClick={onSetup}>
            Open setup guide
          </button>
        </section>
      )}
      <section className="home-session" aria-label="Current session">
        <h3>Current session</h3>
        <div className="home-actions">
          {decks.map((deck, index) => (
            <p key={index}>
              <strong>Deck {index === 0 ? "A" : "B"}</strong> ·{" "}
              {deck.loaded
                ? `${deck.filename} · ${deck.playing ? "Playing" : "Paused"}`
                : "Empty"}
            </p>
          ))}
          <p>
            <strong>Queue</strong> · {queue.tracks.length} tracks
          </p>
        </div>
      </section>
      {error ? (
        <div role="alert">
          <p>{error}</p>
          <button
            type="button"
            onClick={() => setRevision((value) => value + 1)}
          >
            Retry catalog
          </button>
        </div>
      ) : (
        (
          [
            ["Recently added", recent],
            ["Favorites", favorites],
          ] as const
        ).map(([title, page]) => (
          <section key={title} className="home-section">
            <h3>{title}</h3>
            {!page ? (
              <p role="status">Loading local music…</p>
            ) : page.items.length === 0 ? (
              <p>
                {title === "Favorites"
                  ? "Mark tracks as favorites in Library to see them here."
                  : "Add a music folder in Library to get started."}
              </p>
            ) : (
              <div className="home-track-grid">
                {page.items.map((track) => (
                  <HomeTrackCard
                    key={track.id}
                    track={track}
                    decks={decks}
                    loading={loading}
                    onTrack={onTrack}
                    onLoadTrack={onLoadTrack}
                  />
                ))}
              </div>
            )}
          </section>
        ))
      )}
    </section>
  );
}
