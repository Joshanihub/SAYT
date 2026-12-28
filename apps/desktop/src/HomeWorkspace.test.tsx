import { renderToStaticMarkup } from "react-dom/server";
import { isValidElement, type ReactElement, type ReactNode } from "react";
import { describe, expect, it, vi } from "vitest";
import { HomeWorkspace } from "./HomeWorkspace";
import type { PlayerQueueState } from "./PlayerQueue";
import type { GlobalSearchTrack } from "./GlobalSearch";
import type { WorkspaceId } from "./commands/commandRegistry";

type HomeProps = Parameters<typeof HomeWorkspace>[0];
type ElementProps = {
  children?: ReactNode;
  onClick?: () => void;
};

function findElements(node: ReactNode): ReactElement<ElementProps>[] {
  if (Array.isArray(node)) return node.flatMap(findElements);
  if (!isValidElement(node)) return [];

  const element = node as ReactElement<ElementProps>;
  return [element, ...findElements(element.props.children)];
}

function button(elements: ReactElement<ElementProps>[], label: string) {
  const found = elements.find(
    (element) => element.type === "button" && element.props.children === label,
  );
  if (!found) throw new Error(`Could not find Home button: ${label}`);
  return found;
}

function createQueue(tracks: PlayerQueueState["tracks"]): PlayerQueueState {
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

function captureHome(props: HomeProps): ReactElement {
  let tree: ReactElement | undefined;
  function Capture() {
    tree = HomeWorkspace(props);
    return null;
  }
  renderToStaticMarkup(<Capture />);
  if (!tree) throw new Error("Home workspace did not render");
  return tree;
}

function createHome(overrides: Partial<HomeProps> = {}): ReactElement {
  return captureHome({
    decks: [
      { loaded: true, playing: false, filename: "Deck A.wav" },
      { loaded: false, playing: false, filename: "" },
    ],
    queue: createQueue([{ id: "queued", title: "Queued track" }]),
    loading: null,
    onNavigate: vi.fn<(workspace: WorkspaceId) => void>(),
    onTrack: vi.fn<(track: GlobalSearchTrack) => void>(),
    onLoadTrack: vi.fn<HomeProps["onLoadTrack"]>(async () => true),
    onSetup: vi.fn(),
    setupSuggested: true,
    ...overrides,
  });
}

describe("HomeWorkspace", () => {
  it("shows real session state, loading feedback, and the setup entry point", () => {
    const tree = createHome();
    const markup = renderToStaticMarkup(tree);

    expect(markup).toContain("Ready for your next session");
    expect(markup).toContain("Loading local music…");
    expect(markup).toContain("Deck A.wav · Paused");
    expect(markup).toContain("Deck B</strong> · Empty");
    expect(markup).toContain("Queue</strong> · 1 tracks");
    expect(markup).toContain("Set up SAYT");
  });

  it("routes navigation and setup actions to the existing workspaces", () => {
    const onNavigate = vi.fn<(workspace: WorkspaceId) => void>();
    const onSetup = vi.fn();
    const controls = findElements(createHome({ onNavigate, onSetup }));

    button(controls, "Open Library").props.onClick?.();
    button(controls, "Open DJ").props.onClick?.();
    button(controls, "Open Studio").props.onClick?.();
    button(controls, "Open Stage").props.onClick?.();
    button(controls, "Open setup guide").props.onClick?.();

    expect(onNavigate.mock.calls).toEqual([
      ["library"],
      ["dj"],
      ["studio"],
      ["stage"],
    ]);
    expect(onSetup).toHaveBeenCalledOnce();
  });
});
