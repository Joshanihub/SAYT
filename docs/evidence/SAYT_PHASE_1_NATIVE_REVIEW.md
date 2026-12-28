# Phase 1 native review

**Status** Founder-approved; remaining native checks are deferred.<br>
**Owner** SAYT project owner<br>
**Date** 2026-12-28<br>
**Version** 1.0

## Native evidence

The native Tauri development app was launched with a 1440 × 900 window
configuration. The captured window images are 1442 × 932 pixels including
Windows frame and title bar. Deck A loaded the local PCM WAV (7:13, 44.1 kHz,
stereo) and Deck B loaded the local MP3 (10:09, 48 kHz, stereo). Both showed
their actual filenames and waveform lanes. Both remained stopped at 0:00.
No Play control, platter gesture or output-device selector was used.

| Native view              | Screenshot                                                 |
| ------------------------ | ---------------------------------------------------------- |
| Both waveforms           | [1440 loaded waveforms](phase1-1440-loaded-waveforms.jpg)  |
| Both Large jog wheels    | [1440 loaded jog wheels](phase1-1440-loaded-jog-large.jpg) |
| A Small, B Large         | [Independent sizes](phase1-1440-jog-a-small-b-large.jpg)   |
| A Medium, B Large        | [Independent sizes](phase1-1440-jog-a-medium-b-large.jpg)  |
| A Medium, B Small        | [Independent sizes](phase1-1440-jog-a-medium-b-small.jpg)  |
| Both Medium              | [Both Medium](phase1-1440-jog-both-medium.jpg)             |
| Both Hot Cue             | [Hot Cue](phase1-1440-jog-both-hot-cue.jpg)                |
| A Loop, B Hot Cue        | [Loop](phase1-1440-jog-loop.jpg)                           |
| A Roll / Jump, B Hot Cue | [Roll / Jump](phase1-1440-jog-roll-jump.jpg)               |

The saved images show centered platters, separate deck controls and the
mixer between the decks. Pixel bounds of the colored rings in the captured
images were approximately 84–85 px for Small, 101–102 px for Medium and
117–118 px for Large. These are image measurements, including JPEG and color
threshold variation, rather than DOM measurements. The Large ring bounds
were unchanged across the captured Hot Cue, Loop and Roll / Jump states.
The Loop and Roll / Jump panels displayed internal scrollbars. The visible
1440 window showed no overlapping deck/mixer controls or whole-page scrollbar.
The lower controls in those panels were not individually exercised.

The [selected Stitch reference](../../.stitch/reference/2696436982312098664/2869aab137e5401f81fcd7cbb819ab39/2869aab137e5401f81fcd7cbb819ab39.jpg)
shows the same two-deck and central-mixer organization, lime/blue deck
accents and crate browser. The implemented deck uses the requested shared
waveform/platter switch. The reference shows simultaneous waveform and
platter, larger platters, channel meters and additional mixer controls.
The current view also retains the application's navigation rail and reports
only the available master meter. These differences remain visible in the
screenshots.

### Limits of the native review

- The 1280 × 800 native window was launched, but activation twice returned
  `user input was detected in this window; call get_window_state before continuing`.
  Desktop interaction stopped after the retry. No new 1280 capture was
  obtained. The [earlier 1280 mixed view](stitch-phase1-native-1280-mixed.jpg)
  predates this review and cannot establish current acceptance.
- A narrower supported window was not verified in this review.
- Direct file loads had no catalog presentation. The native view showed
  artwork placeholders. A real catalog artwork replacement and empty-deck
  transition remain to be inspected natively. Source inspection confirms
  the artwork request is keyed by catalog track ID, ignores responses after
  cleanup, and renders only for the matching ID. The frontend identity
  regression checks replacement and the placeholder.
- Deck A was switched through the performance tabs while Deck B remained on
  Hot Cue. Equivalent Deck B tab switching was not independently captured.
  Jump is grouped with Roll in this interface.
- Physical listening, latency, dropouts and device behavior remain for
  founder-authorized listening. No playback or audio-device change was made.

## Engine and format evidence

The five vinyl tests passed, covering forward/reverse sample reads while
paused, stationary silence and release, touch/release blending, boundaries
and stale updates, and simultaneous gestures through the mixer. The CDJ test
passed for playing bend and paused silent search. These tests exercise
deterministic PCM rendering and state transitions. They cannot establish
audible quality or device latency.

The native WAV and MP3 both rendered waveforms. The fixture test separately
passed for generated WAV, CBR MP3 and VBR MP3. The selected local MP3 and WAV
also passed the fixture test with 160/160 and 159/160 nonzero peaks,
respectively. The generated VBR fixture produced 123/160 nonzero peaks.
Local decoded sources reported seek, cue, loop, jog, scratch and pitch
capabilities. Oversized MP3 fallback and provider streams remain forward-only
for seek, cue, loop, jog and scratch. Time stretching is unavailable on
these paths. See the [scratch and capability report](SAYT_PHASE_1_SCRATCH_VERIFICATION.md)
for the source restrictions and callback design.

## Commands and results

Executed from the repository root.

| Command                                                                                                      | Result                                            |
| ------------------------------------------------------------------------------------------------------------ | ------------------------------------------------- |
| `cargo fmt --all --check`                                                                                    | Passed                                            |
| `cargo check --workspace --all-targets --locked`                                                             | Passed                                            |
| `cargo clippy --workspace --all-targets -- -D warnings`                                                      | Passed                                            |
| `cargo test --workspace`                                                                                     | 207 passed, 4 ignored                             |
| `corepack pnpm typecheck`                                                                                    | Passed                                            |
| `corepack pnpm lint`                                                                                         | Passed                                            |
| `corepack pnpm test`                                                                                         | 191 passed across 24 files                        |
| `corepack pnpm build`                                                                                        | Passed                                            |
| `corepack pnpm format:check`                                                                                 | Failed on the nine baseline paths below           |
| `git diff --check`                                                                                           | Passed                                            |
| `cargo test -p sayt-engine vinyl --locked -- --nocapture`                                                    | 5 passed                                          |
| `cargo test -p sayt-engine cdj --locked -- --nocapture`                                                      | 1 passed                                          |
| `cargo test -p sayt-engine local_audio_fixture_waveforms_and_capabilities --locked -- --ignored --nocapture` | Passed with generated and selected local fixtures |
| `cargo test -p sayt-engine local_mp3_identity_and_truncation --locked -- --ignored --nocapture`              | Passed with generated VBR                         |

The fixture commands require `SAYT_TEST_AUDIO` or `SAYT_TEST_MP3`
respectively. The nine formatting failures were also checked against each
file's HEAD content using Prettier with the file's resolved configuration.
All nine HEAD versions failed. No unrelated file was reformatted.

- `apps/desktop/src/App.tsx`
- `apps/desktop/src/BridgeWorkspace.tsx`
- `apps/desktop/src/libraryCandidateBeatgrid.test.ts`
- `apps/desktop/src/libraryCandidateBeatgrid.ts`
- `apps/desktop/src/libraryPhraseProposals.test.ts`
- `apps/desktop/src/libraryPhraseProposals.ts`
- `apps/desktop/src/OfflineOpenSubsonicBrowser.tsx`
- `apps/desktop/src/SourceCollectionsBrowser.tsx`
- `docs/DECISION_REGISTER.md`

## Complete working-tree summary

The branch remains `redesign/stitch-faithful`. No source files were changed
for this verification. The existing uncommitted work was preserved, including
the cue/loop command builder and its Deck A/B payload tests.

- `.prettierignore` and `Cargo.toml` retain formatting exclusions and
  development build configuration.
- `apps/desktop/src-tauri/src/audio_service.rs` and `lib.rs` connect
  asynchronous decoding, progress, cancellation and jog controls to the engine.
- `apps/desktop/src/App.tsx`, `App.test.tsx`,
  `commands/commandRegistry.ts`, `main.tsx` and `stitchPhaseOne.css`
  contain deck presentation, layout, command integration and tests.
- `apps/desktop/src/libraryPreparationMarkers.ts` and
  `libraryPreparationMarkers.test.ts` retain the validated cue/loop payload
  builder and both-deck tests.
- `apps/desktop/src/useDeckJog.ts` and `useDeckJog.test.ts` handle and
  test bounded pointer movement. `DjCatalogBrowser.tsx` and
  `DjCatalogBrowser.test.tsx` retain the catalog browser.
  `TapTempo.tsx` and `TapTempo.test.ts` retain tempo entry.
- `crates/sayt-decode/src/lib.rs` and `mp3.rs` expose decoded frames and
  validate MP3 frame boundaries.
- `crates/sayt-engine/src/decoder.rs`, `decode_progress.rs` and
  `disk_pcm.rs` handle PCM decoding, peak generation, progress and bounded
  storage. `engine.rs`, `dsp.rs`, `jog.rs` and `lib.rs` implement
  sample rendering, filtering and jog state.
- `docs/PROJECT_STATUS.md`, `REDESIGN_INTEGRATION_CONTRACT.md`,
  `REQUIREMENTS.md`, `STITCH_DESIGN_INVENTORY.md`,
  `STITCH_IMPLEMENTATION_MATRIX.md`, `runbook/dj-performance.md`,
  `evidence/STITCH_PHASE_1.md` and
  `evidence/SAYT_PHASE_1_SCRATCH_VERIFICATION.md` retain the design,
  requirements and prior verification record.
- `docs/evidence/stitch-phase-1-dj.jpg`,
  `stitch-phase1-jog-a-medium-b-small.jpg`,
  `stitch-phase1-jog-a-small-b-large.jpg`,
  `stitch-phase1-jog-a-small-b-medium.jpg`,
  `stitch-phase1-jog-both-medium.jpg`,
  `stitch-phase1-loaded-jog-large.jpg`,
  `stitch-phase1-loaded-waveforms.jpg`,
  `stitch-phase1-native-1280-mixed.jpg` and
  `stitch-phase1-wide-performance.jpg` are earlier evidence. This review
  adds the nine linked `phase1-1440-*.jpg` images and this report.

## Review gate

The founder approved Phase 1. Native 1280 and narrower verification, catalog
artwork replacement, and physical listening remain outstanding verification
items; they are not claims of a passed physical test. Phase 2 implementation
for Library, Preparation and Bridge has proceeded and remains unapproved until
founder inspection.
