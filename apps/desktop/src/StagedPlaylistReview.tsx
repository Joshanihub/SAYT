import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

export type ImportReviewRow = {
  playlistKey: string;
  sourcePlaylistKey: string;
  playlistName: string;
  itemKey: string;
  position: number;
  title: string;
  artist: string | null;
  album: string | null;
  isrc: string | null;
  matchKind: string;
  localTrackId: string | null;
  localLoadSupported: boolean | null;
  duplicate: boolean;
  incomplete: boolean;
  issue: string | null;
};
type Page = { items: ImportReviewRow[]; total: number };
type LocalTrack = {
  id: string;
  title: string;
  artist: string | null;
  album: string | null;
  missing: boolean;
};
const PAGE_SIZE = 50;
const describe = (cause: unknown) =>
  cause instanceof Error ? cause.message : String(cause);

export function StagedPlaylistReview({ id }: { id: number }) {
  const [offset, setOffset] = useState(0);
  const [revision, setRevision] = useState(0);
  const [page, setPage] = useState<Page>({ items: [], total: 0 });
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [selected, setSelected] = useState<ImportReviewRow | null>(null);
  const [search, setSearch] = useState("");
  const [choices, setChoices] = useState<LocalTrack[]>([]);
  const [searching, setSearching] = useState(false);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    let active = true;
    setLoading(true);
    setError("");
    void invoke<Page>("bridge_review_page", { id, offset, limit: PAGE_SIZE })
      .then((value) => {
        if (active) setPage(value);
      })
      .catch((cause: unknown) => {
        if (active) setError(describe(cause));
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [id, offset, revision]);

  useEffect(() => {
    if (!selected) return;
    let active = true;
    setSearching(true);
    const timer = window.setTimeout(() => {
      void invoke<{ items: LocalTrack[] }>("library_tracks", {
        query: {
          search: search.trim(),
          filter: "all",
          sort: "title",
          descending: false,
          offset: 0,
          limit: 20,
        },
      })
        .then(({ items }) => {
          if (active) setChoices(items.filter((track) => !track.missing));
        })
        .catch((cause: unknown) => {
          if (active) setError(describe(cause));
        })
        .finally(() => {
          if (active) setSearching(false);
        });
    }, 180);
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [selected, search]);

  async function choose(trackId: string | null) {
    if (!selected) return;
    setSaving(true);
    setError("");
    try {
      await invoke("bridge_review_match", {
        id,
        playlistKey: selected.playlistKey,
        itemKey: selected.itemKey,
        trackId,
      });
      setSelected(null);
      setRevision((value) => value + 1);
    } catch (cause) {
      setError(describe(cause));
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="bridge-staged-tracks">
      <p>
        Destination · SAYT Bridge. Review the selected file snapshot before
        importing. Original files stay unchanged.
      </p>
      {error && (
        <p role="alert" className="bridge-error">
          {error}
        </p>
      )}
      {loading ? (
        <p role="status">Loading track review…</p>
      ) : (
        <ul className="bridge-list">
          {page.items.map((row) => (
            <li className="bridge-row" key={row.playlistKey + row.itemKey}>
              <div className="bridge-row-copy">
                <strong>
                  {row.playlistName} · {row.position + 1}. {row.title}
                </strong>
                <small>
                  Source playlist ID {row.sourcePlaylistKey} ·{" "}
                  {row.artist || "Artist missing"} ·{" "}
                  {row.album || "Album unavailable"} · ISRC{" "}
                  {row.isrc || "unavailable"}
                </small>
                <small>
                  {row.matchKind}
                  {row.localTrackId && row.localLoadSupported === false
                    ? " · Matched file cannot load in a deck"
                    : ""}
                  {row.duplicate ? " · Duplicate source track" : ""}
                  {row.incomplete ? " · Incomplete metadata" : ""}
                  {row.issue ? " · " + row.issue : ""}
                </small>
              </div>
              {!row.issue && (
                <button
                  type="button"
                  onClick={() => {
                    setSelected(row);
                    setSearch(row.title);
                    setChoices([]);
                  }}
                >
                  Review match
                </button>
              )}
            </li>
          ))}
        </ul>
      )}
      <div className="bridge-row-actions">
        <button
          type="button"
          disabled={offset === 0 || loading}
          onClick={() => setOffset(Math.max(0, offset - PAGE_SIZE))}
        >
          Previous
        </button>
        <span>
          {page.total ? offset + 1 : 0}–
          {Math.min(offset + PAGE_SIZE, page.total)} of {page.total}
        </span>
        <button
          type="button"
          disabled={offset + PAGE_SIZE >= page.total || loading}
          onClick={() => setOffset(offset + PAGE_SIZE)}
        >
          Next
        </button>
      </div>
      {selected && (
        <section className="bridge-picker" aria-label="Resolve preview match">
          <h3>Local match for {selected.title}</h3>
          <label>
            Search Library{" "}
            <input
              type="search"
              value={search}
              maxLength={256}
              onChange={(event) => setSearch(event.target.value)}
            />
          </label>
          {searching && <p role="status">Searching…</p>}
          <ul className="bridge-choices">
            {choices.map((track) => (
              <li key={track.id}>
                <span>
                  {track.title} · {track.artist || "Artist unknown"} ·{" "}
                  {track.album || "Album unknown"}
                </span>
                <button
                  type="button"
                  disabled={saving}
                  onClick={() => void choose(track.id)}
                >
                  Use track
                </button>
              </li>
            ))}
          </ul>
          {selected.matchKind === "manual" && (
            <button
              type="button"
              disabled={saving}
              onClick={() => void choose(null)}
            >
              Clear manual match
            </button>
          )}
          <button type="button" onClick={() => setSelected(null)}>
            Close
          </button>
        </section>
      )}
    </div>
  );
}
