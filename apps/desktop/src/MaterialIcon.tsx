export const M1_MATERIAL_ICON_NAMES = [
  "home",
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
