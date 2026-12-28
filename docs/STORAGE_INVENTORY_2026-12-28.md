# SAYT local storage inventory

**Status:** Inventory only and no cleanup performed<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-28<br>
**Repository:** `C:\Dev\SAYT`

## Summary

At inspection, C: had approximately 206 MiB free. The SAYT checkout was on
`redesign/stitch-faithful` at checkpoint
`64c6e764cdafd07ba465603c45c28801c69cc654`, with the output-preference M1
slice in the working tree. The PowerShell `Temp` drive is a path on the same
C: volume, so it provides no alternate space.

Sizes are filesystem estimates and may move while tools run. Nested directory
rows below are included in their parent totals and must not be added twice.

| Path                                                                        |                    Approximate size | Classification                                           | Notes                                                                                                                                                             |
| --------------------------------------------------------------------------- | ----------------------------------: | -------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `C:\Dev\SAYT\target`                                                        |                           36.03 GiB | Generated build/test output plus saved runtime artifacts | Largest local consumer. No target contents were deleted.                                                                                                          |
| `C:\Dev\SAYT\target\debug`                                                  |                           32.29 GiB | Cargo output, protected                                  | Includes about 24.68 GiB in `build` and 6.35 GiB in `incremental`. The instruction explicitly protects Cargo caches and incremental output.                       |
| `C:\Dev\SAYT\target\windows-alpha`                                          |                            3.27 GiB | Purpose uncertain, preserve                              | Contains `debug`, `release`, and `frontend-dist`; may hold release/runtime evidence.                                                                              |
| `C:\Dev\SAYT\target\toolchain`                                              |                          138.40 MiB | Installed local build toolchain, preserve                | Pinned Node toolchain and its modules.                                                                                                                            |
| `C:\Dev\SAYT\target\corepack-cache`                                         |                           56.30 MiB | Package-manager cache, preserve                          | Explicitly protected from cache cleanup.                                                                                                                          |
| `C:\Dev\SAYT\target\toolchain-downloads\node-v24.22.3-win-x64.zip`          |                           36.00 MiB | Purpose uncertain, preserve                              | Downloaded pinned runtime archive.                                                                                                                                |
| `C:\Dev\SAYT\target\runtime-profile-b427158`                                |                           30.50 MiB | Purpose uncertain, preserve                              | Local and WebView profile directories.                                                                                                                            |
| `C:\Dev\SAYT\target\bridge-packages`                                        |                           29.20 MiB | Release artifact, preserve pending review                | Contains a Windows Alpha ZIP, extracted package and SHA-256 file.                                                                                                 |
| `C:\Dev\SAYT\target\release-packages*`                                      | 170.06 MiB across six named folders | Release artifacts, preserve pending review               | Several historical Windows Alpha package folders and ZIPs.                                                                                                        |
| `C:\Dev\SAYT\target\verify-fixtures-merge-b30b469fb0314074bf9c2f154a00daa8` |                            8.60 MiB | Test audio fixtures, preserve                            | Contains generated WAV inputs and a manifest. Treat as audio assets until the owner confirms removal.                                                             |
| `C:\Dev\SAYT\target\sayt-audio-fixtures`                                    |                            2.30 MiB | Test audio fixtures, preserve                            | Contains synthetic WAV/MP3 inputs.                                                                                                                                |
| `C:\Dev\SAYT\node_modules`                                                  |                          144.78 MiB | Reproducible dependencies, preserve                      | Do not remove. Lockfile and installation are needed for current checks.                                                                                           |
| `C:\Dev\SAYT\apps\desktop\node_modules`                                     |                            2.74 MiB | Workspace link/install state, preserve                   | Do not remove.                                                                                                                                                    |
| `C:\Dev\SAYT\apps\desktop\dist`                                             |                            1.03 MiB | Reproducible frontend output                             | Exact proposed cleanup candidate: this directory can be regenerated by the frontend build. Removing it would recover only about 1 MiB. No deletion was performed. |
| `C:\Dev\SAYT\.git`                                                          |                           32.40 MiB | Source history, preserve                                 | Repository object database and refs.                                                                                                                              |
| `C:\Dev\SAYT\docs`                                                          |                            7.30 MiB | Source/evidence, preserve                                | Includes design, screenshots and verification records.                                                                                                            |
| `C:\Dev\SAYT\design`                                                        |                           12.40 MiB | Design source/assets, preserve                           | Includes the Stitch archive and extracted references.                                                                                                             |
| `C:\Dev\SAYT\.stitch`                                                       |                            5.60 MiB | Design source/assets, preserve                           | Retrieved Stitch resources.                                                                                                                                       |

No large untracked root files were found. Tracked large files include the
6.13 MiB Stitch ZIP, a 1.52 MiB audio-validation CSV and several Stitch screen
images. These are source/evidence assets and remain preserved. No log, dump,
trace or temporary-file candidate was found outside ignored build directories.

## Cleanup proposal

- **Candidate for explicit approval:** `C:\Dev\SAYT\apps\desktop\dist`,
  approximately 1.03 MiB. It is reproducible and contains no source.
- **Review before any approval:** the historical `target\windows-alpha`,
  `target\release-packages*`, `target\bridge-packages` and
  `target\runtime-profile-*` paths. Their package/runtime contents may be
  needed as evidence or rollback artifacts.
- **Excluded from cleanup:** all Cargo incremental/build output, toolchain and
  Corepack caches, Node dependencies, audio fixtures, databases, music, design
  assets, configuration, source, Git history and user files.

The only low-ambiguity candidate found recovers about 1 MiB, which will not
materially resolve the current low-space condition. Do not start a Cargo build
until a later space check shows enough headroom for its measured outputs.
