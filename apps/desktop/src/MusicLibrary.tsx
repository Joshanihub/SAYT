import {
  useCallback,
  useEffect,
  useMemo,
  useReducer,
  useRef,
  useState,
} from "react";
import { invoke } from "@tauri-apps/api/core";
import { BridgeWorkspace } from "./BridgeWorkspace";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import {
  initialLibraryCollectionSelection,
  reduceLibraryCollectionSelection,
} from "./libraryCollectionSelection";
import {
  effectiveBpm,
  scaleBpmCorrection,
  BPM_CORRECTION_MAX,
  BPM_CORRECTION_MIN,
} from "./libraryTempo";
import { validateLibraryWaveform } from "./libraryWaveform";
import { LibraryWaveformPreview } from "./LibraryWaveformPreview";
import { AutomaticBeatgridControls } from "./AutomaticBeatgridControls";
import { AutomaticKeyControls } from "./AutomaticKeyControls";
import { AutomaticPhraseControls } from "./AutomaticPhraseControls";
import { AutomaticMarkerControls } from "./AutomaticMarkerControls";
import {
  isCurrentBeatgridTrack,
  type CandidateGrid,
} from "./libraryCandidateBeatgrid";
import {
  createLibraryCatalogQueryState,
  reduceLibraryCatalogQuery,
  type LibraryCatalogPage,
} from "./libraryCatalogQuery";
import { getLibraryBrowseEmptyState } from "./libraryBrowseState";
import { createLibraryFolderDisplayLabels } from "./libraryFolderLabels";
import {
  LibraryTrackArtwork,
  type TrackArtworkPreview,
} from "./LibraryTrackArtwork";
import { MaterialIcon } from "./MaterialIcon";
import { LibraryTrackThumbnail } from "./LibraryTrackThumbnail";
import { getLibraryRowWindow } from "./libraryRowWindow";
import { advanceTempoTapState, initialTempoTapState } from "./tempoTap";
import {
  formatPhraseTime,
  getPhraseDraftValidationMessage,
  PHRASE_SECTION_KINDS,
  PHRASE_SECTION_LABELS,
  PHRASE_SECTION_LIMIT,
  phraseTimeToMilliseconds,
  validatePhraseSections,
  type PhraseSection,
  type PhraseSectionKind,
} from "./libraryPhraseSections";
import type { PhraseAnalysis } from "./libraryPhraseProposals";
import type {
  MarkerAcceptance,
  MarkerAnalysis,
} from "./libraryMarkerSuggestions";
import {
  formatPreparationMarkerCount,
  formatPreparationTime,
  getPreparationMarkerDisplayState,
  getPreparationCueDraftError,
  getPreparationLoopDraftError,
  preparationTimeToMilliseconds,
  PREPARATION_CUE_POINT_LIMIT,
  PREPARATION_LOOP_REGION_LIMIT,
  type PreparationMarkerLoadStatus,
  validatePreparationCuePoints,
  validatePreparationLoopRegions,
  type PreparationCuePoint,
  type PreparationLoopRegion,
} from "./libraryPreparationMarkers";
import { applyTrackActionResultIfSelected } from "./libraryTrackAction";

type TrackFilter =
  "all" | "recent" | "missing" | "unanalyzed" | "favorites" | "unsupported";

type TrackRecord = {
  id: string;
  title: string;
  artist: string | null;
  album: string | null;
  duration_seconds: number | null;
  format: string;
  bpm: number | null;
  bpm_analysis_candidate: number | null;
  bpm_analysis_confidence: number | null;
  bpm_analysis_status: "estimated" | "uncertain" | null;
  bpm_correction: number | null;
  musical_key: string | null;
  path: string;
  file_size: number;
  import_state: string;
  load_supported: boolean;
  load_status: string;
  missing: boolean;
  favorite: boolean;
  duplicate_locations: number;
  artwork_available: boolean;
};

type TrackPage = LibraryCatalogPage<TrackRecord>;

type ActiveLibraryLoad = {
  trackId: string;
  title: string;
  deck: 0 | 1;
};

type Folder = {
  id: number;
  path: string;
  track_count: number;
  missing_count: number;
};

function FolderNavigationButton({
  folder,
  label,
  selected,
  onSelect,
}: {
  folder: Folder;
  label: string;
  selected: boolean;
  onSelect: () => void;
}) {
  return (
    <button
      className={`library-side-item folder-item ${selected ? "selected" : ""}`}
      type="button"
      title={folder.path}
      aria-label={`${label}, ${folder.track_count} tracks`}
      aria-description={`Folder location: ${folder.path}`}
      aria-current={selected ? "page" : undefined}
      onClick={onSelect}
    >
      <span className="folder-dot" aria-hidden="true" />
      <span className="library-side-item-name">{label}</span>
      <span className="library-side-count">{folder.track_count}</span>
    </button>
  );
}

type Collection = {
  id: string;
  name: string;
  kind: "crate" | "playlist";
  item_count: number;
};

type ScanProgress = {
  state: "scanning" | "complete" | "partial" | "cancelled" | "failed";
  roots_total: number;
  roots_done: number;
  partial_roots: number;
  files_seen: number;
  tracks_indexed: number;
  unsupported: number;
  unreadable: number;
  traversal_errors: number;
  current_file: string | null;
  message: string;
};

type BpmAnalysisProgress = {
  trackId: string;
  state:
    | "preparing"
    | "analyzing"
    | "complete"
    | "uncertain"
    | "cancelled"
    | "failed";
  processedFrames: number;
  totalFrames: number | null;
  candidateBpm: number | null;
  confidence: number | null;
  message: string;
};

type BackgroundProgress<T> = {
  active: boolean;
  progress: T | null;
};

type MusicLibraryProps = {
  initialSelection?: { id: string; title: string };
  initialView?: "bridge";
  loadingDeck: number | null;
  loadingTrack?: ActiveLibraryLoad | null;
  onLoadTrack: (
    trackId: string,
    deck: 0 | 1,
    trackTitle: string,
  ) => Promise<boolean>;
  onQueueTrack?: (trackId: string, title: string) => void;
  onAddStudioTrack?: (
    trackId: string,
    title: string,
    seconds: number | null,
  ) => boolean;
  onLoadPreparedMarker?: (
    trackId: string,
    title: string,
    kind: "cue" | "loop",
    markerId: number,
    deck: 0 | 1,
  ) => Promise<boolean>;
  workspace?: "library" | "preparation";
};

const PAGE_SIZE = 100;
const MAX_SEARCH_CHARS = 256;
const BACKGROUND_STATUS_POLL_MS = 250;
const LIBRARY_SORT_FIELDS = [
  ["title", "Title"],
  ["artist", "Artist"],
  ["album", "Album"],
  ["duration", "Duration"],
  ["bpm", "BPM"],
  ["format", "Format"],
] as const;

function formatDuration(seconds: number | null): string {
  if (seconds === null || !Number.isFinite(seconds) || seconds < 0) return "—";
  const wholeSeconds = Math.floor(seconds);
  const minutes = Math.floor(wholeSeconds / 60);
  const remainder = String(wholeSeconds % 60).padStart(2, "0");
  return `${minutes}:${remainder}`;
}

function formatFileSize(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes < 0) return "—";
  const units = ["B", "KB", "MB", "GB"];
  let size = bytes;
  let unit = 0;
  while (size >= 1024 && unit < units.length - 1) {
    size /= 1024;
    unit += 1;
  }
  return `${size.toFixed(unit === 0 ? 0 : 1)} ${units[unit]}`;
}

function errorMessage(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

export function LibraryBrowseView({
  tracks,
  loading,
  catalogError,
  search,
  filter,
  collections,
  collectionId,
  selectedFolderName,
  folderOptions,
  selectedFolderId,
  hasFolders,
  selectedTrackId,
  loadingTrack,
  artworkPreview,
  sort,
  descending,
  loadingDeck,
  onSelectFilter,
  onSelectCollection,
  onSelectFolder,
  onManageCollections,
  onSelectTrack,
  onInspectTrack,
  onArtworkError,
  onRetryArtwork,
  onSetFavorite,
  favoriteBusy,
  onLoadTrack,
  onQueueTrack,
  onAddStudioTrack,
  onSortField,
  onToggleSortDirection,
  onPageChange,
  onImportFolders,
  onClearSearch,
  onClearView,
  onRetry,
}: {
  tracks: TrackPage;
  loading: boolean;
  catalogError: string | null;
  search: string;
  filter: TrackFilter;
  collections: Collection[];
  collectionId: string | null;
  selectedFolderName: string | null;
  folderOptions: { id: number; label: string; trackCount: number }[];
  selectedFolderId: number | null;
  hasFolders: boolean;
  selectedTrackId: string | null;
  loadingTrack: ActiveLibraryLoad | null;
  artworkPreview: TrackArtworkPreview | null;
  sort: string;
  descending: boolean;
  loadingDeck: number | null;
  onSelectFilter: (filter: TrackFilter) => void;
  onSelectCollection: (collection: Collection) => void;
  onSelectFolder: (id: number) => void;
  onManageCollections: () => void;
  onSelectTrack: (trackId: string | null) => void;
  onInspectTrack: (trackId: string) => void;
  onArtworkError: (trackId: string) => void;
  onRetryArtwork: () => void;
  onSetFavorite: (trackId: string, favorite: boolean) => void;
  favoriteBusy: boolean;
  onLoadTrack: MusicLibraryProps["onLoadTrack"];
  onQueueTrack?: MusicLibraryProps["onQueueTrack"];
  onAddStudioTrack?: MusicLibraryProps["onAddStudioTrack"];
  onSortField: (field: string) => void;
  onToggleSortDirection: () => void;
  onPageChange: (offset: number) => void;
  onImportFolders: () => void;
  onClearSearch: () => void;
  onClearView: () => void;
  onRetry: () => void;
}) {
  const pageCount = Math.max(1, Math.ceil(tracks.total / PAGE_SIZE));
  const currentPage = Math.floor(tracks.offset / PAGE_SIZE) + 1;
  const activeCollection = collections.find(
    (collection) => collection.id === collectionId,
  );
  const selectedTrack = tracks.items.find(
    (track) => track.id === selectedTrackId,
  );
  const resultsRef = useRef<HTMLDivElement>(null);
  const [scrollTop, setScrollTop] = useState(0);
  const [viewportHeight, setViewportHeight] = useState(600);
  const rowWindow = getLibraryRowWindow(
    tracks.items.length,
    scrollTop,
    viewportHeight,
  );
  useEffect(() => {
    const node = resultsRef.current;
    if (!node || typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(() =>
      setViewportHeight(node.clientHeight),
    );
    observer.observe(node);
    return () => observer.disconnect();
  }, [loading, catalogError, tracks.items.length]);
  useEffect(() => {
    if (resultsRef.current) resultsRef.current.scrollTop = 0;
    setScrollTop(0);
  }, [
    tracks.offset,
    search,
    filter,
    collectionId,
    selectedFolderId,
    sort,
    descending,
  ]);
  const emptyState = getLibraryBrowseEmptyState({
    hasSearch: Boolean(search),
    filterIsAll: filter === "all",
    hasActiveCollection: activeCollection !== undefined,
    hasSelectedFolder: selectedFolderName !== null,
    hasFolders,
  });
  const filters: { id: TrackFilter; label: string }[] = [
    { id: "all", label: "All music" },
    { id: "recent", label: "Recently added" },
    { id: "favorites", label: "Favorites" },
    { id: "unanalyzed", label: "Needs review" },
    { id: "missing", label: "Missing files" },
    { id: "unsupported", label: "Unsupported" },
  ];

  return (
    <section className="library-browse" aria-label="Browse local music">
      <aside
        className="library-browse-navigation"
        aria-label="Library navigation"
      >
        <nav className="library-browse-filters" aria-label="Filter local music">
          <h3>Quick access</h3>
          {filters.map(({ id, label }) => (
            <button
              key={id}
              type="button"
              className={
                filter === id &&
                !activeCollection &&
                selectedFolderName === null
                  ? "active"
                  : ""
              }
              aria-pressed={
                filter === id &&
                !activeCollection &&
                selectedFolderName === null
              }
              onClick={() => onSelectFilter(id)}
            >
              <span>{label}</span>
              {id === "all" &&
                filter === "all" &&
                !activeCollection &&
                selectedFolderName === null && (
                  <small>{tracks.total.toLocaleString()}</small>
                )}
            </button>
          ))}
        </nav>
        {(["playlist", "crate"] as const).map((kind) => (
          <nav
            className="library-collection-strip"
            aria-label={kind === "playlist" ? "Playlists" : "Crates"}
            key={kind}
          >
            <div className="library-browse-nav-heading">
              <h3>{kind === "playlist" ? "Playlists" : "Crates"}</h3>
              <button
                type="button"
                aria-label={`Manage ${kind}s`}
                onClick={onManageCollections}
              >
                +
              </button>
            </div>
            {collections
              .filter((collection) => collection.kind === kind)
              .map((collection) => (
                <button
                  key={collection.id}
                  type="button"
                  className={collectionId === collection.id ? "active" : ""}
                  aria-pressed={collectionId === collection.id}
                  onClick={() => onSelectCollection(collection)}
                >
                  <span>{collection.name}</span>
                  <small>{collection.item_count}</small>
                </button>
              ))}
            {!collections.some((collection) => collection.kind === kind) && (
              <p className="library-side-empty">No {kind}s yet</p>
            )}
          </nav>
        ))}
        <nav className="library-collection-strip" aria-label="Music folders">
          <div className="library-browse-nav-heading">
            <h3>Folders</h3>
            <button
              type="button"
              aria-label="Add music folder"
              onClick={onImportFolders}
            >
              +
            </button>
          </div>
          {folderOptions.map((folder) => (
            <button
              key={folder.id}
              type="button"
              className={selectedFolderId === folder.id ? "active" : ""}
              aria-pressed={selectedFolderId === folder.id}
              onClick={() => onSelectFolder(folder.id)}
            >
              <span>{folder.label}</span>
              <small>{folder.trackCount}</small>
            </button>
          ))}
          {folderOptions.length === 0 && (
            <p className="library-side-empty">No folders added</p>
          )}
        </nav>
      </aside>
      <div className="library-browse-main">
        <header className="library-browse-heading">
          <div>
            <p className="library-eyebrow">YOUR LOCAL COLLECTION</p>
            <h2>
              {activeCollection?.name ??
                selectedFolderName ??
                filterLabel(filter)}
            </h2>
            <p>
              {loading
                ? "Loading your local catalog…"
                : `${tracks.total.toLocaleString()} track${tracks.total === 1 ? "" : "s"} in this view`}
            </p>
          </div>
          <label className="library-sort-control">
            <span>Sort by</span>
            <select
              aria-label="Sort local tracks by"
              value={sort}
              onChange={(event) => onSortField(event.target.value)}
            >
              {LIBRARY_SORT_FIELDS.map(([value, label]) => (
                <option key={value} value={value}>
                  {label}
                </option>
              ))}
            </select>
            <button
              type="button"
              className="library-sort-direction"
              aria-label={descending ? "Sort ascending" : "Sort descending"}
              onClick={onToggleSortDirection}
            >
              {descending ? "↓" : "↑"}
            </button>
          </label>
        </header>

        <div className="library-browse-workspace">
          <div className="library-browse-results">
            {loading ? (
              <div
                className="library-browse-loading"
                role="status"
                aria-live="polite"
              >
                <span className="loading-led" aria-hidden="true" />
                Loading local tracks…
              </div>
            ) : catalogError ? (
              <div className="library-browse-empty" role="status">
                <span className="library-empty-mark" aria-hidden="true">
                  <MaterialIcon name="error" />
                </span>
                <h3>Could not load this view</h3>
                <p>
                  SAYT hid the previous results after this catalog query failed.
                  Retry the selected view after resolving the error shown above.
                </p>
                <button
                  className="library-button secondary"
                  type="button"
                  onClick={onRetry}
                >
                  Retry catalog
                </button>
              </div>
            ) : tracks.items.length === 0 ? (
              <div className="library-browse-empty" role="status">
                <span className="library-empty-mark" aria-hidden="true">
                  <MaterialIcon name="library_music" />
                </span>
                <h3>
                  {emptyState === "search"
                    ? "No matching tracks"
                    : emptyState === "import"
                      ? "Your collection is ready to grow"
                      : "No tracks in this view"}
                </h3>
                <p>
                  {emptyState === "search"
                    ? "Try a different title, artist, album, or folder name."
                    : emptyState === "import"
                      ? "Choose a local music folder. SAYT indexes files in place and does not copy or change them."
                      : "No local tracks match the selected filter, folder, or collection. Change the view or clear its selection."}
                </p>
                {emptyState === "search" ? (
                  <button
                    className="library-button secondary"
                    type="button"
                    onClick={onClearSearch}
                  >
                    Clear search
                  </button>
                ) : emptyState === "import" ? (
                  <button
                    className="library-button primary"
                    type="button"
                    onClick={onImportFolders}
                  >
                    Choose music folders
                  </button>
                ) : emptyState === "selection" ? (
                  <button
                    className="library-button secondary"
                    type="button"
                    onClick={onClearView}
                  >
                    Show all tracks
                  </button>
                ) : null}
              </div>
            ) : (
              <div
                className="library-browse-table-wrap"
                ref={resultsRef}
                onScroll={(event) =>
                  setScrollTop(event.currentTarget.scrollTop)
                }
              >
                <table className="library-browse-table">
                  <caption className="sr-only">
                    Tracks in the selected local library view
                  </caption>
                  <thead>
                    <tr>
                      <th scope="col">TRACK</th>
                      <th scope="col">ALBUM</th>
                      <th scope="col">BPM</th>
                      <th scope="col">KEY</th>
                      <th scope="col">LENGTH</th>
                      <th scope="col">STATUS</th>
                      <th scope="col">
                        <span className="sr-only">Load to deck</span>
                      </th>
                    </tr>
                  </thead>
                  <tbody>
                    {rowWindow.before > 0 && (
                      <tr aria-hidden="true" className="library-browse-spacer">
                        <td colSpan={7} style={{ height: rowWindow.before }} />
                      </tr>
                    )}
                    {tracks.items
                      .slice(rowWindow.start, rowWindow.end)
                      .map((track, index) => (
                        <tr
                          key={track.id}
                          className={
                            selectedTrackId === track.id ? "selected" : ""
                          }
                        >
                          <td>
                            <span className="library-browse-track-index">
                              {String(
                                tracks.offset + rowWindow.start + index + 1,
                              ).padStart(2, "0")}
                            </span>
                            <LibraryTrackThumbnail
                              trackId={track.id}
                              available={
                                track.artwork_available && !track.missing
                              }
                            />
                            <button
                              type="button"
                              className="library-browse-track-title"
                              onClick={() =>
                                onSelectTrack(
                                  selectedTrackId === track.id
                                    ? null
                                    : track.id,
                                )
                              }
                              aria-pressed={selectedTrackId === track.id}
                              aria-label={`${selectedTrackId === track.id ? "Selected" : "Select"} ${track.title} for track details`}
                            >
                              <strong title={track.title}>{track.title}</strong>
                              <span>{track.artist ?? "No artist tag"}</span>
                            </button>
                          </td>
                          <td
                            className="library-browse-album"
                            title={track.album ?? "No album tag"}
                          >
                            {track.album ?? "—"}
                          </td>
                          <td className="library-browse-mono">
                            {effectiveBpm(track)?.toFixed(1) ?? "—"}
                          </td>
                          <td className="library-browse-mono">
                            {track.musical_key ?? "—"}
                          </td>
                          <td className="library-browse-length">
                            <span>
                              {formatDuration(track.duration_seconds)}
                            </span>
                            <small>{track.format}</small>
                          </td>
                          <td>
                            <span
                              className={`library-browse-state${track.missing ? " missing" : track.load_supported ? " ready" : " unsupported"}`}
                            >
                              <span aria-hidden="true" />
                              {track.missing
                                ? "Missing file"
                                : track.load_supported
                                  ? "Ready to load"
                                  : "Metadata only"}
                            </span>
                          </td>
                          <td>
                            <div className="library-browse-load-actions">
                              {onQueueTrack && (
                                <button
                                  className="library-queue-add"
                                  type="button"
                                  aria-label={`Add ${track.title} to player queue`}
                                  title="Add to player queue"
                                  disabled={
                                    !track.load_supported || track.missing
                                  }
                                  onClick={() =>
                                    onQueueTrack(track.id, track.title)
                                  }
                                >
                                  +
                                </button>
                              )}
                              <button
                                className="library-deck-load library-deck-a"
                                type="button"
                                aria-label={`Load ${track.title} to Deck A`}
                                disabled={
                                  !track.load_supported ||
                                  track.missing ||
                                  loadingDeck !== null
                                }
                                onClick={() =>
                                  void onLoadTrack(track.id, 0, track.title)
                                }
                              >
                                {loadingDeck === 0 ? "Loading…" : "A"}
                              </button>
                              <button
                                className="library-deck-load library-deck-b"
                                type="button"
                                aria-label={`Load ${track.title} to Deck B`}
                                disabled={
                                  !track.load_supported ||
                                  track.missing ||
                                  loadingDeck !== null
                                }
                                onClick={() =>
                                  void onLoadTrack(track.id, 1, track.title)
                                }
                              >
                                {loadingDeck === 1 ? "Loading…" : "B"}
                              </button>
                            </div>
                          </td>
                        </tr>
                      ))}
                    {rowWindow.after > 0 && (
                      <tr aria-hidden="true" className="library-browse-spacer">
                        <td colSpan={7} style={{ height: rowWindow.after }} />
                      </tr>
                    )}
                  </tbody>
                </table>
              </div>
            )}
          </div>

          <aside
            className="library-browse-inspector"
            aria-label="Selected track details"
          >
            {selectedTrack ? (
              <>
                <div className="library-browse-inspector-heading">
                  <p className="library-eyebrow">TRACK IN FOCUS</p>
                  <span>{selectedTrack.format}</span>
                  <button
                    className={`library-favorite ${selectedTrack.favorite ? "active" : ""}`}
                    type="button"
                    aria-label={
                      selectedTrack.favorite
                        ? `Remove ${selectedTrack.title} from favorites`
                        : `Add ${selectedTrack.title} to favorites`
                    }
                    aria-pressed={selectedTrack.favorite}
                    disabled={favoriteBusy}
                    onClick={() =>
                      onSetFavorite(selectedTrack.id, !selectedTrack.favorite)
                    }
                  >
                    <span aria-hidden="true">
                      {selectedTrack.favorite ? "★" : "☆"}
                    </span>
                  </button>
                </div>
                <LibraryTrackArtwork
                  track={selectedTrack}
                  preview={artworkPreview}
                  className="library-artwork library-browse-artwork"
                  onArtworkError={onArtworkError}
                />
                {artworkPreview?.trackId === selectedTrack.id &&
                  artworkPreview.status === "failed" && (
                    <button
                      className="library-text-button library-artwork-retry"
                      type="button"
                      aria-label="Retry artwork read"
                      onClick={onRetryArtwork}
                    >
                      Retry artwork read
                    </button>
                  )}
                <div className="library-browse-inspector-copy">
                  <h3 title={selectedTrack.title}>{selectedTrack.title}</h3>
                  <p>{selectedTrack.artist ?? "Unknown artist"}</p>
                  <span title={selectedTrack.album ?? "No album tag"}>
                    {selectedTrack.album ?? "No album tag"}
                  </span>
                </div>
                <dl className="library-browse-inspector-metadata">
                  <div>
                    <dt>LENGTH</dt>
                    <dd>{formatDuration(selectedTrack.duration_seconds)}</dd>
                  </div>
                  <div>
                    <dt>BPM</dt>
                    <dd>{effectiveBpm(selectedTrack)?.toFixed(1) ?? "—"}</dd>
                  </div>
                  <div>
                    <dt>KEY</dt>
                    <dd>{selectedTrack.musical_key ?? "—"}</dd>
                  </div>
                  <div>
                    <dt>FILE</dt>
                    <dd>
                      {selectedTrack.missing
                        ? "Missing"
                        : selectedTrack.load_supported
                          ? "Ready"
                          : "Metadata only"}
                    </dd>
                  </div>
                  <div className="library-browse-source">
                    <dt>SOURCE</dt>
                    <dd title={selectedTrack.path}>{selectedTrack.path}</dd>
                  </div>
                </dl>
                <div className="library-browse-inspector-actions">
                  {onAddStudioTrack && (
                    <button
                      className="library-button secondary"
                      type="button"
                      disabled={
                        !selectedTrack.load_supported ||
                        selectedTrack.missing ||
                        selectedTrack.duration_seconds === null
                      }
                      onClick={() =>
                        onAddStudioTrack(
                          selectedTrack.id,
                          selectedTrack.title,
                          selectedTrack.duration_seconds,
                        )
                      }
                    >
                      Add to Studio
                    </button>
                  )}
                  {onQueueTrack && (
                    <button
                      className="library-button secondary"
                      type="button"
                      disabled={
                        !selectedTrack.load_supported || selectedTrack.missing
                      }
                      onClick={() =>
                        onQueueTrack(selectedTrack.id, selectedTrack.title)
                      }
                    >
                      Add to player queue
                    </button>
                  )}
                  {loadingDeck !== null && (
                    <p
                      className="library-browse-load-status"
                      role="status"
                      aria-live="polite"
                    >
                      {loadingTrack
                        ? `Loading ${loadingTrack.title} to Deck ${loadingTrack.deck === 0 ? "A" : "B"}…`
                        : `Loading audio to Deck ${loadingDeck === 0 ? "A" : "B"}…`}
                    </p>
                  )}
                  <button
                    className="library-deck-load library-deck-a"
                    type="button"
                    aria-label={
                      loadingDeck === 0
                        ? `Loading ${loadingTrack?.title ?? "audio"} to Deck A`
                        : loadingDeck !== null
                          ? "Wait for the current deck load to finish"
                          : `Load ${selectedTrack.title} to Deck A`
                    }
                    disabled={
                      !selectedTrack.load_supported ||
                      selectedTrack.missing ||
                      loadingDeck !== null
                    }
                    onClick={() =>
                      void onLoadTrack(selectedTrack.id, 0, selectedTrack.title)
                    }
                  >
                    {loadingDeck === 0 ? "Loading…" : "Load to Deck A"}
                  </button>
                  <button
                    className="library-deck-load library-deck-b"
                    type="button"
                    aria-label={
                      loadingDeck === 1
                        ? `Loading ${loadingTrack?.title ?? "audio"} to Deck B`
                        : loadingDeck !== null
                          ? "Wait for the current deck load to finish"
                          : `Load ${selectedTrack.title} to Deck B`
                    }
                    disabled={
                      !selectedTrack.load_supported ||
                      selectedTrack.missing ||
                      loadingDeck !== null
                    }
                    onClick={() =>
                      void onLoadTrack(selectedTrack.id, 1, selectedTrack.title)
                    }
                  >
                    {loadingDeck === 1 ? "Loading…" : "Load to Deck B"}
                  </button>
                  <button
                    className="library-button secondary"
                    type="button"
                    aria-label={`Open full details for ${selectedTrack.title}`}
                    onClick={() => onInspectTrack(selectedTrack.id)}
                  >
                    Open full details
                  </button>
                </div>
              </>
            ) : (
              <div className="library-browse-inspector-empty">
                <span className="library-empty-mark" aria-hidden="true">
                  <MaterialIcon name="library_music" />
                </span>
                <h3>Select a track</h3>
                <p>
                  Choose a row to see its embedded artwork and catalog details.
                </p>
              </div>
            )}
          </aside>
        </div>

        {tracks.total > tracks.limit && (
          <footer className="library-browse-pagination">
            <span>
              {tracks.offset + 1}–
              {Math.min(tracks.offset + tracks.items.length, tracks.total)} of{" "}
              {tracks.total.toLocaleString()}
            </span>
            <div>
              <button
                className="library-button secondary compact"
                type="button"
                disabled={currentPage <= 1 || loading}
                onClick={() =>
                  onPageChange(Math.max(0, tracks.offset - PAGE_SIZE))
                }
              >
                Previous
              </button>
              <span>
                Page {currentPage} of {pageCount}
              </span>
              <button
                className="library-button secondary compact"
                type="button"
                disabled={currentPage >= pageCount || loading}
                onClick={() => onPageChange(tracks.offset + PAGE_SIZE)}
              >
                Next
              </button>
            </div>
          </footer>
        )}
      </div>
    </section>
  );
}

export function MusicLibrary({
  initialSelection,
  initialView,
  loadingDeck,
  loadingTrack = null,
  onLoadTrack,
  onQueueTrack,
  onAddStudioTrack,
  onLoadPreparedMarker,
  workspace = "library",
}: MusicLibraryProps) {
  const [catalogQuery, dispatchCatalogQuery] = useReducer(
    reduceLibraryCatalogQuery<TrackRecord>,
    createLibraryCatalogQueryState<TrackRecord>(PAGE_SIZE),
  );
  const { page: tracks, loading, error: catalogError } = catalogQuery;
  const [folders, setFolders] = useState<Folder[]>([]);
  const [collections, setCollections] = useState<Collection[]>([]);
  const [filter, setFilter] = useState<TrackFilter>("all");
  const [folderId, setFolderId] = useState<number | null>(null);
  const [collectionSelection, dispatchCollectionSelection] = useReducer(
    reduceLibraryCollectionSelection,
    initialLibraryCollectionSelection,
  );
  const { viewCollectionId: collectionId, addTargetCollectionId } =
    collectionSelection;
  const [searchDraft, setSearchDraft] = useState(
    initialSelection?.title.slice(0, MAX_SEARCH_CHARS) ?? "",
  );
  const [search, setSearch] = useState(
    initialSelection?.title.slice(0, MAX_SEARCH_CHARS) ?? "",
  );
  const [libraryViewMode, setLibraryViewMode] = useState<
    "browse" | "manage" | "bridge"
  >(initialView ?? "browse");
  const [sort, setSort] = useState("title");
  const [descending, setDescending] = useState(false);
  const [offset, setOffset] = useState(0);
  const [selectedId, setSelectedId] = useState<string | null>(
    initialSelection?.id ?? null,
  );
  const [preparationBrowserOpen, setPreparationBrowserOpen] =
    useState(!initialSelection);
  const [artworkPreview, setArtworkPreview] =
    useState<TrackArtworkPreview | null>(null);
  const [artworkLoadAttempt, setArtworkLoadAttempt] = useState(0);
  const [scanning, setScanning] = useState(false);
  const [scanProgress, setScanProgress] = useState<ScanProgress | null>(null);
  const [error, setError] = useState("");
  const [statusMessage, setStatusMessage] = useState("");
  const [refreshNumber, setRefreshNumber] = useState(0);
  const [collectionName, setCollectionName] = useState("");
  const [collectionKind, setCollectionKind] = useState<"crate" | "playlist">(
    "crate",
  );
  const [renameDraft, setRenameDraft] = useState("");
  const [editingMetadata, setEditingMetadata] = useState(false);
  const [metadataDraft, setMetadataDraft] = useState({
    title: "",
    artist: "",
    album: "",
  });
  const [actionBusy, setActionBusy] = useState(false);
  const [favoriteBusy, setFavoriteBusy] = useState(false);
  const [bpmCorrectionDraft, setBpmCorrectionDraft] = useState("");
  const [bpmCorrectionBusy, setBpmCorrectionBusy] = useState(false);
  const [bpmAnalysisProgress, setBpmAnalysisProgress] =
    useState<BpmAnalysisProgress | null>(null);
  const [tempoTapState, setTempoTapState] = useState(initialTempoTapState);
  const [trackWaveform, setTrackWaveform] = useState<{
    trackId: string;
    peaks: number[] | null;
    loading: boolean;
  } | null>(null);
  const [automaticGrid, setAutomaticGrid] = useState<{
    trackId: string;
    grid: CandidateGrid;
  } | null>(null);
  const [beatgridAnchorState, setBeatgridAnchorState] = useState<{
    trackId: string;
    firstDownbeatMs: number | null;
    loading: boolean;
  } | null>(null);
  const [beatgridDraftSeconds, setBeatgridDraftSeconds] = useState("");
  const [beatgridBusy, setBeatgridBusy] = useState(false);
  const [beatgridMessage, setBeatgridMessage] = useState(
    "Select a track to view its manual beatgrid.",
  );
  const [phraseSectionsState, setPhraseSectionsState] = useState<{
    trackId: string;
    sections: PhraseSection[];
    loading: boolean;
  } | null>(null);
  const [automaticPhraseState, setAutomaticPhraseState] = useState<{
    trackId: string;
    analysis: PhraseAnalysis | null;
  } | null>(null);
  const [automaticMarkerState, setAutomaticMarkerState] = useState<{
    trackId: string;
    analysis: MarkerAnalysis | null;
  } | null>(null);
  const [markerAnalysisRefreshToken, setMarkerAnalysisRefreshToken] =
    useState(0);
  const [phraseKind, setPhraseKind] = useState<PhraseSectionKind>("intro");
  const [phraseStartDraft, setPhraseStartDraft] = useState("");
  const [phraseEndDraft, setPhraseEndDraft] = useState("");
  const [phraseBusy, setPhraseBusy] = useState(false);
  const [phraseMessage, setPhraseMessage] = useState(
    "Select a track to view its manual phrase map.",
  );
  const [preparationMarkersState, setPreparationMarkersState] = useState<{
    trackId: string;
    cuePoints: PreparationCuePoint[];
    loopRegions: PreparationLoopRegion[];
    loading: boolean;
    failed: boolean;
  } | null>(null);
  const [preparationMarkersLoadAttempt, setPreparationMarkersLoadAttempt] =
    useState(0);
  const [preparationCueNameDraft, setPreparationCueNameDraft] = useState("");
  const [preparationCueTimeDraft, setPreparationCueTimeDraft] = useState("");
  const [preparationLoopNameDraft, setPreparationLoopNameDraft] = useState("");
  const [preparationLoopStartDraft, setPreparationLoopStartDraft] =
    useState("");
  const [preparationLoopEndDraft, setPreparationLoopEndDraft] = useState("");
  const [preparationMarkersBusy, setPreparationMarkersBusy] = useState(false);
  const [preparationMarkersMessage, setPreparationMarkersMessage] = useState(
    "Select a track to prepare manual cue points and loop regions.",
  );
  const selectedTrackIdRef = useRef<string | null>(null);
  const phraseSectionLoadRevision = useRef(0);
  const scanCompletionHandled = useRef(false);
  const bpmCompletionHandled = useRef(false);

  const activeCollection = collections.find(
    (collection) => collection.id === collectionId,
  );
  const folderDisplayLabels = useMemo(
    () => createLibraryFolderDisplayLabels(folders),
    [folders],
  );
  const selectedFolderName =
    (folderId === null ? null : folderDisplayLabels.get(folderId)) ?? null;
  const addTargetCollection = collections.find(
    (collection) => collection.id === addTargetCollectionId,
  );
  const selectedTrack = tracks.items.find((track) => track.id === selectedId);
  useEffect(() => {
    selectedTrackIdRef.current = selectedTrack?.id ?? null;
  }, [selectedTrack?.id]);
  useEffect(() => {
    setBpmCorrectionDraft(selectedTrack?.bpm_correction?.toString() ?? "");
  }, [selectedTrack?.id, selectedTrack?.bpm_correction]);
  const updateAutomaticPreview = useCallback(
    (trackId: string, grid: CandidateGrid | null) => {
      if (!isCurrentBeatgridTrack(selectedTrackIdRef.current, trackId)) return;
      setAutomaticGrid(grid ? { trackId, grid } : null);
    },
    [],
  );
  const automaticGridChanged = useCallback(
    (trackId: string, downbeatMs?: number) => {
      if (!isCurrentBeatgridTrack(selectedTrackIdRef.current, trackId)) return;
      if (downbeatMs !== undefined) {
        setBeatgridAnchorState({
          trackId,
          firstDownbeatMs: downbeatMs,
          loading: false,
        });
        setBeatgridDraftSeconds((downbeatMs / 1000).toFixed(3));
        setBeatgridMessage(
          "Manual downbeat saved from your reviewed position.",
        );
      }
      setRefreshNumber((value) => value + 1);
    },
    [],
  );
  const automaticPhrasesChanged = useCallback(
    (trackId: string, analysis: PhraseAnalysis | null) => {
      if (selectedTrackIdRef.current !== trackId) return;
      setAutomaticPhraseState({ trackId, analysis });
    },
    [],
  );
  const automaticMarkersChanged = useCallback(
    (trackId: string, analysis: MarkerAnalysis | null) => {
      if (selectedTrackIdRef.current !== trackId) return;
      setAutomaticMarkerState({ trackId, analysis });
    },
    [],
  );
  const automaticMarkerAccepted = useCallback(
    (trackId: string, acceptance: MarkerAcceptance) => {
      if (selectedTrackIdRef.current !== trackId) return;
      const durationSeconds =
        selectedTrack?.id === trackId ? selectedTrack.duration_seconds : null;
      setPreparationMarkersState((current) => {
        const existing =
          current?.trackId === trackId
            ? current
            : {
                trackId,
                cuePoints: [],
                loopRegions: [],
                loading: false,
                failed: false,
              };
        const cuePoints = acceptance.cuePoint
          ? validatePreparationCuePoints(
              [
                ...existing.cuePoints.filter(
                  (entry) => entry.id !== acceptance.cuePoint?.id,
                ),
                acceptance.cuePoint,
              ],
              durationSeconds,
            )
          : existing.cuePoints;
        const loopRegions = acceptance.loopRegion
          ? validatePreparationLoopRegions(
              [
                ...existing.loopRegions.filter(
                  (entry) => entry.id !== acceptance.loopRegion?.id,
                ),
                acceptance.loopRegion,
              ],
              durationSeconds,
            )
          : existing.loopRegions;
        return {
          ...existing,
          cuePoints,
          loopRegions,
          loading: false,
          failed: false,
        };
      });
      setPreparationMarkersMessage(
        "Automatic suggestion accepted into saved preparation markers.",
      );
      setStatusMessage("Automatic cue or loop suggestion accepted");
    },
    [selectedTrack],
  );
  const automaticPhraseAccepted = useCallback(
    (trackId: string, section: PhraseSection) => {
      if (selectedTrackIdRef.current !== trackId) return;
      const accepted = validatePhraseSections([section])[0];
      const request = ++phraseSectionLoadRevision.current;
      setPhraseSectionsState((current) => {
        const existing = current?.trackId === trackId ? current.sections : [];
        return {
          trackId,
          loading: true,
          sections: validatePhraseSections([
            ...existing.filter((entry) => entry.id !== accepted.id),
            accepted,
          ]),
        };
      });
      setPhraseMessage(
        `${PHRASE_SECTION_LABELS[accepted.kind]} section accepted; refreshing the saved manual map.`,
      );
      setStatusMessage(
        "Automatic phrase proposal accepted into the manual map",
      );
      void invoke<unknown>("library_phrase_sections", { trackId })
        .then((payload) => {
          if (
            selectedTrackIdRef.current !== trackId ||
            request !== phraseSectionLoadRevision.current
          )
            return;
          const sections = validatePhraseSections(payload);
          setPhraseSectionsState({ trackId, sections, loading: false });
          setPhraseMessage(
            `${sections.length} manual phrase section${sections.length === 1 ? "" : "s"} saved for this track.`,
          );
        })
        .catch((cause: unknown) => {
          if (
            selectedTrackIdRef.current !== trackId ||
            request !== phraseSectionLoadRevision.current
          )
            return;
          setPhraseSectionsState((current) =>
            current?.trackId === trackId
              ? { ...current, loading: false }
              : current,
          );
          setError(errorMessage(cause));
          setPhraseMessage(
            "The proposal was accepted, but the saved manual map could not be refreshed. Retry loading the track.",
          );
        });
    },
    [],
  );
  const selectTrack = (trackId: string | null) => {
    selectedTrackIdRef.current = trackId;
    setSelectedId(trackId);
    if (workspace === "preparation" && trackId)
      setPreparationBrowserOpen(false);
  };
  const selectedAnalysisProgress =
    selectedTrack && bpmAnalysisProgress?.trackId === selectedTrack.id
      ? bpmAnalysisProgress
      : null;
  const bpmAnalysisBusy =
    bpmAnalysisProgress?.state === "preparing" ||
    bpmAnalysisProgress?.state === "analyzing";
  const parsedBpmCorrection = Number(bpmCorrectionDraft);
  const bpmCorrectionValid =
    bpmCorrectionDraft.trim().length > 0 &&
    Number.isFinite(parsedBpmCorrection) &&
    parsedBpmCorrection >= BPM_CORRECTION_MIN &&
    parsedBpmCorrection <= BPM_CORRECTION_MAX;
  const bpmCorrectionBase = bpmCorrectionValid
    ? parsedBpmCorrection
    : selectedTrack
      ? effectiveBpm(selectedTrack)
      : null;
  const halfTempoCorrection = scaleBpmCorrection(bpmCorrectionBase, 0.5);
  const doubleTempoCorrection = scaleBpmCorrection(bpmCorrectionBase, 2);
  const beatgridBpm = selectedTrack ? effectiveBpm(selectedTrack) : null;
  const selectedBeatgridState =
    selectedTrack && beatgridAnchorState?.trackId === selectedTrack.id
      ? beatgridAnchorState
      : null;
  const beatgridLoading =
    selectedBeatgridState === null || selectedBeatgridState.loading;
  const savedDownbeatMs = selectedBeatgridState?.firstDownbeatMs ?? null;
  const parsedDownbeatSeconds = Number(beatgridDraftSeconds);
  const parsedDownbeatMs = Math.round(parsedDownbeatSeconds * 1_000);
  const beatgridDurationSeconds = selectedTrack?.duration_seconds ?? null;
  const beatgridDraftValid =
    beatgridDraftSeconds.trim().length > 0 &&
    Number.isFinite(parsedDownbeatSeconds) &&
    Number.isSafeInteger(parsedDownbeatMs) &&
    parsedDownbeatSeconds >= 0 &&
    beatgridDurationSeconds !== null &&
    Number.isFinite(beatgridDurationSeconds) &&
    parsedDownbeatSeconds < beatgridDurationSeconds &&
    beatgridBpm !== null;
  const savedDownbeatDraft =
    savedDownbeatMs === null ? "" : (savedDownbeatMs / 1_000).toFixed(3);
  const beatgridDraftChanged =
    !beatgridLoading && beatgridDraftSeconds !== savedDownbeatDraft;
  const previewDownbeatMs = beatgridDraftChanged
    ? beatgridDraftValid
      ? parsedDownbeatMs
      : null
    : savedDownbeatMs;
  const beatgridPreview =
    beatgridBpm !== null && previewDownbeatMs !== null
      ? {
          bpm: beatgridBpm,
          firstDownbeatMs: previewDownbeatMs,
          draft: beatgridDraftChanged,
        }
      : null;
  const selectedPhraseSectionsState =
    selectedTrack && phraseSectionsState?.trackId === selectedTrack.id
      ? phraseSectionsState
      : null;
  const phraseSectionsLoading =
    selectedPhraseSectionsState === null || selectedPhraseSectionsState.loading;
  const phraseSections = selectedPhraseSectionsState?.sections ?? [];
  const selectedAutomaticPhraseAnalysis =
    selectedTrack && automaticPhraseState?.trackId === selectedTrack.id
      ? automaticPhraseState.analysis
      : null;
  const phraseProposalOverlays =
    selectedAutomaticPhraseAnalysis && !selectedAutomaticPhraseAnalysis.stale
      ? selectedAutomaticPhraseAnalysis.proposals.filter(
          (proposal) => proposal.status !== "accepted",
        )
      : [];
  const selectedAutomaticMarkerAnalysis =
    selectedTrack && automaticMarkerState?.trackId === selectedTrack.id
      ? automaticMarkerState.analysis
      : null;
  const markerSuggestionOverlays =
    selectedAutomaticMarkerAnalysis && !selectedAutomaticMarkerAnalysis.stale
      ? selectedAutomaticMarkerAnalysis.suggestions.filter(
          (suggestion) =>
            suggestion.status === "proposed" ||
            suggestion.status === "conflict",
        )
      : [];
  const phraseStartMs = phraseTimeToMilliseconds(
    phraseStartDraft,
    selectedTrack?.duration_seconds ?? null,
  );
  const phraseEndMs = phraseTimeToMilliseconds(
    phraseEndDraft,
    selectedTrack?.duration_seconds ?? null,
  );
  const phraseDraftValidationMessage =
    selectedTrack && !phraseSectionsLoading
      ? getPhraseDraftValidationMessage(
          phraseStartDraft,
          phraseEndDraft,
          selectedTrack.duration_seconds,
          phraseSections,
        )
      : null;
  const phraseDraftValid =
    selectedTrack !== undefined &&
    !phraseSectionsLoading &&
    phraseDraftValidationMessage === null &&
    phraseStartMs !== null &&
    phraseEndMs !== null;
  const selectedPreparationMarkersState =
    selectedTrack && preparationMarkersState?.trackId === selectedTrack.id
      ? preparationMarkersState
      : null;
  const selectedTrackHasKnownDuration =
    selectedTrack !== undefined &&
    selectedTrack.duration_seconds !== null &&
    Number.isFinite(selectedTrack.duration_seconds) &&
    selectedTrack.duration_seconds > 0;
  const preparationMarkersLoading =
    selectedPreparationMarkersState === null ||
    selectedPreparationMarkersState.loading;
  const preparationMarkersLoadFailed =
    selectedPreparationMarkersState?.failed ?? false;
  const preparationMarkerLoadStatus: PreparationMarkerLoadStatus =
    preparationMarkersLoading
      ? "loading"
      : preparationMarkersLoadFailed
        ? "failed"
        : "loaded";
  const preparationCuePoints = selectedPreparationMarkersState?.cuePoints ?? [];
  const preparationLoopRegions =
    selectedPreparationMarkersState?.loopRegions ?? [];
  const preparationCueDisplayState = getPreparationMarkerDisplayState(
    preparationCuePoints.length,
    preparationMarkerLoadStatus,
  );
  const preparationLoopDisplayState = getPreparationMarkerDisplayState(
    preparationLoopRegions.length,
    preparationMarkerLoadStatus,
  );
  const preparationCuePositionMs = preparationTimeToMilliseconds(
    preparationCueTimeDraft,
    selectedTrack?.duration_seconds ?? null,
  );
  const preparationCueDraftError =
    selectedTrack && !preparationMarkersLoading
      ? getPreparationCueDraftError(
          preparationCueNameDraft,
          preparationCueTimeDraft,
          selectedTrack.duration_seconds,
          preparationCuePoints,
        )
      : null;
  const preparationLoopStartMs = preparationTimeToMilliseconds(
    preparationLoopStartDraft,
    selectedTrack?.duration_seconds ?? null,
  );
  const preparationLoopEndMs = preparationTimeToMilliseconds(
    preparationLoopEndDraft,
    selectedTrack?.duration_seconds ?? null,
  );
  const preparationLoopDraftError =
    selectedTrack && !preparationMarkersLoading
      ? getPreparationLoopDraftError(
          preparationLoopNameDraft,
          preparationLoopStartDraft,
          preparationLoopEndDraft,
          selectedTrack.duration_seconds,
          preparationLoopRegions,
        )
      : null;
  const preparationCueDraftValid =
    selectedTrack !== undefined &&
    !preparationMarkersLoading &&
    preparationCueDraftError === null &&
    preparationCuePositionMs !== null;
  const preparationLoopDraftValid =
    selectedTrack !== undefined &&
    !preparationMarkersLoading &&
    preparationLoopDraftError === null &&
    preparationLoopStartMs !== null &&
    preparationLoopEndMs !== null;
  const pageCount = Math.max(1, Math.ceil(tracks.total / PAGE_SIZE));
  const currentPage = Math.floor(offset / PAGE_SIZE) + 1;
  const collectionGroups = useMemo(
    () => ({
      crates: collections.filter((collection) => collection.kind === "crate"),
      playlists: collections.filter(
        (collection) => collection.kind === "playlist",
      ),
    }),
    [collections],
  );

  const applyScanProgress = useCallback((progress: ScanProgress) => {
    setScanProgress(progress);
    setScanning(progress.state === "scanning");
    if (progress.state === "complete") {
      if (!scanCompletionHandled.current) {
        scanCompletionHandled.current = true;
        setRefreshNumber((value) => value + 1);
      }
      setStatusMessage(
        `Scanned ${progress.roots_done} folder${progress.roots_done === 1 ? "" : "s"}: ${progress.tracks_indexed} tracks indexed, ${progress.unsupported} not loadable, ${progress.unreadable} unreadable.`,
      );
    } else if (progress.state === "partial") {
      if (!scanCompletionHandled.current) {
        scanCompletionHandled.current = true;
        setRefreshNumber((value) => value + 1);
      }
      setStatusMessage(
        `Partial scan: ${progress.partial_roots} folder${progress.partial_roots === 1 ? " was" : "s were"} not fully readable. Existing missing-file state was preserved. ${progress.tracks_indexed} tracks indexed; ${progress.unreadable} unreadable.`,
      );
    } else if (progress.state === "cancelled") {
      if (!scanCompletionHandled.current) {
        scanCompletionHandled.current = true;
        setRefreshNumber((value) => value + 1);
      }
      setStatusMessage(progress.message);
    } else if (progress.state === "failed") {
      scanCompletionHandled.current = true;
      setError(progress.message);
    }
  }, []);

  const applyBpmProgress = useCallback((progress: BpmAnalysisProgress) => {
    setBpmAnalysisProgress(progress);
    if (progress.state === "complete") {
      if (!bpmCompletionHandled.current) {
        bpmCompletionHandled.current = true;
        setRefreshNumber((value) => value + 1);
      }
      setStatusMessage(
        `BPM estimate saved${progress.candidateBpm === null ? "" : `: ${progress.candidateBpm.toFixed(1)} BPM`}`,
      );
    } else if (progress.state === "uncertain") {
      if (!bpmCompletionHandled.current) {
        bpmCompletionHandled.current = true;
        setRefreshNumber((value) => value + 1);
      }
      setStatusMessage(
        progress.candidateBpm === null
          ? "Analysis could not find a reliable tempo. No BPM was invented."
          : `Tempo is uncertain; candidate ${progress.candidateBpm.toFixed(1)} BPM needs review.`,
      );
    } else if (progress.state === "cancelled") {
      bpmCompletionHandled.current = true;
      setStatusMessage(progress.message);
    } else if (progress.state === "failed") {
      bpmCompletionHandled.current = true;
      setError(progress.message);
    }
  }, []);

  useEffect(() => {
    const debounce = window.setTimeout(() => {
      setSearch(searchDraft.trim());
      setOffset(0);
    }, 160);
    return () => window.clearTimeout(debounce);
  }, [searchDraft]);

  useEffect(() => {
    let active = true;
    dispatchCatalogQuery({ type: "started", offset, limit: PAGE_SIZE });
    setError("");
    const query = {
      search,
      filter,
      collectionId,
      folderId,
      sort,
      descending,
      offset,
      limit: PAGE_SIZE,
    };
    void Promise.all([
      invoke<TrackPage>("library_tracks", { query }),
      invoke<Folder[]>("library_folders"),
      invoke<Collection[]>("library_collections"),
    ])
      .then(([nextTracks, nextFolders, nextCollections]) => {
        if (!active) return;
        dispatchCatalogQuery({ type: "loaded", page: nextTracks });
        setFolders(nextFolders);
        setCollections(nextCollections);
      })
      .catch((cause: unknown) => {
        if (!active) return;
        const message = errorMessage(cause);
        dispatchCatalogQuery({ type: "failed", message });
        setError(message);
      });
    return () => {
      active = false;
    };
  }, [
    collectionId,
    descending,
    filter,
    folderId,
    offset,
    refreshNumber,
    search,
    sort,
  ]);

  useEffect(() => {
    let active = true;
    let unlisten: UnlistenFn | undefined;
    void listen<ScanProgress>("library-scan-progress", (event) => {
      if (active) applyScanProgress(event.payload);
    }).then((unsubscribe) => {
      if (active) unlisten = unsubscribe;
      else unsubscribe();
    });
    return () => {
      active = false;
      unlisten?.();
    };
  }, [applyScanProgress]);

  useEffect(() => {
    if (!scanning) return;
    let active = true;
    let requestInFlight = false;
    const pollScanStatus = async () => {
      if (requestInFlight) return;
      requestInFlight = true;
      try {
        const snapshot = await invoke<BackgroundProgress<ScanProgress>>(
          "library_scan_status",
        );
        if (!active) return;
        if (snapshot.progress) applyScanProgress(snapshot.progress);
        else if (!snapshot.active) {
          scanCompletionHandled.current = true;
          setScanning(false);
          setStatusMessage("Folder scan finished. The local catalog is ready.");
          setRefreshNumber((value) => value + 1);
        }
      } catch (cause) {
        if (active) setError(errorMessage(cause));
      } finally {
        requestInFlight = false;
      }
    };
    void pollScanStatus();
    const timer = window.setInterval(
      () => void pollScanStatus(),
      BACKGROUND_STATUS_POLL_MS,
    );
    return () => {
      active = false;
      window.clearInterval(timer);
    };
  }, [applyScanProgress, scanning]);

  useEffect(() => {
    let active = true;
    let unlisten: UnlistenFn | undefined;
    void listen<BpmAnalysisProgress>(
      "library-bpm-analysis-progress",
      (event) => {
        if (active) applyBpmProgress(event.payload);
      },
    ).then((unsubscribe) => {
      if (active) unlisten = unsubscribe;
      else unsubscribe();
    });
    return () => {
      active = false;
      unlisten?.();
      void invoke<boolean>("library_cancel_bpm_analysis").catch(
        () => undefined,
      );
    };
  }, [applyBpmProgress]);

  useEffect(() => {
    if (!bpmAnalysisBusy) return;
    let active = true;
    let requestInFlight = false;
    const pollBpmAnalysisStatus = async () => {
      if (requestInFlight) return;
      requestInFlight = true;
      try {
        const snapshot = await invoke<BackgroundProgress<BpmAnalysisProgress>>(
          "library_bpm_analysis_status",
        );
        if (!active) return;
        if (snapshot.progress) applyBpmProgress(snapshot.progress);
      } catch (cause) {
        if (active) setError(errorMessage(cause));
      } finally {
        requestInFlight = false;
      }
    };
    void pollBpmAnalysisStatus();
    const timer = window.setInterval(
      () => void pollBpmAnalysisStatus(),
      BACKGROUND_STATUS_POLL_MS,
    );
    return () => {
      active = false;
      window.clearInterval(timer);
    };
  }, [applyBpmProgress, bpmAnalysisBusy]);

  useEffect(() => {
    setEditingMetadata(false);
    setTempoTapState(initialTempoTapState());
    if (!selectedTrack) {
      setArtworkPreview(null);
      return;
    }
    setMetadataDraft({
      title: selectedTrack.title,
      artist: selectedTrack.artist ?? "",
      album: selectedTrack.album ?? "",
    });
    setBpmCorrectionDraft(selectedTrack.bpm_correction?.toString() ?? "");
    if (!selectedTrack.artwork_available || selectedTrack.missing) {
      setArtworkPreview({
        trackId: selectedTrack.id,
        status: "unavailable",
        dataUrl: null,
      });
      return;
    }
    let active = true;
    setArtworkPreview({
      trackId: selectedTrack.id,
      status: "loading",
      dataUrl: null,
    });
    void invoke<string | null>("library_track_artwork", {
      trackId: selectedTrack.id,
    })
      .then((dataUrl) => {
        if (active) {
          setArtworkPreview({
            trackId: selectedTrack.id,
            status: dataUrl ? "available" : "unavailable",
            dataUrl,
          });
        }
      })
      .catch(() => {
        if (active) {
          setArtworkPreview({
            trackId: selectedTrack.id,
            status: "failed",
            dataUrl: null,
          });
        }
      });
    return () => {
      active = false;
    };
  }, [artworkLoadAttempt, selectedTrack?.id]);

  useEffect(() => {
    if (!selectedTrack) {
      setBeatgridAnchorState(null);
      setBeatgridDraftSeconds("");
      setBeatgridMessage("Select a track to view its manual beatgrid.");
      return;
    }

    let active = true;
    setBeatgridAnchorState({
      trackId: selectedTrack.id,
      firstDownbeatMs: null,
      loading: true,
    });
    setBeatgridDraftSeconds("");
    setBeatgridMessage("Loading saved manual beatgrid…");
    void invoke<number | null>("library_beatgrid_anchor", {
      trackId: selectedTrack.id,
    })
      .then((firstDownbeatMs) => {
        if (!active) return;
        const validDownbeatMs =
          typeof firstDownbeatMs === "number" &&
          Number.isSafeInteger(firstDownbeatMs) &&
          firstDownbeatMs >= 0
            ? firstDownbeatMs
            : null;
        setBeatgridAnchorState({
          trackId: selectedTrack.id,
          firstDownbeatMs: validDownbeatMs,
          loading: false,
        });
        setBeatgridDraftSeconds(
          validDownbeatMs === null ? "" : (validDownbeatMs / 1_000).toFixed(3),
        );
        setBeatgridMessage(
          validDownbeatMs === null
            ? "No manual 4/4 beatgrid saved. Enter the first downbeat time and set it."
            : `Saved manual 4/4 grid · first downbeat at ${(validDownbeatMs / 1_000).toFixed(3)} s.`,
        );
      })
      .catch((cause: unknown) => {
        if (!active) return;
        setBeatgridAnchorState({
          trackId: selectedTrack.id,
          firstDownbeatMs: null,
          loading: false,
        });
        setError(errorMessage(cause));
        setBeatgridMessage("Beatgrid could not be loaded. Refresh and retry.");
      });

    return () => {
      active = false;
    };
  }, [selectedTrack?.id]);

  useEffect(() => {
    if (!selectedTrack) {
      phraseSectionLoadRevision.current++;
      setPhraseSectionsState(null);
      setPhraseStartDraft("");
      setPhraseEndDraft("");
      setPhraseMessage("Select a track to view its manual phrase map.");
      return;
    }

    let active = true;
    const request = ++phraseSectionLoadRevision.current;
    setPhraseSectionsState({
      trackId: selectedTrack.id,
      sections: [],
      loading: true,
    });
    setPhraseStartDraft("");
    setPhraseEndDraft("");
    setPhraseMessage("Loading saved manual phrase sections…");
    void invoke<unknown>("library_phrase_sections", {
      trackId: selectedTrack.id,
    })
      .then((payload) => {
        if (!active || request !== phraseSectionLoadRevision.current) return;
        const sections = validatePhraseSections(payload);
        setPhraseSectionsState((current) => {
          const concurrent =
            current?.trackId === selectedTrack.id ? current.sections : [];
          const merged = [
            ...sections,
            ...concurrent.filter(
              (section) => !sections.some((saved) => saved.id === section.id),
            ),
          ];
          return {
            trackId: selectedTrack.id,
            sections: validatePhraseSections(merged),
            loading: false,
          };
        });
        setPhraseMessage(
          sections.length === 0
            ? "No manual phrase sections saved. Add a section using its time range."
            : `${sections.length} manual phrase section${sections.length === 1 ? "" : "s"} saved for this track.`,
        );
      })
      .catch((cause: unknown) => {
        if (!active || request !== phraseSectionLoadRevision.current) return;
        setPhraseSectionsState((current) => ({
          trackId: selectedTrack.id,
          sections:
            current?.trackId === selectedTrack.id ? current.sections : [],
          loading: false,
        }));
        setError(errorMessage(cause));
        setPhraseMessage(
          "Phrase sections could not be loaded. Refresh and retry.",
        );
      });

    return () => {
      active = false;
    };
  }, [selectedTrack?.id]);

  useEffect(() => {
    if (!selectedTrack) {
      setPreparationMarkersState(null);
      setPreparationCueNameDraft("");
      setPreparationCueTimeDraft("");
      setPreparationLoopNameDraft("");
      setPreparationLoopStartDraft("");
      setPreparationLoopEndDraft("");
      setPreparationMarkersMessage(
        "Select a track to prepare manual cue points and loop regions.",
      );
      return;
    }

    let active = true;
    const trackId = selectedTrack.id;
    const durationSeconds = selectedTrack.duration_seconds;
    setPreparationMarkersState({
      trackId,
      cuePoints: [],
      loopRegions: [],
      loading: true,
      failed: false,
    });
    setPreparationCueNameDraft("");
    setPreparationCueTimeDraft("");
    setPreparationLoopNameDraft("");
    setPreparationLoopStartDraft("");
    setPreparationLoopEndDraft("");
    setPreparationMarkersMessage("Loading saved manual cue and loop markers…");
    void Promise.all([
      invoke<unknown>("library_preparation_cue_points", { trackId }),
      invoke<unknown>("library_preparation_loop_regions", { trackId }),
    ])
      .then(([cuePayload, loopPayload]) => {
        if (!active) return;
        const cuePoints = validatePreparationCuePoints(
          cuePayload,
          durationSeconds,
        );
        const loopRegions = validatePreparationLoopRegions(
          loopPayload,
          durationSeconds,
        );
        setPreparationMarkersState({
          trackId,
          cuePoints,
          loopRegions,
          loading: false,
          failed: false,
        });
        setPreparationMarkersMessage(
          cuePoints.length === 0 && loopRegions.length === 0
            ? "No manual cue points or loop regions saved. Enter a time range to add one."
            : `${cuePoints.length} cue point${cuePoints.length === 1 ? "" : "s"} and ${loopRegions.length} loop region${loopRegions.length === 1 ? "" : "s"} saved for this track.`,
        );
      })
      .catch((cause: unknown) => {
        if (!active) return;
        setPreparationMarkersState({
          trackId,
          cuePoints: [],
          loopRegions: [],
          loading: false,
          failed: true,
        });
        setError(errorMessage(cause));
        setPreparationMarkersMessage(
          "Manual cue and loop markers could not be loaded. Refresh and retry.",
        );
      });

    return () => {
      active = false;
    };
  }, [
    preparationMarkersLoadAttempt,
    selectedTrack?.id,
    selectedTrack?.duration_seconds,
  ]);

  useEffect(() => {
    let active = true;
    if (!selectedTrack) {
      setTrackWaveform(null);
      return;
    }

    setTrackWaveform({
      trackId: selectedTrack.id,
      peaks: null,
      loading: true,
    });
    void invoke<unknown>("library_track_waveform", {
      trackId: selectedTrack.id,
    })
      .then((payload) => {
        if (!active) return;
        setTrackWaveform({
          trackId: selectedTrack.id,
          peaks: validateLibraryWaveform(payload),
          loading: false,
        });
      })
      .catch((cause: unknown) => {
        if (!active) return;
        setError(errorMessage(cause));
        setTrackWaveform({
          trackId: selectedTrack.id,
          peaks: null,
          loading: false,
        });
      });
    return () => {
      active = false;
    };
  }, [refreshNumber, selectedTrack?.id]);

  const refresh = () => setRefreshNumber((value) => value + 1);

  const selectView = (nextFilter: TrackFilter) => {
    setFilter(nextFilter);
    setFolderId(null);
    dispatchCollectionSelection({ type: "browse", collectionId: null });
    setOffset(0);
  };

  const importFolders = async () => {
    setError("");
    setStatusMessage("");
    setScanProgress(null);
    try {
      const result = await invoke<{ started: boolean; message: string }>(
        "library_start_scan",
      );
      scanCompletionHandled.current = !result.started;
      setScanProgress(null);
      setStatusMessage(result.message);
      setScanning(result.started);
    } catch (cause) {
      setError(errorMessage(cause));
    }
  };

  const cancelScan = async () => {
    try {
      const cancelled = await invoke<boolean>("library_cancel_scan");
      if (!cancelled) setStatusMessage("No scan is currently running");
      else setStatusMessage("Cancelling after the current file…");
    } catch (cause) {
      setError(errorMessage(cause));
    }
  };

  const analyzeSelectedBpm = async () => {
    if (!selectedTrack) return;
    const trackId = selectedTrack.id;
    setError("");
    setBpmAnalysisProgress({
      trackId,
      state: "preparing",
      processedFrames: 0,
      totalFrames: null,
      candidateBpm: null,
      confidence: null,
      message: "Preparing local analysis",
    });
    bpmCompletionHandled.current = false;
    try {
      await applyTrackActionResultIfSelected(
        trackId,
        () => selectedTrackIdRef.current,
        () =>
          invoke<{ started: boolean; message: string }>(
            "library_start_bpm_analysis",
            { trackId },
          ),
        (result) => setStatusMessage(result.message),
      );
    } catch (cause) {
      setBpmAnalysisProgress({
        trackId,
        state: "failed",
        processedFrames: 0,
        totalFrames: null,
        candidateBpm: null,
        confidence: null,
        message: errorMessage(cause),
      });
      if (selectedTrackIdRef.current === trackId) {
        setError(errorMessage(cause));
      }
    }
  };

  const cancelBpmAnalysis = async () => {
    try {
      const cancelled = await invoke<boolean>("library_cancel_bpm_analysis");
      setStatusMessage(
        cancelled ? "Cancelling BPM analysis…" : "No BPM analysis is running",
      );
    } catch (cause) {
      setError(errorMessage(cause));
    }
  };

  const saveBpmCorrection = async (bpm: number | null) => {
    if (!selectedTrack) return;
    const trackId = selectedTrack.id;
    setBpmCorrectionBusy(true);
    setError("");
    try {
      await applyTrackActionResultIfSelected(
        trackId,
        () => selectedTrackIdRef.current,
        () => invoke("library_set_bpm_correction", { trackId, bpm }),
        () => {
          setStatusMessage(
            bpm === null
              ? "Manual BPM correction cleared"
              : `Manual BPM correction saved at ${bpm.toFixed(1)} BPM`,
          );
          setTempoTapState(initialTempoTapState());
        },
      );
      setRefreshNumber((value) => value + 1);
    } catch (cause) {
      if (selectedTrackIdRef.current === trackId) {
        setError(errorMessage(cause));
      }
    } finally {
      setBpmCorrectionBusy(false);
    }
  };

  const tapBpm = () => {
    const result = advanceTempoTapState(tempoTapState, performance.now());
    setTempoTapState(result.state);
    if (result.bpm !== null) setBpmCorrectionDraft(result.bpm.toFixed(1));
  };

  const clearBpmCorrectionDraft = () => {
    if (!selectedTrack) return;
    setBpmCorrectionDraft("");
    setTempoTapState(initialTempoTapState());
    if (selectedTrack.bpm_correction !== null) {
      void saveBpmCorrection(null);
    } else {
      setStatusMessage("Manual BPM correction draft cleared");
    }
  };

  const adjustDownbeatDraft = (deltaMs: number) => {
    if (
      !Number.isFinite(deltaMs) ||
      beatgridBpm === null ||
      beatgridDurationSeconds === null ||
      !Number.isFinite(beatgridDurationSeconds)
    ) {
      return;
    }
    const currentMs = beatgridDraftValid
      ? parsedDownbeatMs
      : (savedDownbeatMs ?? 0);
    const lastTrackMillisecond = Math.max(
      0,
      Math.ceil(beatgridDurationSeconds * 1_000) - 1,
    );
    const nextMs = Math.min(
      lastTrackMillisecond,
      Math.max(0, currentMs + deltaMs),
    );
    setBeatgridDraftSeconds((nextMs / 1_000).toFixed(3));
  };

  const saveBeatgridAnchor = async () => {
    if (
      !selectedTrack ||
      beatgridBpm === null ||
      !beatgridDraftValid ||
      !beatgridDraftChanged
    ) {
      return;
    }
    const trackId = selectedTrack.id;
    const firstDownbeatMs = parsedDownbeatMs;
    const savedBpm = beatgridBpm;
    const firstDownbeatSeconds = (firstDownbeatMs / 1_000).toFixed(3);
    setBeatgridBusy(true);
    setError("");
    try {
      await applyTrackActionResultIfSelected(
        trackId,
        () => selectedTrackIdRef.current,
        () =>
          invoke("library_set_beatgrid_anchor", {
            trackId,
            firstDownbeatMs,
          }),
        () => {
          setBeatgridAnchorState({
            trackId,
            firstDownbeatMs,
            loading: false,
          });
          setBeatgridDraftSeconds(firstDownbeatSeconds);
          setBeatgridMessage(
            `Saved manual 4/4 grid at ${savedBpm.toFixed(1)} BPM · first downbeat ${firstDownbeatSeconds} s.`,
          );
          setStatusMessage("Manual 4/4 beatgrid saved");
        },
      );
    } catch (cause) {
      if (selectedTrackIdRef.current === trackId) {
        setError(errorMessage(cause));
        setBeatgridMessage(
          "Beatgrid was not saved. Correct the value and retry.",
        );
      }
    } finally {
      setBeatgridBusy(false);
    }
  };

  const resetBeatgrid = async () => {
    if (!selectedTrack || savedDownbeatMs === null || beatgridBusy) return;
    const trackId = selectedTrack.id;
    setBeatgridBusy(true);
    setError("");
    try {
      await applyTrackActionResultIfSelected(
        trackId,
        () => selectedTrackIdRef.current,
        () =>
          invoke("library_set_beatgrid_anchor", {
            trackId,
            firstDownbeatMs: null,
          }),
        () => {
          setBeatgridAnchorState({
            trackId,
            firstDownbeatMs: null,
            loading: false,
          });
          setBeatgridDraftSeconds("");
          setBeatgridMessage("Manual beatgrid reset. No grid is saved.");
          setStatusMessage("Manual beatgrid reset");
        },
      );
    } catch (cause) {
      if (selectedTrackIdRef.current === trackId) {
        setError(errorMessage(cause));
        setBeatgridMessage("Beatgrid was not reset. Retry the action.");
      }
    } finally {
      setBeatgridBusy(false);
    }
  };

  const addPhraseSection = async () => {
    if (
      !selectedTrack ||
      phraseSectionsLoading ||
      phraseBusy ||
      phraseSections.length >= PHRASE_SECTION_LIMIT ||
      !phraseDraftValid ||
      phraseStartMs === null ||
      phraseEndMs === null
    ) {
      return;
    }
    const trackId = selectedTrack.id;
    setPhraseBusy(true);
    setError("");
    try {
      await applyTrackActionResultIfSelected(
        trackId,
        () => selectedTrackIdRef.current,
        () =>
          invoke<unknown>("library_add_phrase_section", {
            trackId,
            kind: phraseKind,
            startMs: phraseStartMs,
            endMs: phraseEndMs,
          }),
        (payload) => {
          const savedSection = validatePhraseSections([payload])[0];
          const nextSections = validatePhraseSections([
            ...phraseSections,
            savedSection,
          ]);
          setPhraseSectionsState({
            trackId,
            sections: nextSections,
            loading: false,
          });
          setPhraseStartDraft("");
          setPhraseEndDraft("");
          setPhraseMessage(
            `${PHRASE_SECTION_LABELS[savedSection.kind]} section saved at ${formatPhraseTime(savedSection.startMs)}–${formatPhraseTime(savedSection.endMs)}.`,
          );
          setStatusMessage("Manual phrase section saved");
        },
      );
    } catch (cause) {
      if (selectedTrackIdRef.current === trackId) {
        setError(errorMessage(cause));
        setPhraseMessage(
          "Phrase section was not saved. Adjust its range and retry.",
        );
      }
    } finally {
      setPhraseBusy(false);
    }
  };

  const removePhraseSection = async (sectionId: number) => {
    if (!selectedTrack || phraseSectionsLoading || phraseBusy) return;
    const trackId = selectedTrack.id;
    setPhraseBusy(true);
    setError("");
    try {
      await applyTrackActionResultIfSelected(
        trackId,
        () => selectedTrackIdRef.current,
        async () => {
          await invoke("library_remove_phrase_section", {
            trackId,
            sectionId,
          });
        },
        () => {
          const nextSections = phraseSections.filter(
            (section) => section.id !== sectionId,
          );
          setPhraseSectionsState({
            trackId,
            sections: nextSections,
            loading: false,
          });
          setPhraseMessage(
            nextSections.length === 0
              ? "No manual phrase sections saved. Add a section using its time range."
              : `${nextSections.length} manual phrase section${nextSections.length === 1 ? "" : "s"} saved for this track.`,
          );
          setStatusMessage("Manual phrase section removed");
        },
      );
    } catch (cause) {
      if (selectedTrackIdRef.current === trackId) {
        setError(errorMessage(cause));
        setPhraseMessage("Phrase section was not removed. Refresh and retry.");
      }
    } finally {
      setPhraseBusy(false);
    }
  };

  const retryPreparationMarkerLoad = () => {
    setError("");
    setPreparationMarkersLoadAttempt((attempt) => attempt + 1);
  };

  const addPreparationCuePoint = async () => {
    if (
      !selectedTrack ||
      preparationMarkersLoading ||
      preparationMarkersLoadFailed ||
      preparationMarkersBusy ||
      preparationCuePoints.length >= PREPARATION_CUE_POINT_LIMIT ||
      !preparationCueDraftValid ||
      preparationCuePositionMs === null
    ) {
      return;
    }
    const trackId = selectedTrack.id;
    setPreparationMarkersBusy(true);
    setError("");
    try {
      await applyTrackActionResultIfSelected(
        trackId,
        () => selectedTrackIdRef.current,
        () =>
          invoke<unknown>("library_add_preparation_cue_point", {
            trackId,
            name: preparationCueNameDraft.trim(),
            positionMs: preparationCuePositionMs,
          }),
        (payload) => {
          const savedCuePoint = validatePreparationCuePoints(
            [payload],
            selectedTrack.duration_seconds,
          )[0];
          const cuePoints = validatePreparationCuePoints(
            [...preparationCuePoints, savedCuePoint],
            selectedTrack.duration_seconds,
          );
          setPreparationMarkersState((current) =>
            current?.trackId === trackId
              ? { ...current, cuePoints, loading: false }
              : current,
          );
          setPreparationCueNameDraft("");
          setPreparationCueTimeDraft("");
          setPreparationMarkersMessage(
            `Manual cue point ${savedCuePoint.name} saved at ${formatPreparationTime(savedCuePoint.positionMs)}.`,
          );
          setStatusMessage("Manual preparation cue point saved");
        },
      );
    } catch (cause) {
      if (selectedTrackIdRef.current === trackId) {
        setError(errorMessage(cause));
        setPreparationMarkersMessage(
          "Cue point was not saved. Check its name and time, then retry.",
        );
      }
    } finally {
      setPreparationMarkersBusy(false);
    }
  };

  const removePreparationCuePoint = async (cuePointId: number) => {
    if (
      !selectedTrack ||
      preparationMarkersLoading ||
      preparationMarkersLoadFailed ||
      preparationMarkersBusy
    ) {
      return;
    }
    const trackId = selectedTrack.id;
    setPreparationMarkersBusy(true);
    setError("");
    try {
      await applyTrackActionResultIfSelected(
        trackId,
        () => selectedTrackIdRef.current,
        async () => {
          await invoke("library_remove_preparation_cue_point", {
            trackId,
            cuePointId,
          });
        },
        () => {
          const cuePoints = preparationCuePoints.filter(
            (cuePoint) => cuePoint.id !== cuePointId,
          );
          setPreparationMarkersState((current) =>
            current?.trackId === trackId
              ? { ...current, cuePoints, loading: false }
              : current,
          );
          setPreparationMarkersMessage(
            cuePoints.length === 0 && preparationLoopRegions.length === 0
              ? "No manual cue points or loop regions saved. Enter a time range to add one."
              : `${cuePoints.length} cue point${cuePoints.length === 1 ? "" : "s"} and ${preparationLoopRegions.length} loop region${preparationLoopRegions.length === 1 ? "" : "s"} saved for this track.`,
          );
          setMarkerAnalysisRefreshToken((value) => value + 1);
          setStatusMessage("Manual preparation cue point removed");
        },
      );
    } catch (cause) {
      if (selectedTrackIdRef.current === trackId) {
        setError(errorMessage(cause));
        setPreparationMarkersMessage(
          "Cue point was not removed. Refresh and retry.",
        );
      }
    } finally {
      setPreparationMarkersBusy(false);
    }
  };

  const addPreparationLoopRegion = async () => {
    if (
      !selectedTrack ||
      preparationMarkersLoading ||
      preparationMarkersLoadFailed ||
      preparationMarkersBusy ||
      preparationLoopRegions.length >= PREPARATION_LOOP_REGION_LIMIT ||
      !preparationLoopDraftValid ||
      preparationLoopStartMs === null ||
      preparationLoopEndMs === null
    ) {
      return;
    }
    const trackId = selectedTrack.id;
    setPreparationMarkersBusy(true);
    setError("");
    try {
      await applyTrackActionResultIfSelected(
        trackId,
        () => selectedTrackIdRef.current,
        () =>
          invoke<unknown>("library_add_preparation_loop_region", {
            trackId,
            name: preparationLoopNameDraft.trim(),
            startMs: preparationLoopStartMs,
            endMs: preparationLoopEndMs,
          }),
        (payload) => {
          const savedLoopRegion = validatePreparationLoopRegions(
            [payload],
            selectedTrack.duration_seconds,
          )[0];
          const loopRegions = validatePreparationLoopRegions(
            [...preparationLoopRegions, savedLoopRegion],
            selectedTrack.duration_seconds,
          );
          setPreparationMarkersState((current) =>
            current?.trackId === trackId
              ? { ...current, loopRegions, loading: false }
              : current,
          );
          setPreparationLoopNameDraft("");
          setPreparationLoopStartDraft("");
          setPreparationLoopEndDraft("");
          setPreparationMarkersMessage(
            `Manual loop region ${savedLoopRegion.name} saved from ${formatPreparationTime(savedLoopRegion.startMs)} to ${formatPreparationTime(savedLoopRegion.endMs)}.`,
          );
          setStatusMessage("Manual preparation loop region saved");
        },
      );
    } catch (cause) {
      if (selectedTrackIdRef.current === trackId) {
        setError(errorMessage(cause));
        setPreparationMarkersMessage(
          "Loop region was not saved. Check its name and range, then retry.",
        );
      }
    } finally {
      setPreparationMarkersBusy(false);
    }
  };

  const removePreparationLoopRegion = async (loopRegionId: number) => {
    if (
      !selectedTrack ||
      preparationMarkersLoading ||
      preparationMarkersLoadFailed ||
      preparationMarkersBusy
    ) {
      return;
    }
    const trackId = selectedTrack.id;
    setPreparationMarkersBusy(true);
    setError("");
    try {
      await applyTrackActionResultIfSelected(
        trackId,
        () => selectedTrackIdRef.current,
        async () => {
          await invoke("library_remove_preparation_loop_region", {
            trackId,
            loopRegionId,
          });
        },
        () => {
          const loopRegions = preparationLoopRegions.filter(
            (loopRegion) => loopRegion.id !== loopRegionId,
          );
          setPreparationMarkersState((current) =>
            current?.trackId === trackId
              ? { ...current, loopRegions, loading: false }
              : current,
          );
          setPreparationMarkersMessage(
            preparationCuePoints.length === 0 && loopRegions.length === 0
              ? "No manual cue points or loop regions saved. Enter a time range to add one."
              : `${preparationCuePoints.length} cue point${preparationCuePoints.length === 1 ? "" : "s"} and ${loopRegions.length} loop region${loopRegions.length === 1 ? "" : "s"} saved for this track.`,
          );
          setMarkerAnalysisRefreshToken((value) => value + 1);
          setStatusMessage("Manual preparation loop region removed");
        },
      );
    } catch (cause) {
      if (selectedTrackIdRef.current === trackId) {
        setError(errorMessage(cause));
        setPreparationMarkersMessage(
          "Loop region was not removed. Refresh and retry.",
        );
      }
    } finally {
      setPreparationMarkersBusy(false);
    }
  };

  const exportBackup = async () => {
    setError("");
    try {
      const path = await invoke<string | null>("library_export_backup");
      if (path) setStatusMessage(`Library backup saved to ${path}`);
    } catch (cause) {
      setError(errorMessage(cause));
    }
  };

  const createCollection = async () => {
    if (!collectionName.trim()) return;
    setActionBusy(true);
    setError("");
    try {
      const collection = await invoke<Collection>("library_create_collection", {
        name: collectionName,
        kind: collectionKind,
      });
      setCollectionName("");
      dispatchCollectionSelection({
        type: "browse",
        collectionId: collection.id,
      });
      setFolderId(null);
      setFilter("all");
      refresh();
      setStatusMessage(
        `${collection.kind === "crate" ? "Crate" : "Playlist"} created`,
      );
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setActionBusy(false);
    }
  };

  const renameCollection = async () => {
    if (!activeCollection || !renameDraft.trim()) return;
    setActionBusy(true);
    setError("");
    try {
      await invoke("library_rename_collection", {
        collectionId: activeCollection.id,
        name: renameDraft,
      });
      setRenameDraft("");
      refresh();
      setStatusMessage("Collection renamed");
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setActionBusy(false);
    }
  };

  const deleteCollection = async () => {
    if (!activeCollection) return;
    setActionBusy(true);
    setError("");
    try {
      await invoke("library_delete_collection", {
        collectionId: activeCollection.id,
      });
      dispatchCollectionSelection({ type: "browse", collectionId: null });
      setFilter("all");
      refresh();
      setStatusMessage(
        "Collection deleted. Source audio files were not changed.",
      );
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setActionBusy(false);
    }
  };

  const addSelectedToCollection = async () => {
    if (!selectedTrack || !addTargetCollectionId) return;
    setActionBusy(true);
    setError("");
    try {
      await invoke("library_add_track_to_collection", {
        collectionId: addTargetCollectionId,
        trackId: selectedTrack.id,
      });
      refresh();
      setStatusMessage(
        `Added “${selectedTrack.title}” to ${addTargetCollection?.name ?? "collection"}`,
      );
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setActionBusy(false);
    }
  };

  const removeFromCollection = async (trackId: string) => {
    if (!collectionId) return;
    try {
      await invoke("library_remove_track_from_collection", {
        collectionId,
        trackId,
      });
      refresh();
    } catch (cause) {
      setError(errorMessage(cause));
    }
  };

  const movePlaylistTrack = async (trackId: string, delta: -1 | 1) => {
    if (!collectionId) return;
    try {
      await invoke("library_move_playlist_track", {
        collectionId,
        trackId,
        delta,
      });
      refresh();
    } catch (cause) {
      setError(errorMessage(cause));
    }
  };

  const setTrackFavorite = async (trackId: string, favorite: boolean) => {
    if (favoriteBusy) return;
    setFavoriteBusy(true);
    setError("");
    try {
      await invoke("library_set_favorite", {
        trackId,
        favorite,
      });
      refresh();
      setStatusMessage(
        favorite
          ? "Track added to favorites."
          : "Track removed from favorites.",
      );
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setFavoriteBusy(false);
    }
  };

  const toggleFavorite = async () => {
    if (!selectedTrack) return;
    await setTrackFavorite(selectedTrack.id, !selectedTrack.favorite);
  };

  const sendPreparationMarker = async (
    kind: "cue" | "loop",
    markerId: number,
    deck: 0 | 1,
  ) => {
    if (!selectedTrack || !onLoadPreparedMarker) return;
    const loaded = await onLoadPreparedMarker(
      selectedTrack.id,
      selectedTrack.title,
      kind,
      markerId,
      deck,
    );
    if (loaded && selectedTrackIdRef.current === selectedTrack.id) {
      setStatusMessage(
        `Preparation ${kind} loaded to Deck ${deck === 0 ? "A" : "B"}.`,
      );
    }
  };

  const saveMetadata = async () => {
    if (!selectedTrack) return;
    try {
      await invoke("library_update_track_metadata", {
        trackId: selectedTrack.id,
        title: metadataDraft.title,
        artist: metadataDraft.artist,
        album: metadataDraft.album,
      });
      setEditingMetadata(false);
      refresh();
      setStatusMessage(
        "SAYT-only track details saved. The source file was not changed.",
      );
    } catch (cause) {
      setError(errorMessage(cause));
    }
  };

  const loadSelected = async (deck: 0 | 1) => {
    if (
      !selectedTrack ||
      !selectedTrack.load_supported ||
      selectedTrack.missing
    )
      return;
    await onLoadTrack(selectedTrack.id, deck, selectedTrack.title);
  };

  const changeSort = (field: string) => {
    if (sort === field) setDescending((value) => !value);
    else {
      setSort(field);
      setDescending(false);
    }
    setOffset(0);
  };

  const chooseCollection = (collection: Collection) => {
    dispatchCollectionSelection({
      type: "browse",
      collectionId: collection.id,
    });
    setFolderId(null);
    setFilter("all");
    setOffset(0);
  };

  const renderCollectionList = (items: Collection[]) =>
    items.map((collection) => (
      <button
        className={`library-side-item ${collectionId === collection.id ? "selected" : ""}`}
        key={collection.id}
        type="button"
        aria-current={collectionId === collection.id ? "page" : undefined}
        onClick={() => chooseCollection(collection)}
      >
        <span className="library-side-item-name">{collection.name}</span>
        <span className="library-side-count">{collection.item_count}</span>
      </button>
    ));

  return (
    <section
      className={`music-library${workspace === "preparation" ? " music-library--preparation" : ""}`}
      aria-label={
        workspace === "preparation"
          ? "Track preparation workspace"
          : "Music library manager"
      }
    >
      <header className="library-toolbar">
        {(workspace !== "library" || libraryViewMode !== "bridge") && (
          <label className="library-search">
            <span className="library-search-glyph" aria-hidden="true">
              ⌕
            </span>
            <span className="sr-only">Search tracks</span>
            <input
              type="search"
              value={searchDraft}
              maxLength={MAX_SEARCH_CHARS}
              onChange={(event) => setSearchDraft(event.target.value)}
              placeholder="Search title, artist, album, or folder…"
            />
          </label>
        )}
        {workspace === "library" && (
          <div
            className="library-view-switch"
            role="group"
            aria-label="Library layout"
          >
            <button
              type="button"
              aria-pressed={libraryViewMode === "browse"}
              className={libraryViewMode === "browse" ? "active" : ""}
              onClick={() => setLibraryViewMode("browse")}
            >
              Browse
            </button>
            <button
              type="button"
              aria-pressed={libraryViewMode === "manage"}
              className={libraryViewMode === "manage" ? "active" : ""}
              onClick={() => setLibraryViewMode("manage")}
            >
              Manage
            </button>
            <button
              type="button"
              aria-pressed={libraryViewMode === "bridge"}
              className={libraryViewMode === "bridge" ? "active" : ""}
              onClick={() => setLibraryViewMode("bridge")}
            >
              Bridge
            </button>
          </div>
        )}
        {(workspace !== "library" || libraryViewMode !== "bridge") && (
          <div className="library-toolbar-actions">
            <button
              className="library-button secondary"
              type="button"
              onClick={exportBackup}
            >
              Export backup
            </button>
            <button
              className="library-button primary"
              type="button"
              onClick={importFolders}
              disabled={scanning}
            >
              {scanning ? "Scanning folders…" : "Import folders"}
            </button>
          </div>
        )}
      </header>

      {(error || statusMessage) && (
        <div
          className={error ? "library-message error" : "library-message"}
          role={error ? "alert" : "status"}
        >
          <span>{error || statusMessage}</span>
          <button
            type="button"
            aria-label="Dismiss library message"
            onClick={() => {
              setError("");
              setStatusMessage("");
            }}
          >
            ×
          </button>
        </div>
      )}

      {scanning && scanProgress && (
        <div className="library-scan-status" role="status" aria-live="polite">
          <div className="library-scan-copy">
            <strong>Scanning local music</strong>
            <span>
              {scanProgress.files_seen} audio files checked ·{" "}
              {scanProgress.tracks_indexed} indexed · {scanProgress.unsupported}{" "}
              not loadable
            </span>
          </div>
          <progress aria-label="Audio files scanned so far" />
          <button
            className="library-button secondary compact"
            type="button"
            onClick={cancelScan}
          >
            Cancel scan
          </button>
        </div>
      )}

      {workspace === "library" && libraryViewMode === "bridge" ? (
        <BridgeWorkspace
          loadingDeck={loadingDeck}
          onLoadTrack={onLoadTrack}
          onLibraryChanged={refresh}
        />
      ) : workspace === "library" && libraryViewMode === "browse" ? (
        <LibraryBrowseView
          tracks={tracks}
          loading={loading}
          catalogError={catalogError}
          search={search}
          filter={filter}
          collections={collections}
          collectionId={collectionId}
          selectedFolderName={selectedFolderName}
          folderOptions={folders.map((folder) => ({
            id: folder.id,
            label: folderDisplayLabels.get(folder.id) ?? folder.path,
            trackCount: folder.track_count,
          }))}
          selectedFolderId={folderId}
          hasFolders={folders.length > 0}
          selectedTrackId={selectedId}
          loadingTrack={loadingTrack}
          artworkPreview={artworkPreview}
          sort={sort}
          descending={descending}
          loadingDeck={loadingDeck}
          onSelectFilter={selectView}
          onSelectCollection={chooseCollection}
          onSelectFolder={(id) => {
            setFolderId(id);
            dispatchCollectionSelection({ type: "browse", collectionId: null });
            setFilter("all");
            setOffset(0);
          }}
          onManageCollections={() => setLibraryViewMode("manage")}
          onSelectTrack={selectTrack}
          onInspectTrack={(trackId) => {
            selectTrack(trackId);
            setLibraryViewMode("manage");
          }}
          onArtworkError={(trackId) =>
            setArtworkPreview({
              trackId,
              status: "failed",
              dataUrl: null,
            })
          }
          onRetryArtwork={() => setArtworkLoadAttempt((attempt) => attempt + 1)}
          onSetFavorite={(trackId, favorite) =>
            void setTrackFavorite(trackId, favorite)
          }
          favoriteBusy={favoriteBusy}
          onLoadTrack={onLoadTrack}
          onQueueTrack={onQueueTrack}
          onAddStudioTrack={
            onAddStudioTrack
              ? (id, title, seconds) => {
                  const added = onAddStudioTrack(id, title, seconds);
                  setStatusMessage(
                    added
                      ? `${title} added to Studio.`
                      : "Could not add this track to the Studio arrangement.",
                  );
                  return added;
                }
              : undefined
          }
          onSortField={(field) => {
            if (sort !== field) setDescending(false);
            setSort(field);
            setOffset(0);
          }}
          onToggleSortDirection={() => {
            setDescending((value) => !value);
            setOffset(0);
          }}
          onPageChange={setOffset}
          onImportFolders={importFolders}
          onRetry={refresh}
          onClearView={() => {
            setSearchDraft("");
            setSearch("");
            selectView("all");
          }}
          onClearSearch={() => {
            setSearchDraft("");
            setSearch("");
            setOffset(0);
          }}
        />
      ) : (
        <div className="library-layout">
          <aside className="library-sidebar" aria-label="Library navigation">
            <section className="library-nav-group">
              <h2>QUICK ACCESS</h2>
              {(
                [
                  ["All Tracks", "all"],
                  ["Recently Added", "recent"],
                  ["Missing Files", "missing"],
                  ["Unanalyzed", "unanalyzed"],
                  ["Favorites", "favorites"],
                  ["Unsupported", "unsupported"],
                ] as const
              ).map(([label, value]) => (
                <button
                  className={`library-side-item ${filter === value && !collectionId && folderId === null ? "selected" : ""}`}
                  key={value}
                  title={
                    value === "unanalyzed"
                      ? "No BPM or key tags are present. Analyze a supported WAV or MP3 in Preparation."
                      : undefined
                  }
                  type="button"
                  aria-current={
                    filter === value && !collectionId && folderId === null
                      ? "page"
                      : undefined
                  }
                  onClick={() => selectView(value)}
                >
                  <span className="library-side-item-name">{label}</span>
                  {value === "all" && (
                    <span className="library-side-count">{tracks.total}</span>
                  )}
                </button>
              ))}
            </section>

            <section className="library-nav-group">
              <div className="library-sidebar-heading">
                <h2>CRATES</h2>
                <span>{collectionGroups.crates.length}</span>
              </div>
              {renderCollectionList(collectionGroups.crates)}
              {collectionGroups.crates.length === 0 && (
                <p className="library-side-empty">No crates yet</p>
              )}
            </section>

            <section className="library-nav-group">
              <div className="library-sidebar-heading">
                <h2>PLAYLISTS</h2>
                <span>{collectionGroups.playlists.length}</span>
              </div>
              {renderCollectionList(collectionGroups.playlists)}
              {collectionGroups.playlists.length === 0 && (
                <p className="library-side-empty">No playlists yet</p>
              )}
            </section>

            <section className="library-nav-group library-folders">
              <div className="library-sidebar-heading">
                <h2>FOLDERS</h2>
                <button
                  type="button"
                  aria-label="Add music folder"
                  onClick={importFolders}
                >
                  +
                </button>
              </div>
              {folders.map((folder) => (
                <FolderNavigationButton
                  folder={folder}
                  label={folderDisplayLabels.get(folder.id) ?? folder.path}
                  selected={folderId === folder.id}
                  onSelect={() => {
                    setFolderId(folder.id);
                    dispatchCollectionSelection({
                      type: "browse",
                      collectionId: null,
                    });
                    setFilter("all");
                    setOffset(0);
                  }}
                />
              ))}
              {folders.length === 0 && (
                <p className="library-side-empty">Import a folder to begin</p>
              )}
            </section>

            <section className="library-storage-note">
              <span className="library-storage-led" aria-hidden="true" />
              <div>
                <strong>LOCAL CATALOG</strong>
                <span>Source files stay in place</span>
              </div>
            </section>
          </aside>

          {workspace === "preparation" && (
            <button
              type="button"
              className="preparation-browser-toggle"
              aria-expanded={preparationBrowserOpen}
              aria-controls="preparation-track-browser"
              onClick={() => setPreparationBrowserOpen((open) => !open)}
            >
              {preparationBrowserOpen
                ? "Close track browser"
                : "Choose another track"}
            </button>
          )}
          <section
            id="preparation-track-browser"
            className="library-track-browser"
            aria-label="Track list"
            hidden={workspace === "preparation" && !preparationBrowserOpen}
          >
            <header className="library-browser-heading">
              <div>
                <p className="library-eyebrow">
                  {activeCollection
                    ? activeCollection.kind.toUpperCase()
                    : folderId !== null
                      ? "FOLDER"
                      : "LOCAL LIBRARY"}
                </p>
                <h2>
                  {activeCollection?.name ??
                    (folderId !== null
                      ? folders
                          .find((folder) => folder.id === folderId)
                          ?.path.split(/[\\/]/)
                          .filter(Boolean)
                          .at(-1)
                      : null) ??
                    filterLabel(filter)}
                </h2>
                <span>
                  {loading
                    ? "Loading tracks…"
                    : `${tracks.total.toLocaleString()} track${tracks.total === 1 ? "" : "s"}`}
                </span>
              </div>
              {activeCollection && (
                <div className="library-collection-actions">
                  <button
                    className="library-button secondary compact"
                    type="button"
                    disabled={actionBusy}
                    onClick={() => setRenameDraft(activeCollection.name)}
                  >
                    Rename
                  </button>
                  <button
                    className="library-button secondary compact danger"
                    type="button"
                    disabled={actionBusy}
                    onClick={() => void deleteCollection()}
                  >
                    Delete
                  </button>
                </div>
              )}
            </header>

            {renameDraft && activeCollection && (
              <form
                className="library-inline-form"
                onSubmit={(event) => {
                  event.preventDefault();
                  void renameCollection();
                }}
              >
                <label>
                  Rename {activeCollection.kind}
                  <input
                    value={renameDraft}
                    maxLength={64}
                    onChange={(event) => setRenameDraft(event.target.value)}
                  />
                </label>
                <button
                  className="library-button primary compact"
                  type="submit"
                  disabled={actionBusy}
                >
                  Save name
                </button>
                <button
                  className="library-button secondary compact"
                  type="button"
                  onClick={() => setRenameDraft("")}
                >
                  Cancel
                </button>
              </form>
            )}

            <form
              className="library-create-row"
              onSubmit={(event) => {
                event.preventDefault();
                void createCollection();
              }}
            >
              <label className="sr-only" htmlFor="library-collection-name">
                New crate or playlist name
              </label>
              <input
                id="library-collection-name"
                value={collectionName}
                maxLength={64}
                onChange={(event) => setCollectionName(event.target.value)}
                placeholder="Name a crate or playlist…"
              />
              <select
                aria-label="New collection type"
                value={collectionKind}
                onChange={(event) =>
                  setCollectionKind(event.target.value as "crate" | "playlist")
                }
              >
                <option value="crate">Crate</option>
                <option value="playlist">Playlist</option>
              </select>
              <button
                className="library-button secondary compact"
                type="submit"
                disabled={actionBusy || !collectionName.trim()}
              >
                Create
              </button>
              {selectedTrack && collections.length > 0 && (
                <>
                  <select
                    aria-label="Choose collection for selected track"
                    value={addTargetCollectionId ?? ""}
                    onChange={(event) =>
                      dispatchCollectionSelection({
                        type: "choose-add-target",
                        collectionId: event.target.value || null,
                      })
                    }
                  >
                    <option value="">Choose collection</option>
                    {collections.map((collection) => (
                      <option value={collection.id} key={collection.id}>
                        {collection.name}
                      </option>
                    ))}
                  </select>
                  <button
                    className="library-button secondary compact"
                    type="button"
                    disabled={actionBusy || !addTargetCollectionId}
                    onClick={() => void addSelectedToCollection()}
                  >
                    Add selected
                  </button>
                </>
              )}
            </form>

            <div className="library-table-scroll">
              <table className="library-table">
                <thead>
                  <tr>
                    <th className="library-index-column">#</th>
                    <th>
                      <button type="button" onClick={() => changeSort("title")}>
                        TITLE
                        {sort === "title" ? (descending ? " ↓" : " ↑") : ""}
                      </button>
                    </th>
                    <th>
                      <button
                        type="button"
                        onClick={() => changeSort("artist")}
                      >
                        ARTIST
                        {sort === "artist" ? (descending ? " ↓" : " ↑") : ""}
                      </button>
                    </th>
                    <th>
                      <button type="button" onClick={() => changeSort("album")}>
                        ALBUM
                        {sort === "album" ? (descending ? " ↓" : " ↑") : ""}
                      </button>
                    </th>
                    <th>
                      <button
                        type="button"
                        onClick={() => changeSort("duration")}
                      >
                        TIME
                        {sort === "duration" ? (descending ? " ↓" : " ↑") : ""}
                      </button>
                    </th>
                    <th>
                      <button type="button" onClick={() => changeSort("bpm")}>
                        BPM{sort === "bpm" ? (descending ? " ↓" : " ↑") : ""}
                      </button>
                    </th>
                    <th>KEY</th>
                    <th>
                      <button
                        type="button"
                        onClick={() => changeSort("format")}
                      >
                        FORMAT
                        {sort === "format" ? (descending ? " ↓" : " ↑") : ""}
                      </button>
                    </th>
                    {activeCollection?.kind === "playlist" && <th>ORDER</th>}
                    {activeCollection && <th>COLLECTION</th>}
                  </tr>
                </thead>
                <tbody>
                  {tracks.items.map((track, index) => (
                    <tr
                      className={selectedId === track.id ? "selected" : ""}
                      key={track.id}
                    >
                      <td className="library-index-column">
                        {offset + index + 1}
                      </td>
                      <td className="library-title-cell">
                        <button
                          type="button"
                          className="library-track-select"
                          aria-pressed={selectedId === track.id}
                          onClick={() => selectTrack(track.id)}
                        >
                          <span
                            className="track-status-led"
                            data-state={
                              track.missing
                                ? "missing"
                                : track.load_supported
                                  ? "ready"
                                  : "unsupported"
                            }
                            aria-hidden="true"
                          />
                          <span className="track-title-copy">
                            <strong title={track.title}>{track.title}</strong>
                            <small>
                              {track.missing
                                ? "MISSING FILE"
                                : track.load_supported
                                  ? "AUDIO ANALYSIS CANDIDATE"
                                  : track.import_state === "unreadable"
                                    ? "METADATA UNREADABLE"
                                    : "METADATA ONLY"}
                            </small>
                          </span>
                        </button>
                      </td>
                      <td title={track.artist ?? "No artist tag"}>
                        {track.artist ?? "—"}
                      </td>
                      <td title={track.album ?? "No album tag"}>
                        {track.album ?? "—"}
                      </td>
                      <td className="library-time-cell">
                        {formatDuration(track.duration_seconds)}
                      </td>
                      <td className="library-mono-cell">
                        {effectiveBpm(track)?.toFixed(1) ?? "—"}
                      </td>
                      <td className="library-mono-cell">
                        {track.musical_key ?? "—"}
                      </td>
                      <td>
                        <span className="library-format-pill">
                          {track.format}
                        </span>
                      </td>
                      {activeCollection?.kind === "playlist" && (
                        <td className="playlist-order-cell">
                          <button
                            type="button"
                            aria-label={`Move ${track.title} up`}
                            disabled={index === 0}
                            onClick={() => void movePlaylistTrack(track.id, -1)}
                          >
                            ↑
                          </button>
                          <button
                            type="button"
                            aria-label={`Move ${track.title} down`}
                            disabled={
                              index === tracks.items.length - 1 &&
                              offset + index === tracks.total - 1
                            }
                            onClick={() => void movePlaylistTrack(track.id, 1)}
                          >
                            ↓
                          </button>
                        </td>
                      )}
                      {activeCollection && (
                        <td>
                          <button
                            className="library-remove-item"
                            type="button"
                            onClick={() => void removeFromCollection(track.id)}
                          >
                            Remove
                          </button>
                        </td>
                      )}
                    </tr>
                  ))}
                </tbody>
              </table>
              {!loading && tracks.items.length === 0 && (
                <div className="library-empty-state">
                  <div className="library-empty-mark" aria-hidden="true">
                    ♫
                  </div>
                  <h3>
                    {search
                      ? "No matching tracks"
                      : folders.length === 0
                        ? "Your library is empty"
                        : "No tracks in this view"}
                  </h3>
                  <p>
                    {search
                      ? "Try a shorter search or clear the filter."
                      : folders.length === 0
                        ? "Select a local music folder to build your catalog. SAYT indexes your files in place."
                        : "Choose another library view or import another folder."}
                  </p>
                  {folders.length === 0 && (
                    <button
                      className="library-button primary"
                      type="button"
                      onClick={importFolders}
                    >
                      Choose music folders
                    </button>
                  )}
                </div>
              )}
              {loading && (
                <div className="library-loading-state" role="status">
                  Loading your local catalog…
                </div>
              )}
            </div>

            <footer className="library-pagination">
              <span>
                {tracks.total === 0
                  ? "0 tracks"
                  : `${offset + 1}–${Math.min(offset + tracks.items.length, tracks.total)} of ${tracks.total.toLocaleString()}`}
              </span>
              <div>
                <button
                  className="library-button secondary compact"
                  type="button"
                  disabled={currentPage <= 1 || loading}
                  onClick={() => setOffset(Math.max(0, offset - PAGE_SIZE))}
                >
                  Previous
                </button>
                <span>
                  Page {currentPage} of {pageCount}
                </span>
                <button
                  className="library-button secondary compact"
                  type="button"
                  disabled={currentPage >= pageCount || loading}
                  onClick={() => setOffset(offset + PAGE_SIZE)}
                >
                  Next
                </button>
              </div>
            </footer>
          </section>

          <aside
            className="library-inspector"
            aria-label="Selected track details"
          >
            {selectedTrack ? (
              <>
                <header className="library-inspector-heading">
                  <p className="library-eyebrow">TRACK INSPECTOR</p>
                  <button
                    className={`library-favorite ${selectedTrack.favorite ? "active" : ""}`}
                    type="button"
                    disabled={favoriteBusy}
                    aria-pressed={selectedTrack.favorite}
                    onClick={() => void toggleFavorite()}
                  >
                    {selectedTrack.favorite ? "★" : "☆"}
                    <span className="sr-only">
                      {selectedTrack.favorite
                        ? "Remove favorite"
                        : "Add favorite"}
                    </span>
                  </button>
                </header>
                <LibraryTrackArtwork
                  track={selectedTrack}
                  preview={artworkPreview}
                  onArtworkError={(trackId) =>
                    setArtworkPreview({
                      trackId,
                      status: "failed",
                      dataUrl: null,
                    })
                  }
                />
                {artworkPreview?.trackId === selectedTrack.id &&
                  artworkPreview.status === "failed" && (
                    <button
                      className="library-text-button library-artwork-retry"
                      type="button"
                      aria-label="Retry artwork read"
                      onClick={() =>
                        setArtworkLoadAttempt((attempt) => attempt + 1)
                      }
                    >
                      Retry artwork read
                    </button>
                  )}

                <div className="library-inspector-title">
                  {editingMetadata ? (
                    <div className="library-metadata-form">
                      <label>
                        Title
                        <input
                          value={metadataDraft.title}
                          maxLength={200}
                          onChange={(event) =>
                            setMetadataDraft({
                              ...metadataDraft,
                              title: event.target.value,
                            })
                          }
                        />
                      </label>
                      <label>
                        Artist
                        <input
                          value={metadataDraft.artist}
                          maxLength={200}
                          onChange={(event) =>
                            setMetadataDraft({
                              ...metadataDraft,
                              artist: event.target.value,
                            })
                          }
                        />
                      </label>
                      <label>
                        Album
                        <input
                          value={metadataDraft.album}
                          maxLength={200}
                          onChange={(event) =>
                            setMetadataDraft({
                              ...metadataDraft,
                              album: event.target.value,
                            })
                          }
                        />
                      </label>
                      <div className="library-inspector-actions">
                        <button
                          className="library-button primary compact"
                          type="button"
                          onClick={() => void saveMetadata()}
                        >
                          Save details
                        </button>
                        <button
                          className="library-button secondary compact"
                          type="button"
                          onClick={() => setEditingMetadata(false)}
                        >
                          Cancel
                        </button>
                      </div>
                    </div>
                  ) : (
                    <>
                      <h3 title={selectedTrack.title}>{selectedTrack.title}</h3>
                      <p>{selectedTrack.artist ?? "Unknown artist"}</p>
                      <span>{selectedTrack.album ?? "No album tag"}</span>
                      <button
                        className="library-text-button"
                        type="button"
                        onClick={() => setEditingMetadata(true)}
                      >
                        Edit SAYT details
                      </button>
                    </>
                  )}
                </div>

                <dl className="library-metadata-grid">
                  <div>
                    <dt>DURATION</dt>
                    <dd>{formatDuration(selectedTrack.duration_seconds)}</dd>
                  </div>
                  <div>
                    <dt>FORMAT</dt>
                    <dd>{selectedTrack.format}</dd>
                  </div>
                  <div>
                    <dt>BPM TAG</dt>
                    <dd>{selectedTrack.bpm?.toFixed(1) ?? "Not tagged"}</dd>
                  </div>
                  <div>
                    <dt>BPM IN USE</dt>
                    <dd>
                      {effectiveBpm(selectedTrack)?.toFixed(1) ?? "Not set"}
                    </dd>
                  </div>
                  <div>
                    <dt>KEY TAG</dt>
                    <dd>{selectedTrack.musical_key ?? "Not tagged"}</dd>
                  </div>
                  <div>
                    <dt>FILE SIZE</dt>
                    <dd>{formatFileSize(selectedTrack.file_size)}</dd>
                  </div>
                  <div>
                    <dt>DUPLICATE COPIES</dt>
                    <dd>
                      {selectedTrack.duplicate_locations > 1
                        ? selectedTrack.duplicate_locations
                        : "None"}
                    </dd>
                  </div>
                  <div className="metadata-full-width">
                    <dt>FILE LOCATION</dt>
                    <dd title={selectedTrack.path}>{selectedTrack.path}</dd>
                  </div>
                </dl>

                <section
                  className="library-analysis-panel"
                  aria-label="Track BPM analysis"
                >
                  <div className="library-analysis-heading">
                    <p className="library-eyebrow">LOCAL BPM ANALYSIS</p>
                    {selectedAnalysisProgress?.state === "preparing" ||
                    selectedAnalysisProgress?.state === "analyzing" ? (
                      <span>Working</span>
                    ) : null}
                  </div>
                  <p className="library-analysis-result" aria-live="polite">
                    {selectedAnalysisProgress?.state === "preparing" ||
                    selectedAnalysisProgress?.state === "analyzing"
                      ? selectedAnalysisProgress.message
                      : selectedTrack.bpm_analysis_status === "estimated"
                        ? `Estimated ${selectedTrack.bpm_analysis_candidate?.toFixed(1)} BPM · ${(100 * (selectedTrack.bpm_analysis_confidence ?? 0)).toFixed(0)}% periodicity score (heuristic)`
                        : selectedTrack.bpm_analysis_status === "uncertain"
                          ? selectedTrack.bpm_analysis_candidate === null
                            ? "Uncertain · no stable tempo candidate found"
                            : `Uncertain · ${selectedTrack.bpm_analysis_candidate.toFixed(1)} BPM candidate · ${(100 * (selectedTrack.bpm_analysis_confidence ?? 0)).toFixed(0)}% periodicity score (heuristic)`
                          : selectedTrack.bpm
                            ? `File tag: ${selectedTrack.bpm.toFixed(1)} BPM · not analyzed`
                            : "Not analyzed · results come from local WAV or MP3 audio"}
                  </p>
                  <LibraryWaveformPreview
                    trackTitle={selectedTrack.title}
                    durationSeconds={selectedTrack.duration_seconds}
                    beatgrid={beatgridPreview}
                    candidateGrid={
                      automaticGrid?.trackId === selectedTrack.id
                        ? automaticGrid.grid
                        : null
                    }
                    phraseSections={phraseSections}
                    phraseProposals={phraseProposalOverlays}
                    markerSuggestions={markerSuggestionOverlays}
                    preparationCuePoints={preparationCuePoints}
                    preparationLoopRegions={preparationLoopRegions}
                    loading={
                      trackWaveform === null ||
                      trackWaveform.trackId !== selectedTrack.id ||
                      trackWaveform.loading
                    }
                    peaks={
                      trackWaveform?.trackId === selectedTrack.id
                        ? trackWaveform.peaks
                        : null
                    }
                  />
                  <AutomaticBeatgridControls
                    key={selectedTrack.id}
                    trackId={selectedTrack.id}
                    durationSeconds={selectedTrack.duration_seconds}
                    effectiveBpm={beatgridBpm}
                    hasCorrection={selectedTrack.bpm_correction !== null}
                    savedDownbeatMs={savedDownbeatMs}
                    available={
                      selectedTrack.load_supported && !selectedTrack.missing
                    }
                    onPreview={updateAutomaticPreview}
                    onChanged={automaticGridChanged}
                  />
                  <AutomaticKeyControls
                    key={selectedTrack.id}
                    trackId={selectedTrack.id}
                    metadataKey={selectedTrack.musical_key}
                    available={
                      selectedTrack.load_supported && !selectedTrack.missing
                    }
                  />
                  {selectedAnalysisProgress?.state === "analyzing" &&
                  selectedAnalysisProgress.totalFrames !== null &&
                  selectedAnalysisProgress.totalFrames > 0 ? (
                    <progress
                      className="library-analysis-progress"
                      aria-label="BPM analysis progress"
                      max={selectedAnalysisProgress.totalFrames}
                      value={Math.min(
                        selectedAnalysisProgress.processedFrames,
                        selectedAnalysisProgress.totalFrames,
                      )}
                    />
                  ) : null}
                  <div className="library-analysis-actions">
                    <button
                      className="library-button secondary compact"
                      type="button"
                      disabled={
                        bpmAnalysisBusy ||
                        !selectedTrack.load_supported ||
                        selectedTrack.missing
                      }
                      onClick={() => void analyzeSelectedBpm()}
                    >
                      Analyze local audio
                    </button>
                    {bpmAnalysisBusy ? (
                      <button
                        className="library-button secondary compact"
                        type="button"
                        onClick={() => void cancelBpmAnalysis()}
                      >
                        Cancel
                      </button>
                    ) : null}
                  </div>
                  <label className="library-bpm-correction">
                    Manual BPM correction
                    <input
                      type="number"
                      min={BPM_CORRECTION_MIN}
                      max={BPM_CORRECTION_MAX}
                      step={0.1}
                      value={bpmCorrectionDraft}
                      onChange={(event) => {
                        setTempoTapState(initialTempoTapState());
                        setBpmCorrectionDraft(event.target.value);
                      }}
                      aria-label="Manual BPM correction"
                    />
                  </label>
                  <div
                    className="library-tempo-presets"
                    aria-label="Tempo correction presets"
                  >
                    <button
                      className="library-button secondary compact"
                      type="button"
                      aria-label="Tap tempo to stage a BPM correction"
                      onClick={tapBpm}
                    >
                      TAP BPM
                    </button>
                    <button
                      className="library-button secondary compact"
                      type="button"
                      aria-label="Set correction to half the current BPM"
                      disabled={
                        bpmCorrectionBusy || halfTempoCorrection === null
                      }
                      onClick={() => {
                        if (halfTempoCorrection !== null) {
                          setTempoTapState(initialTempoTapState());
                          setBpmCorrectionDraft(halfTempoCorrection.toFixed(1));
                        }
                      }}
                    >
                      BPM /2
                    </button>
                    <button
                      className="library-button secondary compact"
                      type="button"
                      aria-label="Set correction to double the current BPM"
                      disabled={
                        bpmCorrectionBusy || doubleTempoCorrection === null
                      }
                      onClick={() => {
                        if (doubleTempoCorrection !== null) {
                          setTempoTapState(initialTempoTapState());
                          setBpmCorrectionDraft(
                            doubleTempoCorrection.toFixed(1),
                          );
                        }
                      }}
                    >
                      BPM ×2
                    </button>
                    <span aria-live="polite" aria-atomic="true">
                      {tempoTapState.message} Preset values need Save
                      correction.
                    </span>
                  </div>
                  <div className="library-analysis-actions">
                    <button
                      className="library-button primary compact"
                      type="button"
                      disabled={bpmCorrectionBusy || !bpmCorrectionValid}
                      onClick={() => {
                        void saveBpmCorrection(parsedBpmCorrection);
                      }}
                    >
                      Save correction
                    </button>
                    <button
                      className="library-button secondary compact"
                      type="button"
                      disabled={bpmCorrectionBusy}
                      onClick={clearBpmCorrectionDraft}
                    >
                      Clear
                    </button>
                  </div>
                  <small>
                    Corrections are stored in SAYT and never written into the
                    audio file. Analysis is cached by track identity and
                    algorithm version.
                  </small>
                  <fieldset
                    className="library-beatgrid-controls"
                    aria-label="Manual 4/4 beatgrid controls"
                  >
                    <legend>MANUAL 4/4 BEATGRID</legend>
                    <p className="library-beatgrid-tempo">
                      Grid BPM: {beatgridBpm?.toFixed(1) ?? "Set a valid tempo"}{" "}
                      · uses the saved correction, confident estimate, or file
                      tag
                    </p>
                    <div className="library-beatgrid-row">
                      <label className="library-beatgrid-offset">
                        First downbeat (seconds)
                        <input
                          type="number"
                          min={0}
                          max={beatgridDurationSeconds ?? undefined}
                          step={0.001}
                          value={beatgridDraftSeconds}
                          disabled={
                            beatgridLoading ||
                            beatgridBusy ||
                            beatgridBpm === null ||
                            beatgridDurationSeconds === null
                          }
                          onChange={(event) =>
                            setBeatgridDraftSeconds(event.target.value)
                          }
                          aria-label="First beat one downbeat position in seconds"
                        />
                      </label>
                      <button
                        className="library-button secondary compact"
                        type="button"
                        aria-label="Move the first downbeat one millisecond earlier"
                        disabled={
                          beatgridLoading ||
                          beatgridBusy ||
                          beatgridBpm === null ||
                          beatgridDurationSeconds === null
                        }
                        onClick={() => adjustDownbeatDraft(-1)}
                      >
                        −1 ms
                      </button>
                      <button
                        className="library-button secondary compact"
                        type="button"
                        aria-label="Move the first downbeat one millisecond later"
                        disabled={
                          beatgridLoading ||
                          beatgridBusy ||
                          beatgridBpm === null ||
                          beatgridDurationSeconds === null
                        }
                        onClick={() => adjustDownbeatDraft(1)}
                      >
                        +1 ms
                      </button>
                      <button
                        className="library-button primary compact"
                        type="button"
                        aria-label="Set and save the first downbeat"
                        disabled={
                          beatgridBusy ||
                          beatgridLoading ||
                          !beatgridDraftValid ||
                          !beatgridDraftChanged
                        }
                        onClick={() => void saveBeatgridAnchor()}
                      >
                        SET DOWNBEAT
                      </button>
                      <button
                        className="library-button secondary compact"
                        type="button"
                        aria-label="Reset the saved manual beatgrid"
                        disabled={
                          beatgridBusy ||
                          beatgridLoading ||
                          savedDownbeatMs === null
                        }
                        onClick={() => void resetBeatgrid()}
                      >
                        RESET GRID
                      </button>
                    </div>
                    <p className="library-beatgrid-status" aria-live="polite">
                      {beatgridMessage}
                      {beatgridDraftChanged && beatgridDraftValid
                        ? " The dashed markers are an unsaved preview."
                        : ""}{" "}
                      The existing waveform is a 160-bin summary; markers are a
                      manual grid preview, not a claim of beat detection.
                    </p>
                  </fieldset>
                  <AutomaticPhraseControls
                    key={`phrases-${selectedTrack.id}`}
                    trackId={selectedTrack.id}
                    durationSeconds={selectedTrack.duration_seconds}
                    available={
                      selectedTrack.load_supported && !selectedTrack.missing
                    }
                    manualSections={phraseSections}
                    onProposals={automaticPhrasesChanged}
                    onAccepted={automaticPhraseAccepted}
                  />
                  <AutomaticMarkerControls
                    key={`markers-${selectedTrack.id}`}
                    trackId={selectedTrack.id}
                    durationSeconds={selectedTrack.duration_seconds}
                    available={
                      selectedTrack.load_supported && !selectedTrack.missing
                    }
                    cuePoints={preparationCuePoints}
                    loopRegions={preparationLoopRegions}
                    markerAnalysisRefreshToken={markerAnalysisRefreshToken}
                    onSuggestions={automaticMarkersChanged}
                    onAccepted={automaticMarkerAccepted}
                  />
                  <section
                    className="library-phrase-map"
                    aria-label="Manual phrase map"
                  >
                    <div className="library-analysis-heading">
                      <p className="library-eyebrow">
                        MUSICAL STRUCTURE · MANUAL
                      </p>
                      <span>
                        {phraseSections.length}/{PHRASE_SECTION_LIMIT}
                      </span>
                    </div>
                    <p className="library-phrase-status" aria-live="polite">
                      {phraseSectionsLoading
                        ? "Loading saved manual phrase sections…"
                        : phraseMessage}
                    </p>
                    {phraseSections.length > 0 ? (
                      <ol className="library-phrase-list">
                        {phraseSections.map((section, index) => (
                          <li
                            className="library-phrase-card"
                            data-kind={section.kind}
                            key={section.id}
                          >
                            <span className="library-phrase-index">
                              {String(index + 1).padStart(2, "0")}
                            </span>
                            <strong>
                              {PHRASE_SECTION_LABELS[section.kind]}
                            </strong>
                            <time>
                              {formatPhraseTime(section.startMs)} –{" "}
                              {formatPhraseTime(section.endMs)}
                            </time>
                            <button
                              className="library-button secondary compact"
                              type="button"
                              aria-label={`Remove ${PHRASE_SECTION_LABELS[section.kind]} section at ${formatPhraseTime(section.startMs)}`}
                              disabled={phraseBusy || phraseSectionsLoading}
                              onClick={() =>
                                void removePhraseSection(section.id)
                              }
                            >
                              REMOVE
                            </button>
                          </li>
                        ))}
                      </ol>
                    ) : null}
                    <div className="library-phrase-editor">
                      <label>
                        Section
                        <select
                          value={phraseKind}
                          disabled={phraseBusy || phraseSectionsLoading}
                          onChange={(event) => {
                            setPhraseKind(
                              event.target.value as PhraseSectionKind,
                            );
                            setPhraseMessage("");
                          }}
                        >
                          {PHRASE_SECTION_KINDS.map((kind) => (
                            <option key={kind} value={kind}>
                              {PHRASE_SECTION_LABELS[kind]}
                            </option>
                          ))}
                        </select>
                      </label>
                      <label>
                        Start time (seconds)
                        <input
                          type="number"
                          min={0}
                          max={selectedTrack?.duration_seconds ?? undefined}
                          step={0.001}
                          value={phraseStartDraft}
                          disabled={
                            phraseBusy ||
                            phraseSectionsLoading ||
                            selectedTrack?.duration_seconds === null
                          }
                          onChange={(event) => {
                            setPhraseStartDraft(event.target.value);
                            setPhraseMessage("");
                          }}
                          aria-label="Phrase section start time in seconds"
                        />
                      </label>
                      <label>
                        End time (seconds)
                        <input
                          type="number"
                          min={0}
                          max={selectedTrack?.duration_seconds ?? undefined}
                          step={0.001}
                          value={phraseEndDraft}
                          disabled={
                            phraseBusy ||
                            phraseSectionsLoading ||
                            selectedTrack?.duration_seconds === null
                          }
                          onChange={(event) => {
                            setPhraseEndDraft(event.target.value);
                            setPhraseMessage("");
                          }}
                          aria-label="Phrase section end time in seconds"
                        />
                      </label>
                      <button
                        className="library-button primary compact"
                        type="button"
                        disabled={
                          phraseBusy ||
                          phraseSectionsLoading ||
                          phraseSections.length >= PHRASE_SECTION_LIMIT ||
                          !phraseDraftValid
                        }
                        onClick={() => void addPhraseSection()}
                      >
                        ADD PHRASE SECTION
                      </button>
                    </div>
                    {selectedTrack &&
                    !phraseSectionsLoading &&
                    phraseDraftValidationMessage ? (
                      <p
                        className="library-phrase-validation"
                        role="status"
                        aria-live="polite"
                      >
                        {phraseDraftValidationMessage}
                      </p>
                    ) : null}
                    <small>
                      Manual map sections remain user-authored and separate from
                      automatic proposals until you explicitly accept one.
                    </small>
                  </section>
                  <section
                    className="library-preparation-marker-panel"
                    aria-label="Manual cue and loop preparation"
                  >
                    <div className="library-analysis-heading">
                      <p className="library-eyebrow">
                        CUE &amp; LOOP PREPARATION · MANUAL
                      </p>
                      <span>
                        {formatPreparationMarkerCount(
                          preparationCuePoints.length,
                          PREPARATION_CUE_POINT_LIMIT,
                          preparationMarkerLoadStatus,
                        )}{" "}
                        cues ·{" "}
                        {formatPreparationMarkerCount(
                          preparationLoopRegions.length,
                          PREPARATION_LOOP_REGION_LIMIT,
                          preparationMarkerLoadStatus,
                        )}{" "}
                        loops
                      </span>
                    </div>
                    <p
                      className="library-preparation-marker-status"
                      aria-live="polite"
                    >
                      {preparationMarkersLoading
                        ? "Loading saved manual cue and loop markers…"
                        : preparationMarkersMessage}
                    </p>
                    {preparationMarkersLoadFailed ? (
                      <button
                        className="library-button secondary compact"
                        type="button"
                        onClick={retryPreparationMarkerLoad}
                      >
                        RETRY MARKER LOAD
                      </button>
                    ) : null}
                    <div className="library-preparation-marker-grid">
                      <div className="library-preparation-marker-group">
                        <div className="library-preparation-marker-group-heading">
                          <h3>Manual cue points</h3>
                          <span>
                            {formatPreparationMarkerCount(
                              preparationCuePoints.length,
                              PREPARATION_CUE_POINT_LIMIT,
                              preparationMarkerLoadStatus,
                            )}
                          </span>
                        </div>
                        {preparationCueDisplayState === "items" ? (
                          <ol className="library-preparation-marker-list">
                            {preparationCuePoints.map((cuePoint) => (
                              <li key={cuePoint.id}>
                                <strong>{cuePoint.name}</strong>
                                <time>
                                  {formatPreparationTime(cuePoint.positionMs)}
                                </time>
                                {onLoadPreparedMarker && (
                                  <div className="preparation-deck-actions">
                                    {([0, 1] as const).map((deck) => (
                                      <button
                                        key={deck}
                                        type="button"
                                        className="library-button secondary compact"
                                        aria-label={`Load cue ${cuePoint.name} to Deck ${deck === 0 ? "A" : "B"}`}
                                        disabled={
                                          !selectedTrack?.load_supported ||
                                          selectedTrack.missing ||
                                          loadingDeck !== null ||
                                          preparationMarkersBusy
                                        }
                                        onClick={() =>
                                          void sendPreparationMarker(
                                            "cue",
                                            cuePoint.id,
                                            deck,
                                          )
                                        }
                                      >
                                        {deck === 0 ? "A" : "B"}
                                      </button>
                                    ))}
                                  </div>
                                )}
                                <button
                                  className="library-button secondary compact"
                                  type="button"
                                  aria-label={`Remove cue point ${cuePoint.name} at ${formatPreparationTime(cuePoint.positionMs)}`}
                                  disabled={
                                    preparationMarkersBusy ||
                                    preparationMarkersLoading ||
                                    preparationMarkersLoadFailed
                                  }
                                  onClick={() =>
                                    void removePreparationCuePoint(cuePoint.id)
                                  }
                                >
                                  REMOVE
                                </button>
                              </li>
                            ))}
                          </ol>
                        ) : preparationCueDisplayState === "empty" ? (
                          <p className="library-preparation-marker-empty">
                            No manual cue points saved.
                          </p>
                        ) : null}
                        <div className="library-preparation-marker-editor">
                          <label>
                            Cue name
                            <input
                              type="text"
                              value={preparationCueNameDraft}
                              onChange={(event) =>
                                setPreparationCueNameDraft(event.target.value)
                              }
                              disabled={
                                preparationMarkersBusy ||
                                preparationMarkersLoading ||
                                preparationMarkersLoadFailed ||
                                !selectedTrackHasKnownDuration ||
                                preparationCuePoints.length >=
                                  PREPARATION_CUE_POINT_LIMIT
                              }
                              aria-label="Manual cue point name"
                            />
                          </label>
                          <label>
                            Cue time (seconds)
                            <input
                              type="number"
                              min={0}
                              max={selectedTrack.duration_seconds ?? undefined}
                              step={0.001}
                              value={preparationCueTimeDraft}
                              onChange={(event) =>
                                setPreparationCueTimeDraft(event.target.value)
                              }
                              disabled={
                                preparationMarkersBusy ||
                                preparationMarkersLoading ||
                                preparationMarkersLoadFailed ||
                                !selectedTrackHasKnownDuration ||
                                preparationCuePoints.length >=
                                  PREPARATION_CUE_POINT_LIMIT
                              }
                              aria-label="Manual cue point time in seconds"
                            />
                          </label>
                          <button
                            className="library-button primary compact"
                            type="button"
                            disabled={
                              preparationMarkersBusy ||
                              preparationMarkersLoading ||
                              preparationMarkersLoadFailed ||
                              !selectedTrackHasKnownDuration ||
                              preparationCuePoints.length >=
                                PREPARATION_CUE_POINT_LIMIT ||
                              !preparationCueDraftValid
                            }
                            onClick={() => void addPreparationCuePoint()}
                          >
                            ADD CUE POINT
                          </button>
                        </div>
                        {selectedTrack &&
                        !preparationMarkersLoading &&
                        !preparationMarkersLoadFailed &&
                        preparationCueDraftError ? (
                          <p
                            className="library-preparation-marker-validation"
                            role="status"
                            aria-live="polite"
                          >
                            {preparationCueDraftError}
                          </p>
                        ) : null}
                      </div>
                      <div className="library-preparation-marker-group">
                        <div className="library-preparation-marker-group-heading">
                          <h3>Manual loop regions</h3>
                          <span>
                            {formatPreparationMarkerCount(
                              preparationLoopRegions.length,
                              PREPARATION_LOOP_REGION_LIMIT,
                              preparationMarkerLoadStatus,
                            )}
                          </span>
                        </div>
                        {preparationLoopDisplayState === "items" ? (
                          <ol className="library-preparation-marker-list">
                            {preparationLoopRegions.map((loopRegion) => (
                              <li key={loopRegion.id}>
                                <strong>{loopRegion.name}</strong>
                                <time>
                                  {formatPreparationTime(loopRegion.startMs)}
                                  {" – "}
                                  {formatPreparationTime(loopRegion.endMs)}
                                </time>
                                {onLoadPreparedMarker && (
                                  <div className="preparation-deck-actions">
                                    {([0, 1] as const).map((deck) => (
                                      <button
                                        key={deck}
                                        type="button"
                                        className="library-button secondary compact"
                                        aria-label={`Load loop ${loopRegion.name} to Deck ${deck === 0 ? "A" : "B"}`}
                                        disabled={
                                          !selectedTrack?.load_supported ||
                                          selectedTrack.missing ||
                                          loadingDeck !== null ||
                                          preparationMarkersBusy
                                        }
                                        onClick={() =>
                                          void sendPreparationMarker(
                                            "loop",
                                            loopRegion.id,
                                            deck,
                                          )
                                        }
                                      >
                                        {deck === 0 ? "A" : "B"}
                                      </button>
                                    ))}
                                  </div>
                                )}
                                <button
                                  className="library-button secondary compact"
                                  type="button"
                                  aria-label={`Remove loop region ${loopRegion.name} from ${formatPreparationTime(loopRegion.startMs)} to ${formatPreparationTime(loopRegion.endMs)}`}
                                  disabled={
                                    preparationMarkersBusy ||
                                    preparationMarkersLoading ||
                                    preparationMarkersLoadFailed
                                  }
                                  onClick={() =>
                                    void removePreparationLoopRegion(
                                      loopRegion.id,
                                    )
                                  }
                                >
                                  REMOVE
                                </button>
                              </li>
                            ))}
                          </ol>
                        ) : preparationLoopDisplayState === "empty" ? (
                          <p className="library-preparation-marker-empty">
                            No manual loop regions saved.
                          </p>
                        ) : null}
                        <div className="library-preparation-marker-editor">
                          <label>
                            Loop name
                            <input
                              type="text"
                              value={preparationLoopNameDraft}
                              onChange={(event) =>
                                setPreparationLoopNameDraft(event.target.value)
                              }
                              disabled={
                                preparationMarkersBusy ||
                                preparationMarkersLoading ||
                                preparationMarkersLoadFailed ||
                                !selectedTrackHasKnownDuration ||
                                preparationLoopRegions.length >=
                                  PREPARATION_LOOP_REGION_LIMIT
                              }
                              aria-label="Manual loop-region name"
                            />
                          </label>
                          <label>
                            Start time (seconds)
                            <input
                              type="number"
                              min={0}
                              max={selectedTrack.duration_seconds ?? undefined}
                              step={0.001}
                              value={preparationLoopStartDraft}
                              onChange={(event) =>
                                setPreparationLoopStartDraft(event.target.value)
                              }
                              disabled={
                                preparationMarkersBusy ||
                                preparationMarkersLoading ||
                                preparationMarkersLoadFailed ||
                                !selectedTrackHasKnownDuration ||
                                preparationLoopRegions.length >=
                                  PREPARATION_LOOP_REGION_LIMIT
                              }
                              aria-label="Manual loop start time in seconds"
                            />
                          </label>
                          <label>
                            End time (seconds)
                            <input
                              type="number"
                              min={0}
                              max={selectedTrack.duration_seconds ?? undefined}
                              step={0.001}
                              value={preparationLoopEndDraft}
                              onChange={(event) =>
                                setPreparationLoopEndDraft(event.target.value)
                              }
                              disabled={
                                preparationMarkersBusy ||
                                preparationMarkersLoading ||
                                preparationMarkersLoadFailed ||
                                !selectedTrackHasKnownDuration ||
                                preparationLoopRegions.length >=
                                  PREPARATION_LOOP_REGION_LIMIT
                              }
                              aria-label="Manual loop end time in seconds"
                            />
                          </label>
                          <button
                            className="library-button primary compact"
                            type="button"
                            disabled={
                              preparationMarkersBusy ||
                              preparationMarkersLoading ||
                              preparationMarkersLoadFailed ||
                              !selectedTrackHasKnownDuration ||
                              preparationLoopRegions.length >=
                                PREPARATION_LOOP_REGION_LIMIT ||
                              !preparationLoopDraftValid
                            }
                            onClick={() => void addPreparationLoopRegion()}
                          >
                            ADD LOOP REGION
                          </button>
                        </div>
                        {selectedTrack &&
                        !preparationMarkersLoading &&
                        !preparationMarkersLoadFailed &&
                        preparationLoopDraftError ? (
                          <p
                            className="library-preparation-marker-validation"
                            role="status"
                            aria-live="polite"
                          >
                            {preparationLoopDraftError}
                          </p>
                        ) : null}
                      </div>
                    </div>
                    <small>
                      Cue and loop positions are entered by you and saved with
                      this local catalog track. They are not inferred from audio
                      and are not applied to deck hot cues or loops.
                    </small>
                  </section>
                </section>

                <div className="library-load-actions">
                  <p className="library-eyebrow">LOAD TO DECK</p>
                  <div>
                    <button
                      className="library-deck-load library-deck-a"
                      type="button"
                      disabled={
                        !selectedTrack.load_supported ||
                        selectedTrack.missing ||
                        loadingDeck === 0
                      }
                      onClick={() => void loadSelected(0)}
                    >
                      {loadingDeck === 0 ? "Loading A…" : "Deck A"}
                    </button>
                    <button
                      className="library-deck-load library-deck-b"
                      type="button"
                      disabled={
                        !selectedTrack.load_supported ||
                        selectedTrack.missing ||
                        loadingDeck === 1
                      }
                      onClick={() => void loadSelected(1)}
                    >
                      {loadingDeck === 1 ? "Loading B…" : "Deck B"}
                    </button>
                  </div>
                  <small
                    className={
                      selectedTrack.load_supported && !selectedTrack.missing
                        ? "load-hint ready"
                        : "load-hint"
                    }
                  >
                    {selectedTrack.missing
                      ? "File missing. Re-scan its folder after restoring it."
                      : selectedTrack.load_status}
                  </small>
                </div>
                <p className="library-source-note">
                  SAYT stores this track’s catalog data locally. Editing the
                  details or removing a collection never changes the music file.
                </p>
              </>
            ) : (
              <div className="library-inspector-empty">
                <span aria-hidden="true">♫</span>
                <h3>Select a track</h3>
                <p>Track tags, file details, and deck actions appear here.</p>
              </div>
            )}
          </aside>
        </div>
      )}
    </section>
  );
}

function filterLabel(filter: TrackFilter): string {
  switch (filter) {
    case "recent":
      return "Recently Added";
    case "missing":
      return "Missing Files";
    case "unanalyzed":
      return "Unanalyzed";
    case "favorites":
      return "Favorites";
    case "unsupported":
      return "Unsupported Formats";
    default:
      return "All Tracks";
  }
}
