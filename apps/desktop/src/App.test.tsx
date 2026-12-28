import { renderToStaticMarkup } from "react-dom/server";
import { isValidElement, type ReactElement, type ReactNode } from "react";
import { describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { M1_MATERIAL_ICON_NAMES, MaterialIcon } from "./MaterialIcon";
import {
  createHotCueCommand,
  createManualLoopCommand,
  createShortcutCommand,
  getDefaultShortcutBindings,
  type CommandDispatcher,
  type ShortcutId,
  type HotCueSlot,
} from "./commands/commandRegistry";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

import {
  App,
  AppShell,
  AudioSettings,
  BeatPerformanceControls,
  CommandErrorBanner,
  DeckPanel,
  HotCueControls,
  ManualLoopControls,
  invokeNativeTrackPicker,
  MixerConsole,
  QuickCrateBrowser,
  SettingsWorkspace,
  Waveform,
} from "./App";
import { LibraryBrowseView, MusicLibrary } from "./MusicLibrary";
import { LibraryWaveformPreview } from "./LibraryWaveformPreview";
import { ShortcutOverlay } from "./ShortcutOverlay";
import { StudioWorkspace } from "./StudioWorkspace";
import { BridgeWorkspace } from "./BridgeWorkspace";

function renderBrowseView(
  props: Parameters<typeof LibraryBrowseView>[0],
): ReactElement {
  let tree: ReactElement | undefined;
  function CaptureBrowseView() {
    tree = LibraryBrowseView(props);
    return null;
  }
  renderToStaticMarkup(<CaptureBrowseView />);
  if (!tree) throw new Error("Browse view did not render");
  return tree;
}

type TestElementProps = {
  children?: ReactNode;
  "aria-label"?: string;
  "aria-pressed"?: boolean;
  className?: string;
  disabled?: boolean;
  onBlur?: () => void;
  onChange?: (event: { target: { value: string } }) => void;
  onClick?: () => void;
  onError?: () => void;
  onKeyDown?: (event: {
    key: string;
    currentTarget: { blur: () => void };
  }) => void;
  onFocusCapture?: () => void;
  onPointerDownCapture?: () => void;
};

function findElements(node: ReactNode): ReactElement<TestElementProps>[] {
  if (Array.isArray(node)) return node.flatMap(findElements);
  if (!isValidElement(node)) return [];

  const element = node as ReactElement<TestElementProps>;
  return [element, ...findElements(element.props.children)];
}

function findByLabel(
  elements: ReactElement<TestElementProps>[],
  label: string,
) {
  const element = elements.find(
    (candidate) => candidate.props["aria-label"] === label,
  );
  if (!element) throw new Error(`Could not find element labelled ${label}`);
  return element;
}

const emptyDeck = {
  loaded: false,
  filename: "",
  source_track_id: null,
  duration_seconds: 0,
  position_seconds: 0,
  playing: false,
  sample_rate: 0,
  channels: 0,
  gain: 1,
  low: 0,
  mid: 0,
  high: 0,
  waveform: [],
  hot_cues: Array.from({ length: 8 }, () => null),
  hot_cue_warning: null,
  active_hot_cue_slot: null,
  loop_in_seconds: null,
  loop_out_seconds: null,
  loop_size_seconds: 1,
  loop_active: false,
  loop_release_pending: false,
  manual_bpm: null,
  loop_roll_active: false,
};

const loadedDeck = {
  ...emptyDeck,
  loaded: true,
  filename: "track.wav",
  source_track_id: `sha256:${"a".repeat(64)}`,
  duration_seconds: 10,
  sample_rate: 48_000,
  channels: 2,
};

const emptyMixer = {
  deck_a: emptyDeck,
  deck_b: emptyDeck,
  master_volume: 0.8,
  crossfader: 0.5,
  master_meter: 0,
  selected_device: null,
  output_error: false,
};

const testShortcutText = (shortcutId: ShortcutId) => shortcutId;

type BrowseViewProps = Parameters<typeof LibraryBrowseView>[0];
type BrowseTrack = BrowseViewProps["tracks"]["items"][number];

const localBrowseTrack: BrowseTrack = {
  id: "local-track-1",
  title: "Local Test Track",
  artist: "Local Artist",
  album: "Local Album",
  duration_seconds: 12,
  format: "WAV",
  bpm: null,
  bpm_analysis_candidate: null,
  bpm_analysis_confidence: null,
  bpm_analysis_status: null,
  bpm_correction: null,
  musical_key: null,
  path: "C:\\fixtures\\local-test.wav",
  file_size: 128,
  import_state: "present",
  load_supported: true,
  load_status: "Ready to load",
  missing: false,
  favorite: false,
  duplicate_locations: 1,
  artwork_available: false,
};

function createBrowseViewProps(
  overrides: Partial<BrowseViewProps> = {},
): BrowseViewProps {
  return {
    tracks: {
      items: [localBrowseTrack],
      total: 1,
      offset: 0,
      limit: 100,
    },
    loading: false,
    catalogError: null,
    search: "",
    filter: "all",
    collections: [],
    collectionId: null,
    selectedFolderName: null,
    folderOptions: [],
    selectedFolderId: null,
    hasFolders: true,
    selectedTrackId: null,
    loadingTrack: null,
    artworkPreview: null,
    sort: "title",
    descending: false,
    loadingDeck: null,
    onSelectFilter: () => undefined,
    onSelectCollection: () => undefined,
    onSelectFolder: () => undefined,
    onManageCollections: () => undefined,
    onSelectTrack: () => undefined,
    onInspectTrack: () => undefined,
    onArtworkError: () => undefined,
    onRetryArtwork: () => undefined,
    onSetFavorite: () => undefined,
    favoriteBusy: false,
    onLoadTrack: async () => true,
    onSortField: () => undefined,
    onToggleSortDirection: () => undefined,
    onPageChange: () => undefined,
    onImportFolders: () => undefined,
    onClearSearch: () => undefined,
    onClearView: () => undefined,
    onRetry: () => undefined,
    ...overrides,
  };
}

describe("M1 desktop workspace", () => {
  it("exposes truthful Bridge import formats and capability limits", () => {
    const markup = renderToStaticMarkup(
      <BridgeWorkspace
        loadingDeck={null}
        onLoadTrack={vi.fn()}
        onLibraryChanged={vi.fn()}
      />,
    );
    for (const label of [
      "Import rekordbox XML",
      "Import Traktor NML",
      "Import Apple Music XML",
      "Import Spotify JSON",
      "Import YouTube Music CSV",
    ]) {
      expect(markup).toContain(label);
    }
    expect(markup).toContain(
      "OpenSubsonic playback is unavailable and no server is connected.",
    );
    expect(markup).toContain("Loading imported playlists");
  });

  it("renders decorative Material Symbols without hiding transport labels", () => {
    const markup = M1_MATERIAL_ICON_NAMES.map((name) =>
      renderToStaticMarkup(<MaterialIcon name={name} />),
    );

    expect(markup).toHaveLength(M1_MATERIAL_ICON_NAMES.length);
    expect(markup.every((icon) => icon.includes('aria-hidden="true"'))).toBe(
      true,
    );
    expect(markup.slice(0, 2).every((icon) => icon.includes("<svg"))).toBe(
      true,
    );
    expect(
      markup.slice(2).map((icon) => icon.match(/>([a-z_]+)<\/span>/)?.[1]),
    ).toEqual(M1_MATERIAL_ICON_NAMES.slice(2));
  });

  it("renders the current Home route and implemented workspace navigation", () => {
    const markup = renderToStaticMarkup(<App />);

    expect(markup).toContain("Ready for your next session");
    expect(markup).toContain('aria-label="Current session"');
    expect(markup).toContain('title="DJ" aria-label="DJ"');
    expect(markup).toContain("Library");
    expect(markup).toContain("Preparation");
    expect(markup).toContain("Studio");
    expect(markup).toContain("Stage");
    expect(markup).toContain("Connect");
    expect(markup).toContain("Settings");
    expect(markup).toContain('aria-label="SAYT navigation rail"');
    expect(markup).toContain("Output: Checking output devices");
    expect(markup).not.toContain("Output: System default output");
  });

  it("exposes Preparation as an implemented workspace route", () => {
    const markup = renderToStaticMarkup(
      <AppShell
        page="preparation"
        onNavigate={() => undefined}
        devices={[]}
        selectedDevice={null}
        onSelectDevice={() => undefined}
        engineConnected={false}
        onShortcuts={() => undefined}
        shortcutHelpHint="Ctrl+/"
      >
        <div />
      </AppShell>,
    );

    expect(markup).toContain('aria-current="page"');
    expect(markup).toMatch(
      /nav-item active" title="Preparation" aria-label="Preparation" aria-current="page"[^>]*>[\s\S]*?<span class="nav-label">Preparation<\/span>/,
    );
    expect(markup).not.toContain(
      'title="Preparation is not implemented in M1"',
    );
  });

  it("exposes Studio as an honest professional workspace slice", () => {
    const markup = renderToStaticMarkup(
      <AppShell
        page="studio"
        onNavigate={() => undefined}
        devices={[]}
        selectedDevice={null}
        onSelectDevice={() => undefined}
        engineConnected={true}
        onShortcuts={() => undefined}
        shortcutHelpHint="F1"
      >
        <StudioWorkspace mixer={emptyMixer} onCommand={vi.fn()} />
      </AppShell>,
    );

    expect(markup).toContain('aria-current="page"');
    expect(markup).toMatch(
      /nav-item active" title="Studio" aria-label="Studio" aria-current="page"[^>]*>[\s\S]*?<span class="nav-label">Studio<\/span>/,
    );
    expect(markup).toContain("Professional routing is not enabled yet.");
    expect(markup).toContain("per-channel meters, automation");
    expect(markup).toContain("M1 AUDIO");
    expect(markup).toContain("BASE MIXING WORKSPACE");
    expect(markup).toContain("Shared engine master signal");
  });

  it("maps the Studio master controls to the existing real mixer commands", () => {
    const onCommand = vi.fn<CommandDispatcher>();
    const tree = StudioWorkspace({ mixer: emptyMixer, onCommand });
    const controls = findElements(tree);

    findByLabel(controls, "Studio master level").props.onChange?.({
      target: { value: "0.6" },
    });
    expect(onCommand).toHaveBeenLastCalledWith({
      id: "mixer.setMaster",
      payload: { value: 0.6 },
    });

    findByLabel(controls, "Studio crossfader").props.onChange?.({
      target: { value: "0.25" },
    });
    expect(onCommand).toHaveBeenLastCalledWith({
      id: "mixer.setCrossfader",
      payload: { value: 0.25 },
    });
  });

  it("shows a finite Studio meter when engine peak telemetry is invalid", () => {
    const tree = StudioWorkspace({
      mixer: { ...emptyMixer, master_meter: Number.NaN },
      onCommand: vi.fn(),
    });
    const markup = renderToStaticMarkup(tree);

    expect(markup).toContain("Engine signal peak");
    expect(markup).toContain("0%</strong>");
    expect(markup).not.toContain("NaN");
  });

  it("opens a real-data browse view and keeps the manager available", () => {
    const markup = renderToStaticMarkup(
      <MusicLibrary loadingDeck={null} onLoadTrack={vi.fn(async () => true)} />,
    );

    expect(markup).toContain("Loading your local catalog");
    expect(markup).toContain("Browse");
    expect(markup).toContain("Manage");
    expect(markup).toContain("YOUR LOCAL COLLECTION");
    expect(markup).toContain("Import folders");
    expect(markup).toContain("Export backup");
    expect(markup).toContain("Search title, artist, album, or folder");
    expect(markup).not.toContain("Dreams in Motion");
  });

  it("loads a real local catalog track to the requested browse deck", () => {
    const onLoadTrack = vi.fn(async () => true);
    const browseTree = renderBrowseView(createBrowseViewProps({ onLoadTrack }));
    const controls = findElements(browseTree);

    findByLabel(controls, "Load Local Test Track to Deck A").props.onClick?.();
    findByLabel(controls, "Load Local Test Track to Deck B").props.onClick?.();

    expect(onLoadTrack).toHaveBeenNthCalledWith(
      1,
      "local-track-1",
      0,
      "Local Test Track",
    );
    expect(onLoadTrack).toHaveBeenNthCalledWith(
      2,
      "local-track-1",
      1,
      "Local Test Track",
    );
  });

  it("shows which deck is loading in the selected-track inspector", () => {
    const selectedTrack: BrowseTrack = {
      ...localBrowseTrack,
      id: "local-track-selected",
      title: "Currently Selected Track",
    };
    const loadingTree = renderBrowseView(
      createBrowseViewProps({
        tracks: {
          items: [localBrowseTrack, selectedTrack],
          total: 2,
          offset: 0,
          limit: 100,
        },
        selectedTrackId: selectedTrack.id,
        loadingDeck: 0,
        loadingTrack: {
          trackId: localBrowseTrack.id,
          title: localBrowseTrack.title,
          deck: 0,
        },
      }),
    );
    const controls = findElements(loadingTree);
    const markup = renderToStaticMarkup(loadingTree);
    const loadingButton = findByLabel(
      controls,
      "Loading Local Test Track to Deck A",
    );

    expect(markup).toContain("Loading Local Test Track to Deck A…");
    expect(markup).not.toContain("Loading Currently Selected Track to Deck A");
    expect(loadingButton.props.disabled).toBe(true);
    expect(loadingButton.props.children).toBe("Loading…");
    expect(
      findByLabel(controls, "Wait for the current deck load to finish").props
        .disabled,
    ).toBe(true);
  });

  it("selects a browse row and shows only that track's embedded artwork and metadata", () => {
    const onSelectTrack = vi.fn();
    const onInspectTrack = vi.fn();
    const markup = renderToStaticMarkup(
      renderBrowseView(
        createBrowseViewProps({
          onSelectTrack,
          selectedTrackId: localBrowseTrack.id,
          artworkPreview: {
            trackId: localBrowseTrack.id,
            status: "available",
            dataUrl: "data:image/png;base64,YWJj",
          },
          onInspectTrack,
        }),
      ),
    );
    const selectedControls = findElements(
      renderBrowseView(
        createBrowseViewProps({
          onSelectTrack,
          selectedTrackId: localBrowseTrack.id,
          artworkPreview: {
            trackId: localBrowseTrack.id,
            status: "available",
            dataUrl: "data:image/png;base64,YWJj",
          },
          onInspectTrack,
        }),
      ),
    );
    const selectionControls = findElements(
      renderBrowseView(
        createBrowseViewProps({
          onSelectTrack,
          onInspectTrack,
        }),
      ),
    );

    expect(markup).toContain('aria-label="Selected track details"');
    expect(markup).toContain('alt="Embedded artwork for Local Album"');
    expect(markup).toContain('src="data:image/png;base64,YWJj"');
    expect(markup).toContain("Local Test Track");
    expect(markup).toContain("TRACK IN FOCUS");

    findByLabel(
      selectionControls,
      "Select Local Test Track for track details",
    ).props.onClick?.();
    expect(onSelectTrack).toHaveBeenCalledWith(localBrowseTrack.id);
    findByLabel(
      selectedControls,
      "Selected Local Test Track for track details",
    ).props.onClick?.();
    expect(onSelectTrack).toHaveBeenLastCalledWith(null);
    findByLabel(
      selectedControls,
      "Open full details for Local Test Track",
    ).props.onClick?.();
    expect(onInspectTrack).toHaveBeenCalledWith(localBrowseTrack.id);
  });

  it("adds and removes the selected browse track from favorites", () => {
    const onSetFavorite = vi.fn();
    const selectedTrackId = localBrowseTrack.id;
    const unstarredControls = findElements(
      renderBrowseView(
        createBrowseViewProps({ selectedTrackId, onSetFavorite }),
      ),
    );
    const addFavorite = findByLabel(
      unstarredControls,
      "Add Local Test Track to favorites",
    );

    expect(addFavorite.props["aria-pressed"]).toBe(false);
    expect(addFavorite.props.disabled).toBe(false);
    addFavorite.props.onClick?.();
    expect(onSetFavorite).toHaveBeenCalledWith(selectedTrackId, true);

    const favoriteTrack = { ...localBrowseTrack, favorite: true };
    const favoriteControls = findElements(
      renderBrowseView(
        createBrowseViewProps({
          selectedTrackId,
          onSetFavorite,
          tracks: {
            items: [favoriteTrack],
            total: 1,
            offset: 0,
            limit: 100,
          },
        }),
      ),
    );
    const removeFavorite = findByLabel(
      favoriteControls,
      "Remove Local Test Track from favorites",
    );

    expect(removeFavorite.props["aria-pressed"]).toBe(true);
    removeFavorite.props.onClick?.();
    expect(onSetFavorite).toHaveBeenLastCalledWith(selectedTrackId, false);
  });

  it("disables favorite changes while the catalog update is pending", () => {
    const controls = findElements(
      renderBrowseView(
        createBrowseViewProps({
          selectedTrackId: localBrowseTrack.id,
          favoriteBusy: true,
        }),
      ),
    );

    expect(
      findByLabel(controls, "Add Local Test Track to favorites").props.disabled,
    ).toBe(true);
  });

  it("shows artwork loading and failure states with an explicit retry", () => {
    const onRetryArtwork = vi.fn();
    const unavailableMarkup = renderToStaticMarkup(
      renderBrowseView(
        createBrowseViewProps({ selectedTrackId: localBrowseTrack.id }),
      ),
    );
    const loadingMarkup = renderToStaticMarkup(
      renderBrowseView(
        createBrowseViewProps({
          selectedTrackId: localBrowseTrack.id,
          tracks: {
            items: [{ ...localBrowseTrack, artwork_available: true }],
            total: 1,
            offset: 0,
            limit: 100,
          },
        }),
      ),
    );
    const failedTree = renderBrowseView(
      createBrowseViewProps({
        selectedTrackId: localBrowseTrack.id,
        tracks: {
          items: [{ ...localBrowseTrack, artwork_available: true }],
          total: 1,
          offset: 0,
          limit: 100,
        },
        artworkPreview: {
          trackId: localBrowseTrack.id,
          status: "failed",
          dataUrl: null,
        },
        onRetryArtwork,
      }),
    );
    const controls = findElements(failedTree);

    expect(unavailableMarkup).toContain("NO EMBEDDED ART");
    expect(loadingMarkup).toContain("READING ARTWORK");
    expect(renderToStaticMarkup(failedTree)).toContain("ARTWORK UNAVAILABLE");
    findByLabel(controls, "Retry artwork read").props.onClick?.();
    expect(onRetryArtwork).toHaveBeenCalledOnce();
  });

  it("disables browse deck loads for missing or unsupported tracks", () => {
    const onLoadTrack = vi.fn(async () => true);
    const unavailableTrack: BrowseTrack = {
      ...localBrowseTrack,
      id: "local-track-unavailable",
      title: "Unavailable Track",
      format: "MP3",
      load_supported: false,
      missing: false,
    };

    for (const overrides of [
      { missing: true, load_supported: true },
      { missing: false, load_supported: false },
    ]) {
      const controls = findElements(
        renderBrowseView(
          createBrowseViewProps({
            tracks: {
              items: [{ ...unavailableTrack, ...overrides }],
              total: 1,
              offset: 0,
              limit: 100,
            },
            onLoadTrack,
          }),
        ),
      );
      expect(
        findByLabel(controls, "Load Unavailable Track to Deck A").props
          .disabled,
      ).toBe(true);
      expect(
        findByLabel(controls, "Load Unavailable Track to Deck B").props
          .disabled,
      ).toBe(true);
    }

    expect(onLoadTrack).not.toHaveBeenCalled();
  });

  it("hides stale browse results and offers a retry after catalog failure", () => {
    const onRetry = vi.fn();
    const failedTree = renderBrowseView(
      createBrowseViewProps({
        tracks: { items: [], total: 0, offset: 0, limit: 100 },
        catalogError: "Local catalog unavailable.",
        onRetry,
      }),
    );
    const controls = findElements(failedTree);
    const retry = controls.find(
      (element) =>
        element.type === "button" && element.props.children === "Retry catalog",
    );
    if (!retry) throw new Error("Could not find the Retry catalog button");

    expect(renderToStaticMarkup(failedTree)).toContain(
      "Could not load this view",
    );
    expect(renderToStaticMarkup(failedTree)).not.toContain("Local Test Track");
    retry.props.onClick?.();
    expect(onRetry).toHaveBeenCalledOnce();
  });

  it("offers searchable settings for real output and shortcut controls", () => {
    const markup = renderToStaticMarkup(
      <SettingsWorkspace onShortcuts={() => undefined}>
        <AudioSettings
          devices={[]}
          deviceListStatus="loaded"
          selectedDevice="default"
          outputError={false}
          masterMeter={0}
          onSelectDevice={() => undefined}
          onRefresh={() => undefined}
          onRetry={() => undefined}
        />
      </SettingsWorkspace>,
    );

    expect(markup).toContain('aria-label="Search settings"');
    expect(markup).toContain("Audio &amp; devices");
    expect(markup).toContain("Keyboard shortcuts");
    expect(markup).toContain("System default output");
    expect(markup).not.toContain("Headphone Cue");
  });

  it("renders the same catalog as an honest Track Preparation workspace", () => {
    const markup = renderToStaticMarkup(
      <MusicLibrary
        workspace="preparation"
        loadingDeck={null}
        onLoadTrack={vi.fn(async () => true)}
      />,
    );

    expect(markup).toContain('aria-label="Track preparation workspace"');
    expect(markup).toContain("music-library--preparation");
    expect(markup).toContain("Loading your local catalog");
    expect(markup).not.toContain("Dreams in Motion");
  });

  it("calls the native track-picker command with the requested deck", async () => {
    await invokeNativeTrackPicker(1);
    expect(invoke).toHaveBeenCalledWith("pick_track", { deck: 1 });
  });

  it("shows only currently loaded deck slots in the quick crate", () => {
    const load = vi.fn();
    const markup = renderToStaticMarkup(
      <QuickCrateBrowser mixer={emptyMixer} loadingDeck={null} onLoad={load} />,
    );

    expect(markup).toContain("0 / 2 decks loaded");
    expect(markup).toContain("No audio selected");
    expect(markup).toContain("Choose a local WAV or MP3 file");
    expect(markup).toContain(
      "The library catalog stores file references and does not copy or edit your audio.",
    );
    expect(markup).not.toContain("playlist");
  });

  it("renders waveform peaks from a loaded snapshot and marks the real play position", () => {
    const markup = renderToStaticMarkup(
      <Waveform
        deck={{
          ...emptyDeck,
          loaded: true,
          duration_seconds: 10,
          position_seconds: 5,
          waveform: [0.5, 1],
        }}
        deckIndex={0}
      />,
    );

    expect(markup).toContain('aria-label="Deck A waveform"');
    expect(markup).toContain("height:44%");
    expect(markup).toContain("height:88%");
    expect(markup).toContain("left:50%");
  });

  it("renders a staged manual 4/4 grid over the saved waveform summary", () => {
    const markup = renderToStaticMarkup(
      <LibraryWaveformPreview
        trackTitle="After Hours"
        loading={false}
        peaks={[0.4, 0.8]}
        durationSeconds={4}
        beatgrid={{ bpm: 120, firstDownbeatMs: 500, draft: true }}
      />,
    );

    expect(markup).toContain(
      'aria-label="Draft manual 4/4 beatgrid for After Hours at 120.0 BPM, with first downbeat at 0.500 seconds"',
    );
    expect(markup.match(/library-track-beatgrid-marker/g)).toHaveLength(8);
    expect(markup).toContain('data-downbeat="true"');
    expect(markup).toContain('data-draft="true"');
  });

  it("renders eight empty cue pads for a loaded deck and disables them when empty", () => {
    const emptyMarkup = renderToStaticMarkup(
      <HotCueControls
        deck={emptyDeck}
        deckIndex={0}
        loading={false}
        shortcutText={testShortcutText}
        onCommand={() => undefined}
      />,
    );
    const loadedMarkup = renderToStaticMarkup(
      <HotCueControls
        deck={loadedDeck}
        deckIndex={1}
        loading={false}
        shortcutText={testShortcutText}
        onCommand={() => undefined}
      />,
    );

    expect(emptyMarkup).toContain("Load a track to begin");
    expect(
      emptyMarkup.match(
        /aria-label="Set Deck A hot cue \d at the current position"/g,
      ),
    ).toHaveLength(8);
    expect(emptyMarkup.match(/disabled=""/g)).toHaveLength(8);
    expect(loadedMarkup).toContain("Saved with track");
    expect(loadedMarkup).toContain("Hot Cue 8");
  });

  it("keeps the performance mode switch outside the scrollable controls region", () => {
    const markup = renderToStaticMarkup(
      <HotCueControls
        deck={loadedDeck}
        deckIndex={1}
        loading={false}
        shortcutText={testShortcutText}
        onCommand={() => undefined}
      />,
    );

    const switchPosition = markup.indexOf('class="performance-mode-switch"');
    const regionPosition = markup.indexOf('class="performance-content"');
    const padsPosition = markup.indexOf('class="hot-cue-grid"');
    expect(switchPosition).toBeGreaterThanOrEqual(0);
    expect(regionPosition).toBeGreaterThan(switchPosition);
    expect(padsPosition).toBeGreaterThan(regionPosition);
    expect(markup).toContain('aria-label="Deck B hot cue controls"');
    expect(markup).toContain('tabindex="0"');
  });

  it("renders persisted cue labels, colors, positions, active feedback and editor controls", () => {
    const cues = [...loadedDeck.hot_cues] as (null | {
      name: string;
      color: "coral" | "cyan";
      position_seconds: number;
    })[];
    cues[0] = { name: "Intro", color: "coral", position_seconds: 2.25 };
    cues[4] = { name: "Drop", color: "cyan", position_seconds: 5 };
    const markup = renderToStaticMarkup(
      <HotCueControls
        deck={{
          ...loadedDeck,
          hot_cues: cues,
          active_hot_cue_slot: 4,
        }}
        deckIndex={1}
        loading={false}
        shortcutText={testShortcutText}
        onCommand={() => undefined}
      />,
    );

    expect(markup).toContain("Intro");
    expect(markup).toContain("Drop");
    expect(markup).toContain("hot-cue-color-coral");
    expect(markup).toContain("hot-cue-color-cyan is-assigned is-active");
    expect(markup).toContain("0:02");
    expect(markup).toContain("0:05");
  });

  it("renders honest manual-loop time, state, preset sizes and load gating", () => {
    const emptyMarkup = renderToStaticMarkup(
      <ManualLoopControls
        deck={emptyDeck}
        deckIndex={0}
        loading={false}
        shortcutText={testShortcutText}
        onCommand={() => undefined}
      />,
    );
    const activeMarkup = renderToStaticMarkup(
      <ManualLoopControls
        deck={{
          ...loadedDeck,
          loop_in_seconds: 0.25,
          loop_out_seconds: 0.75,
          loop_size_seconds: 0.5,
          loop_active: true,
          loop_release_pending: true,
        }}
        deckIndex={1}
        loading={false}
        shortcutText={testShortcutText}
        onCommand={() => undefined}
      />,
    );

    expect(emptyMarkup).toContain(
      'aria-label="Set Loop In on Deck A at the current position"',
    );
    expect(emptyMarkup.match(/disabled=""/g)).toHaveLength(9);
    expect(activeMarkup).toContain("0:00.250");
    expect(activeMarkup).toContain("0:00.750");
    expect(activeMarkup).toContain("Releasing at loop boundary");
    expect(activeMarkup).toContain('aria-pressed="true"');
    expect(activeMarkup).toContain(
      "Manual loop sizes use seconds. Beatgrids and quantized loop placement are not implemented.",
    );
  });

  it("renders manual tempo, beat jumps and held Loop Roll with explicit track limits", () => {
    const emptyMarkup = renderToStaticMarkup(
      <BeatPerformanceControls
        deck={emptyDeck}
        deckIndex={0}
        loading={false}
        onCommand={() => undefined}
      />,
    );
    const loadedMarkup = renderToStaticMarkup(
      <BeatPerformanceControls
        deck={{ ...loadedDeck, playing: true, manual_bpm: 124.5 }}
        deckIndex={1}
        loading={false}
        onCommand={() => undefined}
      />,
    );

    expect(emptyMarkup).toContain('aria-label="Deck A manual BPM"');
    expect(emptyMarkup).toContain('min="30" max="300"');
    expect(emptyMarkup).toContain('disabled=""');
    expect(loadedMarkup).toContain('aria-label="Forward 4 beats on Deck B"');
    expect(loadedMarkup).toContain(
      'aria-label="Hold 1/4 beat Loop Roll on Deck B"',
    );
    expect(loadedMarkup).toContain("124.5 BPM · manual");
    expect(loadedMarkup).toContain("no beatgrid is used.");
  });

  it("routes manual-loop pad actions through the typed dispatcher with source identity", () => {
    const dispatch = vi.fn();
    const tree = ManualLoopControls({
      deck: loadedDeck,
      deckIndex: 1,
      loading: false,
      shortcutText: testShortcutText,
      onCommand: dispatch,
    });
    const elements = findElements(tree);

    findByLabel(
      elements,
      "Set 0.25 second loop from the current position on Deck B",
    ).props.onClick?.();
    expect(dispatch).toHaveBeenLastCalledWith(
      createManualLoopCommand("setSize", 1, loadedDeck.source_track_id, 0.25),
    );

    findByLabel(
      elements,
      "Set Loop In on Deck B at the current position",
    ).props.onClick?.();
    expect(dispatch).toHaveBeenLastCalledWith(
      createManualLoopCommand("setIn", 1, loadedDeck.source_track_id),
    );
  });

  it.each<["set" | "trigger" | "clear", HotCueSlot]>([
    ["set", 0],
    ["trigger", 3],
    ["clear", 7],
  ])(
    "creates the typed %s command for the selected deck, slot and track",
    (action, slot) => {
      const sourceTrackId = `sha256:${"b".repeat(64)}`;
      expect(createHotCueCommand(action, 1, slot, sourceTrackId)).toEqual({
        id: `cue.${action}`,
        payload: { deck: 1, slot, sourceTrackId },
      });
    },
  );

  it("limits Audio Settings to currently exposed output controls", () => {
    const markup = renderToStaticMarkup(
      <AudioSettings
        devices={[{ id: "system-out-1", name: "System Output" }]}
        deviceListStatus="loaded"
        selectedDevice="system-out-1"
        outputError={false}
        masterMeter={0.5}
        onSelectDevice={() => undefined}
        onRefresh={() => undefined}
        onRetry={() => undefined}
      />,
    );

    expect(markup).toContain("System Output");
    expect(markup).toContain("One shared master output");
    expect(markup).toContain('aria-label="Engine master signal peak"');
    expect(markup).toContain("-6.0 dBFS");
    expect(markup).toContain(
      "Sample rate, buffer size, cue routing, and latency controls are not available",
    );
    expect(markup).toContain(
      "Output test tone and hardware latency diagnostics",
    );
    expect(markup).not.toContain("Test Audio Output");
    expect(markup).not.toContain("Headphone Cue");
  });

  it("selects an enumerated output from Audio Settings and leaves no output unselected", () => {
    const onSelectDevice = vi.fn();
    const tree = AudioSettings({
      devices: [
        { id: "system-out-1", name: "System Output" },
        { id: "usb-out-2", name: "USB Interface" },
      ],
      deviceListStatus: "loaded",
      selectedDevice: null,
      outputError: false,
      masterMeter: 0,
      onSelectDevice,
      onRefresh: () => undefined,
      onRetry: () => undefined,
    });
    const controls = findElements(tree);
    const markup = renderToStaticMarkup(tree);

    expect(markup).toContain(
      '<option value="" disabled="" selected="">No output selected</option>',
    );
    expect(markup).toContain("No output selected");
    expect(markup).toContain("System default");
    findByLabel(controls, "Audio output device").props.onChange?.({
      target: { value: "usb-out-2" },
    });
    expect(onSelectDevice).toHaveBeenCalledWith("usb-out-2");
  });

  it("bounds invalid and over-range master peak values", () => {
    const renderPeak = (masterMeter: number) =>
      renderToStaticMarkup(
        <AudioSettings
          devices={[]}
          deviceListStatus="loaded"
          selectedDevice="default"
          outputError={false}
          masterMeter={masterMeter}
          onSelectDevice={() => undefined}
          onRefresh={() => undefined}
          onRetry={() => undefined}
        />,
      );

    expect(renderPeak(Number.NaN)).toContain("−∞ dBFS");
    expect(renderPeak(1.5)).toContain("0.0 dBFS");
    expect(renderPeak(1.5)).toContain('value="1"');
  });

  it("marks a selected output not listed after a successful refresh", () => {
    const markup = renderToStaticMarkup(
      <AudioSettings
        devices={[{ id: "system-out-2", name: "USB Output" }]}
        deviceListStatus="loaded"
        selectedDevice="removed-system-out"
        outputError={false}
        masterMeter={0}
        onSelectDevice={() => undefined}
        onRefresh={() => undefined}
        onRetry={() => undefined}
      />,
    );

    expect(markup).toContain("Selected output not listed");
    expect(markup).toContain("The selected output device is not listed");
    expect(markup).not.toContain(">Selected<");
  });

  it("keeps loaded deck controls uniquely keyed across engine updates", () => {
    const tree = DeckPanel({
      deck: loadedDeck,
      deckIndex: 0,
      loading: false,
      focused: true,
      shortcutText: testShortcutText,
      onCommand: () => undefined,
    });
    const children = findElements(tree)[0].props.children;
    if (!Array.isArray(children)) throw new Error("Expected deck children");
    const keys = children
      .filter(isValidElement)
      .map((child) => child.key)
      .filter((key) => key !== null);
    expect(new Set(keys).size).toBe(keys.length);
  });

  it("offers independent jog sizes and a waveform view on each deck", () => {
    for (const deckIndex of [0, 1] as const) {
      const label = deckIndex === 0 ? "A" : "B";
      const markup = renderToStaticMarkup(
        <DeckPanel
          deck={loadedDeck}
          deckIndex={deckIndex}
          loading={false}
          focused={false}
          shortcutText={testShortcutText}
          onCommand={() => undefined}
        />,
      );
      expect(markup).toContain(`aria-label="Deck ${label} jog wheel size"`);
      expect(markup).toContain(
        '<option value="large" selected="">Large</option>',
      );
      expect(markup).toContain('aria-pressed="true">Jog wheel</button>');
      expect(markup).toContain('aria-pressed="false">Waveform</button>');
      expect(markup).not.toContain(`aria-label="Deck ${label} waveform"`);
    }
  });

  it("only displays catalog presentation for the currently loaded audio identity", () => {
    const presentation = {
      sourceTrackId: loadedDeck.source_track_id!,
      trackId: "catalog-track",
      title: "Catalog title",
    };
    const renderDeck = (sourceTrackId: string) =>
      renderToStaticMarkup(
        <DeckPanel
          deck={{ ...loadedDeck, source_track_id: sourceTrackId }}
          presentation={presentation}
          deckIndex={0}
          loading={false}
          focused={false}
          shortcutText={testShortcutText}
          onCommand={() => undefined}
        />,
      );
    expect(renderDeck(presentation.sourceTrackId)).toContain(
      ">Catalog title</h2>",
    );
    const replaced = renderDeck("different-audio");
    expect(replaced).not.toContain(">Catalog title</h2>");
    expect(replaced).toContain('aria-label="No artwork available"');
  });

  it("syncs only when both decks have a manual tempo and stable identities", () => {
    const onCommand = vi.fn<CommandDispatcher>();
    const tree = DeckPanel({
      deck: {
        ...loadedDeck,
        manual_bpm: 120,
        capabilities: {
          source_kind: "local_pcm_wav",
          can_play: true,
          can_seek: true,
          can_jog: false,
          can_scratch: false,
          can_pitch: true,
          can_time_stretch: false,
          can_cue: true,
          can_loop: true,
          duration_known: true,
        },
      },
      referenceDeck: {
        ...loadedDeck,
        source_track_id: "reference",
        manual_bpm: 125,
      },
      deckIndex: 0,
      loading: false,
      focused: true,
      shortcutText: testShortcutText,
      onCommand,
    });
    const sync = findByLabel(
      findElements(tree),
      "Sync Deck A to the other deck",
    );
    expect(sync.props.disabled).toBe(false);
    sync.props.onClick?.();
    expect(onCommand).toHaveBeenCalledWith({
      id: "deck.sync",
      payload: {
        deck: 0,
        sourceTrackId: loadedDeck.source_track_id,
        referenceTrackId: "reference",
      },
    });
  });

  it("routes each color filter adjustment to the matching deck", () => {
    const onCommand = vi.fn<CommandDispatcher>();
    const tree = DeckPanel({
      deck: { ...loadedDeck, color_filter: -0.5 },
      deckIndex: 1,
      loading: false,
      focused: false,
      shortcutText: testShortcutText,
      onCommand,
    });
    const filter = findByLabel(findElements(tree), "Deck B color filter");
    filter.props.onChange?.({ target: { value: "0.6" } });
    expect(onCommand).toHaveBeenCalledWith({
      id: "deck.setColorFilter",
      payload: { deck: 1, value: 0.6 },
    });
  });

  it("renders one pitch control per loaded deck as the position changes", () => {
    for (const position of [0, 2, 5]) {
      const markup = renderToStaticMarkup(
        <DeckPanel
          deck={{ ...loadedDeck, position_seconds: position }}
          deckIndex={0}
          loading={false}
          focused
          shortcutText={testShortcutText}
          onCommand={() => undefined}
        />,
      );
      expect(markup.match(/aria-label="Deck A pitch and tempo"/g)).toHaveLength(
        1,
      );
      expect(
        markup.match(/class="channel-control pitch-control"/g),
      ).toHaveLength(1);
      expect(markup).toContain('aria-label="Deck A performance pads"');
    }
  });

  it("preserves full track and cue names for long loaded-deck labels", () => {
    const title = "Long track title ".repeat(20).trim();
    const cueName = "LongCueName".repeat(5);
    const markup = renderToStaticMarkup(
      <DeckPanel
        deck={{
          ...loadedDeck,
          filename: title,
          hot_cues: [
            { name: cueName, color: "lime", position_seconds: 2 },
            ...Array(7).fill(null),
          ],
        }}
        deckIndex={0}
        loading={false}
        focused={false}
        shortcutText={testShortcutText}
        onCommand={() => undefined}
      />,
    );
    expect(markup).toContain(`title="${title}"`);
    expect(markup).toContain(`Trigger Deck A hot cue 1, ${cueName}`);
  });

  it("keeps empty deck transport and seek controls disabled", () => {
    const tree = DeckPanel({
      deck: emptyDeck,
      deckIndex: 0,
      loading: false,
      focused: true,
      shortcutText: testShortcutText,
      onCommand: () => undefined,
    });
    const controls = findElements(tree);

    expect(
      controls
        .filter(
          (element) =>
            element.type === "button" &&
            element.props.className !== "deck-load-action",
        )
        .every((element) => element.props.disabled === true),
    ).toBe(true);
    expect(
      controls.find((element) => element.props.className === "deck-load-action")
        ?.props.disabled,
    ).toBe(false);
    expect(findByLabel(controls, "Deck A position").props.disabled).toBe(true);
  });

  it("maps Deck B transport commands to deck index 1", () => {
    const onCommand = vi.fn<CommandDispatcher>();
    const tree = DeckPanel({
      deck: loadedDeck,
      deckIndex: 1,
      loading: false,
      focused: false,
      shortcutText: testShortcutText,
      onCommand,
    });
    const buttons = findElements(tree).filter(
      (element) =>
        element.type === "button" &&
        ["transport-primary", "transport-secondary"].some((name) =>
          element.props.className?.includes(name),
        ),
    );

    buttons[0]?.props.onClick?.();
    expect(onCommand).toHaveBeenLastCalledWith({
      id: "deck.playPause",
      payload: { deck: 1 },
    });
    expect(onCommand.mock.lastCall?.[0]).toEqual(
      createShortcutCommand("togglePlayback", { focusedDeck: 1 }),
    );

    buttons[1]?.props.onClick?.();
    expect(onCommand).toHaveBeenLastCalledWith({
      id: "deck.stop",
      payload: { deck: 1 },
    });
  });

  it("selects a deck as the keyboard target when its surface receives focus or pointer input", () => {
    const onCommand = vi.fn<CommandDispatcher>();
    const tree = DeckPanel({
      deck: loadedDeck,
      deckIndex: 1,
      loading: false,
      focused: false,
      shortcutText: testShortcutText,
      onCommand,
    });
    const panel = findElements(tree).find((element) =>
      element.props.className?.includes("deck-panel"),
    );

    panel?.props.onPointerDownCapture?.();
    expect(onCommand).toHaveBeenCalledWith({
      id: "deck.focus",
      payload: { deck: 1 },
    });
  });

  it("maps pause to a stopped state for a playing deck", () => {
    const onCommand = vi.fn<CommandDispatcher>();
    const tree = DeckPanel({
      deck: { ...loadedDeck, playing: true },
      deckIndex: 0,
      loading: false,
      focused: true,
      shortcutText: testShortcutText,
      onCommand,
    });

    findElements(tree)
      .filter(
        (element) =>
          element.type === "button" &&
          element.props.className?.includes("transport-primary"),
      )[0]
      ?.props.onClick?.();
    expect(onCommand).toHaveBeenCalledWith({
      id: "deck.playPause",
      payload: { deck: 0 },
    });
  });

  it("disables loaded deck actions while another picker operation runs", () => {
    const tree = DeckPanel({
      deck: loadedDeck,
      deckIndex: 0,
      loading: true,
      focused: true,
      shortcutText: testShortcutText,
      onCommand: () => undefined,
    });
    const controls = findElements(tree);

    expect(
      controls
        .filter((element) => element.type === "button")
        .every((element) => element.props.disabled === true),
    ).toBe(true);
    expect(findByLabel(controls, "Deck A position").props.disabled).toBe(true);
  });

  it("maps seek input to the selected deck and position", () => {
    const onCommand = vi.fn<CommandDispatcher>();
    const tree = DeckPanel({
      deck: loadedDeck,
      deckIndex: 0,
      loading: false,
      focused: true,
      shortcutText: testShortcutText,
      onCommand,
    });

    findByLabel(findElements(tree), "Deck A position").props.onChange?.({
      target: { value: "3.25" },
    });
    expect(onCommand).toHaveBeenCalledWith({
      id: "deck.seekTo",
      payload: { deck: 0, position: 3.25 },
    });
  });

  it.each<[string, "gain" | "low" | "mid" | "high", number]>([
    ["Deck A Gain", "gain", 1.2],
    ["Deck A Low EQ", "low", -3],
    ["Deck A Mid EQ", "mid", 2.5],
    ["Deck A High EQ", "high", 4],
  ])("maps %s to one independent deck control", (label, control, value) => {
    const onCommand = vi.fn<CommandDispatcher>();
    const tree = DeckPanel({
      deck: loadedDeck,
      deckIndex: 0,
      loading: false,
      focused: true,
      shortcutText: testShortcutText,
      onCommand,
    });

    findByLabel(findElements(tree), label).props.onChange?.({
      target: { value: String(value) },
    });
    expect(onCommand).toHaveBeenCalledWith({
      id: "deck.setControl",
      payload: { deck: 0, control, value },
    });
  });

  it("maps master level and crossfader changes independently", () => {
    const onCommand = vi.fn<CommandDispatcher>();
    const tree = MixerConsole({
      mixer: emptyMixer,
      shortcutText: testShortcutText,
      onCommand,
    });
    const controls = findElements(tree);

    findByLabel(controls, "Master level").props.onChange?.({
      target: { value: "0.65" },
    });
    expect(onCommand).toHaveBeenLastCalledWith({
      id: "mixer.setMaster",
      payload: { value: 0.65 },
    });

    findByLabel(controls, "Crossfader").props.onChange?.({
      target: { value: "0.2" },
    });
    expect(onCommand).toHaveBeenLastCalledWith({
      id: "mixer.setCrossfader",
      payload: { value: 0.2 },
    });
  });

  it("exposes the current output device list and maps device selection", () => {
    const onSelectDevice = vi.fn();
    const tree = AppShell({
      page: "settings",
      onNavigate: () => undefined,
      devices: [
        { id: "system-out-1", name: "System Output" },
        { id: "usb-out-2", name: "USB Interface" },
      ],
      selectedDevice: "system-out-1",
      onSelectDevice,
      engineConnected: true,
      onShortcuts: () => undefined,
      shortcutHelpHint: "F1",
      children: null,
    });
    const controls = findElements(tree);
    const markup = renderToStaticMarkup(tree);

    expect(markup).toContain("System Output");
    expect(markup).toContain("USB Interface");
    findByLabel(controls, "Output device").props.onChange?.({
      target: { value: "usb-out-2" },
    });
    expect(onSelectDevice).toHaveBeenCalledWith("usb-out-2");
  });

  it("does not display a system default as selected before an output opens", () => {
    const tree = AppShell({
      page: "settings",
      onNavigate: () => undefined,
      devices: [{ id: "system-out-1", name: "System Output" }],
      selectedDevice: null,
      onSelectDevice: () => undefined,
      engineConnected: true,
      onShortcuts: () => undefined,
      shortcutHelpHint: "F1",
      children: null,
    });

    expect(renderToStaticMarkup(tree)).toContain(
      '<option value="" disabled="" selected="">No output selected</option>',
    );
  });

  it("renders the searchable, editable shortcut reference with platform mappings", () => {
    const markup = renderToStaticMarkup(
      <ShortcutOverlay
        bindings={getDefaultShortcutBindings("windows")}
        platform="windows"
        warning={null}
        onClose={() => undefined}
        onBind={() => null}
        onReset={() => undefined}
      />,
    );

    expect(markup).toContain('role="dialog"');
    expect(markup).toContain('type="search"');
    expect(markup).toContain("Search commands");
    expect(markup).toContain("Change shortcut for Play / pause focused deck");
    expect(markup).toContain("Reset defaults");
    expect(markup).toContain("Alt+1");
  });

  it("routes each quick-crate load action to its deck", () => {
    const onLoad = vi.fn<(deck: number) => void>();
    const tree = QuickCrateBrowser({
      mixer: emptyMixer,
      loadingDeck: null,
      onLoad,
    });
    const buttons = findElements(tree).filter(
      (element) => element.type === "button",
    );

    buttons[0]?.props.onClick?.();
    buttons[1]?.props.onClick?.();
    expect(onLoad.mock.calls).toEqual([[0], [1]]);
  });

  it("presents output errors and exposes refresh and retry actions", () => {
    const onRefresh = vi.fn();
    const onRetry = vi.fn();
    const tree = AudioSettings({
      devices: [],
      deviceListStatus: "loaded",
      selectedDevice: "removed-device",
      outputError: true,
      masterMeter: 0,
      onSelectDevice: () => undefined,
      onRefresh,
      onRetry,
    });
    const controls = findElements(tree);
    const markup = renderToStaticMarkup(tree);
    const buttons = controls.filter((element) => element.type === "button");

    expect(markup).toContain('role="alert"');
    expect(markup).toContain("No output devices are listed");
    buttons[0]?.props.onClick?.();
    buttons[1]?.props.onClick?.();
    expect(onRefresh).toHaveBeenCalledOnce();
    expect(onRetry).toHaveBeenCalledOnce();
  });

  it("does not offer output recovery actions for a WAV decoder error", () => {
    const markup = renderToStaticMarkup(
      <CommandErrorBanner
        error="Only uncompressed integer PCM WAV files are supported"
        outputError={false}
        outputErrorMessage=""
        onRetry={() => undefined}
        onRefresh={() => undefined}
      />,
    );

    expect(markup).toContain(
      "Only uncompressed integer PCM WAV files are supported",
    );
    expect(markup).not.toContain("Retry output");
    expect(markup).not.toContain("Refresh devices");
  });

  it("keeps output recovery actions attached to output failures", () => {
    const retry = vi.fn();
    const refresh = vi.fn();
    const tree = CommandErrorBanner({
      error: "",
      outputError: false,
      outputErrorMessage: "Could not switch to USB output",
      onRetry: retry,
      onRefresh: refresh,
    });
    const controls = findElements(tree);
    const markup = renderToStaticMarkup(tree);

    expect(markup).toContain("Could not switch to USB output");
    const buttons = controls.filter((element) => element.type === "button");
    buttons[0]?.props.onClick?.();
    buttons[1]?.props.onClick?.();
    expect(retry).toHaveBeenCalledOnce();
    expect(refresh).toHaveBeenCalledOnce();
  });

  it("distinguishes device discovery, no devices, and device-list errors", () => {
    const onRefresh = vi.fn();
    const onRetry = vi.fn();
    const loadingTree = AudioSettings({
      devices: [],
      deviceListStatus: "loading",
      selectedDevice: null,
      outputError: false,
      masterMeter: 0,
      onSelectDevice: () => undefined,
      onRefresh,
      onRetry,
    });
    const loadingControls = findElements(loadingTree);
    const loadingMarkup = renderToStaticMarkup(loadingTree);

    expect(loadingMarkup).toContain("Searching for audio output devices");
    expect(loadingMarkup).not.toContain('role="alert"');
    expect(
      loadingControls.find((element) => element.type === "button")?.props
        .disabled,
    ).toBe(true);

    const emptyTree = AudioSettings({
      devices: [],
      deviceListStatus: "loaded",
      selectedDevice: null,
      outputError: false,
      masterMeter: 0,
      onSelectDevice: () => undefined,
      onRefresh,
      onRetry,
    });
    const emptyMarkup = renderToStaticMarkup(emptyTree);

    expect(emptyMarkup).toContain('role="alert"');
    expect(emptyMarkup).toContain("No audio output devices are listed");
    expect(emptyMarkup).not.toContain("System default output");

    const defaultTree = AudioSettings({
      devices: [],
      deviceListStatus: "loaded",
      selectedDevice: "default",
      outputError: false,
      masterMeter: 0,
      onSelectDevice: () => undefined,
      onRefresh,
      onRetry,
    });
    const defaultMarkup = renderToStaticMarkup(defaultTree);

    expect(defaultMarkup).toContain("System default output");
    expect(defaultMarkup).not.toContain("No audio output devices are listed");

    const failedTree = AudioSettings({
      devices: [],
      deviceListStatus: "error",
      selectedDevice: null,
      outputError: false,
      masterMeter: 0,
      onSelectDevice: () => undefined,
      onRefresh,
      onRetry,
    });
    const failedMarkup = renderToStaticMarkup(failedTree);

    expect(failedMarkup).toContain("Could not refresh the audio device list");
    expect(failedMarkup).not.toContain("No audio output devices are listed");
  });
});
