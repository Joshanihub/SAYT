import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";

type Row = {
  title: string;
  artist: string | null;
  album: string | null;
  sourceMetadata: { isrc: string | null } | null;
  origin: string;
  hidden: boolean;
};
type Page = { items: Row[]; total: number };
type Track = {
  title: string;
  artists: string[];
  album?: string;
  isrc?: string;
};
type Handoff = { shareUrl: string; expiresAt: number; acceptedTracks: number };
const PAGE_SIZE = 100;
const message = (cause: unknown) =>
  cause instanceof Error ? cause.message : String(cause);

export function SoundiizHandoff({
  playlistId,
  name,
}: {
  playlistId: string;
  name: string;
}) {
  const [open, setOpen] = useState(false);
  const [loading, setLoading] = useState(false);
  const [sending, setSending] = useState(false);
  const [error, setError] = useState("");
  const [tracks, setTracks] = useState<Track[]>([]);
  const [sourceCount, setSourceCount] = useState(0);
  const [handoff, setHandoff] = useState<Handoff | null>(null);

  async function review() {
    setLoading(true);
    setError("");
    setHandoff(null);
    try {
      const first = await invoke<Page>("bridge_playlist", {
        id: playlistId,
        offset: 0,
        limit: PAGE_SIZE,
      });
      const pages: Page[] = [first];
      for (
        let offset = PAGE_SIZE;
        offset < first.total && offset < 200;
        offset += PAGE_SIZE
      ) {
        pages.push(
          await invoke<Page>("bridge_playlist", {
            id: playlistId,
            offset,
            limit: PAGE_SIZE,
          }),
        );
      }
      const rows = pages
        .flatMap((page) => page.items)
        .filter((row) => row.origin === "source" && !row.hidden);
      const normalized = rows.map((row) => ({
        title: row.title,
        artists: row.artist?.trim() ? [row.artist.trim()] : [],
        ...(row.album?.trim() ? { album: row.album.trim() } : {}),
        ...(row.sourceMetadata?.isrc?.trim()
          ? { isrc: row.sourceMetadata.isrc.trim() }
          : {}),
      }));
      setTracks(normalized);
      setSourceCount(first.total);
      setOpen(true);
    } catch (cause) {
      setError(message(cause));
    } finally {
      setLoading(false);
    }
  }

  async function createLink() {
    setSending(true);
    setError("");
    try {
      const result = await invoke<Handoff>("soundiiz_create_import_link", {
        title: name,
        tracks,
      });
      setHandoff(result);
    } catch (cause) {
      setError(message(cause));
    } finally {
      setSending(false);
    }
  }

  const duplicateCount = tracks.reduce(
    (count, track, index) =>
      count +
      (tracks
        .slice(0, index)
        .some(
          (previous) =>
            previous.title.trim().toLocaleLowerCase() ===
              track.title.trim().toLocaleLowerCase() &&
            (previous.artists[0] || "").toLocaleLowerCase() ===
              (track.artists[0] || "").toLocaleLowerCase(),
        )
        ? 1
        : 0),
    0,
  );

  return (
    <section className="bridge-picker" aria-label="Soundiiz handoff">
      {!open && (
        <button type="button" disabled={loading} onClick={() => void review()}>
          {loading ? "Preparing…" : "Transfer with Soundiiz"}
        </button>
      )}
      {open && (
        <div className="bridge-import-review">
          <h3>Review Soundiiz handoff · {name}</h3>
          <p>{sourceCount} tracks · Destination · Soundiiz import page</p>
          <p>
            Track names and available artists, albums, and ISRCs will be sent to
            Soundiiz after confirmation. The link will let you review the list
            and choose a music service.
          </p>
          {duplicateCount > 0 && (
            <p>
              {duplicateCount} repeated title and artist entries are present and
              will be retained.
            </p>
          )}
          {tracks.some((track) => !track.artists.length) && (
            <p>
              Some tracks have no artist listed. Their title will still be sent.
            </p>
          )}
          {sourceCount > 200 && (
            <p role="alert">
              Soundiiz accepts up to 200 tracks. This playlist exceeds that
              limit, so no link can be created.
            </p>
          )}
          {tracks.length < sourceCount && (
            <p>
              Reviewing the first {tracks.length} entries. Soundiiz handoffs are
              limited to 200.
            </p>
          )}
          <ol className="bridge-list">
            {tracks.map((track, index) => (
              <li className="bridge-row" key={index}>
                <div className="bridge-row-copy">
                  <strong>
                    {index + 1}. {track.title || "Title missing"}
                  </strong>
                  <small>
                    {track.artists.join(", ") || "Artist missing"} ·{" "}
                    {track.album || "Album unavailable"} · ISRC{" "}
                    {track.isrc || "unavailable"}
                  </small>
                </div>
              </li>
            ))}
          </ol>
          {handoff && (
            <div role="status">
              <p>
                Soundiiz accepted {handoff.acceptedTracks} tracks. Playlist
                transfer has not happened yet.
              </p>
              <p>
                Link expires{" "}
                {new Date(handoff.expiresAt * 1000).toLocaleString()}.
              </p>
              <a href={handoff.shareUrl} target="_blank" rel="noreferrer">
                Open Soundiiz import page
              </a>
            </div>
          )}
          {error && (
            <p className="bridge-error" role="alert">
              {error}
            </p>
          )}
          <div className="bridge-row-actions">
            {!handoff && (
              <button
                type="button"
                disabled={sending || tracks.length === 0 || sourceCount > 200}
                onClick={() => void createLink()}
              >
                {sending ? "Creating link…" : "Confirm and create link"}
              </button>
            )}
            <button
              type="button"
              disabled={sending}
              onClick={() => {
                setOpen(false);
                setHandoff(null);
                setTracks([]);
              }}
            >
              Cancel
            </button>
          </div>
        </div>
      )}
      {!open && error && (
        <p className="bridge-error" role="alert">
          {error}
        </p>
      )}
    </section>
  );
}
