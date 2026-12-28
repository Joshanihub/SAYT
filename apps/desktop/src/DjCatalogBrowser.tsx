import { invoke } from "@tauri-apps/api/core";
import { useEffect, useReducer, useState, type ReactNode } from "react";
import {
  createLibraryCatalogQueryState,
  reduceLibraryCatalogQuery,
  type LibraryCatalogPage,
} from "./libraryCatalogQuery";
import { effectiveBpm, type TrackBpmValues } from "./libraryTempo";
import type { DeckId } from "./commands/commandRegistry";

type BrowserTrack = TrackBpmValues & {
  id: string;
  title: string;
  artist: string | null;
  duration_seconds: number | null;
  musical_key: string | null;
  format: string;
  load_supported: boolean;
  missing: boolean;
};

type BrowserCollection = {
  id: string;
  name: string;
  kind: "crate" | "playlist";
  item_count: number;
};

const PAGE_SIZE = 50;

function displayDuration(seconds: number | null) {
  if (seconds === null || !Number.isFinite(seconds) || seconds < 0) return "—";
  const whole = Math.floor(seconds);
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, "0")}`;
}

export function DjCatalogTrackTable({
  tracks,
  search,
  loadingDeck,
  onLoadTrack,
}: {
  tracks: BrowserTrack[];
  search: string;
  loadingDeck: number | null;
  onLoadTrack: (id: string, deck: DeckId, title: string) => Promise<boolean>;
}) {
  return (
    <div className="dj-catalog-table-wrap">
      <table>
        <thead>
          <tr>
            <th>Load</th>
            <th>Title</th>
            <th>Artist</th>
            <th>BPM</th>
            <th>Key</th>
            <th>Time</th>
            <th>Format</th>
          </tr>
        </thead>
        <tbody>
          {tracks.length === 0 && (
            <tr>
              <td colSpan={7} className="dj-catalog-empty" role="status">
                {search
                  ? "No tracks match your search."
                  : "No tracks in this source. Add music in Library."}
              </td>
            </tr>
          )}
          {tracks.map((track) => (
            <tr key={track.id}>
              <td className="dj-catalog-load">
                {([0, 1] as const).map((deck) => (
                  <button
                    key={deck}
                    type="button"
                    className={deck === 0 ? "lime" : "cyan"}
                    disabled={
                      loadingDeck !== null ||
                      track.missing ||
                      !track.load_supported
                    }
                    aria-label={`Load ${track.title} into Deck ${deck === 0 ? "A" : "B"}`}
                    onClick={() =>
                      void onLoadTrack(track.id, deck, track.title)
                    }
                  >
                    {deck === 0 ? "A" : "B"}
                  </button>
                ))}
              </td>
              <td>{track.title}</td>
              <td>{track.artist ?? "—"}</td>
              <td>{effectiveBpm(track)?.toFixed(1) ?? "—"}</td>
              <td>{track.musical_key ?? "—"}</td>
              <td>{displayDuration(track.duration_seconds)}</td>
              <td>{track.format}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export function DjCatalogBrowser({
  loadingDeck,
  onLoadTrack,
  onOpenLibrary,
  children,
}: {
  loadingDeck: number | null;
  onLoadTrack: (id: string, deck: DeckId, title: string) => Promise<boolean>;
  onOpenLibrary: () => void;
  children: ReactNode;
}) {
  const [collectionId, setCollectionId] = useState<string | null>(null);
  const [collections, setCollections] = useState<BrowserCollection[]>([]);
  const [collectionError, setCollectionError] = useState(false);
  const [searchDraft, setSearchDraft] = useState("");
  const [search, setSearch] = useState("");
  const [offset, setOffset] = useState(0);
  const [refresh, setRefresh] = useState(0);
  const [catalog, dispatch] = useReducer(
    reduceLibraryCatalogQuery<BrowserTrack>,
    createLibraryCatalogQueryState<BrowserTrack>(PAGE_SIZE),
  );

  useEffect(() => {
    const timer = window.setTimeout(() => {
      setSearch(searchDraft.trim());
      setOffset(0);
    }, 160);
    return () => window.clearTimeout(timer);
  }, [searchDraft]);

  useEffect(() => {
    let active = true;
    setCollectionError(false);
    void invoke<BrowserCollection[]>("library_collections")
      .then((items) => {
        if (active) setCollections(items);
      })
      .catch(() => {
        if (active) setCollectionError(true);
      });
    return () => {
      active = false;
    };
  }, [refresh]);

  useEffect(() => {
    let active = true;
    dispatch({ type: "started", offset, limit: PAGE_SIZE });
    void invoke<LibraryCatalogPage<BrowserTrack>>("library_tracks", {
      query: {
        search,
        filter: "all",
        collectionId,
        folderId: null,
        sort: "title",
        descending: false,
        offset,
        limit: PAGE_SIZE,
      },
    })
      .then((page) => {
        if (active) dispatch({ type: "loaded", page });
      })
      .catch(() => {
        if (active)
          dispatch({
            type: "failed",
            message: "The Library could not be read. Refresh to try again.",
          });
      });
    return () => {
      active = false;
    };
  }, [collectionId, offset, refresh, search]);

  const selectCollection = (id: string | null) => {
    setCollectionId(id);
    setOffset(0);
  };

  return (
    <section className="dj-catalog" aria-label="Crates and sources">
      <aside className="dj-catalog-sources">
        <h2>Crates &amp; sources</h2>
        <button
          type="button"
          aria-pressed={collectionId === null}
          onClick={() => selectCollection(null)}
        >
          All tracks
        </button>
        {collections.map((collection) => (
          <button
            key={collection.id}
            type="button"
            aria-pressed={collectionId === collection.id}
            onClick={() => selectCollection(collection.id)}
          >
            <span>{collection.name}</span>
            <small>{collection.item_count}</small>
          </button>
        ))}
        {collectionError && (
          <p role="alert">Collections could not be read. Refresh to retry.</p>
        )}
        <button type="button" onClick={onOpenLibrary}>
          Open Library
        </button>
        <details className="dj-deck-sources">
          <summary>Deck sources</summary>
          {children}
        </details>
      </aside>
      <div className="dj-catalog-content">
        <header className="dj-catalog-toolbar">
          <label>
            <span className="sr-only">Search crate tracks</span>
            <input
              type="search"
              placeholder="Search title, artist or album"
              value={searchDraft}
              onChange={(event) => setSearchDraft(event.target.value)}
            />
          </label>
          <button
            type="button"
            onClick={() => setRefresh((value) => value + 1)}
          >
            Refresh
          </button>
        </header>
        {catalog.loading ? (
          <p role="status">Loading tracks…</p>
        ) : catalog.error ? (
          <p role="alert">{catalog.error}</p>
        ) : (
          <DjCatalogTrackTable
            tracks={catalog.page.items}
            search={search}
            loadingDeck={loadingDeck}
            onLoadTrack={onLoadTrack}
          />
        )}
        {!catalog.loading && !catalog.error && (
          <footer className="dj-catalog-footer">
            <span>{catalog.page.total} tracks</span>
            {catalog.page.total > PAGE_SIZE && (
              <>
                <button
                  type="button"
                  disabled={offset === 0}
                  onClick={() => setOffset(Math.max(0, offset - PAGE_SIZE))}
                >
                  Previous
                </button>
                <button
                  type="button"
                  disabled={offset + PAGE_SIZE >= catalog.page.total}
                  onClick={() => setOffset(offset + PAGE_SIZE)}
                >
                  Next
                </button>
              </>
            )}
          </footer>
        )}
      </div>
    </section>
  );
}
