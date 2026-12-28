# DJ performance controls

**Status** PROPOSED<br>
**Owner** SAYT project owner<br>
**Date** 2026-12-28<br>
**Version** 0.1.0

## Deck visualization

Choose Jog wheel or Waveform independently for each deck. In the jog view,
choose Small, Medium or Large to fit the wheel to the available bay. The size
setting survives switching views and performance tabs. On a locally decoded
track, Vinyl mode renders forward and reverse samples while the platter moves,
including while paused. Holding the platter still silences it. CDJ mode bends
playing audio or searches silently while paused. Focus the wheel and use the
arrow keys to seek. Streaming sources without seek support do not offer these
interactions.

Loading displays decoding or waveform-analysis progress and can be cancelled.
Long MP3 files use a temporary PCM cache with a 2 GiB limit. If the cache cannot
be read, reload the track. Files over the encoded-size limit use incremental
playback and lack random-access controls.

Switching Hot Cue, Loop and Roll / Jump leaves the wheel size unchanged at
the same window dimensions. Wide windows place performance controls beside
the visualizer. Compact windows place them below the deck controls. When
needed, scroll inside the performance controls to reach the remaining pads.
The mode buttons stay visible. The controls region can also receive keyboard
focus for scrolling.

## Tempo and filtering

Tap at least twice to estimate the audible tempo. SAYT converts it to the
source BPM using the deck's current pitch. Sync requires manual BPM on both
decks and a seekable target. It aligns the target once to the other deck's
manual grid, provided the required pitch is within the supported range.
The manual grid starts at the beginning of the track. Changes made afterward
require another Sync action.

The color filter applies high-pass processing left of center and low-pass
processing right of center. Double-click the control to return it to bypass.
If a command fails, inspect the workspace error message and the current value
before retrying.
