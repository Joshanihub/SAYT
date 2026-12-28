import { describe, expect, it } from "vitest";
import { matchesReviewFilter } from "./BridgeWorkspace";

type ReviewItem = Parameters<typeof matchesReviewFilter>[0];

const item: ReviewItem = {
  key: "entry",
  origin: "source",
  sourceTrackId: null,
  sourceLocation: null,
  title: "Track",
  artist: null,
  album: null,
  durationMs: null,
  sourcePresent: true,
  localTrackId: null,
  matchKind: "ambiguous",
  hidden: false,
  note: "",
  loadSupported: false,
  missing: false,
  otherProviderCount: 0,
  sourceMetadata: null,
  onlineMatch: null,
};

describe("Bridge review filters", () => {
  it("keeps ambiguous and missing matches in review", () => {
    expect(matchesReviewFilter(item, "review")).toBe(true);
    expect(
      matchesReviewFilter(
        { ...item, localTrackId: "a", missing: true },
        "review",
      ),
    ).toBe(true);
    expect(matchesReviewFilter(item, "matched")).toBe(false);
  });

  it("treats a usable manual selection as resolved", () => {
    const resolved = {
      ...item,
      localTrackId: "a",
      matchKind: "manual",
      loadSupported: true,
    };
    expect(matchesReviewFilter(resolved, "matched")).toBe(true);
    expect(matchesReviewFilter(resolved, "review")).toBe(false);
  });
});
