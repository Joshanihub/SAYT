# M1 base release acceptance checklist

**Status:** PROPOSED working checklist<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-28<br>
**Version:** 0.1.1

This checklist maps the founder's narrow first-release scope to the current
implementation, automated evidence, and remaining release gates. It supplements
[`REQUIREMENTS.md`](REQUIREMENTS.md) and keeps the Master Roadmap M1 hardware
and owner-acceptance gate in force. A source implementation or passing test
does not close a native or physical check.

| M1 capability                           | Current implementation and automated evidence                                                                                                                                                                                                                                                                | Remaining release gate                                                                                                                                                                          |
| --------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Two independent decks and local loading | Rust deck engine and Tauri audio service in `crates/sayt-engine/src/engine.rs` and `apps/desktop/src-tauri/src/audio_service.rs`; app/library path in `apps/desktop/src/App.tsx` and `apps/desktop/src/MusicLibrary.tsx`. Engine, decoder, service and frontend tests cover command/state paths.             | On Windows, load owner-approved local WAV files into both decks and confirm titles, metadata, independent transport and output. Repeat the supported load path on macOS.                        |
| Playback and seeking                    | Engine transport and generation-bound seek handling in `crates/sayt-engine/src/engine.rs`; UI commands in `apps/desktop/src/App.tsx`. Engine tests cover transport, bounds, replacement and stale generations.                                                                                               | Native playback and seek on both decks, including stop/reload and device failure. Physical listening remains required.                                                                          |
| Waveforms, jog and scratch              | Decode/waveform path in `crates/sayt-engine/src/decoder.rs`; platter engine in `crates/sayt-engine/src/jog.rs` and `engine.rs`; pointer controls in `apps/desktop/src/useDeckJog.ts`. Decoder, jog, engine and frontend tests exist.                                                                         | Native interaction, loop/seek/replacement behavior, latency, audible artifacts and physical output.                                                                                             |
| Pitch and tempo                         | Engine pitch and sync paths in `engine.rs`; Preparation BPM controls in `apps/desktop/src/MusicLibrary.tsx` and `TapTempo.tsx`. Engine and frontend tests exist.                                                                                                                                             | Confirm native pitch, tempo display, manual tap and one-shot sync with representative local tracks. Time-stretching is not an M1 promise.                                                       |
| Hot cues and looping                    | Engine cue/loop state in `engine.rs`, persistence in `apps/desktop/src-tauri/src/hot_cues.rs`, and UI in `App.tsx`/`MusicLibrary.tsx`. Rust service/engine tests and marker-command tests exist.                                                                                                             | Native set, trigger, seek, loop wrap, restart persistence and both-deck behavior.                                                                                                               |
| Core mixer and EQ                       | Shared master, crossfader and deck signal path in `engine.rs` and `crates/sayt-engine/src/dsp.rs`; controls in `App.tsx`. DSP/engine and component tests exist.                                                                                                                                              | Listen at low volume across fader/EQ positions and confirm output-device recovery. Unit output is not listening evidence.                                                                       |
| Local Library                           | Catalog implementation in `crates/sayt-library/`, Tauri commands in `apps/desktop/src-tauri/src/lib.rs`, and browse UI in `MusicLibrary.tsx`. Catalog and frontend test suites cover local data operations and rendering.                                                                                    | Native root selection, search, artwork, deck loading, missing-file state and persistence with owner-approved files.                                                                             |
| Essential Preparation                   | Existing BPM, key, beatgrid, phrase and user-authored cue/loop work in `sayt-library`, `MusicLibrary.tsx` and the related `Automatic*Controls.tsx` components. Phase 2 evidence records automated analysis and persistence checks.                                                                           | Native edit/review/reopen flows, owner-selected music accuracy and confirmation that suggestions never replace user-authored annotations.                                                       |
| Settings and output selection           | Output selector, device status and application master meter in `App.tsx`; stable ID handling in the engine and `audio_service.rs`. `App.test.tsx` and engine/service tests cover source behavior.                                                                                                            | Native device enumeration, selection, refresh/retry and failed-switch recovery on Windows and macOS. No physical latency or dropout claim is established.                                       |
| Persistent settings and important data  | SQLite catalog and annotations persist through the Tauri data directory; appearance and shortcut preferences use versioned browser storage. Output-device selection is now saved and restored through `audioOutputPreference.ts`. Focused preference tests cover storage errors, restore, fallback and save. | Restart the native app and verify catalog, annotations, appearance, shortcuts and selected output. Storage failure must leave the session usable and report that a preference was not saved.    |
| Navigation and application lifecycle    | Workspace routing in `App.tsx`; native engine ownership and command handling in `audio_service.rs`. Frontend navigation tests and service shutdown tests exist.                                                                                                                                              | Native route integration, graceful app close during playback and device-loss behavior. Computer Use checks remain deferred.                                                                     |
| Windows package                         | Release-only Tauri bundle config enables MSI; `.github/workflows/release-candidate.yml` targets x64 MSVC, checks the PE executable and MSI administrative extraction, and emits source metadata, SHA-256, SBOM, and bundled font/icon notices.                                                               | The exact-head Actions package must pass and the owner must run the Windows install and native checklist. It is unsigned and may show publisher warnings.                                       |
| macOS build readiness                   | The native workflow targets a universal `arm64`/`x86_64` app and emits `.app`, `.dmg`, an app ZIP, metadata, SHA-256, SBOM, and font/icon notices. It checks bundle identity, architecture slices, and DMG integrity.                                                                                        | The exact-head Actions package must pass, then the owner must test on Mac hardware. No Developer ID signing or notarization is configured; Gatekeeper behavior and physical output remain open. |

## Deferred Native and Physical Verification — Owner Run Required

- Library navigation, search, folder selection, deck loading and artwork.
- Preparation editing, save/reopen behavior and persistence.
- Bridge preview, cancellation, confirmation and import.
- Settings output selection, retry and recovery.
- Appearance persistence after a native-app restart.
- Home, Stage and Studio route integration and native layout.
- Native application lifecycle, graceful shutdown and device-failure recovery.
- Actual WAV playback and independent transport verification.
- Physical output and listening checks at low volume.
- Packaged Windows runtime checks, including install, launch, and persistence.
- macOS hardware checks, including Gatekeeper response, permissions, audio,
  device recovery, and persistence.

## Evidence state

The pre-packaging source checkpoint `7f0b4d2b784c1d1ef6269559bde12b759e9269d6`
passed CI run [#208](https://github.com/Joshanihub/SAYT/actions/runs/52400106511)
on Windows, macOS, and Ubuntu. Its formatting, clippy, Rust/frontend tests,
frontend typecheck/build, Windows/Linux validation scripts, Rust and JavaScript
advisory scans, and license listing all passed. Platform-specific steps were
skipped on the other operating systems by workflow conditions. The release
workflow waits for successful CI on the exact commit before packaging. Its
per-run `BUILD-INFO.json`, `SHA256SUMS.txt`, SBOM, and installer inspection
files are the evidence for each candidate; none is a founder hardware pass.
The earlier frontend-only checkpoint is retained in
[`M1_OUTPUT_PREFERENCE.md`](evidence/M1_OUTPUT_PREFERENCE.md). Phase 2 has no
recorded founder approval; Phase 3 and Phase 4 have no recorded owner approval.
M1 remains IN PROGRESS until the native/physical checks and owner acceptance
are recorded.

The owner-run acceptance sequence is in
[`m1-native-acceptance.md`](runbook/m1-native-acceptance.md).
