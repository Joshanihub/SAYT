# SAYT design implementation map

**Status:** IN PROGRESS<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-26<br>
**Version:** 0.2.28

This maps every screen in the supplied Stitch archive to the current product boundary. The task handoff identifies the designs as founder-approved; that provenance is recorded here without implying that the Stitch prototype or every screen's behavior was independently re-tested. Prototype simulations are reference material, not evidence of working SAYT features. Surface authority follows the master guide §2.1. Hex values below are Stitch references/current implementation facts. Routine token reconciliation is delegated to Codex: sample the original PNGs, record the semantic mapping and runtime evidence, and retain founder final product acceptance. Escalate a material change to accepted SAYT brand meaning. Clean-room Mochy observations and the local source audit are recorded in [`MOCHY_REFERENCE_RESEARCH.md`](MOCHY_REFERENCE_RESEARCH.md) and [`DESIGN_AUDIT_MOCHY.md`](DESIGN_AUDIT_MOCHY.md).

## Shared visual system and shell

| Design element                                   | Reference                                                                       | Current implementation                                                                                                                                                                                                                                                            |
| ------------------------------------------------ | ------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Canvas / primary / secondary / elevated surfaces | `#08090B` / `#111318` / `#191D23` / `#242830`                                   | CSS tokens in `apps/desktop/src/styles.css`.                                                                                                                                                                                                                                      |
| Deck A / Deck B signals                          | Signal Lime `#C7F36B` / Ice Cyan `#38BDF8`                                      | Used for deck identity, waveform, transport, and crate accents.                                                                                                                                                                                                                   |
| Text / warning                                   | Neutral text ramp / coral `#F43F5E` / amber `#FB923C` (provisional references)  | Current CSS values are applied to text, errors, and actual master-meter presentation; they remain provisional until original-PNG sampling and runtime reconciliation are recorded.                                                                                                |
| Typography                                       | Space Grotesk, Inter, JetBrains Mono                                            | 16 local variable text-font subsets and the 66-ligature Material Symbols subset are loaded via `fonts.css`; build manifest records sources and hashes. The corrected Windows render showed the roles/icons at a 1280×800 client viewport; matched Stitch comparison remains open. |
| Application shell                                | Persistent workspace navigation, current-page context, engine and device status | A left workspace rail links the implemented DJ, Library, Preparation, Studio, and Settings routes. Playlist Bridge is a Library subworkspace. FX/Sampler remain deferred. Searchable Settings exposes Audio & devices and Keyboard shortcuts.                                     |
| Responsive layout                                | Desktop 1440×900, compact 1280, narrow stacked layout                           | The current Windows Tauri window rendered at a 1280×800 client viewport. 1440×900 and narrow captures, plus matched Stitch comparisons at all target sizes, remain NOT RUN.                                                                                                       |

## Screen-by-screen implementation record

### Shared shell

- **Screen / reference:** Shared application shell; implemented across the 13 screen references. Shared tokens are in `sayt_audio_performance_engine/DESIGN.md`.
- **Workspace / target:** Desktop application frame; M1.
- **Required frontend:** Brand, implemented navigation, engine status, output-device selector, status bar, and responsive layout.
- **Required backend:** Engine snapshot and device enumeration/selection.
- **Current source:** `AppShell` in `apps/desktop/src/App.tsx`; CSS in `apps/desktop/src/styles.css`; `AudioService` in `apps/desktop/src-tauri/src/audio_service.rs`.
- **Current source:** `AppShell` and `SettingsWorkspace` in `apps/desktop/src/App.tsx`; `settingsSearch.ts`; CSS in `apps/desktop/src/styles.css`; audio commands remain in `AudioService`.
- **Verification:** The packaged Windows `b74cee6` candidate was exercised at 1282×832: DJ, Library, and Settings rendered; Library browse/search and Deck A/B loading worked; Settings search filtered to Audio & devices. This branch-candidate runtime evidence is recorded in [`VERIFICATION_EVIDENCE.md`](VERIFICATION_EVIDENCE.md), not verification of current `main` or a release. Preparation/Studio navigation, output-device operations, keyboard coverage, matched Stitch visuals, and accessibility acceptance remain open.
- **Manual requirements / limitations:** Exercise all five routes, keyboard navigation, output selection, Settings search/no-results and shortcuts in the packaged app at desktop and narrow client sizes. Device operations still need physical output-device verification.

### Screen 01 — SAYT DJ Main Performance Workspace

- **Reference / asset:** `design/reference/SAYT-Stitch-v1/stitch_sayt_dj_audio_studio/sayt_dj_live_performance_workspace/screen.png` and `code.html`.
- **Workspace / target:** DJ performance workspace; M1.
- **Required frontend:** Two deck panels, accurate loaded-audio waveforms and positions, transport, seek, gain/EQ controls, eight identifiable colorable Hot Cue pads per deck, actual master meter, master level, crossfader, and two-slot quick crate.
- **Required backend:** Existing `sayt-engine` deck/DSP/output behavior, mixer snapshots and commands, native WAV picker, and generation-bound Hot Cue seeks with versioned local per-track metadata. Tauri owns `Engine` and cue file access on a bounded actor thread.
- **Current source:** `DeckPanel`, `HotCueControls`, `Waveform`, `MixerConsole`, and `QuickCrateBrowser` in `apps/desktop/src/App.tsx`; engine code remains in `crates/sayt-engine`; commands, cue store and actor are in `apps/desktop/src-tauri/src/`.
- **Verification:** Design complete/approved: yes, per supplied handoff. Prototype interaction complete: not verified; simulations are not product evidence. Hot Cue source, automated tests, and Windows desktop release build pass locally; real Tauri fixture loading, cue triggering, restart restoration, and screenshot artifact remain pending because owner input/minimization interrupted the live-window run. Initial empty workspace render observed at 1920×1032, not retained as a repository image. Physical playback and sample-accurate timing are not verified.
- **Manual requirements / limitations:** Complete `docs/hot-cues.md` fixture and restart procedure when the window is available. Follow the loaded-file, simultaneous playback, independent transport, audibility, gain/EQ/crossfader, device recovery, and shutdown checks in `docs/REQUIREMENTS.md`. One actual master meter is available; per-deck meters and cue routing remain unavailable.

### Screen 02 — SAYT Music Library Manager

- **Reference / asset:** `design/reference/SAYT-Stitch-v1/stitch_sayt_dj_audio_studio/sayt_music_library_manager/screen.png` and `code.html`.
- **Workspace / target:** Local music library; the empty state has been replaced by a functional, persistent catalog workspace. This advances Screen 02 independently; it does not close M1 physical audio acceptance.
- **Required frontend:** Preserve the reference's left navigation/collection rail, central searchable table, and right track inspector, with honest empty/loading/error/scan states. Supplied example tracks, counts, analysis values, and artwork are not production data.
- **Required backend:** Native folder selection, recursive no-symlink scanner, app-local SQLite catalog, metadata and selected-track artwork reads, search/sort/filter/paging, collections, missing-file recovery, backup, and deck routing through the current engine.
- **Current source:** `apps/desktop/src/MusicLibrary.tsx` and `library.css` provide a new Browse-first table, with real catalog filtering, collection selection, sorting, paging, and deck-load actions. The existing Manager remains available and the Preparation route keeps its focused manager/analysis layout. Tauri commands in `apps/desktop/src-tauri/src/lib.rs` and storage/scanning in `crates/sayt-library` are unchanged. Storage choice is recorded in [ADR-008](DECISIONS/ADR-008-local-music-catalog.md).
- **Verification:** Automated: 29 catalog tests (including BPM, waveform persistence and malformed-record cases, and the 10,000-row paged-search case), 81 frontend tests, 14 Tauri actor/progress tests, 61 engine tests, Rust format/Clippy/locked check. In the isolated Windows Tauri release app at 1282×832, the synthetic test roots and tracks appeared; Deck A accepted Blue Hour (0:02, 44.1 kHz, 2 ch), Deck B accepted Glass Lines (0:04, 48 kHz, 2 ch), and the app restored both roots and the two-item playlist order (Glass Lines, Blue Hour) after restart. A UI runtime check found and source fixed the Deck A button's global CSS grid-area collision. These checks used synthetic temporary files, not personal music, and did not start playback. Owner-selected folder import, physical audio, 1440×900/narrow layout, and missing/moved/permission failure-path runtime cases remain open. Waveform source commit `c10f145` is pushed; exact-head CI [run #64](https://github.com/Joshanihub/SAYT/actions/runs/46070675592) passed all three matrix jobs.
- **Manual requirements / limitations:** Owner must choose a genuine music folder in the running app, search a real track, save a crate/playlist, load one accepted WAV into each deck, then restart and confirm catalog/collection restoration. The current deck decoder supports only validated integer PCM WAV; MP3/FLAC/AIFF and other recognized containers are metadata-indexed but not loadable. BPM analysis/correction is also available from the focused Preparation route. Artwork is read from the selected source file on demand and is not copied into the audio or uploaded.
- **Operator guide:** [`music-library-runbook.md`](music-library-runbook.md) documents local data, format limits, safe scanning, backup, and recovery.

**Latest runtime update — 2026-12-21:** The portable Windows candidate built from branch source `b74cee6` was exercised at 1282×832. A seven-file generated catalog loaded; filename query `eq low` returned `eq_low_100hz`; selected-track metadata and the absent-art state rendered; generated WAVs loaded into Deck A and Deck B; and Settings search filtered to Audio & devices. No playback was started. This does not verify owner-selected music, physical audio, other viewport sizes, accessibility, restart persistence for this Browse presentation, or missing/moved/permission failure paths. The catalog runtime evidence above remains scoped to its earlier Manager and engine-backed flows.

### Screen 03 — Playlist & Collection Bridge

- **Reference / asset:** `design/reference/SAYT-Stitch-v1/stitch_sayt_dj_audio_studio/sayt_playlist_collection_bridge/screen.png` and `code.html`.
- **Workspace / target:** Playlist Bridge tab within the Library; M4 first import slice.
- **Current source:** Native user-selected import for rekordbox XML, Traktor NML, Apple Music/iTunes XML, Spotify data-export JSON and Google Takeout YouTube Music CSV. Source snapshots and local edits use the music catalog; locally matched decoder-supported files can load into either deck. Imported streaming identities without a local match remain unavailable.
- **Interactions:** Import or refresh an export, browse ordered entries, match by local catalog search, add local tracks, rename and reorder locally, hide and annotate entries, retry a local match, and load a supported local WAV to Deck A or B.
- **Verification:** Parser and catalog regression tests are present. Full workspace runtime and packaged import/reimport have not yet been verified.
- **Manual requirements / limitations:** Account authorization, provider permissions, Tidal, Serato crate files, streaming resolution/playback, album/artist collections and automatic provider sync are not implemented. Imported metadata and local organization remain separate. Rekordbox exports lack a stable playlist identity, so moving or renaming a playlist results in a retained locally organized missing source and a new import entry.

### Screen 04 — Track Preparation & Analysis

- **Reference / asset:** `design/reference/SAYT-Stitch-v1/stitch_sayt_dj_audio_studio/sayt_track_preparation_analysis/screen.png` and `code.html`.
- **Workspace / target:** The dedicated Preparation route is now available beside Library. It reuses the selected catalog track and its stored metadata, BPM analysis, correction, and saved waveform, with a responsive track browser and expanded analysis inspector. This is a partial M3 capability, not the complete Screen 04 design.
- **Required frontend:** Analysis progress and cancellation, sourced metadata, confidence/uncertainty, correction editing, waveform, user-authored phrase sections, cue/loop editing, and explicit unavailable/error states.
- **Required backend:** Versioned local BPM/correction persistence and a 160-peak waveform cache exist for analyzed PCM WAV files. Schema-v4 stores the manual 4/4 downbeat; schema-v5 stores bounded, non-overlapping manual phrase sections; schema-v6 stores up to eight manual cue points and eight manual loop regions by catalog track identity. Automatic beat/phrase analysis, key results, and suggested cue/loop positions remain unavailable.
- **Current source:** `App.tsx` and `commands/commandRegistry.ts` route Preparation to the shared `MusicLibrary` data path; `library.css` provides the focused responsive layout; `MusicLibrary.tsx`, `libraryTempo.ts`, `libraryWaveform.ts`, `libraryBeatgrid.ts`, `libraryPhraseSections.ts`, `libraryPreparationMarkers.ts`, `tempoTap.ts`, and `LibraryWaveformPreview.tsx` render and validate local analysis, saved waveform, and persisted tempo/grid/phrase/cue/loop edits. BPM `/2`, `×2`, manual Tap BPM, and manual first-downbeat placement require explicit save actions. Phrase sections, cue points, and loop regions persist through explicit Add/Remove operations and render as waveform regions/markers plus accessible lists. Cue/loop markers are catalog annotations, not deck hot cues or active deck loops. `apps/desktop/src-tauri/src/lib.rs` exposes analysis, waveform, BPM, beatgrid, phrase-section, and preparation-marker commands; `crates/sayt-library` owns bounded WAV analysis and schema-v6 local preparation records.
- **Verification:** Phrase-map implementation is locally automated-verified for persistence, migration, time bounds, overlap/count limits, track isolation, frontend payload validation, waveform regions, and accessible cards. `cargo test -p sayt-library` passes 34 tests; the frontend format, lint, typecheck, 112 tests, and production build pass on the current lockfile. Exact-head GitHub run [#78](https://github.com/Joshanihub/SAYT/actions/runs/47510251985) for `6da199d` passed all three OS jobs. The current-source R2 Windows release build launched and its accessibility tree exposed the empty-deck engine snapshot. During the resumed capture attempt the target was minimized, the screenshot showed another foreground window, and a UI click was rejected before input; no viewport acceptance was performed.
- **Manual requirements / limitations:** Phrase interactions were exercised in the isolated R1 build at a 1282×832 outer window. Resumed Preparation captures at 801×632 and 482×832 outer bounds showed phrase editor controls within the visible width, but client dimensions were not measured and neither is an exact target viewport pass. The current R2 release config requested 1440×900 but client dimensions and the full rendered capture were not verified; the app window was minimized during the latest attempt and the owner asked to leave the desktop untouched. Exact phrase-map captures at 1440×900, 1280×800, 800×700, and 480×700 remain NOT RUN. Continue checking `/2`, `×2`, Tap BPM, correction Save/Clear, long-file cancellation, deck BPM handoff, and grid rendering on a saved waveform as separate acceptance. A manual anchor’s persistence has runtime evidence; its human alignment quality is not verified. Automatic beat/phrase/key/stem analysis, cue/loop preparation, and accuracy on a representative lawful music corpus remain unavailable.

### Screen 05 — Audio & Device Settings

- **Reference / asset:** `design/reference/SAYT-Stitch-v1/stitch_sayt_dj_audio_studio/sayt_audio_device_settings/screen.png` and `code.html`.
- **Workspace / target:** Shared audio settings; M1 limited output controls.
- **Required frontend:** Device list/selection, discovery loading, empty and enumeration-error states, refresh, output error, retry, and truthful capabilities.
- **Required backend:** Existing engine device enumeration/selection and output recovery attempt.
- **Current source:** `SettingsWorkspace` groups searchable `AudioSettings` and the existing keyboard shortcut editor entry point in `apps/desktop/src/App.tsx`; the header retains the real output-device selector. `AudioService` forwards device commands to the engine thread. Discovery distinguishes loading, loaded, and error states.
- **Verification:** Existing AudioSettings component coverage covers discovery loading, empty results, enumeration failure, output errors, and refresh/retry handlers. The packaged Windows `b74cee6` candidate rendered Settings and verified that searching `output device` filtered to Audio & devices. Device enumeration/selection and recovery were not exercised in that walkthrough; physical output is not verified.
- **Manual requirements / limitations:** Test physical-device selection, disconnect/reselect, recovery, and shutdown. Sample-rate, buffer, cue, and latency controls are not exposed and must not be implied.

### Screen 06 — Appearance & Customisation

- **Reference / asset:** `design/reference/SAYT-Stitch-v1/stitch_sayt_dj_audio_studio/sayt_appearance_customisation/screen.png` and `code.html`.
- **Workspace / target:** Appearance settings; deferred, target milestone not assigned.
- **Required frontend:** Theme/accent/density preferences, preview, reset, persistence, and accessibility-safe contrast.
- **Required backend:** Preference persistence and migration; none exists in M1.
- **Current source:** No appearance-settings category or persisted appearance controls exist; shared M1 tokens remain static.
- **Verification:** Design complete/approved: yes, per supplied handoff. Prototype interaction complete: not verified. Source implementation: deferred. Automated/runtime/physical verification: N/A. Deferred: yes.
- **Manual requirements / limitations:** Validate contrast, keyboard operation, and persisted settings when scoped. No settings controls or saved preferences currently exist.

### Screen 07A — Performance Effects Rack

- **Reference / asset:** `design/reference/SAYT-Stitch-v1/stitch_sayt_dj_audio_studio/sayt_performance_effects_rack/screen.png` and `code.html`.
- **Workspace / target:** DJ effects; deferred, target milestone not assigned.
- **Required frontend:** Effect state, parameter controls, enable/bypass feedback, and safe failure states.
- **Required backend:** Audio-thread-safe effect graph and bounded parameter commands; none exists in M1.
- **Current source:** No FX route or effect controls are exposed. Effect processing is not implemented.
- **Verification:** Design complete/approved: yes, per supplied handoff. Prototype interaction complete: not verified. Source implementation: deferred. Automated/runtime/physical verification: N/A. Deferred: yes.
- **Manual requirements / limitations:** Requires DSP correctness, callback-load/dropout measurements, and physical listening before any effect is called verified.

### Screen 07B — Sampler & Remix Performance

- **Reference / asset:** `design/reference/SAYT-Stitch-v1/stitch_sayt_dj_audio_studio/sayt_sampler_remix_performance/screen.png` and `code.html`.
- **Workspace / target:** Sampler/remix; deferred, target milestone not assigned.
- **Required frontend:** Sample slots, trigger/stop state, loading and error feedback.
- **Required backend:** Bounded sample loading, scheduling, voices and DSP integration; none exists in M1.
- **Current source:** No Sampler route or controls are exposed. Sampler behavior is not implemented.
- **Verification:** Design complete/approved: yes, per supplied handoff. Prototype interaction complete: not verified. Source implementation: deferred. Automated/runtime/physical verification: N/A. Deferred: yes.
- **Manual requirements / limitations:** Requires sample limits, callback safety and latency/dropout evaluation before implementation claims.

### Screen 08A — Studio Arrangement

- **Reference / asset:** `design/reference/SAYT-Stitch-v1/stitch_sayt_dj_audio_studio/sayt_studio_arrangement_daw_workspace/screen.png` and `code.html`.
- **Workspace / target:** Studio/DAW; deferred, target milestone not assigned.
- **Required frontend:** Timeline, clip editing, transport, project loading/saving and empty/error states.
- **Required backend:** Project model, arrangement persistence, audio rendering and recovery; none exists in M1.
- **Current source:** The Studio route is available as an M1 shared-mixer shell; no DAW arrangement implementation exists.
- **Verification:** Design complete/approved: yes, per supplied handoff. Prototype interaction complete: not verified. Source implementation: deferred. Automated/runtime/physical verification: N/A. Deferred: yes.
- **Manual requirements / limitations:** Project format, compatibility, undo, and recovery behavior need design before implementation.

### Screen 08B — Studio Professional Mixer

- **Reference / asset:** `design/reference/SAYT-Stitch-v1/stitch_sayt_dj_audio_studio/sayt_studio_professional_mixing_console/screen.png` and `code.html`.
- **Workspace / target:** Studio mixer; first professional-workspace foundation is implemented on the continuing post-merge line.
- **Required frontend:** Track buses, routing, meters, faders and automation.
- **Required backend:** Multi-track routing, metering, automation and persistent project state; none exists in M1.
- **Current source:** `apps/desktop/src/StudioWorkspace.tsx` and `apps/desktop/src/styles.css` provide an honest control-room shell. It consumes the real Deck A, Deck B, master peak, master level, and crossfader state; multitrack routing, inserts, per-channel meters, automation, and project state remain unavailable.
- **Verification:** Design complete/approved: yes, per supplied handoff. Prototype interaction complete: not verified; simulations are not product evidence. Frontend route, state boundary, mixer command mapping, format, lint, typecheck, 118 tests, and production build pass. Tauri runtime launch completed, but external desktop input interrupted navigation before a Studio screenshot artifact was captured. Physical audio and professional routing are not verified.
- **Manual requirements / limitations:** Do not conflate the M1 two-deck mixer with a multitrack console. Define routing, project state, automation, and physical listening acceptance before adding signal-processing controls.

### Screen 08C — Studio Piano Roll & MIDI Editor

- **Reference / asset:** `design/reference/SAYT-Stitch-v1/stitch_sayt_dj_audio_studio/sayt_studio_piano_roll_midi_editor/screen.png` and `code.html`.
- **Workspace / target:** MIDI editor; deferred, target milestone not assigned.
- **Required frontend:** Piano roll, note edit/selection, grid/zoom, velocity and MIDI-device state.
- **Required backend:** MIDI event model, device I/O, timing and project persistence; none exists in M1.
- **Current source:** The Studio route is available, but no piano-roll or MIDI support exists.
- **Verification:** Design complete/approved: yes, per supplied handoff. Prototype interaction complete: not verified. Source implementation: deferred. Automated/runtime/physical verification: N/A. Deferred: yes.
- **Manual requirements / limitations:** Requires MIDI timing/device behavior and physical controller verification before claims of support.

### Screen 08D-A — Studio Clip Launcher

- **Reference / asset:** `design/reference/SAYT-Stitch-v1/stitch_sayt_dj_audio_studio/sayt_studio_clip_launcher/screen.png` and `code.html`.
- **Workspace / target:** Studio clip launcher; deferred, target milestone not assigned.
- **Required frontend:** Clip/scene state, launch/queued feedback and empty/error states.
- **Required backend:** Quantized scheduling, clip playback, project persistence and bounded audio-thread commands; none exists in M1.
- **Current source:** The Studio route is available, but no clip-launcher controls or scheduling exist.
- **Verification:** Design complete/approved: yes, per supplied handoff. Prototype interaction complete: not verified. Source implementation: deferred. Automated/runtime/physical verification: N/A. Deferred: yes.
- **Manual requirements / limitations:** Scheduling accuracy and audio callback behavior require measured verification.

### Screen 08D-B — Studio Step Sequencer

- **Reference / asset:** `design/reference/SAYT-Stitch-v1/stitch_sayt_dj_audio_studio/sayt_studio_step_sequencer/screen.png` and `code.html`.
- **Workspace / target:** Studio step sequencer; deferred, target milestone not assigned.
- **Required frontend:** Step grid, pattern state, playback position and edit feedback.
- **Required backend:** Pattern model, timing/scheduling and project persistence; none exists in M1.
- **Current source:** The Studio route is available, but no step-sequencer controls or pattern scheduling exist.
- **Verification:** Design complete/approved: yes, per supplied handoff. Prototype interaction complete: not verified. Source implementation: deferred. Automated/runtime/physical verification: N/A. Deferred: yes.
- **Manual requirements / limitations:** Requires timing, persistence, and device/audio verification in its target milestone.

## Archive and interpretation

- Original package: `design/reference/exports/SAYT-Stitch-v1.zip`; extracted inventory and SHA-256 are recorded in `design/reference/README.md`.
- Each screen folder preserves `screen.png` and generated `code.html`; the original export also includes the design-system document and interactive-prototype specification.
- Generated HTML references remote assets and simulated/demo data. It is preserved as a design reference and is not imported as production UI.
- The Stitch specification's prototype interactions are not treated as complete SAYT functionality. “Implemented in source,” “automated tests passed,” “rendered in desktop,” and “verified on physical hardware” are separate states.
- Onboarding Screen 09 is absent from this archive and is not specified here.

## M1 verification boundary

The UI test suite uses static rendering and direct component callback checks; it does not exercise Tauri IPC or the native picker end to end. The `b74cee6` packaged walkthrough at 1282×832 verified DJ, Library browse/search/inspector, Deck A/B load, and Settings search using generated fixture WAVs; see [`VERIFICATION_EVIDENCE.md`](VERIFICATION_EVIDENCE.md). The native folder picker has opened, but owner-selected folder import and personal-library behavior remain open. The 1440×900 and narrow layouts, matched Stitch comparisons, keyboard/screen-reader coverage, device enumeration/recovery, and physical output checks also remain open. M1 stays **IN PROGRESS** until its CI and physical-device exit gates in `docs/REQUIREMENTS.md` pass.

**0.2.27 — 21 December 2026.** Reconciled packaged shell, Library, and Settings evidence with the recorded `b74cee6` walkthrough; kept user-selected folder import and device operations open.

**0.2.24 — 20 December 2026.** Clarified delegated token reconciliation and documented the explicit M1 acceptance gate before M2 in the roadmap and decision register.

## M4 offline import surfaces

BridgeWorkspace hosts the existing playlist and OpenSubsonic browsers and the
SourceCollectionsBrowser for typed Soundiiz collections. Serato and Traktor
use the existing playlist persistence. Smartlist definitions and evaluation
status are stored with their source snapshots. Soundiiz album, artist and
track entities have separate membership records in the existing catalog.
The native picker is the import boundary. No provider connection is added.
