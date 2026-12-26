# Audio engine

**Status:** M1 source implementation; physical playback unverified<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-20

`crates/sayt-engine` contains the CPAL output path, two deck transports, DSP, mixing, and engine tests. `crates/sayt-decode` reads and normalizes integer PCM WAV frames incrementally. The existing local deck and studio paths consume those frames into a full-track buffer before playback. The Tauri shell owns device selection and control commands; the React UI sends controls and polls snapshots. See [`../ARCHITECTURE.md`](../ARCHITECTURE.md) for state ownership and callback boundaries and [`../REQUIREMENTS.md`](../REQUIREMENTS.md) for acceptance tests.

## Current protections

- Decode selected WAV files before sending `Arc<Track>` handles to the callback.
- Keep the WAV frame reader on the control side. It retains no decoded frames and preserves integer samples for the engine's existing content identity.
- Reject floating-point or compressed audio, non-mono/stereo, unsupported bit depths/rates, oversized files, malformed samples, and excess frame counts.
- Send commands through a fixed-capacity SPSC queue; process at most 16 queued commands per callback.
- Return replaced tracks through a bounded queue so their final destruction stays off the callback. A full return queue defers replacement.
- Keep CPAL error reporting callback-safe: the callback sets an atomic error signal; the control side logs and displays it.
- Compute EQ coefficients on the control side and run fixed-size biquad state in the callback.
- Deterministic callback tests exercise Engine-enqueued independent transport, play-command rejection when the bounded queue is full, gain and both crossfader endpoints, plus all three EQ bands against known tones. They test software rendering only, not a physical output device.
- Beat Jump, manual Loop and Loop Roll controls share the Rust callback and the existing bounded command queue. Loop Roll advances a stored natural position while wrapping the audible deck position, and restores that natural position on release. Tempo is manually entered per loaded deck and is reset on track replacement.
- Device replacement is attempted even if pausing the current stream fails. If the new stream cannot be opened, the control side attempts to resume and retains the previous stream; resume failure is exposed through the output-error snapshot. Unit tests cover this transition policy, not OS or hardware recovery.
- Output-device identifiers are CPAL stable IDs. Selection resolves the requested ID through the host instead of using a refreshed enumeration position; engine tests cover reordered lists, invalid legacy index IDs, and removed/default outputs.

These properties are implemented in source and covered in part by unit tests. No allocator instrumentation or physical-device test has been run, so they are not a real-time safety or dropout guarantee.

## Current gaps

The engine itself has no BPM analyzer. The separate library crate offers bounded local WAV analysis and corrections, and catalog loading can pass a confident/corrected BPM into the existing deck-local control; the fixed live handoff still needs UI verification. Editable beatgrids, beat quantization, Sync, key lock, headphone cue output, automatic output-device hot-plug recovery, callback-load/xrun telemetry, deterministic offline render, controller input, and a 60-minute soak are not implemented. Stable device IDs prevent list reordering from selecting a different endpoint, but physical selection and reconnection remain unverified. Track samples are held in memory within the limits documented in `REQUIREMENTS.md`. The incremental WAV reader does not yet provide remote decoding or rolling deck buffers.

## Audius provider streaming

The built-in provider registry currently includes Audius. A pinned Audius
recording can be loaded into either deck through the existing Tauri audio
actor; it does not create a second player or send PCM through IPC.

Each deck owns an independent network worker, MP3 decoder worker, bounded
compressed-data queue, and fixed-capacity PCM ring. The callback reads only
from the PCM ring and never waits for network or decode work. Audius audio is
requested using the documented public track and stream endpoints, including
the `no_redirect` stream-URL response and HTTP Range requests. Stream data is
kept in bounded memory buffers only; SAYT does not write provider audio to its
music library or persistent cache.

Before resolving audio, SAYT checks that the track is marked streamable,
available, not deleted/private, not gated or unlisted, and does not declare
API-key-only or programmable-access restrictions. A public metadata match is
not proof of access: the provider rechecks the current track before opening
the stream. Gated, hidden, deleted, private, unavailable and API-restricted
tracks are rejected rather than bypassed. Only HTTPS Audius-owned hostnames
are currently accepted for API and resolved stream URLs.

Audius OML/API Terms require session-based caching only. On track replacement,
stop or application-session termination, the corresponding in-memory stream
becomes unavailable; no persistent audio copy is retained. Deck snapshots
include the creator, copyright line, Audius permalink and license notice for
attribution. The active deck also exposes links to the [Audius API Terms](https://redirect.audius.co/documents/ApiTerms.pdf),
[Audius Privacy Policy](https://redirect.audius.co/documents/PrivacyPolicy.pdf),
and [Open Music License](https://openaudiofoundation.org/open-music-license.pdf). Seeking, cues, loops, jog and scratch remain unavailable for this
source; pitch is varispeed, changing tempo and pitch together. Duration is
taken from the source metadata when present, but its availability does not
enable seeking.

This provider has been statically inspected only in this change. Network
behavior, server Range compliance, decoding, cancellation under real
interruptions, and audio-device output still require later founder testing.

## Provider descriptions and OpenSubsonic metadata

The built-in registry exposes provider identity, display information, and
integration features to Bridge through the native provider-list command.
Stream dispatch and deck capability reporting use the same registry. Audius is
currently the only registered streaming adapter. A provider appearing in the
list does not establish that every recording is playable.

Bridge can import a user-selected OpenSubsonic JSON response containing
`getPlaylist`, `getSong`, or `search3` results. Playlist order, song IDs,
titles, artists, albums, and durations are retained where present. The
selected file identifies the import source and reimporting it updates its
local representation. Server filesystem paths are not treated as local files.

OpenSubsonic JSON import is metadata-only. No Navidrome server connection,
account session, live search, or remote playback is implemented. Imported
entries can be matched to the local Library using the existing Bridge controls.
Bridge labels imported songs with their OpenSubsonic IDs and leaves licensing
unknown. A local match can be loaded to a deck when its format is supported.
The documented response formats are available from the
[OpenSubsonic API](https://opensubsonic.github.io/docs/endpoints/getplaylist/),
[search3](https://opensubsonic.github.io/docs/endpoints/search3/), and
[getSong](https://opensubsonic.github.io/docs/endpoints/getsong/).

## Local checks

```powershell
cargo test -p sayt-engine --locked
cargo clippy -p sayt-engine --all-targets --locked -- -D warnings
```

For a full desktop test, use the manual hardware checklist in `REQUIREMENTS.md`. Never infer real output, latency, or dropout performance from these unit tests.
