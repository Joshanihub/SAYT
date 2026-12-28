# Phase 1 scratch and deck verification

**Status** Phase 1 founder-approved; physical listening remains unverified<br>
**Owner** SAYT project owner<br>
**Date** 2026-12-28<br>
**Version** 1.0

## Scope and result

Phase 1 source and evidence were preserved on `redesign/stitch-faithful` in
the local-only checkpoint `1ffc3fc70e7195deb97af63ec50e93b0988f2732` before
Screen 05 work began. This review records Phase 1 status at that preserved
source boundary. The checkpoint was not pushed or merged. Phase 2 native
workflow verification and founder approval remain open.

The engine and automated checks cover the new local scratch path. Native
loaded-track visual acceptance remains incomplete. No physical listening,
output-device selection or audio-quality sign-off was performed.

## Scratch signal path

The previous wheel handled pointer movement as a preview and sent a seek on
release. The callback's ordinary motor path returned silence for a paused
deck, and local scratch capability was disabled. Thus the interaction never
provided a moving sample read to the mixer.

The wheel now captures the pointer, unwraps angular deltas, accumulates a
bounded offset and publishes deck-specific updates. The Tauri command checks
track identity and generation, and the control thread rejects stale gesture
sequences. The callback reads the latest atomic mailbox state per buffer.
Vinyl mode reads and interpolates PCM at the moving position, applies bounded
rate-dependent filtering, EQ, color filter and deck gain, then uses the
existing crossfader and master output. A short transition and motor-rate
smoothing handle touch and release. A stationary platter falls silent.
CDJ mode bends the motor while playing and searches silently while paused.
Pointer cancellation, lost capture, blur and a watchdog end the gesture.

The callback does not read disk files. Long-track cache misses return silence
until the worker fills the requested block. The bounded cache and transition
algorithm have not been validated by listening under real device load.

## Local audio and capabilities

MP3 detection uses the file extension, and the Layer III decoder validates the
decoded format. The decoder produces PCM on a blocking worker. Short tracks
retain PCM in memory. Longer MP3 files spill to a temporary, bounded PCM cache
with a random-access worker. Peak analysis publishes 160 bins to the deck
snapshot. Peaks are rebuilt on load and retained in the loaded track. The
temporary PCM file is removed on normal retirement. The deck path does not
persist those peaks between loads.

Local MP3 content previously used an identity prefix rejected by hot-cue
persistence. It now uses a SHA-256 content identity. Identical encoded files
at different paths share an identity. A partial final Layer III frame is
rejected. Decoding and analysis support cancellation.

| Source                        | Seek | Cue | Loop | Jog | Scratch | Pitch     |
| ----------------------------- | ---- | --- | ---- | --- | ------- | --------- |
| Local PCM WAV                 | Yes  | Yes | Yes  | Yes | Vinyl   | Varispeed |
| Locally decoded MP3           | Yes  | Yes | Yes  | Yes | Vinyl   | Varispeed |
| MP3 over 512 MiB encoded size | No   | No  | No   | No  | No      | Varispeed |
| Provider stream               | No   | No  | No   | No  | No      | Varispeed |

The oversized MP3 fallback and provider streams use forward-only playback.
The capability disclosure explains the restriction. Local PCM cache storage
is capped at 2 GiB. Time stretching is unavailable for these paths.

Engine fixture checks used a generated 12-second WAV, a 128 kbps CBR MP3,
and a VBR MP3 with varying frame bitrates. Each produced nonzero peaks and
passed seek and capability checks without starting playback. Five existing
local files also passed, including four CBR MP3s and one WAV. Their durations
ranged from approximately 290 to 610 seconds. The generated VBR fixture also
passed content-identity and truncated-final-frame checks.

## Layout and native inspection

Each deck retains its own display and size state. The visualizer has a fixed
height at a given viewport size, including the wide layout. Performance panels
occupy their own slot and scroll internally when needed. Catalog artwork
remains keyed to the loaded engine identity, and stale image responses are
discarded.

The native 1280 × 800 window was observed with empty decks and during an
actual local MP3 load. The first MP3 load exposed the identity problem fixed
above. A maximized empty-deck window was also observed. A 1440 × 900 native
launch succeeded, but the capture tool returned an unrelated foreground
window. Desktop input was also detected during earlier interaction attempts.
Further interaction was stopped to avoid interfering with the user.

No new loaded-track screenshots were captured. The existing screenshots in
this directory predate the latest scratch and fixed-slot changes and cannot
establish acceptance. Native loaded artwork, all tab/size combinations,
1440 × 900, 1280 × 800 and a narrower supported window still need inspection.
The earlier native observations do not establish final layout acceptance.

## Verification

Run from the repository root on Windows.

| Command                                                 | Result                                 |
| ------------------------------------------------------- | -------------------------------------- |
| `cargo fmt --all --check`                               | Passed                                 |
| `cargo check --workspace --all-targets --locked`        | Passed                                 |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed                                 |
| `cargo test --workspace`                                | Passed, 207 tests, 4 ignored           |
| `corepack pnpm typecheck`                               | Passed                                 |
| `corepack pnpm lint`                                    | Passed                                 |
| `corepack pnpm test`                                    | Passed, 191 tests across 24 files      |
| `corepack pnpm build`                                   | Passed                                 |
| `corepack pnpm format:check`                            | Nine baseline paths require formatting |
| `git diff --check`                                      | Passed                                 |

The nine baseline paths are `App.tsx`, `BridgeWorkspace.tsx`,
`libraryCandidateBeatgrid.test.ts`, `libraryCandidateBeatgrid.ts`,
`libraryPhraseProposals.test.ts`, `libraryPhraseProposals.ts`,
`OfflineOpenSubsonicBrowser.tsx`, `SourceCollectionsBrowser.tsx`, and
`docs/DECISION_REGISTER.md`. The HEAD version of each also fails Prettier.
The shared App file remains unformatted. Unrelated files were left untouched.

The fixture commands were
`cargo test -p sayt-engine local_audio_fixture_waveforms_and_capabilities --locked -- --ignored --nocapture`
with `SAYT_TEST_AUDIO` set to the local fixture list, and
`cargo test -p sayt-engine local_mp3_identity_and_truncation --locked -- --ignored --nocapture`
with `SAYT_TEST_MP3` set to the generated VBR file. Both passed. The
workspace test run ignores these opt-in tests.

## Working-tree file summary

The following includes earlier uncommitted work as well as the current
correction. The cue/loop command builder and both-deck payload tests remain in
place.

- `Cargo.toml` and `.prettierignore` retain workspace configuration and
  formatting exclusions. Development profiles optimize the local decoder.
- `apps/desktop/src-tauri/src/audio_service.rs` and `lib.rs` dispatch jog
  updates, decode away from the control actor, report progress and cancel loads.
- `apps/desktop/src/App.tsx`, `App.test.tsx`,
  `commands/commandRegistry.ts`, `main.tsx` and `stitchPhaseOne.css` contain
  the deck layout and command integration.
- `apps/desktop/src/useDeckJog.ts` and `useDeckJog.test.ts` implement and test
  pointer movement and bounded publication.
- `apps/desktop/src/libraryPreparationMarkers.ts` and
  `libraryPreparationMarkers.test.ts` preserve the preparation command
  builder and Deck A/B payload coverage.
- `apps/desktop/src/DjCatalogBrowser.tsx`, `DjCatalogBrowser.test.tsx`,
  `TapTempo.tsx` and `TapTempo.test.ts` retain the existing browser and
  tempo controls.
- `crates/sayt-decode/src/lib.rs` and `mp3.rs` expose decoded frames and
  validate Layer III frame boundaries.
- `crates/sayt-engine/src/decoder.rs`, `decode_progress.rs` and
  `disk_pcm.rs` handle local decoding, cancellation, peaks and bounded
  random-access storage.
- `crates/sayt-engine/src/engine.rs`, `dsp.rs`, `jog.rs` and `lib.rs`
  connect the actual sample renderer, mixer and jog mailbox.
- `docs/PROJECT_STATUS.md`, `REDESIGN_INTEGRATION_CONTRACT.md`,
  `REQUIREMENTS.md`, `STITCH_DESIGN_INVENTORY.md`,
  `STITCH_IMPLEMENTATION_MATRIX.md`, `runbook/dj-performance.md` and
  `evidence/STITCH_PHASE_1.md` retain the redesign record and instructions.
- Earlier evidence images remain under `docs/evidence`. They cover earlier
  iterations and have not been refreshed for this correction.

## Remaining acceptance

The founder approved Phase 1. Real loaded-track checks at the deferred window
sizes and physical listening remain outstanding. The founder can assess scratch
quality, latency and dropouts under an explicitly authorized output session.
Phase 2 implementation may continue, but its own acceptance remains pending.
