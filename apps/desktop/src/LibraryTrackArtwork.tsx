export type LibraryArtworkTrack = {
  id: string;
  title: string;
  album: string | null;
  missing: boolean;
  artwork_available: boolean;
};

export type TrackArtworkPreview = {
  trackId: string;
  status: "loading" | "available" | "unavailable" | "failed";
  dataUrl: string | null;
};

export function LibraryTrackArtwork({
  track,
  preview,
  className = "library-artwork",
  onArtworkError,
}: {
  track: LibraryArtworkTrack;
  preview: TrackArtworkPreview | null;
  className?: string;
  onArtworkError: (trackId: string) => void;
}) {
  const matchingPreview = preview?.trackId === track.id ? preview : null;
  const status =
    matchingPreview?.status ??
    (track.artwork_available && !track.missing ? "loading" : "unavailable");
  const dataUrl = matchingPreview?.dataUrl ?? null;

  if (status === "available" && dataUrl) {
    return (
      <img
        className={className}
        src={dataUrl}
        alt={`Embedded artwork for ${track.album ?? track.title}`}
        onError={() => onArtworkError(track.id)}
      />
    );
  }

  const message =
    status === "loading"
      ? "Reading embedded artwork"
      : status === "failed"
        ? "Embedded artwork could not be read"
        : track.missing
          ? "Artwork unavailable because the source file is missing"
          : "No supported embedded artwork";
  const label =
    status === "loading"
      ? "READING ARTWORK"
      : status === "failed"
        ? "ARTWORK UNAVAILABLE"
        : "NO EMBEDDED ART";

  return (
    <div
      className={`${className} library-artwork-placeholder`}
      data-state={status}
      role={status === "loading" ? "status" : "img"}
      aria-label={message}
    >
      <span aria-hidden="true">
        {Array.from(
          track.album?.trim() || track.title.trim(),
        )[0]?.toUpperCase() ?? "♫"}
      </span>
      <small>{label}</small>
    </div>
  );
}
