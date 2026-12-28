import { describe, expect, it } from "vitest";
import libraryComponent from "./MusicLibrary.tsx?raw";
import markerControlsSource from "./AutomaticMarkerControls.tsx?raw";
import phraseSectionSource from "./libraryPhraseSections.ts?raw";
import tempoTapSource from "./tempoTap.ts?raw";

describe("library deck load actions", () => {
  it("uses library-scoped deck classes instead of DJ workspace grid areas", () => {
    expect(libraryComponent).toContain(
      'className="library-deck-load library-deck-a"',
    );
    expect(libraryComponent).toContain(
      'className="library-deck-load library-deck-b"',
    );
    expect(libraryComponent).not.toMatch(
      /className="library-deck-load deck-[ab]"/,
    );
  });

  it("loads the selected track's persisted waveform through the Tauri command", () => {
    expect(libraryComponent).toContain(
      'invoke<unknown>("library_track_waveform"',
    );
    expect(libraryComponent).toContain("validateLibraryWaveform(payload)");
    expect(libraryComponent).toContain("<LibraryWaveformPreview");
  });

  it("provides a focused responsive layout for the Preparation workspace", async () => {
    const fileSystemModuleName = "node:fs";
    const fileSystem = (await import(fileSystemModuleName)) as {
      readFileSync(path: URL, encoding: string): string;
    };
    const libraryStyles = fileSystem.readFileSync(
      new URL("./library.css", import.meta.url),
      "utf8",
    );

    expect(libraryComponent).toContain('workspace === "preparation"');
    expect(libraryStyles).toContain(
      ".music-library--preparation .library-layout",
    );
    expect(libraryStyles).toContain(
      ".music-library--preparation .library-track-waveform",
    );
    expect(libraryStyles).toContain("@media (max-width: 980px)");
    expect(libraryStyles).toContain("@media (max-width: 720px)");
    expect(libraryStyles).toContain(".library-track-beatgrid-marker");
    expect(libraryStyles).toContain('[data-downbeat="true"]');
    expect(libraryStyles).toContain('[data-draft="true"]');
    expect(libraryComponent).toContain("advanceTempoTapState");
    expect(libraryComponent).toContain("TAP BPM");
    expect(libraryComponent).toContain("onClick={tapBpm}");
    expect(libraryComponent).toContain("performance.now()");
    expect(libraryComponent).toContain('aria-live="polite"');
    expect(libraryComponent).toContain(
      "setBpmCorrectionDraft(result.bpm.toFixed(1))",
    );
    expect(tempoTapSource).toContain("Save correction to persist.");
    expect(libraryComponent).toContain("clearBpmCorrectionDraft");
    expect(libraryComponent).toContain(
      "setTempoTapState(initialTempoTapState())",
    );
    expect(libraryComponent).toContain(
      'invoke<number | null>("library_beatgrid_anchor"',
    );
    expect(libraryComponent).toContain('invoke("library_set_beatgrid_anchor"');
    expect(libraryComponent).toContain(
      'aria-label="Manual 4/4 beatgrid controls"',
    );
    expect(libraryComponent).toContain("SET DOWNBEAT");
    expect(libraryComponent).toContain("RESET GRID");
    expect(libraryComponent).toContain(
      'invoke<unknown>("library_phrase_sections"',
    );
    expect(libraryComponent).toContain(
      'invoke<unknown>("library_add_phrase_section"',
    );
    expect(libraryComponent).toContain(
      'invoke("library_remove_phrase_section"',
    );
    expect(libraryComponent).toContain("MUSICAL STRUCTURE · MANUAL");
    expect(libraryComponent).toContain("MUSICAL STRUCTURE · MANUAL");
    expect(libraryComponent).toContain("AutomaticMarkerControls");
    expect(libraryStyles).toContain(".library-phrase-list");
    expect(libraryStyles).toContain(".library-phrase-editor");
    expect(libraryStyles).toContain(".library-phrase-validation");
    expect(libraryComponent).toContain("getPhraseDraftValidationMessage(");
    expect(libraryComponent).toContain('className="library-phrase-validation"');
    expect(phraseSectionSource).toContain("Choose a non-overlapping range.");
    expect(phraseSectionSource).toContain("PHRASE_SECTION_LIMIT = 64");
  });

  it("keeps preparation marker commands bound to the selected catalog track", () => {
    expect(libraryComponent).toContain(
      'invoke<unknown>("library_preparation_cue_points", { trackId })',
    );
    expect(libraryComponent).toContain(
      'invoke<unknown>("library_preparation_loop_regions", { trackId })',
    );
    expect(libraryComponent).toContain(
      'invoke<unknown>("library_add_preparation_cue_point",',
    );
    expect(libraryComponent).toContain(
      'invoke<unknown>("library_add_preparation_loop_region",',
    );
    expect(libraryComponent).toContain("applyTrackActionResultIfSelected(");
    expect(libraryComponent).toContain("PREPARATION_CUE_POINT_LIMIT");
    expect(libraryComponent).toContain("PREPARATION_LOOP_REGION_LIMIT");
    expect(libraryComponent).toContain("preparationMarkersLoadFailed");
    expect(libraryComponent).toContain("RETRY MARKER LOAD");
    expect(libraryComponent).toContain("selectedTrackHasKnownDuration");
    expect(libraryComponent).toContain(
      "not applied to deck hot cues or loops.",
    );
  });

  it("reloads automatic review state after a saved preparation marker is removed", () => {
    expect(
      libraryComponent.match(/setMarkerAnalysisRefreshToken\(/g),
    ).toHaveLength(2);
    expect(libraryComponent).toContain(
      "markerAnalysisRefreshToken={markerAnalysisRefreshToken}",
    );
    expect(markerControlsSource).toContain(
      "previousMarkerAnalysisRefreshToken.current === markerAnalysisRefreshToken",
    );
    expect(markerControlsSource).toContain(
      "void load().catch((cause: unknown)",
    );
  });
});
