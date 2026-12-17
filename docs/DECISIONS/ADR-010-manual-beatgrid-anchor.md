# ADR-010: Persist a manual 4/4 beatgrid anchor

**Status:** PROPOSED implementation decision<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-04<br>
**Version:** 1.0

## Decision

Store only a user's first-downbeat offset for each catalog content identity, derive 4/4 marker spacing from the track's effective BPM, and keep edits separate from source tags, BPM corrections, and automatic analysis.

## Context

Screen 04 shows beatgrid alignment, millisecond nudging, setting Bar 1 Beat 1, and resetting a grid. The catalog already stores file identity, duration, effective BPM inputs, and a 160-bin waveform summary. It does not contain a beatgrid or a higher-resolution waveform. The CPAL callback and deck transport have no grid scheduler, and automatic downbeat detection has no validated algorithm or labeled corpus.

## Options

- **Derive and persist a grid automatically:** could remove setup work, but current tempo analysis cannot determine a reliable downbeat or distinguish pickup bars and would make unverified alignment look authoritative.
- **Persist a manual first-downbeat anchor:** gives the user a reversible calibration control, reuses the saved BPM source, and leaves automatic detection and deck quantization unclaimed.

## Choice and consequences

Choose the manual anchor. SQLite schema v4 adds `manual_beatgrids(track_id, first_downbeat_ms, modified_at)` with a foreign key to the catalog track. The catalog track ID is content-derived, so a changed recording receives a different grid identity. The offset must be a non-negative whole millisecond strictly before the known track duration. **Set downbeat** persists; **Reset grid** deletes the anchor. The UI obtains BPM from the saved correction, confident analysis, or in-range file tag using the existing precedence. Uncommitted BPM input does not affect grid spacing.

The preview renders 4/4 beat markers against the saved 160-bin waveform summary when available. It draws at most 256 bars, adding the anchor bar if the density stride would omit it. Draft markers are dashed; persisted markers are solid. A 160-bin waveform remains coarse and cannot certify beat or transient placement. The grid is not sent to deck transport and does not enable quantized loops, jumps, cue triggers, or metronome scheduling.

## Verification and limits

Rust tests cover the inclusive start, duration-end rejection, missing catalog identity, persistence across reopen, clear, and v1/v2/v3-to-v4 migrations without losing BPM corrections. Frontend tests cover 4/4 marker placement, invalid values, marker bounds on long tracks, and rendering of draft/downbeat markers. An isolated Windows preview at 1280×832 verified draft nudging, dashed-to-solid save state, track isolation, and anchor restoration after app restart. The temporary audio source was missing after restart, so waveform-summary overlay and playback were not verified. These checks do not establish human alignment quality, beat detection accuracy, Reset grid runtime behavior, or audio synchronization.

## Reversibility and review trigger

The schema change is additive, but an older binary that sees schema v4 will refuse to open the catalog. Use the catalog backup path before downgrading the app; never delete an owner's catalog as rollback. Revisit the data model if users need variable time signatures, beat-level edits, automatic beat detection, or deck-synchronized performance controls. Those require separate acceptance and tests.
