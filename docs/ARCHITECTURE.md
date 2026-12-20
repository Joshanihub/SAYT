# Milestone 1 architecture

**Status:** PROPOSED implementation architecture<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-20<br>
**Version:** 0.1.1

## Boundaries

```mermaid
flowchart LR
  UI[React and TypeScript webview] -->|Tauri controls and 100 ms snapshots| APP[Rust Tauri application]
  APP -->|bounded request/reply queue| ACTOR[Dedicated audio control thread]
  ACTOR -->|decode selected local WAV off callback| DEC[Bounded PCM decoder]
  ACTOR -->|bounded SPSC commands| RT[CPAL output callback]
  RT -->|atomic position and meter telemetry| ACTOR
  RT --> DSP[Per-deck biquad EQ, gain, crossfader, master limiter]
  DSP --> DEVICE[Selected OS audio output]
```

The UI sends control values and receives snapshots; sample buffers never cross ordinary Tauri IPC. The nonblocking native file picker supplies the local path through an async command. WAV decoding and filter coefficient calculation occur outside the audio callback. A dedicated Rust control thread owns `Engine` and the CPAL stream. Tauri state contains a bounded control-channel sender and its shutdown handle; this keeps the CoreAudio stream on its owner thread instead of requiring an unsafe `Send` implementation. A full 64-command mailbox returns an actionable error instead of reporting an unapplied command as successful. The callback renders both decks into one selected output stream.

## Real-time ownership

- The dedicated control thread owns `EngineSettings`, command production, output-device lifecycle, snapshot serialization, and destruction of retired tracks.
- The callback owns playback cursors and filter state. It consumes from a bounded SPSC command ring (64 entries), processing no more than 16 commands per callback.
- Replaced `Arc<Track>` values go through a bounded callback-to-control return ring (128 entries). If it is full, replacement remains pending rather than freeing a track in the callback.
- Position, playing state, meter, and output-error signals cross the boundary through atomics. Track generations prevent snapshots from applying telemetry from a replaced track.
- Tauri commands use a bounded 64-entry request/reply mailbox to reach the control thread; the audio callback never accesses that mailbox or a mutex.
- The callback writes equilibrium to any incomplete trailing output frame.

## Signal path

`WAV PCM -> stereo frames -> per-deck low shelf / mid peaking / high shelf -> deck gain -> equal-power crossfader -> master level -> tanh soft limiter -> device sample format`.

The EQ bands are centered at 200 Hz, 1 kHz, and 5 kHz nominally. Frequencies are clamped for low-rate output devices. CPAL's default output configuration is used, and the callback converts to its supported numeric PCM sample formats (`i8`, `i16`, `i24`, `i32`, `i64`, unsigned integer equivalents, `f32`, and `f64`). DSD sample formats remain unsupported.

## Known ceilings and risks

- Both decoded tracks remain in memory. Each deck is bounded at 32 million stereo frames; two maximum tracks use about 512 MiB of sample payload before overhead.
- Device identifiers use CPAL stable `DeviceId` values and resolve through `HostTrait::device_by_id`, so enumeration reordering cannot redirect a selection. Device availability and reconnection behavior remain host-dependent and require physical verification.
- Only one master output bus exists. Headphone cue, multi-output routing, device hot-plug recovery, callback load/xrun telemetry, and a long soak test are not implemented.
- The Tauri UI polls snapshots every 100 ms. This is control telemetry, not a hard real-time synchronization clock.
- A single CPAL stream/device is the current output dependency. Device and platform behavior still needs Windows/macOS/Linux CI and physical hardware verification.

## Decisions

- Rust remains the engine implementation under ADR-001 and `docs/DECISIONS/ADR-003-rust-engine-milestone1.md`; the alternate C++ direction in the master brief is recorded as a conflict and reasoned deviation.
- Tauri 2 and React remain the desktop shell under ADR-002.
- No project license is selected. Third-party dependency licensing is documented separately in `docs/DEPENDENCIES_AND_LICENSES.md`.
