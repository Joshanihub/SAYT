import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState, type FormEvent } from "react";
import "./bridge.css";

const IMPORT_OPTIONS = [
  { command: "bridge_import_rekordbox", label: "Import rekordbox XML" },
  { command: "bridge_import_traktor", label: "Import Traktor NML" },
  { command: "bridge_import_apple_music", label: "Import Apple Music XML" },
  { command: "bridge_import_spotify", label: "Import Spotify JSON" },
  { command: "bridge_import_youtube_music", label: "Import YouTube Music CSV" },
  { command: "bridge_import_tidal_csv", label: "Import Tidal CSV" },
  { command: "bridge_import_custom_csv", label: "Import other providers CSV" },
] as const;

type BridgePlaylist = {
  id: string;
  provider: string;
  sourceName: string;
  sourceFileName: string;
  name: string;
  itemCount: number;
  resolvedCount: number;
  sourcePresent: boolean;
  syncedAt: number;
};

type BridgeItem = {
  key: string;
  origin: "source" | "local";
  sourceTrackId: string | null;
  title: string;
  artist: string | null;
  album: string | null;
  durationMs: number | null;
  sourcePresent: boolean;
  localTrackId: string | null;
  matchKind: string;
  hidden: boolean;
  note: string;
  loadSupported: boolean;
  missing: boolean;
  otherProviderCount: number;
};

type BridgeDetail = {
  playlist: BridgePlaylist;
  items: BridgeItem[];
  total: number;
  offset: number;
};

type LocalTrack = {
  id: string;
  title: string;
  artist: string | null;
  album: string | null;
  load_supported: boolean;
  missing: boolean;
};

type MatchCandidate = {
  trackId: string;
  title: string;
  artist: string | null;
  album: string | null;
  reason: string;
  loadSupported: boolean;
};

type ImportSummary = { playlists: number; entries: number; resolved: number };
type LibraryPlaylist = { id: string; name: string; kind: "crate" | "playlist" };
type CopySummary = {
  collectionId: string;
  name: string;
  added: number;
  alreadyPresent: number;
};
type PickerTarget = { kind: "match"; key: string } | { kind: "add" };
type LoadTrack = (id: string, deck: 0 | 1, title: string) => Promise<boolean>;

const PAGE_SIZE = 100;

function errorMessage(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

function durationLabel(ms: number | null): string {
  if (ms === null) return "Duration unknown";
  const seconds = Math.floor(ms / 1000);
  return (
    String(Math.floor(seconds / 60)) +
    ":" +
    String(seconds % 60).padStart(2, "0")
  );
}

function matchLabel(item: BridgeItem): string {
  if (item.matchKind === "ignored") return "Ignored for matching";
  if (!item.localTrackId) return "No local match";
  if (item.missing) return "Local file missing";
  if (!item.loadSupported) return "Local format cannot load to decks";
  if (item.matchKind === "path") return "Matched by file location";
  if (item.matchKind === "metadata")
    return "Matched by title, artist and album or duration";
  if (item.matchKind === "manual") return "Match selected manually";
  return "Local track";
}

function LocalPicker({
  playlistId,
  target,
  busy,
  onPick,
  onClose,
}: {
  playlistId: string;
  target: PickerTarget;
  busy: boolean;
  onPick: (trackId: string) => void;
  onClose: () => void;
}) {
  const [search, setSearch] = useState("");
  const [choices, setChoices] = useState<MatchCandidate[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const targetKey = target.kind === "match" ? target.key : null;

  useEffect(() => {
    let active = true;
    const timer = window.setTimeout(() => {
      setLoading(true);
      setError("");
      const request =
        !search.trim() && targetKey
          ? invoke<MatchCandidate[]>("bridge_match_candidates", {
              id: playlistId,
              key: targetKey,
            })
          : invoke<{ items: LocalTrack[] }>("library_tracks", {
              query: {
                search: search.trim(),
                filter: "all",
                sort: "title",
                descending: false,
                offset: 0,
                limit: 20,
              },
            }).then(({ items }) =>
              items.map((track) => ({
                trackId: track.id,
                title: track.title,
                artist: track.artist,
                album: track.album,
                reason: track.missing ? "Local file missing" : "Library search",
                loadSupported: track.load_supported && !track.missing,
              })),
            );
      void request
        .then((rows) => {
          if (active) setChoices(rows);
        })
        .catch((cause: unknown) => {
          if (active) {
            setChoices([]);
            setError(errorMessage(cause));
          }
        })
        .finally(() => {
          if (active) setLoading(false);
        });
    }, 180);
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [playlistId, targetKey, search]);

  return (
    <section className="bridge-picker" aria-label="Choose a local track">
      <div className="bridge-line">
        <h3>
          {target.kind === "match" ? "Review local match" : "Add a local track"}
        </h3>
        <button type="button" onClick={onClose}>
          Close
        </button>
      </div>
      <label>
        Search the local Library
        <input
          type="search"
          value={search}
          maxLength={256}
          placeholder="Title, artist or album"
          onChange={(event) => setSearch(event.target.value)}
        />
      </label>
      {loading ? <p role="status">Finding local tracks…</p> : null}
      {error ? <p role="alert">{error}</p> : null}
      {!loading && !error && choices.length === 0 ? (
        <p>No candidates found. Search the Library to choose another track.</p>
      ) : null}
      <ul className="bridge-choices">
        {choices.map((choice) => (
          <li key={choice.trackId}>
            <div>
              <strong>{choice.title}</strong>
              <small>
                {choice.artist || "Artist unknown"} · {choice.reason}
              </small>
            </div>
            <button
              type="button"
              disabled={busy || choice.reason === "Local file missing"}
              onClick={() => onPick(choice.trackId)}
            >
              {target.kind === "match" ? "Use match" : "Add"}
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}

function BridgeRow({
  item,
  index,
  total,
  busy,
  loadingDeck,
  onAction,
  onReview,
  onLoad,
  note,
  onNoteChange,
  onNoteSaved,
}: {
  item: BridgeItem;
  index: number;
  total: number;
  busy: boolean;
  loadingDeck: number | null;
  onAction: (
    command: string,
    args: Record<string, unknown>,
  ) => Promise<boolean>;
  onReview: () => void;
  onLoad: LoadTrack;
  note: string;
  onNoteChange: (note: string) => void;
  onNoteSaved: () => void;
}) {
  const canLoad = Boolean(
    item.localTrackId && item.loadSupported && !item.missing && !item.hidden,
  );
  return (
    <li className={"bridge-row" + (item.hidden ? " bridge-row-hidden" : "")}>
      <span className="bridge-number">{index + 1}</span>
      <div className="bridge-row-copy">
        <strong>{item.title}</strong>
        <span>
          {item.artist || "Artist unknown"} · {item.album || "Album unknown"} ·{" "}
          {durationLabel(item.durationMs)}
        </span>
        <small className={canLoad ? "bridge-ready" : ""}>
          {matchLabel(item)}
          {item.otherProviderCount > 0
            ? " · Also matched in " +
              item.otherProviderCount +
              " other provider(s)"
            : ""}
          {!item.sourcePresent ? " · Removed from source" : ""}
          {item.hidden ? " · Hidden locally" : ""}
        </small>
        <details>
          <summary>Organize entry</summary>
          <div className="bridge-row-actions">
            <button
              type="button"
              disabled={busy || index === 0}
              onClick={() =>
                void onAction("bridge_move_item", { key: item.key, delta: -1 })
              }
            >
              Move up
            </button>
            <button
              type="button"
              disabled={busy || index + 1 >= total}
              onClick={() =>
                void onAction("bridge_move_item", { key: item.key, delta: 1 })
              }
            >
              Move down
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={() =>
                void onAction("bridge_update_item", {
                  key: item.key,
                  hidden: !item.hidden,
                  note: item.note,
                })
              }
            >
              {item.hidden ? "Restore" : "Hide locally"}
            </button>
            {item.origin === "source" && (
              <>
                <button type="button" disabled={busy} onClick={onReview}>
                  Review match
                </button>
                <button
                  type="button"
                  disabled={busy}
                  onClick={() =>
                    void onAction("bridge_retry_match", { key: item.key })
                  }
                >
                  Retry match
                </button>
                <button
                  type="button"
                  disabled={busy}
                  onClick={() =>
                    void onAction("bridge_set_match", {
                      key: item.key,
                      trackId: null,
                    })
                  }
                >
                  Ignore match
                </button>
              </>
            )}
          </div>
          <label className="bridge-note">
            Local note
            <input
              value={note}
              maxLength={512}
              onChange={(event) => onNoteChange(event.target.value)}
            />
            <button
              type="button"
              disabled={busy || note === item.note}
              onClick={() =>
                void onAction("bridge_update_item", {
                  key: item.key,
                  hidden: item.hidden,
                  note,
                }).then((saved) => {
                  if (saved) onNoteSaved();
                })
              }
            >
              Save note
            </button>
          </label>
        </details>
      </div>
      <div className="bridge-row-actions">
        {([0, 1] as const).map((deck) => (
          <button
            key={deck}
            type="button"
            disabled={!canLoad || busy || loadingDeck !== null}
            onClick={() =>
              item.localTrackId &&
              void onLoad(item.localTrackId, deck, item.title)
            }
          >
            Deck {deck === 0 ? "A" : "B"}
          </button>
        ))}
      </div>
    </li>
  );
}

export function BridgeWorkspace({
  loadingDeck,
  onLoadTrack,
  onLibraryChanged,
}: {
  loadingDeck: number | null;
  onLoadTrack: LoadTrack;
  onLibraryChanged: () => void;
}) {
  const [playlists, setPlaylists] = useState<BridgePlaylist[]>([]);
  const [selected, setSelected] = useState<string | null>(null);
  const [detail, setDetail] = useState<BridgeDetail | null>(null);
  const [detailError, setDetailError] = useState("");
  const [noteDrafts, setNoteDrafts] = useState<Record<string, string>>({});
  const [offset, setOffset] = useState(0);
  const [revision, setRevision] = useState(0);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [message, setMessage] = useState("");
  const [picker, setPicker] = useState<PickerTarget | null>(null);
  const [rename, setRename] = useState<string | null>(null);
  const [copyOpen, setCopyOpen] = useState(false);
  const [destinations, setDestinations] = useState<LibraryPlaylist[]>([]);
  const [copyTarget, setCopyTarget] = useState("new");
  const [copyName, setCopyName] = useState("");

  useEffect(() => {
    let active = true;
    void invoke<BridgePlaylist[]>("bridge_playlists")
      .then((rows) => {
        if (!active) return;
        setPlaylists(rows);
        setSelected((current) =>
          rows.some((row) => row.id === current)
            ? current
            : (rows[0]?.id ?? null),
        );
      })
      .catch((cause: unknown) => {
        if (active) setError(errorMessage(cause));
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [revision]);

  useEffect(() => {
    let active = true;
    setDetailError("");
    if (selected) {
      void invoke<BridgeDetail>("bridge_playlist", {
        id: selected,
        offset,
        limit: PAGE_SIZE,
      })
        .then((result) => {
          if (active) setDetail(result);
        })
        .catch((cause: unknown) => {
          if (active) setDetailError(errorMessage(cause));
        });
    }
    return () => {
      active = false;
    };
  }, [selected, offset, revision]);

  async function action(
    command: string,
    args: Record<string, unknown>,
  ): Promise<boolean> {
    if (!selected) return false;
    setBusy(true);
    setError("");
    setMessage("");
    try {
      await invoke(command, { id: selected, ...args });
      setRevision((value) => value + 1);
      return true;
    } catch (cause) {
      setError(errorMessage(cause));
      return false;
    } finally {
      setBusy(false);
    }
  }

  async function importFile(
    command: (typeof IMPORT_OPTIONS)[number]["command"],
  ) {
    setBusy(true);
    setError("");
    setMessage("");
    try {
      const summary = await invoke<ImportSummary | null>(command);
      if (summary) {
        setMessage(
          "Refreshed " +
            summary.playlists +
            " playlists and " +
            summary.entries +
            " source entries. " +
            summary.resolved +
            " have local matches.",
        );
        setRevision((value) => value + 1);
      }
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  }

  async function openCopy() {
    if (!detail) return;
    setBusy(true);
    setError("");
    setMessage("");
    try {
      const collections = await invoke<LibraryPlaylist[]>(
        "library_collections",
      );
      setDestinations(
        collections.filter((collection) => collection.kind === "playlist"),
      );
      setCopyTarget("new");
      setCopyName(detail.playlist.name.slice(0, 64));
      setCopyOpen(true);
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  }

  async function copyToLibrary(event: FormEvent) {
    event.preventDefault();
    if (!selected) return;
    setBusy(true);
    setError("");
    setMessage("");
    try {
      const summary = await invoke<CopySummary>("bridge_copy_to_library", {
        id: selected,
        collectionId: copyTarget === "new" ? null : copyTarget,
        newName: copyTarget === "new" ? copyName : null,
      });
      setMessage(
        `Added ${summary.added} tracks to ${summary.name}. ${summary.alreadyPresent} already present.`,
      );
      setCopyOpen(false);
      onLibraryChanged();
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  }

  async function saveName(event: FormEvent) {
    event.preventDefault();
    if (
      rename !== null &&
      (await action("bridge_rename_playlist", { name: rename }))
    )
      setRename(null);
  }

  async function pickTrack(trackId: string) {
    if (!picker) return;
    const saved =
      picker.kind === "match"
        ? await action("bridge_set_match", { key: picker.key, trackId })
        : await action("bridge_add_local_track", { trackId });
    if (saved) setPicker(null);
  }

  return (
    <section className="bridge-workspace" aria-label="Playlist Bridge">
      <header className="bridge-intro">
        <div>
          <p className="bridge-kicker">LIBRARY / BRIDGE</p>
          <h2>Playlist Bridge</h2>
          <p>
            Import a playlist snapshot and organize it locally. Refresh by
            choosing the same export again.
          </p>
          <p>
            Imports use files on this computer. Account connections and
            streaming playback are not available in this Bridge slice.
          </p>
        </div>
        <div className="bridge-row-actions">
          {IMPORT_OPTIONS.map(({ command, label }, index) => (
            <button
              key={command}
              className={index === 0 ? "bridge-primary" : undefined}
              type="button"
              disabled={busy}
              onClick={() => void importFile(command)}
            >
              {label}
            </button>
          ))}
        </div>
      </header>
      <details className="bridge-note">
        <summary>Tidal and other provider CSV format</summary>
        <p>
          Use a UTF-8 CSV with playlist_name and title columns. For other
          providers, include provider. Optional columns are playlist_id,
          track_id, artist, album and duration_ms. Rows retain their order.
          Convert your export to this format before importing.
        </p>
        <pre>
          {
            "playlist_name,title,artist,album,duration_ms,playlist_id,track_id\nMy playlist,Track title,Artist,Album,180000,playlist-1,track-1"
          }
        </pre>
      </details>
      {error && (
        <p className="bridge-error" role="alert">
          {error}
        </p>
      )}
      {message && <p role="status">{message}</p>}
      {loading ? (
        <p role="status">Loading imported playlists…</p>
      ) : (
        <div className="bridge-layout">
          <aside className="bridge-sidebar" aria-label="Imported playlists">
            <h3>Imported playlists</h3>
            {playlists.length === 0 && <p>No imported playlists yet.</p>}
            {playlists.map((playlist) => (
              <button
                key={playlist.id}
                type="button"
                disabled={busy}
                aria-pressed={selected === playlist.id}
                onClick={() => {
                  if (selected === playlist.id) return;
                  setSelected(playlist.id);
                  setDetail(null);
                  setOffset(0);
                  setPicker(null);
                  setRename(null);
                  setCopyOpen(false);
                }}
              >
                <strong>{playlist.name}</strong>
                <small>
                  {playlist.provider} · {playlist.itemCount} entries
                  {!playlist.sourcePresent ? " · Removed from source" : ""}
                </small>
              </button>
            ))}
          </aside>
          <div className="bridge-content">
            {!selected && (
              <p>
                Choose a supported playlist or library export to bring its
                entries into the Library.
              </p>
            )}
            {selected && !detail && !detailError && (
              <p role="status">Loading playlist…</p>
            )}
            {detailError && (
              <div role="alert">
                <p>{detailError}</p>
                <button
                  type="button"
                  onClick={() => setRevision((value) => value + 1)}
                >
                  Retry loading playlist
                </button>
              </div>
            )}
            {detail && (
              <>
                <div className="bridge-line">
                  <div>
                    <h3>{detail.playlist.name}</h3>
                    <p>
                      Source: {detail.playlist.sourceName} ·{" "}
                      {detail.playlist.sourceFileName}
                    </p>
                    {!detail.playlist.sourcePresent && (
                      <p>
                        Source playlist no longer appears in the export. Local
                        organization is retained.
                      </p>
                    )}
                  </div>
                  <div className="bridge-row-actions">
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => setRename(detail.playlist.name)}
                    >
                      Rename locally
                    </button>
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => setPicker({ kind: "add" })}
                    >
                      Add local track
                    </button>
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => void openCopy()}
                    >
                      Copy to Library playlist
                    </button>
                  </div>
                </div>
                {copyOpen && (
                  <form
                    className="bridge-note"
                    onSubmit={(event) => void copyToLibrary(event)}
                  >
                    <p>
                      Copy visible tracks with local matches. Unmatched entries
                      stay in Bridge. Later changes remain independent.
                    </p>
                    <label>
                      Destination playlist
                      <select
                        value={copyTarget}
                        onChange={(event) => setCopyTarget(event.target.value)}
                      >
                        <option value="new">Create a new playlist</option>
                        {destinations.map((destination) => (
                          <option key={destination.id} value={destination.id}>
                            {destination.name}
                          </option>
                        ))}
                      </select>
                    </label>
                    {copyTarget === "new" && (
                      <label>
                        New playlist name
                        <input
                          value={copyName}
                          maxLength={64}
                          onChange={(event) => setCopyName(event.target.value)}
                        />
                      </label>
                    )}
                    <button
                      type="submit"
                      disabled={
                        busy || (copyTarget === "new" && !copyName.trim())
                      }
                    >
                      Copy tracks
                    </button>
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => setCopyOpen(false)}
                    >
                      Cancel
                    </button>
                  </form>
                )}
                {rename !== null && (
                  <form
                    className="bridge-note"
                    onSubmit={(event) => void saveName(event)}
                  >
                    <label>
                      Local playlist name
                      <input
                        value={rename}
                        maxLength={64}
                        onChange={(event) => setRename(event.target.value)}
                      />
                    </label>
                    <button type="submit" disabled={busy || !rename.trim()}>
                      Save
                    </button>
                    <button type="button" onClick={() => setRename(null)}>
                      Cancel
                    </button>
                  </form>
                )}
                {picker && (
                  <LocalPicker
                    key={picker.kind === "match" ? picker.key : "add"}
                    playlistId={detail.playlist.id}
                    target={picker}
                    busy={busy}
                    onPick={(trackId) => void pickTrack(trackId)}
                    onClose={() => setPicker(null)}
                  />
                )}
                {detail.total === 0 ? (
                  <p>This playlist has no entries.</p>
                ) : (
                  <ol className="bridge-list" start={offset + 1}>
                    {detail.items.map((item, index) => (
                      <BridgeRow
                        key={item.key}
                        item={item}
                        index={offset + index}
                        total={detail.total}
                        busy={busy}
                        loadingDeck={loadingDeck}
                        onLoad={onLoadTrack}
                        note={
                          noteDrafts[detail.playlist.id + ":" + item.key] ??
                          item.note
                        }
                        onNoteChange={(note) =>
                          setNoteDrafts((drafts) => ({
                            ...drafts,
                            [detail.playlist.id + ":" + item.key]: note,
                          }))
                        }
                        onNoteSaved={() =>
                          setNoteDrafts((drafts) => {
                            const updated = { ...drafts };
                            delete updated[detail.playlist.id + ":" + item.key];
                            return updated;
                          })
                        }
                        onAction={action}
                        onReview={() =>
                          setPicker({ kind: "match", key: item.key })
                        }
                      />
                    ))}
                  </ol>
                )}
                <div className="bridge-line">
                  <button
                    type="button"
                    disabled={offset === 0 || busy}
                    onClick={() => {
                      setDetail(null);
                      setOffset(Math.max(0, offset - PAGE_SIZE));
                    }}
                  >
                    Previous
                  </button>
                  <span>
                    {detail.total ? offset + 1 : 0}–
                    {Math.min(offset + PAGE_SIZE, detail.total)} of{" "}
                    {detail.total}
                  </span>
                  <button
                    type="button"
                    disabled={offset + PAGE_SIZE >= detail.total || busy}
                    onClick={() => {
                      setDetail(null);
                      setOffset(offset + PAGE_SIZE);
                    }}
                  >
                    Next
                  </button>
                </div>
              </>
            )}
          </div>
        </div>
      )}
    </section>
  );
}
