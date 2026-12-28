import { renderToStaticMarkup } from "react-dom/server";
import { isValidElement, type ReactElement, type ReactNode } from "react";
import { describe, expect, it, vi } from "vitest";
import { StageWorkspace } from "./StageWorkspace";
import type { PlayerQueueState } from "./PlayerQueue";
import type { CommandDispatcher } from "./commands/commandRegistry";

type StageProps = Parameters<typeof StageWorkspace>[0];
type ElementProps = {
  children?: ReactNode;
  disabled?: boolean;
  onClick?: () => void;
  onChange?: (event: { target: { value: string } }) => void;
  type?: string;
  "aria-label"?: string;
};

function findElements(node: ReactNode): ReactElement<ElementProps>[] {
  if (Array.isArray(node)) return node.flatMap(findElements);
  if (!isValidElement(node)) return [];

  const element = node as ReactElement<ElementProps>;
  return [element, ...findElements(element.props.children)];
}

function textContent(node: ReactNode): string {
  if (typeof node === "string" || typeof node === "number") return String(node);
  if (Array.isArray(node)) return node.map(textContent).join("");
  if (!isValidElement(node)) return "";
  return textContent((node as ReactElement<ElementProps>).props.children);
}

function button(elements: ReactElement<ElementProps>[], label: string) {
  const found = elements.find(
    (element) =>
      element.type === "button" &&
      textContent(element.props.children) === label,
  );
  if (!found) throw new Error(`Could not find Stage button: ${label}`);
  return found;
}

function createQueue(
  tracks: PlayerQueueState["tracks"] = [],
): PlayerQueueState {
  return {
    tracks,
    message: "",
    setMessage: vi.fn<PlayerQueueState["setMessage"]>(),
    open: false,
    setOpen: vi.fn<PlayerQueueState["setOpen"]>(),
    add: vi.fn<PlayerQueueState["add"]>(),
    remove: vi.fn<PlayerQueueState["remove"]>(),
    move: vi.fn<PlayerQueueState["move"]>(),
  };
}

function createMixer(): StageProps["mixer"] {
  return {
    deck_a: {
      loaded: true,
      filename: "Local A.wav",
      playing: false,
      duration_seconds: 120,
      position_seconds: 30,
      loop_active: false,
    },
    deck_b: {
      loaded: false,
      filename: "",
      playing: false,
      duration_seconds: 0,
      position_seconds: 0,
      loop_active: false,
    },
    master_volume: 0.8,
    crossfader: 0.5,
    master_meter: 0.25,
    selected_device: "stable-id-that-is-not-a-display-name",
    output_error: false,
  };
}

function createStage(overrides: Partial<StageProps> = {}): ReactElement {
  return StageWorkspace({
    mixer: createMixer(),
    connected: true,
    loading: null,
    queue: createQueue(),
    outputLabel: "USB Interface",
    onCommand: vi.fn<CommandDispatcher>(),
    onLoadTrack: vi.fn<StageProps["onLoadTrack"]>(async () => true),
    ...overrides,
  });
}

describe("StageWorkspace", () => {
  it("shows the human output label and routes existing two-deck controls", () => {
    const onCommand = vi.fn<CommandDispatcher>();
    const tree = createStage({ onCommand });
    const controls = findElements(tree);
    const markup = renderToStaticMarkup(tree);

    expect(markup).toContain("Output USB Interface");
    expect(markup).not.toContain("stable-id-that-is-not-a-display-name");
    expect(markup).toContain("0:30 elapsed");

    button(controls, "Stop both decks").props.onClick?.();
    button(controls, "Play A").props.onClick?.();
    expect(button(controls, "Play B").props.disabled).toBe(true);
    expect(onCommand).toHaveBeenNthCalledWith(1, {
      id: "mixer.stopAll",
      payload: {},
    });
    expect(onCommand).toHaveBeenNthCalledWith(2, {
      id: "deck.playPause",
      payload: { deck: 0 },
    });
  });

  it("keeps invalid deck and mixer telemetry out of the rendered controls", () => {
    const mixer = createMixer();
    const tree = createStage({
      mixer: {
        ...mixer,
        master_volume: Number.NaN,
        crossfader: Number.POSITIVE_INFINITY,
        master_meter: Number.NaN,
        deck_a: {
          ...mixer.deck_a,
          duration_seconds: Number.NaN,
          position_seconds: Number.POSITIVE_INFINITY,
        },
      },
    });
    const markup = renderToStaticMarkup(tree);

    expect(markup).toContain("<output>0%</output>");
    expect(markup).toContain("Master peak 0%");
    expect(markup).toContain('aria-valuenow="0"');
    expect(markup).not.toContain("NaN");
    expect(markup).not.toContain("Infinity");
  });

  it("clamps finite out-of-range mixer and deck progress values", () => {
    const mixer = createMixer();
    const markup = renderToStaticMarkup(
      createStage({
        mixer: {
          ...mixer,
          master_volume: 1.5,
          crossfader: -0.25,
          master_meter: 1.5,
          deck_a: {
            ...mixer.deck_a,
            duration_seconds: 60,
            position_seconds: 90,
          },
        },
      }),
    );

    expect(markup).toContain("<output>100%</output>");
    expect(markup).toContain("<output>0%</output>");
    expect(markup).toContain("Master peak 100%");
    expect(markup).toContain('aria-valuenow="100"');
    expect(markup).toContain("1:00 elapsed");
    expect(markup).toContain("0:00 remaining");
  });

  it("removes a queued local track after a successful stopped-deck load", async () => {
    const queue = createQueue([{ id: "queued-track", title: "Queued track" }]);
    const onLoadTrack = vi.fn<StageProps["onLoadTrack"]>(async () => true);
    const controls = findElements(createStage({ queue, onLoadTrack }));

    button(controls, "Load A").props.onClick?.();
    await Promise.resolve();

    expect(onLoadTrack).toHaveBeenCalledWith("queued-track", 0, "Queued track");
    expect(queue.remove).toHaveBeenCalledWith("queued-track");
  });
});
