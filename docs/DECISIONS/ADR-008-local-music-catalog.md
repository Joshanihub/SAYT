# ADR-008: Store the local music catalog in app-local SQLite

**Status:** PROPOSED for the local music library delivery<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-20<br>
**Version:** 1.5

## Decision

Use an app-local SQLite catalog for selected folder roots, content-identified tracks, locations, user-created crates/playlists, versioned local analysis records, and manual track annotations.

## Context

Screen 02 needs durable search, sorting, filters, duplicate locations, missing-file reconciliation, collection order, user metadata, and backup. Track preparation also needs durable, versioned analysis and user corrections, plus user-authored phrase, cue-point, and loop-region annotations. The audio remains in the user's chosen folders. Catalog queries and writes must stay outside the CPAL callback and avoid sample data in Tauri IPC. The project license is still undecided; third-party dependency licensing is tracked separately.

## Options

- **App-local SQLite:** transactions, indexed/paged queries, schema versions, and online backup; adds a direct native dependency and a catalog migration responsibility.
- **One JSON document:** easy to inspect and dependency-light; whole-file rewrites and concurrent updates become fragile as collections grow.
- **Sidecar database beside music:** portable with the folder; writes into user media directories and complicates multi-root collections and permission expectations.

## Choice and consequences

Choose `rusqlite` with bundled SQLite, WAL journaling, foreign keys, busy timeout, and an app-local database. Use SHA-256 of full file contents for track identity and separate location rows for duplicates/moves. Scan writes are per-file transactions; incomplete scans keep existing missing-state information. Schema version 1 established the catalog tables; version 2 adds BPM analysis and correction tables as specified in [ADR-009](ADR-009-local-bpm-analysis.md), version 3 adds waveform summaries, version 4 adds a manual first-downbeat anchor as specified in [ADR-010](ADR-010-manual-beatgrid-anchor.md), version 5 adds bounded user-authored phrase sections, and version 6 adds bounded manual cue points and loop regions, all by catalog track identity. Phrase writes reject overlapping intervals; cue-point and loop-region writes reject duplicate positions/ranges. All migrations and bounded marker writes are transactional. A failed integrity check preserves the damaged database and sidecars under a timestamped quarantine name before creating a new empty catalog. Backup uses SQLite's online backup API and a native save dialog.

The exact direct pins and third-party license strings are recorded in [`docs/licensing/third-party.md`](../licensing/third-party.md). SAYT's project license remains undecided. SQLite data contains local paths and user metadata, so it stays in app-local storage and is not uploaded.

## Verification and limits

Automated tests cover real-file indexing, unmodified source bytes, content duplicates, renamed-file recovery, cancellation, missing-file reconciliation, malformed/unsupported files, paging/search/filter/sort, collection persistence/reordering, corrupt-database preservation, independent backup integrity, phrase-section and preparation-marker track isolation/persistence/bounds/count limits, duplicate rejection, and the schema-v5-to-v6 migration. Existing phrase runtime observations remain historical evidence; this cue/loop slice has no runtime evidence yet. Generated WAVs, compilation, and database tests do not establish waveform usability, deck application, physical playback, or decoder support beyond the validated implementation.

## Reversibility and review trigger

The store is local and can be exported with SQLite backup. Revisit this decision before cross-device sync, cloud accounts, or multi-user catalogs; those add conflict and privacy requirements. Do not move catalog work into the real-time callback.
