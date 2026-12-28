# M1 output preference implementation evidence

**Status:** Implemented, automated-tested and frontend-build-verified with native restart behavior deferred<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-28<br>
**Branch:** `redesign/stitch-faithful`<br>
**Base checkpoint:** `64c6e764cdafd07ba465603c45c28801c69cc654`

## Behavior

The app stores the selected stable output-device ID in a versioned local
preference after the native selection command succeeds. On launch, it restores
that device only when it appears in the successful device enumeration. A
missing saved device falls back to the system default and displays a message.
If the device disappears between enumeration and selection, the app tries the
system default. Storage read/write failures do not prevent device use; a write
failure tells the user that the preference will not be saved.

No native command, engine behavior, dependency, database schema or migration
changed. The preference contains only the native output-device identifier.

## Automated verification

| Command                                                            | Result                                                                                                                                                                                                                                                                                              |
| ------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `corepack pnpm test`                                               | Passed: 221 tests across 32 files                                                                                                                                                                                                                                                                   |
| `corepack pnpm lint`                                               | Passed                                                                                                                                                                                                                                                                                              |
| `corepack pnpm typecheck`                                          | Passed                                                                                                                                                                                                                                                                                              |
| `corepack pnpm build`                                              | Passed; Vite JS chunk 519.89 kB with the existing 500 kB warning                                                                                                                                                                                                                                    |
| Targeted Prettier check for new helper and updated M1/project docs | Passed                                                                                                                                                                                                                                                                                              |
| `corepack pnpm format:check`                                       | Failed on the six existing paths: `apps/desktop/src/App.tsx`, `apps/desktop/src/libraryCandidateBeatgrid.test.ts`, `apps/desktop/src/libraryCandidateBeatgrid.ts`, `apps/desktop/src/libraryPhraseProposals.test.ts`, `apps/desktop/src/libraryPhraseProposals.ts`, and `docs/DECISION_REGISTER.md` |
| `git diff --check`                                                 | Passed                                                                                                                                                                                                                                                                                              |

No Rust source changed in this slice. Rust tests, Clippy and native packaging
were not rerun. Available C: space was 215,912,448 bytes before the frontend
build and 215,842,816 bytes afterward.

## Deferred verification

- Restart the native app and confirm that an available selected device is
  restored.
- Remove or disable the saved device and confirm system-default fallback and
  the visible message.
- Exercise device selection and failed-switch recovery on Windows and macOS.
- Confirm persistence when local storage is unavailable or denied.

No physical output, latency, dropout, recovery or audio-quality claim is made.
