# ADR-008: Store the local music catalog in app-local SQLite

**Status:** PROPOSED for the local music library delivery<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-20<br>
**Version:** 1.6

## Decision

Use an app-local SQLite catalog for selected folder roots, content-identified tracks, locations, user-created crates/playlists, versioned local analysis records, and manual track annotations.

## Context

Screen 02 needs durable search, sorting, filters, duplicate locations, missing-file reconciliation, collection order, user metadata, and backup. Track preparation also needs durable, versioned analysis and user corrections, plus user-authored phrase, cue-point, and loop-region annotations. The audio remains in the user's chosen folders. Catalog queries and writes must stay outside the CPAL callback and avoid sample data in Tauri IPC. The project license is still undecided; third-party dependency licensing is tracked separately.

## Options

- **App-local SQLite:** transactions, indexed/paged queries, schema versions, and online backup; adds a direct native dependency and a catalog migration responsibility.
- **One JSON document:** easy to inspect and dependency-light; whole-file rewrites and concurrent updates become fragile as collections grow.
- **Sidecar database beside music:** portable with the folder; writes into user media directories and complicates multi-root collections and permission expectations.

## Choice and consequences

Choose `rusqlite` with bundled SQLite, WAL journaling, foreign keys, busy timeout, and an app-local database. Use SHA-256 of full file contents for track identity and separate location rows for duplicates/moves. Scan writes are per-file transactions; incomplete scans keep existing missing-state information. Schema version 1 established the catalog tables; version 2 adds BPM analysis and correction tables as specified in [ADR-009](ADR-009-local-bpm-analysis.md), version 3 adds waveform summaries, version 4 adds a manual first-downbeat anchor as specified in [ADR-010](ADR-010-manual-beatgrid-anchor.md), version 5 adds bounded user-authored phrase sections, version 6 adds bounded manual cue points and loop regions, and version 7 adds local playlist Bridge snapshots and user-owned playlist organization. All migrations and bounded writes are transactional. A failed integrity check preserves the damaged database and sidecars under a timestamped quarantine name before creating a new empty catalog. Backup uses SQLite's online backup API and a native save dialog.

Bridge source rows keep provider/export identity separate from SAYT-local names, order, notes, hidden state and local additions. Rekordbox folder/name scope and Spotify export name scope are disambiguated with order-independent source-track fingerprints when a durable playlist ID is absent. Content changes can reuse a local playlist only when source-track overlap gives a unique mutual match. Ambiguous matches are not guessed. The Bridge export readers do not add provider authentication or remote playback.

Schema 7 is forward-only for this release: applications that understand only schema 6 refuse to open a schema-7 profile. There is no in-app catalog downgrade or restore flow. Private alpha evaluation must keep a separately exported SQLite backup and a prior-version profile snapshot before opening a newer schema against the shared alpha app identity.

The exact direct pins and third-party license strings are recorded in [`docs/licensing/third-party.md`](../licensing/third-party.md). SAYT's project license remains undecided. SQLite data contains local paths and user metadata, so it stays in app-local storage and is not uploaded.

## Verification and limits

Automated tests cover real-file indexing, unmodified source bytes, content duplicates, renamed-file recovery, cancellation, missing-file reconciliation, malformed/unsupported files, paging/search/filter/sort, collection persistence/reordering, corrupt-database preservation, independent backup integrity, phrase-section and preparation-marker track isolation/persistence/bounds/count limits, duplicate rejection, schema-v5-to-v6 and schema-v6-to-v7 migration, and Bridge identity reconciliation. Generated WAVs, compilation, and database tests do not establish waveform usability, provider synchronization, physical playback, or decoder support beyond the validated implementation.

## Reversibility and review trigger

The store is local and can be exported with SQLite backup. Revisit this decision before cross-device sync, cloud accounts, or multi-user catalogs; those add conflict and privacy requirements. Do not move catalog work into the real-time callback.
