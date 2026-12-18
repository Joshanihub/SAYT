# SAYT roadmap

**Status:** PROPOSED<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-18<br>
**Version:** 0.2.11

Milestone dependencies and full M0–M10 exit gates are maintained in [`MASTER_IMPLEMENTATION_ROADMAP.md`](MASTER_IMPLEMENTATION_ROADMAP.md). This file remains the concise current-milestone view.

## Current delivery: private Windows alpha

M1 remains IN PROGRESS. The immediate delivery is a private Windows x64 alpha built from the implementation already merged to `main`; it provides a runnable evaluation artifact and does not change M1's hardware/owner acceptance gate. The alpha scope and limits are documented in [`alpha/WINDOWS_ALPHA.md`](alpha/WINDOWS_ALPHA.md). Local exact-source checks, the portable package, stopped-deck runtime walkthrough, and exact-head CI will be recorded in [`PROJECT_STATUS.md`](PROJECT_STATUS.md) and [`VERIFICATION_EVIDENCE.md`](VERIFICATION_EVIDENCE.md) after each is observed. Physical sound, device recovery, exact viewport acceptance, and production readiness remain unclaimed until separately verified.

## Current milestone: M1 — desktop foundation and two-deck audio

**Status:** In progress. The Rust engine, decoder, two-deck mixer, Tauri commands, local catalog, preparation tools, and Studio workspace foundation are implemented in source and are on `main` through normal merges. Exact-head CI for `main` commit `b7a485ee07b2b3de5ac7abaf179a3c42b32e67d1` passed; the current alpha branch is separately validating that Windows baseline. Core Windows playback remains owner-attributed where detailed independent observations are absent. Physical playback, no-device and failed-switch recovery, exact Preparation client-size captures, and macOS/Linux hardware remain open.

The M1/DJ implementation recorded in the 2026-12-16 snapshot includes Hot Cues, Manual Loops, BPM, beatgrid, phrase editing, and selection-scoped asynchronous completion. Its old branch and CI statements are historical; the current release baseline and exact-head CI are recorded above. M1 remains open.

### M1 exit gate

- All Rust and frontend checks pass on the pinned toolchains from a clean checkout.
- The desktop application launches and two actual user-selected WAV files play through a physical output.
- Deck transport, gain, three EQ bands, crossfader, waveform, device failure handling, and shutdown pass `docs/REQUIREMENTS.md`'s manual checklist.
- Windows, macOS, and Linux CI has completed successfully; OS-specific failures are recorded and resolved.
- The reviewed fixture generator/verifier and physical-device guide are integrated; Linux CI executes the symlink-path regression.
- Record the owner's core Windows results with device/viewport and per-test details; separately verify unsupported WAV, no-device and failed-switch scenarios. Keep macOS/Linux hardware playback unclaimed until tested.
- Dependency/license findings are current and the SAYT project license remains an explicit owner decision.

## Next milestones

1. Finish and deliver the private Windows alpha with exact build provenance and package/runtime evidence.
2. Complete founder M1 acceptance: exact native Preparation viewport captures, detailed WAV picker/deck outcomes, safe physical playback and mixer observations, no-device and failed-switch recovery, and shutdown. Do not claim macOS/Linux hardware playback without device evidence on those systems.
3. Keep M2 behind M1 acceptance; measure callback load/dropouts and complete device loss/recovery and shutdown verification before longer soak runs.
4. Continue stabilizing already implemented M3/M5 slices, then execute remaining milestones in [`MASTER_IMPLEMENTATION_ROADMAP.md`](MASTER_IMPLEMENTATION_ROADMAP.md)'s dependency order, including M4/M6 before professional M7 projects/workspaces.
5. Continue the full product vision, including playlist bridging, global/local experience, controllers, recording, plugins, video, mobile, accounts, and cloud only at their documented milestone and safety gates.

## Re-plan triggers

- A physical-device test shows audio callback starvation, repeated dropouts, or stuck output: stop feature work and repair the audio foundation.
- The Windows/macOS waveform performance spike misses the charter's threshold: reconsider the webview before adding waveform-heavy UI.
- A required dependency has an unacceptable or unclear license/security posture: replace it or re-scope before adding dependent functionality.
- User sessions do not confirm the local two-deck workflow is useful: revisit the target user and pain before building the larger workstation.
