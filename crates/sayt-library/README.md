# SAYT local music catalog

`sayt-library` indexes local audio selected by the desktop user. It stores a SQLite catalog under app-local data and keeps source audio in place. It does not contact providers or modify music files. Preparation features include BPM, versioned musical-key estimates, automatic beat-phase and conservative downbeat candidates, user-authored phrase sections, named cue points/loop regions, and reviewable automatic cue/loop suggestions. The shared validated integer PCM WAV decoder supports local analysis outside the audio callback. Key estimates and manual corrections remain separate from file metadata. Cue and loop annotations are keyed to catalog track identity and do not bind to active deck hot cues or loops. Automatic phrase and marker suggestions are stored separately from manual annotations and require explicit review before acceptance. Representative-music accuracy and desktop runtime acceptance for automatic analysis remain unverified.

The desktop calls `scan_roots` only with paths returned by Tauri's native folder picker. Recursive traversal does not follow symbolic links. Track identity is SHA-256 of file contents; identical files can have multiple saved locations, while different contents never collapse because their names match. A cancelled or partial scan does not mark unseen files missing. Missing state is reconciled only after a complete scan or an explicit filesystem check.

Metadata is read from supported audio containers through Lofty. A format being indexed does not mean the deck can play it. The current deck decoder accepts only validated integer PCM WAV: 16/24/32-bit, mono/stereo, 8–192 kHz, within the size and frame limits in [`docs/REQUIREMENTS.md`](../../docs/REQUIREMENTS.md). The engine revalidates samples at load time. Artwork is read on demand only for the selected track in Browse or Manager, bounded by source and image limits, and is not copied into the audio file or sent over the network. Browse does not fetch artwork for every row in a result page.

The catalog uses schema versioning, SQLite transactions, corruption quarantine, a native save dialog for online backup, and paged/searchable queries with a whitelisted sort key and a 256-character search limit. Collections are local catalog records; deleting a crate or playlist never deletes tracks or source files.

Local BPM analysis is limited to the same validated PCM WAV format, 512 MiB file limit, and 32,000,000-frame limit as the current deck decoder. It computes a 100 Hz RMS onset envelope and bounded normalized autocorrelation over 60–200 BPM. The 0–1 score is a periodicity heuristic, not a calibrated probability; weak, silent, and plausible half/double-tempo results are marked uncertain. The same PCM pass produces 160 normalized waveform peak bins, stored as 160 quantized bytes with catalog content identity and encoding version. Unsupported or malformed saved waveform records return an actionable error. Results are cached by content identity and algorithm version. Manual corrections are stored separately from the file's BPM tag and the analysis result, and use the current 30–300 BPM deck-control range. Cancellation does not save a partial result. A stale or changed source file must be rescanned before analysis.

When a library track is loaded into a deck, SAYT applies a user correction first, then a confident local estimate, then a usable file BPM tag. Uncertain candidates are never passed to Beat Jump or Loop Roll. Deck-local manual edits continue to clear when the track changes. Manual phrase sections use one of eight fixed structural labels with millisecond boundaries, are limited to 64 non-overlapping sections within the catalog duration per track, and are stored separately from audio metadata and BPM results. Manual preparation allows up to eight named cue points and eight named loop regions per track, with millisecond boundaries checked against known duration. If duration is unavailable, existing annotations remain readable but new edits are rejected.

Automatic phrase analysis (`multiscale-structure-v1`) reuses the PCM decode
and aggregates four quarter-second observations per second: RMS, normalized
low/mid/high energy, positive RMS change, and spectral flux. It compares
before/after feature means over 2, 8, and 24 second contexts; keeps candidates
with a weighted heuristic score of at least 0.24; spaces internal boundaries
by at least six seconds; and caps one run at 25 proposals. The feature vector
and intermediate score arrays are bounded by the decoder's maximum duration.
Intro/Outro, Break, Build, Drop, and Groove labels use relative energy and
repetition rules. Other or ambiguous passages remain unclassified. Scores and
low/moderate/strong tiers are heuristics, not probabilities or a commercial
music accuracy claim. Beat-phase alignment does not imply bar one; only a
manual anchor or estimated downbeat can support four-beat alignment.

Schema v13 stores track analysis identity/version/coverage and separate
proposal records with boundary evidence and review state. Changed content or
algorithm version makes a run stale. Cancellation rolls back the run. Up to
eight analysis runs and 25 proposals per run are retained. Same-source,
same-version reanalysis carries forward matching edits, rejection and linked
acceptance only when the original candidate boundaries and label still match.
An explicit acceptance inserts through the manual phrase validation path;
manual sections are never overwritten, and overlaps are reported as a
conflict. Source regression tests are present but have not been executed.
Desktop runtime, representative real-music quality and founder acceptance
remain unverified.

## Automatic cue and loop suggestions

`pcm-cue-loop-suggestions-v1` reuses the bounded shared PCM feature pass. Cue
analysis compares RMS, normalized low/mid/high energy, attack and flux across
2- and 8-second contexts. Reviewed manual phrase sections and explicitly
accepted automatic phrase sections may label a candidate only when a measured
transition is nearby; section labels alone do not create cues. Loop analysis
compares adjacent 2–16-second regions and requires transient correlation,
spectral and energy similarity, and active non-static audio. Manual anchor,
estimated downbeat and beat-phase alignment remain distinct; phase is never
represented as known bar one.

Schema v14 stores marker-analysis identity separately from cue and loop review
rows. It retains source SHA-256, version, coverage, analysis time, original and
editable marker values, derived loop duration, evidence, alignment, review
state and the accepted manual-marker ID. Reanalysis carries a decision only
for the same source/version and matching candidate identity. Changed content
or analyzer version marks the saved analysis stale. Cancellation rolls back
partial writes. The candidate list is bounded to eight cues and eight loops
per analysis and eight history records per track.

Acceptance uses the same transaction-level manual marker validation as
user-authored markers: known duration, ordered boundaries, duplicate checks
and eight saved markers per type. Duplicate or limit errors remain visible as
conflicts. Accepted catalog markers do not change deck state, playback, pitch,
Hot Cues or active loops. Targeted regression tests cover synthetic repeated
and unstable patterns, silence, weak transitions, reviewed-section evidence,
timing classifications, duplicate suppression, reanalysis review carry-forward,
edit/reject/accept, conflict recovery, cancellation and v13-to-v14 migration.
Synthetic fixtures do not demonstrate commercial-music accuracy.

Run the library regression suite from the repository root with `cargo test -p sayt-library`. It uses temporary directories and actual generated audio files for scanner tests; the 10,000-row search test isolates paging behavior and is not a scan-throughput benchmark or a user-library demonstration.

For the current operator flow and recovery steps, see [`docs/music-library-runbook.md`](../../docs/music-library-runbook.md).

## Playlist Bridge import

The local catalog can import rekordbox DJ_PLAYLISTS XML, Traktor NML fixed playlists, Apple Music/iTunes XML, Spotify account-export JSON, and Google Takeout YouTube Music CSV. The desktop obtains file paths from its native picker. Source snapshots and local names, order, added tracks, hidden state and notes persist independently. Reimport updates source entries without writing to the external file. Removed entries and unmatched items remain visible.

When Rekordbox or a Spotify export does not provide a stable playlist ID, SAYT scopes identity to the Rekordbox folder/name path or Spotify playlist name and uses an order-independent source-track fingerprint. A changed snapshot can reuse the former identity only when source-track overlap gives a unique mutual match; ambiguous or zero-overlap matches are kept separate. Reconciliation reads active snapshots only and applies deterministic playlist-pair and shared-track comparison budgets to the entire import. Identical same-name siblings without provider IDs remain indistinguishable beyond their source occurrence.

Only a unique local catalog match is eligible for deck loading, and the decoder capability is checked separately. There is no streaming playback, account connection, provider API synchronization, Tidal integration, Serato crate reader, or album/artist collection importer in this slice. Traktor smart lists are skipped. See [`docs/REQUIREMENTS.md`](../../docs/REQUIREMENTS.md) for the Screen 03 contract.
