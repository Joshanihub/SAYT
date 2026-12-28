# Milestone 1 requirements

**Status:** PROPOSED acceptance contract<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-26<br>
**Version:** 0.1.22

## Stitch redesign — DJ performance workspace

Each deck must offer a switchable jog-wheel and waveform view in the same
visual area. The jog-wheel size must be adjustable per deck and constrained to
the available space. Switching between Hot Cue, Loop and Roll / Jump must
preserve the selected wheel size and its displayed dimensions at a fixed
window size. Performance controls must remain reachable in their own scrolling
region when space is limited. On locally decoded sources, Vinyl mode renders
the movement of the platter while playing or paused. CDJ mode bends playback
or searches silently while paused. Keyboard arrows seek on seekable sources. The color filter must
process the selected deck's audio, with a bypass at center. Tap tempo sets the
manual source BPM, accounting for the current pitch. Sync aligns one deck once
to the other deck's manual BPM and beat phase when the target is seekable and
the required pitch is within range. Continuous sync remains outstanding.

## Functional requirements

1. Launch a desktop application with a two-deck workspace and output-device selection.
2. Load an actual local WAV file into either deck using the native file picker.
3. Play, pause, stop, and seek each deck independently; playback position reflects the engine state.
4. Mix both decks to a selected output device. The crossfader routes A at its left endpoint and B at its right endpoint.
5. Deck gain and low, mid, and high controls change the signal sent to the output.
6. Display duration, sample rate, channel count, and waveform peaks derived from the selected recording.
7. Return a clear error for absent devices, unsupported WAV formats, malformed data, and output stream failures. Distinguish device-list loading, an empty device list, and enumeration failure; after successful enumeration, mark a selected non-default output ID that is absent from the list as not listed instead of selected. Preserve an explicitly selected system default when it is not separately enumerated. Never label an unselected output as connected. A device switch still attempts to open the replacement if pausing the current stream errors. If opening the replacement fails, attempt to resume and retain the previous stream; report whether recovery succeeded. A failed switch leaves the prior stream usable when the OS permits recovery.
8. Release the stream and track resources on application shutdown.
9. Give button and select state changes short visual feedback, honor the operating-system reduced-motion preference, and retain clear keyboard focus indicators.
10. Keep both decks and the mixer in a deterministic, usable order at desktop, compact, and narrow window sizes; the resizable desktop window supports the existing 480 px narrow breakpoint.

## Supported WAV input in the current decoder

- Uncompressed integer PCM, 16-, 24-, or 32-bit.
- Mono or stereo.
- Sample rate 8,000 through 192,000 Hz.
- Maximum file size 512 MiB and maximum decoded length 32,000,000 frames per deck.
- Floating-point WAV, compressed WAV, more than two channels, empty audio, malformed sample data, and larger files are rejected.

The configured maximum is a safety bound, not a promise that every machine can comfortably hold two maximum-size tracks in memory. Two 32-million-frame stereo tracks require about 512 MiB for frame samples alone, before vector capacity and application overhead.

## Local MP3 playback

The native deck picker accepts MPEG Layer III files. Local files up to 512 MiB
are decoded off the control thread and analyzed for waveform peaks. After
32 million stereo frames, MP3 PCM spills into a temporary disk cache capped at
2 GiB. A worker fills a bounded random-access cache for the callback. Loading
can be cancelled during decoding and analysis. The temporary file is removed
when the track is retired normally. Files over the encoded-size limit retain
the incremental playback path with no waveform or random-access controls.
Pitch uses varispeed. Time stretching remains unavailable. Online streams
retain their separate capability restrictions.

## Verification matrix

| Requirement                           | Automated evidence                                                                                                                                                                                                                                                                                                                     | Manual evidence required                                                                                                                                                                             |
| ------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Decode actual PCM and derive waveform | Decoder tests cover valid mono PCM16 and stereo PCM24/PCM32 normalization, floating-point and three-channel rejection, sample-rate limits, empty/truncated data, missing paths, file-size limit, and decoded-frame boundary                                                                                                            | Windows native-picker runtime rejected a floating-point WAV with the decoder message and preserved the previously loaded valid track. Load two distinct PCM WAV files and confirm metadata/waveform. |
| Independent transport and seek        | Engine state, bounds, and queue tests; callback tests send play/pause/seek/stop through `Engine`, verify independent deck positions and telemetry snapshots, and reject a full-queue play without changing the other deck                                                                                                              | Confirm A and B play, pause, stop, and seek independently                                                                                                                                            |
| Crossfader                            | Endpoint and equal-power math tests; callback tests send mixer commands through `Engine` and verify both A-only and B-only rendered output                                                                                                                                                                                             | Listen at left, center, and right positions                                                                                                                                                          |
| Three-band EQ                         | Frequency-response tests for low, mid, and high bands; callback test sends each EQ control through `Engine` and measures 60 Hz, 1 kHz, and 12 kHz rendered tones                                                                                                                                                                       | Sweep each band using test tones or known material and listen for change                                                                                                                             |
| Output-device selection               | Engine tests cover CPAL stable-ID resolution after list reordering, rejection of numeric legacy IDs, and missing/default outputs; UI tests cover loading, empty results, enumeration/output errors, an absent selected ID after successful refresh, refresh, and retry; transition-policy tests cover pause/replacement/resume failure | Confirm selected physical endpoint; verify a real no-device state and safely test failed-switch recovery and reconnection                                                                            |
| Error handling and shutdown           | Decoder error cases, native command tests, and UI regression tests separating decoder errors from output-recovery controls                                                                                                                                                                                                             | Unsupported float WAV rejection through the Windows native picker is verified. Physical no-device/output-failure recovery and clean shutdown during active playback remain open.                     |
| Interaction motion and reduced motion | Stylesheet regression test checks short button/select transitions and the reduced-motion override                                                                                                                                                                                                                                      | Enable the OS reduced-motion preference; verify transitions are suppressed and keyboard focus remains visible                                                                                        |
| Responsive deck placement             | Stylesheet regression test checks desktop, compact, and narrow named grid areas                                                                                                                                                                                                                                                        | Capture the running Tauri window at 1440×900, 1280×800, and 480×700; verify both decks and mixer appear in order                                                                                     |

## Manual hardware checklist

1. Start SAYT on a machine with a physical audio output and select that device.
2. Load distinct PCM WAV files into Deck A and Deck B; verify each waveform, duration, and format metadata.
3. Start both decks. Confirm both are audible simultaneously, with position advancing only while each deck plays.
4. Independently pause, resume, seek, and stop each deck.
5. Change each deck's gain and each EQ band; confirm audible and metered changes.
6. Move the crossfader fully left, center, and fully right; confirm the intended mix.
7. Disconnect or disable the selected output if safe to do so; refresh and reselect an available output. Record the message, recovery action, whether the previous output remains usable after a failed switch, and whether playback resumes after reselection.
8. Close the app while audio is active; confirm the output stops and the process exits without a stuck device.
9. With the operating-system reduced-motion preference enabled, confirm button/select transitions stop and keyboard focus remains visible.

Record device model, OS, sample rate, WAV properties, observed failures, and test duration with the result. Until every applicable item is recorded, hardware acceptance remains owner-reported and is not independently verified.

## Screen 02 local music library acceptance contract

This feature-track contract is separate from the open M1 physical-audio gate. Its current implementation is included in the consolidated line now present on `main` through merged PR #3. The merge does not close the physical-audio, exact-viewport, or owner-acceptance gates.

The normal user workflow and catalog recovery guidance are in [`music-library-runbook.md`](music-library-runbook.md).

1. The desktop accepts library roots only through the native folder picker, recursively indexes the selected local audio formats, reports progress, and can cancel. Recursive traversal does not follow symbolic links. Source audio bytes, names, and locations are never changed by the scanner.
2. The local catalog retains content identity, selected file locations, metadata actually present in tags, format, missing state, user metadata, favorites, and user-created crate/playlist membership. Search and sort inputs are bounded/whitelisted and results are paged.
3. A complete scan may mark unseen locations missing. A cancelled or permission-partial scan must not infer missing files from folders it could not finish reading. Rescanning a moved/renamed file with the same content recovers the same track identity. Same-name files with different contents remain separate.
4. Crate/playlist creation, rename, deletion, membership, and playlist order persist through application restart. Deleting a collection never deletes the source music. A catalog backup is created only at a user-selected native save location.
5. The library distinguishes metadata-indexed formats from formats supported by the current decoder. Deck loads resolve a saved track through its selected root, invoke the existing engine command, and report success only after the engine returns success.
6. Metadata, tag artwork, BPM, and key are shown only when actually present. SAYT does not invent analysis results. Artwork preview reads the selected file on demand with explicit size/MIME checks.

The Browse view selects one catalog track for its contextual inspector. It shows metadata returned by the catalog and reads embedded artwork only for that selected track; it does not prefetch artwork for the result page. The inspector exposes the existing Deck A/Deck B load actions and a route to the full Manager. Missing, absent, loading, and unreadable artwork have distinct UI states, with an explicit retry after a read failure. A late artwork response from a previous selection is ignored.

| Scenario                                                                                | Automated evidence                                                             | Live desktop evidence required                                                                                                              |
| --------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------- |
| Real folder import, search, sort, filters, crate/playlist persistence and order         | `sayt-library` tests over temporary directories and real generated audio files | Owner selects a genuine music folder; search a real tagged/filename track; create/reorder collections; restart and confirm persistence      |
| Deck routing and format truth                                                           | Catalog path checks plus existing engine decoder tests                         | Load one accepted PCM WAV into each deck and confirm the engine snapshot; try one unsupported indexed format and observe explicit rejection |
| Duplicate, rename/move and missing file                                                 | Content-identity, moved-file, and missing-state regression tests               | Move/rename a selected real file, rescan its folder, and confirm identity recovery and missing state                                        |
| Cancellation, malformed metadata, permission/traversal errors, and large catalog paging | Scanner cancellation, malformed-file, and 10,000-row paged-query tests         | Observe cancellation/progress against the chosen folder; permission error is NOT RUN until a safe representative folder can be selected     |
| Runtime layout                                                                          | Frontend tests and production build                                            | Capture the running library at 1440×900, 1280×800, and narrow size; check focus, scroll areas, and error/empty states                       |

The 10,000-row test verifies search paging against catalog rows; it is not evidence of 10,000-file scan throughput. Physical audio output and sustained performance-control tests remain separate M1 acceptance items.

## Screen 03 — Playlist and Collection Bridge first import slice

**Status:** PROPOSED acceptance contract; local export import is implemented in this branch and provider-connected sync remains open<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-26<br>
**Version:** 0.3

This M4 slice imports user-selected local exports into a durable source snapshot. It does not log in to streaming accounts, poll provider APIs, write to external playlists, or grant remote playback. Account connection, provider permissions and remote synchronization require separate accepted designs and provider capability checks. Stream resolution is distinct from import: this slice resolves only to indexed local tracks that the engine can actually load, and keeps other entries visible as unavailable.

1. Import fixed ordered playlists from rekordbox DJ_PLAYLISTS XML, Traktor NML, Apple Music/iTunes XML library exports, Spotify Playlist/YourLibrary JSON exports, and Google Takeout YouTube Music CSV files. Preserve source IDs where present, repeated entries, names, source order and metadata available in the export.
2. Store provider, export-file and playlist identity with each imported snapshot. Reimporting the same export updates source metadata and items in place. Source order refreshes until the user chooses local reordering; afterwards source order continues updating separately and the local order is retained. Locally added entries, name, hidden state and notes survive source refresh.
3. Mark source tracks removed from their export without silently deleting their local records. Mark source playlists missing when absent on a later import from the same export file. Rekordbox playlists without stable IDs use folder path and playlist name as their identity scope; renames or moves therefore appear as a missing old playlist and a new playlist. Within that scope, same-name playlists without provider IDs use an order-independent source-track fingerprint so source reordering does not swap SAYT-local state. A changed snapshot may retain its prior playlist identity only when source-track overlap gives a unique mutual match. Ambiguous matches remain separate rather than transferring local names, notes, hidden state, or manual mappings. Identical same-name siblings have no distinguishable provider identity; source occurrence is the deterministic tie-breaker.
4. Match against local catalog paths or unique normalized title/artist plus compatible album or duration metadata. Ambiguous, incomplete, unavailable or missing source entries remain visible and unresolved. Manual mapping is retained only while imported track metadata is unchanged. Show whether each match can load in a deck; unsupported local formats never become enabled deck actions.
5. A playlist can add a local catalog track, keep local notes, hide entries, rename and reorder without changing the source export. Repeated source entries remain distinct; duplicate local additions are prevented.
6. Import requires an explicit native file selection. Each import is bounded to 32 MiB and runs as a database transaction. Cancellation of the file picker changes no catalog state. A malformed or oversized export reports an actionable error and leaves the previous snapshot intact.
7. Stream accounts, account status, permissions, artwork refresh, external edits, album/artist collection import, Tidal, and Serato crate parsing are not implemented by this slice. Traktor smart lists are not materialized. YouTube video identifiers alone do not establish music identity or playability.

| Scenario                             | Automated evidence                                                                                                              | Runtime evidence required                                                                            |
| ------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| Export parsing, metadata and order   | Parser fixtures for each implemented format, malformed input, repeated and missing entries                                      | Import representative exports from the supported desktop provider versions                           |
| Refresh and local organization       | Catalog tests for source reorder, user reorder, added items, notes, hidden items, changed source metadata and removed playlists | Reimport changed exports in the packaged app and restart to confirm durable state                    |
| Track resolution and deck capability | Unique/ambiguous/local matching, stale manual match invalidation and unsupported-format states                                  | Load an actually matched local PCM WAV into each deck; no stream playback claim                      |
| Account and online resolution        | Not implemented                                                                                                                 | Separate provider authorization, permission, service availability and source-specific playback gates |

**Recorded runtime evidence, 2026-12-26:** one generated rekordbox export was imported into the private Windows package, matched by local file location, loaded to Deck A while stopped, reimported without duplication, and confirmed present after normal app relaunch. This does not complete the representative-export, each-deck, account, provider, hardware, or acceptance gates in the table.

## Screen 04 — Local BPM analysis first slice

**Status:** PROPOSED feature-track contract<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-20<br>
**Version:** 0.8

The first real Track Preparation capability is available both in the selected-track inspector in the local library and through the dedicated Preparation workspace. The workspace reuses the native catalog's track list, selected-track identity, BPM state, corrections, and saved waveform; it does not accept arbitrary paths or create a second analysis store. Its wider responsive layout emphasizes the selected track, catalog-backed metadata, and the actual saved 160-peak preview. Half/double presets and manual Tap BPM stage a correction in the existing input and require an explicit Save correction action before persistence. Tap BPM is operator-timed input, not audio analysis. A manual 4/4 grid anchor can be set per catalog track and previewed over the saved waveform; it uses the available effective BPM (saved correction, confident analysis, or in-range file tag) and does not claim automatic downbeat detection or quantized deck playback. A manual phrase-section editor stores bounded, non-overlapping, timestamped user annotations by catalog track identity and overlays those saved ranges on the waveform. The manual cue/loop editor stores bounded, timestamped user annotations by catalog track identity; these markers are not deck hot cues or active loops. Automatic phrase analysis is now implemented in source as separate reviewable proposals, as specified below. M3 automatic beatgrid, musical-key, and phrase source implementations remain unverified in the desktop app; representative-music accuracy and founder acceptance remain open. Key estimates and user corrections remain separate from file metadata. Automated tests were added but not run. Vocal/stem analysis, cue/loop suggestions, further deck application of preparation markers, and precision beat-jump controls remain open.

1. Analysis is started for a selected catalog track ID; the UI cannot submit an arbitrary filesystem path. The native catalog resolves and canonicalizes the file under its registered root. Missing, unsupported, unreadable, or changed files fail with an actionable message and do not receive a result.
2. The current analyzer accepts only the existing decoder's 16/24/32-bit integer PCM WAV, mono/stereo, 8,000–192,000 Hz, up to 512 MiB and 32,000,000 frames. It reads and analyzes on a bounded cancellable worker outside the CPAL callback. Only one BPM analysis runs at a time. The file identity is checked before and after processing; cancellation persists no partial result.
3. The versioned estimator uses a 100 Hz RMS-onset envelope and normalized autocorrelation in the 60–200 BPM range. It stores a candidate, `estimated` or `uncertain` status, algorithm version, and a 0–1 periodicity heuristic. Alternative tempo percentages report normalized autocorrelation only; they do not establish phase or bar one. The score is not a probability. Weak/silent/short input and plausible half/double-tempo matches remain uncertain; the UI labels uncertain values as candidates for review.
4. File-tag BPM remains unchanged. A user correction is stored in a separate SQLite table and accepts finite values from 30 through 300 BPM. Results are cached by content identity and algorithm version. Effective BPM is manual correction, otherwise confident analysis, otherwise an in-range file tag. Uncertain candidates are not sent to deck beat controls. Loading the selected track passes that BPM into the existing deck-local manual BPM control using the loaded deck snapshot's engine `source_track_id`; the catalog file-byte hash and engine decoded-PCM identity are different ID domains. Passing the catalog ID fails the engine's stale-track guard.
5. The same bounded PCM pass computes 160 normalized waveform peak bins. Peaks are quantized into a 160-byte catalog record with source identity and encoding version, and shown in the selected-track inspector after analysis. Reopening the catalog restores the same peak vector; unsupported or corrupt peak records return no waveform and an actionable error.
6. No beatgrid, key result, phrase map, loudness result, cue suggestion, loop suggestion, or music-library compatibility score is inferred from BPM or waveform analysis.
7. The Preparation route uses the same catalog query and selected catalog track ID as the Library. Track selection always comes from the catalog UI; changing selection must keep asynchronous waveform and analysis results attached to their track ID. BPM, beatgrid, and phrase actions stay bound to the initiating catalog track, and a late completion must not replace another track's drafts, sections, or feedback.
8. BPM `/2` and `×2` presets use the valid correction draft when present, otherwise the effective BPM. They stage a one-decimal correction only when the input and result are within 30–300 BPM; they never save automatically. Missing, uncertain-only, non-finite, or out-of-range tempo values disable the applicable preset.
9. Manual **Tap BPM** uses monotonic UI tap timestamps, waits for at least three taps, and averages at most the four most recent intervals. Each interval must be 200–2,000 ms; an out-of-range interval restarts the sequence. A valid 30–300 BPM result is rounded to one decimal and staged in the correction draft only. Track selection clears the tap sequence, and persistence still requires **Save correction**. **Clear** discards an unsaved BPM draft, clears tap history and feedback, and removes any saved BPM correction without resetting the separate manual beatgrid anchor. This is a manual timing aid, not analysis of the selected audio.
10. Manual **4/4 beatgrid** editing requires a saved effective BPM and known track duration. The user enters the first downbeat in seconds at millisecond precision; **−1 ms** and **+1 ms** adjust the draft within the track, **Set downbeat** explicitly saves it, and **Reset grid** removes it. The offset is stored separately by catalog content identity; edits preview with dashed markers over the existing 160-bin waveform and become solid only after save. Save and reset completion feedback remains scoped to the initiating selected track. Marker generation is bounded to 256 displayed bars. It is a manual alignment aid; it does not infer beats, alter BPM correction, quantize deck transport, or claim sample-accurate timing.
11. The **manual phrase map** accepts only the section labels Intro, Groove, Build, Drop, Break, Climax, Extension, and Outro. Each user-authored section has millisecond start/end boundaries, must have a positive range within the known track duration, may not overlap another saved section for that track, and is limited to 64 sections. Add and remove operations persist immediately in the schema-v5 local catalog, remain isolated by catalog track identity, and show saved sections in timeline order as colored waveform regions and accessible section cards. If selection changes while an add/remove command is pending, the command remains bound to its original catalog track ID and its completion must not replace the newly selected track's sections, drafts, or status. The manual editor does not infer bar counts or generate sections; automatic proposals are separate review-only records as specified in **M3 Screen 04 automatic phrase proposals** below.
12. **Manual cue points and loop regions** accept a user-entered name and millisecond-precision position or start/end range within the known track duration. A track can store at most eight cue points and eight loop regions; duplicate cue positions and duplicate loop ranges are rejected. Add/remove persists immediately in schema v6 and is scoped to catalog track identity. Saved cues and ranges render over the waveform and remain readable when duration metadata is unavailable; editing is disabled until a valid duration is known. Load failures expose a retry and disable edits until saved state is read successfully. Selection changes during a write keep it bound to the initiating catalog track, and late completion cannot replace the newly selected track's markers or feedback. These user-authored annotations are not inferred, are not connected to deck hot cues or loops, and do not change playback.

| Scenario                                                     | Automated evidence                                                                                                            | Live desktop evidence                                                                                                                           |
| ------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| Known tempo, silence, short input, and half/double ambiguity | Deterministic WAV fixtures verify a confident 60 BPM pulse, uncertain 120 BPM pulse, silent and short cases                   | Analyze known temporary fixtures; inspect reported candidate and uncertain state                                                                |
| Unsupported, malformed, missing, stale, and changed source   | Decoder format checks, malformed WAV rejection, pre/post content identity, cancellation                                       | Analyze one unsupported and one changed fixture; confirm no result is saved                                                                     |
| Cancellation and bounds                                      | Cancellation checks during decoding and tempo correlation; file/frame limits; no partial save                                 | Cancel a long temporary WAV and confirm progress stops and no BPM result appears                                                                |
| BPM, waveform, and manual-grid persistence                   | Schema v1-to-v4, v2-to-v4, v3-to-v4 migrations, anchor persistence/clear/bounds, BPM correction, and effective-deck-BPM tests | Restart SAYT and confirm saved waveform, tag, analysis, correction, and manual anchor remain distinct and restore for the same catalog identity |

The 0–1 periodicity score and the 60–200 search range are an initial engineering choice, not a validated commercial-music accuracy claim. The 160-bin waveform is a compact display summary, not a lossless audio signal. A representative, licensed test corpus and manual beat references are required before SAYT advertises analysis accuracy beyond deterministic fixtures.

## M4 offline interoperability

- Import Serato .crate files through the native picker. Read vrsn and ordered
  otrk/ptrk records, preserve duplicate paths and keep unmatched entries.
  The supported version is 1.0/Serato ScratchLive Crate. Preserve subcrate
  ancestry encoded with %% in the filename when present. Do not infer a drive
  mount from relative track paths.
- Import Traktor SMARTLIST definitions and their SEARCH_EXPRESSION query.
  Materialize supported version-1 text rules against the exported collection
  in collection order. The supported fields are ARTIST, GENRE and TITLE with
  contains, equality and inequality, joined by AND/OR and parentheses.
  Unsupported rules or insufficient metadata retain their definition and
  report why no snapshot was produced. Reimport to refresh the snapshot.
  Traktor's live evaluation and display sorting are not reproduced.
- Import Soundiiz TIDAL JSON or CSV as a playlist, liked tracks, saved albums
  or followed artists. Validate the platform and item type when supplied.
  Keep source entities separate from ordered collection membership and local
  names. Store supplied identifiers, metadata and explicit relationships.
  The SAYT interchange CSV remains a separate format.
- Review Soundiiz exports before writing the local source catalog. Playlist
  imports use Bridge matching and preserve the export order, repeated source
  entries and available metadata. Album, artist and liked-track exports show
  their available metadata and duplicate source IDs before confirmation.
- A Bridge playlist can be reviewed as a Soundiiz handoff. Send only after the
  user confirms the playlist title and track list. The public endpoint accepts
  1–200 tracks and returns a temporary review link; SAYT reports link creation
  separately from the user's transfer in Soundiiz. Importing a private
  Soundiiz account playlist remains unsupported by this local export workflow.
  Soundiiz documents its account User API as a Creator-subscription feature in
  preview; SAYT does not call it. See https://soundiiz.com/api and
  https://soundiiz.com/api/doc/public_import.
- Preserve existing Bridge snapshots, offline OpenSubsonic data and playback
  behavior across the catalog migration. Imports never modify source files.
- Review user-selected OpenSubsonic JSON snapshots before storing them in the
  separate offline metadata catalog. A selected getPlaylist response can also
  be reviewed in Bridge for local matches. Preserve source order, repeated and
  incomplete entries, and require confirmation before either persistence
  action. SAYT does not query an OpenSubsonic server in this offline workflow.
  Live browsing through getPlaylists/getPlaylist remains unsupported. See
  https://opensubsonic.github.io/docs/api-reference/.

## M3 Screen 04 automatic beatgrid

- Analyze only a selected catalog track through the shared bounded integer PCM
  WAV decoder and analysis worker. Check the content digest before and after
  decoding. Cancellation or failure must not save partial results.
- Store the versioned candidate, source digest, analysis time, tempo, interval,
  beat phase, optional downbeat, heuristic score, alternatives and uncertainty
  separately from manual BPM corrections and manual downbeat anchors.
  Reopening checks the file digest and algorithm version before showing a
  candidate as current. Changed files require a rescan.
- Present actual candidate markers over the saved waveform. Phase alone
  does not identify bar one. Algorithm v2 requires repeated low-frequency
  attacks and sustained spectral transitions that distinguish one of four
  rotations across the recording. Ambiguous rotations remain unresolved
  independently of beat-phase confidence. The user must explicitly apply a confident
  tempo or save an edited, user-reviewed downbeat. Clearing a candidate
  leaves all manual corrections and anchors intact. Version-one results are
  stale until reanalysis. Reanalysis preserves manual phrases, cues and loops.
- Keep deck behavior unchanged. An explicitly saved BPM correction uses the
  existing deck handoff. A manual downbeat remains a preparation annotation.
  No automatic cue, loop or quantized transport action follows analysis.
- Keep the remaining Screen 04 work open for cue/loop suggestions,
  vocal/stem analysis and any additional manual-to-deck handoff.

## M3 Screen 04 musical key

- Analyze supported local PCM WAV audio through the shared cancellable decoder.
  Keep the versioned tonal estimate, alternatives and heuristic score separate
  from source tags and user-authored corrections.
- Mark insufficient tonal evidence, conflicting portions and close profile
  matches as uncertain. Never treat a candidate as a saved correction.
- Permit explicit review, correction and clearing of the correction. Preserve
  all other preparation and Bridge records during analysis and migration.
- Recheck file identity and algorithm version on restore. Changed files or
  versions require reanalysis; cancellation must not persist partial results.
- Key estimates do not alter playback pitch or deck state.
- Display the embedded file key, automatic estimate and manual correction
  separately. Reanalysis cannot replace a correction. The schema-v12 change
  is additive and preserves existing preparation and Bridge records.

## M3 Screen 04 automatic phrase proposals

- Analyze a selected, current catalog PCM WAV through the shared bounded
  decoder. The shared pass retains four compact structural frames per second
  from RMS and low/mid/high energy, positive RMS change, and spectral flux;
  analysis does not retain decoded audio. Apply the 512 MiB and 32,000,000
  frame limits, cancellation, and source-content checks before and after the
  decode. No audio is uploaded.
- Algorithm `multiscale-structure-v1` compares feature summaries on both
  sides of candidate boundaries at 2, 8, and 24 second scales. Normalize
  energy, spectral-balance, transient and flux changes, combine them with
  weights 0.35/0.35/0.20/0.10, smooth neighboring candidates, require a 0.24
  local score, keep boundaries at least 6 seconds apart, and cap the result at
  24 internal boundaries and 25 proposals. A segment must be at least 6
  seconds. Repeated activity can support a whole-track Groove proposal when
  no transition is selected.
- Interpret Intro/Outro from relative edge energy, Break from reduced energy
  between stronger passages, Build from a rise across a section, Drop from an
  energy arrival, and Groove from repeated transient/flux activity. Otherwise
  leave a structural interval unclassified. These are conservative rules,
  not a trained semantic model. Scores and confidence tiers are heuristics,
  not probabilities or demonstrated commercial-music accuracy.
- Use a manual 4/4 anchor plus effective BPM first, then a current estimated
  downbeat, then beat phase. Four-beat snapping is only used with manual or
  estimated bar one; phase-only alignment is explicitly labelled as beat
  phase, and boundaries outside the 20%-of-beat / 500 ms tolerance remain at
  elapsed-time positions. Track edges are not claimed as detected bars.
- Schema v13 adds separate track-analysis and automatic-proposal tables.
  Store source digest, algorithm version, analysis time, analyzed duration,
  boundary evidence, heuristic confidence and review state. Keep up to eight
  analysis records per track and 25 proposals per run. A changed source or
  version is stale. Cancellation or failure saves no partial analysis.
  Reanalysis of the same digest/version carries an edit, rejection or
  acceptance forward only when the detected boundary pair and original label
  still match; accepted rows retain their existing manual-section link.
- The Preparation inspector presents dashed/hatch automatic intervals apart
  from saved manual regions. Users can edit times and labels, reject, or
  explicitly accept a valid labelled proposal. Acceptance reuses the manual
  section transaction and its 64-item, duration and non-overlap checks.
  Overlaps become conflicts and never alter manual annotations. Manual
  sections remain separately authored and persisted.
- Source-level regression cases cover multiscale edge changes, gradual build,
  reduced-energy break, repeated activity, silence/ambiguous material, beat
  phase/downbeat/anchor distinctions, bounded features, cancellation, source
  identity, review persistence, explicit acceptance, and v12-to-v13
  preservation. Tests, builds, formatters, launches and CI for this slice are
  NOT RUN. Desktop behavior, owner-selected real music, runtime accuracy and
  founder acceptance remain unverified.

## M3 Screen 04 automatic cue and loop suggestions

- Analyze only the selected, current catalog PCM WAV with the shared bounded
  decoder and worker. Keep suggestions in separate versioned storage from
  user-authored cue points, loop regions and phrase sections. Check the source
  SHA-256 before analysis, after decoding, and before saving. Cancellation or
  failure must leave no partial analysis record.
- Algorithm `pcm-cue-loop-suggestions-v1` scores PCM transitions at 2- and
  8-second contexts. A reviewed manual phrase section or explicitly accepted
  phrase proposal can supply a tentative name and source reference only when
  its boundary is near a measured PCM transition; a section label alone never
  creates a cue. Do not propose existing cue positions or claim musical
  accuracy from a generated fixture.
- Loop candidates compare adjacent 2–16-second feature regions for transient,
  spectral-band and energy similarity. Require the versioned similarity and
  activity thresholds, reject silence/static material, and suppress duplicate
  saved ranges. Do not generate standard DJ loop lengths without measured
  repetition evidence.
- Prefer a saved manual 4/4 anchor, then a current estimated downbeat, then
  beat phase. Phase-only alignment must say bar one is unresolved. If snapping
  exceeds the configured tolerance, keep elapsed time or omit the candidate.
  Loop duration is the difference between its persisted start and end times.
- Schema v14 adds analysis identity and separate suggestion rows. Store source
  digest, algorithm version, coverage, time, type, proposed and edited values,
  evidence, heuristic score, alignment, review state and accepted marker ID.
  Keep at most eight candidates of each type per run and eight analysis runs
  per track. Reanalysis carries a review only for a matching candidate on the
  same source and algorithm. A source or algorithm change makes the saved
  analysis stale.
- Preparation supports progress, cancellation, editing, rejecting, and
  explicitly accepting each cue or loop. Acceptance calls the existing manual
  marker validation path, including known duration, millisecond bounds,
  duplicate checks and eight-marker limits. Limit or duplicate failures remain
  visible as conflicts. Acceptance never assigns a Hot Cue, seeks a deck,
  activates a loop, changes tempo, or alters mixer/playback state.
- Screen 04 source regression coverage includes repeated and unstable PCM,
  silence and weak transitions, reviewed section evidence, existing-marker
  suppression, manual/estimated/phase/elapsed alignment, cancellation,
  same-source review carry-forward, edit/reject/accept, duplicate conflict and
  schema-v13 preservation. Synthetic fixtures do not establish commercial
  music quality. Runtime, representative-music evaluation and founder
  acceptance remain separate gates.

### Phase 2 Library, Preparation and Bridge

- Browse the local catalog with search, sorting, filters, collections, folder
  navigation, track details and deck-specific load actions. Render a bounded
  row window and request artwork for visible rows.
- Analyze supported WAV and MP3 using shared offline decoded samples. Keep
  content identity, cancellation, manual annotations and live deck state
  separate. Analysis is limited to 512 MiB and 32,000,000 frames.
- Stage supported file imports for review before persistence. Show existing
  source imports and match counts. Require manual review for ambiguous or
  title-and-artist-only matches. Preserve source order and local organization
  on refresh.
- Native visual and artwork verification remains a founder review prerequisite.
  Automated catalog tests do not establish native rendering or listening quality.
