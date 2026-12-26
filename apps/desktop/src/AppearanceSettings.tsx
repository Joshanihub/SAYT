import { useEffect, useState } from "react";
import "./appearance.css";

type Appearance = {
  theme: "carbon" | "midnight" | "graphite";
  accent: "lime" | "ice" | "amber";
  reducedMotion: boolean;
};

const STORAGE_KEY = "sayt.appearance.v1";
const DEFAULT_APPEARANCE: Appearance = {
  theme: "carbon",
  accent: "lime",
  reducedMotion: false,
};

function readAppearance(): Appearance {
  try {
    const saved: unknown = JSON.parse(
      window.localStorage.getItem(STORAGE_KEY) ?? "null",
    );
    if (!saved || typeof saved !== "object") return DEFAULT_APPEARANCE;
    const values = saved as Partial<Appearance>;
    return {
      theme:
        values.theme === "midnight" || values.theme === "graphite"
          ? values.theme
          : "carbon",
      accent:
        values.accent === "ice" || values.accent === "amber"
          ? values.accent
          : "lime",
      reducedMotion: values.reducedMotion === true,
    };
  } catch {
    return DEFAULT_APPEARANCE;
  }
}

export function useAppearance() {
  const [appearance, setAppearance] = useState<Appearance>(readAppearance);
  const [previous, setPrevious] = useState<Appearance | null>(null);
  const [storageError, setStorageError] = useState(false);
  useEffect(() => {
    const root = document.documentElement;
    root.dataset.theme = appearance.theme;
    root.dataset.accent = appearance.accent;
    root.dataset.motion = appearance.reducedMotion ? "reduced" : "system";
    try {
      window.localStorage.setItem(STORAGE_KEY, JSON.stringify(appearance));
      setStorageError(false);
    } catch {
      setStorageError(true);
    }
  }, [appearance]);
  function update(next: Appearance) {
    setPrevious(appearance);
    setAppearance(next);
  }
  function undo() {
    if (!previous) return;
    setAppearance(previous);
    setPrevious(null);
  }
  return {
    appearance,
    update,
    undo,
    canUndo: previous !== null,
    reset: () => update(DEFAULT_APPEARANCE),
    storageError,
  };
}

export type AppearanceState = ReturnType<typeof useAppearance>;

export function AppearanceSettings({ state }: { state: AppearanceState }) {
  const { appearance } = state;
  return (
    <section
      className="settings-category-panel appearance-settings"
      aria-label="Appearance and motion"
    >
      <div className="settings-intro">
        <p className="eyebrow">DISPLAY</p>
        <h3>Appearance &amp; motion</h3>
        <p>Changes preview immediately and are saved to this app profile.</p>
      </div>
      <div className="settings-card">
        <fieldset>
          <legend>Theme</legend>
          {(
            [
              ["carbon", "Carbon"],
              ["midnight", "Midnight"],
              ["graphite", "Graphite"],
            ] as const
          ).map(([value, label]) => (
            <label key={value}>
              <input
                type="radio"
                name="theme"
                checked={appearance.theme === value}
                onChange={() => state.update({ ...appearance, theme: value })}
              />
              {label}
            </label>
          ))}
        </fieldset>
        <fieldset>
          <legend>Accent</legend>
          {(
            [
              ["lime", "Lime"],
              ["ice", "Ice"],
              ["amber", "Amber"],
            ] as const
          ).map(([value, label]) => (
            <label key={value}>
              <input
                type="radio"
                name="accent"
                checked={appearance.accent === value}
                onChange={() => state.update({ ...appearance, accent: value })}
              />
              {label}
            </label>
          ))}
        </fieldset>
        <label>
          <input
            type="checkbox"
            checked={appearance.reducedMotion}
            onChange={(event) =>
              state.update({
                ...appearance,
                reducedMotion: event.target.checked,
              })
            }
          />
          Reduce motion
        </label>
        <p>System reduced-motion preferences are also respected.</p>
        <div className="appearance-actions">
          <button type="button" disabled={!state.canUndo} onClick={state.undo}>
            Undo last change
          </button>
          <button type="button" onClick={state.reset}>
            Restore defaults
          </button>
        </div>
        {state.storageError && (
          <p role="alert">
            Appearance changes could not be saved on this device.
          </p>
        )}
      </div>
    </section>
  );
}
