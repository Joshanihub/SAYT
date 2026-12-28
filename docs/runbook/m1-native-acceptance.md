# M1 native release-candidate acceptance

**Status:** PROPOSED owner-run checklist<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-28<br>
**Version:** 0.1.0

This checklist records the native installation and physical-audio evidence that
GitHub-hosted builds cannot provide. Run it on the exact artifact and source
commit listed in that artifact's `BUILD-INFO.json`. Stop on a crash, unexpected
device behavior, lost library data, or audible output that is unsafe or
uncontrolled. Do not report a pass until the owner records the result.

## Before testing

1. Download the Windows or macOS artifact from the linked Actions run. These
   are temporary Actions artifacts, not a stable GitHub Release; download and
   preserve any artifact needed after its 90-day retention window.
2. Open `SHA256SUMS.txt`, hash the package with the operating system's SHA-256
   tool, and compare the values. Record the package hash and source commit.
3. Use two owner-approved, local audio files and keep the operating-system and
   output-device volume low until the signal path is understood. Prefer one
   supported PCM WAV per deck; also try one ordinary supported MP3 in a later
   load pass.
4. Record OS version, computer model, output-device model, sample rate, file
   formats, and each result as pass, fail, or not run.

After the initial path-filtered workflow run, a later candidate can be started
from the branch with GitHub CLI:

```powershell
gh workflow run release-candidate.yml --ref redesign/stitch-faithful -f confirm_release_candidate=true
```

The workflow is intentionally not added to `main`, so GitHub's UI **Run
workflow** button is unavailable until the owner separately chooses to add it
to the default branch.

## Windows x64

1. Verify the installer checksum and start the MSI installer. It is unsigned;
   Windows may show a publisher warning. SAYT does not install a signing
   certificate or claim SmartScreen reputation.
2. Finish the installer defaults and launch SAYT from the installed shortcut or
   executable. Confirm the window opens without a development server.
3. Open Settings and inspect the enumerated audio outputs. Select the intended
   physical output and confirm the displayed selection.
4. Use the native picker to load different local WAV files into Deck A and
   Deck B. Confirm each title, format metadata, and waveform.
5. Play, pause, stop, and seek each deck independently. Confirm the other deck
   keeps its transport state and position.
6. Move each jog control while stopped and while playing. At low volume, listen
   for the intended scratch behavior and note artifacts or delay.
7. Change pitch and tempo, test the essential loop controls, set and trigger a
   hot cue, and repeat with both decks.
8. At low volume, sweep each EQ band and move the crossfader left, center, and
   right. Confirm the audible deck routing.
9. Safely test output refresh and recovery. Prefer selecting another available
   device; only simulate device loss when the OS and hardware can be restored
   safely. Record the error, recovery action, and whether playback resumed.
10. Change a setting and the selected output, close SAYT normally, and reopen
    it. Confirm the library, annotations, appearance, shortcuts, and output
    preference that should persist. Note that output-preference restart
    persistence remains an owner acceptance check.
11. Close the application while audio is active and confirm audio stops and the
    process exits cleanly.

## macOS universal app and DMG

1. Verify the package checksum, open the DMG, and inspect the first-launch
   security response. The artifact has no Developer ID signing or notarization;
   macOS may block it.
2. Do not disable Gatekeeper globally. If the owner chooses to continue after
   observing the default response, use only the per-app **Open Anyway** path in
   Privacy & Security and record that override separately from a normal launch.
3. Confirm the app opens without a development server and note any macOS
   permission prompts. No microphone access is part of the intended file and
   output workflow; record any unexpected prompt.
4. Inspect available audio devices and select the intended physical output.
5. Import local WAV files, load a different file into each deck, and confirm
   titles, metadata, and waveforms.
6. Exercise independent play, pause, stop, seek, jog/scratch, pitch, tempo,
   hot cues, and essential loops on both decks.
7. At low volume, test EQ and crossfader routing and record the result.
8. Test output refresh and recovery using a safe device change. Record whether
   the app resumes after an unavailable device returns.
9. Change preferences, quit SAYT normally, reopen it, and verify library,
   annotations, appearance, shortcuts, and output selection persistence.
10. Close during playback and confirm output stops and the app exits cleanly.

If no Mac hardware is available, record the entire macOS native checklist as
deferred. The universal GitHub runner build verifies packaging and bundle
metadata only; it does not prove launch, permissions, audio, or usability on a
Mac.

## Acceptance record

Record the artifact name and SHA-256, workflow URL, source commit, OS version,
device models, sample-rate setting, file formats, pass/fail/not-run for each
step, observed errors, recovery actions, and owner/date. Keep representative
music files and other personal data out of the report. A compiled binary,
passing CI, or a successful installer check is not physical listening evidence.
