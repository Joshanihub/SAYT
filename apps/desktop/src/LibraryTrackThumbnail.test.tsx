import { describe, expect, it, vi } from "vitest";
import { createArtworkCache } from "./LibraryTrackThumbnail";

describe("artwork cache", () => {
  it("shares in-flight reads for the same track", async () => {
    const read = vi.fn(async (id: string) => "art:" + id);
    const cache = createArtworkCache(read);
    const first = cache.get("a");
    expect(cache.get("a")).toBe(first);
    await expect(first).resolves.toBe("art:a");
    expect(read).toHaveBeenCalledTimes(1);
  });

  it("retries failed reads and evicts old entries", async () => {
    const read = vi.fn(async (id: string) => {
      if (id === "bad") throw new Error("Unavailable");
      return "art:" + id;
    });
    const cache = createArtworkCache(read, 1);
    await expect(cache.get("bad")).rejects.toThrow("Unavailable");
    await expect(cache.get("bad")).rejects.toThrow("Unavailable");
    await cache.get("a");
    await cache.get("b");
    await cache.get("a");
    expect(read.mock.calls.map(([id]) => id)).toEqual([
      "bad",
      "bad",
      "a",
      "b",
      "a",
    ]);
  });
});
