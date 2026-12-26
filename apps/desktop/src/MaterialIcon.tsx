export const M1_MATERIAL_ICON_NAMES = [
  "home",
  "cable",
  "graphic_eq",
  "library_music",
  "tune",
  "piano",
  "settings",
  "search",
  "error",
  "play_arrow",
  "pause",
  "stop",
  "volume_up",
] as const;

export type MaterialIconName = (typeof M1_MATERIAL_ICON_NAMES)[number];

export function MaterialIcon({
  name,
  className,
}: {
  name: MaterialIconName;
  className?: string;
}) {
  if (name === "home" || name === "cable") {
    return (
      <svg
        className={className}
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
        aria-hidden="true"
      >
        {name === "home" ? (
          <>
            <path d="M3 11 12 3l9 8" />
            <path d="M5.5 10v10h5v-6h3v6h5V10" />
          </>
        ) : (
          <>
            <path d="M9 3v5m6-5v5M7 8h10v3a5 5 0 0 1-10 0z" />
            <path d="M12 16v5" />
          </>
        )}
      </svg>
    );
  }
  return (
    <span
      className={
        className
          ? `material-symbols-outlined ${className}`
          : "material-symbols-outlined"
      }
      aria-hidden="true"
    >
      {name}
    </span>
  );
}
