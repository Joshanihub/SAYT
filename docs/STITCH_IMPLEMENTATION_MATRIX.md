# Stitch implementation matrix

**Status** PROPOSED<br>
**Owner** SAYT project owner<br>
**Date** 2026-12-28<br>
**Version** 0.2.0

The design inventory identifies the original assets and dimensions. The groups
below track feature work against those screens. A source mapping identifies the
current integration point or the owner that needs to be created. Pending work
remains in scope. Owner acceptance is recorded only after explicit inspection;
the founder has authorized continued implementation while native inspection is
deferred.

| Stitch screen ID                                            | Components and workflows                                                                                  | Current support and engineering required                                                                                                                                                                                                                                                                                                                                                                                                               | Source / test evidence                                                                                                                           | Runtime / visual status                                                                                                              | Status                                     |
| ----------------------------------------------------------- | --------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------ |
| `2869aab137e5401f81fcd7cbb819ab39` DJ performance           | Shell, navigation, decks, waveforms, transport, pitch, pads, loops, beat jump, mixer, color filter, crate | Phase 1 founder-approved. Transport, EQ, cue and loop commands, native color filter, tap tempo and one-time manual grid sync are present. Jog wheels offer independent sizing, Vinyl sample rendering and CDJ bend/search. Physical listening and remaining native checks are deferred. Continuous sync, slip, key lock, monitoring, recording, channel meters, crossfader curves and other represented controls remain open for their planned slices. | `App.tsx`, `stitchPhaseOne.css`, `DjCatalogBrowser.tsx`, `TapTempo.tsx`, `crates/sayt-engine/src/engine.rs`, `dsp.rs`; frontend and engine tests | Loaded WAV and mixed modes have prior native screenshots; target-size/artwork checks remain deferred in `evidence/STITCH_PHASE_1.md` | Founder-approved; future work open         |
| `938775682cc341f4891e479b0a523735` alternate DJ performance | Alternate deck, mixer and browser composition                                                             | Separate design resource. Compare differences against selected screen and resolve shared controls during DJ phase.                                                                                                                                                                                                                                                                                                                                     | `App.tsx`, `stitchPhaseOne.css`; visual checks pending                                                                                           | Comparison pending                                                                                                                   | Pending                                    |
| `e1a5ada2c490426781a27caf39fc791f` library                  | Catalog, search, filters, collections, track details, deck loading, metadata                              | Partial. Reuse catalog and picker, add missing represented workflows and persistence.                                                                                                                                                                                                                                                                                                                                                                  | `MusicLibrary.tsx`, library Rust commands and catalog; existing library tests                                                                    | Native comparison pending                                                                                                            | Pending                                    |
| `d396566b617a4adda288b7c103ae3dab` bridge                   | Source selection, imports, playlists, matching, organization                                              | Partial. Reuse Bridge catalog ownership and published integration capabilities.                                                                                                                                                                                                                                                                                                                                                                        | `BridgeWorkspace.tsx`, `crates/sayt-library/src/bridge.rs`; Bridge tests                                                                         | Native comparison pending                                                                                                            | Pending                                    |
| `ca6a9be5cc3045b58215b83f699b1a5b` preparation              | Waveform, analysis, beatgrid, key, phrases, cue/loop review                                               | Partial. Reuse validated proposal and manual-record workflows, keep live deck state separate.                                                                                                                                                                                                                                                                                                                                                          | `MusicLibrary.tsx`, `LibraryWaveformPreview.tsx`, `Automatic*Controls.tsx`, library analysis modules; preparation tests                          | Native comparison pending                                                                                                            | Pending                                    |
| `b309c2b48d524c90a82c0bb629030aa7` audio settings           | Device selection, audio configuration, status and recovery                                                | Implemented against live support: output selection through the existing command, refresh/retry, explicit no-selection/error states, and engine master peak. Unsupported sample-rate, buffer, input, cue-routing, test-tone and hardware-latency controls are labeled unavailable.                                                                                                                                                                      | `AudioSettings` in `App.tsx`, `audio_service.rs`, `engine.rs`; `App.test.tsx` selection and meter regressions                                    | Automated checks pass; native interaction and hardware output remain deferred                                                        | Implemented; owner acceptance not recorded |
| `c748d504d9b24ae6af88643341a47adc` appearance               | Theme, customization, keyboard preferences                                                                | Implemented existing persisted Carbon/Midnight/Graphite themes, Lime/Ice/Amber accents and reduced-motion setting in a settings panel styled to the Stitch visual language. Prototype-only OLED, artwork-reactive and hardware tuning controls are not represented as working options.                                                                                                                                                                 | `AppearanceSettings.tsx`, `appearance.css`, `AppearanceSettings.test.tsx`, settings search tests                                                 | Automated checks pass; native preview and restart-persistence checks remain deferred                                                 | Implemented; owner acceptance not recorded |
| `62fc56f70b7e4f95b6ddd0bd70bf8bf7` sampler                  | Sample slots, triggering, remix controls                                                                  | Missing dedicated sampler state and audio processing. Define bounded engine commands and persistence.                                                                                                                                                                                                                                                                                                                                                  | New implementation and tests pending                                                                                                             | Comparison pending                                                                                                                   | Pending                                    |
| `56621d7d38864597ba73fcee29e9ae29` effects rack             | Effect selection, parameters, routing, bypass                                                             | Missing dedicated effects processing and controls. Extend existing audio engine with bounded processing.                                                                                                                                                                                                                                                                                                                                               | New implementation and tests pending                                                                                                             | Comparison pending                                                                                                                   | Pending                                    |
| `65ff384da0c7400eb9c0afdcd763dcd2` arrangement              | Timeline, clip editing, playback, export                                                                  | Partial. Existing local arrangement and WAV export. Extend the represented timeline and editing behavior.                                                                                                                                                                                                                                                                                                                                              | `StudioArrangement.tsx`, `StudioWorkspace.tsx`, `studio_render.rs`; studio tests                                                                 | Native comparison pending                                                                                                            | Pending                                    |
| `68e8641b059b45fe8daa6d68e6966919` mixing console           | Channels, routing, meters, EQ, faders                                                                     | Partial. Reuse shared mixer where applicable and implement missing channels and routing.                                                                                                                                                                                                                                                                                                                                                               | `App.tsx`, `engine.rs`, `dsp.rs`; mixer and engine tests                                                                                         | Comparison pending                                                                                                                   | Pending                                    |
| `3be38bdf12684f09bf81b3f24b341e85` piano roll               | MIDI notes, editing, transport, instruments                                                               | Missing MIDI editing and instrument playback. Requires real project state and playback integration.                                                                                                                                                                                                                                                                                                                                                    | New implementation and tests pending                                                                                                             | Comparison pending                                                                                                                   | Pending                                    |
| `881c34d82e824eb985b4e1be93c81698` clip launcher            | Clip slots, launch, stop, scenes, quantization                                                            | Missing clip-launch state and scheduling. Integrate with Studio playback.                                                                                                                                                                                                                                                                                                                                                                              | New implementation and tests pending                                                                                                             | Comparison pending                                                                                                                   | Pending                                    |
| `fa7152f9822143c89dc564284be87220` step sequencer           | Steps, patterns, timing, playback                                                                         | Missing pattern editing and scheduling. Integrate with instrument playback and project persistence.                                                                                                                                                                                                                                                                                                                                                    | New implementation and tests pending                                                                                                             | Comparison pending                                                                                                                   | Pending                                    |

The prototype document `775394f299064783af58776333b56f58` supplies design intent.
The image resource `7463512031204004230` has no exposed screen association.
Neither is a separate application screen. Verify each feature group against its
original HTML and screenshot before marking it complete.

## Phase 2 implementation and evidence

The connected Stitch screens were retrieved for Library
(`e1a5ada2c490426781a27caf39fc791f`), Preparation
(`ca6a9be5cc3045b58215b83f699b1a5b`) and Bridge
(`d396566b617a4adda288b7c103ae3dab`). The source HTML and screenshots are
under `.stitch/reference/2696436982312098664/mcp/screens/` on this machine.

| Screen      | Design and implementation                                                                                                                                                                                                                                                                                        | Verification boundary                                                                                                                                                                                                              |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Library     | Quick access, folders, crates and playlists link to catalog queries and management. The table shows artwork, title, album, BPM, key, duration, status and deck actions. Search and sorting use the existing paged query. Visible rows use a bounded window and artwork reads use a bounded cache.                | Frontend rendering and row-window/cache tests run. Native artwork replacement and visual comparison remain pending.                                                                                                                |
| Preparation | The track browser can be collapsed after selection. The selected track owns the waveform, BPM, key, grid, phrase and marker controls. WAV and MP3 share the offline decoded-sample analysis path. Existing manual and proposal review storage remains separate from live deck state.                             | Synthetic CBR/VBR and WAV analysis and catalog persistence tests run. Native layout and interaction review remain pending. Analysis is bounded to 512 MiB and 32,000,000 frames.                                                   |
| Bridge      | Source navigation, paged entry review and an inspector use the existing Bridge catalog. File imports stage a parsed snapshot and show match counts and prior imports before confirmation. Audius link imports also require confirmation. Ambiguous and weak metadata matches remain available for manual review. | Catalog tests cover preview without persistence, confirmation, ordering, reimport and manual resolution. Native picker and visual review remain pending. Existing Soundiiz and offline source browsers retain their own workflows. |

Previously indexed MP3 entries may need a folder rescan to recalculate their
stored load capability. The file preview reports the current catalog match
counts. A later catalog change can alter the matches at confirmation time.
Native workflow interaction remains deferred. Three authentic screenshots
exist, but show only the DJ shell, an empty catalog, or a WAV already on Deck A;
they do not verify Library, Preparation, or Bridge. The computer-use helper
failed before execution with Windows error 3 while writing kernel assets. A
later accessibility invocation was followed by development-session exit `-1`;
the cause is unknown. The detailed checklist is in
[`SAYT_PHASE_2_REVIEW.md`](evidence/SAYT_PHASE_2_REVIEW.md) under
**Deferred Native Verification — Computer Use Unavailable**. Phase 2 remains
unapproved. Founder authorization now allows implementation to continue without
claiming native acceptance.

## Phase 3 — Settings and Appearance

Screen 05 Audio & Device Settings now exposes the real output-device selector,
refresh/retry actions, current selection/error state and engine master peak.
The peak is an application signal-chain reading, not hardware telemetry. Manual
sample-rate/buffer selection, input/DVS, headphone or multichannel routing, a
test tone and measured hardware latency remain unavailable. Screen 06
Appearance & Customisation carries forward the actual persisted theme, accent
and reduced-motion controls. Neither screen claims the prototype's simulated
devices or effects.

Frontend tests, lint, typecheck and production build passed at the Phase 3
checkpoint. Repository-wide format checking reports the six baseline paths,
including `App.tsx`; the new stylesheet and test files were checked separately.
Native navigation, live device selection, appearance restart persistence, and
physical output remain under **Deferred Native Verification — Computer Use
Unavailable**. No explicit Phase 3 owner acceptance is recorded; implementation
continued under the founder's direct authorization. Phase 2 remains unapproved.

## Phase 4 — Home, Stage, and Studio base slice

Home retains its existing local-catalog summary, current deck and queue state,
setup entry point, and workspace navigation. No one-to-one Stitch DESIGN
resource exists for Home. Automated coverage checks its loading/session state
and navigation callbacks.

Stage remains a view over the existing two-deck transport, shared mixer, and
local queue. It now uses the output label already resolved by `App.tsx`,
normalizes non-finite/out-of-range mixer values, bounds deck progress/time,
and uses the base workspace lime/cyan accents. Tests cover the human output
label, current command payloads, queue removal only after a successful load,
and invalid telemetry.

Studio remains the existing two-deck mixer with local arrangement and WAV
export. Its engine meter is finite-safe and its labels describe application
signal state. Export tests verify that muted clips are excluded and that an
arrangement with no audible clips cannot export. No advanced Studio or Stage
engine capability is claimed.

Phase 4 automated verification and its exact modified-file inventory are in
[`SAYT_PHASE_4_REVIEW.md`](evidence/SAYT_PHASE_4_REVIEW.md). Native navigation,
viewport comparison, packaged-runtime checks, and physical output remain
deferred. M1 is still active; its owner-only physical verification remains a
release blocker. M2 and advanced Studio work remain behind their roadmap
dependencies.

## Change record

- **0.2.0 — 2026-12-28:** recorded the implemented Phase 4 base slice and current automated/native verification boundary.
- **0.1.0 — 2026-12-28:** created the screen-to-source implementation matrix from the Stitch inventory and existing application integrations.
