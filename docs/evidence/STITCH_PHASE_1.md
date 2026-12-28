# Stitch Phase 1 review

**Status** Founder-approved; remaining physical and native checks deferred<br>
**Owner** SAYT redesign<br>
**Date** 2026-12-28<br>
**Version** 0.2.0

The latest scratch, MP3 and layout correction is recorded in
[Phase 1 scratch and deck verification](SAYT_PHASE_1_SCRATCH_VERIFICATION.md).
The earlier captures below predate that correction.

## Native evidence

The Windows Tauri application loaded the same existing local WAV into both decks through the native file picker. Both decks remained stopped. No physical playback or listening test was initiated. The displayed duration, sample rate and channel count were 7:13, 44.1 kHz and stereo.

| Capture                                                       | Observation                                                   |
| ------------------------------------------------------------- | ------------------------------------------------------------- |
| [Both waveforms](stitch-phase1-loaded-waveforms.jpg)          | Both decks display their loaded waveform.                     |
| [Both Large](stitch-phase1-loaded-jog-large.jpg)              | Both platters are visible in the shared display area.         |
| [A Small, B Large](stitch-phase1-jog-a-small-b-large.jpg)     | Independent size selection.                                   |
| [A Small, B Medium](stitch-phase1-jog-a-small-b-medium.jpg)   | Independent size selection.                                   |
| [Both Medium](stitch-phase1-jog-both-medium.jpg)              | Both Medium selections.                                       |
| [A Medium, B Small](stitch-phase1-jog-a-medium-b-small.jpg)   | Both sizes exercised on the opposite decks.                   |
| [1280 × 800 mixed modes](stitch-phase1-native-1280-mixed.jpg) | Deck A waveform, Deck B Large jog, compact mixer and catalog. |

The first six captures show the maximized native window at 1920 × 1032 screenshot pixels. The compact capture is 1282 × 832 including the window frame, corresponding to the configured 1280 × 800 client. Reloading Deck A with waveform mode selected retained that mode while Deck B stayed in jog mode. The mixer initially overflowed into the catalog at 1280 × 800. Its layout was corrected and the compact capture records the corrected result.

Approximate platter ring bounds measured from the maximized JPEG captures were 133 × 131 pixels for Small, 157 × 159 for Medium, and 185 × 183 for Large. Measurements use a two-pixel sampling grid and color thresholds, so they are approximate raster bounds. The platter, marker and hub remained centered in the observed captures.

The captures predate the latest deck-artwork addition. Catalog loads now carry the catalog title and artwork identity alongside the engine source identity. The existing local artwork command supplies embedded artwork when available. Direct picker loads without a catalog association show a neutral placeholder. Native visual verification of this addition remains pending.

## Remaining verification

- Test the actual native window at 1440 × 900 and a narrower supported desktop size. The user deferred further desktop interaction until later.
- Recheck loaded metadata, artwork and placeholder placement, mixed modes and all sizes after the artwork change. Capture fresh screenshots for founder inspection.
- Verify native jog seek behavior and restored waveform after switching back on the final build. The source routes a seek on pointer release or keyboard input for seekable tracks. Pointer movement only previews the position.
- No physical playback, audio quality, latency, scratch or hardware soak verification was performed.
- The selected reference is [the preserved Stitch image](../../.stitch/reference/2696436982312098664/2869aab137e5401f81fcd7cbb819ab39/2869aab137e5401f81fcd7cbb819ab39.jpg). Its 1280 × 1100 client size was not captured at full height on the available display.

## Engineering changes

The working tree contains 15 tracked modified files plus untracked source, documentation and evidence files. The earlier 17-file count does not describe the current working tree. The three pending primary-engineering files remain intact in `App.tsx`, `libraryPreparationMarkers.ts` and its test. No changes were staged or committed.

- `crates/sayt-engine/src/dsp.rs` adds a stereo color filter. Coefficients are prepared on the control side, and the callback uses fixed-size biquads. Tests check bypass and opposing passbands.
- `crates/sayt-engine/src/engine.rs` stores per-deck filter values, queues precomputed coefficients, and applies the filter in the existing audio path. One-time manual BPM sync validates track identities and pitch range, then queues a generation-bound seek and rate change. The shared seek helper cancels loop roll and deactivates a manual loop when seeking outside it. The callback uses fixed-size state.
- `apps/desktop/src-tauri/src/audio_service.rs` routes filter and sync requests through the existing control-side actor. `lib.rs` exposes the corresponding Tauri commands.
- `App.tsx`, the command registry, the catalog browser, tap tempo and the new stylesheet provide the shared display area, independent local view and size state, responsive grouping, and real command dispatch. The wheel currently seeks on release and does not implement scratch playback. Catalog artwork is displayed only when the presentation identity matches the current engine track.
- Tests cover loaded deck keys, single pitch control, view defaults, long labels, filter routing, sync dispatch, catalog and tap tempo behavior. Existing cue, loop, transport and pitch tests remain in the suites. The unrelated pending preparation-marker changes remain separate in the diff.
- Documentation and inventory record the design mapping, outstanding capabilities and verification. The reference folder is excluded from formatting.

## Checks

The following commands were run from the repository root on Windows.

| Command                                                 | Result                            |
| ------------------------------------------------------- | --------------------------------- |
| `cargo fmt --all --check`                               | Passed                            |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed                            |
| `cargo test --workspace`                                | Passed                            |
| `cargo check --workspace --all-targets --locked`        | Passed                            |
| `corepack pnpm lint`                                    | Passed                            |
| `corepack pnpm typecheck`                               | Passed                            |
| `corepack pnpm test`                                    | Passed, 187 tests across 23 files |
| `corepack pnpm build`                                   | Passed                            |
| `corepack pnpm format:check`                            | Failed, nine files reported       |

All nine formatting-warning files also fail Prettier at `HEAD`, as checked
against the original file contents. The shared `App.tsx` retains baseline
formatting differences. New standalone Phase 1 source and evidence documents
pass targeted Prettier checks. `git diff --check` passed.

Native verification and founder approval remain separate from automated test results.

## Boundary

Continuous sync, scratch, slip, key lock, monitoring, recording, per-deck meters and other represented controls remain tracked in the [implementation matrix](../STITCH_IMPLEMENTATION_MATRIX.md). Phase 1 is founder-approved, with physical and viewport checks still unverified. Phase 2 Library, Preparation and Bridge implementation is present but has not received founder acceptance; the founder authorized implementation to proceed while its native verification is deferred.

## Performance layout correction

The visualizer now has its own height allocation. At wide desktop widths,
performance controls sit alongside the wheel and pitch control. At compact
desktop widths, they sit below the deck controls. Only the performance content
scrolls when it exceeds its allotted space, leaving the mode switch visible.

Native inspection at the configured 1440 × 900 client showed Deck A's Small
wheel unchanged when switching between Roll / Jump and Hot Cue, while Deck B
retained Large. The maximized 1920 × 1032 screenshot also showed the same
Large wheel before and after switching to Loop. The [wide native capture](stitch-phase1-wide-performance.jpg)
shows the side-by-side layout with empty decks. These observations do not
verify loaded tracks or physical playback for this correction.
The capture predates the final wide-screen change to two columns of larger
hot-cue pads.

After the layout correction, `corepack pnpm lint`, `corepack pnpm typecheck`,
`corepack pnpm test` and `corepack pnpm build` passed. The frontend suite
reported 188 tests across 23 files. All four Rust commands in the Checks
table passed again. `corepack pnpm format:check` reported nine files.
Each of their `HEAD` versions also differed from Prettier output when checked
individually. The new stylesheet and the targeted standalone files passed
Prettier checks. `git diff --check` passed.
