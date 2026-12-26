# SAYT private Windows alpha

**Status:** PRIVATE FOUNDER EVALUATION<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-26<br>
**Version:** 0.1.0

This package is a portable Windows x64 build for hands-on evaluation of the existing SAYT desktop application. It provides an executable, build identity, generated sample audio, font/icon notices, a start guide, and a SHA-256 checksum. Its isolated app identity stores alpha data separately from any other SAYT build. It is not an installer and is not a public release.

## Start in five minutes

1. Extract `SAYT-Windows-Alpha-0.1.0-<commit>.zip` to a folder you can write to.
2. Open `SAYT.exe`. Windows 11 with the Microsoft Edge WebView2 Runtime is required. The audio test files contain quiet tones; keep Windows and device volume low before playing.
3. Open **Library**, choose **Import folders**, and select the package's `sample-audio` folder. SAYT indexes the selected folder in place; it does not move or alter the WAV files.
4. Select `deck_a_440hz.wav` and load it into Deck A. Select `deck_b_880hz.wav` and load it into Deck B. Confirm each deck's metadata, then leave both stopped unless you intentionally want to test audio output.
5. Try each deck's load, seek, play/pause, and stop controls independently. Move the crossfader and master level, then inspect the output-device status in Settings. Physical sound and device recovery still require separate observation.

For a no-playback software walkthrough, load the two sample WAV files and confirm both deck snapshots while stopped. That verifies file selection and deck-loading behavior only.

## Available in this alpha

- Local folder selection and catalog indexing, search, collections/playlists, and metadata that is present in the files.
- PCM WAV files accepted by the current decoder can be loaded into Deck A or B. Unsupported indexed formats are not playable by this alpha.
- Independent two-deck transport, deck gain and three-band EQ, a shared master level/crossfader, meters, output-device listing and selection, hot cues and bounded manual loops.
- Local track preparation includes editable BPM correction, waveform preview, manual beatgrid anchors, and user-authored phrase sections. These are editing aids; they are not validated commercial-music analysis.
- A Stitch-informed DJ surface and a Studio workspace shell connected to the existing two-deck master controls.
- Local export-only Bridge imports for rekordbox XML, Traktor NML, Apple Music/iTunes XML, Spotify account-export JSON, and Google Takeout YouTube Music CSV. Entries may match the local catalog and load into a deck only when the matched local file is supported. Bridge does not connect to streaming accounts or play streams.

The list describes code present in the app. See `BUILD-INFO.json` for the exact source and executable identity; see the delivery report for which Windows runtime paths were actually exercised.

## Not available or not accepted

- No streaming services, online accounts, cloud library, Tidal import, Serato crate import, album/artist collection import, mobile app, recording/export of mixes, plugin hosting, or controller support.
- Studio does not yet provide a multitrack project/arrangement engine, real channel routing, inserts, automation, or per-channel meters.
- The sample WAVs are synthetic test tones, not songs. SAYT does not provide or extract commercial music.
- Physical playback quality, latency, dropout/soak behavior, device-loss recovery, gig safety, exact viewport acceptance, M1 acceptance, and production readiness are not established by a successful build or a stopped-deck walk-through.

## Files and data

- `SAYT.exe` is a portable application. Close SAYT before moving or removing the extracted package folder. No installer, Start Menu shortcut, or automatic uninstaller is included.
- The private alpha's local catalog and hot-cue data use `%LOCALAPPDATA%\org.sayt.desktop.alpha`; the catalog database is in `music-library-v1\music-library.sqlite3` and cue data is in `hot-cues-v1`. The normal app identity uses a separate folder. Moving/removing the portable executable does not remove the alpha data.
- To uninstall the alpha executable, close SAYT and remove the extracted package folder. To remove alpha catalog/cue data, first export a catalog backup if wanted, then use Windows File Explorer to review and remove `%LOCALAPPDATA%\org.sayt.desktop.alpha` yourself. That folder can also contain WebView profile data, so removing it resets this alpha's local profile as well.
- The application scans only folders you explicitly choose through its native folder picker. Sample files in the package are safe to remove after SAYT is closed.
- `licenses\` contains notices for bundled fonts and icons. SAYT's own project license remains undecided. This package is for private founder evaluation and must not be redistributed as a public release.

## Build identity and verification

`BUILD-INFO.json` identifies the Git head, deterministic application-source-tree SHA-256, built-frontend tree SHA-256, dirty source inputs, toolchain, executable SHA-256, generated fixture manifest SHA-256, and package creation time. The adjacent `.sha256` file hashes the ZIP archive itself. Verify both before relying on an artifact copied between devices.

The sample WAVs are generated deterministically from the repository's AudioValidation tool and checked against their manifest. Their presence does not claim that SAYT emitted sound on physical hardware.

To build a private package from the repository root on Windows, run:

```powershell
powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File tools/audio-validation/package_windows_alpha.ps1 -OutputRoot C:\Dev\SAYT\target\bridge-packages -CargoTargetRoot C:\Dev\SAYT\target\windows-alpha
```

The packager builds the executable with `tauri.alpha.conf.json`, writes the frontend into the selected Cargo target tree, serializes package builds within the Windows user session, verifies that source and Git identity stayed stable through the build, records source and built-frontend hashes, and creates a portable ZIP and directory beneath the selected output root. When those paths are omitted, it uses the repository's ignored `target/windows-alpha` tree and `%LOCALAPPDATA%\SAYT\releases`. It refuses dirty application inputs and existing release names. It does not produce an installer because Tauri bundling is disabled.
