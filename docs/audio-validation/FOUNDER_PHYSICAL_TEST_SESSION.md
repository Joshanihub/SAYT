# SAYT M1 founder physical test session

**Status:** READY FOR FOUNDER RUN — NOT RUN<br>
**Physical observations owner:** Founder<br>
**Software setup and diagnostics owner:** Codex<br>
**Prepared:** 2026-12-17

This short session records only observations that require real headphones, speakers, or an audio device. It does not claim latency, distortion, or dropout measurements.

## Prepared build and fixtures

- App source: `2edf22cdb2c0eb4e67ca3e9b0f3d49e1dc45d283`, included in merged PR #4; exact-head CI #91 passed Windows, macOS, and Ubuntu.
- Standalone Windows app: `C:\Dev\SAYT\target\release\sayt-desktop.exe`.
- App SHA-256: `D42A63D608B0F161900F9E2F2336402C85581528C4DDD7C0BE5885C8340D06F6`.
- Build host: Windows 11 Pro 10.0.26200; Python 3.14.5.
- Setup: double-click [`launch_physical_session.cmd`](../../tools/audio-validation/launch_physical_session.cmd). It generates and verifies fresh fixtures, displays their folder, starts the standalone app, and captures environment metadata plus stdout/stderr under a unique `%TEMP%\SAYT-M1-Physical-*` folder. It does not scan music folders or transmit logs.
- Fixture specification: generator v1.0.0; seven 48 kHz, stereo, 16-bit PCM WAVs. The prepared manifest verified 77 checks with zero failures; SHA-256 `1FA8F84E47C17F6FC017F99D5023AC8CE4C683B400BE788BE98C5E6E586A4701`.

## Safety and steps

1. Connect headphones or a known-safe output. Set system/device level low, around 10–20%. Stop immediately if sound is unexpectedly loud or distorted. Do not unplug powered studio monitors or an audio interface under load.
2. Double-click the launcher. In the native file picker, use the fixture folder shown in its message. Load `deck_a_440hz.wav` into Deck A and `deck_b_880hz.wav` into Deck B. Confirm both show about 8 seconds, 48 kHz, stereo.
3. Start A, then B. Confirm both tones are audible. Pause A and confirm B continues; resume A. Seek and stop A, then repeat pause/resume/seek/stop on B. Each action must affect only its own deck.
4. With both fixtures available, move the crossfader left, centre, and right. Confirm A dominates left, both are present at centre, and B dominates right. Use low system level throughout.
5. Load each `eq_*` fixture briefly in one deck. Cut and restore its matching EQ band; the matching tone should become quieter and return. Test deck gain and master level gently, then restore controls and stop playback.
6. Device recovery is optional if disconnecting the selected device is unsafe. If using removable headphones known safe to disconnect, stop playback and lower the level first; disconnect, reconnect, refresh/select the device, and retry output if shown. Record any visible error and whether playback resumes. Never disconnect powered monitors or active interfaces for this test.
7. At low level, start playback and close SAYT. Confirm sound stops and the window closes. The launcher records process exit and local logs automatically.

## Results — fill after the physical run

| Check                                                                      | Result (`PASS` / `FAIL` / `NOT RUN` / `BLOCKED`) | Observation / exact visible error |
| -------------------------------------------------------------------------- | ------------------------------------------------ | --------------------------------- |
| Device and both fixture files loaded with expected metadata                | NOT RUN                                          |                                   |
| Deck A and B were simultaneously audible                                   | NOT RUN                                          |                                   |
| A/B pause, resume, seek, and stop were independent                         | NOT RUN                                          |                                   |
| Crossfader left, centre, and right behaved as expected                     | NOT RUN                                          |                                   |
| Matching Low, Mid, and High EQ cuts/restores were audible                  | NOT RUN                                          |                                   |
| Deck gain and master level responded at low volume                         | NOT RUN                                          |                                   |
| Device reconnect/reselection recovered output (if safe; otherwise NOT RUN) | NOT RUN                                          |                                   |
| Closing during playback stopped audio and closed SAYT                      | NOT RUN                                          |                                   |

**Physical output model/type:**  
**Device/driver shown by Windows (if known):**  
**Test date:** recorded automatically in the launcher metadata; amend here if different.  
**Unexpected behavior and approximate time:**

The launcher keeps diagnostic files locally. No terminal commands or log collection are needed. Return the completed result table in this file or paste it into the SAYT project chat; this file is the single acceptance record. Do not mark hardware acceptance complete until these observations are recorded.

See [`PHYSICAL_DEVICE_TEST_GUIDE.md`](PHYSICAL_DEVICE_TEST_GUIDE.md) and [`RESULTS_TEMPLATE.md`](RESULTS_TEMPLATE.md) for the full procedure and expanded results form.
