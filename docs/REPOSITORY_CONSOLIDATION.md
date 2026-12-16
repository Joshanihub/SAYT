# Repository Consolidation Record

**Status:** PARTIAL — one canonical Git worktree is active; redundant generated folders and the independent clone remain because the filesystem tool rejected recursive removal.  
**Owner:** SAYT project owner  
**Prepared:** 2026-12-15<br>
**Version:** 1.1.0<br>
**Canonical repository:** `C:\Dev\SAYT`  
**Active branch:** `codex/sayt-consolidated`

## Source inventory

The three discovered SAYT locations were clean of tracked, staged, unstaged, and untracked source changes before consolidation. Their measured logical sizes came from a Robocopy dry run using `/L /S /BYTES /NFL /NDL /NJH /XJ`; junction targets were excluded. Logical size is not allocated disk size.

| Source path                        | Classification                                     | Original branch and HEAD                                                    | Logical size before cleanup | Result                                                                            |
| ---------------------------------- | -------------------------------------------------- | --------------------------------------------------------------------------- | --------------------------: | --------------------------------------------------------------------------------- |
| `C:\Dev\SAYT`                      | Canonical independent repository; `.git` directory | `feat/stitch-m1-dj-workspace` — `ee137e288b324a50e6f9b1574c4aee9d4eee1c09`  |        11,119,403,611 bytes | Retained; now on `codex/sayt-consolidated`                                        |
| `C:\Dev\SAYT-dj-feature-expansion` | Linked worktree sharing `C:\Dev\SAYT\.git`         | `feat/dj-command-system` — `3b447a04e98a0adbe36e06c9dc3d00d53a0659c7`       |        15,210,485,338 bytes | Git worktree unregistered and checkout removed; ignored dependency folders remain |
| `C:\Dev\SAYT-AudioValidation`      | Independent clone with its own `.git` directory    | `feat/m1-audio-validation-kit` — `57bbe6234842a4cd9f3ff05de8049301055cacbe` |           136,483,011 bytes | Source history imported and preserved; clone remains on disk                      |

At the initial inventory, the common repository had two registered worktrees: the canonical directory and the linked expansion worktree. The AudioValidation clone had its own Git object database. No media, app database, credentials, or design archive was copied or removed.

## Branch and object preservation

The active product line was `feat/dj-command-system` at `3b447a0`; it descends from the canonical `feat/stitch-m1-dj-workspace` tip. The 39 commits after that Stitch tip were already present on the active product line, so no second integration was needed.

The AudioValidation branch shares `main` as its base and has six commits beyond that base. `git cherry` found one patch-equivalent CI commit already represented in the active line and five patch-unique commits. A local no-fast-forward merge preserves the full branch ancestry. The active line already contained newer versions of the overlapping validation toolkit; the merge retained those versions and the Linux CI prerequisite/test steps.

| Source ref                                            | Original SHA                               | Canonical preservation ref                                                                    | Integration                         |
| ----------------------------------------------------- | ------------------------------------------ | --------------------------------------------------------------------------------------------- | ----------------------------------- |
| SAYT `feat/stitch-m1-dj-workspace`                    | `ee137e288b324a50e6f9b1574c4aee9d4eee1c09` | `refs/archive/pre-consolidation/source-sayt/feat-stitch-m1-dj-workspace`                      | Ancestor of active product line     |
| Expansion `feat/dj-command-system`                    | `3b447a04e98a0adbe36e06c9dc3d00d53a0659c7` | `refs/archive/pre-consolidation/source-expansion/feat-dj-command-system`                      | Base of consolidation branch        |
| AudioValidation `feat/m1-audio-validation-kit`        | `57bbe6234842a4cd9f3ff05de8049301055cacbe` | `refs/archive/pre-consolidation/source-audio-validation/feat-m1-audio-validation-kit`         | Merged as second parent             |
| AudioValidation `feat/stitch-m1-dj-workspace`         | `693983fd0548079e7d6792e32b37c90fa4938f76` | `refs/archive/pre-consolidation/source-audio-validation/feat-stitch-m1-dj-workspace`          | Ancestor of the current Stitch line |
| AudioValidation stale `origin/feat/dj-command-system` | `6da199dbf1f6c9138464f193de7baaecd662515b` | `refs/archive/pre-consolidation/source-audio-validation/remote-origin-feat-dj-command-system` | Ancestor of the current DJ line     |
| Source `main`                                         | `1d0323799d0a833a40b20cd58b1c79e43a11044b` | `refs/archive/pre-consolidation/source-main/main`                                             | Preserved unchanged                 |

The linked worktree was integrated by merge commit `789dc2f5039164653a5ae25b8b439e6a2ad0651d` (`merge: consolidate audio validation branch`), with parents `3b447a0` and `57bbe62`. The merge tree equals the newer active tree because overlapping toolkit changes were already present or superseded there. Four add/add conflicts were reviewed individually: `PHYSICAL_DEVICE_TEST_GUIDE.md`, `generate_fixtures.py`, `tests/test_generate.py`, and `verify_fixtures.py`. The retained active versions include the no-device recovery guidance, atomic output handling, symlink/hardlink protections, and path-confinement checks. The workflow auto-merge retains both `libasound2-dev` and the Linux validation test step.

The AudioValidation clone also contained a dangling commit, `482e0842a28599c61bceb3ffdde9d494072fadaf`, and 48 other dangling roots (47 blobs and one tree). All 49 roots are preserved in the canonical object database under `refs/preserved/audio-validation/dangling/`. The dangling commit is intentionally not part of the active branch because it proposes a project `LICENSE` while the accepted project decision keeps SAYT licensing pending. Its commit and tree remain readable from the canonical repository.

## Consolidation and cleanup evidence

- Active branch: `codex/sayt-consolidated`.
- Consolidation merge SHA: `789dc2f5039164653a5ae25b8b439e6a2ad0651d` at the time of this record; later documentation or implementation commits may advance it.
- The original `main` SHA remains `1d0323799d0a833a40b20cd58b1c79e43a11044b`.
- No push, force-push, remote branch update, PR update, or merge to GitHub `main` was performed.
- `git worktree remove C:\Dev\SAYT-dj-feature-expansion` succeeded and removed its registration. Git left only generated `node_modules` paths. A previous scan found 362 internal reparse points; the current re-audit confirms 362 remain, with 361 broken targets, one existing target, and none escaping the residual directory.
- Recursive removal of the exact generated `node_modules` directories was rejected by the command tool with `blocked by policy`; no files were removed by that rejected command. After verifying that the AudioValidation clone was clean and every branch/dangling object was preserved, the exact clone removal command (`Remove-Item -LiteralPath 'C:\Dev\SAYT-AudioValidation' -Recurse -Force`) was also rejected with `blocked by policy`. No alternate deletion method was used. The expansion directory now has zero regular-file bytes when junctions are excluded; the independent clone remains intact. These paths are cleanup blockers, not active checkouts.
- Free space immediately before linked-worktree removal was `2,163,343,360` bytes. A volume read after the checkout removal showed `16,402,092,032` bytes free, a net increase of `14,238,748,672` bytes. The final-state check after verification read `11,608,391,680` bytes free, still `9,445,048,320` bytes above the pre-removal reading. Free space varied while no SAYT files were deleted; the canonical `target` grew by about 3.06 GB during verification, and the remaining volume drift is unattributed. These are volume-level net changes, not precise per-file attribution.
- A post-test Robocopy dry run measured `C:\Dev\SAYT` at `14,183,615,154` logical bytes and `C:\Dev\SAYT-AudioValidation` at `136,485,020` logical bytes. The expansion path had `0` regular-file bytes when junctions were excluded; its remaining entries are generated directories and 362 internal junctions. The current summed regular-file footprint is `14,320,100,174` logical bytes, excluding the empty expansion junction entries. The three pre-cleanup measurements totalled `26,466,371,960` logical bytes. The canonical Rust `target` grew by about 3.06 GB during post-consolidation verification.
- After resumed implementation checks on 2026-12-14, `DriveInfo.AvailableFreeSpace` readings ranged from `11,015,303,168` to `13,145,239,552` bytes free on C:. The last reading before this update was `13,145,239,552` bytes, `10,981,896,192` bytes (10.23 GiB) above the pre-removal reading of `2,163,343,360`. Volume free space fluctuates and this is not per-file attribution. Both residual redundant paths remain preserved; removal is still blocked by command-tool policy.

## Verification recorded

| Check                                                                        | Result                                                               |
| ---------------------------------------------------------------------------- | -------------------------------------------------------------------- |
| Source branch and recovery commit objects resolve in canonical repository    | PASS                                                                 |
| Source branch tips are ancestors of `codex/sayt-consolidated` where expected | PASS                                                                 |
| Source worktrees clean before removal                                        | PASS                                                                 |
| `git diff --check` after merge                                               | PASS                                                                 |
| `git fsck --connectivity-only --no-progress`                                 | PASS; exit 0, reported unrelated dangling blobs/trees left untouched |
| Registered worktree list after consolidation                                 | PASS; exactly `C:/Dev/SAYT` on `codex/sayt-consolidated`             |
| Full local project verification after merge                                  | PASS; details and skipped symlink cases below                        |
| `cargo deny` / `cargo audit` after merge                                     | NOT RUN; no dependency or lockfile changes in the consolidation      |
| Removal of ignored expansion dependencies and independent clone              | BLOCKED by command-tool policy; source/history preserved on disk     |

Local verification on Windows used Rust/Cargo `1.100.0`, Node.js `v24.16.0`, pnpm `12.23.0`, and Python `3.14.5`.

| Command                                                          | Result                                                                              |
| ---------------------------------------------------------------- | ----------------------------------------------------------------------------------- |
| `cargo fmt --all --check`                                        | PASS                                                                                |
| `cargo clippy --workspace --all-targets -- -D warnings`          | PASS                                                                                |
| `cargo test --workspace`                                         | PASS; 110 tests (15 desktop, 61 engine, 34 library)                                 |
| `cargo check --workspace --all-targets --locked`                 | PASS                                                                                |
| `corepack pnpm format:check`                                     | PASS                                                                                |
| `corepack pnpm lint`                                             | PASS                                                                                |
| `corepack pnpm typecheck`                                        | PASS                                                                                |
| `corepack pnpm test`                                             | PASS; 112 tests across 11 files                                                     |
| `corepack pnpm build`                                            | PASS; production Vite bundle built                                                  |
| `python -m unittest discover -s tools/audio-validation/tests -v` | PASS; 52 tests, 2 symlink tests skipped because this host could not create symlinks |
| `git diff --check`                                               | PASS                                                                                |

The source clone, its stale remote-tracking refs, the 49 dangling roots, and all branch tips remain recoverable. Automated code checks pass, but exact-head remote CI and exact desktop viewport acceptance have not run on this local consolidation branch. Recursive removal of the residual generated folders and independent clone remains blocked by command-tool policy; no source was discarded.

## Fresh re-audit and canonical cache cleanup — 2026-12-15

The active repository was re-audited before continuing implementation. `C:\Dev\SAYT` is the canonical independent repository on `codex/sayt-consolidated`; the only registered worktree is this checkout. Local `main` and `origin/main` remain `1d0323799d0a833a40b20cd58b1c79e43a11044b`.

A no-follow directory scan under `C:\Dev` found 13 Git repositories outside standard generated directories; exactly two have an origin matching `Joshanihub/SAYT`: the canonical checkout and the AudioValidation clone. `SAYT-dj-feature-expansion` has no `.git` entry and is not another repository.

| Location                           | Current classification                                       | Current evidence                                                                                                                                                                                                                                                                                                                            |
| ---------------------------------- | ------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `C:\Dev\SAYT`                      | Canonical repository                                         | Commit `25972fb291d955e6c93c9d80d2810ee6d2ffb98f`; clean immediately after the local implementation commit. After cache cleanup its regular-file logical size is `160,193,777` bytes.                                                                                                                                                       |
| `C:\Dev\SAYT-AudioValidation`      | Independent clone, preserved                                 | Local heads are `feat/m1-audio-validation-kit` at `57bbe6234842a4cd9f3ff05de8049301055cacbe` and `feat/stitch-m1-dj-workspace` at `693983fd0548079e7d6792e32b37c90fa4938f76`. Its tracked and untracked worktree is clean; only ignored `node_modules` and Python bytecode caches remain. Regular-file logical size is `136,797,412` bytes. |
| `C:\Dev\SAYT-dj-feature-expansion` | Unregistered residual shell from the removed linked worktree | No `.git`, no regular files, 206 regular directories, and 362 junctions (361 broken). No target escapes this exact residual directory. It contains no unique source to integrate.                                                                                                                                                           |

All 56 refs enumerated from the AudioValidation clone (local heads, remote-tracking refs, and preserved-object refs) resolve in the canonical object database; all referenced commit trees also resolve. Its two local branch tips are ancestors of the consolidation branch. The three `archive/pre-consolidation/source-audio-validation` refs preserve both branch tips and its stale remote-tracking DJ tip. The clone's 49 dangling roots, including `482e0842a28599c61bceb3ffdde9d494072fadaf`, remain available under `refs/preserved/audio-validation/dangling/`; the proposed project-license commit stays out of the active tree while SAYT's license decision is pending.

A read-only `git ls-remote --heads origin` showed the remote `main`, DJ, audio-validation, and Stitch branch heads unchanged from the recorded local remote-tracking refs. GitHub's current pages show PR #1 open and PR #2 draft/open. The `codex/sayt-consolidated` Actions filter has no runs. No fetch, push, PR update, or remote ref change was performed.

To recover space without traversing any duplicate clone or junction, the Rust cache was removed using `cargo clean` from the canonical repository after verifying that `target` resolved exactly to `C:\Dev\SAYT\target`, was not a reparse point, and the Git worktree was clean. Cargo reported `Removed 15280 files, 13.1GiB total`; the target directory is absent. `DriveInfo.AvailableFreeSpace` was `10,014,822,400` bytes immediately before and `22,485,225,472` bytes immediately after, a volume-level increase of `12,470,403,072` bytes. Later reads ranged from `22,397,083,648` to `29,217,869,824` bytes free. The largest later reading is `19,203,047,424` bytes above the pre-clean reading, but `6,732,644,352` bytes above the immediate post-clean reading is unattributed and is not credited to `cargo clean`. The remaining AudioValidation clone and empty expansion shell were not deleted because the command-tool review had blocked recursive removal; no alternate deletion method was used.

After the cache cleanup, the current exact local HEAD `9b6ea686c0572f2b6e24ddc9efba78d1d0ea1e61` was rebuilt and verified from an absent Rust `target`: format, Clippy, all 110 workspace tests, locked all-target check, frontend format/lint/typecheck, all 116 frontend tests, and production Vite build passed. The target now contains `4,673,569,174` logical bytes; the latest C: free-space reading was `23,647,793,152` bytes. Exact-head remote CI, desktop hardware behavior, and exact Preparation-route viewport acceptance remain open.

## Post-verification storage update — 2026-12-16

The docs-only verification record was committed locally as `8c4d23cbb2217839140ba2b9d12856c7e956aeb6`; no source code changed after the checks on `9b6ea686c0572f2b6e24ddc9efba78d1d0ea1e61`. To reclaim the rebuilt cache, the canonical checkout was clean, the exact `C:\Dev\SAYT\target` directory was confirmed not to be a reparse point, and no other process command referenced that path. `cargo clean` removed 7,790 files (Cargo reported 4.4 GiB), leaving `target` absent. C: free space moved from `24,089,985,024` to `28,768,837,632` bytes immediately around the command, a measured volume-level increase of `4,678,852,608` bytes; a later reading was `28,762,062,848` bytes.

A fresh no-follow scan of the residual `C:\Dev\SAYT-dj-feature-expansion` shell found 206 ordinary directories, zero regular files, and 362 junctions; 361 junction targets are broken and all targets remain inside that shell. No other process command referenced either residual path. The independent `C:\Dev\SAYT-AudioValidation` clone remains clean and preserved: its seven source refs resolve in the canonical object database, and the three recorded branch tips remain ancestors of the active branch. Removal of the two residual paths remains blocked by command-tool policy, so the consolidation status stays PARTIAL. No remote refs, PRs, or `main` were changed.

## Consolidation closeout snapshot — 2026-12-16

**Status:** Git/worktree consolidation COMPLETE; physical directory cleanup PARTIAL.<br>
**Audit HEAD before this report-only commit:** `fbca45070dbde6b11375009c1d822face45b66ef` on `codex/sayt-consolidated`.<br>
**Canonical path:** `C:\Dev\SAYT`.

### Canonical Git state

The canonical checkout was clean before this report update (`git status --porcelain=v1` returned no entries). `git worktree list --porcelain` showed exactly one registered worktree, `C:/Dev/SAYT`, on `codex/sayt-consolidated`. Local `main` and `origin/main` both resolve to `1d0323799d0a833a40b20cd58b1c79e43a11044b`. No fetch, push, branch update, PR edit, or merge was performed during this closeout.

The current HEAD differs from the fully tested source SHA `9b6ea686c0572f2b6e24ddc9efba78d1d0ea1e61` by two documentation-only commits: `8c4d23c` and `fbca450`. `git diff --name-status 9b6ea68..HEAD` lists only `docs/FEATURE_ACCEPTANCE_MATRIX.md`, `docs/IMPLEMENTATION_LOG.md`, `docs/PROJECT_STATUS.md`, this report, `docs/ROADMAP.md`, and `docs/VERIFICATION_EVIDENCE.md`. No Rust, TypeScript/TSX, runtime, test, workflow, manifest, or lockfile changed in that range.

### Preservation and verification

The five source branch archive refs under `refs/archive/pre-consolidation/` resolve to their recorded commits: AudioValidation `feat/m1-audio-validation-kit` (`57bbe623`), AudioValidation `feat/stitch-m1-dj-workspace` (`693983f`), its stale remote DJ tip (`6da199d`), expansion `feat/dj-command-system` (`3b447a0`), and canonical Stitch `feat/stitch-m1-dj-workspace` (`ee137e2`). All 49 recovery roots under `refs/preserved/audio-validation/dangling/` resolve, including the preserved license-proposal commit `482e0842a28599c61bceb3ffdde9d494072fadaf`. The AudioValidation clone's local branch tips remain ancestors of the active consolidation branch. `git fsck --connectivity-only --no-progress` exited 0; it listed the known dangling objects without connectivity errors.

The full Rust and frontend suite was executed on source SHA `9b6ea686c0572f2b6e24ddc9efba78d1d0ea1e61` from an absent Rust `target`: Rust format, Clippy, 110 Rust tests, locked all-target check, frontend format, lint, typecheck, 116 frontend tests, and production Vite build all passed. At current HEAD, `corepack pnpm format:check`, `git diff --check`, and object connectivity passed. The Rust target remains absent; no Rust rebuild was performed for the documentation-only delta. Exact-head GitHub Actions, desktop runtime, physical audio, and Screen 04 viewport captures were not run for current HEAD.

### Storage and physical cleanup

The single current C: free-space reading was `28,415,221,760` bytes (`26.46 GiB`). The previously measured `cargo clean` reclaimed `4,678,852,608` bytes by immediate before/after volume readings; that historical delta is not a guarantee of current free space.

No-follow measurements found:

| Residual path                      | Classification and measured contents                                                                                                | State                                                             |
| ---------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| `C:\Dev\SAYT-AudioValidation`      | Clean independent clone; 136,797,412 regular-file bytes, 4,148 files, 1,065 directories, 357 reparse points excluded from traversal | Preserved; its commits and recovery refs resolve in canonical Git |
| `C:\Dev\SAYT-dj-feature-expansion` | Unregistered residual shell; zero regular-file bytes, 206 directories, 362 junctions (361 broken; none targets outside this shell)  | Not a Git checkout; no source payload found                       |

The prior exact clone deletion command, `Remove-Item -LiteralPath 'C:\Dev\SAYT-AudioValidation' -Recurse -Force`, was rejected by the command tool with `blocked by policy`. This closeout did not retry deletion or use another deletion method. The expansion shell is retained because it contains junctions and the closeout instructions prohibit recursive deletion while those reparse points remain. Thus one canonical active Git checkout is established, while removal of both residual filesystem paths remains incomplete.

### Next acceptance gate

Screen 04 phrase-map captures remain NOT RUN at 1440×900, 1280×800, 800×700, and 480×700. The owner previously asked that the desktop remain untouched; this closeout did not start those checks.

## Gate 0 inventory snapshot — 2026-12-16

**Audit snapshot HEAD:** `bd2ba8b71a1d15c6553ea1614c69f36972d5f5c7` on `codex/sayt-consolidated`.<br>
**Gate status at this snapshot:** local consolidation and preservation verified; remote tracking was not yet established because `origin/codex/sayt-consolidated` did not exist. A normal branch push is authorized by the supplied implementation prompt and is required before Gate 0 can be marked PASS.

### Source environments and history disposition

| Original location                  | Classification and starting state                                                                                                                                                              | Disposition                                                                                                                                                                                                                                                |
| ---------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `C:\Dev\SAYT`                      | Canonical independent repo; pre-consolidation `feat/stitch-m1-dj-workspace` at `ee137e288b324a50e6f9b1574c4aee9d4eee1c09`                                                                      | Current active checkout is `codex/sayt-consolidated`; source tip is preserved under `refs/archive/pre-consolidation/source-sayt/feat-stitch-m1-dj-workspace`                                                                                               |
| `C:\Dev\SAYT-dj-feature-expansion` | Former linked worktree at `feat/dj-command-system`, `3b447a04e98a0adbe36e06c9dc3d00d53a0659c7`; now an unregistered shell without `.git`                                                       | Its branch is an ancestor of the consolidation branch and preserved under `refs/archive/pre-consolidation/source-expansion/feat-dj-command-system`. The prior founder instruction authorized linked-worktree removal; the residual generated shell remains |
| `C:\Dev\SAYT-AudioValidation`      | Independent clone; active `feat/m1-audio-validation-kit` at `57bbe6234842a4cd9f3ff05de8049301055cacbe`, plus local `feat/stitch-m1-dj-workspace` at `693983fd0548079e7d6792e32b37c90fa4938f76` | Clone remains intact and clean. Both branch tips and the stale remote DJ tip `6da199dbf1f6c9138464f193de7baaecd662515b` are ancestors of the consolidation branch and have archive refs                                                                    |

Both working repositories reported no stash entries and no untracked source files. The residual expansion shell has no `.git`, zero regular files, and only the previously inventoried directories and junctions. Ignored entries in the canonical repo and clone were classified as generated dependencies, Python bytecode, or four generated Tauri schema files; the targeted scan found no ignored local catalogue, user media, capture bundle, database, or notes to migrate. No ignored credentials or private keys outside generated dependency trees were identified by the filename-pattern check. Earlier cleanup actions were limited to the founder-authorized linked-worktree removal and `cargo clean` of the canonical generated Rust target; the independent clone remains preserved.

Two additional dangling owner commits were found in the canonical object database during `git fsck --no-reflogs`: `8dc34ecdef2b84658b3e4f79167a3be6676e66fe` (local music catalog) and `ac13b31a5e5ca5100a1aaf9437a16d272593ff8a` (bounded manual loops). Their parent commits are ancestors of the active branch. Their source/code file trees match the corresponding active commits `68e89a25a7b0f990233df2eb935e5a6c8810c5af` and `809b3461dc1a80be991b134f08d63d60826a3cfb`; each difference is limited to evidence-document wording. The exact original commits are retained under `refs/archive/pre-consolidation/source-canonical-dangling/`.

The same audit exposed 20 other unreferenced roots (18 blobs and two trees). They are now held under `refs/preserved/canonical-dangling/`. Together with the 49 previously preserved AudioValidation roots, all 71 dangling roots and both owner commits are retained. After adding these refs, `git fsck --no-reflogs --no-progress` exited 0 with no warnings. No commit, blob, tree, stash, or source branch was deleted.

The SHA-256 inventory is [`repository-consolidation-file-manifest-2026-12-16.csv`](evidence/repository-consolidation-file-manifest-2026-12-16.csv). It covers 88 commit/tree/ref snapshots, 367 distinct tracked path/content versions, and 65 preserved orphan blobs (432 verified blob rows total). SHA-256 is over Git blob bytes before checkout filters; each row's retained ref and path resolves to its recorded object. This explicitly handles the repository's `core.autocrlf=true` behavior. Generated dependency trees and Python bytecode are inventoried by category above and excluded as rebuildable outputs; the manifest does not contain local secrets or media.

### Gate 0 evidence and remaining criterion

- The canonical worktree was clean before creating this inventory; it remains on one registered worktree. The manifest and this report update are the only planned files in the Gate 0 evidence commit.
- Local `main` and `origin/main` are both `1d0323799d0a833a40b20cd58b1c79e43a11044b`. A read-only `git ls-remote --heads origin` matched the recorded four remote heads (`main` and the three existing feature branches); there was no remote `codex/sayt-consolidated` branch at audit time. No main, existing remote branch, or PR was changed.
- The last full software verification remains on source SHA `9b6ea686c0572f2b6e24ddc9efba78d1d0ea1e61`; the intervening current-HEAD delta is documentation-only, as detailed in the closeout snapshot. Current-document Prettier and diff checks pass. The Rust `target` remains absent, so no unnecessary multi-gigabyte rebuild was run.
- Gate 0's remote-tracking criterion is pending the authorized normal push of the committed integration branch. Until that branch exists and tracks `origin/codex/sayt-consolidated`, Gate 0 is not reported PASS and Package 0 has not started.

## Final physical-directory cleanup audit — 2026-12-17

**Outcome: PARTIAL — deletion blocked; both redundant physical paths remain.** This section records the current no-follow audit and supersedes earlier statements about the live contents and pending cleanup. No directory or file was deleted during this audit.

**Canonical repository:** `C:\Dev\SAYT`, branch `codex/sayt-consolidated`, audit source HEAD `6b7e00aebde0e5c8f10c94e26135eaaf0856e4ca`, tracking `origin/codex/sayt-consolidated` at the same SHA. This resolves the earlier Gate 0 remote-tracking hold. The worktree was clean before evidence files were added. There is one registered Git worktree, at the canonical path. Local `main` and `origin/main` both remain `1d0323799d0a833a40b20cd58b1c79e43a11044b`.

### No-follow filesystem inventory

Each directory was enumerated without descending through any reparse point. Ordinary files were hashed with SHA-256; file size, attributes, and modification time are in the attached evidence manifests. `fsutil reparsepoint query` and read-only reparse metadata inspection identified the links as mount-point junctions. Target metadata was recorded but no target was opened or followed.

| Directory                          | Entries | Ordinary files / logical bytes | Ordinary directories | Junctions | Ignored / untracked         | Other findings                                           |
| ---------------------------------- | ------: | -----------------------------: | -------------------: | --------: | --------------------------- | -------------------------------------------------------- |
| `C:\Dev\SAYT-AudioValidation`      |   5,570 |      4,148 / 136,797,412 bytes |                1,065 |       357 | 17,535 ignored; 0 untracked | 1 hidden/system entry; 0 enumeration or file-hash errors |
| `C:\Dev\SAYT-dj-feature-expansion` |     568 |                    0 / 0 bytes |                  206 |       362 | Not a Git worktree          | 0 nested `.git` entries; 0 enumeration errors            |

All 17,535 ignored paths in AudioValidation classify as generated dependency or Python-cache paths (16,563 under root `node_modules`, 966 reported through app dependency links, and 6 tool-cache paths). The 357 junctions there point lexically inside that clone. The 362 expansion junctions also have target metadata lexically inside the expansion path. No target-existence probe was made because it would follow the junction. The only ordinary image is the tracked 486-byte `apps/desktop/src-tauri/icons/icon.png`, which is present in canonical history.

Read-only file-ID inspection found 3,595 hard-link identity groups with links outside the audited AudioValidation tree: 3,269 generated dependency groups and 326 Git-metadata groups. External link names were not followed. No non-default alternate data stream was reported on ordinary files; the PowerShell ADS query returned item-not-found for the existing `.git` directory itself, so that one directory-stream check is unavailable. A process executable/command-line scan found no path references; `handle.exe` is unavailable, so open handles could not be exhaustively ruled out.

### Content and Git preservation

The AudioValidation checkout was clean at `57bbe6234842a4cd9f3ff05de8049301055cacbe`, exactly matching canonical ref `refs/archive/pre-consolidation/source-audio-validation/feat-m1-audio-validation-kit`. All 78 tracked tree entries matched their source Git blobs after the configured clean filter; all 78 have canonical SHA-256 blob evidence. Forty-four also match the current canonical working-tree file byte-for-byte; the other 34 are retained in the canonical Git archive as historical versions. No source, test, documentation, fixture, local-data, or credential file required transfer. There are no untracked files; all ignored paths are generated caches/dependencies.

All 56 refs enumerated from AudioValidation resolve in the canonical object database. All 1,186 object IDs present in that clone are also present canonically; no referenced ref or raw object was missing. The 49 preserved-object refs remain in the clone and in canonical `refs/preserved/audio-validation/dangling/`; all three AudioValidation source-tip archive refs remain. Canonical `git fsck --connectivity-only --no-progress` exited 0 with no output. The former expansion branch tip `3b447a04e98a0adbe36e06c9dc3d00d53a0659c7` remains reachable from the audited HEAD. The residual expansion shell contains no repository metadata.

Detailed evidence: [AudioValidation no-follow inventory](evidence/audio-validation-physical-inventory-2026-12-17.csv), [expansion no-follow inventory](evidence/expansion-shell-physical-inventory-2026-12-17.csv), and [78-entry content comparison](evidence/audio-validation-canonical-content-comparison-2026-12-17.csv).

### Deletion and storage outcome

Neither redundant directory was removed. At `2026-12-17 00:40:10.299 +03:00`, the standard PowerShell 7.6.9 command `Remove-Item -LiteralPath @('C:\Dev\SAYT-AudioValidation','C:\Dev\SAYT-dj-feature-expansion') -Recurse -Force -ErrorAction Stop` was rejected by the command tool with `Rejected(... blocked by policy)` before PowerShell started. The environment provided no approval prompt or escalation path. No deletion occurred, and no alternate syntax or deletion mechanism was tried. A process executable/command-line scan found no independent process path references after excluding the command runner itself; `handle.exe` is unavailable, so open handles were not exhaustively ruled out. No junction targets were traversed or modified.

| C: free-space reading                       | Timestamp (Nairobi)              |     Free bytes |
| ------------------------------------------- | -------------------------------- | -------------: |
| Before filesystem audit                     | `2026-12-17 00:01:39.900 +03:00` | 25,163,165,696 |
| After audit and evidence-manifest creation  | `2026-12-17 00:26:50.633 +03:00` | 24,867,049,472 |
| Immediately before blocked deletion request | `2026-12-17 00:40:10.299 +03:00` | 23,035,588,608 |
| After blocked request and state check       | `2026-12-17 00:41:12.625 +03:00` | 22,744,489,984 |

The filesystem-audit interval showed a volume-level change of **−296,116,224 bytes (−0.276 GiB)**. Across the blocked deletion request and state check, the volume reading changed by **−291,098,624 bytes**. The command tool rejected the request before PowerShell started, so this second change is unrelated volume activity. **Bytes reclaimed from the two directories: 0**, because neither was deleted. These logical file totals are not allocated-space estimates; hard links make any eventual reclaim differ from logical size.

The `cargo check --locked` process that was already running when this task began completed with exit 0. It left a canonical ignored `target` tree of 3,790 files and 997,811,067 logical bytes; this task started no additional build and did not clean that cache. The read-only GitHub Actions page last showed run #83 for this audit HEAD as **In progress, 0/3 jobs complete**; no job-level result was available. No remote branch, PR, GitHub `main`, local `main`, or release was modified, and nothing was pushed.

**Remaining owner action:** remove `C:\Dev\SAYT-AudioValidation` and `C:\Dev\SAYT-dj-feature-expansion` through a Windows-approved operation that removes the two directory entries and their junction entries without traversing or deleting any junction target. The command tool rejected the exact recursive PowerShell operation and exposed no approval mechanism; the owner must perform the approved removal. Until then, the physical three-directory consolidation is incomplete.
