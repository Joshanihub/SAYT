# SAYT — Full Product Implementation Goal and Codex Master Guide

**Document type:** Persistent Codex Goal / Product Engineering Master Specification  
**Product:** SAYT — Open Music Creation & Performance Platform  
**Owner:** SAYT project owner  
**Specification version:** 2.1.4 (v1.1 foundation plus v2 continuation, governance amendment, autonomous execution alignment, review corrections, and stable M1 device identity)
**Foundation baseline:** 26 November 2026; **v2 continuation:** 12 December 2026  
**Execution model:** One long-running Codex-owned implementation goal, milestone-gated and sequential. Codex is the sole active implementation owner; prior Gemini/Antigravity work is historical input to audit and integrate, not a parallel workstream. This is not a request to produce one enormous unreviewed commit.

---

## 0. Executive Goal

Build SAYT into the complete independent music creation, DJ performance, studio production and live-performance platform described in the founder-approved product direction and represented, in part, by the supplied Stitch design archive.

The goal is to deliver a **real, production-grade application end to end**. Every feature that is presented as available must be connected to real application state, real domain logic, real persistence where required, and a real audio/device/backend capability. A screen that merely resembles the reference, a button that only changes its colour, a hardcoded track, a fake meter, an animated playhead detached from the engine, or a success message without a successful operation is not an implementation.

The supplied Stitch archive is a **partial, evolving design package**, not the final design system or final screen inventory. Implement every screen and component contained in this package to the fullest approved visual and functional specification, while keeping the architecture and design system extensible for future Stitch screens and changes. Do not invent final layouts for screens that have not yet been supplied or approved.

The complete product direction includes these product modes:

1. **SAYT DJ** — local-first DJ playback, mixing and performance.
2. **SAYT Bridge** — lawful library, playlist and collection interoperability.
3. **SAYT Studio** — DAW-style arrangement, mixing, MIDI and clip-based creation.
4. **SAYT Stage** — a dedicated live-performance mode; document the detailed behaviour and design from accepted product direction with conservative defaults before implementation. Routine design and engineering choices are delegated under §38; founder acceptance remains final.
5. **SAYT Connect** — a connectivity/integration mode; document the detailed behaviour and design from accepted product direction with conservative defaults before implementation. External rights, data, safety and material scope decisions retain their founder/legal gates.

The desktop application is the first-class target. Web and mobile expansion, collaboration/cloud capabilities and other future platform extensions come after the desktop product and its audio architecture are reliable. The product is local-first: users must not be forced to create an account, subscribe, or connect a streaming service merely to use the core local DJ and production capabilities.

**Do not declare this goal complete because M1 or the first Stitch screens are finished.** It is complete only when every accepted capability in this document and every subsequently approved design/specification has been implemented, tested, documented, reviewed, and released with evidence.

---

## 1. How Codex Must Operate This Goal

**Owner's execution instruction (26 November 2026): All SAYT work is to be carried out through Codex to avoid confusion from parallel agents and separate worktrees.** Codex must take ownership of the historical PR #2 contribution, review and consolidate it, and continue the entire long-term product implementation under this single goal. Do not ask Gemini or Antigravity to continue implementation unless the owner explicitly reverses this decision.

Treat this document as the long-running product goal and acceptance contract. Work through it in ordered, independently reviewable increments until all approved scope is complete.

### 1.1 Start with a fresh reality check

At the start of every work session:

- Inspect the actual repository, active branch, `git status`, latest commit, remote branches, open pull requests and latest GitHub Actions runs.
- Do not assume the repository state in this document is still current. This file contains a dated snapshot only.
- Read `AGENTS.md`, relevant architecture documents, ADRs, requirements, roadmap, dependency/licence register, implementation map, and code for the area being changed.
- Inspect the actual code before deciding whether something is implemented. A status document or an agent report is not proof by itself.
- Identify existing branches and worktrees, including historical contributions made by Gemini/Antigravity. Preserve their committed work, but do not continue parallel implementation through those agents.
- **Codex is the sole active implementation owner for SAYT.** Do not create or assign implementation tasks to Gemini, Antigravity, or a second agent/worktree unless the owner explicitly changes this instruction.
- Use the single owner-designated active checkout discovered at session start. The historic canonical path was `C:\Dev\SAYT`; a later active feature checkout was reported as `C:\Dev\SAYT-dj-feature-expansion`. Reconcile these locations under §20.2; do not modify both or switch worktrees without owner approval.
- Work sequentially in one canonical worktree. Use focused commits and reviewable PRs, but do not run parallel contributors against overlapping or separate SAYT clones.
- Never overwrite, reset, clean, force-push, rebase, or delete historical branches or owner work without explicit owner approval.
- Never assume an attachment or design archive was committed. Verify its exact path and checksum.

### 1.2 Use small, reviewable delivery increments

Do not try to implement the entire product in one huge branch or one pull request. Use milestone-sized and feature-sized branches/PRs. A PR must have a narrow purpose, explicit acceptance criteria, test evidence, a rollback plan and a clear statement of what is not yet verified.

Prepare reviewable PRs. Under the founder's later autonomous mandate (§38), routine merges are delegated to Codex after independent review and exact-head CI pass; final product/milestone acceptance and stable release remain founder-owned.

### 1.3 Keep this goal and the status register current

Create and maintain the following project records if they do not already exist. Reuse existing documents when equivalent; do not create duplicate competing sources of truth.

- `docs/PRODUCT_VISION.md` — product promise, principles, modes, user groups and boundaries.
- `docs/MASTER_IMPLEMENTATION_ROADMAP.md` — milestone ordering, dependencies and exit gates.
- `docs/PROJECT_STATUS.md` — current verified status, current branches/PRs, blockers, next actions and evidence links.
- `docs/FEATURE_ACCEPTANCE_MATRIX.md` — feature-by-feature state and acceptance evidence.
- `docs/DECISION_REGISTER.md` — unresolved owner decisions and accepted ADRs.
- `docs/DESIGN_SYSTEM.md` — tokens, type, spacing, component, responsive and motion rules reconciled with approved Stitch revisions.
- `docs/DESIGN_IMPLEMENTATION_MAP.md` — every screen, design asset, UI component, backend contract, persistence and verification state.
- `docs/VERIFICATION_EVIDENCE.md` — exact commands, environments, CI links, desktop tests, physical hardware test logs and evidence dates.

Keep a project status record in the repository and update it in every relevant PR. Do not silently rewrite historical results; append new evidence and identify superseded claims.

### 1.4 Continue in safe increments; do not stop at planning

After the initial audit and plan, implement the highest-priority unblocked task. Do not merely return a roadmap. Continue through implementation, tests, documentation, commits and PR updates within the available work session. If a decision is genuinely owner-controlled or a prerequisite is unavailable, record the blocker precisely, complete independent work that remains safe, and provide the owner with the smallest useful decision request.

Do not wait in repeated status loops. Do not claim that work is running in the background unless an actual automation has been configured. Report only work completed in the current session or supported by repository evidence.

---

## 2. Authority, Source-of-Truth and Design Package

### 2.1 Precedence when requirements conflict

Use this order of authority:

1. Explicit current founder decision or signed-off product decision.
2. Accepted ADRs and current `AGENTS.md` engineering constraints.
3. Approved SAYT brand identity and functional semantics. Until canonical tokens are reconciled against the Stitch references and runtime, existing values remain provisional. The autonomous mandate delegates routine token and UX choices inside this direction to Codex; founder product acceptance remains final.
4. Current verified product requirements and architecture.
5. Reference authority by surface category. This is a partition, not a ranking: a source is authoritative only for the surfaces it governs.

| Surface category                                                                                                                                                                                 | Authoritative reference                                                                                                   |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------- |
| App shell, navigation, header, menus/overlays, Home, Search/Discover, Library browsing, Music Hub browsing, Settings structure, appearance customisation structure, global player, motion/finish | Mochy UX as a behavioural and quality reference, implemented clean-room in SAYT's brand                                   |
| Specialist DJ workspaces: Deck/waveform/mixer composition (01), Track Preparation (04), Effects Rack (07A), Sampler (07B)                                                                        | Stitch PNG and `DESIGN.md`                                                                                                |
| Studio workspaces: Arrangement (08A), Mixer console (08B), Piano Roll (08C), Clip Launcher (08D-A), Step Sequencer (08D-B)                                                                       | Stitch PNG and `DESIGN.md`                                                                                                |
| Dense library management (02, the “Manage” view), Bridge reconciliation/resolver (03), Audio device matrix (05)                                                                                  | Stitch PNG for content and density, hosted inside the Mochy-led shell                                                     |
| Appearance customisation (06)                                                                                                                                                                    | Structure and preview behaviour: Mochy. Controls and semantics: Stitch. Deck A/B identity roles remain fixed (see §35.7). |
| Brand: name, logo, palette semantics, typography roles, iconography, copy                                                                                                                        | SAYT                                                                                                                      |

6. The product vision and milestones.
7. Exported HTML, current implementation, generated prototypes and agent assumptions.

If two authoritative sources conflict, do not silently choose whichever is easiest to code. Record the conflict and resolve it using the current mandate and accepted product/technical constraints. Routine navigation, visual and accessibility implementation choices inside the approved direction are delegated. Seek founder direction only when a change materially alters accepted product scope or meaning, deck identity, data ownership, licensing, privacy, provider rights, persistence contracts, safety or audio behaviour.

### 2.2 Supplied Stitch archive — exact inventory

The owner supplied:

`stitch_sayt_dj_audio_studio.zip`

Archive SHA-256:

`e97f43e20ede4bc3993cfb8e4177bb53c3af6296c58aee11e0e1daa347a4b2f1`

The inspected archive contains 43 ZIP entries and 13 screen folders, each with `screen.png` and `code.html`, plus a shared design specification and an interactive-prototype specification. The 13 screen images are mostly 1600 × 1280, with the device, appearance and studio arrangement references using their own portrait/tall proportions; the step sequencer is a tall 646 × 1600 image. Preserve original image dimensions and visual proportions when using them as references.

The screen inventory is:

| ID    | Screen folder                             | Product screen                     |
| ----- | ----------------------------------------- | ---------------------------------- |
| 01    | `sayt_dj_live_performance_workspace`      | SAYT DJ Live Performance Workspace |
| 02    | `sayt_music_library_manager`              | Music Library Manager              |
| 03    | `sayt_playlist_collection_bridge`         | Playlist & Collection Bridge       |
| 04    | `sayt_track_preparation_analysis`         | Track Preparation & Analysis       |
| 05    | `sayt_audio_device_settings`              | Audio & Device Settings            |
| 06    | `sayt_appearance_customisation`           | Appearance & Customisation         |
| 07A   | `sayt_performance_effects_rack`           | Performance Effects Rack           |
| 07B   | `sayt_sampler_remix_performance`          | Sampler & Remix Performance        |
| 08A   | `sayt_studio_arrangement_daw_workspace`   | Studio Arrangement / DAW Workspace |
| 08B   | `sayt_studio_professional_mixing_console` | Studio Professional Mixing Console |
| 08C   | `sayt_studio_piano_roll_midi_editor`      | Studio Piano Roll & MIDI Editor    |
| 08D-A | `sayt_studio_clip_launcher`               | Studio Clip Launcher               |
| 08D-B | `sayt_studio_step_sequencer`              | Studio Step Sequencer              |

The archive also contains:

- `sayt_audio_performance_engine/DESIGN.md` — visual tokens, typographic scale, palette, dimensions, elevation, components and interaction design principles.
- `sayt_interactive_prototype_specification.md` — workspace navigation graph, example actions, simulation behaviour and proposed native backend contracts.

**Preserve the archive unmodified.** Store it in a versioned project reference location. If the repository already contains a prior Stitch archive, compare SHA-256 values and contents first. Do not overwrite an earlier version. Use a distinct version/date directory for this archive if it differs. Record the archive checksum, extracted inventory and extraction validation in a README.

### 2.3 This is not the final Stitch design

The owner explicitly states that this is only a partial design package and that additional Stitch design work is still forthcoming.

Therefore:

- Implement all 13 supplied screen references; do not omit any supplied screen simply because a current milestone has not reached it.
- Treat the supplied PNGs and `DESIGN.md` as the current visual specification for those screens, subject to explicit future owner revisions.
- Treat the `code.html` exports as design/prototype references, not production components or trustworthy backend logic.
- Do not copy fake data, simulated meters, hardcoded BPM/key/track details or prototype-only success states into production.
- Keep navigation and component architecture extensible for new screens and revised exports.
- Onboarding Screen 09 is not present in this archive. It is not a Stitch-approved composition; create an original flow from accepted product requirements and the autonomous design direction, then record its evidence and final founder acceptance.
- When the owner provides a later Stitch archive, preserve it as a new version, compare changes screen-by-screen, update the design map and implement approved deltas without losing already-working features.

### 2.4 What the archive contains and does not contain

The supplied HTML exports refer to Google Fonts and Material Symbols using remote font URLs. The archive does not contain local font files. The inspected HTML exports do not provide a complete production interaction system or a reusable explicit `@keyframes` animation specification. The design document does describe motion expectations such as high-frame-rate waveform presentation and short pad-hit decay.

Consequently:

- Do not make the shipped desktop application depend on Google Fonts or any remote service being available at runtime.
- Obtain and bundle fonts/icons only from sources whose licences permit the intended distribution; record the licences in the asset register. If local font assets cannot be lawfully bundled, use an explicitly documented close fallback and ask the owner before claiming exact typography parity.
- Recreate the visual typography and icon treatment in the real application.
- Implement real interaction states and motion from the design requirements below; do not treat the static HTML export as a complete motion implementation.
- Do not download or copy random font files from unverified sources.

---

## 3. Product Definition and Non-Negotiable Principles

### 3.1 Product identity

SAYT is an independent, original music creation and performance application. It is not a Mixxx fork, rebrand or reskin. Use the supplied Stitch work as SAYT's own approved visual language. Do not copy other products' proprietary branding, assets, layouts or code.

### 3.2 Local-first and user control

- Core local DJ and music-production workflows must work without mandatory account creation, subscription or streaming-service sign-in.
- Users control their local music files, library metadata, projects and exports.
- Local imports must be reversible where practical; never silently move, delete, overwrite or alter a source audio file.
- Network capabilities are opt-in and disclosed. The app must explain what data leaves the machine and why.
- Online provider support must never become a hidden requirement for the core local workflow.

### 3.3 No fake functionality

The following are prohibited in production:

- Fake/demo/hardcoded tracks, artwork, artists, BPM, musical keys, waveforms, meters, latency, CPU load, device names, plugin lists, library counts or analysis results.
- Buttons that only animate, toggle local React state or show a toast without performing the advertised operation.
- A playhead that advances independently of the engine's real playback state.
- A VU meter that animates without actual audio telemetry.
- A fake “connected”, “synced”, “matched”, “saved”, “exported”, “recording” or “applied” status before the relevant operation succeeds.
- Simulated success for unavailable devices, plugins, APIs, provider accounts or file operations.
- Prototype fixture data or seed data accidentally shipped as a real user library.

Allowed exceptions:

- Automated tests may use generated fixtures, deterministic fakes and mocks, but they must be isolated from production runtime and clearly labelled in tests.
- A deliberate demo/tutorial mode may show simulated behaviour only when the user explicitly enters it and every simulation is visibly labelled as simulated. It must never be confused with production device/audio state.
- Constants for design tokens, DSP bounds, protocol identifiers and default settings are legitimate; user-facing content must still come from actual user data or real services.

Every visible control must do one of three things:

1. Perform its real advertised action and show the authoritative result.
2. Be disabled with a clear, accurate reason and a route to the prerequisite where possible.
3. Be removed until it can be implemented.

Do not leave decorative controls that look interactive but do nothing.

### 3.4 Real-time audio safety

Preserve and strengthen the current audio-engine safety contract:

- Audio callback must not allocate or free memory, lock a mutex, perform disk/network I/O, log, call UI code, or cross Tauri/WebView IPC.
- Decode files, build waveform caches, calculate filter coefficients and perform expensive analysis outside the audio callback.
- Use bounded queues and explicit backpressure. Queue-full conditions must return a real error, never false success.
- Replaced tracks and other large resources must be retired and destroyed off the callback thread through bounded mechanisms.
- Track generation IDs must prevent stale telemetry from a replaced track being displayed as current.
- No raw PCM/sample buffers may travel through ordinary Tauri IPC.
- No unsafe `Send`/`Sync` implementation may be added merely to satisfy Tauri state management. Preserve the CoreAudio non-`Send` stream ownership boundary.
- Keep audio state, DSP and callback code independently testable.
- Any new DSP, sample scheduling, recording or plugin work must be assessed for bounded callback cost, worst-case execution, memory use and failure behaviour before it is exposed in UI.

### 3.5 Legal and provider boundaries

- Reading provider metadata, importing a playlist, receiving a stream, locally caching an audio file, mixing/performing it, recording a mix and exporting a recording are separate permissions.
- Use official/publicly authorised APIs, SDKs and documented access methods only.
- No private API scraping, credential/session theft, DRM bypass, protected-stream extraction or circumvention of access controls.
- Do not persist provider credentials in plaintext. Use OS-appropriate secure storage and least-privilege scopes.
- Clearly display what the user's account/API permission authorises.
- If a provider does not permit a requested operation, implement a compliant metadata-only/link-out workflow or mark the feature unsupported. Do not work around the restriction.

### 3.6 Licensing and intellectual property

- The SAYT project licence is still an explicit owner decision. Do not add a root `LICENSE`, SPDX project grant or claim that the repository is open-source licensed until the owner chooses.
- Keep dependency, font, icon, plugin SDK, sample-content, codec and other asset licences inventoried.
- Do not silently broaden `cargo-deny` or package-manager allowlists.
- The previously identified BlueOak-1.0.0 package licence strings require owner review; do not claim legal approval or infer licence compatibility.
- Never include copyrighted demo tracks, commercial samples, artwork or presets without documented rights.

---

## 4. Current Repository Baseline — Revalidate Before Acting

This is the latest known state checked on 26 November 2026. Recheck it before any action.

### 4.1 Repository and stack

- Repository: `Joshanihub/SAYT`
- `main` at the last inspection: `1d0323799d0a833a40b20cd58b1c79e43a11044b`
- Frontend: React + TypeScript + Vite
- Desktop shell: Tauri 2
- Core audio implementation: Rust + CPAL
- Rust workspace currently includes `sayt-contract`, `sayt-engine`, `sayt-dsp`, `sayt-decode`, `sayt-render` and `sayt-library`, plus the Tauri desktop app.
- Node pin: `24.22.3`
- pnpm pin: `12.23.0`
- Rust toolchain: stable via `rust-toolchain.toml`

Do not change the accepted Rust engine direction without a new owner-approved ADR. Do not replace the current Tauri architecture just for convenience.

### 4.2 Live branch and PR snapshot — 26 November 2026

The following was checked against GitHub immediately before this revision. Recheck before every subsequent action because branch heads and workflow states can change.

**`main` — production baseline**

- SHA: `1d0323799d0a833a40b20cd58b1c79e43a11044b`.
- No M1 feature PR has been merged into `main` at this snapshot.

**PR #1 — Codex desktop/UI and M1 integration**

- Branch: `feat/stitch-m1-dj-workspace`.
- Head: `1c84ad1dfe1aa5c224947886ace1473bb07e9124` (`1c84ad1`).
- State: open, unmerged, non-draft; GitHub reports mergeable.
- PR: https://github.com/Joshanihub/SAYT/pull/1
- Exact-head PR workflow: https://github.com/Joshanihub/SAYT/actions/runs/45712223340
- Exact-head push workflow: https://github.com/Joshanihub/SAYT/actions/runs/45712206440
- Both exact-head runs completed successfully on Windows, macOS and Ubuntu. The report says all repository gates passed: formatting, lint, frontend typecheck/build, Rust tests, dependency policy/advisory checks, npm audit and licence inventory.

Reported implementation includes the versioned Stitch archive, shared shell, DJ workspace, two decks, mixer controls, limited output settings, a truthful Library empty state, and a bounded request/reply audio-service actor. Local checks reported passing include Rust format/check/Clippy/tests (16 total: 15 engine tests and one actor test) and frontend format/lint/typecheck/tests (20 tests)/build under Node `24.22.3` and pnpm `12.23.0`.

**PR #2 — historical Gemini/Antigravity audio-validation contribution; now to be consolidated by Codex**

- Branch: `feat/m1-audio-validation-kit`.
- Latest head observed: `57bbe6234842a4cd9f3ff05de8049301055cacbe` (`57bbe62`).
- State: open, unmerged, draft; GitHub reports mergeable.
- PR: https://github.com/Joshanihub/SAYT/pull/2
- Latest PR workflow: https://github.com/Joshanihub/SAYT/actions/runs/45717553741
- Latest push workflow: https://github.com/Joshanihub/SAYT/actions/runs/45717548048
- Both latest runs were **in progress** at the time of this snapshot. All three OS jobs had passed Node setup, pnpm installation, frontend dependency installation and exact Rust toolchain setup. Ubuntu had also passed Linux desktop prerequisites. Jobs were at `Install pinned Rust audit tools`; formatting, lint, builds, tests and audit gates had not yet completed in these runs.
- The branch includes the fixture generator, verifier, path-confinement regression tests, optimised frequency tests, physical-device guide, result template, and CI follow-up edits.
- Previous agent-reported local evidence: 49 Python tests with one skipped on Windows because symlink creation requires elevated privileges; seven fixtures generated; 77 verifier checks passed. Treat these as reported evidence only and reproduce them at the current branch head or after Codex integration.
- CI follow-up history reported by the agent: `c53980c` removed premature `cache: pnpm`; `fe5e221` formatted three Markdown files after Prettier failures; `57bbe62` added `libasound2-dev` after Ubuntu `alsa-sys` failed to find `alsa.pc`.

**Ownership decision:** PR #2 is no longer a second active implementation workstream. Codex must audit its source, integrate the accepted `tools/audio-validation/` and `docs/audio-validation/` files into the canonical `C:\Dev\SAYT` worktree, and use the already-proven CI configuration from PR #1 as the baseline. Do not copy PR #2's `.github/workflows/ci.yml` over the Codex workflow wholesale; inspect and selectively reconcile any necessary differences. Keep PR #2 open until the owner reviews the consolidated result; do not merge or close it automatically.

### 4.2.1 Codex desktop runtime verification — partial, 26 November 2026

Codex performed a runtime verification pass on a clean checkout of `feat/stitch-m1-dj-workspace` at `1c84ad1`. It read `AGENTS.md`, M1 requirements/report/architecture and the Rust-engine ADR. No source change was made because no source defect was reproduced; the checkout remained clean at the same SHA.

| Area                          | Reported status   | Exact evidence / limitation                                                                                                                                                                   |
| ----------------------------- | ----------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Tauri desktop launch          | PASS              | `corepack pnpm desktop dev` built and launched without a crash. DJ workspace rendered in a maximized window at 1920 × 1032. A nonfatal Cargo bin/lib PDB filename-collision warning appeared. |
| Engine snapshot               | PASS              | Live app displayed “Engine snapshot connected” with two empty decks.                                                                                                                          |
| Native file picker            | BLOCKED           | No successful picker result observed. Fixture directory `%TEMP%\SAYT-Audio-Fixtures` was absent; UI helper also detected concurrent user input and blocked further interaction.               |
| Deck A / Deck B load          | BLOCKED           | `deck_a_440hz.wav` and `deck_b_880hz.wav` were unavailable, so neither load was verified.                                                                                                     |
| Tauri IPC command integration | BLOCKED           | Source wiring exists, but commands were not exercised through live Tauri IPC. Frontend component tests mock `invoke`.                                                                         |
| Independent transport         | BLOCKED           | No tracks were loaded; transport was not exercised in the live app.                                                                                                                           |
| Mixer controls                | BLOCKED           | Gain, EQ, master and crossfader were not exercised through the live app.                                                                                                                      |
| Output device                 | PARTIAL / BLOCKED | System-default output label was visible; the concrete enumerated device and device switching were not confirmed.                                                                              |
| Responsive layouts            | BLOCKED           | One 1920 × 1032 maximized view looked unclipped. Exact 1920 × 1080, 1440 × 900 and 1280 × 800 views were not inspected.                                                                       |
| Automated checks              | PASS              | Rust format/check/Clippy and 16 Rust tests passed. Pinned Node `24.22.3`/pnpm `12.23.0` install, frontend format, lint, typecheck, 20 tests and build passed.                                 |
| Physical audible output       | NOT RUN           | No claim of real audible playback.                                                                                                                                                            |
| Device recovery               | NOT RUN           | No disconnect/recovery scenario exercised.                                                                                                                                                    |
| Shutdown during playback      | NOT RUN           | No loaded/playing track existed. Dev session was stopped with Ctrl+C after inspection.                                                                                                        |

**Next runtime attempt:** Codex must create the fixtures using the reviewed audio-validation toolkit after integrating it into the canonical checkout, then repeat native picker and Tauri IPC testing while the desktop window is not being concurrently manipulated by the owner or another tool. The owner must participate in physical listening/device tests; automation or a screenshot cannot substitute for that evidence.

### 4.2.2 Consolidated Codex-only operating state

- Codex owns all future SAYT implementation, integration, tests, project documentation and PR updates.
- The historical Gemini/Antigravity contribution must not be discarded; its useful, reviewed files should be consolidated into Codex's canonical checkout.
- Do not ask Gemini/Antigravity to keep fixing PR #2, create new branches, or implement separate features. Codex should finish the remaining work itself.
- PR #1 is the current desktop/UI base with green three-platform CI, but its live native picker, real Tauri IPC commands and physical audio behaviours remain incompletely verified.
- PR #2's newest CI was running at the point checked; do not describe the new CI state as passed until all jobs finish successfully on `57bbe62` or a later exact head.
- `main` remains the untouched production baseline; both PRs remain unmerged.

### 4.3 Known M1 limitations

- M1 physical audible output has not been verified in the latest implementation pass.
- Native picker has not yet been exercised in that implementation pass.
- Real Tauri command/IPC end-to-end remains unproven by component tests.
- Independent deck audio, EQ, crossfader, actual output, device disconnect/recovery, latency/dropouts and clean shutdown need physical-device evidence.
- M1 has only one master output bus; headphone cue and multi-output routing are not yet implemented.
- Output-device selection uses CPAL stable IDs so a refreshed device-list order cannot redirect a selection; physical device and reconnection behavior remain unverified.
- Device hot-plug recovery and callback load/xrun telemetry are not yet implemented.
- The persistent local music library is not implemented.
- The owner has not selected a project licence.

Never repeat a historical baseline smoke test as evidence from a later build. Link each evidence record to the exact commit and environment it verified.

---

## 5. Required Visual System for Specialist Workspaces — Implement the Stitch Reference Faithfully

This section governs surfaces assigned to Stitch in §2.1. The global shell, Library browsing, Settings and related surfaces are governed by §35 and the Mochy direction document.

The screen references are dense, hardware-inspired dark workspaces. Do not simplify them into generic dashboard cards or a standard admin panel. Preserve the visual hierarchy, density, chassis language, controls and layout proportions visible in the screenshots.

### 5.1 Colour system

Core surfaces and deck signals in the supplied `DESIGN.md`:

| Token                | Reference value | Role                                                        |
| -------------------- | --------------- | ----------------------------------------------------------- |
| Canvas               | `#08090B`       | Window frame, outer margins, deep background                |
| Primary surface      | `#111318`       | Rack body, main panels, deck chassis                        |
| Secondary surface    | `#191D23`       | Channel strips, browser panels, waveform beds               |
| Elevated surface     | `#242830`       | Knobs, active bays, popovers, hover wells                   |
| Primary text         | `#F5F6F2`       | Essential labels and values                                 |
| Secondary text       | `#A7ADB5`       | Metadata and supporting labels                              |
| Muted text           | `#747C86`       | Inactive and low-priority information                       |
| Deck A / Signal Lime | `#C7F36B`       | Deck A, primary transport, active cue/loop states           |
| Deck B / Ice Cyan    | `#38BDF8`       | Deck B, secondary stream, modulation/high frequency accents |
| Hot coral            | `#F43F5E`       | Hot cues, clipping and critical states                      |
| Warning amber        | `#FB923C`       | Cue and warning states                                      |

The archive also lists surface tones such as `#0C0E13`, `#1A1B21`, `#1E2025`, `#282A2F`, `#33353A`, and a lime container `#C6F26A` with surface tint `#ABD551`. Use semantic aliases where these tones are visually needed.

**Token reconciliation requirement:** earlier SAYT context used `#EF4444` and `#F59E0B` for coral/amber while this Stitch `DESIGN.md` uses `#F43F5E` and `#FB923C`. Inspect current CSS and all approved references, then record one canonical semantic mapping in `docs/DESIGN_SYSTEM.md`. Do not introduce competing near-identical values ad hoc. If the difference has meaningful brand implications, ask the owner to confirm. Do not change the deck A/B colours.

### 5.2 Typography

Implement the following roles as close to the archive as legally possible:

- **Space Grotesk** — workspace/section titles, track titles, hardware labels.
- **Inter** — body copy, navigation, metadata, compact table rows.
- **JetBrains Mono** — BPM, timecode, dBFS, musical pitch, counters and all dynamic telemetry; use tabular figures and stable numeral widths.
- **Material Symbols Outlined** — reference icon language. Use a consistent locally available/licensed icon source if Material Symbols cannot be distributed locally.

Reference styles:

| Style          | Font           |  Size | Weight | Line height | Letter spacing |
| -------------- | -------------- | ----: | -----: | ----------: | -------------: |
| headline-xl    | Space Grotesk  | 28 px |    700 |       34 px |        -0.02em |
| headline-lg    | Space Grotesk  | 22 px |    600 |       28 px |        -0.01em |
| headline-md    | Space Grotesk  | 16 px |    600 |       22 px |         normal |
| body-lg        | Inter          | 14 px |    400 |       20 px |         normal |
| body-md        | Inter          | 12 px |    400 |       16 px |         normal |
| body-sm        | Inter          | 11 px |    400 |       14 px |         normal |
| telemetry-lg   | JetBrains Mono | 20 px |    700 |       24 px |        -0.03em |
| telemetry-md   | JetBrains Mono | 13 px |    600 |       16 px |        -0.01em |
| telemetry-sm   | JetBrains Mono | 10 px |    500 |       12 px |         0.02em |
| hardware label | Space Grotesk  |  9 px |    700 |       10 px |         0.08em |

Provide reliable font fallbacks, correct weights, font-display behaviour and no layout shift. Keep dynamic telemetry monospaced and tabular.

### 5.3 Layout, spacing and density

- Desktop-first baseline: 1440 × 900.
- 4 px base spacing grid.
- Compact gutters and margins as defined in `DESIGN.md`.
- Global top transport/navigation chrome: approximately 48 px.
- Waveform HUD: approximately 180–240 px depending on workspace.
- Performance bay: symmetric deck arrangement with mixer centrally aligned where the screen calls for it.
- Lower browser/crate/FX region: approximately 300 px default where appropriate; collapsible when the design allows.
- Below 1280 px: collapse rotary EQ columns into compact horizontal micro-sliders where specified.
- Below 1024 px: convert the crate/browser area into a drawer/overlay where needed to preserve deck waveform space.
- Provide functional compact layouts, not merely CSS breakpoints. No clipped controls, broken tables, or inaccessible drawers.
- Support resize, DPI scaling, keyboard use and appropriate scroll containers.

### 5.4 Chassis, shapes and elevation

Use the reference's machined hardware language for hardware controls and specialist surfaces:

- Standard specialist modules: compact radius of approximately 4 px.
- Small control surfaces: 2–6 px radii as appropriate.
- Performance pads: 4 px chamfered corners and inset perimeter.
- Rotary knobs: circular, with a 270-degree indicator arc, high-contrast pointer, centre detent and numerical readout.
- Faders: 6 px recessed track and tactile cap approximately 20 × 12 px.
- Distinct recessed/elevated surfaces, fine hairline borders and inset shadows.
- Avoid excessive rounded cards, oversized soft shadows and consumer dashboard styling on specialist surfaces. Media tiles and global-shell surfaces may use larger radii defined in the approved `docs/DESIGN_SYSTEM.md`; there is no single global radius.
- Active cue/sync/loop indicators use a restrained directional glow; inactive states remain readable.

Elevation references:

1. Recessed tracks: canvas background and deep inset shadow.
2. Main channel surfaces: primary surface and subtle 1 px border.
3. Active modules: secondary surface, visible edge and subtle top highlight.
4. Tooltips/popovers: elevated surface, blur only where supported, strong border and shadow.
5. Glows: signal-colour highlights around active elements, not permanent decorative haze.

### 5.5 Animation and motion

Motion is part of the product finish, but it must always represent real state.

Implement:

- Smooth transport state transitions and active-state feedback.
- Tactile rotary/fader interaction with immediate numeric readout.
- Responsive hover, pressed, focus, selected, disabled, loading, success and error states.
- Waveform scrolling and playhead presentation at a smooth target of 60 fps where hardware allows, based on authoritative engine position and waveform data.
- Actual audio-driven master/channel meter movement with sensible attack/release smoothing; never generate random meter values.
- Hot cue and performance-pad feedback with the documented short visual hit/decay behaviour (approximately 50 ms where appropriate), while the actual audio trigger is handled safely by the engine.
- Panel, drawer, modal and tab transitions that do not block interaction or hide state changes.
- Beat/phase indicators that are synchronised to the real transport clock and actual detected/edited beatgrid.

Motion rules:

- Use CSS transforms/opacity or a suitably efficient canvas/WebGL implementation for high-frequency rendering.
- Do not update the whole React tree at 60 fps. Isolate high-frequency visual layers and use bounded telemetry snapshots or a deliberately designed read-only display path.
- Do not use UI animation frames as the source of audio timing.
- Smooth/interpolate between authoritative engine snapshots only for presentation. Reconcile to authoritative positions after pause, seek, load, drop-out or generation changes.
- Respect `prefers-reduced-motion`, provide a reduced-motion setting and avoid flashing patterns that create accessibility risks.
- Use motion tokens and document durations/easing. Keep fader/mixer controls responsive; no long easing that makes a value lag behind the user's hand.
- Profile waveform, spectrum and meters on actual target hardware before adding expensive rendering effects.

Global-shell motion tokens (durations and easing) are defined only after profiling on target hardware and must honour reduced motion.

### 5.6 Accessibility and usability

- Target WCAG 2.2 AA for all text, controls, focus indicators and contrast wherever applicable.
- Full keyboard navigation and visible focus states.
- Accessible names/roles/value announcements for knobs, faders, transport, pads, tables and custom canvases.
- Keyboard alternatives for drag-only operations.
- High-contrast states that preserve deck colour identity without relying on colour alone.
- Tooltips must not be the only source of essential instructions.
- Respect reduced motion, high contrast and OS accessibility preferences.
- Do not shrink hit targets to match dense hardware visuals at the expense of usable access.

---

## 6. Complete Screen-by-Screen Functional Specification

Every screen below must be visually reproduced from its corresponding `screen.png`, using the design tokens and layout rules above, and implemented with working domain behaviour. These are real application workspaces, not a click-through mockup.

### 6.1 Screen 01 — SAYT DJ Live Performance Workspace

**Purpose:** Core live DJ workspace for loading, cueing, playing and mixing local tracks.

Required UI and behaviour:

- Persistent app chrome with workspace navigation, engine status, device state and relevant global actions.
- Two genuinely independent decks: Deck A and Deck B. Each has its own loaded file, metadata, waveform, position, transport, gain, EQ and performance state.
- Load through the native file picker. Support only the formats explicitly implemented and advertised by the decoder; show accurate unsupported/corrupt-file errors.
- Real waveform overview and scrolling waveform based on decoded audio samples/peak data, not an illustration or pre-filled waveform.
- Actual playback position, duration, sample rate, channel count, bit depth and loaded track identity.
- Real play, pause, stop, seek, cue, sync (only when meaningful), key-lock/time-stretch, pitch/tempo controls and tap tempo where implemented.
- Actual beatgrid and phase data. Do not show a BPM or musical key unless analysis or the user has provided a real value, with source/confidence recorded.
- Hot cue banks (reference shows 8 slots), assignment, recall, clear and edit. Persist cue positions against a stable track identity and handle file relinking.
- Loop controls with defined loop sizes, in/out, activate/deactivate, reloop and quantisation; enforce valid bounds.
- Beatjump and roll controls with genuinely implemented timing and safe bounded scheduling.
- Independent per-deck low/mid/high EQ and gain, routed into the actual audio engine.
- Real crossfader with endpoint routing and the approved curve. The shared design system describes cut/smooth/sharp curve choices; implement curve selection only when the engine actually supports it.
- Master output level and actual signal meter. Do not display CPU/latency/limiter values unless telemetry exists.
- Cue/PFL controls only when an actual cue bus/output route is implemented. Otherwise disable them with an explicit explanation rather than pretending a headphone mix exists.
- Quick crate with actual loaded/local library entries; no synthetic songs.
- Keyboard shortcuts and accessible controls for essential transport functions.
- Clear busy/error/retry states for file load, decode, device and command failures.

Acceptance:

- Load two different user-selected audio files.
- Hear both simultaneously on real output hardware.
- Prove independent transport and seek.
- Prove gain, EQ and crossfader by signal output/listening or recorded loopback evidence.
- Verify stop, cue, loops, sync and pitch controls individually before enabling them.
- Record platform/device, sample format and test result.

### 6.2 Screen 02 — Music Library Manager

**Purpose:** Real local collection management and fast track selection.

Required UI and behaviour:

- Sidebar collection tree and library navigation that reflect persisted local records.
- Import/add folders using safe native folder/file selection. Support explicit library scan, rescan and cancellation.
- Real metadata extraction from supported files: title, artist, album, duration, sample rate, channels, bitrate/encoding when available, date, artwork when available and source file path.
- Real empty, scanning, loading, indexed, missing-file, unsupported-file, failed and permission-denied states.
- Search, sort, filters, multi-select, collection/crate assignment, favourites/ratings and recently-added views where supported by real persisted data.
- Smart filters/collections evaluate genuine metadata; do not show pre-filled counts or fabricated filters/results.
- Track inspector with real artwork/metadata and a valid fallback when metadata/artwork does not exist.
- Load selected real track into Deck A or B with a clear result and protection against stale selection.
- Analyze selected tracks only when the analysis engine is implemented; show actual progress and completion status.
- Relink missing source files through safe native selection; never infer an arbitrary file location or silently change a source reference.
- Export/write metadata only where the file format and user permission allow; provide backups or undo where file metadata may change.
- Crate/playlist create, rename, duplicate, reorder, delete and membership changes with persistence and confirmation for destructive operations.
- Library indexing must not block the audio callback or UI thread.

Acceptance:

- Import a real user folder, restart SAYT and confirm persisted tracks/collections.
- Search, sort, filter, inspect and load actual tracks.
- Test missing/renamed/deleted files, unsupported types, permission errors and interrupted scans.
- Ensure rescan is idempotent and does not duplicate records.

### 6.3 Screen 03 — Playlist & Collection Bridge

**Purpose:** Lawful interoperability between SAYT's local library and supported external collection/playlist sources.

Required UI and behaviour:

- Source/provider connection and permissions state, with clear scopes and revoke/disconnect paths.
- Local rescan, metadata comparison and fingerprint configuration where lawful and useful.
- Real track matching using stable metadata such as ISRC where available, duration, title/artist normalisation and approved fingerprinting algorithms.
- Candidate list with confidence and reasons. Do not claim a 100% match unless the match criteria actually justify it.
- Manual match resolver showing genuine local candidates and provider metadata.
- Confirm match, choose alternative, skip, ignore, retry and conflict-resolution actions.
- Real progress, partial completion, cancellation, rate-limit and provider-error states.
- Import/export crate/playlist operations only for provider actions authorised by its official API and user-granted scopes.
- Preserve local identity and data when provider IDs change or a provider disconnects.
- Export a real report of skipped, matched, unmatched and conflicting entries.
- Never download/unwrap protected streaming audio, extract private stream URLs, bypass DRM or promise local playback rights from metadata access alone.

Acceptance:

- Complete at least one real authorised provider flow end to end before marking that provider supported.
- Test revoked access, expired credentials, duplicate candidates, no match, ambiguous match, partial import, rate limits and retry.
- Preserve a clean local-only workflow when no provider is connected.

### 6.4 Screen 04 — Track Preparation & Analysis

**Purpose:** Real analysis and editable DJ preparation data.

Required UI and behaviour:

- Track navigation, previous/next within the actual current collection and clear unsaved-change warnings.
- Real waveform/overview with frequency-band colouring derived from source samples or analysis output.
- BPM estimation with algorithm details/confidence, editable manual tap/calibration, half/double-time tools and history/undo.
- Beatgrid placement and calibration, downbeat assignment, reset, ±1 ms precision adjustment, zoom and bar/beat alignment.
- Quantisation controls at only supported divisions.
- Real phrase/structure detection with confidence or a user-editable manual phrase map; never hardcode 32-bar labels into every track.
- Add, reorder, edit and remove phrase markers; auto-calculate only when a real algorithm runs and expose its limitations.
- Cue capture, edit, delete and stable persistence; loop in/out editing and quantised loop lengths.
- Save calibration and preparation data with migration/version control.
- Re-analysis should preserve user edits or explain conflicts; never silently overwrite manual cues/grid adjustments.

Acceptance:

- Analyse different real tracks with varied genres and tempos.
- Verify BPM/beatgrid accuracy against measurable references; record confidence and known error bounds.
- Test edit/undo/save/reopen, file relinking and analysis cancellation.

### 6.5 Screen 05 — Audio & Device Settings

**Purpose:** Honest, reliable device and engine configuration.

Required UI and behaviour:

- Actual audio backend/driver identification when available.
- Real input and output device enumeration, selection and current status.
- Query real device-supported sample rates, channel counts, formats and buffer options before displaying them.
- Sample-rate choices shown in the Stitch reference (44.1, 48, 88.2, 96, 192 kHz) only where the device/backend supports them.
- Buffer-size/latency choices (32, 64, 128, 256, 512 samples) only when genuinely supported and measured/derived correctly. Do not imply theoretical buffer duration is measured hardware latency.
- Actual output channel mapping. Expose multichannel routing only when the device and engine can open/use those channels.
- Input routing/preamp/DVS controls only when actual input processing is supported and tested.
- Actual 1 kHz sound test through the selected device with a safe volume default and explicit start/stop control. It must produce a real signal, not animate meters.
- Buffer diagnostics must gather real telemetry and display methodology; do not fabricate a pass result.
- Engine guard/priority/reset defaults with precise description of platform permissions and effects.
- Applying settings must be transactional: validate, attempt reconfiguration, confirm success, and preserve/restore the previous working configuration when possible.
- Device disappearance, reappearance, switching failure, permission errors and restart-required states must be explicit.
- Real device refresh and retry.

Acceptance:

- Verify device list and output on Windows, macOS and Linux.
- Test unsupported settings and failed switches.
- Disconnect/reconnect devices where safe, with evidence that the application does not crash or falsely report recovery.
- Do not claim ASIO, CoreAudio exclusive mode, ALSA, JACK or other backend-specific capabilities unless implemented and independently tested.

### 6.6 Screen 06 — Appearance & Customisation

**Purpose:** Real persisted user appearance and ergonomic preferences.

Required UI and behaviour:

- Theme archetypes such as standard dark, OLED black and adaptive modes where designed and supported.
- Accent presets shown in the screen (Signal Lime, Acid Gold, Electric Violet, Cyber Neon) with validated custom colour support where approved.
- Typography choices using the legally bundled font families available to the app.
- Density presets (compact, balanced, expanded), corner radius, blur/elevation settings and waveform style preferences.
- Display preferences such as illuminated flags/minimal ticks and any approved art-sync options.
- Live preview that uses the real design components and accurately reflects settings without corrupting user state.
- Contrast measurement/validation and minimum accessible combinations. Warn/reject inaccessible combinations rather than presenting an unreadable theme as valid.
- Reset to defaults with confirmation and persistent save.
- Export/import `.sayttheme` as a versioned, validated, safe file format; reject unsupported fields and malicious content.
- Theme migration across releases and fallback to a safe default if a saved theme is invalid.

Acceptance:

- Change settings, navigate away, restart and confirm persistence.
- Export/import across profiles; test malformed/old theme files.
- Check contrast, keyboard operation and reduced-motion behaviour.

### 6.7 Screen 07A — Performance Effects Rack

**Purpose:** Real-time DSP effects and routable performance processing.

Required UI and behaviour:

- Effect routing tabs/targets: Deck A insert, Deck B insert, Master Bus and Aux/Sampler only when real buses exist.
- Quantised time/beat divisions and tempo-synchronised effects.
- Effect modules represented in the supplied reference: dynamic dub echo, ping-pong stereo, tape character/hiss, freeze buffer, reverb/shimmer, tail kill, tape/sweep filter, character/saturation modes, true bypass, limiter safety cap, beat glitch/stutter/roll, reverse trigger, slip-preserved operation and pitch randomisation where approved.
- Real effect enable/bypass, parameter changes, presets, save/recall and reset.
- Proper parameter ranges, units, stable smoothing/dezippering and automation-safe updates.
- Preset browser with installed/available effects drawn from actual installed modules only.
- Plugin scan and format support only after a secure real plugin host exists. The reference mentions VST3/AU scanning; do not display plugins or scan paths that the app cannot safely load.
- Effect state must survive device changes or restore safely without callback disruption.
- CPU cost, clipping, latency and overload telemetry must be real.

Acceptance:

- Unit/frequency-response tests per DSP module.
- Real audio loopback/physical listening tests for each effect and bypass state.
- Worst-case callback-load and dropout tests with all supported effects active.
- Verify bypass actually restores the dry path and no hidden effect remains active.

### 6.8 Screen 07B — Sampler & Remix Performance

**Purpose:** Multi-pad sampler with predictable scheduling and live control.

Required UI and behaviour:

- 16 genuinely functional pads and banks A–D, with user-imported sample content and persistent bank/pad assignment.
- One-shot, loop and hold/gate playback modes.
- Real trigger/stop, kill-all, cue/PFL only with real cue routing, and documented output routing.
- Quantised triggers at supported divisions (1/16, 1/8, 1/4, 1 bar, etc.) aligned to the actual engine clock.
- Safe sample loading, waveform preview, slicing to pads, trim, reverse, normalisation and gain where real DSP functions exist.
- Pad velocity/dynamics if supported by input hardware; otherwise do not invent velocity.
- Save/recall sampler presets and bank layouts with versioned local persistence.
- Live capture only when a real capture/recording input path and rights model exists.
- Resource limits, voice stealing policy, sample memory budgets and deterministic release behaviour.

Acceptance:

- Verify every pad, trigger mode, quantise state, kill-all and preset persistence.
- Test high polyphony, resource exhaustion, malformed samples and stop/shutdown.
- Measure timing/jitter and callback load; do not claim low latency without measurement.

### 6.9 Screen 08A — Studio Arrangement / DAW Workspace

**Purpose:** Multitrack project arrangement and production timeline.

Required UI and behaviour:

- Persistent project create/open/save/Save As/close and recovery from interrupted sessions.
- Real multitrack arrangement timeline, audio/MIDI clips, clip move/trim/split/duplicate/delete, snapping, zoom and horizontal/vertical navigation.
- Real transport play/stop/record only when recording is implemented, tempo/metronome, loop range, punch-in/out and count-in where specified.
- Selection/edit/cut/delete/move tools with clear cursor states.
- Grid snapping: quarter, eighth, sixteenth, triplet and adaptive modes only when actual quantisation rules exist.
- Track controls such as mute, solo, record arm, automation modes (read/touch/write) where supported.
- Audio warp/time-stretch only after selecting and validating a real algorithm; expose quality/latency settings and do not pretend simple resampling is time-stretch.
- Real freeze/commit workflow with reversible source state and file management.
- Real audio export/render with format, sample rate, bit depth, channel, loudness/normalisation and clipping options accurately represented.
- Undo/redo across project edits, autosave, crash recovery and versioned project schema.

Acceptance:

- Create a project, add real tracks/clips, edit, save, close, reopen and recover.
- Export and independently inspect rendered output.
- Verify timing, clip edges, crossfades, warp behaviour and undo/redo.

### 6.10 Screen 08B — Studio Professional Mixing Console

**Purpose:** A genuine multitrack mixer, not a reskin of the two-deck DJ mixer.

Required UI and behaviour:

- Real channel strips with input/output routing, faders, pan/balance as specified, mute, solo, meters and track state.
- I/O, inserts, sends and width controls connected to actual audio graph buses.
- Real EQ with bell/shelf/notch filter types, parameters, bypass and visible response curve derived from active settings.
- Actual bus and send routing, pre/post-fader configuration where supported and feedback-loop prevention.
- Group/bus/return routing, master section and true peak/overload indicators from real signal telemetry.
- Automation lanes and parameter mapping with read/touch/write state where implemented.
- Preset save/load, per-channel state and project persistence.
- CPU/load handling and deterministic graph changes without unsafe callback allocation or locks.

Acceptance:

- Verify routing with controlled signal fixtures and loopback.
- Verify EQ response, sends, mute/solo, mono/dim, bus/master gain and automation playback.
- Test project reopen and missing-route/plugin error recovery.

### 6.11 Screen 08C — Studio Piano Roll & MIDI Editor

**Purpose:** Editing MIDI notes and controller data in time with the actual project clock.

Required UI and behaviour:

- Piano keybed, note grid, selection, draw, move, resize, split, erase and velocity editing.
- Quantise/grid modes including triplet and dotted modes.
- Fold/scale view, ghost notes, legato, quantise alignment and adjustable humanisation with an actual algorithm.
- Velocity lanes and MIDI controller lanes such as pitch bend, modulation wheel (CC 01) and cutoff (CC 74) when those controls are actually supported by a destination instrument/plugin.
- MIDI note and controller editing, copy/paste, multi-select and undo/redo.
- MIDI input/output device selection and status; no fake connected-device state.
- MIDI timing, event scheduling, clock sync and project persistence.
- MIDI import/export with file validation and conflict/error handling.
- Playback must drive an actual instrument/synth/plugin or permitted external MIDI endpoint. Do not render sound from a visual-only note grid.

Acceptance:

- Create and edit notes, save/reopen, export MIDI and independently inspect the file.
- Verify timing and controller events through a real instrument or MIDI endpoint.

### 6.12 Screen 08D-A — Studio Clip Launcher

**Purpose:** Session-based clip and scene triggering with deterministic timing.

Required UI and behaviour:

- Real tracks/columns, clips/cells and scenes.
- Launch scene, stop scene/all clips, stop individual clips and queue/quantise launches.
- Actual clip playback state, playhead and loop state.
- Trigger, gate and toggle launch modes with unambiguous behaviour.
- Track mute/solo/arm states linked to the real mixer and input path.
- Add, rename, reorder, duplicate and delete scenes/clips.
- Edit clip content in the piano roll or audio clip detail view.
- Synchronised transport and project persistence.
- Clip colours may aid recognition but cannot substitute for accessible labels/status.

Acceptance:

- Launch/stop clips at quantised boundaries against actual project clock.
- Verify scene launch, individual clip stop, loop/toggle/gate behaviour, persistence and stop-all safety.

### 6.13 Screen 08D-B — Studio Step Sequencer

**Purpose:** Real step-based pattern creation and MIDI/audio sequencing.

Required UI and behaviour:

- Pattern banks A–D and editable lane/instrument mapping.
- Step on/off, velocity/accent, flam, hit variation, probability or other per-step parameters only where specified and implemented.
- Mute/solo per lane and actual pattern playback.
- Generate fill, randomise, reverse, reset and clear-all with predictable deterministic or user-seeded behaviour and undo.
- Microtiming, swing/groove and quantised scheduling against the project clock.
- Pattern playback cursor that reflects actual scheduler position.
- Export MIDI or audio only through a real renderer/export path.
- Pattern and lane persistence in the project.

Acceptance:

- Verify generated patterns and all edit functions, save/reopen and export.
- Compare scheduled timing against reference ticks/loopback and test jitter under load.

---

## 7. Product Modes Beyond the Current 13 Screens

The following modes are part of the broader product vision even where the current archive does not supply their complete designs.

### 7.1 SAYT DJ

Build on Screen 01 and associated library/preparation/settings/performance screens. Support a scalable deck model rather than hardwiring every domain object to exactly two decks. The initial approved workspace is two-deck. The design system mentions 2- or 4-deck performance configurations; treat a four-deck layout as a planned extension that requires real engine routing and a separately verified design state, not a M1 assumption.

### 7.2 SAYT Bridge

Build on Screen 03. Define each supported provider/source separately, including official API terms, OAuth scopes, metadata permissions, write permissions, rate limits and export restrictions. Use a provider adapter boundary so one unsupported provider cannot break local library functionality.

### 7.3 SAYT Studio

Build Screens 08A–08D-B as a coherent DAW with a shared project model, transport clock, audio graph, MIDI event engine, plugin/instrument interface, persistence, undo/redo and render/export pipeline. Do not build each screen as disconnected UI islands. Their shared state and timing model must be explicit and tested.

### 7.4 SAYT Stage — design and requirements gate

Stage is part of the product direction. Before implementation, produce a founder-reviewable requirements and interaction proposal covering:

- Purpose and target performance context.
- Performance-safe information hierarchy and high-visibility state.
- Supported layouts and display sizes.
- Which DJ/Studio features are presented, simplified or hidden.
- Controller integration and keyboard/foot-switch needs.
- Emergency/stop/safe-state behaviour.
- Session/setlist workflow, if intended.
- Audio routing and monitoring requirements.
- Permissions, offline behaviour and failure recovery.

Do not invent and ship Stage features based only on its name. Keep the mode in the roadmap and prepare the decision package when its dependency milestone is reached.

### 7.5 SAYT Connect — design and requirements gate

Connect is part of the product direction. Before implementation, prepare an owner-reviewable requirements package clarifying whether it is for device connectivity, collaboration, network audio, integrations, session sharing or another purpose. Do not assume which meaning is correct.

The package must define:

- Connection types and supported devices/services.
- Local network versus internet behaviour.
- Pairing/authentication and trust model.
- Permissions and data exchanged.
- Offline/local-first fallback.
- Security, encryption and revoke/disconnect behaviour.
- Latency, clock-sync and audio transport requirements if network audio is intended.
- Failure, retry and recovery behaviour.

Do not invent unsupported Connect capabilities. Under the autonomous mandate, define the safe Stage/Connect scope from accepted product direction, document its contracts and failure behaviour, and implement supported local capabilities. Keep external provider/network rights, personal data, licensing and material scope decisions behind their existing founder/legal gates.

### 7.6 Plugin ecosystem

The Stitch Effects screen explicitly includes VST3/AU directory scanning. Implement a real plugin system only after the audio engine and security architecture can support it.

Required eventual capabilities:

- Format adapters based on lawful SDK licensing and platform support.
- Plugin discovery, metadata, scan status, compatibility and crash reporting.
- Process isolation where practical; at minimum, a plugin fault must not corrupt the host project or audio engine state.
- Clear plugin trust/permissions model and no silent execution of arbitrary binaries.
- Sandboxed or constrained UI bridge; no plugin-owned code in the core engine callback unless the host model proves safety.
- Bounded parameter/event queues, automation, preset persistence and compatibility migration.
- Explicit fallback when a plugin is missing, quarantined or incompatible.
- Plugin scan progress and real installed-plugin inventory.

Do not show “VST3/AU supported” until real plugins can be scanned, instantiated, played, saved/reloaded and safely removed on supported platforms.

### 7.7 Recording, video, web/mobile and cloud extensions

These are longer-term extensions, not permissions to compromise the local desktop core.

- Recording must be a real engine capture path with format/quality controls, disk-space checks, stop/finalise integrity, crash recovery and permission disclosures.
- Video capabilities require a separate design, codec/licence review, rendering pipeline and performance acceptance criteria before implementation.
- Web/mobile require a deliberate shared-domain/API strategy; do not simply port the desktop UI or expose local audio file paths over a network.
- Optional account/cloud/collaboration capabilities must remain optional and must not block standalone local use.
- If cloud sync is later approved, provide explicit per-data-class sync controls, encryption, conflict resolution, export and account deletion semantics.

---

## 8. Architecture and Domain Contracts

### 8.1 Preserve the current accepted foundation

Current accepted foundation:

- Rust audio engine and DSP remain the core real-time audio implementation.
- Tauri 2 owns the desktop integration and native system access.
- React + TypeScript is the application UI.
- No PCM buffers cross the normal WebView/Tauri IPC boundary.
- The audio engine remains thread-owned; do not force non-`Send` CPAL streams into unsafe cross-thread state.

Refactor only where needed to make the complete product coherent. Preserve ADR decisions unless a new ADR is approved.

### 8.2 Establish domain boundaries

Organise the system into clear bounded areas, using the repository's current crate layout where appropriate:

- `sayt-contract`: versioned domain contracts, commands/events and stable shared types.
- `sayt-engine`: transport, deck state, mixer, audio graph and callback orchestration.
- `sayt-dsp`: reusable DSP, EQ, effects and analysis primitives with offline tests.
- `sayt-decode`: supported source formats and safe decoding.
- `sayt-render`: deterministic offline rendering/export, with milestone placement reconciled before implementation.
- `sayt-library`: local metadata, collection models, persistence boundaries and indexing.
- Tauri application: native integration, command boundary, window lifecycle, secure storage and service orchestration.
- React UI: presentation and user input; no duplicate hidden business rules.

Avoid unnecessary crate proliferation and avoid circular dependencies. Keep command payloads bounded and versioned.

### 8.3 Resolve architecture conflicts explicitly

Before coding dependent features, update ADRs for:

- Database/persistence engine and schema migration strategy.
- Library scan/index lifecycle and identity model.
- Metadata/artwork extraction and cache invalidation.
- BPM/key/phrase/beatgrid algorithms and confidence contracts.
- Audio device identity, configuration transaction and recovery.
- Audio clock and cross-workspace transport synchronisation.
- Offline renderer milestone placement (existing notes conflict: the render crate placeholder mentions M6 while the roadmap describes offline rendering in M2).
- Four-deck audio graph and headphone cue/multi-output topology.
- Sampler scheduling and voice management.
- Recording path and file finalisation.
- Studio project schema, undo/redo and autosave/recovery.
- MIDI I/O and instrument architecture.
- Plugin SDK/host isolation/licensing.
- Stage and Connect product definition.

Do not introduce dependencies before justifying them by functionality, licence, maintenance, security, platform support and performance.

### 8.4 Persistence and data integrity

The product requires durable local state for tracks, metadata, playlists/crates, analysis, cue points, loops, settings, themes, sampler presets and Studio projects.

Create a persistence design that provides:

- A migration/version strategy.
- Atomic writes/transactions where appropriate.
- Crash-safe recovery and backup/restore.
- Referential integrity for track/file/project identities.
- Safe path handling and file permission checks.
- No silent destructive rescan or file move.
- Explicit data retention and cache-clearing behaviour.
- Export of user data in documented formats.
- Clear behaviour when source media is missing or an external drive is offline.

An embedded local database (for example SQLite) is a reasonable candidate, but do not add it without inspecting existing architecture and documenting an ADR. The database must never be accessed from the real-time audio callback.

### 8.5 Inter-process and command contract

- Typed, validated, versioned requests and responses.
- Explicit errors for invalid state, missing device, missing file, unsupported format, timeout, backpressure and unexpected engine failure.
- No UI optimistic success without authoritative response.
- Idempotency for operations that may be retried.
- Clear loading and cancellation semantics for long tasks.
- No long-running file scan, analysis, decode or render on the UI thread or audio callback.
- Progress reporting is tied to real task IDs and cancellable work.

---

## 9. Performance, Stability and Security Requirements

### 9.1 Audio reliability

- Define audio buffer sizes and command queue capacities using explicit bounds and tests.
- Measure callback duration, worst-case load, missed deadlines/xruns and dropouts on supported platforms.
- Establish target latency budgets per supported backend/device class; do not publish latency promises without methodology and evidence.
- Test one, two and (when implemented) four deck scenarios.
- Test EQ, effects, sampler, Studio routing and plugin configurations under load.
- Prevent device changes from causing callback locks, freed buffer use, stale generation telemetry or deadlock.
- Implement safe stream destruction and process shutdown.
- Add soak tests of increasing duration and realistic CPU load.
- Keep diagnostic logs out of the audio callback; communicate metrics through lock-free/bounded telemetry.

### 9.2 File/media safety

- Validate every user-supplied file and path.
- Defend against path traversal, symlink escape, oversized files, malformed container chunks, decompression bombs and corrupted metadata.
- Use safe temporary file writes and atomic rename for export.
- Never overwrite source media without explicit user action and a backup/undo path.
- Set resource ceilings for waveform caches, analysis jobs, sampler voices and project assets.

### 9.3 Security and privacy

- Treat imported metadata, filenames, artwork, provider responses, presets, themes and plugin metadata as untrusted input.
- Use secure credential storage and scoped tokens.
- Protect local project/library data from accidental disclosure.
- Make external network requests transparent and optional.
- Validate import/export file formats and reject executable content in themes/presets.
- Keep permissions minimal and documented.
- Provide a clear way to disconnect providers and erase their stored credentials.

### 9.4 Error handling and observability

For every subsystem, define actionable error states, logs and recovery paths:

- Audio device missing/unavailable.
- Format unsupported or file malformed.
- Track load/decode aborted or failed.
- Command queue full or timed out.
- Device reconfiguration failed.
- Database migration/backup/recovery failed.
- Library scan interrupted or file missing.
- Provider auth/rate-limit/revocation/conflict.
- Plugin scan/crash/incompatibility.
- Project corrupt/missing asset/failed render.
- Storage full or insufficient write permission.

Errors must not be swallowed, disguised as success or left as console-only messages. User-facing errors must explain what happened and what can be done next without exposing secrets.

---

## 10. Milestone Plan and Dependency Order

This is the proposed master sequence. Revalidate and refine it with actual repository dependencies, but do not drop scope silently. A milestone may have multiple PRs and releases. The later §29 provides the current immediate priority order as of 12 December 2026 and supersedes this section where different.

### M0 — Governance, design archive and technical decisions

Deliver:

- Preserve/version all approved Stitch archives.
- Establish Product Vision, Design System, Feature Acceptance Matrix, Roadmap, Decision Register and Verification Evidence.
- Reconcile existing ADRs and current code structure.
- Resolve the `sayt-render` M2/M6 discrepancy.
- Decide the project licence with the owner before publishing licensed-source claims.
- Record current dependency, font, icon, asset and provider licence posture.

Exit: no ambiguous source of truth for current approved requirements; unresolved owner decisions are clearly listed.

### M1 — Desktop foundation and two-deck audio

The desktop implementation is in PR #1. The audio-validation toolkit originated in PR #2 and must be reviewed and consolidated by Codex into the canonical worktree before M1 test execution. Neither PR has been merged at the 26 November 2026 snapshot.

Deliver:

- Working Tauri desktop shell, navigation, accurate DJ UI and real device status.
- Actual local WAV picker and load into either deck.
- Two independent deck controls and real audio output.
- Real waveform/position, gain, EQ, crossfader and master control.
- Accurate errors and resource shutdown.
- CI passes on Windows, macOS and Linux.
- Audio validation toolkit is reviewed and CI-tested.
- Physical-device evidence on the owner’s Windows machine; macOS/Linux hardware evidence before claiming cross-platform playback.

Exit criteria:

- Clean-checkout local checks pass using pinned versions.
- Cross-platform GitHub Actions matrix passes on the exact PR head commit.
- Native picker and real Tauri command integration are exercised.
- Two different real WAVs are loaded and simultaneously audible through hardware.
- Independent play/pause/seek/stop passes.
- Gain, EQ and crossfader are verified against actual output.
- Device failure and retry behaviour is recorded honestly.
- Shutdown stops audio and exits cleanly.
- Dependency/licence concerns and project licence decision are recorded.

Do not claim M1 complete while any required acceptance row is NOT RUN, BLOCKED or FAIL.

### M2 — Audio engine reliability and observability

Deliver:

- Callback duration/load telemetry and xrun/dropout reporting.
- Device loss, refresh and safe recovery.
- Transactional output-device/configuration changes.
- Defined shutdown and track/resource retirement under stress.
- Deterministic offline renderer and audio regression harness, if confirmed by ADR.
- Signal fixtures and loopback test support.
- Multi-hour soak and device-change stress tests.
- Measured latency and callback budget documentation.

Exit: documented repeatable stability evidence on supported platforms; no known critical callback-safety defects.

### M3 — Persistent local library and track preparation

Deliver:

- Local persistence/migrations and safe backup.
- Library folder/file import and indexing.
- Metadata, artwork, duration, technical format and missing-file management.
- Search, filter, sort, crates/collections, favourites/ratings and real track inspector.
- Load from library into decks.
- BPM/key/beatgrid/phrase analysis with confidence and manual correction.
- Cue points and loops persisted against stable track IDs.
- Appearance/theme persistence may be developed here as a cross-cutting settings service if dependencies are ready.

Exit: real user library survives restart, scans are idempotent, analysis is reproducible and user edits are not lost.

### M4 — Playlist & Collection Bridge

Deliver:

- Provider-independent bridge architecture.
- One or more specific authorised provider adapters selected with the owner.
- OAuth/credential management and scopes.
- Metadata matching, confidence, manual resolve and conflict handling.
- Reliable import/export where API rights permit.
- Rate-limit, revocation, partial-import, cancellation and retry handling.

Exit: at least one complete authorised provider workflow verified end to end, plus a reliable local-only mode.

### M5 — DJ performance expansion

Deliver:

- Complete performance controls from the approved DJ screen.
- Cue/loop/beatjump/roll/sync/key-lock/pitch behaviours where approved.
- Four-deck topology if retained in the final product design.
- Headphone cue bus and multi-output support if retained.
- Real Effects Rack and DSP modules.
- Real 16-pad Sampler, quantised trigger, slicing and presets.
- Controller mappings and supported hardware profiles.
- Real recording/capture subject to rights and storage-safety model.

Exit: DSP, scheduler, control paths and UI all work with measured real-time performance and repeatable hardware tests.

### M6 — Studio foundation and project engine

Deliver:

- Shared transport/clock and Studio project model.
- Project persistence, migration, autosave, undo/redo and crash recovery.
- Audio clip model, multi-track playback and routing.
- Deterministic render/export pipeline.
- Arrangement workspace.

Exit: projects can be created, edited, saved, reopened, rendered and independently validated.

### M7 — Studio instruments, mixer and performance composition

Deliver:

- Professional multitrack mixer with routing, EQ, sends, automation and meters.
- MIDI input/output and piano roll.
- Instrument/synthesis or approved plugin/instrument path.
- Clip launcher and scene scheduler.
- Step sequencer and pattern export.

Exit: complete workflows produce and render actual audio/MIDI; no visual-only editor remains.

### M8 — Stage and Connect

Deliver:

- Approved Stage product brief and final Stitch design, then full implementation and hardware testing.
- Approved Connect product brief and architecture, then full implementation and integration/security testing.

Exit: no speculative behaviour; approved connection types and performance states are fully verified.

### M9 — Appearance, onboarding and desktop product completeness

Deliver:

- Fully persisted Appearance & Customisation screen.
- Onboarding Screen 09 from the supplied product direction and accepted design references; routine UX/copy choices are delegated under §38, with final founder product acceptance.
- First-run setup, audio-device onboarding and library import guidance.
- Keyboard shortcut map/help, accessible settings and user documentation.
- Complete localisation-ready text handling if required by the release plan.

Exit: a new user can install, configure, load music, create/use projects and understand real limitations without an agent or developer guiding them.

### M10 — Plugin ecosystem and platform expansion

Deliver only after owner-approved requirements and licensing:

- VST3/AU or other approved plugin hosting, discovery and isolation.
- Video-related performance/production capabilities if retained in the vision and fully specified.
- Web/mobile clients with domain/API contracts.
- Optional account/cloud/collaboration features that do not break local-first operation.
- Distribution, signing, updates, crash reports and release channels.

Exit: each platform/plugin/cloud feature is independently tested, securely operated, licensed and documented.

---

## 11. Definition of Done — Every Feature

A feature is not complete because it compiles or appears on screen. Use these states:

1. **Planned** — user/problem, requirements and acceptance criteria exist.
2. **Designed** — approved UI/interaction design exists or an explicit design decision authorises implementation.
3. **Implemented** — production source, real domain logic and backend connection exist.
4. **Automated verified** — meaningful tests cover success and failure paths.
5. **Integration verified** — UI, Tauri, Rust services, persistence/providers and engine connect end to end.
6. **Runtime verified** — actual application has been run on the target platform and the feature has been exercised.
7. **Hardware/provider verified** — physical hardware or real provider is used where that feature requires it.
8. **Accessible and performance verified** — relevant contrast, keyboard, screen-reader, motion, performance and stress checks pass.
9. **Documented** — user behaviour, limitations, errors, migrations and operational evidence are recorded.
10. **Reviewed and released** — PR reviewed, accepted, integrated, packaged and included in release notes.

A feature's project status must name the highest state that has evidence. Never compress these states into one green check.

### 11.1 Minimum technical DoD

- No TypeScript/Rust errors, warnings under the repo's strict checks or unexplained lints.
- Unit tests include meaningful failure cases.
- Integration tests cover real contracts, not only mocked component callbacks.
- No unresolved high/critical security issue.
- Dependencies and assets have documented licences and pinned versions.
- No fake values or UI-only controls.
- Accessible labels, keyboard interaction, focus and contrast are verified.
- Performance measured for high-frequency rendering and real-time audio work.
- Data migration, rollback and recovery considered.
- Documentation and exact evidence links are included.

### 11.2 Visual DoD

For each supplied screen:

- Compare implementation against its supplied `screen.png` at a matching viewport and scale.
- Match overall composition, information hierarchy, typography, spacing, palette, density, component shape, visual weight, icons, meters, panels and states.
- Implement actual hover, focus, active, disabled, loading, error, empty and success states.
- Verify keyboard and responsive behaviour.
- Provide screenshot evidence from the actual running Tauri desktop application, not only Storybook or a browser mockup.
- Record any intentional deviation and owner approval.

Do not intentionally simplify the Stitch designs into a generic dashboard. Do not sacrifice operational clarity or accessibility for pixel similarity; document any necessary compromise.

---

## 12. Test and Verification Strategy

### 12.1 Unit tests

- Decoder format bounds, malformed chunks, truncation, oversized and unsupported audio.
- DSP coefficient design, response, clipping and stable parameter changes.
- Deck state, transport, seek boundaries and crossfader curves.
- Queue full, command ordering, stale generation, track replacement and resource retirement.
- Beatgrid, BPM/key/phrase analysis confidence and edit persistence.
- File identity, scan deduplication, migrations and relinking.
- Theme validation/contrast/import/export.
- MIDI timing, quantisation and export structure.
- Arrangement/clip/scene/pattern operations, undo/redo and persistence.
- Plugin scan failure/isolation and corrupt metadata where plugin support exists.

### 12.2 Integration and end-to-end tests

- Tauri commands reach real Rust services and return authoritative outcomes.
- Native picker returns valid user-selected paths and cancellation is handled.
- Library persistence survives app restart and failed migrations can recover.
- Track load/replace does not free memory in callback or display stale telemetry.
- Export writes a valid file and handles interrupted/insufficient-space conditions.
- Provider operations cover auth, rate limit, revoked permission and partial state.
- Studio projects reopen with the same clips, settings, plugin placeholders and routing.

### 12.3 Audio test tooling

Use the reviewed audio-validation toolkit originally contributed through PR #2 after Codex has integrated its accepted source into the canonical `C:\Dev\SAYT` worktree. Do not maintain a second active checkout. Keep generated WAV binaries outside the repository by default. Validate manifest paths safely (including Windows/POSIX absolute and drive-relative paths, traversal, and symlink escapes) and ensure fixture generation is reproducible.

Add additional fixtures only for clear requirements such as supported sample rates/bit depths/channels, silence/noise, frequency sweeps, transients, clipping boundaries, long files and corruption. Keep audio levels conservative and provide hearing-safety warnings.

### 12.4 Manual desktop and hardware testing

Record at least:

- Commit SHA and build identity.
- OS, version and architecture.
- Audio device make/model and driver/backend.
- Sample rate, channel count, buffer/configuration and connection type.
- Exact source file metadata/fixture manifest hash.
- Steps, expected behaviour, observed behaviour, PASS/FAIL/BLOCKED/NOT RUN.
- Logs/screenshots/recordings where practical.

Do not pass physical tests based on screenshots, React tests, fake device state, waveform movement, or an engine meter alone.

### 12.5 CI matrix

Every meaningful PR must run the repository's pinned checks on Windows, macOS and Ubuntu. CI must include required system prerequisites for each platform, preserve pinned immutable action SHAs, use frozen lockfiles and retain security/licence audits.

A workflow passing on an earlier commit does not verify a newer PR head. Always check the exact head SHA.

---

## 13. Single-Owner Codex Execution Rules

The owner has explicitly chosen to carry all SAYT implementation through Codex to avoid confusion between parallel agents and separate clones.

### 13.1 One active implementation owner

- Codex is the sole active implementation and integration owner for SAYT until the owner changes this decision.
- Do not delegate code changes, PR repair, feature implementation or documentation ownership to Gemini, Antigravity or other parallel coding agents.
- Treat all already-published Gemini/Antigravity work as historical contributions. Review the code and evidence; preserve useful work; do not blindly trust reports or discard it.
- Do not open or continue a second implementation worktree/clone. The canonical local repository is `C:\Dev\SAYT`.
- Use one active Codex worktree at a time. If a new feature branch is needed, finish or safely checkpoint the current increment first and keep the tree clean.

### 13.2 Integrate the historical audio-validation contribution

- Inspect PR #2 and branch `feat/m1-audio-validation-kit` through GitHub from the canonical Codex worktree.
- Review the complete diff and actual current files, including the path-confinement code, frequency-test FFT/refinement, generator, verifier, test coverage, physical test guide and template.
- Reproduce tests. In particular, make the symlink-escape regression run in Linux CI; a Windows privilege-based skip is not proof that symlink escape is covered in all supported environments.
- Import only the accepted `tools/audio-validation/` and `docs/audio-validation/` content into `C:\Dev\SAYT` after review. Do not overwrite the proven PR #1 workflow with PR #2's workflow file. Preserve the CI configuration on the Codex branch that already passed on Windows/macOS/Ubuntu, then selectively apply any necessary and verified workflow improvements.
- Do not cherry-pick a broad sequence of PR #2 commits without inspecting each commit's full file scope. Avoid accidental duplication or conflict in `.github/workflows/ci.yml`.
- Once consolidated and independently verified, update PR #1 and the project status register. Leave PR #2 open until owner review; do not merge or close it automatically.

### 13.3 Git and release safety

- Use focused, conventional commits and reviewable PR updates. A single implementation owner does not mean a single enormous commit or one unreviewable PR.
- Merge through the normal scoped PR process after required exact-head CI and independent review pass and no blocker remains. The current autonomous mandate delegates routine merge decisions to Codex; founder product and milestone acceptance remains separate from a code merge.
- No force-push, hard reset, destructive clean, unreviewed rebase, or branch deletion.
- Keep generated WAVs, local media, databases, build artifacts and user libraries out of Git.
- Keep reference ZIPs and original screenshots immutable. Version new Stitch archives separately.
- Do not mark a PR complete because it is green, mergeable, non-draft or open. Verify review, required checks, merge state and any separate founder acceptance gate.

## 14. Owner Decisions — Must Be Tracked, Not Guessed

Maintain a decision register for at least these items:

| Decision                                  | Current known state                               | Required action                                                                                                                                              |
| ----------------------------------------- | ------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| SAYT project licence                      | Undecided                                         | Owner must select before adding licence grant or claiming open-source licensing                                                                              |
| BlueOak-1.0.0 npm package licence strings | Two dev packages were reported                    | Review exact packages and licence provenance                                                                                                                 |
| Database/persistence technology           | No persistent local library in M1                 | Propose ADR, review migrations and recovery                                                                                                                  |
| `sayt-render` milestone placement         | Conflicting M2/M6 notes                           | Reconcile before implementation                                                                                                                              |
| 4-deck DJ mode                            | Mentioned by design system, not M1 implementation | Confirm product scope and audio graph requirements                                                                                                           |
| Headphone cue/multi-output                | Not implemented                                   | Confirm target device/routing scope                                                                                                                          |
| Audio backend/device configuration        | CPAL current base; platform variations            | Confirm supported backend matrix and truthful UI                                                                                                             |
| Bridge providers                          | Not selected in this specification                | Select by official API permissions and user demand                                                                                                           |
| Recording rights/format                   | Future capability                                 | Define rights, file formats and failure recovery                                                                                                             |
| Plugin formats                            | UI reference mentions VST3/AU                     | Review SDK licences, format/platform support and sandbox model                                                                                               |
| Stage mode                                | Mode agreed, behaviour not detailed               | Codex documents a safe workflow and design from accepted scope using mandate defaults; founder retains final milestone acceptance.                           |
| Connect mode                              | Mode agreed, behaviour not detailed               | Codex defines supported local workflows and permission boundaries; external rights, data, safety and material scope decisions retain founder/legal gates.    |
| Onboarding Screen 09                      | Not in supplied archive                           | Codex creates an original flow from accepted requirements and the autonomous design direction; capture evidence and retain founder final product acceptance. |
| Video capabilities                        | Longer-term direction only                        | Define scope/codec/legal/performance requirements before work                                                                                                |
| Web/mobile/accounts/cloud                 | Later expansion; local-first remains mandatory    | Approve product requirements and data/privacy model                                                                                                          |

Do not block unrelated M1/M2 reliability work on decisions that are not yet needed. Do not make irreversible choices on the owner's behalf.

---

## 15. Historical First Execution Sequence for Codex — superseded where §29 differs

> **Historical record only:** The steps in this section reflect the 26 November 2026 state. Do not treat the old paths, PR heads, CI run IDs or sequencing below as current. Use §29 for the December 12 immediate priorities and revalidate the live repository. This material is retained so the origin of prior work and evidence remains traceable.

This is the immediate continuation sequence for the one Codex-owned goal. Revalidate all remote and local state before acting; the baseline above is a dated snapshot, not a permanent truth.

### Step 1 — Reconcile repository and current GitHub state

- Use `C:\Dev\SAYT` as the only active local implementation checkout.
- Confirm the active branch, clean worktree, current commit, Node/pnpm/Rust pins, `main`, PR #1 and PR #2 heads, and latest push/PR Actions runs.
- Verify PR #1's green matrix is still attached to exact head `1c84ad1` or a later head.
- Check the latest PR #2 workflow on `57bbe62` or its descendant. It was in progress at the time this file was updated; report actual final conclusions only after all OS jobs finish.
- Confirm the supplied Stitch ZIP SHA-256 remains `e97f43e20ede4bc3993cfb8e4177bb53c3af6296c58aee11e0e1daa347a4b2f1`, and that the repository's preserved copy is identical. Do not replace the archive.
- Update `docs/PROJECT_STATUS.md`, `docs/VERIFICATION_EVIDENCE.md` and the feature acceptance matrix with current evidence and exact commit SHAs.

### Step 2 — Consolidate the audio-validation toolkit under Codex

- Review PR #2 and its branch; do not ask Gemini/Antigravity to continue work.
- Audit the actual generator, verifier, path-confinement implementation, regression tests, frequency analysis optimisation, guide and results template.
- Re-run the reported 49-test suite and fixture end-to-end verification from the canonical Codex checkout after importing the reviewed directories.
- Confirm the Linux CI run actually executes the symlink-escape test. Retain the test even if Windows requires a privilege-based skip.
- Import accepted `tools/audio-validation/` and `docs/audio-validation/` files into the Codex-owned branch. Preserve PR #1's tested CI workflow; reconcile workflow differences deliberately rather than copying PR #2's full workflow file.
- Run `git diff --check`, inspect every changed path and re-run the full repository checks. Do not create a separate active clone or parallel branch for this integration.

### Step 3 — Complete the blocked desktop runtime checks

The previous Codex runtime pass established desktop launch and engine snapshot connection only. It did **not** establish native loading or real control execution.

- Generate the verified fixtures to `%TEMP%\SAYT-Audio-Fixtures` using the integrated generator. Run the verifier and preserve its output/manifest hash.
- Launch the actual Tauri desktop app using `corepack pnpm desktop dev`; do not substitute browser-only Vite mode.
- Exercise the native picker while the application window is not being concurrently controlled by another tool or user action. If the UI automation helper is blocked, switch to manual owner interaction rather than claiming a pass.
- Load `deck_a_440hz.wav` and `deck_b_880hz.wav` into the respective decks. Record actual filename, duration, sample rate, channel count, waveform peaks, load outcome and engine position.
- Exercise commands through real Tauri IPC, not mocked frontend calls: play, pause, resume, stop, seek, gain, EQ, master level, crossfader, device listing/selection/refresh/retry and error cases.
- Confirm engine snapshots contain authoritative results and detect stale telemetry, command failures and queue-full cases.
- Inspect 1920 × 1080, 1440 × 900 and 1280 × 800, plus narrow-width/responsive behaviour. Record actual viewport dimensions and evidence.
- Complete manual physical-device listening at low volume using the guide. Owner/hardware participation is required for audible playback, device disconnect/recovery and shutdown while audio is active. Do not infer these from UI state.
- Record all statuses as PASS / FAIL / BLOCKED / NOT RUN / NOT APPLICABLE with evidence and environment details.

### Step 4 — Close M1 through evidence and owner review

- Check every M1 requirement against `docs/REQUIREMENTS.md` and the acceptance matrix.
- Fix only reproducible defects; add regression tests and focused commits.
- Confirm GitHub Actions passes on the exact latest Codex PR head on Windows, macOS and Ubuntu.
- Review dependency, asset and licence findings; preserve the undecided SAYT project licence as an owner decision.
- Update M1 report, release notes, project status and verification evidence.
- Present the owner with a concise evidence-backed M1 release decision. Do not mark M1 complete while any mandatory item is BLOCKED, FAIL or NOT RUN.
- Do not begin M2 before owner acceptance of the M1 gate.

### Step 5 — Re-plan and implement M2

- Reconcile the `sayt-render` offline-renderer milestone discrepancy with the relevant source docs/ADR.
- Define measurable callback CPU/load, dropout/xrun, latency, device-recovery, shutdown and soak criteria.
- Implement reliability work as small Codex-owned increments; use deterministic tests and loopback/hardware evidence.

### Step 6 — Continue through the entire product vision

Continue through persistent local library, preparation/analysis, Bridge, DJ performance expansion, Studio, Stage, Connect, appearance, onboarding, plugins and approved platform extensions. Incorporate each future approved Stitch archive by versioned comparison. The goal remains open until all accepted features and later-approved designs meet the final product completion gate.

## 16. Required Format for Every Codex Milestone Report

Every Codex milestone/progress report must contain:

1. **Exact repository/worktree, branch, base SHA and final SHA.**
2. **Changed file list** with a brief reason for each area.
3. **Features completed** and where the production implementation lives.
4. **Features intentionally deferred** and why.
5. **Commands run** with exact exit status and environment versions.
6. **Tests added** and the defect/failure case each test proves.
7. **CI links** for exact PR head SHA and per-platform conclusions.
8. **Runtime evidence** from actual Tauri app, including viewport/platform.
9. **Hardware/provider evidence** where applicable, with explicit NOT RUN states otherwise.
10. **Security/licensing/dependency findings.**
11. **Data migration and rollback notes.**
12. **Open risks/blockers and recommended next action.**

Never report only “implemented”, “done”, “fully working” or “all tests passed” without listing evidence and scope. Distinguish previously agent-reported evidence (including historical Gemini/Antigravity claims) from Codex-reproduced evidence.

---

## 17. Final Product Completion Gate

SAYT can be called fully implemented only when all of the following are true:

- All 13 supplied Stitch screens are faithfully represented in production UI, and every visible feature is genuinely functional or accurately and intentionally unavailable within accepted product scope; founder final acceptance remains required.
- All future approved Stitch designs, including Screen 09 and later additions, have been incorporated without losing earlier functionality.
- The DJ application supports its accepted local performance workflows end to end on all claimed platforms.
- The local library, track preparation and persistence are complete and reliable.
- Bridge supports only authorised providers and its real import/export/matching workflows pass.
- Effects and sampler use real DSP/audio scheduling and meet measured performance constraints.
- Studio arrangement, mixer, piano roll/MIDI, clip launcher and step sequencer create, persist, play and render actual projects/content.
- Stage and Connect have documented definitions grounded in accepted product scope, full supported implementations and evidence; founder final product/milestone acceptance is recorded.
- Appearance, themes, typography, icons, animation/motion, responsive layouts and onboarding are complete and accessible.
- Plugin/recording/video/web/mobile/cloud capabilities included in the final approved scope are genuinely implemented and compliant; unsupported future ideas are not falsely advertised.
- No known high/critical defects remain, all migrations and recovery workflows have been tested, and the application has release-quality installation/update/documentation support.
- CI, local verification, runtime checks, platform tests and hardware/provider evidence exist for the exact release candidate.
- Licensing and asset rights are properly resolved by the owner.
- The final owner acceptance checklist is signed off.

Until then, report the project as **IN PROGRESS**, with milestone and feature states shown individually.

---

## 18. Change Log and Evidence Provenance

### Version 1.1.0 — 26 November 2026

This revision incorporates the owner's additional Codex runtime report and the final supplied Gemini/Antigravity CI follow-up status, then changes the execution model to one Codex owner.

**New Codex runtime evidence recorded:**

- Actual Tauri desktop launch passed at 1920 × 1032; DJ workspace rendered.
- Live engine snapshot connected with two empty decks.
- Native picker and both deck loads were BLOCKED because `%TEMP%\SAYT-Audio-Fixtures` did not exist and the UI helper detected concurrent input.
- Actual Tauri IPC, live transport and mixer controls were not exercised; frontend tests used mocked `invoke`.
- Exact target viewport sizes remain uninspected.
- Rust and frontend automated checks passed as itemised in §4.2.1.
- Physical audio, device recovery and shutdown during playback remain NOT RUN.
- No source defect was reproduced and no source change/commit was made in that runtime verification pass.

**Historical audio-validation branch follow-up recorded:**

- PR #2 head observed at `57bbe6234842a4cd9f3ff05de8049301055cacbe`.
- Follow-up commits reported: `c53980c` (pnpm setup ordering), `fe5e221` (Prettier corrections), `57bbe62` (Ubuntu ALSA system prerequisite).
- Latest Actions runs observed: PR `45717553741`, push `45717548048`; all three platform jobs had reached pinned Rust audit tool installation and were still in progress. Do not treat this as a successful completed matrix.
- Prior local audio-toolkit tests are historical agent-reported results and must be reproduced by Codex after consolidation.

**Execution-model change:**

- Codex is now the sole active implementation owner.
- Gemini/Antigravity work is retained as historical code input to inspect and integrate, not a separate ongoing task stream.
- The canonical local repository is `C:\Dev\SAYT`.

This changelog is a historical record. New sessions must refresh GitHub state and repository evidence instead of assuming these statuses remain current.

---

## 19. Product North Star

Build SAYT as a coherent, professional, trustworthy and original music platform where:

- DJs can organise and perform with their own music locally.
- Creators can prepare, arrange, sequence, mix and render real work.
- Performers can use dependable controls and meaningful live feedback.
- Users can connect only the providers/devices they choose and only within permissions they actually possess.
- The desktop application remains useful without a cloud account or subscription.
- The design feels like precision music hardware: dense, tactile, responsive, dark, readable and polished.
- The audio engine is safe, measurable and dependable—not merely visually convincing.
- Every status, meter, waveform, control and exported result tells the truth.

**The task is not to make SAYT look finished. The task is to make SAYT work, end to end, and prove it.**

---

# AUTHORITATIVE V2 CONTINUATION — 12 DECEMBER 2026

The material above is the preserved v1.1 master specification and historical project record. This section extends and supersedes it where it is more recent or more specific. Codex MUST read this section together with the earlier specification; do not discard the earlier screen specifications, architecture rules, milestones or acceptance criteria.

**Authority rule:** founder instructions in this conversation and this v2 continuation override older dated snapshots and any contradictory agent-generated plans. Earlier sections remain valid unless explicitly superseded below. The latest repository state must always be re-fetched from the actual checkout and GitHub before action.

## 20. V2 execution authority, roles and current working state

### 20.1 Collaboration model

The owner wants a collaboration between ChatGPT, Anthropic Claude and Codex while avoiding parallel implementation and competing branches. The roles are:

| Participant     | Authoritative responsibility                                                                                                                                                           | Must not do                                                                                                                                             |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Founder / owner | Product vision, core scope, business decisions, legal/licence approvals, final product/milestone acceptance and owner-only hardware proof                                              | Delegate final product/acceptance authority, legal decisions or physical proof implicitly to an agent                                                   |
| Claude          | Independent co-architect, critic, design reviewer, research analyst and requirements challenger; return comprehensive recommendations and implementation-ready Markdown prompts        | Mutate the active repository, create competing implementation branches, or assume its recommendations are approved                                      |
| ChatGPT         | Preserve cross-session context, reconcile evidence and decisions, research changing external constraints, challenge assumptions, convert approved direction into coherent deliverables | Claim direct Claude consultation when no Claude response was actually supplied; invent repository or hardware evidence                                  |
| Codex           | Sole active implementation owner: inspect, design, implement, test, document, commit, update PRs and merge routine changes after required gates pass                                   | Delegate overlapping implementation to another coding agent/worktree; bypass review/CI, claim acceptance without evidence, or make owner-only decisions |

Claude's review can disagree with the master guide. Codex must not implement a Claude proposal automatically if it changes product behaviour, data ownership, architecture, provider rights, privacy, licence posture or scope. Record it as a proposal and obtain owner approval. Routine implementation choices inside accepted requirements remain Codex's responsibility.

### 20.2 Repository and checkout reconciliation

Historical master guide records `C:\Dev\SAYT` as the canonical checkout. A later continuation session referred to `C:\Dev\SAYT-dj-feature-expansion` as the active feature checkout. Do not assume these locations are interchangeable.

At the beginning of the next Codex session:

1. Identify the exact Codex-open repository/worktree and confirm its Git remote is `https://github.com/Joshanihub/SAYT` (or the configured equivalent).
2. Inspect all known SAYT worktrees without modifying them. Identify the checkout containing the actual current branch and owner changes.
3. Prefer continuing the currently active, owner-designated working checkout. Do not copy, move, reset, clean, delete or overwrite either checkout as a shortcut.
4. Confirm branch, `HEAD`, upstream, dirty files, untracked files, stash state, worktrees, remotes and latest `origin` refs.
5. If two checkouts contain divergent uncommitted owner work and the intended active one cannot be determined, stop only destructive or conflicting actions; continue safe read-only research and ask the owner one narrow question.
6. Do not create another clone/worktree unless the owner explicitly authorises it.

Never assume that a path, commit, PR, status report or previous Codex output is still current. The active repository state is the source of truth.

### 20.3 Last-known December 12 snapshot — stale until revalidated

The latest project handoff before this guide recorded:

- Repository: `Joshanihub/SAYT`.
- Branch: `feat/dj-command-system`.
- Last reported remote head: `6210e89f3513ed680d405de99df74b6e41120fc6` (`docs: record cross-spawn CI status`).
- Historic `main` baseline: `1d0323799d0a833a40b20cd58b1c79e43a11044b`; this is a prior baseline, not a guarantee that `main` remains there.
- A later local checkout path was reported as `C:\Dev\SAYT-dj-feature-expansion`; verify it exists and is the active owner checkout before using it.
- The active feature branch was not to be merged into `main` without founder approval.

**CI state as last reported:**

- GitHub Actions run #73 (`47438315005`) failed the Ubuntu formatting step; Windows/macOS were cancelled before completing the relevant gate.
- Run #74 (`47439301658`) failed `pnpm format:check` on Ubuntu, Windows and macOS.
- All observed failures pointed to `docs/VERIFICATION_EVIDENCE.md`.
- These runs did not reach lint, typecheck, frontend tests, Rust tests or dependency audit. Do not describe them as source-code failures or successful CI.
- `cross-spawn@7.1.2` was pinned as the security remediation in the development toolchain. The local JS advisory scan reported zero advisories at that time.
- `cargo audit --no-fetch` reported no vulnerability advisories, but retained six unmaintained-crate warnings and a GLib unsoundness notice. A normal `cargo audit` refreshed its database but timed out checking some crates.io yanked statuses. Do not claim yanked-status verification.

**Screen 04 as last reported:**

- Manual BPM correction, Tap BPM, editable 4/4 downbeat anchor and phrase-section storage were reported implemented.
- BPM staging/clearing, saving/restoring correction, grid overlay, reset and deck handoff had current-source Windows runtime checks reported at 1280×832.
- Phrase-section creation, overlap rejection, removal, track isolation and restart persistence still required a complete current-source isolated Tauri runtime pass.
- Phrase-section unit/automation coverage was reported for migration, persistence, limits, track isolation, payload validation, waveform regions and section cards. Codex must inspect and reproduce this, not rely only on this statement.

**Important:** Treat the above as a starting hypothesis. Fetch current GitHub branch heads, PRs, runs and per-job status. A queued, in-progress, cancelled or failed run is not green. A green run on an earlier commit does not verify a later head.

### 20.4 Other inherited project facts to revalidate

- Current stack direction: React + TypeScript + Vite, Tauri 2, Rust + CPAL. Do not replace it for convenience.
- The Rust engine is accepted architecture. Audio callback safety rules in §3.4 remain mandatory.
- The music library manager has been reported with SQLite-backed local catalog, folder scanning, search, playlists/crates and deck-load integration. The scanner's partial-scan handling was corrected so an unreadable candidate discovered after enumeration does not cause pre-existing files to be falsely marked missing. Reinspect code/tests.
- Personal music-root selection remains owner-controlled. New installs should offer the OS standard Music folder as a suggested root and allow custom/multiple roots, but must not scan a personal directory without explicit user consent.
- A reported `Glory.wav` in Downloads may be used as a read-only real-file test if it remains available. Locate using the Windows known-folder API; inspect metadata and load it only. Do not modify, rename, move, delete, upload or add it to Git.
- Keyboard command system, hot cues, manual loops, loop roll, Beat Jump and manual per-deck BPM have implementation/runtime reports. Revalidate from source and current evidence. Do not repeatedly ask the owner to repeat shortcut tests already evidenced; identify exactly what remains unverified.
- Owner-reported manual audio listening and mixer tests are useful owner evidence but must be labelled owner-reported unless the exact build, file, hardware, steps and outcome are recorded and independently reproducible.

## 21. Product vision: what SAYT must ultimately become

### 21.1 One coherent product, not a bundle of disconnected screens

SAYT is intended to become an independent, professional music creation and performance environment, combining local music management, DJ preparation and performance, legal music discovery/provider integration, playlist/collection interoperability, studio production and dedicated live-performance capabilities.

The product's broad ambition is comparable in depth of workflows—not in copied implementation, branding, trade dress or assets—to the professional capabilities users expect from established DJ and music-production tools. The feature breadth must not be reduced to the narrowest implementation currently available. Equally, breadth is not permission to expose non-functional controls. Scope is represented in the product roadmap and built in coherent, verified vertical slices.

### 21.2 Product principles

1. **Professional before superficial:** the product should be dependable during real sessions, not merely impressive in a screenshot.
2. **Local-first:** core DJ and studio workflows remain useful without registration, cloud accounts or streaming subscriptions.
3. **Truthful state:** track, transport, BPM, key, grid, meters, device, provider, recording and export states reflect real sources and confirmed operations.
4. **User ownership:** do not mutate source audio or silently reorganise the user's music collection.
5. **Open and extensible architecture:** support replaceable providers, documented contracts and modular capabilities; do not assume the final project licence is decided.
6. **One design language:** all modes share a clear industrial/music-hardware visual system while each workspace has its own purpose and information hierarchy.
7. **Professional workflows:** keyboard, touchpad/mouse, MIDI/HID and supported DJ hardware should be considered, not added as afterthoughts.
8. **Interoperability without lock-in:** portable local data, export and documented schemas wherever licensing and formats permit.
9. **Rights-aware music access:** discovery, import, playback, deck loading, caching, recording and export are distinct operations with separate permission checks.
10. **Evidence-led completion:** implemented, automated-verified, integration-verified, runtime-verified, provider-verified and hardware-verified remain separate statuses.

### 21.3 Users and core journeys

Design and architecture must serve at least these user types:

- The local-library DJ who owns WAV/FLAC/MP3/AAC/AIFF or other supported files and needs reliable preparation and performance.
- The controller/performance DJ who expects jog wheels, pitch faders, pads, effects, cue routing and MIDI/HID control.
- The turntablist who needs responsive jog/platter handling, scratching, pitch behaviour and potentially a DVS workflow when hardware and licensing permit.
- The open-format/mobile-library DJ who needs fast search, playlist organisation, metadata and set preparation.
- The digital music curator who wants catalogue discovery, playlist import and matching across authorised services.
- The producer who needs multitrack recording/arrangement, mixing, MIDI, instruments, sequencing and rendering.
- The live performer who needs a simplified performance-safe Stage view, clear state and fast recovery.

Do not build separate siloed data models for these people. They should share stable track identity, project/collection models, device capability abstractions and a well-defined transport/clock layer where appropriate.

## 22. Complete DJ platform capability catalogue

This catalogue records long-term ambition. It is not permission to claim every capability is already supported. Convert each item into a row in `FEATURE_ACCEPTANCE_MATRIX.md` with one of: Planned, Designed, Implemented, Automated Verified, Integration Verified, Runtime Verified, Hardware Verified, Accessibility/Performance Verified, Documented, Released. Mark hardware/provider/licence gates explicitly.

### 22.1 Deck topology and transport

- Two-deck baseline with a scalable deck model; four-deck mode is a planned professional tier/workspace, subject to audio graph and UI design approval.
- Independent per-deck load, eject, play, pause, stop, cue, seek, jog, position, pitch, tempo, gain, key lock and deck state.
- Deck sync modes: tempo sync, beat/phase sync and master-deck selection where implemented and based on real analysis/grid data.
- Quantised and non-quantised triggering, beat phase and bar/phrase alignment.
- Pitch fader with approved ranges (e.g. ±6%, ±10%, ±16%, ±25%, ±50%, ±100%) only after pitch engine behaviour, bounds and calibration are implemented.
- Pitch bend, temporary nudge, tempo reset, key lock/time stretch and reverse modes with explicit algorithms and quality/latency disclosures.
- Platter/jog behaviour: nudge/search, vinyl mode, scratch mode, cue mode, slip mode and inertia/braking where the hardware model supports it.
- Deck stop/brake/start behaviour as a configured DSP/transport feature, not cosmetic animations.
- Real elapsed/remaining time, sample rate, channel count, bit depth/format and duration from decoded metadata.

### 22.2 Jog wheels, scratching and timecode/DVS

- Software jog wheel event model with velocity/delta/time inputs and bounded event queues.
- Touch detection, platter rotation, pitch bend, scratching and cue search behaviours with explicit calibration.
- Controller profile abstraction for non-motorised and motorised platters.
- High-resolution HID/MIDI support where manufacturers expose legitimate protocols or published SDKs.
- MIDI learn, mapping editor, modifier layers, shift states, relative/absolute controls, LED feedback and mapping import/export.
- DVS/timecode input path only after requirements, supported interface list, calibration, input signal integrity, phono/line gain and timecode rights/licences are resolved.
- DVS must decode actual timecode and expose calibration/signal diagnostics; do not fake vinyl control from arbitrary audio.
- Hardware hot-plug, reconnect, identity changes, permission and firmware error states.
- Controller profiles must be versioned, signed or otherwise validated, user-importable safely, and isolated from executable scripts unless a separate security model is approved.

### 22.3 Beat analysis, beatgrids and preparation

- BPM estimation with source, confidence and algorithm version; manual correction always available.
- Tap BPM, half/double tempo handling and manual BPM override.
- Beatgrid/downbeat editing, phrase anchors and grid visualisation.
- Beatgrid generation must not make false certainty claims; expose confidence and allow grid edit.
- Beat/phrase/structure analysis must run outside real-time callback and be cancellable.
- Phrase maps are user-editable and tied to track content identity; edits survive restart and track relinking where identity remains valid.
- Key detection, harmonic/musical key display, Camelot mapping and key-shift only when analysis and transformations are implemented and verified.
- Loudness, gain staging, clipping, silence and waveform overview/zoom levels from actual decoded audio.
- Optional later features: stem separation, vocal/instrumental/drum/bass classification, automatic cue recommendations, energy/genre/mood labels. These require model provenance, local/cloud processing disclosure, performance limits and opt-in where data is sent externally.

### 22.4 Cues, loops, beat jump and performance actions

- Eight or more hot cue slots depending on approved UI; cue colour/name, set, trigger, clear, move, protect and per-track persistence.
- Memory cues distinct from hot cues; saved cue lists and notes.
- Loop in/out, loop size, activate/deactivate, reloop, halve/double, move loop and saved loop banks.
- Quantised loops aligned to an actual beatgrid; free/manual loops independent of grid where appropriate.
- Loop Roll momentary hold, with a well-defined return to original playhead; pointer, key and controller hold/release semantics.
- Beat Jump in both directions, quantisation and visible actual playhead result.
- Slicer and slip behaviour only if engine scheduling and timing are genuinely implemented.
- Persist cues/loops/phrase data with stable track identity, migration/versioning and explicit invalidation on changed audio content.

### 22.5 Mixing, routing and monitoring

- Per-deck gain and EQ (low/mid/high) with documented filter types and real DSP.
- Channel fader and crossfader, selectable curves and cut-in/reversal behaviour where implemented.
- Master output, trim, master/record bus distinction and true meters from real audio signal telemetry.
- Headphone cue/PFL bus, cue/master blend, headphone level and multi-output device routing.
- Mono/stereo handling, channel mapping, multi-channel output and device buffer/sample-rate negotiation.
- Input monitoring, line/phono input and external mixer mode only where actual capture/input path exists.
- Limiter, clipping protection, gain staging and overload telemetry with accurately described behaviour.
- Audio-device enumeration, select, refresh, disconnect detection, safe recovery, retries, transactional reconfiguration and shutdown.
- No audio-device state inferred from stale labels; use actual backend responses.

### 22.6 Effects and processing

- Performance FX rack with per-deck, per-channel, send/return and master placement as supported by signal graph.
- Effect parameter model, wet/dry, routing, tempo sync, automation and presets.
- FX categories as future scope: filter, echo/delay, reverb, flanger, phaser, chorus, roll, beat-repeat, gate, noise, crush/distortion, pitch and creative multi-FX.
- High-pass/low-pass filter and DJ colour FX where a defined transfer function exists.
- Parameter smoothing, denormal handling, sample-rate conversion and real-time safety.
- FX racks cannot contain controls that change a React value without changing the engine.
- Presets must be versioned, validated, importable safely and have deterministic defaults.

### 22.7 Sampler, pads and remixing

- Sixteen-pad professional sampler, with configurable banks and pad assignment.
- One-shot, loop, hold/gate and toggle trigger modes.
- Quantised start, stop, choke groups, voice stealing, polyphony ceiling and kill-all.
- Sample loading, trim, slice, reverse, gain/normalisation and waveform preview based on actual sample data.
- Sample bank/pad persistence, user presets, safe resampling and memory budgets.
- Optional later live capture and recording with rights, disk, failure recovery and export controls.
- Pads require real sample playback/scheduling and signal routing. No UI-only pad state.

### 22.8 Automix and set management

- Queue, playlist order, repeat, shuffle and user-defined transitions.
- Transition styles (fade, crossfade, EQ transition, cut, blend) implemented as real automation against transport and mixer state.
- Auto-selection may recommend transitions, BPM/key compatibility or phrase-aligned outro/intro regions only where actual analysis exists; show recommendation confidence.
- Manual override, skip, immediate stop, emergency safe state and transparent next-track state.
- Automix should work with local files initially. Streaming/provider use requires the provider's explicit playback/automation/deck rights and cannot be assumed.
- Setlist notes, history, cue snapshots and optional export of set metadata.

### 22.9 Library and performance preparation

- Folder roots, multi-root scanning, custom roots, external drives and removable media detection.
- OS Music folder suggestion on first run; do not silently scan or import before user approval.
- Track identity across moved/renamed files, relink workflow and missing-file state.
- Search, filters, sort, column configuration, playlists, crates, smart crates, favourites, ratings, tags and comments.
- Artist, title, album, genre, year, label, artwork, duration, BPM, key, rating, date added, file format, bitrate/sample rate/channels.
- Duplicate detection with a review/merge flow; do not delete files.
- Playlist import/export through supported formats and provider APIs, with conflict reports.
- Track load from browser/playlist/crate to a selected deck with explicit success/failure.
- Cache/artwork/waveform management and user-visible storage use.

### 22.10 DJ recording, broadcasting and output

- Internal record bus with independent recording format, bit depth, sample rate, channels, normalization/limiter and target path.
- Start/stop/pause/finalise, disk-space monitoring, temporary file safety and crash-recovery metadata.
- Validate exported file format and render duration with an independent parser.
- Recording policy may differ by source/provider; gate per track/source and deny unsupported source recording with an accurate explanation.
- Live broadcast/stream output, if retained, requires separate provider/API, codecs, network jitter, reconnection and rights review.
- Do not implement external streaming platform account integrations without current official API verification.

### 22.11 Keyboard, MIDI, HID and control mappings

- Centralised command registry and context-aware shortcut dispatch.
- Searchable shortcut dialog, categories, key conflicts, remapping, persistence, reset-to-default, editable control exclusion and modal focus semantics.
- Deck-specific and transport-specific mapping, global modifiers, hold/release actions and key repeat rules.
- MIDI learn, MIDI port selection, input/output routing, map editor, feedback LEDs, pickup/soft takeover for absolute controls, relative encoder modes and multiple-device profiles.
- HID protocols and vendor SDK integrations based on published/authorised information.
- Device disconnection must cancel unsafe held states and restore safe control state.
- Controller mapping profile import/export with validation and no arbitrary code execution.

## 23. SAYT Music Hub — unified search, source routing and lawful music access

### 23.1 Product goal

The owner wants a search-anything music experience inspired by Mochy's low-friction approach: one search surface, broad music discovery, multiple sources, playlists/collections imported where permitted, ad-free SAYT interface, and a source/module ecosystem that can grow. This must be designed as a first-class subsystem, not scattered ad-hoc provider calls inside UI components.

The aspiration is to make discovery feel unified and convenient. It is not technically or legally credible to promise every commercial track is free, ad-free, streamable, downloadable or deck-loadable in every country. Broad commercial catalogue rights require provider contracts/licences, royalties or other authorised business relationships. Do not promise universal access until a specific source contract and permissions prove it.

### 23.2 Learn from Mochy without copying it

Use only Mochy's public-facing product documentation and images to understand high-level concepts such as source ordering, track matching, user-controlled source order, fallback and playlist matching. Implement independently using SAYT's accepted architecture. Codex must not read, clone, search or quote Mochy's source repositories; historical licence observations are not current verification or reuse permission. Do not copy Mochy's code, assets, branding, screenshots, shaders, icons, artwork, theme implementation or microcopy into SAYT.

Mochy's documented use of sources and playlist import does not establish that those sources license commercial tracks for DJ deck loading, recording, offline use or remixing. Do not infer rights from the fact that a source can return a search result or stream URL.

### 23.3 Provider capability model

Every provider/module must declare capabilities independently. Do not use a single `isSupported` flag.

Minimum capability dimensions:

- `searchCatalog`
- `resolveMetadata`
- `importLibrary`
- `importPlaylist`
- `exportPlaylist`
- `playInProviderPlayer`
- `streamToSAYTPlayer`
- `loadIntoDjDeck`
- `scratchAndMix`
- `analyzeForBpmKeyWaveform`
- `stemsOrTransform`
- `cacheForOffline`
- `downloadFile`
- `recordMix`
- `exportDerivative`
- `displayArtworkAndAttribution`

Each capability must be represented as `allowed`, `disallowed`, `conditional`, or `unknown`, with supporting terms/policy URL, region/account restrictions, entitlement, expiry and audit timestamp. Unknown is not allowed. UI must explain unavailable capabilities and offer a compliant alternative where possible.

### 23.4 Domain boundaries

Define clear contracts, ideally in a dedicated bounded module/crate using current repository conventions:

- `CatalogProvider`: searches and returns metadata/catalogue references.
- `MetadataResolver`: resolves source identity, canonical metadata and artwork provenance.
- `LibraryImporter`: imports user's library/playlist/collection metadata under API terms.
- `PlaybackProvider`: handles authorised in-app/provider playback if explicitly supported.
- `DeckPlaybackEligibility`: decides whether an asset can be loaded into a DJ deck.
- `SourceRegistry`: provider registration, enable/disable, priority order, version and capability reporting.
- `TrackMatcher`: canonical identity matching with confidence and manual resolution.
- `RightsPolicyEngine`: operation-specific permission gate for playback, deck load, download, cache, recording, analysis and export.
- `CredentialVault`: OS secure storage, scopes, revocation and account disconnect.
- `SourceHealth`: provider availability, latency, rate-limit, cooldown, and failure diagnostics.

The UI asks domain services for results and displays authoritative capability/provenance. It must not decide legality or provider support itself.

### 23.5 Canonical track identity and matching

Persist canonical identity and provider relationships, not ephemeral signed playback URLs. Model:

- Internal SAYT track ID.
- Provider/source ID and provider track ID.
- ISRC when available; otherwise robust artist/title/album/duration/edition matching.
- Artist/title/album/album artist/track number/year/genre/duration.
- Content hash where lawful/practical for local files; file path is not identity.
- Match confidence, match reason, alternate edition/remix/live/acoustic flags and manual resolution state.
- Source region, account entitlement, rights scope and policy provenance.
- URL/stream expiry if the provider returns ephemeral URLs, held in memory only and refreshed appropriately.
- Artwork/lyrics/metadata licence and attribution where relevant.

Protect against wrong version matches: remixes, live performances, clean/explicit edits, remasters, edits, radio edits and differing durations. Require manual confirmation below a defined confidence threshold.

### 23.6 Routing, failover and module security

- User-controlled provider enablement and search/playback priority order.
- Failover only among providers that are authorised for the requested operation.
- Separate search priority from playback/deck-load priority and download priority.
- Bounded timeouts, cancellation, retry/backoff, rate-limit handling and health/circuit-breaker logic.
- Do not keep trying a provider that has explicitly revoked access or denied the requested operation.
- New modules default disabled until reviewed/approved; use a typed, versioned declarative contract rather than executing arbitrary provider code in the app process.
- Validate module metadata, schema, URL destinations, package size, archive expansion ratio and signatures/provenance if downloadable modules are supported.
- Module network requests must defend against SSRF, local-network access, redirect abuse, DNS rebinding and credential leakage.
- Sandboxing, permission manifests, capability minimisation and user approval are mandatory before dynamic third-party modules are shipped.
- Do not load native binaries into the audio process just to add a source module.

### 23.7 YouTube and other provider restrictions

YouTube API policies prohibit downloading/importing/caching/storing audiovisual content without prior written approval; they also restrict separating audio/video, altering player functionality, background player use, ad modification/blocking and using technology other than YouTube API Services to obtain audiovisual content. Use YouTube only for compliant discovery/link-out/standard player use unless the owner obtains specific written approval and the product passes the required compliance review. Never implement private InnerTube scraping, stream extraction, audio ripping, ad-blocking, DRM circumvention or geo-restriction bypass.

Treat Spotify, Apple Music, TIDAL, SoundCloud, Beatport, Deezer and other services individually. Playlist/library import or metadata access does not automatically grant raw stream access, local caching, deck loading, scratching, stems, recording or exporting. Verify current official developer terms and product capabilities before writing any adapter. Store dated legal/policy evidence.

### 23.8 Ad-free product experience

SAYT can provide an ad-free interface and prioritise authorised free/open catalogues and user-owned media. It must not block or remove third-party ads or alter an embedded provider experience where that is prohibited. The app must not claim a provider catalogue is free of ads unless the provider's current plan/terms prove it.

### 23.9 Update channels and release discipline

Adopt three planned update channels:

- **Stable:** default channel; signed, reviewed release artifacts only.
- **Beta/Preview:** opt-in; signed pre-release builds with release notes and feedback route.
- **Nightly:** explicit opt-in, clearly labelled as potentially unstable; built from an approved CI branch/commit and identifies commit SHA, build timestamp and known issues.

Use the official Tauri v2 updater plugin or another owner-approved signed updater. Tauri's updater requires signed artifacts: public key belongs in application configuration; private signing key must remain protected in CI secret storage and must never be committed or shared. Current official guide: https://v2.tauri.app/plugin/updater/ .

Rules:

- Stable remains default; nightly never silently becomes default.
- Nightly must be traceable to an exact commit and successful build/test evidence.
- Never force-update or terminate a session while audio is playing, recording, rendering or writing project state. Defer installation until safe shutdown and user approval.
- Validate signatures, platform/architecture, version ordering and release metadata.
- Protect database/project migrations with backup, forward compatibility strategy and rollback/recovery plan.
- A downgrade may be unsafe after schema changes. Block or explain it unless a tested downgrade path exists.
- Show changelog, channel, version, commit, and whether restart is needed.
- Stable release only after owner approval. Routine PR merges are delegated under §38 after their required review and exact-head CI gates pass; a merge does not constitute product or release acceptance.

## 24. Stitch design translation and visual acceptance — mandatory process

The owner has specifically said the design translation from Stitch to Codex implementation is unsatisfactory. Treat this as a significant product-quality issue. The current translation must be audited before new cosmetic changes are layered on top.

### 24.1 Asset authority and preservation

Known design archive:

- `stitch_sayt_dj_audio_studio.zip`
- SHA-256 reported by earlier inspection: `e97f43e20ede4bc3993cfb8e4177bb53c3af6296c58aee11e0e1daa347a4b2f1`
- Reported inventory: 43 ZIP entries; 13 screen folders; per-screen `screen.png` and `code.html`; shared `DESIGN.md` and interactive prototype specification.

The archive is partial and evolving. Preserve it unmodified. Verify the actual file hash and contents in the current checkout/owner-provided location before relying on these facts. New Stitch packages must be stored as a new dated/versioned reference, never overwriting the old one.

### 24.2 Do not implement from memory or only from HTML

For each screen:

1. Open and inspect the original `screen.png` at full resolution.
2. Inspect `DESIGN.md` and the interactive prototype spec.
3. Inspect the paired HTML for semantics and intended control labels, not as trusted production code.
4. Record design geometry: viewport, header/footer heights, panel boundaries, column widths, waveform heights, gaps, margins, control sizes, typographic scale and alignment.
5. Record visual hierarchy and visual density: primary/secondary/tertiary values, metadata, active state, inactive state, controls, labels and blank space.
6. Identify what is genuine live product state versus prototype/demo placeholder state.
7. Map each visual region to the real component, domain contract, persistence object, command and acceptance test.
8. Implement only against the approved reference and current design system. Do not silently reinterpret the screen into a generic dashboard.

### 24.3 Required visual translation artifacts

Maintain:

- `docs/DESIGN_SYSTEM.md`: canonical tokens, typography, spacing, surfaces, shapes, controls, motion, accessibility and responsive rules.
- `docs/DESIGN_IMPLEMENTATION_MAP.md`: every Stitch screen/region → component → data model → service/command → persistence → test → evidence.
- A per-screen visual audit in `docs/design-audits/` (or existing equivalent) with reference dimensions, runtime dimensions, pass/fail observations and screenshots.
- A documented list of accepted deviations with reason and owner approval where the deviation changes the approved composition or behaviour.

### 24.4 Visual comparison workflow

For each implementation pass:

- Capture the reference and running Tauri screen at the same logical viewport and scaling/DPI where possible.
- Compare window bounds and content bounds, not just screenshot file dimensions.
- Produce side-by-side reference/runtime captures and an alpha overlay or image-diff where practical.
- Evaluate layout geometry and visual hierarchy before micro-detail. Fix high-impact mismatches first: overall composition, proportions, column/row structure, panel boundaries, information density, top/bottom chrome, typography and controls.
- Inspect screenshots at actual desktop scale and at fit-to-screen scale. Do not use a misleading zoom level that hides proportion errors.
- Pixel-difference metrics are diagnostic, not the sole quality score; antialiasing/font-rendering differences should not overrule a clearly wrong layout.
- Audit light/dark modes only where both are in the accepted design; do not introduce unsupported themes.
- Verify at least 1440×900 and 1280×800 desktop reference sizes, plus appropriate compact layouts (1024-wide, 800-wide, 480-wide) for workspaces intended to adapt.
- Capture actual Tauri runtime, not only Vite/browser mocks. A browser preview can support iterative layout work but cannot close desktop acceptance.

### 24.5 Specific design quality rules

- No generic rounded-card dashboard replacement of specialist workspaces.
- Preserve the precision hardware language: dense but readable, compact radii, subtle borders, recessed/elevated wells, tactile controls and restrained active-state glow.
- Preserve the lime Deck A and cyan Deck B identity from the Stitch spec. Reconcile coral and amber token differences in one semantic token map; no ad-hoc duplicate hues.
- Keep telemetry monospaced/tabular and stable-width. Avoid layout shifts when BPM/time/values change.
- Keep typography and locally bundled fonts/icons licence-compliant. No runtime network font dependency.
- Scrollbars: do not show oversized/prominent rail chrome where the reference does not. But do not hide the fact that content scrolls or break keyboard accessibility. Use intentional nested scroll regions, subtle scrollbar treatments, wheel/trackpad behaviour and clear edge affordances.
- Responsive design must rearrange the workspace purposefully: collapse/stack controls, drawers, panels, and tool regions without clipping or sacrificing critical transport visibility.
- Every visible control must have a real action or an accurate disabled/unavailable state with reason.
- Distinguish design-only placeholders from production-ready controls. Do not ship decorative buttons as if active.
- Avoid excessive motion, blur, glow and shadow on specialist workspaces. Global-shell blur is permitted only within the approved performance budget.

### 24.6 Visual fidelity sign-off

A screen is not visually accepted until:

- Reference and actual runtime captures exist at agreed viewport(s).
- Major geometry and visual hierarchy match.
- Required controls and states are implemented.
- No material clipping, overlap, horizontal overflow or unreadable metadata exists.
- Keyboard/focus/accessibility and compact layout are checked.
- Deviations are documented and owner approved where needed.

Do not state “Stitch implemented” or “design matched” based on source code inspection alone.

## 25. Architecture execution details and cross-subsystem contracts

### 25.1 Domain-first, not screen-first

Screens are workspaces over shared domain services. Avoid building duplicate logic in multiple React pages. Define stable model boundaries and typed commands/events. Screens may have independent presentation but must share track identity, library entities, settings, device state, project/session data, user preferences and audio-engine contracts.

### 25.2 Shared track/media model

A track's canonical identity must be separate from:

- current file path;
- one or more provider track references;
- cached waveform/artwork;
- analysis result versions;
- user-editable preparation data;
- transient playback stream/URL.

Model content identity, source identity, metadata provenance, analysis version/confidence, file availability, media format and rights/capability metadata. When the actual audio content changes, invalidate or version content-derived artifacts such as waveform, BPM, key, beatgrid, phrase map and cue data according to documented rules. A file rename/move should not automatically lose user curation if content identity remains confirmed.

### 25.3 Clock and timing model

DJ and Studio may require different user-facing transports but must use explicit engine-owned timebases. Define:

- Audio sample clock as authoritative for audio playback.
- Deck transport time position with sample-accurate or bounded seek semantics.
- Beatgrid mapping from source-time to beat/phase/bar/phrase.
- Project tempo clock for Studio MIDI, clips and scene launch.
- Mapping/bridge between project clock and audio sample clock.
- Monotonic scheduling with bounded jitter and defined late-event policy.

UI animation is presentation only. Do not schedule music events from browser `requestAnimationFrame`, JavaScript timers or React render cycles. A UI may interpolate between snapshots for smooth display, but engine sample time/transport remains authoritative.

### 25.4 Command/event architecture

- Commands are validated, typed, bounded, versioned and return explicit success/error payloads.
- Mutations are acknowledged only by the owning subsystem.
- Use operation IDs/task IDs for long-running import/scan/analysis/render commands, with progress and cancellation.
- Events include source/generation/revision identity so stale responses cannot overwrite newer UI state.
- Define ordering/idempotency for retryable commands.
- Backpressure and queue-full failures are first-class errors.
- Avoid uncontrolled event floods; use bounded telemetry sampling/coalescing for presentation.
- Never expose raw PCM through normal Tauri IPC.

### 25.5 Data persistence and recovery

- Migrations must be forward versioned and tested against real pre-migration fixture databases.
- Back up database and critical project data before destructive schema transformations.
- Define recovery for interrupted imports, scans, analysis jobs, exports and Studio writes.
- Separate rebuildable caches from user-authored data. A cache wipe must never erase user curation.
- Document data export, backup/restore and library-root disconnect behaviour.
- Never access SQLite/database APIs from audio callback.

### 25.6 Performance budgets

Before implementing high-frequency or large-data features, define measurable budgets for:

- Audio callback execution and missed deadlines/xruns.
- Control-to-audio scheduling latency.
- Sample voice/polyphony and memory use.
- Waveform peak cache size and viewport rendering frame time.
- Track scanner IO, metadata extraction and database batch size.
- Analysis job CPU/memory and cancellation responsiveness.
- Studio track count, plugin/FX count and render throughput.
- Provider search timeout, rate-limit budget and concurrent requests.

Do not publish performance numbers without measurement method, device/build details and repeatable evidence.

## 26. SAYT Studio — complete long-term production model

The four Studio references must form one DAW-style system, not disconnected UI pages.

### 26.1 Project model

A Studio project must include versioned project metadata, tempo/time signature, tracks, clips, markers, routing, plugins/instruments where supported, automation, patterns/scenes, media references, mixer state and UI workspace preferences. Keep source media external or in a documented managed-project arrangement; never silently duplicate/move user media.

### 26.2 Arrangement and editing

- Multi-track audio and MIDI lanes; groups/folders and colours/tags.
- Non-destructive move/trim/split/duplicate/delete, fades/crossfades, clip gain and clip metadata.
- Snap/grid, markers, loops, selection, zoom and navigation.
- Tool modes with accessible non-drag equivalents.
- Undo/redo transaction history, autosave, versioned recovery and crash restoration.
- Time-stretch/warp only with a named tested algorithm and quality modes; do not confuse resampling with pitch-preserving time stretch.

### 26.3 Mixer and signal graph

- Track/channel strips, groups, buses, returns, master and cue/monitor routing.
- Inserts, sends, pre/post fader where supported, EQ, dynamic processing, gain, pan/balance and automation.
- Anti-feedback graph validation, safe route edits, bounded graph rebuild and no allocation/locks in the audio callback.
- Real meter data at defined points (pre/post fader, peak/RMS/true peak as implemented).
- Save/reopen graph and detect missing devices/plugins/routes accurately.

### 26.4 MIDI, instruments and sequencing

- MIDI notes/events, note editing, velocity, CC lanes, pitch bend and modulation.
- MIDI device selection, clock and external routing.
- Piano roll with draw/move/resize/split/delete, quantise, scale/key view and undo.
- Instrument/synth implementation or authorised third-party plugin path; a piano-roll display alone does not make sound.
- Clip launcher/scene scheduler with quantised launch/stop and deterministic project-clock alignment.
- Step sequencer with lanes/patterns, velocity/accent, swing/microtiming and seed-controlled randomisation where implemented.
- MIDI import/export with parser/validator and independent output inspection.

### 26.5 Rendering and export

- Deterministic offline render separate from real-time device callback.
- Valid output metadata and format options based on implemented encoders.
- Peak/clipping/loudness analysis on the actual render.
- Stems, loop, region and full-project export where implemented.
- Safe temp files, finalisation, disk-space preflight, interrupted render recovery and atomic rename.
- Independent verification by parsing the rendered media and comparing duration/stream metadata and selected signal measurements.

## 27. Stage, Connect, video, karaoke and lighting

These capabilities are included in long-term product exploration, not a licence to invent requirements. Prepare dedicated owner-reviewable briefs before implementation.

### 27.1 Stage

Clarify whether Stage is a simplified performance cockpit, an alternate deck arrangement, a live-set control view or a broader performance mode. Define display sizes, performance context, fail-safe/stop actions, operator roles, controller inputs, scene/setlist workflow, monitoring and recovery. The design must prioritise safe high-visibility status and reduced interaction during performance.

### 27.2 Connect

Clarify whether Connect means device pairing, network audio, collaborative sessions, integrations, remote control, set sharing or another specific function. Define trust/pairing, local vs internet, authentication, encryption, permissions, clock sync, latency budget, revoke/disconnect and offline fallback before implementation.

### 27.3 Video and karaoke

Potential scope: video library and playback, visual synchronisation to audio, transitions, output routing, lyric/karaoke timeline, microphone/input mix and display output. Require codec/licence review, actual decode/render pipeline, performance targets, metadata and rights controls. Do not put video UI into the DJ core until a dedicated architecture and UX brief is approved.

### 27.4 Lighting

Potential scope: DMX/Art-Net/sACN or supported hardware control, fixture profiles, scenes, cue timing, beat/phrase sync, blackout and emergency override. Validate official protocol specs, safe network behaviour, device discovery and latency. Never transmit unsafe/unbounded lighting commands from UI animation timers; use an explicit scheduler and fail-safe state.

## 28. Engineering and delivery methodology — mandatory vertical slice protocol

For every increment, Codex must work through the following stages. Do not jump straight from a one-line feature request into UI code.

### Stage A — Inspect and frame

- Reproduce or locate the target feature in source.
- Read requirements, ADRs, design assets, related tests and recent failure evidence.
- Determine actual existing state; do not reimplement completed work.
- Identify dependencies, owner decisions, risks and non-goals.
- Write testable acceptance criteria before implementation.

### Stage B — Design and contract

- Map UI components to domain models, commands/events, persistence and external capabilities.
- Check whether a current service/contract can be reused.
- Define states: initial, empty, loading, ready, active, disabled, failed, cancelled, stale, disconnected and recovery.
- Define data lifecycle, persistence, migration, undo and rollback.
- Record new ADRs for architecture, rights, security or persistence decisions.
- For Stitch-related work, complete §24 visual audit before modifying layout.

### Stage C — Implement the complete vertical slice

- Build actual domain logic and typed boundary first or alongside UI; do not leave fake data.
- Implement success and failure handling.
- Connect UI to authoritative service/engine/provider response.
- Include persistence and restart behaviour where required.
- Include cancellation, backpressure and recovery for long-running tasks.
- Keep changes narrowly scoped and preserve existing behaviour.

### Stage D — Verify at multiple layers

1. Formatting/static analysis.
2. Unit/domain tests (including failure cases).
3. Integration tests using real contracts/services where feasible.
4. Tauri desktop runtime test on the current build.
5. Hardware/provider test where capability requires it.
6. Accessibility and responsive checks.
7. Performance/stress test for high-frequency or resource-heavy paths.
8. Exact-head CI check on all required platforms.

### Stage E — Document and commit

- Update project status, acceptance matrix, verification evidence, design implementation map and dependency/licence docs as relevant.
- Include exact commit, command output/exit codes, environment, screenshots, fixture IDs and run links.
- Separate old/historical evidence from new reproduced evidence.
- Commit only focused, reviewed changes. Push normally when branch safety permits. Merge routine changes through the normal PR process only after required independent review and exact-head CI pass, as delegated in §38.

### Stage F — Report truthfully

The report must state completed, deferred, failed, blocked, not run and owner-acceptance items. Do not say “done” when the current feature's acceptance tests are incomplete.

## 29. Historical immediate priority — 12 December 2026

> **Historical execution snapshot:** The priorities below preserve the 12 December sequence and its Package 1/2 approval gates. The founder's 20 December autonomous mandate, recorded in §38, supersedes those execution-order and routine approval gates. Follow the mandate's Phase 0–10 sequence. Preserve accepted product scope, safety constraints, independent review, and milestone dependencies, including owner M1 acceptance before M2.

### Priority 1 — Reconcile current checkout and remote facts

- Inspect exact repository path, worktrees, branch, status, local/remote SHA, `main`, current feature PRs, commits, exact-head workflows and individual OS jobs.
- Read `AGENTS.md`, current requirements, ADRs, project status, acceptance matrix, verification evidence and design map.
- Confirm whether `6210e89` is still the branch head or has advanced.
- Preserve uncommitted owner work; never reset/clean.

### Priority 2 — Repair the documented Prettier issue

- Inspect the exact failing `docs/VERIFICATION_EVIDENCE.md` formatting diff from runs #73/#74.
- Use the repository-pinned formatter (`corepack pnpm exec prettier --write docs/VERIFICATION_EVIDENCE.md`, or current exact command if repo has changed).
- Update stale evidence in relevant docs so #73/#74 no longer appear in progress or green.
- Preserve the exact facts about `cross-spawn@7.1.2`, local JS advisory scan, Rust audit warnings, GLib notice and incomplete yanked-status checks.
- Run full `format:check` and then the complete applicable repository check suite using frozen lockfiles and pinned versions.
- Do not suppress the check, alter Prettier configuration or ignore the file.
- Commit/push the narrow fix and verify a new exact-head Windows/macOS/Ubuntu run. Only call CI green if all three platform jobs complete successfully on that exact SHA.

### Priority 3 — Complete Screen 04 phrase-map runtime acceptance

Use an isolated preview identity and app-data/catalog path. Never reuse the owner's personal production catalogue or alter personal files. Generate deterministic fixtures outside the repository. Keep decks stopped and do not start audio. Do not interact with the owner's unrelated open SAYT window or inject input if ownership of the desktop is uncertain.

In actual Tauri runtime, verify:

1. Add a valid phrase section; editor, section list/cards and waveform overlay agree.
2. Add a second non-overlapping section; both persist for the selected track.
3. Submit an overlapping range; the UI rejects it, explains the problem and preserves valid existing sections.
4. Submit a range outside duration and boundary cases (zero/start/end/negative/empty/inverted if input can represent them); verify exact validation.
5. Remove a section; the card and waveform region disappear and remain removed after restart.
6. Switch to a second track; sections are isolated by stable content identity.
7. Close and relaunch isolated preview using same app identity/catalog; verify persistence and track isolation.
8. Capture actual runtime at 1440×900, 1280×800, 800×700 and 480×700 (or current approved set) and audit clipping, overlap, horizontal overflow, scroll behaviour and usable control hit areas.

Existing BPM correction/grid checks at 1280×832 need not be repeated unless code changes or failures are discovered. Keep physical playback untested in this phrase map pass.

### Historical Priority 4 — Design evidence and independent audit (former founder-release gate)

- Codex produces an evidence bundle only: reference custody, runtime captures, factual measurements, token-reconciliation inputs, screen-to-destination inventory and clean-room research notes. Codex does not score design fidelity or change UI during this evidence phase.
- Claude independently audits the bundle and returns a P0–P3 severity-ranked gap report. The founder decides which findings become requirements.
- Only then does Codex implement one approved vertical slice, capture runtime evidence and return it for independent review before applying the pattern elsewhere.

### Priority 5 — Continue full product by dependency order

After the above evidence gates, continue with the accepted roadmap: M1/M2 reliability, local library/track preparation, Bridge, DJ performance depth, Studio, Stage/Connect briefs and implementation, appearance/onboarding, plugin/recording/video/connectivity expansion and signed release channels. Use the full milestone spec in the earlier sections, with later owner approvals recorded.

## 30. Required output for every future Codex handoff

Whenever Codex or Claude is asked to prepare a future implementation task prompt, the deliverable must be a complete standalone Markdown file (`.md`) with a descriptive filename. Do not provide only a terse chat prompt.

Every generated implementation brief must include:

1. Purpose and user problem.
2. Source-of-truth hierarchy and relevant approved design references.
3. Repository path discovery, branch/base SHA and worktree safety.
4. Current-state audit instructions.
5. Exact scope and explicit non-goals.
6. Domain model, data flow and command/provider contracts.
7. UI/UX and visual fidelity criteria, screen references, viewport and state coverage.
8. Detailed ordered implementation steps.
9. Data migration, persistence, error handling and rollback.
10. Security/privacy/licensing/provider requirements.
11. Unit, integration, end-to-end, runtime, accessibility, responsive and performance test plan.
12. Evidence/artifact capture requirements.
13. Commit/PR/push rules and no-merge boundary.
14. Acceptance checklist and stop conditions.
15. Expected final report structure.

The prompt must be specific enough that Codex can begin repository inspection and implementation without guessing the user's goal. If an owner decision blocks only part of the work, state the decision explicitly and continue independent safe work.

## 31. Codex implementation prompt — standing session directive

> **Execution precedence:** This dated standing directive is retained as historical context. The founder's later autonomous mandate linked in §38 controls current execution autonomy, routine approvals, PRs and merges where this text differs.

Read `SAYT_MOCHY_INSPIRED_UI_UX_DESIGN_DIRECTION.md` alongside this guide before any UI/UX implementation. Mochy is the primary premium UX reference; SAYT owns the theme; Stitch remains the specialist DJ/Studio layout reference.

Paste this directive when starting a Codex session and attach this complete guide:

> You are the sole implementation owner for SAYT. Read the complete `SAYT_CODEX_MASTER_IMPLEMENTATION_GUIDE.md` before acting; it is the standing product and engineering contract. The guide covers the complete product from DJ foundation through Music Hub, Bridge, Studio, Stage, Connect, hardware, plugins, video/lighting/karaoke exploration, update channels and long-term platform expansion. Do not narrow the vision to the next small feature.
>
> Begin with a fresh repository/worktree/branch/CI reality check and inspect `AGENTS.md`, ADRs, requirements, design references, acceptance matrix and verification evidence. Preserve all uncommitted work. Do not assume older commit hashes or paths are current. Do not create a parallel implementation worktree. Do not modify another checkout. Use the normal scoped PR and merge process after required review and exact-head CI pass. Never force-push, hard reset, destructively clean or delete owner work.
>
> The immediate order is the founder's current mandate §10, not the dated Priority 1–5 sequence in §29. Complete the current Phase 1 source, package and safe runtime work; leave physical M1 acceptance owner-only; then follow the accepted dependency order, including the owner M1 acceptance prerequisite for M2. Continue independent safe work without treating unavailable physical evidence as a product pass. Use the normal scoped PR process and required review/CI gates.
>
> Treat design fidelity as a first-class engineering requirement. Inspect the actual original Stitch PNGs at full scale, map each screen region to real components/contracts, compare Tauri runtime screenshots at matching dimensions, and correct composition, proportions, hierarchy, density, typography, spacing, panels, controls, state treatments and responsive layouts. Do not convert the references into generic dashboard cards. Keep the precision hardware visual language. A page rendering is not design acceptance.
>
> Implement full, functional vertical slices only. No fake tracks, BPM, key, waveform, meters, device status, provider status, playback state, export state or success toast. Every control must work, be accurately disabled with a reason, or be removed until functional. Keep audio callback safety absolute: no allocation/free, locks, I/O, logging, UI or Tauri IPC in the callback; no PCM through normal IPC; use bounded queues and explicit backpressure.
>
> For music providers, separate discovery, metadata, library import, playback, deck loading, mixing, caching, recording and export permissions. Learn product concepts from Mochy but do not copy GPL code or assume its sources are cleared for DJ performance. No YouTube private API scraping, stream extraction, ad blocking, DRM bypass or unauthorised caching. Store provenance and per-operation eligibility. A provider that only permits catalogue/player use must never be routed to a DJ deck.
>
> Keep milestones and PRs focused and reviewable. Run pinned/frozen verification, tests and runtime checks. Check Windows/macOS/Ubuntu CI on the exact latest commit; queued/running/partial runs are not green. Update the status, feature matrix, design map, ADRs, dependency/licence register and evidence as appropriate. Follow the current autonomous mandate for routine PR/merge decisions after all required CI, independent review and product gates pass; founder acceptance remains separate.
>
> Continue implementing safe, unblocked work in this session after planning. At the end, report exact repository, branch, base/head SHA, worktree status, commits, changed files, commands and exit codes, automated/integration/runtime/hardware/provider results, screenshots/evidence, CI run and per-platform state, known issues, deferred scope, owner gates and the single next highest-value step. Distinguish fact, inference and unknown. Do not report completion beyond the evidence.

## 32. Final authority and product completion

This guide defines the long-range product and engineering standards. It is not an instruction to implement every capability immediately, nor to create one giant feature branch. Codex must sequence scope by dependencies, risk and acceptance evidence. The founder retains product and acceptance authority, including core-scope changes, provider/legal permissions, project licensing, major architecture and production release. The later autonomous mandate delegates routine engineering, pull-request, review-follow-up, merge and packaging decisions to Codex when their required gates pass; a code merge does not by itself mean the founder accepted a milestone or release.

The product is complete only when every accepted capability in this guide and every later founder-approved Stitch design/specification is implemented end-to-end, tested, documented and released with evidence. Until then SAYT remains **IN PROGRESS**, with granular status per feature and milestone.

**North star:** build the professional creative environment the references and product vision promise; preserve the breadth of ambition; make every interaction real; and prove that the system works under actual use.

---

## 33. V2 change log

**Version 2.0.0 — 12 December 2026**

This continuation adds and clarifies:

- Founder-requested Claude/ChatGPT/Codex collaboration while retaining Codex as sole implementation owner.
- Resolution of the historical checkout-path discrepancy through inspect-before-use rules.
- Latest known December 12 repository/CI/Screen 04 snapshot, explicitly labelled stale until revalidated.
- A comprehensive DJ capability inventory including deck topology, scratching, MIDI/HID, DVS, Automix, FX, sampler, routing, recording and library preparation.
- A dedicated Music Hub architecture inspired by Mochy's modular source routing and track matching, with explicit licence and provider rights boundaries.
- Stable/beta/nightly signed updater guidance for Tauri.
- A rigorous Stitch-to-runtime design translation and visual acceptance workflow in direct response to the owner's design-fidelity concerns.
- Cross-subsystem architecture, Studio, Stage, Connect, video/karaoke/lighting and expanded vertical-slice process.
- A strict requirement that future implementation handoffs be complete standalone Markdown files.
- The current immediate Codex priority sequence and a reusable session directive.

The v1.1 content above is retained as historical and foundational specification. This v2 continuation governs later conflicts and current execution order.

## 34. Reference sources for external systems and policy-sensitive integrations

These are primary starting points, not a substitute for rechecking the live terms before shipping an integration. Codex must record the date checked, exact policy text/section, provider capabilities approved and any written permission supplied by the owner.

- **Mochy source-repository link (historical provenance only):** https://github.com/realidkroo/Mochy-Music — do not inspect source code, repository trees, commits or issues. Historical licence observations are not current verification or reuse permission.
- **Mochy public release metadata:** https://github.com/realidkroo/Mochy-Music/releases — the later founder mandate permits this page for release metadata only. Do not inspect or download source code/assets; follow §35.6.
- **Mochy official wiki:** https://mochy.fun/wiki/ — product behaviour and documented module/source workflows. Documentation is not proof that a third-party provider grants SAYT DJ rights.
- **Mochy official site:** https://mochy.fun/ — public feature and distribution statements; verify dates/version.
- **YouTube API Services Developer Policies:** https://developers.google.com/youtube/terms/developer-policies — review audiovisual content storage, player integrity, ads, background playback, data access and restrictions before any YouTube feature. Policy restrictions may change; re-read before implementation/release.
- **YouTube API policy compliance guide:** https://developers.google.com/youtube/terms/developer-policies-guide — examples of compliant standard player use and prohibited audio/video separation, downloads and background playback.
- **Tauri v2 updater plugin:** https://v2.tauri.app/plugin/updater/ — signed updater requirements, public/private key handling, artifact configuration and endpoint format.
- **Serato DJ Pro feature reference:** https://serato.com/dj/pro — useful high-level benchmark for the breadth of professional DJ workflows and supported integrations. Do not copy their code, assets, UI, brand or proprietary protocols.

Competitor research should be used to build a capability checklist and understand user expectations, not to clone an interface. For each competitor claim, prefer its current official documentation. Use community reports only as supplementary evidence and label them accordingly.

## 35. Founder-approved Mochy-inspired UI/UX direction (12 December 2026)

The founder has explicitly directed that SAYT's UI/UX should follow Mochy very closely in its premium feel, navigation, content hierarchy, browsing, Library, persistent mini-player, immersive Now Playing, settings/customisation, transitions, layering and interaction polish — but with SAYT's own brand, theme, palette, typography, icons, product semantics and DJ/Studio capabilities. This is a primary product/design decision, not a casual inspiration note.

Read the companion document `SAYT_MOCHY_INSPIRED_UI_UX_DESIGN_DIRECTION.md` in full. It records the research, the roles of Mochy vs Stitch vs SAYT brand, the desktop IA, global-player/deck separation, page-specific guidance, clean-room boundaries, design review workflow, screenshot acceptance and a ready-to-use Codex directive. Keep it alongside this master guide and update it through versioned decisions; routine implementation within the accepted direction follows §38.

### 35.1 Binding interpretation

- **Mochy is the primary UX/premium-finish reference** for app shell, Home, Search/Discover, Library, Music Hub browsing, global player, contextual surfaces, settings, appearance customisation, motion and overall coherence.
- **SAYT's own brand is the visual identity authority.** Do not simply recolour Mochy. Use original SAYT assets, typography, semantic colours, iconography, labels and content. Existing colour values remain provisional until the exact Stitch PNGs and runtime are reconciled.
- **Stitch remains the specialist-workspace reference** for the functional composition and hardware language of DJ and Studio screens. Bring those layouts to Mochy-level quality without turning a professional mixer/workspace into a consumer streaming layout.
- Distinguish the global preview/listening player from Deck A/B and future DJ decks. A result being searchable or previewable does not imply it is eligible for deck loading, caching, recording or export.
- The visual source of truth is the actual Tauri runtime at matching viewport/DPI, compared with approved references. Vite-only screenshots are not desktop runtime acceptance.
- Claude independently audits the capture bundle; Codex implements and prepares evidence but is not the sole judge of its own design translation.

### 35.2 Current Mochy research caveat

The 12 December 2026 research record described the official Mochy site as calling its desktop application alpha and recorded a paused-development statement from historical repository research. These are dated observations, not current stability claims. Historical licence notes are not current verification or reuse permission. Mochy is a UX reference, not an architecture or reliability benchmark. Implement clean-room from permitted public-facing materials using SAYT's React/TypeScript/Tauri/Rust architecture; do not inspect or copy Mochy source, shaders, logo, illustrations, artwork, icons or branded player themes.

### 35.3 Required design workflow

During the Mochy-inspired design work in the autonomous mandate's Phase 9, Codex prepares and updates the evidence bundle alongside focused implementation slices: reference custody, actual Tauri captures, factual measurements, token-reconciliation inputs, screen-to-destination inventory and clean-room research notes. Normal design choices inside the accepted direction are delegated; no Package 1/2 founder release is required. Codex does not score its own design fidelity. Claude, or an independent read-only Codex reviewer when Claude is unavailable, reviews the evidence and implementation. The founder retains final product/milestone acceptance and decides any proposal that changes accepted scope, product meaning, data ownership, provider rights, licensing or safety. `docs/DESIGN_AUDIT_EVIDENCE.md` contains factual measurements; any independent scoring/report is attributed to its actual reviewer. Implement one slice, capture runtime evidence and address blocking review findings before applying the pattern broadly.

### 35.4 Information architecture and first-slice scope

| Stitch screen                   | Destination | Entry                                                           |
| ------------------------------- | ----------- | --------------------------------------------------------------- |
| 01 DJ Live Performance          | DJ          | Primary destination                                             |
| 07A Effects Rack, 07B Sampler   | DJ          | Panels or tabs inside DJ                                        |
| 04 Track Preparation            | Contextual  | Library row or deck “Prepare” action; not a primary destination |
| 02 Music Library Manager        | Library     | “Manage” view; Library browse is the default landing            |
| 03 Playlist & Collection Bridge | Library     | Bridge/Import section; deferred to M4                           |
| 05 Audio & Device Settings      | Settings    | Category within Settings                                        |
| 06 Appearance & Customisation   | Settings    | Category within Settings                                        |
| 08A–08D-B Studio                | Studio      | Sub-workspaces when implemented                                 |
| Home, Search/Discover           | Deferred    | Not in the first slice                                          |

Settings has one consistent entry point in every workspace. Stage and Connect remain absent until defined and implemented. Omit unimplemented destinations from primary navigation; if shown, disable them with a precise reason. This is the delegated truthful-state default under the autonomous mandate.

### 35.5 Global preview player gate

- The global listening/preview player is separate from Deck A/B and must never share deck transport state.
- It is hidden in DJ and Studio and is not built, wired or exposed in the first slice.
- Before future implementation, an ADR must define output routing, isolation from the master bus, interaction with playing decks, cue-bus availability, device selection, decode/resource budgets, hotkey ownership and failure behaviour.
- Until a cue/preview bus exists, preview audio must not reach the master output. The mini-player, immersive player, lyrics and artwork-ambient backgrounds are deferred from the first slice.

### 35.6 Clean-room protocol

1. Permitted inputs: the official Mochy website and wiki, official public product images, official GitHub Releases metadata only, and screen recordings supplied by the founder. Record each URL, access date and observation. Do not inspect repository trees, commits, issues or source assets.
2. Codex must not read, clone, search or quote Mochy's Android or Desktop source code. Historical inspection noted in the companion direction is not repeated by implementers.
3. Do not copy Mochy source, shaders, icons, logo, illustrations, artwork, microcopy, theme implementations or screenshots into SAYT, its repository, tests or documentation. Link reference images or keep them outside the repository.
4. Describe behaviours in SAYT's own words; do not transcribe Mochy copy.
5. Do not imply affiliation, endorsement or compatibility.
6. This is an engineering control, not legal advice. Matching a distinctive composition or reusing material requires qualified legal review and an explicit founder decision.

### 35.7 First UI slice and explicit deferrals

**Original first-slice scope (retained as a focused implementation increment under mandate Phase 9; no separate founder release is required):**

- Design-token layer reconciled against the Stitch references and runtime, motion tokens after profiling, and an accessibility baseline.
- `AppShell`, navigation rail, workspace header, consistent overlay/menu primitives, native Windows window chrome, and platform-truthful labels and shortcut glyphs.
- Library browse view (collections/tiles/filters only where real data exists) with the existing dense Manage view preserved.
- Settings shell with search and categories hosting existing settings content.
- Truthful empty, loading, error and disabled-with-reason states for the above.
- DJ workspace hosted inside the new shell without changing its Stitch composition; chrome reduction is a logged deviation requiring approval.

**Deferred from this first increment, not removed from accepted product scope:** Home, Search/Discover destinations, mini-player, immersive player, lyrics, artwork-derived ambient backgrounds, provider-driven content, Studio shell redesign beyond inheriting the shell, and accent customisation beyond the accepted theme direction. Continue these in the sequence defined by the autonomous mandate. The global-player routing ADR and cue/preview-bus isolation gate remain mandatory before any global player is exposed in DJ or Studio.

**Fixed semantics:** Deck A and Deck B identity colours remain fixed across every theme (working default). Warning, error/clipping and focus semantics remain distinct. Blur/ambient effects are excluded from dense specialist surfaces (mixer, decks, Studio editors) and require a measured performance budget and a low-performance fallback elsewhere.

### 35.8 Acceptance

SAYT does not meet this direction through a palette change alone. Acceptance requires coherent navigation, real-data Home/Search/Library, clear global player/deck semantics, immersive full player, searchable organised settings, original and accessible theme, consistent and performant motion, truthful empty/loading/offline/error/disabled/success states, specialist DJ/Studio functionality, actual Tauri screenshot comparison and independent Claude/founder review.

## 36. V2.1 change log

**Version 2.1.0 — 12 December 2026**

This update records the founder's explicit decision to make Mochy the primary reference for SAYT's premium UI/UX and interaction quality, expressed through SAYT's own identity. It adds `SAYT_MOCHY_INSPIRED_UI_UX_DESIGN_DIRECTION.md` as a required companion specification, formalises the Mochy/SAYT/Stitch reference hierarchy, separates global preview/listening playback from DJ deck state, requires an independent Claude screenshot audit, and adds clean-room/IP boundaries and page-specific acceptance criteria.

The product vision and technical architecture remain intact. This is a design-direction update, not a reduction or replacement of the DJ, Music Hub, Bridge, Studio, Stage, Connect or future platform scope.

## 37. V2.1.1 governance amendment

**Version 2.1.1 — 17 December 2026**

Applied the founder-approved Governance Amendment v2.1.1 to the authority hierarchy, specialist-workspace visual rules, design-evidence workflow and Mochy direction. Added the information-architecture mapping, global preview-player safety gate, clean-room protocol, first-slice scope and explicit deferrals. No long-range product scope was removed.

## 38. V2.1.2 autonomous execution mandate alignment

**Version 2.1.2 — 20 December 2026**

The founder's later [`SAYT_FULL_AUTONOMOUS_PRODUCT_IMPLEMENTATION_PROMPT.md`](SAYT_FULL_AUTONOMOUS_PRODUCT_IMPLEMENTATION_PROMPT.md), prepared and adopted on 20 December 2026, controls execution autonomy, prioritisation, routine pull requests, merges, testing and packaging. It supersedes historical Package 1/2 release gates and approval requirements for ordinary design and engineering decisions. The earlier guides and accepted requirements remain authoritative for product scope, architecture, design intent, technical constraints and dependency order. Accordingly, owner M1 acceptance remains a prerequisite for M2; completion of Phase 1 tasks does not itself unlock Phase 2. Physical evidence is owner-only, so continue independent Phase 1 work without claiming M1 acceptance. Source-code repositories remain outside the clean-room boundary; use the direct [official Mochy Android Releases page](https://github.com/realidkroo/Mochy-Music/releases) for public release metadata only. Do not follow the mandate's repository-root reference or inspect source, commits, issues, repository trees or source assets. The founder retains final product and acceptance authority. Device power/session safety, data preservation, legal/licensing boundaries, audio-thread invariants, exact-head CI and independent review remain binding.

## 39. V2.1.3 review corrections

**Version 2.1.3 — 20 December 2026**

Made the retained owner M1 acceptance prerequisite explicit at the autonomous Phase 1-to-Phase 2 handoff. Restricted permitted Mochy GitHub research to the direct Releases page and release metadata. Confirmed that original-PNG sampling and semantic token reconciliation are routine delegated Phase 9 work, with escalation reserved for material changes to accepted brand meaning. The adopted mandate source remains preserved unchanged.

## 40. V2.1.4 M1 stable output-device identity

**Version 2.1.4 — 20 December 2026**

M1 output-device choices now use CPAL stable device identifiers rather than current enumeration positions. The implementation upgrades the exact CPAL pin, resolves selection through the host's ID lookup, and covers list reordering and unavailable IDs with automated tests. The accepted Rust/CPAL architecture and callback boundary remain in place. Physical endpoint selection, reconnection and output behavior remain open M1 evidence gates; founder M1 acceptance remains required before M2.
