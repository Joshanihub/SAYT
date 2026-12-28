# SAYT redesign integration contract

**Status:** ACTIVE technical baseline for the Stitch redesign<br>
**Owner:** SAYT main engineering agent<br>
**Date:** 2026-12-28<br>
**Version:** 0.1.0<br>
**Source baseline:** `9d7829f9340a42349f5811063d470a4dc4451de2`

This is a source-derived integration contract for the visual redesign. The
redesign may change presentation and layout while preserving the workspace
identifiers, component callbacks, native command payloads, persistence owners,
event lifecycle, source capabilities, and user-confirmed actions described
here. It does not grant permission to merge the redesign branch or alter
Tauri security controls.

The founder's feature-completeness mandate also requires engineering for
controls represented in the Stitch screens. Existing capability limits remain
the current baseline until real state and commands are implemented. Track new
work and its verification in `docs/STITCH_IMPLEMENTATION_MATRIX.md`.

The DJ view keeps wheel size and display mode in each deck's local UI state.
Vinyl mode sends deck-specific movement to the engine for sample rendering.
CDJ mode bends the motor during playback and searches silently while paused.
Keyboard arrows seek on seekable sources. Catalog loads
associate their title and existing `library_track_artwork` response with the
returned engine source identity. A different source cannot display that
presentation. Direct picker loads without a catalog association use the file
name and an artwork placeholder. The new `set_deck_color_filter` and
`sync_deck` commands return the existing mixer snapshot. Sync performs a
single alignment using manual BPM and a seekable target. Its source identities
are checked by the engine. The implementation remains uncommitted for
founder review.

## Application shape and navigation

`apps/desktop/src/main.tsx` mounts `App` from `App.tsx` under React StrictMode.
`App` owns the `MixerSnapshot`, output-device state, active `WorkspaceId`,
deck-load state, error state, focused deck, shortcut dispatch, queue hook, and
Studio arrangement hook. There is no router or shared Redux/Zustand store in
this path. `AppShell` renders the persistent navigation rail, global search,
engine/output status, global-player panel, and status footer. Navigation uses
`workspace.navigate` from `commands/commandRegistry.ts`.

The current `WorkspaceId` values and implementations are:

| Workspace   | Current source and functional boundary                                                                                                                                                          |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Home        | `HomeWorkspace.tsx`; quick access to the Library, decks, setup guide, and local queue. Receives live deck snapshots and load callbacks from `App`.                                              |
| DJ          | `DeckPanel` and `MixerConsole` in `App.tsx`; two deck panels plus the actual shared mixer state. It is not backed by a second audio engine.                                                     |
| Library     | `MusicLibrary.tsx`; local catalog browsing, selection, collections, metadata, waveform, favorites, queue and deck-load actions. The Bridge is a child view.                                     |
| Preparation | The same `MusicLibrary` component with `workspace="preparation"`; selected-track BPM, beatgrid, key, phrase and cue/loop review surfaces share the Library catalog identity.                    |
| Studio      | `StudioWorkspace.tsx` with `StudioArrangement.tsx`; current arrangement state is local WebView storage and exports through `studio_export_wav`. It is not a complete multitrack project engine. |
| Stage       | `StageWorkspace.tsx`; live two-deck snapshot, shared stop-both action, queue and load callbacks. It uses existing engine state.                                                                 |
| Connect     | `ConnectWorkspace.tsx`; output-device states and a route to Playlist Bridge. It does not currently provide general streaming-account connections or controller pairing.                         |
| Settings    | `SettingsWorkspace` and `AudioSettings` in `App.tsx`, plus `AppearanceSettings.tsx`; current audio, appearance, and keyboard-shortcut controls only.                                            |

`GlobalSearch.tsx` navigates to a catalog item or workspace. `GlobalPlayer` is
rendered by `AppShell`, but its transport acts on the currently focused deck;
the local queue in `PlayerQueue.tsx` stores catalog track IDs and loads a
selected item to that deck. Do not turn it into a separate audio player or
route without a separately approved engine/routing contract.

## Frontend state, reusable pieces, and interaction ownership

`App.tsx` is the owner of engine snapshots and native command dispatch. The
typed command vocabulary is `AppCommand` / `CommandPayloadMap` in
`commands/commandRegistry.ts`; the dispatcher maps these to Tauri `invoke`
calls and updates the shared snapshot. Keep deck IDs (`0 | 1`), track IDs, and
source capabilities intact when changing component props.

State and persistence currently have these owners:

| State                                                                                  | Owner and persistence                                                                                                                                 |
| -------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| Mixer, deck, device, load and engine connection                                        | `App` React state; authoritative low-frequency `MixerSnapshot` comes from Rust `AudioService`/`Engine`.                                               |
| Catalog, track identity, collections, metadata, saved waveform and preparation records | Rust `LibraryCatalog` SQLite database; frontend `MusicLibrary` keeps view, query, drafts, progress and selection state.                               |
| Player queue                                                                           | `usePlayerQueue` in `PlayerQueue.tsx`; localStorage key `sayt.player.queue.v1`, bounded to 500 unique track IDs. Queue entries are not audio buffers. |
| Studio arrangement                                                                     | `useStudioArrangement` in `StudioArrangement.tsx`; localStorage key `sayt.studio.arrangement.v1`, bounded clip/lane/time data.                        |
| Appearance, setup completion, shortcut overrides                                       | Their existing hooks/modules (`AppearanceSettings.tsx`, `SetupGuide.tsx`, and `App.tsx`) own their local WebView preferences.                         |
| Bridge source snapshots, local organization, matches and offline library records       | `LibraryCatalog` tables and `crates/sayt-library/src/bridge.rs`; do not create a second Bridge or track store in React.                               |

Reusable UI includes `MaterialIcon`, `LibraryTrackArtwork`,
`LibraryWaveformPreview`, `GlobalSearch`, `PlayerQueuePanel`, `DeckPanel`,
`MixerConsole`, and `CommandErrorBanner`. Screen components may be restyled or
recomposed if their accessible labels, value/status distinctions, event
callbacks, loading/disabled rules, and domain ownership remain intact. Keep
catalog querying, validation, matching, analysis, persistence, shortcut
dispatch, and engine capability decisions in their existing owners.

Keyboard input is registered by `App` and dispatched through
`commandRegistry.ts`. It is context-aware, ignores editable controls, and
shares commands with button actions. `ShortcutOverlay.tsx` exposes the current
bindings. Preserve native tab/keyboard operation, visible focus, screen-reader
names, `aria-current`, status/alert announcements, and reduced-motion
behavior; do not replace real controls with click-only visual elements.

## Tauri and Rust boundary

The frontend uses `@tauri-apps/api/core` `invoke` with command names and
camelCase argument objects. `apps/desktop/src-tauri/src/lib.rs` registers the
commands in `tauri::generate_handler!`, creates and manages `AudioService` and
`LibraryService` during Tauri setup, and owns native pickers and background
analysis jobs. Important command groups are:

- Engine/device: `list_devices`, `select_device`, `engine_snapshot`,
  `pick_track`, `load_library_track`, `load_prepared_marker`,
  `load_provider_track`, `set_playing`, `stop_track`, `stop_all`,
  `seek_track`, `set_deck_pitch`, `set_deck_control`, and `set_mixer`.
- Live DJ controls: `set_hot_cue`, `trigger_hot_cue`, `clear_hot_cue`, cue
  rename/color, loop in/out/size/release, manual BPM, beat jump, and loop roll.
- Catalog and preparation: `library_tracks`, folder/collection commands,
  native scan start/cancel/status, waveform, BPM analysis/correction,
  beatgrid analysis/review, key preparation/correction, phrase preparation and
  proposal review, marker preparation and suggestion review, manual phrase
  sections, and manual cue/loop CRUD.
- Bridge: local format imports, Audius metadata import and matching, playlist
  browse/edit/reorder/copy/match operations, Source Collections, and the
  separate offline OpenSubsonic library commands.
- Studio: `studio_export_wav`.

The native database lives under Tauri's app-local data directory at
`music-library-v1/music-library.sqlite3`. `LibraryCatalog` in
`crates/sayt-library/src/lib.rs` owns SQLite access and migrations (current
schema version 14). It stores content-addressed catalog tracks and file
locations, collections, user metadata, analysis records, and preparation
annotations. It performs bounded page queries, native-root scanning, source
identity checks, migration and backup. The UI passes a catalog track ID to
analysis/load commands; it must not send an arbitrary filesystem path to
analysis or deck-load commands. Native pickers remain the boundary for root and
track selection.

`AudioService` in `apps/desktop/src-tauri/src/audio_service.rs` accepts
bounded synchronous commands and owns the engine actor thread. The actor
dispatches controls to `sayt-engine::Engine`; the CPAL callback consumes its
bounded audio command queue. `sayt-engine` owns deck generations, source
capabilities, mixer snapshots, and callback DSP. Keep network access, file
access, decoding, database work, allocation, logging, locks, and UI/Tauri work
out of the real-time callback. Audio buffers do not cross Tauri IPC.

Local PCM WAV, local MP3, and Audius streams have distinct capabilities in
`DeckCapabilities`. `sayt-engine/src/provider.rs` currently registers Audius
for public provider-stream playback; `sayt-engine/src/stream.rs` owns bounded
per-source producer/consumer buffers and network/decoder workers. The frontend
uses `audiusMetadata.ts` and `BridgeWorkspace.tsx` to search/import Audius
metadata, review matches, and request a provider load. This does not make
Spotify, Apple Music, TIDAL, or YouTube Music stream providers. Their supported
Bridge paths are import/export metadata paths only; preserve each source's
unresolved and loadability state.

## Bridge, Library, and Preparation data flow

`MusicLibrary` calls `library_tracks` with a typed `TrackQuery`, displays a
`TrackPage`, and binds asynchronous results and actions to the selected
catalog track ID. Folder registration and scans originate in the native
picker. Track metadata/artwork and track loadability are read from the local
catalog; file metadata edits update SAYT-owned catalog data without rewriting
the source file.

`BridgeWorkspace.tsx` owns Bridge view state and invokes `bridge_*` commands.
`crates/sayt-library/src/bridge.rs` owns provider/source snapshots and local
playlist organization. Current file/import formats include rekordbox XML,
Traktor NML/Smartlists, Serato crates, Apple Music XML, Spotify export JSON,
YouTube Music CSV, Soundiiz TIDAL exports, and the SAYT interchange CSV.
Imports preserve source entries while local rename, order, notes, hidden state,
extra tracks, and matching remain SAYT-owned. Audius playlist metadata can be
imported and searched; this is distinct from its separately authorized stream
load path. Offline OpenSubsonic browsing is an imported local snapshot. The
current UI explicitly describes account connections as unavailable.

The shared waveform is `LibraryWaveformPreview.tsx`; it receives saved bounded
waveform peaks and overlays manual and proposal state. Analysis controls are
`AutomaticBeatgridControls.tsx`, `AutomaticKeyControls.tsx`,
`AutomaticPhraseControls.tsx`, and `AutomaticMarkerControls.tsx`. Their
frontend domain validators/types are in `libraryCandidateBeatgrid.ts`,
`libraryMarkerSuggestions.ts`, `libraryPhraseProposals.ts`,
`libraryPreparationMarkers.ts`, `libraryPhraseSections.ts`, and
`libraryTempo.ts`. Rust analysis and persistence live in the corresponding
`*_analysis.rs` / `*_catalog.rs` modules and `LibraryCatalog`.

Manual records (`PhraseSection`, `PreparationCuePoint`,
`PreparationLoopRegion`) remain distinct from automatic phrase proposals and
cue/loop `MarkerSuggestion` records. Review/edit/reject persists against the
analysis record. Accepting a proposal invokes existing manual validation and
creates a manual preparation record; it does not set a live Hot Cue, start a
deck loop, seek, change tempo, or touch the mixer. A separate explicit
user-selected deck action is available for saved manual cue/loop records:
`MusicLibrary.sendPreparationMarker` calls the `App` callback, then Tauri
`load_prepared_marker`, which resolves the catalog item and loads it at the
cue position or loop region. Preserve the stopped-load behavior and live
engine generation checks.

## Progress events, permissions, and failure states

The native event names and frontend consumers are:

| Event                           | Consumer                        |
| ------------------------------- | ------------------------------- |
| `library-scan-progress`         | `MusicLibrary.tsx`              |
| `library-bpm-analysis-progress` | `MusicLibrary.tsx`              |
| `library-key-progress`          | `AutomaticKeyControls.tsx`      |
| `library-phrase-progress`       | `AutomaticPhraseControls.tsx`   |
| `library-marker-progress`       | `AutomaticMarkerControls.tsx`   |
| `library-beatgrid-progress`     | `AutomaticBeatgridControls.tsx` |

Components call Tauri `listen` in effects, guard late callbacks with a mounted
flag, and call the returned unlisten function on cleanup; if an async listener
registration completes after unmount, they immediately unregister it. Native
commands also expose progress/status or result commands, and selected views
poll status as fallback. A visible progress update therefore does not by
itself prove which transport delivered it.

`apps/desktop/src-tauri/capabilities/main.json` is scoped to window label
`main` and grants only `core:event:allow-listen` and
`core:event:allow-unlisten`. Do not add `core:event:default`, emit, emit-to,
permissions for other windows, or alternate capabilities without explicit
founder approval. `tauri.conf.json` retains the existing main window; the
capability is not a UI API to change.

Preserve distinct loading, empty, partial, error, disabled, cancellation,
stale-source, unsupported-format, unavailable-provider, offline, missing-file,
and progress states. `MusicLibrary` has catalog/scan states, bounded queries,
analysis progress and cancellation. `BridgeWorkspace` distinguishes no match,
missing local files, unsupported deck format, provider results and match
review. The Home/Connect surfaces distinguish device-list loading, empty,
failure, selected-but-missing, and output error. Existing user-facing errors
and accessible status/alert roles are part of the interface contract.

## Screen change rules and interface history

| Surface                 | Presentation may change                                            | Preserve                                                                                                                                                                     |
| ----------------------- | ------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Global shell            | Rail/header arrangement, spacing, surfaces and responsive geometry | `WorkspaceId`, navigation dispatch, search callbacks, device state, engine status, shortcuts, player/deck ownership and accessible semantics.                                |
| DJ                      | Deck/mixer grouping and visual hierarchy                           | Two independent `DeckSnapshot`s, source-specific disabled controls, typed deck commands, focused-deck selection, current hot-cue/loop/BPM limits.                            |
| Library and Preparation | Browse, inspector and timeline composition                         | Catalog query/selection identity, `MusicLibraryProps`, Bridge entry, validation, progress lifecycle, separate manual/proposed annotation records, explicit deck-load action. |
| Studio                  | Arrangement and mixer presentation                                 | `StudioWorkspace` callbacks, `StudioArrangement` state ownership and export command; disclose the current arrangement model's limits.                                        |
| Stage                   | Performance layout                                                 | Same two-deck/mixer snapshot, queue behavior, loading/disabled states, and `mixer.stopAll` semantics.                                                                        |
| Connect and Settings    | Grouping and visual controls                                       | Existing device and appearance/shortcut owners; do not imply unsupported account, routing, plugin, controller or provider capabilities.                                      |

No functional interface was changed by this document. Subsequent changes to a
callback, command name/payload, event name, persisted model, capability, or
source/transport semantics must update this contract with previous/new
interfaces, reason, compatibility impact, tests, and the implementing commit.

## Baseline gaps that must remain visible

- Streaming account authentication/synchronization for Spotify, Apple Music,
  TIDAL and YouTube Music is not implemented by the current import formats.
- The app has an Audius stream path and local MP3/WAV paths; it must not claim
  other providers support deck playback unless their engine source exists.
- Studio is an early arrangement/export slice, not the complete project graph,
  multitrack mixer, instrument or controller workflow.
- Stage and Connect expose only implemented engine/device and Bridge actions;
  their presence in navigation does not imply the full roadmap capabilities.
- Analysis scores are versioned heuristics. Synthetic tests establish
  deterministic code behavior, not representative-music accuracy.
- Real-audio, device, accessibility, founder-acceptance, packaging and CI
  evidence remain separate gates and must not be inferred from this contract.
