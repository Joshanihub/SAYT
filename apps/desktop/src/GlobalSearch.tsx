import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { MaterialIcon } from "./MaterialIcon";
import type { WorkspaceId } from "./commands/commandRegistry";

type SearchTrack = {
  id: string;
  title: string;
  artist: string | null;
  album: string | null;
};
type SearchPage = { items: SearchTrack[] };

const WORKSPACES: { id: WorkspaceId; label: string }[] = [
  { id: "home", label: "Home" },
  { id: "dj", label: "DJ workspace" },
  { id: "library", label: "Music Library" },
  { id: "preparation", label: "Track Preparation" },
  { id: "studio", label: "Studio Mixer" },
  { id: "stage", label: "Stage performance" },
  { id: "connect", label: "Connect devices and imports" },
  { id: "settings", label: "Settings" },
];

export function GlobalSearch({
  onNavigate,
  onTrack,
}: {
  onNavigate: (workspace: WorkspaceId) => void;
  onTrack: (track: SearchTrack) => void;
}) {
  const [query, setQuery] = useState("");
  const [open, setOpen] = useState(false);
  const [tracks, setTracks] = useState<SearchTrack[]>([]);
  const [status, setStatus] = useState<"idle" | "loading" | "ready" | "error">(
    "idle",
  );
  const term = query.trim();
  const destinations = WORKSPACES.filter(({ label }) =>
    label.toLowerCase().includes(term.toLowerCase()),
  );

  useEffect(() => {
    if (!open || !term) {
      setTracks([]);
      setStatus("idle");
      return;
    }
    let active = true;
    setStatus("loading");
    const timer = window.setTimeout(() => {
      void invoke<SearchPage>("library_tracks", {
        query: {
          search: term,
          filter: "all",
          sort: "title",
          descending: false,
          offset: 0,
          limit: 8,
        },
      })
        .then((page) => {
          if (active) {
            setTracks(page.items);
            setStatus("ready");
          }
        })
        .catch(() => {
          if (active) {
            setTracks([]);
            setStatus("error");
          }
        });
    }, 180);
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [open, term]);

  const close = () => {
    setOpen(false);
    setQuery("");
  };

  return (
    <div
      className="global-search"
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget)) close();
      }}
    >
      <label>
        <MaterialIcon name="search" />
        <span className="sr-only">Search SAYT</span>
        <input
          type="search"
          placeholder="Search music or workspaces"
          maxLength={256}
          value={query}
          onFocus={() => setOpen(true)}
          onChange={(event) => {
            setQuery(event.target.value);
            setOpen(true);
          }}
          onKeyDown={(event) => {
            if (event.key === "Escape") close();
          }}
        />
      </label>
      {open && (
        <section className="global-search-results" aria-label="Search results">
          {destinations.length > 0 && <h2>Workspaces</h2>}
          {destinations.map((destination) => (
            <button
              key={destination.id}
              type="button"
              onClick={() => {
                onNavigate(destination.id);
                close();
              }}
            >
              {destination.label}
            </button>
          ))}
          {term && <h2>Local tracks</h2>}
          {term && status === "loading" && (
            <p role="status">Searching Library…</p>
          )}
          {term && status === "error" && (
            <p role="status">Library search is unavailable.</p>
          )}
          {term && status === "ready" && tracks.length === 0 && (
            <p>No matching local tracks.</p>
          )}
          {term &&
            status === "ready" &&
            tracks.map((track) => (
              <button
                key={track.id}
                type="button"
                onClick={() => {
                  onTrack(track);
                  close();
                }}
              >
                <strong>{track.title}</strong>
                <small>{track.artist ?? "Unknown artist"}</small>
              </button>
            ))}
        </section>
      )}
    </div>
  );
}

export type GlobalSearchTrack = SearchTrack;
