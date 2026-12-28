import { renderToStaticMarkup } from "react-dom/server";
import { isValidElement, type ReactElement, type ReactNode } from "react";
import { describe, expect, it, vi } from "vitest";
import { AppearanceSettings, type AppearanceState } from "./AppearanceSettings";

type InputProps = {
  name?: string;
  type?: string;
  checked?: boolean;
  onChange?: (event: never) => void;
};

function findInputs(node: ReactNode): ReactElement<InputProps>[] {
  if (Array.isArray(node)) return node.flatMap(findInputs);
  if (!isValidElement(node)) return [];

  const element = node as ReactElement<InputProps & { children?: ReactNode }>;
  const inputs = element.type === "input" ? [element] : [];
  return [...inputs, ...findInputs(element.props.children)];
}

function createAppearanceState(): AppearanceState {
  return {
    appearance: { theme: "carbon", accent: "lime", reducedMotion: false },
    update: vi.fn<AppearanceState["update"]>(),
    undo: vi.fn(),
    canUndo: false,
    reset: vi.fn(),
    storageError: false,
  };
}

describe("AppearanceSettings", () => {
  it("shows only the working theme, accent, and reduced-motion settings", () => {
    const markup = renderToStaticMarkup(
      <AppearanceSettings state={createAppearanceState()} />,
    );

    expect(markup).toContain("Carbon");
    expect(markup).toContain("Midnight");
    expect(markup).toContain("Graphite");
    expect(markup).toContain("Lime");
    expect(markup).toContain("Ice");
    expect(markup).toContain("Amber");
    expect(markup).toContain("Reduce motion");
    expect(markup).not.toContain("OLED");
    expect(markup).not.toContain("Artwork Reactive");
  });

  it("routes a theme choice and reduced-motion change through appearance state", () => {
    const state = createAppearanceState();
    const tree = AppearanceSettings({ state });
    const inputs = findInputs(tree);
    const midnight = inputs.find(
      (input) => input.props.name === "theme" && !input.props.checked,
    );
    const reducedMotion = inputs.find(
      (input) => input.props.type === "checkbox",
    );

    midnight?.props.onChange?.({} as never);
    reducedMotion?.props.onChange?.({ target: { checked: true } } as never);

    expect(state.update).toHaveBeenNthCalledWith(1, {
      theme: "midnight",
      accent: "lime",
      reducedMotion: false,
    });
    expect(state.update).toHaveBeenNthCalledWith(2, {
      theme: "carbon",
      accent: "lime",
      reducedMotion: true,
    });
  });
});
