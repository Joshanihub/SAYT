import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { MaterialIcon } from "./MaterialIcon";

const ARTWORK_CACHE_ENTRIES = 48;
const ARTWORK_READ_CONCURRENCY = 4;

export function createArtworkCache(
  read: (trackId: string) => Promise<string | null>,
  capacity = ARTWORK_CACHE_ENTRIES,
) {
  const entries = new Map<string, Promise<string | null>>();
  const waiting: (() => void)[] = [];
  let active = 0;

  function drain() {
    while (active < ARTWORK_READ_CONCURRENCY && waiting.length) {
      const start = waiting.shift();
      if (start) {
        active += 1;
        start();
      }
    }
  }

  return {
    get(trackId: string) {
      const cached = entries.get(trackId);
      if (cached) {
        entries.delete(trackId);
        entries.set(trackId, cached);
        return cached;
      }
      const request = new Promise<string | null>((resolve, reject) => {
        waiting.push(() => {
          Promise.resolve()
            .then(() => read(trackId))
            .then(resolve, reject)
            .finally(() => {
              active -= 1;
              drain();
            });
        });
      });
      entries.set(trackId, request);
      while (entries.size > Math.max(1, capacity)) {
        const oldest = entries.keys().next().value;
        if (oldest === undefined) break;
        entries.delete(oldest);
      }
      void request.catch(() => {
        if (entries.get(trackId) === request) entries.delete(trackId);
      });
      drain();
      return request;
    },
  };
}

const artworkCache = createArtworkCache((trackId) =>
  invoke<string | null>("library_track_artwork", { trackId }),
);

export function LibraryTrackThumbnail({
  trackId,
  available,
}: {
  trackId: string;
  available: boolean;
}) {
  const element = useRef<HTMLSpanElement>(null);
  const [preview, setPreview] = useState<{
    id: string;
    url: string | null;
  } | null>(null);

  useEffect(() => {
    const node = element.current;
    if (!node || !available) return;
    let active = true;
    let started = false;
    const load = () => {
      if (started) return;
      started = true;
      void artworkCache.get(trackId).then(
        (url) => {
          if (active) setPreview({ id: trackId, url });
        },
        () => {
          if (active) setPreview({ id: trackId, url: null });
        },
      );
    };
    if (typeof IntersectionObserver === "undefined") {
      load();
      return () => {
        active = false;
      };
    }
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) {
          observer.disconnect();
          load();
        }
      },
      { rootMargin: "100px" },
    );
    observer.observe(node);
    return () => {
      active = false;
      observer.disconnect();
    };
  }, [trackId, available]);

  const url = available && preview?.id === trackId ? preview.url : null;
  return (
    <span ref={element} className="library-track-thumbnail" aria-hidden="true">
      {url ? (
        <img
          src={url}
          alt=""
          onError={() => setPreview({ id: trackId, url: null })}
        />
      ) : (
        <MaterialIcon name="library_music" />
      )}
    </span>
  );
}
