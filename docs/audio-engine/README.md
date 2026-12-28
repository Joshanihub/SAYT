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

Bridge's offline OpenSubsonic browser imports user-selected UTF-8 JSON files,
up to 32 MiB each. The response must contain a successful
`subsonic-response` envelope with one of the following structures.

- `searchResult3.song` contains a list of song objects.
- `song` contains the single song returned by getSong.
- `playlists.playlist` contains playlist summaries returned by getPlaylists.
- `playlist` contains a getPlaylist result with its `entry` array when available.

Choose **Import JSON as library** to create a library from a file. Select that
library and choose **Add JSON from this source library** to add other responses
from the same source. Importing the same file as a new library refreshes the
library originally identified by that file's location. Library names initially
use the file name. Earlier OpenSubsonic Bridge imports are copied into separate
offline libraries during the catalog migration; their original Bridge records
remain available.

Song IDs are strings scoped to the chosen library. Playlist IDs are scoped the
same way. Playlist entries retain their source positions and repeated IDs.
A playlist summary does not contain track entries. Import its getPlaylist
response into the same library to browse them. An entry with no song ID is
shown as a missing reference. A song with no title remains labeled unavailable.
Reimporting playlist detail replaces that playlist's ordered references;
importing a summary does not erase previously imported entries. Track fields
missing from a later response retain previously imported values.

The browser searches imported titles, artists, albums and song IDs. It displays
source attribution, optional duration and artwork ID, and unknown licensing.
Artwork IDs are metadata only and are not fetched. No server connection,
live search or OpenSubsonic playback is provided. Imported entries cannot load
to a deck. Local audio and Audius playback remain separate.

Select a library and choose **Remove offline library**, then confirm, to remove
its offline metadata from SAYT. Original JSON files and any older Bridge records
are unchanged. Offline libraries are stored in the existing local music catalog
and persist across normal application sessions.

## Local checks

```powershell
cargo test -p sayt-engine --locked
cargo clippy -p sayt-engine --all-targets --locked -- -D warnings
```

For a full desktop test, use the manual hardware checklist in `REQUIREMENTS.md`. Never infer real output, latency, or dropout performance from these unit tests.

## Offline Bridge interoperability

Serato crate import reads the documented vrsn and ordered otrk/ptrk records
from user-selected .crate files. Paths are relative to a source drive. SAYT
does not infer a drive mount or crate hierarchy from track names. Subcrate
ancestry encoded with %% in the filename is displayed when present. Each file
is a separate source snapshot, so one track can appear in multiple crates.

Traktor NML import retains Smartlist query text and version. Supported
version-1 ARTIST, GENRE and TITLE text comparisons are evaluated against
the imported collection in its source order. Unsupported expressions,
missing collection fields and evaluation limits are reported in the
Smartlist details. Reimport refreshes the snapshot. Traktor's dynamic
evaluation and display sorting remain in Traktor.

Soundiiz TIDAL imports accept JSON arrays or Soundiiz CSV with platform and
the appropriate trackId, albumId or artistId column. Choose playlist,
liked tracks, saved albums or followed artists before selecting the file.
Source IDs and metadata are retained. Albums, artists and track collections
use typed entities and ordered memberships; a playlist uses the existing
Bridge playlist snapshot. Artwork and source URLs are metadata only.
No TIDAL account connection or playback is provided.

Format references include the [Serato crate record description](https://github.com/mixxxdj/mixxx/wiki/Serato-Database-Format),
[Traktor playlist documentation](https://docs.native-instruments.com/ni-tech-manuals/traktor-pro-manual/en/working-with-playlists),
[Traktor query examples](https://community.native-instruments.com/discussion/9203/smartlist-conditional-logic-and-or-which-includes-matching-key-and-adjacent-key/p2),
and [Soundiiz export column descriptions](https://support.soundiiz.com/hc/en-us/articles/38063068900754-How-to-Export-Your-Playlists-and-Favorites-to-a-File).

## Automatic beatgrid analysis

The local library reuses the existing integer PCM WAV decoder, 100 Hz RMS
envelope, waveform generation and single analysis-worker policy. Inputs are
limited to mono/stereo 16-, 24- or 32-bit integer WAV, 8-192 kHz, 512 MiB
and 32 million frames. No network or audio callback is involved.

Positive envelope differences form the onset signal. Normalized
autocorrelation searches 60-200 BPM. Up to eight local peaks are refined
using nearby transient intervals and ranked by correlation, phase alignment
and occupied beat slots. Up to four alternatives are retained. The score
combines these heuristics and phase concentration. It is not a probability.
Weak evidence or similar alternatives yields an uncertain result.

Beat phase is a position within one interval. Algorithm
`rms-onset-phase-v2` evaluates bar position separately. During the same PCM
pass, a per-channel 150 Hz one-pole low pass and its residual produce two
mean-square energy bands per 10 ms window. No FFT or second decode is used.
The existing 512 MiB / 32 million frame limits apply. Cancellation is checked
during decoding and during beat and bar feature extraction.

For each beat, the first 20% of the interval is compared with the preceding
18% to 4%. A kick-like attack requires at least 65% of positive band-energy
rise in the low band and low-band rise of at least 15% of attack energy.
The middle 35% to 85% measures sustained low-band energy as a fraction of
both bands. For each of four rotations, compare mean texture in the two
beats before and after the boundary. A rotation scores the absolute change
only when it is at least 0.18 and the boundary has a kick-like attack.
The attack and sustained texture are separate observations, not statistically
independent proof of musical meter.

Each complete four-beat group votes only if its best rotation exceeds the
runner-up by at least 0.08. At least 12 complete groups, 60% coverage of
their span, and at least three groups in each chronological third are
required. The winner needs 70% of all complete groups, 60% in every third,
an average score margin of 0.08 and a run of three consecutive votes.
The first boundary in that run is the estimated position. Beat timing must
also be confident with phase concentration at least 0.80. The metrical
score is overall agreement times the weakest third's agreement times
the average margin divided by 0.30 (capped to 0–1). It is a heuristic,
separate from tempo confidence and not a probability.

Equal rotations, competing kicks, high-band backbeats, sparse evidence or
changing patterns can leave bar one unresolved while preserving phase.
Silence and intros do not supply complete bars. A low-frequency sound may
be non-kick bass, and a texture change may occur away from a musical
boundary. Repeated arrangements can still favor the wrong rotation.
This is a constant-tempo 4/4 estimate requiring user review, not a confirmed
downbeat. Variable tempo, syncopation and meter changes can defeat it.
Representative independent music evaluation is outstanding.

Schema v11 stores candidates by track, source digest and algorithm version.
Version-one candidates become stale and require reanalysis. Current-version
results take precedence over historical versions even if timestamps tie.
The file is hashed before and after analysis and before restoring or applying
a candidate. Cancellation rolls back an uncommitted result. Manual corrections
and anchors are separate. Applying tempo uses the existing manual BPM deck
handoff. The anchor remains a preparation annotation and does not provide
sample-accurate sync or quantized transport.

## Musical key analysis

The shared local integer PCM WAV pass optionally collects tonal evidence.
Stereo channels are averaged to mono, filtered by three cascaded 1.8 kHz
one-pole stages, then box-averaged to 4 kHz. The first
180 seconds are analyzed in non-overlapping 2,048-sample Hann windows.
Goertzel bins at equal-tempered A440 pitches C3–B5 provide pitch-class
magnitudes, taking the strongest octave per class. Each active window is
normalized before accumulation. Cancellation is checked during PCM decoding
and between frequency bins. The same 512 MiB and 32 million frame limits apply.
Windows also need energy in all four quarters and a strongest-bin share of at
least 6% of the Hann-weighted signal energy. Partial attenuation at octave,
twelfth and double-octave offsets reduces likely harmonics while retaining
part of each bin's measured strength.

`goertzel-chroma-v1` ranks 24 major/minor Krumhansl–Kessler profiles by
Pearson correlation. Confidence requires eight active windows, three pitch
classes each contributing at least 6% of accumulated chroma, correlation at
least 0.65, a 0.08 lead over the runner-up, and agreement between the two
halves of the active windows. The displayed heuristic score multiplies
positive correlation by the margin divided by 0.20, capped at one. It is zero
when evidence or half agreement is insufficient. It is not a probability.

The estimate can be wrong for detuned, modulating, atonal, percussion-heavy
or harmonically sparse music. Harmonics, stereo cancellation and the limited
frequency range can bias the result. Only major and minor are supported.
The analyzed opening may not represent the whole track. Representative music
evaluation remains outstanding.

Schema v12 stores versioned estimates and user corrections in separate
tables. Restoring an estimate checks source identity and algorithm version.
Corrections require explicit saving and do not alter tags or playback pitch.

## Automatic phrase proposals

`multiscale-structure-v1` runs outside the audio callback in the catalog
analysis worker and reuses the validated local PCM WAV decoder. One shared
pass retains 100 Hz RMS for BPM, waveform, beatgrid, key and phrase features
as requested by the caller. Phrase analysis aggregates the RMS and three
one-pole frequency bands, positive RMS change and spectral flux into four
quarter-second summaries per second. Decoded samples are not retained for
phrase analysis. At the 32,000,000-frame limit, structural feature storage is
fixed at 16,001 entries; prefix, boundary-score and proposal arrays are also
bounded by that track limit. Decode and structural scoring check the shared
cancellation flag; the file digest is checked before and after decoding.

For each quarter-second candidate, compare means on each side over 2, 8 and
24 second contexts where available. The weighted score uses energy change
(0.35), normalized low/mid/high distribution change (0.35), attack change
(0.20) and spectral-flux change (0.10). A short score smoothing, 0.24 local
maximum threshold and six-second minimum spacing suppress many transients.
Up to 24 internal boundaries create at most 25 sections, each at least six
seconds long. If no boundary qualifies, repeated transient/flux activity can
propose one whole-track Groove section. Intro/Outro, Break, Build and Drop
rules use relative RMS changes. Other transitions remain unclassified. These
scores and confidence tiers are heuristics, never probabilities or
representative-music accuracy claims.

Boundary alignment prefers a saved manual 4/4 anchor and effective BPM, then
the current estimated downbeat, then estimated beat phase. Four-beat snapping
is limited to the first two cases. Phase alone is labelled as beat phase and
does not imply bar one. An alignment farther than 20% of a beat or 500 ms is
not applied; track edges are identified as edges. Unaligned boundaries retain
elapsed-time positions.

Schema v13 stores analysis identity, source digest, algorithm version,
coverage and timestamp separately from proposal rows. Each proposal stores
original and editable ranges/labels, boundary evidence, a summary and review
state. The catalog retains eight analysis runs per track and at most 25
proposals in one run. Changed source or version is stale. Cancellation before
transaction commit saves no partial run. Same-source/same-version reanalysis
carries a review decision or edited range only when the detected original
boundaries and label still match. Acceptance runs the existing manual section
duration, overlap and 64-section checks inside one transaction, then stores
the manual section link. It does not rewrite other manual sections.

Source-level tests cover feature bounds, multiscale section changes, repeated
activity, silence/ambiguous material, alignment status, cancellation,
source identity, review reopen/reanalysis, manual conflict and schema-v12
preservation. They have not been executed for this source change. Desktop
runtime, real-music classification accuracy and founder acceptance remain
unverified.

## Automatic cue and loop suggestions

`pcm-cue-loop-suggestions-v1` runs on the catalog worker and reuses the same
bounded structural PCM summaries. Cue boundaries use energy, band balance,
attack and flux differences over 2- and 8-second contexts. A reviewed phrase
boundary can name a measured transition but cannot create a cue by itself.
Loop candidates compare adjacent feature regions from 2 to 16 seconds for
transient correlation, spectral-band similarity, energy similarity and active
non-static content. These are similarity heuristics, not audio previews or
measured commercial-music accuracy.

Schema v14 keeps analysis history and proposed/editable cue and loop rows
separate from manual preparation markers. Source digest and algorithm version
are checked on restore and review; the content digest is checked around
analysis and before persistence. Cancellation rolls the transaction back.
Matching candidate identity is required to carry a prior edit or decision
through same-source/same-version reanalysis. Manual/estimated bar alignment,
beat-phase-only alignment and elapsed time are explicit, separate states.

The Preparation UI allows users to inspect evidence and scores, edit, reject,
or explicitly accept. Acceptance calls the existing manual cue/loop validation
inside the catalog transaction. It does not send a seek, Hot Cue, loop, tempo
or mixer command to the audio callback. Targeted marker tests have been run;
full-suite unrelated failures, Windows feature interaction, representative
music quality and founder acceptance remain open.
