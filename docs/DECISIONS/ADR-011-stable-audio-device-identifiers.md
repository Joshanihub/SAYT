# ADR-011: Stable audio device identifiers

**Status:** ACCEPTED for M1 implementation; physical-device validation remains open<br>
**Owner:** SAYT implementation owner (Codex)<br>
**Date:** 2026-12-20<br>
**Version:** 1.0

## Decision

Use CPAL 0.18.2 stable `DeviceId` values to enumerate and resolve M1 output devices, and support the numeric PCM sample formats that its default output configuration may select.

## Context

The prior engine assigned each listed output its current enumeration index, then enumerated again and selected `.nth(index)` when the user chose it. If the list changed between those operations, the displayed choice could open a different device. CPAL 0.18.2 supplies stable device identifiers and host lookup by identifier. The version also changes stream configuration calls and the default output-format/rate preference, so the application must adapt its boundary instead of assuming the old default is unchanged.

As of 2026-12-20, the [official CPAL changelog](https://github.com/RustAudio/cpal/blob/v0.18.2/CHANGELOG.md) records stable device IDs, lookup by ID, output stream API changes, and the new default configuration preferences. The [CPAL 0.18.2 package metadata](https://crates.io/crates/cpal/0.18.2) identifies its Apache-2.0 license and Rust 1.85 minimum version; SAYT's workspace minimum is Rust 1.90.

## Options

1. **Keep CPAL 0.16 and cache enumeration handles.** This avoids a dependency API change but adds cache lifetime and stale-handle state while still requiring a safe identity between refreshed lists.
2. **Adopt CPAL 0.17.3 stable IDs.** This addresses list reordering with fewer API changes, but keeps the older release line while the reviewed CPAL 0.18.2 package is available.
3. **Adopt CPAL 0.18.2 and adapt the output boundary.** This uses the current stable ID lookup API and current release while requiring explicit handling of the newer PCM formats and default configuration changes.

## Consequences

- Device list entries carry CPAL `DeviceId` strings. Selection parses and resolves the exact ID through `HostTrait::device_by_id`; numeric list positions are rejected.
- Reordering cannot redirect a selected ID to another list position. A missing ID returns an actionable error; physical reconnection and platform behavior still need hardware verification.
- CPAL's default output format may be `i24`, `i32`, or `f64` when supported. The engine converts supported numeric PCM formats from its float mixer output; DSD formats remain explicitly unsupported.
- CPAL's default output sample-rate preference may now select 48 kHz before 44.1 kHz. The engine already resamples deck frames to the selected output rate. No physical latency, fidelity, or device-recovery claim follows from unit tests or compilation.
- No user data, catalog schema, Tauri command shape, callback ownership rule, or product boundary changes.

## Reversibility and review trigger

This is a source and lockfile change with no persistent-data migration. If cross-platform CI fails or physical tests show a device mismatch, format rejection, or output regression, retain stable-ID selection and review the CPAL version/configuration boundary before M1 acceptance. Reverting to CPAL 0.16 would reintroduce the enumeration-index defect.

## Verification

The local `sayt-engine` suite passes 68 tests, including stable-ID selection after enumeration reorder, rejection of numeric legacy IDs, and missing/default-output handling. Strict crate Clippy passes. Exact-head three-platform CI and physical output/reconnection checks remain separate gates.
