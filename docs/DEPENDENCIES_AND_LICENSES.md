# Dependencies and licenses

**Status:** PROPOSED inventory; owner and legal review pending<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-29<br>
**Version:** 0.3.17

## SAYT license decision

The owner has not selected SAYT's project license. No project license grant or project SPDX metadata is included. The public repository must not imply that SAYT code is available for reuse or redistribution. A GPL-3.0-or-later text from an earlier local draft was excluded from the public file set; it was a proposal, not an owner decision. The project may be publicly visible on GitHub while all rights remain reserved. Update this section, Cargo package metadata, and the root license file only after the owner chooses.

## Third-party inventory

The direct Rust and npm dependencies, exact pins, recorded license strings, toolchain pins, and sources are listed in [`licensing/third-party.md`](licensing/third-party.md). The pnpm resolved-license output is [`licensing/npm-licenses.txt`](licensing/npm-licenses.txt). These inventories concern third-party components and do not license SAYT. Cargo deny skips workspace crates marked `publish = false` while the project-license decision is pending; it still checks the third-party dependency graph.

## M1 release-candidate packaging

The branch-only packaging workflow pins its GitHub Actions by commit and emits
an SPDX JSON source-dependency SBOM with each Windows and macOS artifact. Syft
scans the repository manifests and lockfiles before build outputs are created.
The workflow also includes SHA-256 checksums, build metadata, package
inspection output, and the four font/icon notices copied from
`apps/desktop/public/licenses`. These artifacts support owner review; they do
not settle third-party compatibility or grant a SAYT project license. The
project license and distribution decision remain with the owner.

The release-only Tauri configuration uses platform-ready icon sizes and an
`.icns` generated from the existing `src-tauri/icons/icon.png` with the
repository-pinned Tauri CLI. The generated files add no new icon source. They
do not change the unresolved SAYT project-mark or release-license decision.

The first native candidate build exposed Tauri's major/minor package check:
the locked Rust `tauri 2.12.7` was paired with `@tauri-apps/api 2.9.1`. The
direct npm pin and lockfile now use `@tauri-apps/api 2.12.5`, published with
`Apache-2.0 OR MIT` metadata. The official [npm registry metadata](https://registry.npmjs.org/@tauri-apps%2fapi)
listed `2.12.5` as the newest `2.12.x` version on 2026-12-29; the overall
`latest` tag was `2.13.0`, which does not match the locked Rust minor release.
The failed pre-alignment runner check is recorded in [candidate run 4](https://github.com/Joshanihub/SAYT/actions/runs/52424270521).

## Cargo resolution and local analysis pins — 2026-12-27

The desktop startup repair replaced the yanked exact `sha2 0.11.2` pin with
`0.11.3` in the engine and library crates. SHA-256 remains the existing
full-file content identity; no hashing algorithm or track-ID format changed.
Both workspace consumers retain the exact `serde_json 1.0.157` pin. Cargo's
resolver reconciled the lockfile: the locked graph has one `bytes` version and
one `serde_json` version, while `sha2 0.11.3` remains a direct version alongside
the separate transitive `sha2 0.10.9` required elsewhere. The marker analyzer
uses existing serialization and hashing crates and adds no new dependency.

`cargo metadata --locked --format-version 1`, the workspace dependency-tree
inspection, and the early isolated Tauri build completed after reconciliation.
Final check, test and advisory-scan outcomes for the cue/loop change are in
[`VERIFICATION_EVIDENCE.md`](VERIFICATION_EVIDENCE.md). These resolution and
build checks do not constitute a release security review.

The final local `cargo audit --no-fetch` exited 0 with no vulnerability
advisory entries and seven allowed warnings: six unmaintained dependencies
and the existing `glib 0.18.5` unsoundness advisory. The yanked
`pin-project-lite 0.2.18` lock was replaced by `0.2.19`. `cargo deny check
--hide-inclusion-graph bans licenses sources` did not pass: `webpki-root-certs
1.0.11` uses `CDLA-Permissive-2.0`, which is not in the project allowlist. No
license was added to the allowlist; owner/legal review is still required.

## CPAL stable device-ID compatibility review — 2026-12-20

The exact direct pin is now CPAL 0.18.2, retrieved from crates.io on 2026-12-20. CPAL provides stable `DeviceId` values and host lookup by ID; its 0.18 release changes the stream-config API and default output-format/rate preference. The engine now resolves selected devices by stable ID, supports CPAL's numeric PCM output formats through the existing float-to-sample callback conversion, and continues to reject DSD formats. The update and decision are recorded in [`DECISIONS/ADR-011-stable-audio-device-identifiers.md`](DECISIONS/ADR-011-stable-audio-device-identifiers.md); physical output and reconnection checks remain open in [`REQUIREMENTS.md`](REQUIREMENTS.md).

The 2026-12-20 lockfile scan used `cargo audit --no-fetch`: no vulnerability advisories were reported, and nine allowed warnings remain (six unmaintained-crate warnings, the existing GLib 0.18.5 unsoundness advisory, and yanked warnings for `pin-project-lite 0.2.18` and `sha2 0.11.2`). `cargo deny check --hide-inclusion-graph bans licenses sources` passed; it reports existing duplicate transitive lock entries. These warnings are recorded for review and are not CPAL-specific.

## Package 0 dependency scans — 2026-12-17

On the Windows checkout at source/test head `957bc522448c02eb99b8c11ee696236b59792422`, `corepack pnpm audit` exited 0 with no known vulnerabilities; `cross-spawn@7.1.2` remains the locked remediation. `cargo audit` exited 0 with nine allowed warnings: six unmaintained-crate notices, the GLib 0.18.5 unsoundness advisory, and yanked warnings for `pin-project-lite 0.2.18` and `sha2 0.11.2`. The advisory database loaded and dependency scan ran, but online yanked-status requests timed out, so the current yanked status is unverified. `cargo deny check --hide-inclusion-graph bans licenses sources` exited 0 with existing duplicate-lock-entry warnings. No dependency or lockfile changed in Package 0. See [`PACKAGE_0_CLOSEOUT_2026-12-17.md`](PACKAGE_0_CLOSEOUT_2026-12-17.md) for exact commands and outputs.

## Rust dependency advisory follow-up — 2026-12-12

The RustSec scan on branch head `1c61669` found three advisories in the locked `serde_json 1.0.154` dependency: [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649) (invalid `RawValue` content when deserialized from a map), [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650) (stack-overflow denial of service when parsing crafted `Value` input), and [RUSTSEC-2026-0659](https://rustsec.org/advisories/RUSTSEC-2026-0659) (undefined behavior for certain non-ASCII map keys deserialized as `bool`). RustSec lists `serde_json >=1.0.157` as patched for all three. The desktop's direct exact pin and `Cargo.lock` now resolve to `serde_json 1.0.157`.

After the pin and lockfile update, both `cargo audit` and `cargo audit --no-fetch` pass with zero vulnerability advisories. Nine allowed warnings remain: six unmaintained-crate notices, the existing GLib unsoundness advisory, and two yanked-package notices. `cargo deny check --hide-inclusion-graph bans licenses sources` also passes with existing duplicate-lock warnings. These are dependency-version scans; they do not establish whether an affected code path was reachable in SAYT or prove release security. Local verification details and the prior CI failure are recorded in [`VERIFICATION_EVIDENCE.md`](VERIFICATION_EVIDENCE.md).

Exact-head GitHub Actions run [#81](https://github.com/Joshanihub/SAYT/actions/runs/49008044931) for commit `208e8c0` completed successfully on Windows, macOS, and Ubuntu. This verifies the dependency remediation commit; subsequent documentation-only changes require their own exact-head workflow result.

## Stitch font and icon asset audit

**Retrieved and byte-hashed:** 2026-11-26. Official Google Fonts metadata was pinned to `google/fonts` commit `6ebe737e44fd64ee736bbc6feed6136a6dbfd222`. It reports the following families as SIL Open Font License 1.1 (OFL); their pinned license files and Google Fonts' permission to bundle/redistribute fonts with software are linked here: [Inter OFL](https://github.com/google/fonts/blob/6ebe737e44fd64ee736bbc6feed6136a6dbfd222/ofl/inter/OFL.txt), [Space Grotesk OFL](https://github.com/google/fonts/blob/6ebe737e44fd64ee736bbc6feed6136a6dbfd222/ofl/spacegrotesk/OFL.txt), and [JetBrains Mono OFL](https://github.com/google/fonts/blob/6ebe737e44fd64ee736bbc6feed6136a6dbfd222/ofl/jetbrainsmono/OFL.txt). Material Symbols Outlined is identified as Apache 2.0 by [Google's Material Symbols guide](https://developers.google.com/fonts/docs/material_symbols?hl=en) and the official [`google/material-design-icons` LICENSE](https://github.com/google/material-design-icons/blob/10ecc14790612ca8fd164e3f4ffe9c16fc50d5b7/LICENSE), pinned to commit `10ecc14790612ca8fd164e3f4ffe9c16fc50d5b7`.

The owner's master implementation instruction authorizes these exact Stitch font roles and the Material Symbols Outlined icon style for the supplied screens. The variable WOFF2 assets and applicable upstream license texts are now included. The font-face rules preserve the Unicode ranges returned by Google's CSS API: Inter and JetBrains Mono include Latin, Greek, Cyrillic and Vietnamese subsets, while Space Grotesk includes Latin, Latin Extended and Vietnamese. System fallbacks remain active for characters outside those subsets. This is an asset-use decision for the approved design, not a SAYT project license decision.

| Family / role                               | Pinned selection                             | Included assets / scope                                                    | Notice                                                              |
| ------------------------------------------- | -------------------------------------------- | -------------------------------------------------------------------------- | ------------------------------------------------------------------- |
| Inter / body and navigation                 | `inter/v20`, variable `wght 100–900`         | 7 subsets: Latin, Latin Extended, Greek, Cyrillic, Vietnamese              | `apps/desktop/public/licenses/Inter-OFL.txt`                        |
| Space Grotesk / display and hardware labels | `spacegrotesk/v22`, variable `wght 300–700`  | 3 subsets: Latin, Latin Extended, Vietnamese                               | `apps/desktop/public/licenses/Space-Grotesk-OFL.txt`                |
| JetBrains Mono / telemetry                  | `jetbrainsmono/v24`, variable `wght 100–800` | 6 subsets: Latin, Latin Extended, Greek, Cyrillic, Vietnamese              | `apps/desktop/public/licenses/JetBrains-Mono-OFL.txt`               |
| Material Symbols Outlined / Stitch icons    | `materialsymbolsoutlined/v387`               | 66 verified ligatures; 51,720-byte WOFF2 subset from 4,026,236-byte source | `apps/desktop/public/licenses/Material-Design-Icons-Apache-2.0.txt` |

Original candidate bytes remain in `%TEMP%\SAYT-Font-Audit-8e38a43`. Exact source URLs, local paths, source and output SHA-256 values, and byte sizes for all 17 WOFF2 files are recorded in [`tools/font-assets/asset-manifest.json`](../tools/font-assets/asset-manifest.json). Google's variable-font CSS was retrieved with a full Chrome 131 user agent. The icon subset is reproducibly generated from the version-pinned Material Symbols source by [`build_material_symbols.py`](../tools/font-assets/build_material_symbols.py), using exact optional tool pins in [`requirements.txt`](../tools/font-assets/requirements.txt). [`verify_assets.py`](../tools/font-assets/verify_assets.py) checks all 17 assets, four notices, local-only CSS URLs, font roles, and the M1 icon list; Vite copies the notices to `apps/desktop/dist/licenses`. The Windows Tauri window rendered the supplied typography roles and Material Symbols at a 1280×800 client viewport. That render has not yet been compared against the matching Stitch image; 1440×900 and narrow captures remain NOT RUN. SAYT's project license remains undecided.

**Audit-order variance:** `DESIGN_SYSTEM.md` required recording provenance in the decision register before fetching any font/icon. Candidate font bytes were fetched to the isolated `%TEMP%\SAYT-Font-Audit-8e38a43` directory before that register was updated, solely to hash the actual CDN bytes. No repository or app assets changed during that audit. The owner later authorized the supplied Stitch typography and icon roles; that authorization and provenance were recorded before adding them to the application.

Current owner-review items:

- On 2026-12-05, a fresh `corepack pnpm audit` found low-severity [GHSA-3924-r96c-gp9w](https://github.com/advisories/GHSA-3924-r96c-gp9w), affecting `minimatch` `>=11.0.6 <11.0.10`. The advisory describes prototype-pollution behavior in shared matcher caching when processing the special `__proto__` key. `pnpm why minimatch` showed it only in the ESLint development toolchain. SAYT now pins `minimatch@11.0.10`; the registry integrity matches `pnpm-lock.yaml`, and the registry reports BlueOak-1.0.0 with Node `20 || >=22`. After `corepack pnpm install --frozen-lockfile`, `corepack pnpm audit` reports no known vulnerabilities. The fix changes a development dependency; it does not establish that a hostile matcher input was reachable in SAYT. The package's BlueOak license status remains for owner/legal review.
- On 2026-12-04, a fresh `corepack pnpm audit --json` found [GHSA-w3gc-668g-rf8f](https://github.com/advisories/GHSA-w3gc-668g-rf8f), a high-severity Windows command-injection advisory affecting `cross-spawn` versions below 7.1.1. It resolved only through the ESLint development toolchain. The prior 7.1.0 override fixed two earlier advisories but was still affected by this newly published advisory. SAYT now pins `cross-spawn@7.1.2` in `pnpm-workspace.yaml`; upstream 7.1.1 fixes the advisory and upstream 7.1.2 restores batch-file path behavior regressed by 7.1.0. The registry reports MIT and the lockfile integrity matches the 7.1.2 registry metadata. After `corepack pnpm install --frozen-lockfile`, `corepack pnpm audit --json` reports zero advisories. The full local Rust and frontend verification matrix passes; this source update requires its own exact-head GitHub CI result. This is dependency-scanner evidence, not a reachability assessment of hostile command arguments in SAYT.
- The continuation handoff attributed formatting failures to [run #73](https://github.com/Joshanihub/SAYT/actions/runs/47438315005) and [run #74](https://github.com/Joshanihub/SAYT/actions/runs/47439301658), with `docs/VERIFICATION_EVIDENCE.md` identified as the cause. On 2026-12-17, the public page for #73 showed “In progress” with 0/3 jobs and #74 showed “Waiting for #73”; job details were sign-in gated. The attributed job outcomes are not independently verified here, so this record does not claim either run passed or failed and does not infer which later steps ran. The evidence file was formatted with the pinned Prettier, and local `corepack pnpm format:check` passes; the new exact-head run is recorded separately below.
- Exact-head push run [#76](https://github.com/Joshanihub/SAYT/actions/runs/47494871106) for `799c224` was shown as In progress with 0/3 jobs in the latest live check on 2026-12-05. No matrix result or pass is claimed; this run does not cover this subsequent evidence update.
- Exact-head push run [45731618779](https://github.com/Joshanihub/SAYT/actions/runs/45731618779) and PR run [45731625225](https://github.com/Joshanihub/SAYT/actions/runs/45731625225) passed Windows, macOS, and Ubuntu for head `ace3ad571e899f11c2ee2ca5e5d357ff1c819f81`. On Linux, the PR job's Python suite passed 52 tests; the normal fixture manifest passed 77/77 checks. Negative verifier tests also print expected failure reports while asserting those invalid inputs are rejected.
- At that historical exact-head Linux job, `pnpm audit` reported no known vulnerabilities and the resolver listed `minimatch@11.0.9`. The current lockfile is now pinned to `minimatch@11.0.10` after the 2026-12-05 advisory and audit follow-up above. `pnpm licenses list --recursive` reports two development-only packages with `BlueOak-1.0.0`: `@isaacs/nonrecursive-glob-match@1.1.0` and `minimatch`. `pnpm why` places them under the ESLint development toolchain. The [Blue Oak Model License 1.0.0](https://blueoakcouncil.org/license/1.0.0) requires recipients to receive its license text or a link and includes a contributor patent license and no-liability terms. Applicability and distribution handling remain for owner/legal review; no allowlist change was made.
- `cargo audit` refreshed the RustSec database in exact-head CI on 2026-11-26 and reported no known vulnerabilities, plus five unmaintained-package warnings and the unsoundness advisory [RUSTSEC-2024-0429](https://rustsec.org/advisories/RUSTSEC-2024-0429.html) for `glib 0.18.5`. The affected `VariantStrIter` iterator methods have undefined-behaviour risk and RustSec lists `glib >=0.20.0` as patched. `glib 0.18.5` is in the Linux Tauri/GTK graph; a source scan found no `VariantStrIter` or `array_iter_str` use in SAYT or cached dependency sources outside the `glib` crate itself. This lowers observed direct reachability but is not a binary call-graph audit or a security clearance.
- RustSec also lists [RUSTSEC-2026-0274](https://rustsec.org/advisories/RUSTSEC-2026-0274.html), a panic-safety memory-corruption issue in `rtrb` versions below `0.3.5` and `0.4.0`. The current lockfile pins `rtrb 0.4.1`, and `cargo tree --locked --offline --workspace --all-features --edges all --target all -i rtrb@0.4.1` confirms it is used by `sayt-engine`; the pinned version is within RustSec's stated patched range. This advisory does not show the locked version as affected.
- `cargo tree --locked --offline --workspace --all-features --edges all --target all -i <crate>` showed `proc-macro-error@1.0.4` in the Linux GTK macro build graph, but no resolved workspace graph path for `chrono@0.4.45`, `zbus_names@4.3.5`, `zvariant@5.15.1`, or `zvariant_derive@5.15.1`. Those four remain in `Cargo.lock`, which `cargo audit` scans; they were not shown as active dependencies in the all-workspace/all-target resolution. Their RustSec records are [chrono](https://rustsec.org/advisories/RUSTSEC-2026-0543.html), [proc-macro-error](https://rustsec.org/advisories/RUSTSEC-2024-0370.html), [zbus_names](https://rustsec.org/advisories/RUSTSEC-2026-0371.html), [zvariant](https://rustsec.org/advisories/RUSTSEC-2026-0370.html), and [zvariant_derive](https://rustsec.org/advisories/RUSTSEC-2026-0372.html). No transitive upgrade was made; re-evaluate when the Linux Tauri dependency stack changes.
- `cargo deny check --hide-inclusion-graph bans licenses sources` passed on 2026-11-26. It emitted duplicate-lockfile-entry warnings; no dependency-policy allowlist was widened.
- Local `cargo audit` on 2026-11-27 refreshed the advisory database after the local catalog dependency addition. It found no known vulnerability advisories and reported six unmaintained crate warnings plus the existing `glib 0.18.5` unsoundness warning. `cargo deny check --hide-inclusion-graph bans licenses sources` passed on 2026-11-27 with duplicate-lock-entry warnings. Exact new direct pins and license metadata are recorded in [`licensing/third-party.md`](licensing/third-party.md); no license allowlist was widened.
- On 2026-12-04, `cargo audit --no-fetch` scanned 532 locked crate dependencies against the locally refreshed database of 1,597 advisories. It reported no vulnerability advisory, and repeated six unmaintained-crate warnings plus the `glib 0.18.5` unsoundness notice. A normal fetch run refreshed the RustSec database but timed out while checking some crates.io yanked statuses; use the no-fetch result for the completed local advisory scan and do not claim yanked-status verification. `cargo deny check --hide-inclusion-graph bans licenses sources` passed with existing duplicate-lock-entry warnings.
- On 2026-12-28, `cargo audit` found [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724) in locked `zbus 5.19.0`. `Cargo.lock` now pins `zbus` and `zbus_macros` to `5.19.1`, which the advisory lists as patched. The follow-up online `cargo audit` passed with zero vulnerability advisories and eight allowed warnings: six unmaintained-crate warnings, the `glib 0.18.5` unsoundness warning, and the `field-offset 0.3.6` yanked warning. `cargo tree --locked --offline --workspace --all-features --edges all --target all -i zbus@5.19.1` emitted no dependency path; `cargo audit` still checks the locked package. `cargo deny check --hide-inclusion-graph bans licenses sources` passes with a version-scoped exception for `webpki-root-certs 1.0.11` and its reported `CDLA-Permissive-2.0` license; this is not added to the global allowlist or a legal compatibility determination.
- A packaged-artifact SBOM, review of the active Linux GTK dependency path, and legal review are required before distributing binaries. The SAYT project license and third-party/font/icon approvals remain owner decisions.

Do not silently widen license allowlists or describe scanner output as legal approval.
