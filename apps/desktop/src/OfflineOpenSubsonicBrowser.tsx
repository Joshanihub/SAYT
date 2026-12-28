import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { BridgeFileReview } from "./BridgeFileReview";

type OfflineLibrary = {
  id: string;
  name: string;
  importedAt: number;
  trackCount: number;
  playlistCount: number;
};
type OfflinePlaylist = {
  id: string;
  name: string;
  declaredCount: number | null;
  entryCount: number;
  entriesLoaded: boolean;
};
type OfflineTrack = {
  libraryId: string;
  libraryName: string;
  songId: string | null;
  title: string | null;
  artist: string | null;
  album: string | null;
  durationMs: number | null;
  coverArtId: string | null;
  position: number | null;
};
type Page<T> = { items: T[]; total: number };
const PAGE_SIZE = 100;
type OfflinePreview = {
  id: number;
  target: string | null;
  preview: {
    name: string;
    serverType: string | null;
    tracks: number;
    playlists: string[];
    rows: {
      playlist: string;
      playlistId: string | null;
      position: number;
      id: string | null;
      title: string | null;
      artist: string | null;
      album: string | null;
      duplicate: boolean;
      issue: string | null;
    }[];
    total: number;
  };
};

function message(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

function duration(ms: number | null): string {
  if (ms === null) return "Unknown";
  const seconds = Math.floor(ms / 1000);
  return Math.floor(seconds / 60) + ":" + String(seconds % 60).padStart(2, "0");
}

function TrackDetails({ track }: { track: OfflineTrack }) {
  return (
    <li className="bridge-row">
      <div className="bridge-row-copy">
        <strong>
          {track.position !== null ? track.position + 1 + ". " : ""}
          {track.title || "Title unavailable"}
        </strong>
        <span>
          {track.artist || "Artist unknown"} · {track.album || "Album unknown"}
        </span>
        <small>
          {track.libraryName} ·{" "}
          {!track.songId
            ? "Missing track reference"
            : !track.title
              ? "Track metadata unavailable"
              : "Metadata only"}
        </small>
        <details>
          <summary>Track details</summary>
          <dl className="offline-metadata">
            <dt>Source</dt>
            <dd>Imported OpenSubsonic JSON · {track.libraryName}</dd>
            <dt>Song ID</dt>
            <dd>{track.songId || "Unavailable"}</dd>
            <dt>Duration</dt>
            <dd>{duration(track.durationMs)}</dd>
            <dt>Artwork ID</dt>
            <dd>{track.coverArtId || "Unknown"}</dd>
            <dt>License</dt>
            <dd>Unknown</dd>
          </dl>
        </details>
      </div>
    </li>
  );
}

export function OfflineOpenSubsonicBrowser() {
  const [libraries, setLibraries] = useState<OfflineLibrary[]>([]);
  const [libraryId, setLibraryId] = useState<string | null>(null);
  const [playlistId, setPlaylistId] = useState<string | null>(null);
  const [playlistName, setPlaylistName] = useState("");
  const [view, setView] = useState<"tracks" | "playlists">("tracks");
  const [search, setSearch] = useState("");
  const [offset, setOffset] = useState(0);
  const [revision, setRevision] = useState(0);
  const [tracks, setTracks] = useState<Page<OfflineTrack>>({
    items: [],
    total: 0,
  });
  const [playlists, setPlaylists] = useState<Page<OfflinePlaylist>>({
    items: [],
    total: 0,
  });
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [removeId, setRemoveId] = useState<string | null>(null);
  const [pending, setPending] = useState<OfflinePreview | null>(null);
  const [reviewOffset, setReviewOffset] = useState(0);
  const pendingId = useRef<number | null>(null);
  useEffect(
    () => () => {
      if (pendingId.current !== null)
        void invoke("offline_opensubsonic_cancel", {
          id: pendingId.current,
        }).catch(() => undefined);
    },
    [],
  );

  useEffect(() => {
    let active = true;
    void invoke<OfflineLibrary[]>("offline_opensubsonic_libraries")
      .then((rows) => {
        if (active) setLibraries(rows);
      })
      .catch((cause: unknown) => {
        if (active) setError(message(cause));
      });
    return () => {
      active = false;
    };
  }, [revision]);

  useEffect(() => {
    let active = true;
    setLoading(true);
    setError("");
    const timer = setTimeout(() => {
      if (view === "playlists" && !playlistId && libraryId) {
        void invoke<Page<OfflinePlaylist>>("offline_opensubsonic_playlists", {
          libraryId,
          offset,
          limit: PAGE_SIZE,
        })
          .then((page) => {
            if (active) setPlaylists(page);
          })
          .catch((cause: unknown) => {
            if (active) setError(message(cause));
          })
          .finally(() => {
            if (active) setLoading(false);
          });
      } else {
        void invoke<Page<OfflineTrack>>("offline_opensubsonic_tracks", {
          libraryId,
          playlistId,
          search,
          offset,
          limit: PAGE_SIZE,
        })
          .then((page) => {
            if (active) setTracks(page);
          })
          .catch((cause: unknown) => {
            if (active) setError(message(cause));
          })
          .finally(() => {
            if (active) setLoading(false);
          });
      }
    }, 150);
    return () => {
      active = false;
      clearTimeout(timer);
    };
  }, [libraryId, playlistId, view, search, offset, revision]);

  function selectLibrary(id: string | null) {
    setLibraryId(id);
    setPlaylistId(null);
    setPlaylistName("");
    setView("tracks");
    setSearch("");
    setOffset(0);
    setRemoveId(null);
  }

  async function importFile(target: string | null) {
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const preview = await invoke<OfflinePreview | null>(
        "offline_opensubsonic_preview",
      );
      if (preview) {
        pendingId.current = preview.id;
        setPending({ ...preview, target });
        setReviewOffset(0);
      }
    } catch (cause) {
      setError(message(cause));
    } finally {
      setBusy(false);
    }
  }

  async function updateReview(offset: number) {
    if (!pending) return;
    setBusy(true);
    setError("");
    try {
      const preview = await invoke<OfflinePreview["preview"]>(
        "offline_opensubsonic_preview_page",
        { id: pending.id, offset },
      );
      setPending({ ...pending, preview });
      setReviewOffset(offset);
    } catch (cause) {
      setError(message(cause));
    } finally {
      setBusy(false);
    }
  }

  async function finishReview(confirm: boolean) {
    if (!pending) return;
    setBusy(true);
    setError("");
    try {
      if (confirm) {
        const id = await invoke<string>("offline_opensubsonic_confirm", {
          id: pending.id,
          libraryId: pending.target,
        });
        selectLibrary(id);
        setNotice("OpenSubsonic metadata imported into the offline catalog.");
        setRevision((value) => value + 1);
      } else await invoke("offline_opensubsonic_cancel", { id: pending.id });
      pendingId.current = null;
      setPending(null);
    } catch (cause) {
      setError(message(cause));
    } finally {
      setBusy(false);
    }
  }

  async function removeLibrary(id: string) {
    setBusy(true);
    setError("");
    try {
      await invoke("offline_opensubsonic_remove", { id });
      selectLibrary(null);
      setNotice("Offline library removed. Original files were not changed.");
      setRevision((value) => value + 1);
    } catch (cause) {
      setError(message(cause));
    } finally {
      setBusy(false);
    }
  }

  const selected = libraries.find((library) => library.id === libraryId);
  const listingPlaylists = view === "playlists" && !playlistId && !!libraryId;
  const total = listingPlaylists ? playlists.total : tracks.total;

  return (
    <section
      className="bridge-picker"
      aria-label="Offline OpenSubsonic library"
    >
      <div className="bridge-line">
        <div>
          <p className="bridge-kicker">OFFLINE CATALOG</p>
          <h3>OpenSubsonic libraries</h3>
        </div>
        <button
          type="button"
          disabled={busy}
          onClick={() => void importFile(null)}
        >
          Import JSON as library
        </button>
        <BridgeFileReview
          provider="opensubsonic"
          label="Review playlist JSON in Bridge"
          onImported={() => setRevision((value) => value + 1)}
        />
      </div>
      <p>
        Browse metadata from your files. OpenSubsonic playback is unavailable
        and no server is connected.
      </p>
      {pending && (
        <section
          className="bridge-import-review"
          aria-label="Review offline OpenSubsonic import"
        >
          <h3>{pending.preview.name}</h3>
          <p>
            Source server ·{" "}
            {pending.preview.serverType || "Unknown in this snapshot"} ·
            Destination · Offline metadata catalog.
          </p>
          <p>
            {pending.preview.playlists.length} playlists ·{" "}
            {pending.preview.tracks} track metadata entries
          </p>
          <ul className="bridge-list">
            {pending.preview.rows.map((row) => (
              <li key={row.playlist + row.position} className="bridge-row">
                <div className="bridge-row-copy">
                  <strong>
                    {row.playlist}
                    {row.playlistId ? " (" + row.playlistId + ")" : ""} ·{" "}
                    {row.position + 1}. {row.title || "Title unavailable"}
                  </strong>
                  <small>
                    {row.artist || "Artist unavailable"} ·{" "}
                    {row.album || "Album unavailable"} ·{" "}
                    {row.id || "Missing song reference"}
                    {row.duplicate ? " · Duplicate source entry" : ""}
                    {row.issue ? " · " + row.issue : ""}
                  </small>
                </div>
              </li>
            ))}
          </ul>
          <div className="bridge-row-actions">
            <button
              disabled={busy || reviewOffset === 0}
              onClick={() => void updateReview(reviewOffset - 50)}
            >
              Previous
            </button>
            <span>
              {pending.preview.total ? reviewOffset + 1 : 0}–
              {Math.min(reviewOffset + 50, pending.preview.total)} of{" "}
              {pending.preview.total}
            </span>
            <button
              disabled={busy || reviewOffset + 50 >= pending.preview.total}
              onClick={() => void updateReview(reviewOffset + 50)}
            >
              Next
            </button>
            <button disabled={busy} onClick={() => void finishReview(true)}>
              Confirm import
            </button>
            <button disabled={busy} onClick={() => void finishReview(false)}>
              Cancel
            </button>
          </div>
        </section>
      )}
      <div className="bridge-layout">
        <aside className="bridge-sidebar" aria-label="Offline libraries">
          <button
            type="button"
            aria-pressed={libraryId === null}
            onClick={() => selectLibrary(null)}
          >
            All imported tracks
          </button>
          {libraries.length === 0 && (
            <p>
              No offline libraries yet. Import an OpenSubsonic JSON response to
              start.
            </p>
          )}
          {libraries.map((library) => (
            <button
              key={library.id}
              type="button"
              aria-pressed={libraryId === library.id}
              onClick={() => selectLibrary(library.id)}
            >
              <strong>{library.name}</strong>
              <small>
                {library.trackCount} tracks · {library.playlistCount} playlists
              </small>
              <small>
                Imported {new Date(library.importedAt).toLocaleDateString()}
              </small>
            </button>
          ))}
        </aside>
        <div className="bridge-content">
          <h3>{selected?.name || "All imported tracks"}</h3>
          {selected && (
            <div className="bridge-line">
              <button
                type="button"
                disabled={busy}
                onClick={() => void importFile(selected.id)}
              >
                Add JSON from this source library
              </button>
              {removeId === selected.id ? (
                <>
                  <button
                    type="button"
                    disabled={busy}
                    onClick={() => void removeLibrary(selected.id)}
                  >
                    Confirm removal
                  </button>
                  <button type="button" onClick={() => setRemoveId(null)}>
                    Cancel
                  </button>
                </>
              ) : (
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => setRemoveId(selected.id)}
                >
                  Remove offline library
                </button>
              )}
            </div>
          )}
          {removeId && (
            <p>
              Remove this library’s imported metadata from SAYT? The JSON files
              stay untouched.
            </p>
          )}
          <div className="bridge-row-actions">
            <button
              type="button"
              aria-pressed={!listingPlaylists && !playlistId}
              onClick={() => {
                setView("tracks");
                setPlaylistId(null);
                setSearch("");
                setOffset(0);
              }}
            >
              Tracks
            </button>
            <button
              type="button"
              disabled={!libraryId}
              aria-pressed={listingPlaylists}
              onClick={() => {
                setView("playlists");
                setPlaylistId(null);
                setSearch("");
                setOffset(0);
              }}
            >
              Playlists
            </button>
          </div>
          {playlistId && (
            <div className="bridge-line">
              <button
                type="button"
                onClick={() => {
                  setPlaylistId(null);
                  setSearch("");
                  setOffset(0);
                }}
              >
                Back to playlists
              </button>
              <span>
                {playlistName} · Playlist ID {playlistId}
              </span>
            </div>
          )}
          {!listingPlaylists && (
            <label className="bridge-note">
              Search imported {playlistId ? "playlist entries" : "tracks"}
              <input
                type="search"
                value={search}
                maxLength={256}
                placeholder="Title, artist, album or song ID"
                onChange={(event) => {
                  setSearch(event.target.value);
                  setOffset(0);
                }}
              />
            </label>
          )}
          {error && (
            <p role="alert" className="bridge-error">
              {error}
            </p>
          )}
          {notice && <p role="status">{notice}</p>}
          {loading ? (
            <p role="status">Loading offline catalog…</p>
          ) : (
            <>
              {listingPlaylists ? (
                <ul className="bridge-list">
                  {playlists.items.map((playlist) => (
                    <li className="bridge-row" key={playlist.id}>
                      <div className="bridge-row-copy">
                        <strong>{playlist.name}</strong>
                        <small>
                          ID · {playlist.id} ·{" "}
                          {playlist.entriesLoaded
                            ? playlist.entryCount +
                              " entries" +
                              (playlist.declaredCount !== null &&
                              playlist.declaredCount !== playlist.entryCount
                                ? " · source reports " + playlist.declaredCount
                                : "")
                            : (playlist.declaredCount === null
                                ? "Track count unknown"
                                : playlist.declaredCount + " tracks") +
                              " · import getPlaylist to browse"}
                        </small>
                      </div>
                      <button
                        type="button"
                        disabled={!playlist.entriesLoaded}
                        onClick={() => {
                          setPlaylistId(playlist.id);
                          setPlaylistName(playlist.name);
                          setSearch("");
                          setOffset(0);
                        }}
                      >
                        Open playlist
                      </button>
                    </li>
                  ))}
                </ul>
              ) : (
                <ul className="bridge-list">
                  {tracks.items.map((track, index) => (
                    <TrackDetails
                      key={
                        track.libraryId +
                        ":" +
                        (track.position ?? track.songId ?? index)
                      }
                      track={track}
                    />
                  ))}
                </ul>
              )}
              {total === 0 && (
                <p>
                  {search
                    ? "No imported tracks match your search."
                    : listingPlaylists
                      ? "No playlists imported for this library."
                      : playlistId
                        ? "This playlist has no imported entries."
                        : "No imported tracks yet."}
                </p>
              )}
              {total > 0 && (
                <div className="bridge-line">
                  <button
                    type="button"
                    disabled={offset === 0}
                    onClick={() => setOffset(Math.max(0, offset - PAGE_SIZE))}
                  >
                    Previous
                  </button>
                  <span>
                    {offset + 1}–{Math.min(offset + PAGE_SIZE, total)} of{" "}
                    {total}
                  </span>
                  <button
                    type="button"
                    disabled={offset + PAGE_SIZE >= total}
                    onClick={() => setOffset(offset + PAGE_SIZE)}
                  >
                    Next
                  </button>
                </div>
              )}
            </>
          )}
        </div>
      </div>
    </section>
  );
}
