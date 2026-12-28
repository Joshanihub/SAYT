# SAYT project status

**Status:** IN PROGRESS<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-28<br>
**Version:** 0.5.5

## M1 release-candidate packaging

The M1 release scope remains the existing local two-deck base application.
`apps/desktop/src-tauri/tauri.release.conf.json` turns on bundling only for
release builds. The branch-only
`.github/workflows/release-candidate.yml` builds a Windows x64 MSI installer
and a universal macOS `.app`, `.dmg`, and `.app.zip` on native GitHub-hosted
runners. It is path-filtered for initial setup, manually dispatchable after
the workflow is registered, restricted to `redesign/stitch-faithful`, and
waits for successful CI on the exact source commit.

Because the workflow is not on default `main`, its first run is started by
the path-filtered packaging setup commit. Later builds can be dispatched with
GitHub's API or CLI against `redesign/stitch-faithful`; the Actions UI's
**Run workflow** button requires the file to exist on the default branch.

Each candidate artifact carries source and runner metadata, SHA-256 checksums,
a source dependency SBOM, font/icon notices, and package-inspection output.
Actions artifact retention is requested for 90 days. Neither package is
distribution-signed; macOS notarization is not configured. These builds prove
package generation and inspected contents only. Use the
[native acceptance runbook](runbook/m1-native-acceptance.md) for owner-run
installation, device, persistence, and physical listening checks. M1 remains
IN PROGRESS; the owner has not approved the release or recorded hardware
acceptance.

## Stitch redesign — Phase 4 base implementation complete; native verification deferred

The founder approved Phase 1. Its DJ workspace includes per-deck
jog/waveform switching and adjustable wheel sizes, with the implementation and
verification evidence recorded in the Phase 1 review documents. Library,
Preparation, and Bridge source changes and automated checks are recorded in
the [Phase 2 review](evidence/SAYT_PHASE_2_REVIEW.md). Native Phase 2 workflow
verification remains incomplete and Phase 2 owner acceptance is not recorded.
Phase 3 Settings/Appearance and the Phase 4 Home/Stage/Studio base slice have
automated evidence, but their native visual and workflow verification remains
deferred. Other represented work remains listed in the
[implementation matrix](STITCH_IMPLEMENTATION_MATRIX.md).

The founder authorized implementation to continue without pausing for native
inspection. This does not record owner acceptance for Phases 2/3, and it does
not satisfy the broader M1 physical-audio gate required before M2 reliability
work in the master roadmap. Phase 4 is limited to current base-release
capabilities; advanced Studio and Stage work stays behind its roadmap gates.

The controlling execution mandate is [`SAYT_FULL_AUTONOMOUS_PRODUCT_IMPLEMENTATION_PROMPT.md`](SAYT_FULL_AUTONOMOUS_PRODUCT_IMPLEMENTATION_PROMPT.md) (SHA-256 `9ecc53cb9009bb2cba656c7ead95e57635f7b88b01ff3c971d7fa5dc314d1f8b`). Product scope, architecture and design intent remain grounded in the aligned [Master Implementation Guide](SAYT_CODEX_MASTER_IMPLEMENTATION_GUIDE.md) v2.1.4 and [Mochy-Inspired UI/UX Design Direction](SAYT_MOCHY_INSPIRED_UI_UX_DESIGN_DIRECTION.md) v1.0.3.

## M3 Screen 04 automatic phrase detection — current implementation status

The automatic phrase proposal slice is implemented in source on the canonical
`main` checkout. The recorded starting HEAD was
`bd4458f9b6851f6f2b54966f11be339da5516364`. It adds bounded
`multiscale-structure-v1` analysis through the shared PCM decoder, additive
schema v13 proposal/review persistence, the Preparation review controls and
distinct waveform overlays. Proposal acceptance is explicit and uses the
existing manual-section validation path; manual annotations stay separate.
Same-source/same-version reanalysis retains a matching review decision and
edited interval. The final locked Rust workspace run passed all 192 tests,
including phrase detection, cancellation, persistence/reopen and migration
coverage. Frontend tests, typecheck, lint and Vite build passed. The native Home
window and accessibility tree were observed after narrowly authorizing the
main-window `event.listen` and `event.unlisten` permissions. An isolated empty
folder scan displayed completed progress with zero tracks, and navigation
away/back exercised listener cleanup and re-registration without permission
errors. Phrase review interaction and representative-music accuracy were not
exercised. Founder acceptance, physical output, packaging and exact-head CI
remain open.

## M3 Screen 04 automatic cue and loop suggestions — current implementation status

Implemented in the `C:\Dev\SAYT` `main` working tree from starting commit
`2bc04193765f93f4286eba043b3a3a77c43e8198`. The bounded shared PCM pass now
produces review-only transition cues and repeated-region loops. Reviewed manual
or accepted phrase sections can label measured transitions; section labels
alone do not create cues. Separate schema-v14 storage records source digest,
algorithm, coverage, evidence, alignment, editable timestamps and review state.
Same-source/version reanalysis carries decisions only for matching candidates.
Accept, reject and edit operations are track-scoped; acceptance reuses manual
marker validation. Accepted preparation markers do not modify deck or live
playback state.

Focused marker Rust and frontend suites passed before final integration. The
full frontend suite passed 172/172 across 21 files; typecheck, lint, and Vite
production build passed. Locked all-target Cargo check and strict workspace
Clippy passed. The final locked Rust workspace run passed 192/192 (desktop 15,
engine 68, library 109), resolving the four failures found in an earlier run.
Review fixes refresh persisted marker status after manual removal, preserve
the whole-track Groove evidence score, and move reject-time file hashing onto
Tauri's blocking pool. Changed-source Prettier checks passed; the whole-repo
check still reports nine unrelated tracked files.

The final isolated Tauri development startup opened the actual SAYT Home window.
Its accessibility tree showed the connected engine, default output, empty
Deck A/B, and disabled transport. The exact capability grants only
`core:event:allow-listen` and `core:event:allow-unlisten`, scoped to the
existing `main` window; it grants no `core:event:default`, emit, or emit-to
permission. In the isolated profile, scanning one empty C: temporary folder
displayed “Scanned 1 folder: 0 tracks indexed, 0 not loadable, 0 unreadable.”
Navigating away from Library and back exercised listener cleanup and
re-registration; no permission errors appeared in the dev session output. No
audio was imported or played, and no device setting changed. The actual app
window remains open on Home. Vite build and development startup do not
establish packaged release readiness. Cue/loop review interaction,
representative-music quality, accessibility review, founder acceptance,
physical output, packaging and exact-head CI remain open.

## Historical delivery state — M1 gate and M4 Bridge implementation

The dated bullets below retain evidence and state from earlier project
checkpoints. They are historical and do not describe the current main head;
the M3 sections above record the current source status.

**Historical Screen 04 source checkpoint:** This earlier source increment hardened the key estimate with anti-alias filtering and sustained tonal-evidence checks, kept embedded metadata and saved corrections distinct, and added regression cases for roots, cancellation and migration preservation. Its automated tests were NOT RUN. Desktop runtime, representative-music evaluation, founder acceptance and hardware remain unverified.

- On 2026-12-26, `git fetch origin main` confirmed `origin/main` remains `ba7ff0796eb7d27db6d6845d50f4e0223e75920f`, PR #18's normal merge. Its exact head `8b1dbda09c66ceb24b2c3588f7528f95a01d04e3` passed push CI [#188](https://github.com/Joshanihub/SAYT/actions/runs/50780961227) and PR CI [#189](https://github.com/Joshanihub/SAYT/actions/runs/50780967638) on Windows, macOS, and Ubuntu. Post-merge main CI [#190](https://github.com/Joshanihub/SAYT/actions/runs/50784732919) passed on all three platforms. PR #18 reconciled documentation and did not build a new current-main alpha package.
- Active worktree `C:\Dev\SAYT-bridge`, branch `codex/sayt-bridge-imports`, contains Bridge implementation commit `8d8617b496abff225e52d670574c1bb915216aa4`, based on PR #18 main. Local export imports, persistent source/local playlist separation, matching, manual corrections, and supported local deck-load actions are implemented. `cargo fmt --all --check`, `cargo test -p sayt-library --locked` (52 passed), all-target Rust check, strict Clippy, and frontend format/lint/typecheck/tests (156)/build passed on their recorded runs. The full post-review Rust workspace test did not complete on C: (`os error 112`, no space); an alternate-target retry was stopped before tests began and no cache was cleaned. No non-C drive is being used. Exact-head remote CI and founder acceptance remain open.
- Built and independently hash-verified the private portable Windows alpha from clean implementation commit `8d8617b496abff225e52d670574c1bb915216aa4`; package and runtime evidence are in [`VERIFICATION_EVIDENCE.md`](VERIFICATION_EVIDENCE.md). The packaged app imported one generated rekordbox fixture, matched it to the indexed local WAV, loaded Deck A in a stopped state, kept one playlist and one entry after reimport, and retained the imported playlist across a normal app close/relaunch. Playback was not started. The package is from this branch, not current main, and is not an installer or public release.
- Bridge file support in this slice: rekordbox XML, Traktor NML, Apple Music/iTunes XML, Spotify account-export JSON, and Google Takeout YouTube Music CSV. It does not yet provide account authentication, remote synchronization, stream resolution/playback, Tidal, Serato crates, or album/artist collection import. The global visual redesign and professional workspace roadmap continue beyond this slice.

- PR #17 merged normally as latest `origin/main` at `50cfd4ddf6e3e8bacf33cbdff8b86d627bd80d15`. Its final head `e90d58328efffbca11fae4a9c8748fafa97152e3` passed exact-head push CI [#181](https://github.com/Joshanihub/SAYT/actions/runs/50712920005) and PR CI [#182](https://github.com/Joshanihub/SAYT/actions/runs/50712973268) on Windows, macOS, and Ubuntu. Post-merge main CI [#183](https://github.com/Joshanihub/SAYT/actions/runs/50768567067) passed on all three platforms; the independent read-only Codex review found no P0–P3 findings.
- PR #15 merged normally as `392d8ba4172da12284d416fc4344f688b5c348fa`. Its final head `0c153d452822a9b6a2fb44e02b34fb1c421be374` passed exact-head push run [#176](https://github.com/Joshanihub/SAYT/actions/runs/50707839120) and PR run [#177](https://github.com/Joshanihub/SAYT/actions/runs/50707843403) across Windows, macOS, and Ubuntu. Post-merge main run [#179](https://github.com/Joshanihub/SAYT/actions/runs/50709912704) passed on Windows, macOS, and Ubuntu.
- PR #16 merged normally as `285d5c99aad6510f60bff8943812d8287787a3b3`. Its final head `f996f71c53fb2dba7896d7d8c278271c1862a85e` passed exact-head push/PR runs #172/#173 on Windows, macOS, and Ubuntu; it enforces the repository-pinned Node version before the Windows alpha packager creates output.
- PR #13 remains the application implementation base at `23340f3faa8c268d9b46a5129025c8d6daa775c5`; its exact-head runs #151/#152 and post-merge run #153 passed across Windows, macOS, and Ubuntu.
- PR #11 remains historically recorded as merged normally at `7bdad8999bde9aa88c6b728b040d2f9b1fc207db`; its already-existing post-merge run [#147](https://github.com/Joshanihub/SAYT/actions/runs/50674642051) passed on all three platforms. CI #147 is historical evidence and was not rerun.
- PR #13 implements the global application shell, a more coherent Library browse/import experience, searchable Settings including multiword output queries, and working browse Deck A/B actions. Exact-head software checks passed 133 frontend tests across 15 files. Windows packaged runtime walkthrough and accessibility/performance acceptance have not been verified.
- M1 remains IN PROGRESS: physical output/reconnection checks and founder acceptance remain open. M2 remains gated on recorded founder M1 acceptance; software CI and package integrity do not satisfy that gate.

## Previous implementation branch checkpoint — selected-track Library inspector

- PR #15 is merged normally at `392d8ba4172da12284d416fc4344f688b5c348fa`. It adds catalog-scoped, user-authored named cue points and loop regions, schema-v5-to-v6 migration, scoped Add/Remove, waveform overlays, known-duration validation, retry, and bounded per-track limits. Final-head CI #176/#177 passed on all three operating systems. These annotations are not applied to deck hot cues or active loops; packaged runtime, owner music, physical output, and M1/M3 acceptance remain open.
- The pushed branch [`codex/sayt-library-artwork-inspector`](https://github.com/Joshanihub/SAYT/tree/codex/sayt-library-artwork-inspector) now includes latest main `50cfd4d` and the selected-track inspector, load identity, and filename-separator search correction at `b74cee647a0983bcf550fff01df9347024ccf67d`. Full local Rust and frontend checks passed; the Windows package candidate and runtime evidence are recorded in [`VERIFICATION_EVIDENCE.md`](VERIFICATION_EVIDENCE.md). Exact-head CI and independent review for the current branch head remain pending.
- The inspector shows supported embedded artwork or an explicit absent-art state with selected-track details. The selected catalog item can load to either deck and its identity remains visible through loading and retry. Packaged Library, both-deck load, and multiword Settings-search journeys were verified on Windows at 1282×832 using generated fixtures; keyboard/screen-reader review, other viewport sizes, physical output, and founder acceptance remain open.

## Current delivery state — private Windows alpha

- The existing Package 0 from source merge `77bc74ca82cb2bb92461917e76c669e7a2117daf` remains a separate historical artifact. The existing portable x64 alpha was built from clean PR #13 application source `23340f3faa8c268d9b46a5129025c8d6daa775c5`; it is not Package 0 and is not an installer. No package has yet been built from current `main` `ba7ff0796eb7d27db6d6845d50f4e0223e75920f`; the newer `8d8617b` package below comes from the active feature branch.
- Existing private package from PR #13 application source: `%LOCALAPPDATA%\SAYT\releases\SAYT-Windows-Alpha-0.1.0-23340f3faa8c` and `.zip`. The optimized x64 MSVC build records Rust 1.100.0, Node v24.22.3, pnpm 12.23.0, no dirty source inputs, and successful generated-fixture checks. Independent verification passed for all 16 manifest payloads, package manifest, ZIP CRC, executable hash, and adjacent archive checksum. ZIP SHA-256: `7ea17c26d2ccc830b0d183a212ee8056ccdcf006127547d14c9a8f416dab33d4`; executable SHA-256: `f117a3788dc8e6218b64a6bf2122f7bc16720d4c7aa5201d41a415b4bcc736f5`.
- The isolated Tauri identifier is `org.sayt.desktop.alpha`. The package includes generated synthetic WAV fixtures and license notices; its README has portable-use steps. The private alpha is not a public release or M1 acceptance.
- Current Bridge branch candidate, built from clean source commit `8d8617b496abff225e52d670574c1bb915216aa4`: directory [`SAYT-Windows-Alpha-0.1.0-8d8617b496ab`](C:/Dev/SAYT/target/bridge-packages/SAYT-Windows-Alpha-0.1.0-8d8617b496ab) and portable archive [`SAYT-Windows-Alpha-0.1.0-8d8617b496ab.zip`](C:/Dev/SAYT/target/bridge-packages/SAYT-Windows-Alpha-0.1.0-8d8617b496ab.zip). Archive SHA-256 `176b3154d7e71308e6b75f2bd193e90a50cf48c61fe9c94c1c85609d360726be`; executable SHA-256 `fa5f1f0d9805291393ed883006e25cddcb6d06abedd1d8b991c63317ceab2dd2`. `BUILD-INFO.json` records clean source inputs, Rust 1.100.0, Node 24.22.3, pnpm 12.23.0, and passing generated-fixture checks. It is a private branch candidate, not a current-main build or public release.
- A separate local package candidate was built from the unmerged Library branch source `b427158f1584e8ad773988a59b5ec457b4b55050`, before merging current `main`. It is at `C:\Dev\SAYT\target\release-packages-node24.22.3-b427\SAYT-Windows-Alpha-0.1.0-b427158f1584` and `.zip`; archive SHA-256 is `255f9b707efd04cfa9700e2b90002c1f65423e115012c05e0661e8250b45489a`, executable SHA-256 is `9691af9b26d2d17a476a4d95ab8dbae0f497b4d0d943f256a0a5b7765647688d`. It is a branch candidate, not an artifact from current `main` and not a release.
- A newer private portable candidate was built from clean application-source commit `b74cee647a0983bcf550fff01df9347024ccf67d`, after merging current main `50cfd4d`. Its directory and ZIP are under `C:\Dev\SAYT\target\release-packages-node24.22.3-b74cee6\SAYT-Windows-Alpha-0.1.0-b74cee647a09`; archive SHA-256 is `c3b4d3302e31277d2774d3a346d1126c4cf378fb49209def1f1a1dcbc5e3130e` and executable SHA-256 is `e0973c3122ea9b52f010276fb021200e2d25bce61b96f85576a950f2d5a4bda6`. It is a branch candidate, not a package from current main or a release.
- **Implemented in source:** native local file/folder selection, local catalog, supported WAV deck loading, independent two-deck transport, per-deck gain and three-band EQ, master gain/crossfader/metering, hot cues/manual loops, output-device selection/status, local preparation annotations, the PR #13 global shell, Library and unified Settings interactions, and an honest Studio shell connected to M1 master state. Professional multitrack routing/project engine, controller support, streaming, cloud/accounts, recording, plugins, and mobile remain unavailable.
- **Earlier runtime boundary:** the PR #13 and `b74cee6` package observations above remain historical candidate evidence. The 2026-12-26 Bridge candidate was separately launched and tested as recorded in [`VERIFICATION_EVIDENCE.md`](VERIFICATION_EVIDENCE.md). No package from current `main` `ba7ff0796eb7d27db6d6845d50f4e0223e75920f` has been built. Audible output, latency/dropouts, device-loss recovery, other viewport sizes, macOS/Linux hardware playback, M1 acceptance, and production readiness remain open.
- **Findings remediation:** stale status reconciliation; atomic collision-safe physical-session creation; full application-source/build-input and frontend-artifact provenance; and a current-launcher `-PrepareOnly` run with independently re-hashed manifest are implemented on PR #5. The rows below preserve earlier check-point records as historical context; where their branch/HEAD wording conflicts with this dated section, this section describes the current release baseline.
- PR [#5](https://github.com/Joshanihub/SAYT/pull/5) was merged normally as `c12111948694ca0b36357901f81f44b3db2bb175`. Exact-head push run [#120](https://github.com/Joshanihub/SAYT/actions/runs/50624564420) passed on Windows, macOS, and Ubuntu. Its final PR-head checks are push run [#118](https://github.com/Joshanihub/SAYT/actions/runs/50622311116) and PR run [#119](https://github.com/Joshanihub/SAYT/actions/runs/50622315590), both green on all three platforms.
- PR [#6](https://github.com/Joshanihub/SAYT/pull/6) at final head `11dfb0948f022c8eced5f7f804b6438c508f50c0` passed exact-head push run [#124](https://github.com/Joshanihub/SAYT/actions/runs/50629705718) and PR run [#125](https://github.com/Joshanihub/SAYT/actions/runs/50629709264), then merged normally as `77bc74ca82cb2bb92461917e76c669e7a2117daf`. Post-merge main push run [#126](https://github.com/Joshanihub/SAYT/actions/runs/50632005849) passed on Windows, macOS, and Ubuntu. An independent read-only Codex review approved with notes; no GitHub review was submitted. Physical playback and founder M1 acceptance remain open.
- PR [#10](https://github.com/Joshanihub/SAYT/pull/10) at exact head `d7e851f05dd159d6a879ef1dcb0388596bb0579b` passed push check [#140](https://github.com/Joshanihub/SAYT/actions/runs/50664769940) and PR check [#141](https://github.com/Joshanihub/SAYT/actions/runs/50664834478) on all three platforms, then merged normally as `99607c628fa457163243f2b12d06b7de56222891`. Post-merge main check [#142](https://github.com/Joshanihub/SAYT/actions/runs/50666750104) passed on Windows, macOS, and Ubuntu.
- PR [#11](https://github.com/Joshanihub/SAYT/pull/11) merged normally at `7bdad8999bde9aa88c6b728b040d2f9b1fc207db`. Its implementation head `1307f660e392cf89a4fd4ad0e531ec7463ee109a` passed exact-head push run [#143](https://github.com/Joshanihub/SAYT/actions/runs/50670459594) and PR run [#144](https://github.com/Joshanihub/SAYT/actions/runs/50670591744). Evidence commit `5602ecddbefc96188b620a04d5d2b4c53860c652` passed exact-head push run [#145](https://github.com/Joshanihub/SAYT/actions/runs/50672631430) and PR run [#146](https://github.com/Joshanihub/SAYT/actions/runs/50672636552). All six jobs passed across Windows, macOS, and Ubuntu. Post-merge main CI [#147](https://github.com/Joshanihub/SAYT/actions/runs/50674642051) passed on all three platforms. Independent read-only Codex review found no P0–P3 findings.

## Historical M1 stabilization and Package 0 refresh — 2026-12-20

- The private alpha executable and archive were re-hashed against the recorded build metadata: executable `c5eb65b64216d07863c94c5b266ae61dc4d7f5f226b8aca132b4c337ea2e969e`, archive `413e4a52e31b8092b82d901f0825e017f9af050c9500216f3c4ccdb84268e6b2`, fixture manifest `1fa8f84e47c17f6fc017f99d5023ac8ce4c683b400be788be98c5e6e586a4701`. Its isolated profile was absent at inspection. Runtime launch and stopped-fixture walk-through remain NOT RUN because the required Windows Computer Use Node session failed during initialization (`failed to write kernel assets: The system cannot find the path specified`); no app was launched. This is a tool/runtime evidence blocker, not a product pass.

- Local exact-head checks on PR head `11dfb0948f022c8eced5f7f804b6438c508f50c0` passed: Rust format, Clippy with warnings denied, 114 Rust workspace tests, locked all-target check, frontend format, lint, typecheck, 118 frontend tests, and production build. Push run #124 and PR run #125 passed on Windows, macOS, and Ubuntu.
- The alpha packager completed frontend typecheck, Vite production build, optimized x64 MSVC Tauri build, and generated fixture verification from clean merge commit `77bc74ca82cb2bb92461917e76c669e7a2117daf`. `BUILD-INFO.json` records Rust 1.100.0, Node 24.16.0, pnpm 12.23.0, isolated identity `org.sayt.desktop.alpha`, and `ALL CHECKS PASSED` fixtures. Node 24.16.0 satisfies the root package engine range but differs from `.node-version` 24.22.3; this package was not produced with the repository's exact Node version.
- Archive: `%LOCALAPPDATA%\SAYT\releases\SAYT-Windows-Alpha-0.1.0-77bc74ca82cb.zip`. An independent verifier checked all 16 payload manifest hashes, ZIP CRC, executable hash against build info, clean source identity, fixture result, and adjacent archive checksum. ZIP SHA-256: `413e4a52e31b8092b82d901f0825e017f9af050c9500216f3c4ccdb84268e6b2`; executable SHA-256: `c5eb65b64216d07863c94c5b266ae61dc4d7f5f226b8aca132b4c337ea2e969e`.
- The package was not launched. No runtime walkthrough, physical playback, device recovery, exact viewport acceptance, or founder M1 acceptance is claimed. The owner-run M1 checklist remains the hardware acceptance gate; Phase 1 software/package/runtime work continues, and M2 remains gated on owner M1 acceptance.
- **Current M1 source work:** PR #10 delivered stable CPAL IDs and numeric PCM conversion. PR #11 adds visible stale selected-ID state after successful enumeration and passed exact-head Windows/macOS/Ubuntu CI. The focused `App.test.tsx` suite passes 39 tests; full local Rust/frontend checks also pass. Physical endpoint/reconnection checks and founder acceptance remain open. No alpha app was launched.

## Private Windows alpha package — 2026-12-19

- PR [#5](https://github.com/Joshanihub/SAYT/pull/5) contains the isolated Windows alpha packaging and provenance work. The package source was clean commit `546bb75d887c496518fae250c8c3d248aa12c9ce`; push run [#106](https://github.com/Joshanihub/SAYT/actions/runs/50503173396) and PR run [#107](https://github.com/Joshanihub/SAYT/actions/runs/50503180035) failed the Windows provenance assertion, while Ubuntu and macOS passed. The branch later advanced for test diagnostics; its current remote head is recorded above.
- The portable x64 ZIP was built from that exact clean source head. `BUILD-INFO.json` records the isolated identifier `org.sayt.desktop.alpha`, x64 MSVC target, clean working tree, and successful generated-fixture checks. The ZIP SHA-256 is `b6a8ff010cc52b209c8023230c3228d6b510b51f526fae244ff476fd79da1711`; `SAYT.exe` SHA-256 is `1ee64297b908cef3931a8945882e09173e3a0bbff12177494afc5d31fdbed00e`.
- Local checks: `powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File tools/audio-validation/tests/test_build_provenance.ps1` passed; `powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File tools/audio-validation/package_windows_alpha.ps1` passed; an independent Python 3.14 verification passed for all 16 manifest file hashes, ZIP CRC and entry set, executable hash, clean-head metadata, fixtures, and archive SHA-256.
- The archive is at `%LOCALAPPDATA%\SAYT\releases\SAYT-Windows-Alpha-0.1.0-546bb75d887c.zip`. It has not been launched or walked through in this checkpoint. Physical audio behavior, user-device recovery, M1 acceptance, and production readiness remain unverified.

## Historical Phase A exact-head CI checkpoint — 2026-12-17

- The canonical checkout is clean on `codex/sayt-consolidated` at `1c95f695b8a1849656e5a50bbca9dc0c1333f814`; `origin/codex/sayt-consolidated` matches, and `origin/main` is the normal merge commit `d6780168511f4bbc90106fafad125de6b56693d1`.
- GitHub Actions [CI #88](https://github.com/Joshanihub/SAYT/actions/runs/49937968519) completed successfully for the exact consolidated head; Ubuntu, Windows, and macOS matrix jobs all passed. Duplicate PR-event run [CI #89](https://github.com/Joshanihub/SAYT/actions/runs/49937979008) also completed successfully.
- PR [#3](https://github.com/Joshanihub/SAYT/pull/3) was merged with a normal merge commit, preserving the consolidated history. Legacy PRs [#1](https://github.com/Joshanihub/SAYT/pull/1) and [#2](https://github.com/Joshanihub/SAYT/pull/2) are closed as superseded and unmerged; their remote branches and history remain preserved.
- The two redundant paths remain absent and the canonical repository has one registered Git worktree. No M1 hardware or physical-playback claim is changed by this CI result.

## Historical M1 status details — 2026-12-17

- **Repository consolidation:** The active checkout is `C:\Dev\SAYT` on `codex/sayt-consolidated` at `1c95f695b8a1849656e5a50bbca9dc0c1333f814`; Stitch, DJ, and AudioValidation branch tips are in its history or archive refs, including merge `789dc2f`. Exact-head GitHub Actions [CI #88](https://github.com/Joshanihub/SAYT/actions/runs/49937968519) passed on Windows, macOS, and Ubuntu. Remote `main` contains the normal PR #3 merge commit `d6780168511f4bbc90106fafad125de6b56693d1`; PR #1 and PR #2 are closed as superseded and unmerged. The canonical repository has one registered worktree and both redundant paths are absent. See [`REPOSITORY_CONSOLIDATION.md`](REPOSITORY_CONSOLIDATION.md).
- **Studio professional workspace foundation:** The implemented Studio route now connects the Stitch-aligned control-room shell to the real M1 Deck A, Deck B, master peak, master level, and crossfader state. The route labels multitrack routing, inserts, per-channel meters, and automation as unavailable; no simulated signal or track data is presented. Frontend checks pass with 118 tests and a production build. This is a workspace foundation, not professional mixing acceptance.
- **Screen 02 local music library:** Native folder selection, no-symlink scanning, SQLite catalog, content identity, tag metadata, paged search/sort/filter, persistent crates/playlists, backup, missing-file handling, and engine-mediated deck loading remain implemented. A reducer separates the browsed collection from the add destination; library deck buttons now use scoped CSS classes so both remain visible. The catalog crate has 29 tests and the frontend has 81 tests. In the isolated Windows release app (1282×832), the deterministic temporary catalog displayed five unique tracks across two roots, the playlist destination no longer changed the browse view, and Deck A loaded Blue Hour (0:02, 44.1 kHz, stereo) while Deck B loaded Glass Lines (0:04, 48 kHz, stereo). Both were stopped. After restart, roots and the two-item playlist order (Glass Lines, then Blue Hour) restored. These are synthetic-fixture runtime checks; no personal music or audible playback was tested. Owner-selected music, physical audio, 1440×900/narrow layout, and other failure-path acceptance remain open.
- **Screen 04 local preparation slice:** The dedicated Preparation route reuses the local catalog, bounded/cancellable BPM analysis, separate 30–300 BPM correction, and stored waveform. Schema v4 stores the manual 4/4 downbeat; schema v5 stores user-authored phrase sections by catalog track identity, rejects overlapping and out-of-duration ranges, caps each track at 64, and overlays saved ranges on the waveform. Current-source isolated Windows R1 runtime exercised phrase edits through both the Library inspector and dedicated Preparation route. On `deck_a_440hz`, Intro `0–2 s` remained; an adjacent Intro `2–4 s` saved and was then removed; overlap `1–3 s` was rejected with named range feedback; `7–9 s` was rejected with explicit 8-second duration feedback. The waveform and accessible section card showed the remaining Intro. Switching to `deck_b_880hz` showed no phrase sections; after restarting R1, Deck A restored only Intro and Deck B remained empty. The original outer window capture was 1282×832. Resumed narrow Preparation captures at 801×632 and 482×832 outer bounds showed the phrase card and controls within the visible width; at 482×832, no horizontal overflow was visible in the phrase editor. Window bounds are not client measurements, so neither capture counts as an exact viewport pass. Exact 1440×900, 1280×800, 800×700, and 480×700 phrase-route captures remain NOT RUN. No audio was played or physical output assessed. The waveform displayed only a heuristic tempo candidate (200 BPM, 29% periodicity score on the generated sine); no phrase or tempo accuracy is claimed. Automatic downbeat/phrase detection, deck quantization, key/stem analysis, cue/loop preparation, and representative-music accuracy remain open.

- **Phrase mutation race correction:** Add and Remove retain the initiating catalog track ID and apply completion state only if that track is still selected. A deferred-promise test exercises stale and current selection results; the deliberate inverted-guard canary failed both relevant cases, and the corrected test passed. Full local Rust and frontend checks for the source change are recorded in [`VERIFICATION_EVIDENCE.md`](VERIFICATION_EVIDENCE.md). This is automated software evidence, not desktop runtime evidence.
- **Selected-track preparation actions:** The stale-completion guard now covers BPM analysis-start feedback, BPM correction writes, manual beatgrid save/reset, and phrase Add/Remove. Each action captures its catalog track ID; late success and error feedback is ignored after selection moves, while the native write remains bound to its initiating track. Deferred-promise coverage checks changed and cleared selection, current-selection success, and error propagation. Current local checks pass, with 116 frontend tests; consolidated exact-head CI #88 passes, while desktop re-verification remains open.
- **M1 source history:** The former `feat/stitch-m1-dj-workspace` line and its AudioValidation companion were consolidated into `codex/sayt-consolidated` and merged through PR #3. The historical branch tips and review history remain preserved; this merge does not close the physical-audio or exact-viewport acceptance gates.
- **DJ expansion history:** Commit `3ce44522c6dc1cdc03d675579b387195aa30176f` includes Loop Roll and Beat Jump and passed exact-head GitHub Actions run [#54](https://github.com/Joshanihub/SAYT/actions/runs/45970634459) on Windows, macOS, and Ubuntu. The decoder/output-error separation fix is included in the consolidated line now present on `main`. Windows fixture runtime covers Hot Cue persistence, selected Manual Loop behavior, manual BPM entry, signed Beat Jump, deck isolation, and clean restart; physical listening, device recovery, and sustained Loop Roll input remain open. Only generated fixtures were used.
- **Stitch typography and icons:** 16 local variable WOFF2 text-font subsets and a 66-ligature Material Symbols subset are integrated. Four upstream license notices are present under `apps/desktop/public/licenses`; runtime font loading makes no network request. Exact sources, hashes, sizes, Unicode ranges, and build-tool pins are recorded in the asset manifest and dependency inventory.
- **Local verification on exact local HEAD `9b6ea68` (2026-12-15):** Starting with no Rust `target`, Rust format, Clippy, all 110 workspace tests, and locked all-target check passed. Frontend format, lint, typecheck, all 116 tests across 12 files, and production Vite build passed. Toolchain: Rust/Cargo `1.100.0`, Node `v24.16.0`, pnpm `12.23.0`. The rebuilt Rust target is `4,673,569,174` logical bytes; latest C: free-space reading was `23,647,793,152` bytes. No dependency files changed; audit results are recorded in `docs/DEPENDENCIES_AND_LICENSES.md`. Exact-head Actions, desktop runtime, physical audio, and exact Preparation viewports remain open.
- **Post-verification cache cleanup (2026-12-16):** After the full checks above, `cargo clean` removed only canonical `C:\Dev\SAYT\target` (7,790 files; Cargo reported 4.4 GiB). C: free space rose from `24,089,985,024` to `28,768,837,632` bytes (`4,678,852,608` net volume increase). The generated target is absent now and will rebuild for future Rust checks. The independent clone and residual expansion shell remain preserved; their removal is still blocked by command-tool policy.
- **Earlier remote verification:** Runs #79 and #80 failed the Rust dependency audit on all three OS jobs; exact-head run [#81](https://github.com/Joshanihub/SAYT/actions/runs/49008044931) for `208e8c0` passed on Windows, macOS, and Ubuntu. The continuation handoff reports runs #73 and #74 failed at formatting; later checks were skipped and those runs do not demonstrate a Rust or TypeScript source failure. The R2 current-source build and fixture verification are recorded in `docs/VERIFICATION_EVIDENCE.md`. These are historical results; current consolidated exact-head evidence is CI #88 above.
- **JavaScript advisory remediation:** Earlier exact-head run [47415121447](https://github.com/Joshanihub/SAYT/actions/runs/47415121447) failed dependency audit on all three OS jobs. `cross-spawn@7.1.2` remains pinned for the Windows advisory. The 2026-12-05 scan also found low-severity [GHSA-3924-r96c-gp9w](https://github.com/advisories/GHSA-3924-r96c-gp9w) through the development-only ESLint graph; `minimatch@11.0.10` is now exact-pinned with verified registry integrity. After frozen installation, `pnpm audit` reports no known vulnerabilities. The BlueOak license review remains open. RustSec still reports six unmaintained crates and the GLib unsoundness notice; details and limits are in `docs/DEPENDENCIES_AND_LICENSES.md`. Later exact-head run [#81](https://github.com/Joshanihub/SAYT/actions/runs/49008044931) for `208e8c0` completed successfully on Windows, macOS, and Ubuntu.
- **Decoder/output error separation:** Generic WAV and command failures now show only their actionable error; output-specific retry/refresh controls remain attached to output failures. Two frontend regressions cover both paths. In the Windows release app, the native picker rejected a floating-point WAV with the decoder message, kept the previously loaded valid track, and showed no output recovery controls. The current branch-head CI status is available from the linked workflow.
- **M1 device discovery state:** the Settings surface now distinguishes loading, an empty device list, enumeration failure, and a selected system default. The React tests verify these states; real device enumeration and recovery still require hardware verification.
- **Output-switch recovery:** source now attempts the replacement stream after a pause error and restores the previous stream if replacement fails. Resume failure is reported in the command error and output-error snapshot. Four hardware-independent transition tests pass; physical CPAL/OS recovery remains unverified. Output-device IDs now use CPAL stable IDs and resolve after list reordering.
- **Interaction motion:** button and select state changes, including navigation, transport, and load controls, use a named 120 ms ease-out transition. CSS honors `prefers-reduced-motion`; the stylesheet regression test passes and failed under an intentional canary edit. Runtime preference behavior and target-screen appearance remain unverified.
- **Responsive workspace:** Fixed CSS auto-placement that put Deck B below the mixer between 721 px and 1060 px. Named grid areas now preserve deck order at desktop, compact, and narrow sizes; Tauri captures at 1440×900, 1280×800, 800×700, and 480×700 are committed in `docs/evidence/m1-responsive/`. Visual comparison confirms the M1 identity and core hierarchy while the supplied Screen 01 remains only partially implemented.
- **Owner-reported audio checks:** on 2026-11-26 the owner reported that all requested manual audio checks passed, including fixture loading, deck transport, low-volume mixer/EQ controls, refresh/retry, and shutdown. Device/viewport and per-test observations were not provided, so this is attributed owner evidence, not an independent reproduction; the current accessibility snapshot shows populated, stopped decks but does not identify the tested fixtures.
- **Hot Cues:** eight colorable, editable, persisted slots per source track; real bounded generation-bound seek commands; shared UI/keyboard dispatch; local source identity and corruption recovery. Automated engine, persistence and React suites pass. On Windows at 1282×832, both generated fixtures loaded in the native picker, cues set at A 0:02 and B 0:00, and both cues restored after a full app restart and track reload. Paused cue triggers moved only their own deck. Same-file replacement retained A's cue; it had appeared absent only because A was in Loop mode, which hides the cue pads. Physical output quality and cue-trigger timing while playing remain unverified.
- **Manual Loops:** loop in/out markers, six seconds-based loop sizes, generation-bound callback wrapping, next-boundary release while playing, immediate release while paused, deck-local snapshots, and shared keyboard/pad command dispatch are implemented in source. Engine and React suites pass. Windows runtime showed a 250 ms sized loop on B, an A loop wrapping from 1–2 seconds and releasing while playing, seek-outside deactivation, paused release, and stop reset. Physical seam listening is still unverified; loop state is not persisted, and no beat-synchronized loop or crossfade is claimed.
- **Loop Roll and Beat Jump:** the engine keeps session-only BPM per loaded deck, beat-size Beat Jump in both directions, and callback-based slip Loop Roll with natural-position resume. Deck-local manual BPM clears on replacement; the Library's new correction/confident-estimate path can prefill it on catalog load, but the corrected handoff is not yet UI-verified. The previous manual-entry and signed Beat Jump Windows checks passed. At 1280×832 on System default output with master at 10%, A moved from 0 to 2 seconds with +4 beats at 120 BPM, then to 1 second with −2; B moved to 1 second with +2 while A stayed at 1. Cue state restored after restart and BPM correctly returned blank. Sustained Loop Roll hold/release could not be exercised with the available UI input, and physical loop listening remains unverified. See [ADR-007](DECISIONS/ADR-007-manual-beat-performance.md), [Loop Roll/Beat Jump behavior](loop-roll-beat-jump.md), and [`VERIFICATION_EVIDENCE.md`](VERIFICATION_EVIDENCE.md).
- **M1 remains IN PROGRESS:** target viewport placement is runtime verified and the feature branch passed the exact-head three-platform CI run #52. Full Screen 01 fidelity and audio failure-path/hardware acceptance remain open. Build and test evidence is recorded in `docs/VERIFICATION_EVIDENCE.md`.
- **Other open decisions:** SAYT's project license remains undecided; logo/artwork provenance and BlueOak/GLib advisory review remain open. The locked `rtrb 0.4.1` is outside the affected range in the reviewed RustSec advisory; details are in the dependency inventory. These are not claims that the app is release-ready.
- Detailed commands, outputs, screenshots boundary, and CI evidence are in [`VERIFICATION_EVIDENCE.md`](VERIFICATION_EVIDENCE.md); milestone states remain in [`FEATURE_ACCEPTANCE_MATRIX.md`](FEATURE_ACCEPTANCE_MATRIX.md).

## Historical current-milestone snapshot — 2026-12-17

**Screen 02 synthetic-catalog integration and Screen 04 preparation are in progress; M1 owner and hardware acceptance remains open. Clear-state, saved-correction handoff, waveform/grid restore, Reset Grid, and phrase-section add/reject/remove/restart have isolated current-source Windows runtime evidence. The phrase editor was exercised in both the Library inspector and dedicated Preparation route. Narrow captures at 801×632 and 482×832 were outer-window bounds; client dimensions were not measured. A current-source R2 release build launched with a 1440×900 Tauri window configuration and exposed an accessible engine snapshot. During the resumed capture attempt the target window was minimized, screenshot capture showed another foreground window, and a CUA click was rejected before input. The owner asked that the desktop remain untouched, so exact Preparation viewports remain NOT RUN. Owner music and physical playback remain open. The R1 catalog note records an unrelated Downloads phrase entry that was immediately removed; its separate root registration remains. R2 used a distinct app identity and no fixture folder was imported. Exact-head CI #88 passed the consolidated implementation on Windows, macOS, and Ubuntu. The master goal v2.1.0 names `SAYT_MOCHY_INSPIRED_UI_UX_DESIGN_DIRECTION.md` as a required design companion, but that file is absent from this checkout and the supplied attachment set. UI fidelity work remains deferred behind the Screen 04 runtime gate and that missing reference. The consolidated implementation is now present on `main` via merged PR #3; acceptance remains incomplete.**

## Historical verified baseline before the recorded feature work

- Started from `main` at `1d0323799d0a833a40b20cd58b1c79e43a11044b`; the worktree was clean.
- Created `feat/stitch-m1-dj-workspace`.
- CI setup fix is separately committed as `49676c2` (`fix(ci): remove premature pnpm cache setup`) and pushed to the feature branch.
- Initial run [45702184357](https://github.com/Joshanihub/SAYT/actions/runs/45702184357) exposed Windows Prettier line-ending failures, missing Ubuntu ALSA headers, and a macOS CoreAudio `Send` compile failure. Follow-up run [45710169519](https://github.com/Joshanihub/SAYT/actions/runs/45710169519) passed all required checks on Ubuntu, Windows, and macOS.

## Design reference

The original Stitch export and extracted references are in `design/reference/`. SHA-256: `E97F43E20EDE4BC3993CFB8E4177BB53C3AF6296C58AEE11E0E1DAA347A4B2F1`. See `docs/DESIGN_IMPLEMENTATION_MAP.md` for per-screen states.

## Historical M1 implementation state — 2026-12-17

- Existing Rust decoder, CPAL output, two-deck transport, gain/EQ, crossfader, master gain/meter, native asynchronous WAV picker, and output-device commands: retained in source; physical behavior remains unverified here. Device switching now attempts replacement after a pause error and reports previous-stream resume failure. Tauri commands reach the engine through a bounded control-thread actor to satisfy CoreAudio's non-`Send` stream ownership.
- Shared shell and DJ / Library / Preparation / Settings navigation: Preparation exposes the catalog-backed BPM/waveform slice; Bridge, Studio, and FX/Sampler remain disabled. The current frontend suite has 87 passing tests.
- Decks, waveform, transport, seek, and controls: connected to existing Tauri commands. The owner reports loading both fixtures and the requested playback/control checks passed; fixture metadata and independent physical reproduction remain unavailable.
- Mixer: actual master meter, master gain, and crossfader only; no invented independent channel meters.
- Quick crate: two deck slots using the native picker; no directory scan or persistent library.
- Audio settings: device list/selection, refresh, and retry only; discovery distinguishes loading, no listed outputs, and enumeration errors. Unsupported prototype controls remain identified as unavailable.
- Screen 02 Library: local indexing, scanning, search/sort/filter, collections, backup, and selected-track inspector are implemented. Deterministic synthetic catalog runtime checks verified source roots and playlist order after restart and loaded distinct WAVs into Deck A and Deck B with correct engine metadata. Personal music import, physical output, target viewport sizes, and real permission/move/missing-source runtime cases remain NOT RUN.
- Screen 04 Preparation: partial route implemented with the real catalog, BPM analysis/corrections, saved waveform, Tap BPM, manual 4/4 anchor, and user-authored phrase-section editor. Isolated Windows runtime through both the Library inspector and Preparation route verified adjacent Add/Remove, overlap and duration feedback, waveform/card state, track isolation, and restart restore. A 482×832 outer-window capture showed phrase controls within the visible width; client dimensions were not measured. The R2 current-source release build launched with a 1440×900 Tauri window configuration and accessible empty-deck state, but File Explorer obscured the screenshot. Exact 1440×900, 1280×800, 800×700, and 480×700 phrase-route captures remain NOT RUN. Automatic analysis and representative-music accuracy remain unavailable.
- Other future screens: Bridge, Studio, and FX/Sampler navigation remains disabled.

## M1 exit gates recorded on 2026-12-17

1. Confirm the latest branch-head cross-platform CI run before M1 acceptance; earlier feature head `3ce4452` passed run #54, while the source fix is covered by the current workflow entry.
2. Record physical no-device and failed-switch recovery outcomes; automated policy tests cover software paths and the unsupported floating-point WAV was exercised through the Windows native picker, but this does not verify physical output recovery.
3. Complete remaining two-deck performance acceptance: verify Hot Cue trigger while playing and live Loop Roll hold/release/cancellation on both decks, check loop state after pause/seek/Stop/track replacement, and listen at low volume for physical loop-seam artifacts. Manual BPM, signed Beat Jump, cue persistence, and selected Manual Loop states already have Windows runtime evidence; this remaining run must record device, viewport, error text, and audible results. Track Screen 02 owner acceptance separately.
4. Before a consequential release decision, assess reachability/impact of the six unmaintained Rust crate warnings and `glib` unsoundness notice, review the two BlueOak npm license terms, and complete an SBOM/legal review. Fresh local scan results are recorded in `docs/DEPENDENCIES_AND_LICENSES.md`.
5. SAYT's project license remains undecided; no license grant is added.

## Historical next-step proposal — 2026-12-17

Next: resume the R2 preview when the desktop is available, import only the R2 synthetic-fixture folder through the native picker, and capture the Preparation route at exact 1440×900, 1280×800, 800×700, and 480×700 client sizes. Export captures and compare the narrow result against the committed 480×700 responsive reference. Prior 1282×832, 801×632, and 482×832 observations were outer-window bounds. After this responsive phrase-map slice, continue remaining Screen 04, owner, device, and audio acceptance. Do not infer playback quality, phrase accuracy, or human alignment from generated fixtures and code tests.

## M4 offline interoperability

Source changes add Serato crate import, Traktor Smartlist snapshot handling
and Soundiiz TIDAL metadata imports with typed collection browsing. Runtime
and migration behavior remain unverified for this change. Live provider
connections and TIDAL playback are outside this scope.

## M3 Screen 04 automatic beatgrid - source implementation

The shared WAV analysis produces a versioned, content-bound beatgrid
candidate with phase and alternatives. Version two estimates bar one only
when repeated low-frequency attacks and sustained spectral changes
distinguish a rotation across the recording. Otherwise phase remains available
with an independent unresolved downbeat reason.
Preparation exposes cancellation, candidate markers and explicit review actions.
Manual BPM and anchor data remain separate. The schema-v11 migration is
additive. Regression coverage was written and is NOT RUN for this change.
Desktop integration, migration execution, representative music accuracy and
founder acceptance remain unverified.

Earlier Screen 04 descriptions above record historical runtime states.
Current source also contains automatic beatgrid and key estimates, plus the
review-only automatic phrase proposal slice described at the top of this
document. Tests for these newest source changes are NOT RUN; packaged runtime,
representative-music accuracy, accessibility and founder acceptance remain
unverified. Cue/loop suggestions, vocal/stem analysis and further preparation
marker-to-deck handoff remain open.

### Musical key source implementation

The Preparation inspector now offers versioned tonal estimates and explicit
manual key corrections. Schema v12 stores them separately. The estimator uses
the shared WAV decoder, an anti-alias filter, sustained tonal windows and
major/minor profile comparisons; its displayed score is a heuristic, not a
probability. Source regressions cover all 24 synthetic roots/modes, weak and
conflicting evidence, cancellation, stale files/versions, correction
persistence and migration preservation. Tests are NOT RUN. Desktop runtime,
representative-music accuracy, migration execution and founder acceptance
remain open.

Remaining implementation increments, in order

1. Propose cue and loop locations from reviewed timing and phrases. Keep
   proposals separate from user-authored markers and live deck state.
2. Evaluate a supported vocal/stem analysis path with its own input limits and
   provenance before exposing results.
3. Review the existing explicit cue/loop-to-deck handoff against the remaining
   preparation requirements. Extend only missing operations and preserve the
   current stopped-deck behavior.

Existing explicit marker loading remains separate from automatic analysis and
does not enable quantized transport.

### Stitch Phase 2 review

Library, Preparation and Bridge source changes are implemented with automated
checks recorded in [the Phase 2 review](evidence/SAYT_PHASE_2_REVIEW.md).
Soundiiz exports and offline OpenSubsonic snapshots now require staged review
and confirmation; the separate Soundiiz playlist handoff also requires user
confirmation before sending. OpenSubsonic remains an offline JSON workflow,
not a live server client.
Operator steps and recovery paths are in
[the Bridge import runbook](runbook/bridge-imports.md).

The native Tauri development command built and launched the current app twice.
An existing Windows capture API produced three genuine DJ-screen screenshots;
two were taken with the client area checked at 1440×900. One shows a WAV
already visible in Deck A, without proving its catalog identity or artwork
association. The fresh-app capture shows both decks empty and the catalog at 0
tracks. No Library, Preparation, or Bridge workflow was completed. The
computer-use helper and its required node_repl entry point fail during
initialization with Windows error 3. A read-only accessibility query worked,
but a Library invocation produced no observable route change; after a Deck A
Load invocation, the dev session exited with code -1. The cause is unknown,
the SAYT process is absent, and no matching Windows Application log entry was
found. See [Phase 2 native evidence and the manual verification checklist](evidence/SAYT_PHASE_2_REVIEW.md).

With CARGO_INCREMENTAL=0, the full Rust workspace test suite passed (225
passed, 4 ignored), along with the library tests, all-target cargo check and
strict Clippy. Frontend results, the six known Prettier baseline failures,
exact screenshot descriptions, the Bridge source limits, and the complete
working-tree inventory are recorded in the Phase 2 review. No cache or user
file was deleted. The last measured free space on the shared C:/TEMP volume
after the native build was about 0.51 GiB. Phase 2 awaits founder inspection
and approval.

### Phase 3 — Settings and Appearance

Screen 05 Audio & Device Settings and Screen 06 Appearance & Customisation are
implemented against existing app capabilities. Audio Settings now has its own
output selector, refresh/retry actions, honest no-selection and error states,
and the engine's master signal peak. The peak is not hardware output telemetry.
Existing persisted themes, accents and reduced-motion controls remain live.
Prototype-only sample-rate/buffer controls, input/DVS, headphone routing, test
tone and hardware latency are marked unavailable.

Automated status at the Phase 3 checkpoint: 203 frontend tests passed across
28 files; lint, typecheck, and production build passed. Full format check
reported the six known baseline files, including `App.tsx`. Native settings
interaction and visual comparison remain deferred. No Phase 3 owner acceptance
was recorded; the founder has since authorized continued implementation without
waiting for native inspection. Phase 2 remains unapproved. The Phase 3 source
and verification record is
[`SAYT_PHASE_3_REVIEW.md`](evidence/SAYT_PHASE_3_REVIEW.md).

### Phase 4 — Home, Stage, and Studio base slice

The Stitch sequence's Phase 4 is implemented only over the current base
surfaces. Home continues to use the local catalog, deck session, queue, and
existing workspace navigation. Stage continues to use the two existing deck
transports, shared mixer, and local queue; it now displays the human-readable
output label and clamps invalid meter/time state. Deck colors follow the
lime/cyan workspace identity. Studio retains its current two-deck mixer and
local arrangement/WAV export; its meter is finite-safe and its copy no longer
implies professional routing is active. No audio-engine commands or advanced
Studio/Stage capabilities were added.

Automated status at the Phase 4 implementation checkpoint: 212 frontend tests
passed across 31 files; lint, typecheck, and production build passed. Full
Prettier check still reports the six known baseline files. `cargo fmt --all
--check` passed; no Rust files changed, so Cargo check, Clippy, and workspace
tests were not rerun. Native navigation, layout comparison, package
verification, and physical output remain deferred. M1 remains the active
release milestone and its physical evidence/owner acceptance are still open.
The exact-current-state verification record is
[`SAYT_PHASE_4_REVIEW.md`](evidence/SAYT_PHASE_4_REVIEW.md).

### M1 — persistent output selection

The Audio Settings output choice now uses versioned local storage and is
restored only when its stable device ID is present in the current enumeration.
An unavailable saved device falls back to the system default with a visible
message; a failed storage write leaves the active output usable and reports
that the preference was not saved. Focused tests cover storage failure,
restoration, and default fallback. The full M1 scope and release gates are
mapped in [`M1_ACCEPTANCE_CHECKLIST.md`](M1_ACCEPTANCE_CHECKLIST.md). Native
restart persistence and physical device selection remain deferred. M1 remains
IN PROGRESS. The command results and known formatting baseline are recorded in
[`M1_OUTPUT_PREFERENCE.md`](evidence/M1_OUTPUT_PREFERENCE.md).
