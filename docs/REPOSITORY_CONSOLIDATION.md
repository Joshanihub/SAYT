# Repository Consolidation Record

**Status:** PARTIAL — one canonical Git worktree is active; redundant generated folders and the independent clone remain because the filesystem tool rejected recursive removal.  
**Owner:** SAYT project owner  
**Prepared:** 2026-12-14  
**Version:** 1.0  
**Canonical repository:** `C:\Dev\SAYT`  
**Active branch:** `codex/sayt-consolidated`

## Source inventory

The three discovered SAYT locations were clean of tracked, staged, unstaged, and untracked source changes before consolidation. Their measured logical sizes came from a Robocopy dry run using `/L /S /BYTES /NFL /NDL /NJH /XJ`; junction targets were excluded. Logical size is not allocated disk size.

| Source path | Classification | Original branch and HEAD | Logical size before cleanup | Result |
| --- | --- | --- | ---: | --- |
| `C:\Dev\SAYT` | Canonical independent repository; `.git` directory | `feat/stitch-m1-dj-workspace` — `ee137e288b324a50e6f9b1574c4aee9d4eee1c09` | 11,119,403,611 bytes | Retained; now on `codex/sayt-consolidated` |
| `C:\Dev\SAYT-dj-feature-expansion` | Linked worktree sharing `C:\Dev\SAYT\.git` | `feat/dj-command-system` — `3b447a04e98a0adbe36e06c9dc3d00d53a0659c7` | 15,210,485,338 bytes | Git worktree unregistered and checkout removed; ignored dependency folders remain |
| `C:\Dev\SAYT-AudioValidation` | Independent clone with its own `.git` directory | `feat/m1-audio-validation-kit` — `57bbe6234842a4cd9f3ff05de8049301055cacbe` | 136,483,011 bytes | Source history imported and preserved; clone remains on disk |

At the initial inventory, the common repository had two registered worktrees: the canonical directory and the linked expansion worktree. The AudioValidation clone had its own Git object database. No media, app database, credentials, or design archive was copied or removed.

## Branch and object preservation

The active product line was `feat/dj-command-system` at `3b447a0`; it descends from the canonical `feat/stitch-m1-dj-workspace` tip. The 39 commits after that Stitch tip were already present on the active product line, so no second integration was needed.

The AudioValidation branch shares `main` as its base and has six commits beyond that base. `git cherry` found one patch-equivalent CI commit already represented in the active line and five patch-unique commits. A local no-fast-forward merge preserves the full branch ancestry. The active line already contained newer versions of the overlapping validation toolkit; the merge retained those versions and the Linux CI prerequisite/test steps.

| Source ref | Original SHA | Canonical preservation ref | Integration |
| --- | --- | --- | --- |
| SAYT `feat/stitch-m1-dj-workspace` | `ee137e288b324a50e6f9b1574c4aee9d4eee1c09` | `refs/archive/pre-consolidation/source-sayt/feat-stitch-m1-dj-workspace` | Ancestor of active product line |
| Expansion `feat/dj-command-system` | `3b447a04e98a0adbe36e06c9dc3d00d53a0659c7` | `refs/archive/pre-consolidation/source-expansion/feat-dj-command-system` | Base of consolidation branch |
| AudioValidation `feat/m1-audio-validation-kit` | `57bbe6234842a4cd9f3ff05de8049301055cacbe` | `refs/archive/pre-consolidation/source-audio-validation/feat-m1-audio-validation-kit` | Merged as second parent |
| AudioValidation `feat/stitch-m1-dj-workspace` | `693983fd0548079e7d6792e32b37c90fa4938f76` | `refs/archive/pre-consolidation/source-audio-validation/feat-stitch-m1-dj-workspace` | Ancestor of the current Stitch line |
| AudioValidation stale `origin/feat/dj-command-system` | `6da199dbf1f6c9138464f193de7baaecd662515b` | `refs/archive/pre-consolidation/source-audio-validation/remote-origin-feat-dj-command-system` | Ancestor of the current DJ line |
| Source `main` | `1d0323799d0a833a40b20cd58b1c79e43a11044b` | `refs/archive/pre-consolidation/source-main/main` | Preserved unchanged |

The linked worktree was integrated by merge commit `789dc2f5039164653a5ae25b8b439e6a2ad0651d` (`merge: consolidate audio validation branch`), with parents `3b447a0` and `57bbe62`. The merge tree equals the newer active tree because overlapping toolkit changes were already present or superseded there. Four add/add conflicts were reviewed individually: `PHYSICAL_DEVICE_TEST_GUIDE.md`, `generate_fixtures.py`, `tests/test_generate.py`, and `verify_fixtures.py`. The retained active versions include the no-device recovery guidance, atomic output handling, symlink/hardlink protections, and path-confinement checks. The workflow auto-merge retains both `libasound2-dev` and the Linux validation test step.

The AudioValidation clone also contained a dangling commit, `482e0842a28599c61bceb3ffdde9d494072fadaf`, and 48 other dangling roots (47 blobs and one tree). All 49 roots are preserved in the canonical object database under `refs/preserved/audio-validation/dangling/`. The dangling commit is intentionally not part of the active branch because it proposes a project `LICENSE` while the accepted project decision keeps SAYT licensing pending. Its commit and tree remain readable from the canonical repository.

## Consolidation and cleanup evidence

- Active branch: `codex/sayt-consolidated`.
- Consolidation merge SHA: `789dc2f5039164653a5ae25b8b439e6a2ad0651d` at the time of this record; later documentation or implementation commits may advance it.
- The original `main` SHA remains `1d0323799d0a833a40b20cd58b1c79e43a11044b`.
- No push, force-push, remote branch update, PR update, or merge to GitHub `main` was performed.
- `git worktree remove C:\Dev\SAYT-dj-feature-expansion` succeeded and removed its registration. Git left only ignored generated `node_modules` paths. A scan found 362 reparse points in those generated trees and confirmed all targets resolve within the redundant expansion directory.
- A follow-up recursive removal of the exact generated `node_modules` directories was rejected by the command tool with `blocked by policy`; no files were removed by that rejected command. The independent AudioValidation clone was therefore retained rather than trying another deletion route. These two paths remain cleanup blockers, not active checkouts.
- Free space immediately before linked-worktree removal was `2,163,343,360` bytes. The later volume reading was `16,350,879,744` bytes free, a measured net increase of `14,187,536,384` bytes. Earlier free-space readings varied while no SAYT files were deleted, so this is a volume-level net change, not a precise attribution to individual files.
- Original logical sizes above show `target` as the dominant consumer. The remaining expansion dependency trees are about 126 MB logical from the earlier per-directory dry run; the independent clone is about 130 MiB logical. The canonical Rust `target` and dependency environment were retained.

## Verification recorded

| Check | Result |
| --- | --- |
| Source branch and recovery commit objects resolve in canonical repository | PASS |
| Source branch tips are ancestors of `codex/sayt-consolidated` where expected | PASS |
| Source worktrees clean before removal | PASS |
| `git diff --check` after merge | PASS |
| `git fsck --connectivity-only --no-progress` | PASS; exit 0, reported unrelated dangling blobs/trees left untouched |
| Registered worktree list after consolidation | PASS; exactly `C:/Dev/SAYT` on `codex/sayt-consolidated` |
| Full project verification after merge | NOT RUN yet |
| Removal of ignored expansion dependencies and independent clone | BLOCKED by command-tool policy; preserved on disk |

The source clone, its stale remote-tracking refs, the 49 dangling roots, and all branch tips remain recoverable. This record does not claim that all redundant SAYT files have been deleted or that project tests pass.
