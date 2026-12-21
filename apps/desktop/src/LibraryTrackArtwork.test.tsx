import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";
import {
  LibraryTrackArtwork,
  type LibraryArtworkTrack,
} from "./LibraryTrackArtwork";

const track: LibraryArtworkTrack = {
  id: "track-one",
  title: "Local Test Track",
  album: "Local Album",
  missing: false,
  artwork_available: false,
};

describe("LibraryTrackArtwork", () => {
  it("distinguishes absent and loading artwork without inventing an image", () => {
    const absentMarkup = renderToStaticMarkup(
      <LibraryTrackArtwork
        track={track}
        preview={null}
        onArtworkError={() => undefined}
      />,
    );
    const loadingMarkup = renderToStaticMarkup(
      <LibraryTrackArtwork
        track={{ ...track, artwork_available: true }}
        preview={null}
        onArtworkError={() => undefined}
      />,
    );

    expect(absentMarkup).toContain('role="img"');
    expect(absentMarkup).toContain(
      'aria-label="No supported embedded artwork"',
    );
    expect(absentMarkup).toContain("NO EMBEDDED ART");
    expect(absentMarkup).not.toContain("<img");
    expect(loadingMarkup).toContain('role="status"');
    expect(loadingMarkup).toContain("READING ARTWORK");
  });

  it("shows unavailable and failed reads with accessible explanations", () => {
    const missingMarkup = renderToStaticMarkup(
      <LibraryTrackArtwork
        track={{ ...track, missing: true, artwork_available: true }}
        preview={null}
        onArtworkError={() => undefined}
      />,
    );
    const failedMarkup = renderToStaticMarkup(
      <LibraryTrackArtwork
        track={{ ...track, artwork_available: true }}
        preview={{ trackId: track.id, status: "failed", dataUrl: null }}
        onArtworkError={() => undefined}
      />,
    );

    expect(missingMarkup).toContain(
      'aria-label="Artwork unavailable because the source file is missing"',
    );
    expect(failedMarkup).toContain(
      'aria-label="Embedded artwork could not be read"',
    );
    expect(failedMarkup).toContain("ARTWORK UNAVAILABLE");
  });

  it("renders artwork only for a matching selected track and reports image decode failure", () => {
    const onArtworkError = vi.fn();
    const matchingImage = LibraryTrackArtwork({
      track: { ...track, artwork_available: true },
      preview: {
        trackId: track.id,
        status: "available",
        dataUrl: "data:image/png;base64,YWJj",
      },
      onArtworkError,
    });
    const staleMarkup = renderToStaticMarkup(
      <LibraryTrackArtwork
        track={{ ...track, artwork_available: true }}
        preview={{
          trackId: "another-track",
          status: "available",
          dataUrl: "data:image/png;base64,eHl6",
        }}
        onArtworkError={() => undefined}
      />,
    );

    expect(matchingImage.type).toBe("img");
    expect(matchingImage.props.alt).toBe("Embedded artwork for Local Album");
    expect(matchingImage.props.src).toBe("data:image/png;base64,YWJj");
    matchingImage.props.onError();
    expect(onArtworkError).toHaveBeenCalledWith(track.id);
    expect(staleMarkup).toContain("READING ARTWORK");
    expect(staleMarkup).not.toContain("eHl6");
  });
});
