export type OnlineTrackMetadata = {
  id: string;
  title: string;
  artist: string | null;
  artists: string[];
  album: string | null;
  durationMs: number | null;
  artworkUrl: string | null;
  permalink: string | null;
  isrc: string | null;
};

export type OnlineMatch = {
  track: OnlineTrackMetadata;
  score: number;
  reason: string;
  manual: boolean;
};

export type AudiusPlaylist = {
  id: string;
  name: string;
  permalink: string | null;
  artworkUrl: string | null;
  tracks: OnlineTrackMetadata[];
};

const API = "https://api.audius.co/v1/";
const PAGE_SIZE = 100;
const MAX_ENTRIES = 50_000;
const REQUEST_TIMEOUT_MS = 15_000;
const MAX_METADATA_BYTES = 24 * 1024 * 1024;
const MAX_REQUEST_ATTEMPTS = 3;

class AudiusRequestError extends Error {
  constructor(
    message: string,
    readonly retryable: boolean,
  ) {
    super(message);
  }
}

function waitForRetry(delay: number, signal: AbortSignal): Promise<void> {
  return new Promise((resolve, reject) => {
    if (signal.aborted) {
      reject(new Error("Audius request cancelled."));
      return;
    }
    const abort = () => {
      window.clearTimeout(timer);
      reject(new Error("Audius request cancelled."));
    };
    const timer = window.setTimeout(() => {
      signal.removeEventListener("abort", abort);
      resolve();
    }, delay);
    signal.addEventListener("abort", abort, { once: true });
  });
}

type ObjectValue = Record<string, unknown>;
function object(value: unknown): ObjectValue | null {
  return value !== null && typeof value === "object" && !Array.isArray(value)
    ? (value as ObjectValue)
    : null;
}
function text(value: unknown): string | null {
  return typeof value === "string" && value.trim() ? value.trim() : null;
}
function artwork(value: unknown): string | null {
  const sizes = object(value);
  return sizes
    ? (text(sizes["480x480"]) ??
        text(sizes._480x480) ??
        text(sizes["150x150"]) ??
        text(sizes._150x150))
    : null;
}

async function metadataRequest(
  path: string,
  parameters: Record<string, string>,
  signal: AbortSignal,
): Promise<unknown> {
  for (let attempt = 0; ; attempt += 1) {
    try {
      return await requestMetadataOnce(path, parameters, signal);
    } catch (cause) {
      if (
        signal.aborted ||
        !(cause instanceof AudiusRequestError) ||
        !cause.retryable ||
        attempt + 1 >= MAX_REQUEST_ATTEMPTS
      )
        throw cause;
      await waitForRetry(
        Math.min(5_000, 500 * 2 ** attempt + Math.random() * 250),
        signal,
      );
    }
  }
}

async function requestMetadataOnce(
  path: string,
  parameters: Record<string, string>,
  signal: AbortSignal,
): Promise<unknown> {
  const url = new URL(path, API);
  for (const [key, value] of Object.entries({
    ...parameters,
    app_name: "SAYT",
  }))
    url.searchParams.set(key, value);
  const request = new AbortController();
  const abort = () => request.abort();
  if (signal.aborted) request.abort();
  signal.addEventListener("abort", abort, { once: true });
  const timeout = window.setTimeout(abort, REQUEST_TIMEOUT_MS);
  try {
    const response = await fetch(url, { signal: request.signal });
    if (response.status === 429)
      throw new AudiusRequestError(
        "Audius is limiting requests. Wait a moment and retry.",
        true,
      );
    if (!response.ok)
      throw new AudiusRequestError(
        `Audius metadata request failed (${response.status}).`,
        response.status >= 500,
      );
    if (!response.body)
      throw new Error("Audius returned an empty metadata response.");
    const reader = response.body.getReader();
    const decoder = new TextDecoder();
    let bytes = 0;
    let json = "";
    try {
      for (;;) {
        const chunk = await reader.read();
        if (chunk.done) break;
        bytes += chunk.value.byteLength;
        if (bytes > MAX_METADATA_BYTES)
          throw new Error("Audius metadata exceeded the response size limit.");
        json += decoder.decode(chunk.value, { stream: true });
      }
      json += decoder.decode();
    } finally {
      await reader.cancel().catch(() => undefined);
    }
    const body = object(JSON.parse(json) as unknown);
    if (!body || !("data" in body))
      throw new Error("Audius returned an unexpected metadata response.");
    return body.data;
  } catch (cause) {
    if (
      !signal.aborted &&
      (request.signal.aborted || cause instanceof TypeError)
    ) {
      throw new AudiusRequestError(
        "Audius could not be reached. Check the connection and retry.",
        true,
      );
    }
    throw cause;
  } finally {
    window.clearTimeout(timeout);
    signal.removeEventListener("abort", abort);
  }
}

function trackMetadata(value: unknown): OnlineTrackMetadata | null {
  const track = object(value);
  const id = text(track?.id);
  const title = text(track?.title);
  if (!track || !id || !title) return null;
  const owner = object(track.user);
  const artist = text(owner?.name) ?? text(owner?.handle);
  const contributors = Array.isArray(track.artists) ? track.artists : [];
  const artists = contributors
    .map((entry) => text(object(entry)?.name))
    .filter((name): name is string => name !== null);
  if (artist && !artists.includes(artist)) artists.unshift(artist);
  const duration =
    typeof track.duration === "number" &&
    Number.isFinite(track.duration) &&
    track.duration >= 0
      ? Math.round(track.duration * 1000)
      : null;
  return {
    id,
    title,
    artist,
    artists,
    album:
      text(track.album_name) ??
      text(object(track.album_backlink)?.playlist_name),
    durationMs: duration,
    artworkUrl: artwork(track.artwork),
    permalink: text(track.permalink),
    isrc: text(track.isrc),
  };
}

export async function importAudiusLink(
  link: string,
  signal: AbortSignal,
  progress: (message: string) => void,
): Promise<AudiusPlaylist> {
  let url: URL;
  try {
    url = new URL(link.trim());
  } catch {
    throw new Error("Paste a public Audius playlist or album link.");
  }
  if (
    url.protocol !== "https:" ||
    !["audius.co", "www.audius.co"].includes(url.hostname)
  ) {
    throw new Error(
      "This link importer currently supports public Audius playlists and albums.",
    );
  }
  progress("Resolving Audius playlist…");
  const resolved = await metadataRequest(
    "resolve",
    { url: url.toString() },
    signal,
  );
  const playlist = object(Array.isArray(resolved) ? resolved[0] : resolved);
  const id = text(playlist?.id);
  const name = text(playlist?.playlist_name) ?? text(playlist?.playlistName);
  if (!playlist || !id || !name)
    throw new Error(
      "The link did not resolve to a public Audius playlist or album.",
    );
  const rawContents = playlist.playlist_contents ?? playlist.playlistContents;
  const contentObject = object(rawContents);
  const contents = Array.isArray(rawContents)
    ? rawContents
    : Array.isArray(contentObject?.track_ids)
      ? contentObject.track_ids
      : Array.isArray(contentObject?.trackIds)
        ? contentObject.trackIds
        : null;
  if (contents && contents.length > MAX_ENTRIES)
    throw new Error("This playlist exceeds the 50,000 entry import limit.");
  const tracks: OnlineTrackMetadata[] = [];
  const seenPages = new Set<string>();
  for (let offset = 0; offset < MAX_ENTRIES;) {
    progress(`Reading Audius tracks · ${tracks.length} received`);
    const page = await metadataRequest(
      `playlists/${encodeURIComponent(id)}/tracks`,
      { limit: String(PAGE_SIZE), offset: String(offset) },
      signal,
    );
    if (!Array.isArray(page))
      throw new Error("Audius returned an unexpected playlist track list.");
    const parsed = page.map(trackMetadata);
    if (parsed.some((track) => track === null))
      throw new Error(
        "Audius returned an incomplete track record. Retry the import.",
      );
    const rows = parsed as OnlineTrackMetadata[];
    const signature = rows.map((track) => track.id).join(",");
    if (rows.length && seenPages.has(signature))
      throw new Error(
        "Audius repeated a playlist page. The import was not saved.",
      );
    seenPages.add(signature);
    tracks.push(...rows);
    offset += rows.length;
    if (
      rows.length === 0 ||
      (contents ? offset >= contents.length : rows.length < PAGE_SIZE)
    )
      break;
    if (offset >= MAX_ENTRIES)
      throw new Error("This playlist reached the 50,000 entry import limit.");
  }
  let ordered = tracks;
  if (contents) {
    const byId = new Map(tracks.map((track) => [track.id, track]));
    ordered = contents.map((entry) => {
      const item = object(entry);
      const trackId =
        text(entry) ?? text(item?.track_id) ?? text(item?.trackId);
      if (!trackId)
        throw new Error("An Audius playlist entry has no track ID.");
      return (
        byId.get(trackId) ?? {
          id: trackId,
          title: "Unavailable Audius item",
          artist: null,
          artists: [],
          album: null,
          durationMs: null,
          artworkUrl: null,
          permalink: null,
          isrc: null,
        }
      );
    });
  }
  if (!ordered.length)
    throw new Error("This Audius playlist has no entries to import.");
  return {
    id,
    name,
    permalink: text(playlist.permalink) ?? url.toString(),
    artworkUrl: artwork(playlist.artwork),
    tracks: ordered,
  };
}

export async function searchAudiusTracks(
  title: string,
  artist: string | null,
  signal: AbortSignal,
  sourceId?: string,
): Promise<OnlineTrackMetadata[]> {
  if (sourceId) {
    const data = await metadataRequest(
      `tracks/${encodeURIComponent(sourceId)}`,
      {},
      signal,
    );
    const track = trackMetadata(Array.isArray(data) ? data[0] : data);
    if (!track)
      throw new Error("Audius could not return the source track metadata.");
    return [track];
  }
  const data = await metadataRequest(
    "tracks/search",
    {
      query: [title, artist].filter(Boolean).join(" "),
      limit: "20",
      offset: "0",
    },
    signal,
  );
  if (!Array.isArray(data))
    throw new Error("Audius returned an unexpected search response.");
  return data
    .map(trackMetadata)
    .filter((track): track is OnlineTrackMetadata => track !== null);
}
