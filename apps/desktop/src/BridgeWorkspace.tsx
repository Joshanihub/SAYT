import { invoke } from "@tauri-apps/api/core";
import { StagedPlaylistReview } from "./StagedPlaylistReview";
import { SoundiizHandoff } from "./SoundiizHandoff";
import { useEffect, useRef, useState, type FormEvent } from "react";
import {
  importAudiusLink,
  searchAudiusTracks,
  type AudiusPlaylist,
  type OnlineMatch,
  type OnlineTrackMetadata,
} from "./audiusMetadata";
import { OfflineOpenSubsonicBrowser } from "./OfflineOpenSubsonicBrowser";
import { SourceCollectionsBrowser } from "./SourceCollectionsBrowser";
import "./bridge.css";

const IMPORT_OPTIONS = [
  { provider: "rekordbox", label: "Import rekordbox XML" },
  { provider: "traktor", label: "Import Traktor NML / Smartlists" },
  { provider: "serato", label: "Import Serato crate" },
  { provider: "apple music", label: "Import Apple Music XML" },
  { provider: "spotify", label: "Import Spotify JSON" },
  { provider: "youtube music", label: "Import YouTube Music CSV" },
  { provider: "tidal", label: "SAYT interchange CSV (TIDAL preset)" },
  { provider: "custom csv", label: "Import other providers CSV" },
] as const;

type ProviderDescriptor = {
  id: string;
  display_name: string;
  description: string;
  features: {
    metadata_search: boolean;
    playlist_import: boolean;
    deck_playback: boolean;
  };
};

type BridgePlaylist = {
  id: string;
  provider: string;
  sourceKey: string;
  sourceName: string;
  sourceFileName: string;
  sourceHierarchy: string[] | null;
  name: string;
  itemCount: number;
  resolvedCount: number;
  sourcePresent: boolean;
  syncedAt: number;
  smartDefinition: {
    query: string | null;
    version: string | null;
    state: string;
    detail: string;
  } | null;
};

type BridgeItem = {
  key: string;
  origin: "source" | "local";
  sourceTrackId: string | null;
  sourceLocation: string | null;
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
  sourceMetadata: OnlineTrackMetadata | null;
  onlineMatch: OnlineMatch | null;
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
type FilePreview = {
  id: number;
  preview: {
    fileName: string;
    sourceServer: string | null;
    playlists: number;
    entries: number;
    existingPlaylists: number;
    matched: number;
    possible: number;
    ambiguous: number;
    unmatched: number;
    names: string[];
  };
};
type ImportPreview =
  | { kind: "file"; file: FilePreview }
  | { kind: "audius"; playlist: AudiusPlaylist };
type LibraryPlaylist = { id: string; name: string; kind: "crate" | "playlist" };
type CopySummary = {
  collectionId: string;
  name: string;
  added: number;
  alreadyPresent: number;
};
type PickerTarget = { kind: "match"; key: string } | { kind: "add" };
type LoadTrack = (id: string, deck: 0 | 1, title: string) => Promise<boolean>;
type LoadProviderTrack = (
  track: OnlineTrackMetadata,
  deck: 0 | 1,
) => Promise<boolean>;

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
  if (item.matchKind === "ambiguous")
    return "Ambiguous match · review candidates";
  if (item.matchKind === "possible") return "Possible match · review required";
  if (!item.localTrackId) return "No local match";
  if (item.missing) return "Local file missing";
  if (!item.loadSupported) return "Local format cannot load to decks";
  if (item.matchKind === "path") return "Matched by file location";
  if (item.matchKind === "metadata")
    return "Matched by title, artist and album or duration";
  if (item.matchKind === "manual") return "Match selected manually";
  return "Local track";
}

type ReviewFilter = "all" | "review" | "matched" | "unmatched";

export function matchesReviewFilter(
  item: BridgeItem,
  filter: ReviewFilter,
): boolean {
  if (filter === "all") return true;
  const matched = Boolean(
    item.localTrackId && !item.missing && item.loadSupported,
  );
  if (filter === "matched") return matched;
  if (filter === "unmatched") return !item.localTrackId;
  return !matched;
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

function OnlinePicker({
  playlistId,
  item,
  onClose,
  onSaved,
}: {
  playlistId: string;
  item: BridgeItem;
  onClose: () => void;
  onSaved: () => void;
}) {
  const [query, setQuery] = useState(item.title);
  const [search, setSearch] = useState({
    title: item.title,
    artist: item.artist,
    sourceId: item.sourceTrackId?.startsWith("audius:")
      ? item.sourceMetadata?.id
      : undefined,
    refresh: false,
    revision: 0,
  });
  const [candidates, setCandidates] = useState<OnlineMatch[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [saving, setSaving] = useState(false);
  useEffect(() => {
    const controller = new AbortController();
    setLoading(true);
    setError("");
    const load = async () => {
      try {
        const cached = search.refresh
          ? null
          : await invoke<OnlineMatch[] | null>(
              "bridge_cached_online_candidates",
              { id: playlistId, key: item.key },
            );
        if (controller.signal.aborted) return;
        if (cached !== null) {
          setCandidates(cached);
          return;
        }
        const tracks = await searchAudiusTracks(
          search.title,
          search.artist,
          controller.signal,
          search.sourceId,
        );
        if (controller.signal.aborted) return;
        const ranked = await invoke<OnlineMatch[]>(
          "bridge_save_online_candidates",
          { id: playlistId, key: item.key, tracks },
        );
        if (!controller.signal.aborted) setCandidates(ranked);
      } catch (cause) {
        if (!controller.signal.aborted) {
          setCandidates([]);
          setError(errorMessage(cause));
        }
      } finally {
        if (!controller.signal.aborted) setLoading(false);
      }
    };
    void load();
    return () => controller.abort();
  }, [playlistId, item.key, search]);
  async function select(id: string) {
    setSaving(true);
    setError("");
    try {
      await invoke("bridge_select_online_match", {
        id: playlistId,
        key: item.key,
        trackId: id,
      });
      onSaved();
      onClose();
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setSaving(false);
    }
  }
  return (
    <section className="bridge-picker" aria-label="Audius recording matches">
      <div className="bridge-line">
        <h3>Match on Audius</h3>
        <button type="button" onClick={onClose}>
          Close
        </button>
      </div>
      <p>
        Pin the correct recording to make it available for deck loading. The
        native provider checks current public-stream access and creator
        restrictions again when the track is loaded.
      </p>
      <form
        className="bridge-note"
        onSubmit={(event) => {
          event.preventDefault();
          setSearch((previous) => ({
            title: query.trim(),
            artist: null,
            sourceId: undefined,
            refresh: true,
            revision: previous.revision + 1,
          }));
        }}
      >
        <label>
          Search title or artist
          <input
            value={query}
            maxLength={256}
            onChange={(event) => setQuery(event.target.value)}
          />
        </label>
        <button type="submit" disabled={loading || !query.trim()}>
          Search Audius
        </button>
      </form>
      {loading && <p role="status">Looking for Audius metadata…</p>}
      {error && <p role="alert">{error}</p>}
      {!loading && !error && candidates.length === 0 && (
        <p>No candidates found. Try a different search.</p>
      )}
      <ul className="bridge-choices">
        {candidates.map((candidate) => (
          <li key={candidate.track.id}>
            <div>
              <strong>{candidate.track.title}</strong>
              <small>
                {candidate.track.artist ?? "Unknown artist"} ·{" "}
                {durationLabel(candidate.track.durationMs)} · {candidate.score}
                /100 · {candidate.reason}
              </small>
            </div>
            <button
              type="button"
              disabled={saving || loading}
              onClick={() => void select(candidate.track.id)}
            >
              Pin match
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}

function BridgeRow({
  item,
  sourceProvider,
  index,
  total,
  busy,
  loadingDeck,
  onAction,
  onReview,
  onReviewOnline,
  selected,
  onSelect,
  onLoad,
  onLoadProvider,
  note,
  onNoteChange,
  onNoteSaved,
}: {
  item: BridgeItem;
  sourceProvider: string;
  index: number;
  total: number;
  busy: boolean;
  loadingDeck: number | null;
  onAction: (
    command: string,
    args: Record<string, unknown>,
  ) => Promise<boolean>;
  onReview: () => void;
  onReviewOnline: () => void;
  selected: boolean;
  onSelect: () => void;
  onLoad: LoadTrack;
  onLoadProvider: LoadProviderTrack;
  note: string;
  onNoteChange: (note: string) => void;
  onNoteSaved: () => void;
}) {
  const canLoad = Boolean(
    sourceProvider !== "opensubsonic" &&
    item.localTrackId &&
    item.loadSupported &&
    !item.missing &&
    !item.hidden,
  );
  return (
    <li
      className={
        "bridge-row" +
        (item.hidden ? " bridge-row-hidden" : "") +
        (selected ? " bridge-row-selected" : "")
      }
    >
      <span className="bridge-number">{index + 1}</span>
      <div className="bridge-row-copy">
        <button
          className="bridge-select-entry"
          type="button"
          aria-pressed={selected}
          onClick={onSelect}
        >
          {item.title}
        </button>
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
        {sourceProvider === "opensubsonic" && item.origin === "source" && (
          <small>
            OpenSubsonic import
            {item.sourceTrackId
              ? ` · Song ID ${item.sourceTrackId.replace(/^opensubsonic:/, "")}`
              : ""}
            {" · License unknown · OpenSubsonic playback unavailable"}
          </small>
        )}
        {sourceProvider === "serato" && item.sourceLocation && (
          <small>Serato source path · {item.sourceLocation}</small>
        )}
        {sourceProvider === "opensubsonic" && (
          <small>
            OpenSubsonic playback is unavailable. Imported metadata cannot load
            to a deck.
          </small>
        )}
        {sourceProvider !== "opensubsonic" && item.onlineMatch && (
          <small>
            Audius metadata match ·{" "}
            {item.onlineMatch.manual
              ? "Selected manually"
              : item.onlineMatch.reason}{" "}
            · Public playback access and license are checked when loaded
          </small>
        )}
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
            {item.origin === "source" && sourceProvider !== "opensubsonic" && (
              <>
                <button type="button" disabled={busy} onClick={onReview}>
                  Review match
                </button>
                <button type="button" disabled={busy} onClick={onReviewOnline}>
                  Find Audius match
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
        {sourceProvider !== "opensubsonic" &&
          item.onlineMatch &&
          item.sourcePresent &&
          !item.hidden &&
          ([0, 1] as const).map((deck) => (
            <button
              key={`audius-${deck}`}
              type="button"
              disabled={busy || loadingDeck !== null}
              onClick={() => void onLoadProvider(item.onlineMatch!.track, deck)}
            >
              Audius · Deck {deck === 0 ? "A" : "B"}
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
  const [providers, setProviders] = useState<ProviderDescriptor[]>([]);
  const [providerError, setProviderError] = useState("");
  const [providersLoading, setProvidersLoading] = useState(true);
  const [playlists, setPlaylists] = useState<BridgePlaylist[]>([]);
  const [selected, setSelected] = useState<string | null>(null);
  const [detail, setDetail] = useState<BridgeDetail | null>(null);
  const [detailError, setDetailError] = useState("");
  const [reviewKey, setReviewKey] = useState<string | null>(null);
  const [reviewFilter, setReviewFilter] = useState<ReviewFilter>("all");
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
  const [audiusLink, setAudiusLink] = useState("");
  const [onlineProgress, setOnlineProgress] = useState("");
  const [onlineItem, setOnlineItem] = useState<BridgeItem | null>(null);
  const [importPreview, setImportPreview] = useState<ImportPreview | null>(
    null,
  );
  const previewId = useRef<number | null>(null);
  const importController = useRef<AbortController | null>(null);
  const reviewedItem = detail?.items.find((item) => item.key === reviewKey);

  useEffect(
    () => () => {
      importController.current?.abort();
      if (previewId.current !== null) {
        void invoke("bridge_cancel_export", { id: previewId.current }).catch(
          () => undefined,
        );
      }
    },
    [],
  );

  useEffect(() => {
    let active = true;
    void invoke<ProviderDescriptor[]>("list_audio_providers")
      .then((items) => {
        if (active) setProviders(items);
      })
      .catch((cause: unknown) => {
        if (active) setProviderError(errorMessage(cause));
      })
      .finally(() => {
        if (active) setProvidersLoading(false);
      });
    return () => {
      active = false;
    };
  }, []);

  async function importLink(event: FormEvent) {
    event.preventDefault();
    if (busy || !audiusLink.trim()) return;
    const controller = new AbortController();
    importController.current = controller;
    setBusy(true);
    setError("");
    setMessage("");
    try {
      const playlist = await importAudiusLink(
        audiusLink,
        controller.signal,
        setOnlineProgress,
      );
      if (controller.signal.aborted) return;
      await cancelImportPreview();
      setImportPreview({ kind: "audius", playlist });
    } catch (cause) {
      if (controller.signal.aborted) setMessage("Playlist import cancelled.");
      else setError(errorMessage(cause));
    } finally {
      importController.current = null;
      setOnlineProgress("");
      setBusy(false);
    }
  }

  async function matchPlaylistOnline() {
    if (!selected || !detail || busy) return;
    const playlistId = selected;
    const provider = detail.playlist.provider;
    const controller = new AbortController();
    importController.current = controller;
    setBusy(true);
    setError("");
    setMessage("");
    let processed = 0;
    const searches = new Map<string, OnlineTrackMetadata[]>();
    try {
      for (let offset = 0; offset < detail.total; offset += PAGE_SIZE) {
        const page = await invoke<BridgeDetail>("bridge_playlist", {
          id: playlistId,
          offset,
          limit: PAGE_SIZE,
        });
        for (const item of page.items) {
          if (controller.signal.aborted) return;
          if (item.origin !== "source" || item.hidden || !item.sourcePresent)
            continue;
          setOnlineProgress(
            `Matching Audius metadata · ${processed} entries checked`,
          );
          const cached = await invoke<OnlineMatch[] | null>(
            "bridge_cached_online_candidates",
            { id: playlistId, key: item.key },
          );
          if (cached === null) {
            const sourceId =
              provider === "audius" ? item.sourceMetadata?.id : undefined;
            const searchKey = JSON.stringify([
              item.title,
              item.artist,
              sourceId,
            ]);
            let tracks = searches.get(searchKey);
            if (!tracks) {
              tracks = await searchAudiusTracks(
                item.title,
                item.artist,
                controller.signal,
                sourceId,
              );
              if (searches.size >= 500) searches.clear();
              searches.set(searchKey, tracks);
            }
            if (controller.signal.aborted) return;
            await invoke("bridge_save_online_candidates", {
              id: playlistId,
              key: item.key,
              tracks,
            });
          }
          processed += 1;
        }
      }
      setMessage(
        `Checked ${processed} entries for Audius metadata matches. Review candidates before using them.`,
      );
    } catch (cause) {
      if (!controller.signal.aborted)
        setError(
          `Matching stopped after ${processed} entries. ${errorMessage(cause)}`,
        );
    } finally {
      if (controller.signal.aborted)
        setMessage(
          `Matching cancelled after ${processed} entries. Saved matches remain available.`,
        );
      importController.current = null;
      setOnlineProgress("");
      setBusy(false);
      setRevision((value) => value + 1);
    }
  }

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

  async function loadOnlineTrack(
    track: OnlineTrackMetadata,
    deck: 0 | 1,
  ): Promise<boolean> {
    setBusy(true);
    setError("");
    setMessage("");
    try {
      const snapshot = await invoke<{
        deck_a: { stream_state: string | null };
        deck_b: { stream_state: string | null };
      }>("load_provider_track", {
        deck,
        providerId: "audius",
        trackId: track.id,
        title: track.title,
        creator: track.artist ?? "",
        durationMs: track.durationMs,
      });
      const state =
        deck === 0
          ? snapshot.deck_a.stream_state
          : snapshot.deck_b.stream_state;
      setMessage(
        `Deck ${deck === 0 ? "A" : "B"} is resolving ${track.title} from Audius (${state ?? "starting"}). The native stream worker will reject tracks that are gated or not eligible for public playback.`,
      );
      return true;
    } catch (cause) {
      setError(errorMessage(cause));
      return false;
    } finally {
      setBusy(false);
    }
  }

  async function importFile(
    provider: (typeof IMPORT_OPTIONS)[number]["provider"],
  ) {
    setBusy(true);
    setError("");
    setMessage("");
    try {
      const file = await invoke<FilePreview | null>("bridge_preview_export", {
        provider,
      });
      if (file) {
        await cancelImportPreview();
        previewId.current = file.id;
        setImportPreview({ kind: "file", file });
      }
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  }

  async function cancelImportPreview() {
    const id = previewId.current;
    previewId.current = null;
    setImportPreview(null);
    if (id !== null)
      await invoke("bridge_cancel_export", { id }).catch(() => undefined);
  }

  async function confirmImport() {
    if (!importPreview || busy) return;
    setBusy(true);
    setError("");
    setMessage("");
    try {
      const summary =
        importPreview.kind === "file"
          ? await invoke<ImportSummary>("bridge_confirm_export", {
              id: importPreview.file.id,
            })
          : await invoke<ImportSummary>("bridge_import_audius", {
              playlist: importPreview.playlist,
            });
      if (importPreview.kind === "audius") {
        const rows = await invoke<BridgePlaylist[]>("bridge_playlists");
        const playlistId = importPreview.playlist.id;
        const imported = rows.find(
          (row) => row.provider === "audius" && row.sourceKey === playlistId,
        );
        if (imported) {
          setSelected(imported.id);
          setDetail(null);
          setOffset(0);
        }
        setAudiusLink("");
      }
      setMessage(
        "Imported " +
          summary.playlists +
          " playlists and " +
          summary.entries +
          " entries. " +
          summary.resolved +
          " have local matches.",
      );
      setRevision((value) => value + 1);
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      await cancelImportPreview();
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
            Import a playlist snapshot and organize it locally. Reimport the
            same link or export to refresh its source entries.
          </p>
          <p>
            Playlist imports retain source metadata and local organization. The
            offline OpenSubsonic browser below reads JSON files without
            connecting to a server.
          </p>
        </div>
        <div className="bridge-row-actions">
          {IMPORT_OPTIONS.map(({ provider, label }, index) => (
            <button
              key={provider}
              className={index === 0 ? "bridge-primary" : undefined}
              type="button"
              disabled={busy}
              onClick={() => void importFile(provider)}
            >
              {label}
            </button>
          ))}
        </div>
      </header>
      <details className="bridge-source-tools">
        <summary>Source browsers and import formats</summary>
        <OfflineOpenSubsonicBrowser />
        <SourceCollectionsBrowser
          onChanged={() => setRevision((value) => value + 1)}
        />
        <section aria-label="Built-in audio providers">
          <h3>Built-in audio providers</h3>
          {providersLoading && (
            <p role="status">Loading provider information…</p>
          )}
          {providerError && <p role="alert">{providerError}</p>}
          {!providersLoading && !providerError && providers.length === 0 && (
            <p>No audio providers are installed.</p>
          )}
          {providers.map((provider) => (
            <article key={provider.id}>
              <strong>{provider.display_name}</strong>
              <p>{provider.description}</p>
              <small>
                {[
                  provider.features.metadata_search && "Metadata search",
                  provider.features.playlist_import && "Playlist import",
                  provider.features.deck_playback && "Deck playback",
                ]
                  .filter(Boolean)
                  .join(" · ")}
              </small>
            </article>
          ))}
        </section>
        <form
          className="bridge-note"
          onSubmit={(event) => void importLink(event)}
        >
          <label>
            Public Audius playlist or album link
            <input
              type="url"
              value={audiusLink}
              onChange={(event) => setAudiusLink(event.target.value)}
              placeholder="https://audius.co/…"
              disabled={busy}
            />
          </label>
          <button type="submit" disabled={busy || !audiusLink.trim()}>
            Import link
          </button>
          {onlineProgress && <span role="status">{onlineProgress}</span>}
          {onlineProgress && onlineProgress !== "Saving playlist metadata…" && (
            <button
              type="button"
              onClick={() => importController.current?.abort()}
            >
              Cancel operation
            </button>
          )}
        </form>
        <details className="bridge-note">
          <summary>SAYT interchange CSV format</summary>
          <p>
            Use a UTF-8 SAYT interchange CSV with playlist_name and title
            columns. Include provider for the generic importer. The TIDAL preset
            uses the same interchange format. For Soundiiz exports, use the
            Soundiiz controls above. Optional columns are playlist_id, track_id,
            artist, album and duration_ms. Rows retain their order. Convert your
            export to this format before importing.
          </p>
          <pre>
            {
              "playlist_name,title,artist,album,duration_ms,playlist_id,track_id\nMy playlist,Track title,Artist,Album,180000,playlist-1,track-1"
            }
          </pre>
        </details>
      </details>
      {importPreview && (
        <section
          className="bridge-import-review"
          aria-label="Review playlist import"
        >
          <p className="bridge-kicker">IMPORT REVIEW</p>
          <h3>Confirm playlist import</h3>
          {importPreview.kind === "file" ? (
            <>
              <p>
                {importPreview.file.preview.fileName} ·{" "}
                {importPreview.file.preview.playlists} playlists ·{" "}
                {importPreview.file.preview.entries} entries
              </p>
              {importPreview.file.preview.sourceServer && (
                <p>Source server · {importPreview.file.preview.sourceServer}</p>
              )}
              <p>
                {importPreview.file.preview.matched} matched ·{" "}
                {importPreview.file.preview.possible} possible ·{" "}
                {importPreview.file.preview.ambiguous} ambiguous ·{" "}
                {importPreview.file.preview.unmatched} unmatched
              </p>
              {importPreview.file.preview.names.length > 0 && (
                <p>
                  {importPreview.file.preview.names.join(" · ")}
                  {importPreview.file.preview.playlists > 20 ? " · …" : ""}
                </p>
              )}
              {importPreview.file.preview.existingPlaylists > 0 && (
                <p>
                  {importPreview.file.preview.existingPlaylists} playlists from
                  this source were imported before. Confirming refreshes the
                  source snapshot while retaining local organization.
                </p>
              )}
              <StagedPlaylistReview id={importPreview.file.id} />
            </>
          ) : (
            <p>
              {importPreview.playlist.name} ·{" "}
              {importPreview.playlist.tracks.length} entries. Existing imports
              of this playlist will be refreshed.
            </p>
          )}
          <div className="bridge-row-actions">
            <button
              type="button"
              className="bridge-primary"
              disabled={busy}
              onClick={() => void confirmImport()}
            >
              Confirm import
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={() => void cancelImportPreview()}
            >
              Cancel
            </button>
          </div>
        </section>
      )}
      {error && (
        <p className="bridge-error" role="alert">
          {error}
        </p>
      )}
      {message && <p role="status">{message}</p>}
      {busy && !onlineProgress && (
        <p role="status">Updating the Bridge catalog…</p>
      )}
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
                  setReviewKey(null);
                  setReviewFilter("all");
                  setPicker(null);
                  setRename(null);
                  setCopyOpen(false);
                  setOnlineItem(null);
                }}
              >
                <strong>{playlist.name}</strong>
                <small>
                  {playlist.sourceHierarchy
                    ? playlist.sourceHierarchy.join(" / ")
                    : playlist.provider}{" "}
                  · {playlist.itemCount} entries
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
                    <SoundiizHandoff
                      playlistId={detail.playlist.id}
                      name={detail.playlist.name}
                    />
                    <p>
                      Source: {detail.playlist.sourceName} ·{" "}
                      {detail.playlist.sourceFileName}
                    </p>
                    {detail.playlist.smartDefinition && (
                      <details open>
                        <summary>
                          Traktor Smartlist ·{" "}
                          {detail.playlist.smartDefinition.state.replaceAll(
                            "_",
                            " ",
                          )}
                        </summary>
                        <p>{detail.playlist.smartDefinition.detail}</p>
                        <p>
                          Expression version ·{" "}
                          {detail.playlist.smartDefinition.version || "Unknown"}
                        </p>
                        <pre>
                          {detail.playlist.smartDefinition.query ||
                            "No expression in export"}
                        </pre>
                      </details>
                    )}
                    {!detail.playlist.sourcePresent && (
                      <p>
                        Source playlist no longer appears in the export. Local
                        organization is retained.
                      </p>
                    )}
                  </div>
                  <div className="bridge-row-actions">
                    {detail.playlist.provider !== "opensubsonic" && (
                      <button
                        type="button"
                        disabled={busy}
                        onClick={() => void matchPlaylistOnline()}
                      >
                        Find Audius matches
                      </button>
                    )}
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => setRename(detail.playlist.name)}
                    >
                      Rename locally
                    </button>
                    {detail.playlist.provider !== "opensubsonic" && (
                      <>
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
                      </>
                    )}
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
                {picker?.kind === "add" && (
                  <LocalPicker
                    key="add"
                    playlistId={detail.playlist.id}
                    target={picker}
                    busy={busy}
                    onPick={(trackId) => void pickTrack(trackId)}
                    onClose={() => setPicker(null)}
                  />
                )}
                {onlineItem && (
                  <OnlinePicker
                    key={onlineItem.key}
                    playlistId={detail.playlist.id}
                    item={onlineItem}
                    onSaved={() => setRevision((value) => value + 1)}
                    onClose={() => {
                      setOnlineItem(null);
                      setRevision((value) => value + 1);
                    }}
                  />
                )}
                <div
                  className="bridge-review-filters"
                  role="group"
                  aria-label="Filter entries on this page"
                >
                  {(
                    [
                      ["all", "All"],
                      ["review", "Needs review"],
                      ["matched", "Matched"],
                      ["unmatched", "Unmatched"],
                    ] as const
                  ).map(([value, label]) => (
                    <button
                      key={value}
                      type="button"
                      aria-pressed={reviewFilter === value}
                      onClick={() => {
                        setReviewFilter(value);
                        setReviewKey(null);
                        if (picker?.kind === "match") setPicker(null);
                      }}
                    >
                      {label}
                    </button>
                  ))}
                </div>
                {detail.total === 0 ? (
                  <p>This playlist has no entries.</p>
                ) : !detail.items.some((item) =>
                    matchesReviewFilter(item, reviewFilter),
                  ) ? (
                  <p>No entries on this page match the selected filter.</p>
                ) : (
                  <ol className="bridge-list" start={offset + 1}>
                    {detail.items.map(
                      (item, index) =>
                        matchesReviewFilter(item, reviewFilter) && (
                          <BridgeRow
                            key={item.key}
                            item={item}
                            sourceProvider={detail.playlist.provider}
                            index={offset + index}
                            total={detail.total}
                            busy={busy}
                            loadingDeck={loadingDeck}
                            selected={reviewKey === item.key}
                            onSelect={() => {
                              setReviewKey(item.key);
                              if (picker?.kind === "match") setPicker(null);
                            }}
                            onLoad={onLoadTrack}
                            onLoadProvider={loadOnlineTrack}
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
                                delete updated[
                                  detail.playlist.id + ":" + item.key
                                ];
                                return updated;
                              })
                            }
                            onAction={action}
                            onReviewOnline={() => {
                              setPicker(null);
                              setOnlineItem(item);
                            }}
                            onReview={() => {
                              setReviewKey(item.key);
                              setPicker({ kind: "match", key: item.key });
                            }}
                          />
                        ),
                    )}
                  </ol>
                )}
                <div className="bridge-line">
                  <button
                    type="button"
                    disabled={offset === 0 || busy}
                    onClick={() => {
                      setDetail(null);
                      setReviewKey(null);
                      if (picker?.kind === "match") setPicker(null);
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
                      setReviewKey(null);
                      if (picker?.kind === "match") setPicker(null);
                      setOffset(offset + PAGE_SIZE);
                    }}
                  >
                    Next
                  </button>
                </div>
              </>
            )}
          </div>
          <aside className="bridge-inspector" aria-label="Match inspector">
            <h3>Match inspector</h3>
            {reviewedItem && detail ? (
              <>
                <p className="bridge-kicker">SOURCE ENTRY</p>
                <strong>{reviewedItem.title}</strong>
                <p>
                  {reviewedItem.artist || "Artist unknown"} ·{" "}
                  {reviewedItem.album || "Album unknown"}
                </p>
                <p>{durationLabel(reviewedItem.durationMs)}</p>
                <p className="bridge-match-status">
                  {matchLabel(reviewedItem)}
                </p>
                {reviewedItem.origin === "source" &&
                  detail.playlist.provider !== "opensubsonic" && (
                    <>
                      <button
                        type="button"
                        disabled={busy}
                        onClick={() =>
                          setPicker({ kind: "match", key: reviewedItem.key })
                        }
                      >
                        Review local match
                      </button>
                      {picker?.kind === "match" &&
                        picker.key === reviewedItem.key && (
                          <LocalPicker
                            key={picker.key}
                            playlistId={detail.playlist.id}
                            target={picker}
                            busy={busy}
                            onPick={(trackId) => void pickTrack(trackId)}
                            onClose={() => setPicker(null)}
                          />
                        )}
                    </>
                  )}
              </>
            ) : (
              <p>
                Select an entry to inspect its source and review a local match.
              </p>
            )}
          </aside>
        </div>
      )}
    </section>
  );
}
