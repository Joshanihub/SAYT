import { isValidElement, type ReactElement, type ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";
import { DjCatalogTrackTable } from "./DjCatalogBrowser";

const track = {
  id: "track-1",
  title: "Test track",
  artist: "Test artist",
  duration_seconds: 125,
  musical_key: "Am",
  format: "wav",
  load_supported: true,
  missing: false,
  bpm: 120,
  bpm_analysis_candidate: null,
  bpm_analysis_status: null,
  bpm_correction: null,
};

function buttonsIn(node: ReactNode): ReactElement<{
  disabled?: boolean;
  onClick?: () => void;
}>[] {
  if (Array.isArray(node)) return node.flatMap(buttonsIn);
  if (
    !isValidElement<{
      children?: ReactNode;
      disabled?: boolean;
      onClick?: () => void;
    }>(node)
  )
    return [];
  return [
    ...(node.type === "button" ? [node] : []),
    ...buttonsIn(node.props.children),
  ];
}

describe("DJ catalog track table", () => {
  it("routes each load action to the requested deck", () => {
    const onLoadTrack = vi.fn().mockResolvedValue(true);
    const table = DjCatalogTrackTable({
      tracks: [track],
      search: "",
      loadingDeck: null,
      onLoadTrack,
    });
    const buttons = buttonsIn(table);
    expect(buttons).toHaveLength(2);
    expect(buttons.every((button) => !button.props.disabled)).toBe(true);
    buttons[1].props.onClick?.();
    expect(onLoadTrack).toHaveBeenCalledWith("track-1", 1, "Test track");
  });

  it("disables unavailable tracks and loading actions", () => {
    const onLoadTrack = vi.fn().mockResolvedValue(true);
    for (const [entry, loadingDeck] of [
      [{ ...track, missing: true }, null],
      [{ ...track, load_supported: false }, null],
      [track, 0],
    ] as const) {
      const table = DjCatalogTrackTable({
        tracks: [entry],
        search: "",
        loadingDeck,
        onLoadTrack,
      });
      expect(buttonsIn(table).every((button) => button.props.disabled)).toBe(
        true,
      );
    }
  });

  it("distinguishes an empty source from a search with no matches", () => {
    const props = {
      tracks: [],
      loadingDeck: null,
      onLoadTrack: vi.fn().mockResolvedValue(true),
    };
    expect(
      renderToStaticMarkup(<DjCatalogTrackTable {...props} search="" />),
    ).toContain("No tracks in this source");
    expect(
      renderToStaticMarkup(<DjCatalogTrackTable {...props} search="missing" />),
    ).toContain("No tracks match your search");
  });

  it("keeps complete long track and artist names in the catalog", () => {
    const title = "Long track title ".repeat(20).trim();
    const artist = "UnbrokenArtistName".repeat(12);
    const markup = renderToStaticMarkup(
      <DjCatalogTrackTable
        tracks={[{ ...track, title, artist }]}
        search=""
        loadingDeck={null}
        onLoadTrack={vi.fn().mockResolvedValue(true)}
      />,
    );
    expect(markup).toContain(title);
    expect(markup).toContain(artist);
  });
});
