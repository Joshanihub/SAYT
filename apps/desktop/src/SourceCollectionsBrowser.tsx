import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

type Collection = {
  id: string; provider: string; kind: string; name: string; fileName: string;
  importedAt: number; memberCount: number;
};
type Member = {
  sourceId: string; name: string | null; artist: string | null; album: string | null;
  isrc: string | null; durationMs: number | null; sourceUrl: string | null;
  artworkUrl: string | null; extraJson: string | null;
  related: { kind: string; sourceId: string; name: string | null }[];
};
type Page = { items: Member[]; total: number };
type ImportKind = "playlist" | "tracks" | "albums" | "artists";
const KINDS: { kind: ImportKind; label: string }[] = [
  { kind: "playlist", label: "playlist" },
  { kind: "tracks", label: "liked tracks" },
  { kind: "albums", label: "saved albums" },
  { kind: "artists", label: "followed artists" },
];
const PAGE_SIZE = 100;
const describe = (cause: unknown) => cause instanceof Error ? cause.message : String(cause);

export function SourceCollectionsBrowser({ onChanged }: { onChanged: () => void }) {
  const [collections, setCollections] = useState<Collection[]>([]);
  const [selected, setSelected] = useState<string | null>(null);
  const [page, setPage] = useState<Page>({ items: [], total: 0 });
  const [search, setSearch] = useState("");
  const [offset, setOffset] = useState(0);
  const [revision, setRevision] = useState(0);
  const [busy, setBusy] = useState(false);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [rename, setRename] = useState<string | null>(null);
  const [name, setName] = useState("");

  useEffect(() => {
    let active = true;
    void invoke<Collection[]>("bridge_source_collections")
      .then((rows) => { if (active) setCollections(rows); })
      .catch((cause: unknown) => { if (active) setError(describe(cause)); });
    return () => { active = false; };
  }, [revision]);

  useEffect(() => {
    if (!selected) return;
    let active = true;
    setLoading(true);
    setPage({ items: [], total: 0 });
    const timer = setTimeout(() => {
      void invoke<Page>("bridge_source_members", { id: selected, search, offset, limit: PAGE_SIZE })
        .then((result) => { if (active) setPage(result); })
        .catch((cause: unknown) => { if (active) setError(describe(cause)); })
        .finally(() => { if (active) setLoading(false); });
    }, 150);
    return () => { active = false; clearTimeout(timer); };
  }, [selected, search, offset, revision]);

  async function importFile(kind: ImportKind) {
    setBusy(true); setError(""); setNotice("");
    try {
      const summary = await invoke<[number, number] | null>("bridge_import_soundiiz_tidal", { kind });
      if (summary) {
        setNotice("Imported " + summary[1] + " entries from Soundiiz.");
        setRevision((value) => value + 1);
        onChanged();
      }
    } catch (cause) { setError(describe(cause)); }
    finally { setBusy(false); }
  }

  async function saveName() {
    if (!rename || !name.trim()) return;
    setBusy(true); setError("");
    try {
      await invoke("bridge_source_collection_rename", { id: rename, name });
      setRename(null);
      setRevision((value) => value + 1);
    } catch (cause) { setError(describe(cause)); }
    finally { setBusy(false); }
  }

  const collection = collections.find((item) => item.id === selected);
  return (
    <section className="bridge-picker" aria-label="Soundiiz TIDAL imports">
      <h3>Soundiiz TIDAL exports</h3>
      <p>Import Soundiiz JSON or CSV metadata. These files do not enable TIDAL playback.</p>
      <div className="bridge-row-actions">
        {KINDS.map(({ kind, label }) => (
          <button key={kind} type="button" disabled={busy} onClick={() => void importFile(kind)}>
            Import {label}
          </button>
        ))}
      </div>
      {error && <p role="alert" className="bridge-error">{error}</p>}
      {notice && <p role="status">{notice}</p>}
      {busy && <p role="status">Updating the Soundiiz catalog…</p>}
      <div className="bridge-layout">
        <aside className="bridge-sidebar" aria-label="Imported source collections">
          <h3>Collections</h3>
          {collections.length === 0 && <p>No saved albums, artists or tracks imported yet.</p>}
          {collections.map((item) => (
            <button key={item.id} type="button" aria-pressed={selected === item.id}
              onClick={() => {
                setSelected(item.id); setOffset(0); setSearch(""); setError(""); setRename(null);
              }}>
              <strong>{item.name}</strong>
              <small>{item.provider} · {item.kind} · {item.memberCount} entries</small>
            </button>
          ))}
        </aside>
        <div className="bridge-content">
          {!collection ? <p>Select a collection to browse its imported metadata.</p> : (
            <>
              <h3>{collection.name}</h3>
              <p>{collection.kind} · {collection.fileName} · Imported {new Date(collection.importedAt).toLocaleDateString()}</p>
              {rename === collection.id ? (
                <form className="bridge-note" onSubmit={(event) => { event.preventDefault(); void saveName(); }}>
                  <label>Local name <input value={name} maxLength={64} onChange={(event) => setName(event.target.value)} /></label>
                  <button disabled={busy || !name.trim()}>Save</button>
                  <button type="button" onClick={() => setRename(null)}>Cancel</button>
                </form>
              ) : <button type="button" onClick={() => { setRename(collection.id); setName(collection.name); }}>Rename locally</button>}
              <label>Search collection
                <input type="search" value={search} maxLength={256}
                  onChange={(event) => { setSearch(event.target.value); setOffset(0); }} />
              </label>
              {loading ? <p role="status">Loading collection…</p> : (
                <>
                  {page.total === 0 && <p>No matching entries.</p>}
                  <ul className="bridge-list">
                    {page.items.map((member, index) => (
                      <li className="bridge-row" key={offset + index}>
                        <div className="bridge-row-copy">
                          <strong>{member.name || "Name unavailable"}</strong>
                          <small>{member.artist || "Artist unknown"} · {member.album || "Album unknown"} · Metadata only</small>
                          <details>
                            <summary>Source details</summary>
                            <dl className="offline-metadata">
                              <dt>Source ID</dt><dd>{member.sourceId}</dd>
                              <dt>ISRC</dt><dd>{member.isrc || "Unknown"}</dd>
                              <dt>Duration</dt><dd>{member.durationMs === null ? "Unknown" : Math.round(member.durationMs / 1000) + " seconds"}</dd>
                              <dt>License</dt><dd>Unknown</dd>
                              {member.sourceUrl && <><dt>Source URL</dt><dd>{member.sourceUrl}</dd></>}
                              {member.artworkUrl && <><dt>Artwork URL</dt><dd>{member.artworkUrl}</dd></>}
                              {member.extraJson && <><dt>Additional metadata</dt><dd><pre>{member.extraJson}</pre></dd></>}
                              {member.related.map((related) => (
                                <div key={related.kind + ":" + related.sourceId}>
                                  <dt>{related.kind}</dt><dd>{related.name || related.sourceId} · {related.sourceId}</dd>
                                </div>
                              ))}
                            </dl>
                          </details>
                        </div>
                      </li>
                    ))}
                  </ul>
                  {page.total > 0 && (
                    <div className="bridge-line">
                      <button type="button" disabled={offset === 0} onClick={() => setOffset(Math.max(0, offset - PAGE_SIZE))}>Previous</button>
                      <span>{offset + 1}–{Math.min(offset + PAGE_SIZE, page.total)} of {page.total}</span>
                      <button type="button" disabled={offset + PAGE_SIZE >= page.total} onClick={() => setOffset(offset + PAGE_SIZE)}>Next</button>
                    </div>
                  )}
                </>
              )}
            </>
          )}
        </div>
      </div>
    </section>
  );
}
