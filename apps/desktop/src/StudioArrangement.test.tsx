import { renderToStaticMarkup } from "react-dom/server";
import { isValidElement, type ReactElement, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  StudioArrangement,
  type StudioArrangementState,
} from "./StudioArrangement";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

type ElementProps = {
  children?: ReactNode;
  disabled?: boolean;
  onClick?: () => void;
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

function exportButton(elements: ReactElement<ElementProps>[]) {
  const found = elements.find(
    (element) =>
      element.type === "button" &&
      textContent(element.props.children) === "Export WAV",
  );
  if (!found) throw new Error("Could not find the Studio Export WAV button");
  return found;
}

function createArrangementState(
  clips: StudioArrangementState["project"]["clips"],
  muted: boolean[] = [false, false, false, false],
): StudioArrangementState {
  return {
    project: { name: "Base arrangement", clips, muted },
    message: "",
    setMessage: vi.fn<StudioArrangementState["setMessage"]>(),
    addTrack: vi.fn<StudioArrangementState["addTrack"]>(() => true),
    updateClip: vi.fn<StudioArrangementState["updateClip"]>(),
    rename: vi.fn<StudioArrangementState["rename"]>(),
    remove: vi.fn<StudioArrangementState["remove"]>(),
    toggleLane: vi.fn<StudioArrangementState["toggleLane"]>(),
  };
}

function captureArrangement(state: StudioArrangementState): ReactElement {
  let tree: ReactElement | undefined;
  function Capture() {
    tree = StudioArrangement({ arrangement: state });
    return null;
  }
  renderToStaticMarkup(<Capture />);
  if (!tree) throw new Error("Studio arrangement did not render");
  return tree;
}

const firstClip: StudioArrangementState["project"]["clips"][number] = {
  id: "clip-one",
  trackId: "track-one",
  title: "First local track",
  sourceDurationMs: 60_000,
  startMs: 0,
  sourceOffsetMs: 0,
  durationMs: 30_000,
  gain: 1,
  lane: 0,
};

const secondClip: StudioArrangementState["project"]["clips"][number] = {
  ...firstClip,
  id: "clip-two",
  trackId: "track-two",
  title: "Muted local track",
  startMs: 30_000,
  lane: 1,
};

describe("StudioArrangement", () => {
  beforeEach(() => vi.clearAllMocks());

  it("keeps export unavailable when there are no audible clips", () => {
    const state = createArrangementState(
      [firstClip],
      [true, false, false, false],
    );
    const controls = findElements(captureArrangement(state));

    expect(exportButton(controls).props.disabled).toBe(true);
  });

  it("exports only the unmuted current arrangement clips", async () => {
    const state = createArrangementState(
      [firstClip, secondClip],
      [false, true, false, false],
    );
    vi.mocked(invoke).mockResolvedValue(null as never);
    const controls = findElements(captureArrangement(state));
    const button = exportButton(controls);

    expect(button.props.disabled).toBe(false);
    button.props.onClick?.();
    await Promise.resolve();

    expect(invoke).toHaveBeenCalledWith("studio_export_wav", {
      clips: [
        {
          trackId: "track-one",
          startMs: 0,
          sourceOffsetMs: 0,
          durationMs: 30_000,
          gain: 1,
        },
      ],
    });
  });
});
