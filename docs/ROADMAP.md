# SAYT roadmap

**Status:** PROPOSED<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-16<br>
**Version:** 0.2.10

Milestone dependencies and full M0–M10 exit gates are maintained in [`MASTER_IMPLEMENTATION_ROADMAP.md`](MASTER_IMPLEMENTATION_ROADMAP.md). This file remains the concise current-milestone view.

## Current milestone: M1 — desktop foundation and two-deck audio

**Status:** In progress. The Rust engine, WAV decoder, EQ, two-deck mixer, Tauri commands, React controls, and reviewed audio-validation toolkit are implemented in source. Local Rust and frontend checks passed on the feature branch. Runs #79 and #80 failed the Rust dependency audit on all three OS jobs because the lockfile resolved `serde_json 1.0.154`; the exact pin and lockfile now resolve to `1.0.157`, and local Rust/frontend verification passes. Exact-head run [#81](https://github.com/Joshanihub/SAYT/actions/runs/49008044931) for `208e8c0` passed on Windows, macOS, and Ubuntu. The owner reports PASS for core Windows fixture loading, transport, mixer/EQ, device refresh/retry, and shutdown checks, but per-test details and physical reproduction are incomplete. M1 workspace captures exist at four sizes; exact Screen 04 preparation-route captures remain open because the owner asked that the desktop stay untouched. No-device behavior, failed-switch recovery, unsupported-file interaction, and non-Windows hardware playback remain open.

An owner-approved DJ expansion slice is active locally on `codex/sayt-consolidated`, created from `feat/dj-command-system` at `3b447a0`. The remote source branch remains unchanged. Hot Cues and Manual Loops use the existing Rust engine, Tauri actor and shared command dispatcher. Exact local source HEAD `9b6ea68` passed clean-target Rust format, Clippy, all 110 workspace tests, locked all-target check, frontend format/lint/typecheck, all 116 frontend tests, and production Vite build on Windows with Rust/Cargo `1.100.0`, Node `v24.16.0`, and pnpm `12.23.0`. Afterward, documentation-only commit `8c4d23c` recorded those results; the generated Rust target was removed with `cargo clean` on 2026-12-16, recovering `4,678,852,608` bytes by immediate volume readings. Exact-head remote CI for the local consolidation branch has not run. BPM, beatgrid, and phrase action feedback is guarded against selection changes. Windows fixture runtime has verified cue persistence and selected loop behavior, while physical loop listening and sustained Loop Roll input remain open. M1 remains open.

### M1 exit gate

- All Rust and frontend checks pass on the pinned toolchains from a clean checkout.
- The desktop application launches and two actual user-selected WAV files play through a physical output.
- Deck transport, gain, three EQ bands, crossfader, waveform, device failure handling, and shutdown pass `docs/REQUIREMENTS.md`'s manual checklist.
- Windows, macOS, and Linux CI has completed successfully; OS-specific failures are recorded and resolved.
- The reviewed fixture generator/verifier and physical-device guide are integrated; Linux CI executes the symlink-path regression.
- Record the owner's core Windows results with device/viewport and per-test details; separately verify unsupported WAV, no-device and failed-switch scenarios. Keep macOS/Linux hardware playback unclaimed until tested.
- Dependency/license findings are current and the SAYT project license remains an explicit owner decision.

## Next milestones

1. **Current acceptance slice:** finish the exact Screen 04 phrase-map viewport captures at 1440×900, 1280×800, 800×700, and 480×700 when desktop use is available. The current R2 preview was found minimized; its screenshot capture did not show SAYT and an attempted UI action was rejected before input. The owner asked that the desktop remain untouched, so those checks are paused. Do not start another Screen 04 feature until this slice is closed.
2. **M1 closeout:** record detailed Windows picker/Tauri outcomes and complete the no-device, unsupported-WAV, and failed-switch checks. Add macOS/Linux hardware evidence before claiming cross-platform playback.
3. **M2 — reliability:** measure callback load and dropouts; implement device loss/recovery and a tested shutdown path; use a deterministic offline renderer and failure controls before longer soak runs.
4. **M3 — library and preparation:** add local metadata persistence and migration once the owner approves the schema and data-retention behavior; keep the first library import local and reversible.
5. **Later scope:** playlist bridging, controllers, recording, plugins, video, mobile, accounts, and cloud remain gated by the founding charter and are not part of M1.

## Re-plan triggers

- A physical-device test shows audio callback starvation, repeated dropouts, or stuck output: stop feature work and repair the audio foundation.
- The Windows/macOS waveform performance spike misses the charter's threshold: reconsider the webview before adding waveform-heavy UI.
- A required dependency has an unacceptable or unclear license/security posture: replace it or re-scope before adding dependent functionality.
- User sessions do not confirm the local two-deck workflow is useful: revisit the target user and pain before building the larger workstation.
