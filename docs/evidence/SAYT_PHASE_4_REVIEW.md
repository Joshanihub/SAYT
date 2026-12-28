# SAYT Phase 4 review — Home, Stage, and Studio base slice

**Status:** Source changes and frontend verification recorded; native visual and workflow verification deferred.<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-28<br>
**Branch:** `redesign/stitch-faithful`<br>
**HEAD:** `1ffc3fc70e7195deb97af63ec50e93b0988f2732` (unchanged; work remains uncommitted)

## Phase boundary

Phase 4 is the fourth slice in `STITCH_DESIGN_INVENTORY.md`: Home, Stage, and
Studio. It is not Master Roadmap milestone M4. The master roadmap still has M1
active; M2 waits for owner M1 acceptance, while M6/M7 Studio expansion and M8
Stage/Connect capabilities are later dependency-gated work. This phase stays
inside the existing local two-deck base release.

Home has no one-to-one Stitch DESIGN resource. Its existing local-catalog
summary, current deck and queue state, setup entry point, and workspace
navigation are retained. Stage continues to use the existing two deck
transports, shared mixer, and local queue. It now displays the resolved output
label instead of an opaque device ID and normalizes invalid/out-of-range
telemetry, progress, and times before rendering. Stage deck accents use the
existing lime/cyan workspace identity. Studio keeps the current two-deck mixer
and local arrangement/WAV export; meter values are normalized and labels
describe the application master signal without implying new routing.

No Rust/audio-engine changes, new commands, MIDI playback, clip launcher,
sequencer, FX rack, sampler, or advanced Stage feature were added. The existing
cue/loop command-builder integration was not edited in this slice. The Home and
Studio arrangement implementations were not changed; their existing behavior
received regression coverage.

## Test coverage reconciliation

The Phase 3 review's 203 tests across 28 files are a historical checkpoint and
already cover the Settings output selection/no-selection/meter regressions and
Appearance settings tests. The current tree adds nine frontend test cases:

- `App.test.tsx`: one finite-safe Studio master-meter regression.
- `HomeWorkspace.test.tsx`: two loading/session and workspace-navigation tests.
- `StageWorkspace.test.tsx`: four output-label/transport, invalid-value,
  out-of-range boundary, and successful queue-load tests.
- `StudioArrangement.test.tsx`: two muted-clip export and no-audible-clip
  gating tests.

The Stage component tests do not replace a native route/layout test; the App
prop wiring is typechecked, while the real native output label and view remain
deferred. CSS alignment, clipping, and screenshots are also not proved by these
render-level tests.

## Automated verification

| Command                                                                                                                                                   | Result                                                                                    |
| --------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| `corepack pnpm --dir apps/desktop exec vitest run src/HomeWorkspace.test.tsx src/StageWorkspace.test.tsx src/StudioArrangement.test.tsx src/App.test.tsx` | Passed: 69 tests across 4 files                                                           |
| `corepack pnpm test`                                                                                                                                      | Passed: 212 tests across 31 files                                                         |
| `corepack pnpm lint`                                                                                                                                      | Passed                                                                                    |
| `corepack pnpm typecheck`                                                                                                                                 | Passed                                                                                    |
| `corepack pnpm build`                                                                                                                                     | Passed; Vite main JS chunk is 518.70 kB and retains the 500 kB warning (142.55 kB gzip)   |
| `corepack pnpm format:check`                                                                                                                              | Failed on the six recorded paths listed below; no unrelated baseline file was reformatted |
| Targeted Prettier check for changed frontend/docs, excluding baseline `App.tsx`                                                                           | Passed                                                                                    |
| `cargo fmt --all --check`                                                                                                                                 | Passed                                                                                    |
| `git diff --check`                                                                                                                                        | Passed                                                                                    |

The current full Prettier command reported these six files:

- `apps/desktop/src/App.tsx`
- `apps/desktop/src/libraryCandidateBeatgrid.test.ts`
- `apps/desktop/src/libraryCandidateBeatgrid.ts`
- `apps/desktop/src/libraryPhraseProposals.test.ts`
- `apps/desktop/src/libraryPhraseProposals.ts`
- `docs/DECISION_REGISTER.md`

The targeted Prettier check passed for the changed frontend and documentation
paths other than `App.tsx`, which is among the six repository-wide warnings.
The final repository diff check passed. The frontend tests were run after the
Phase 4 test additions; subsequent edits were documentation-only.

No Rust source, Cargo manifest, or lockfile changed in this phase. Cargo
check, strict Clippy, and workspace tests were not rerun: the shared C: volume
had about 195 MiB free during this pass, and those compilation-heavy commands
could exhaust it. No cache or other file was deleted. The previous Phase 3
Rust results remain historical and do not establish current exact-HEAD Rust
verification.

## Native and release verification still deferred

No Computer Use was attempted. This pass did not launch or inspect the native
Tauri UI and did not capture screenshots. Home/Stage/Studio navigation, real
device labels, viewport behavior, track loading, artwork, package integrity,
startup/shutdown, physical output, and listening quality remain unverified.
Do not interpret automated frontend tests or the production web build as
native or physical evidence.

The active release blocker is M1 owner evidence: exact native viewport and
loaded-track checks, WAV playback and controls, no-device/output failure and
recovery, shutdown, and authorized physical-device observations, as enumerated
in `docs/ROADMAP.md` and `docs/MASTER_IMPLEMENTATION_ROADMAP.md`. Phase 2/3
owner acceptance is not recorded. The founder directly authorized continued
implementation without waiting for native inspection; this report does not
claim acceptance or close M1.

## Current changed-file inventory

The cumulative worktree is not an isolated nine-path patch. It has 11 tracked
modified paths and 7 untracked paths, with nothing staged. At this checkpoint
it contains the Phase 2/3 work plus the Phase 4 slice:

- `apps/desktop/src/App.test.tsx`
- `apps/desktop/src/App.tsx`
- `apps/desktop/src/StageWorkspace.tsx`
- `apps/desktop/src/StudioWorkspace.tsx`
- `apps/desktop/src/main.tsx`
- `apps/desktop/src/stage.css`
- `apps/desktop/src/AppearanceSettings.test.tsx`
- `apps/desktop/src/HomeWorkspace.test.tsx`
- `apps/desktop/src/StageWorkspace.test.tsx`
- `apps/desktop/src/StudioArrangement.test.tsx`
- `apps/desktop/src/stitchPhaseThree.css`
- `docs/PROJECT_STATUS.md`
- `docs/STITCH_DESIGN_INVENTORY.md`
- `docs/STITCH_IMPLEMENTATION_MATRIX.md`
- `docs/evidence/SAYT_PHASE_1_SCRATCH_VERIFICATION.md`
- `docs/evidence/SAYT_PHASE_2_REVIEW.md`
- `docs/evidence/SAYT_PHASE_3_REVIEW.md`
- `docs/evidence/SAYT_PHASE_4_REVIEW.md`

All changes are uncommitted. No branch change, reset, clean, worktree creation,
cache deletion, push, or merge was performed.

## Review outcome

Phase 4's bounded base slice is implemented and frontend-tested. Automated
checks cannot establish the native visual result or the M1 physical-audio
release gate. No Phase 5, M6/M7 Studio expansion, or advanced post-MVP Stage
work was started.
