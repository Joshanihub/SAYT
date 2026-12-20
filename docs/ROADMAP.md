# SAYT roadmap

**Status:** PROPOSED<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-17<br>
**Version:** 0.2.11

Milestone dependencies and full M0–M10 exit gates are maintained in [`MASTER_IMPLEMENTATION_ROADMAP.md`](MASTER_IMPLEMENTATION_ROADMAP.md). This file remains the concise current-milestone view.

## Current milestone: M1 — desktop foundation and two-deck audio

**Status:** In progress. The consolidated implementation and Studio workspace foundation are on `main` through PR #3 and PR #4 normal merge commits. Exact-head CI [#88](https://github.com/Joshanihub/SAYT/actions/runs/49937968519) passed for the consolidated source, and [#91](https://github.com/Joshanihub/SAYT/actions/runs/49944662743) passed for Studio source `2edf22cdb2c0eb4e67ca3e9b0f3d49e1dc45d283`; each matrix passed on Windows, macOS, and Ubuntu. The Windows Tauri application launched from that source. Prior synthetic-fixture runtime evidence covers preparation phrase edits, overlap/duration rejection, track isolation, and restart persistence. The exact native Preparation client captures at 1440×900, 1280×800, 800×700, and 480×700 remain NOT RUN; a capture attempt ended when desktop input switched to the Mochy window. The owner previously reported core Windows fixture and control checks, but physical playback, device recovery, and detailed per-test reproduction remain open. Unsupported floating-point WAV rejection and preservation of the loaded track have prior Windows runtime evidence. M1 remains open.

The consolidated line already contains substantial M3 library/preparation and M5 DJ performance work; preserve and stabilize those implementations rather than rebuilding or deleting them. Studio currently has an honest M7 workspace shell and real M1 master controls; the M6 project/arrangement engine and professional multitrack graph remain future dependency gates. Preparation async actions are guarded against stale selected-track completions. The exact source CI and Studio merge do not establish M1 physical playback or exact responsive acceptance.

### M1 exit gate

- All Rust and frontend checks pass on the pinned toolchains from a clean checkout.
- The desktop application launches and two actual user-selected WAV files play through a physical output.
- Deck transport, gain, three EQ bands, crossfader, waveform, device failure handling, and shutdown pass `docs/REQUIREMENTS.md`'s manual checklist.
- Windows, macOS, and Linux CI has completed successfully; OS-specific failures are recorded and resolved.
- The reviewed fixture generator/verifier and physical-device guide are integrated; Linux CI executes the symlink-path regression.
- Record the owner's core Windows results with device/viewport and per-test details; separately verify unsupported WAV, no-device and failed-switch scenarios. Keep macOS/Linux hardware playback unclaimed until tested.
- Dependency/license findings are current and the SAYT project license remains an explicit owner decision.

## Next milestones

1. **Close M1 software/runtime evidence:** capture the actual Tauri Preparation route at exact client sizes 1440×900, 1280×800, 800×700, and 480×700; record focus reachability, clipping/overflow, and environment. Do not use a Vite preview as native evidence. Desktop input belonged to the foreground Mochy window during the latest attempt, so native UI automation is paused until the desktop is available.
2. **Prepare owner physical acceptance:** the concise test sheet and verified generated fixtures are prepared in [`audio-validation/FOUNDER_PHYSICAL_TEST_SESSION.md`](audio-validation/FOUNDER_PHYSICAL_TEST_SESSION.md). Keep hardware status NOT RUN until the owner returns observed results. The unsupported-WAV error path already has Windows runtime evidence; no-device and failed-switch recovery still need explicit evidence.
3. **M1 gate:** keep M2 behind founder M1 acceptance. Do not claim macOS/Linux hardware playback without physical evidence on those systems.
4. **Next dependency order:** stabilize existing M3 library/preparation and M5 performance work, then follow [`MASTER_IMPLEMENTATION_ROADMAP.md`](MASTER_IMPLEMENTATION_ROADMAP.md) into M2, M3/M4/M5 remaining gates, M6 Studio engine, M7 professional workspaces, and the Mochy-inspired global experience when the software/runtime gate permits. Preserve already shipped early slices.

## Re-plan triggers

- A physical-device test shows audio callback starvation, repeated dropouts, or stuck output: stop feature work and repair the audio foundation.
- The Windows/macOS waveform performance spike misses the charter's threshold: reconsider the webview before adding waveform-heavy UI.
- A required dependency has an unacceptable or unclear license/security posture: replace it or re-scope before adding dependent functionality.
- User sessions do not confirm the local two-deck workflow is useful: revisit the target user and pain before building the larger workstation.
