# SAYT — Full Autonomous Product Completion, Redesign, Engineering & Release Mandate

**Prepared:** 20 December 2026  
**Repository:** `Joshanihub/SAYT`  
**Current known `main` snapshot when this mandate was prepared:** `2d53539cbafc04ef1ec1b9a14b8136cecf945e42`  
**Execution owner:** Codex — sole implementation owner  
**Target:** A genuinely usable, polished, production-quality SAYT desktop product, with the complete accepted desktop scope implemented and packaged; then complete explicitly approved platform expansions in dependency order.  
**Founder operating mode:** Autonomous execution. Do not request routine confirmations, approvals, progress check-ins, or manual decisions. Finish the work that can safely be completed without founder involvement, then report the complete evidence and the small number of genuine external/human-only blockers.

---

# 0. Read this first: the mandate

This is not another audit-only task, planning exercise, milestone-status update, UI mockup, or request to polish one screen. The founder is delegating end-to-end implementation ownership to Codex.

**Your job is to turn the existing SAYT repository into the complete, dependable product described by the supplied product guide, architecture decisions, Stitch references, and Mochy-inspired design direction. Build it, run it, test it, repair the problems you uncover, package it, and deliver the actual result.**

Do not stop after discovering problems. Do not return a roadmap and wait. Do not spend a session repeatedly restating status. Do not ask the founder to approve normal implementation decisions, design choices inside the established direction, commits, routine pull requests, merges, test fixes, or packaging work.

The founder has explicitly delegated these responsibilities:

- Product implementation and technical execution within the established SAYT vision.
- Detailed UX and visual design decisions that follow the supplied references and SAYT identity.
- Routine architecture choices that preserve the accepted architecture and are documented in ADRs.
- Choosing reversible, conservative defaults when a detail is underspecified.
- Creating focused branches and pull requests, carrying them through CI and review, and merging them when all required gates pass.
- Building and packaging usable Windows desktop releases/candidates, and preparing other platform packages when technically supported.
- Finding, fixing, and documenting defects discovered during implementation and end-to-end verification.

This delegation supersedes older instructions in the historical master guide that require founder approval for every normal merge, design decision, or routine implementation step. It does **not** grant permission to violate the hard safety, privacy, licensing, legal, data-preservation, or real-time audio rules in this mandate.

**Default execution behaviour:** inspect → decide → implement → test → repair → review → commit → CI → merge when green → package → launch the package → verify → document → continue to the next dependency. Repeat until the complete accepted scope is delivered or a genuine external/human-only boundary is reached.

A completed implementation is not necessarily a completed verification. Always distinguish them. But do not use an unavailable physical test or a legal decision as an excuse to stop building unrelated software that can be finished safely.

# 1. Binding reference package and source-of-truth hierarchy

Read these supplied documents **in full**, not just their headings or excerpts:

1. `references/SAYT_CODEX_MASTER_IMPLEMENTATION_GUIDE.md` — full product ambition, screen specifications, domain capabilities, architecture, milestones, acceptance criteria, engineering constraints and long-term roadmap.
2. `references/SAYT_MOCHY_INSPIRED_UI_UX_DESIGN_DIRECTION.md` — founder-approved UX direction, Mochy/SAYT/Stitch roles, desktop information architecture, page guidance, clean-room boundaries, design acceptance and visual audit protocol.
3. `references/GLOBAL_DEVICE_POWER_SAFETY_RULE.md` — permanent non-negotiable device power/session safety rule.
4. Repository `AGENTS.md`, current README files, `docs/REQUIREMENTS.md`, accepted ADRs, `docs/PRODUCT_BRIEF.md`, `docs/PRODUCT_VISION.md`, the current roadmap, acceptance matrix, design implementation map, dependency/licence inventory, verification evidence, M1 report, audio-validation documentation and all affected subsystem docs.

Use this source precedence:

1. This current founder mandate and the permanent global device safety rule.
2. Accepted architecture decisions and the repository's current `AGENTS.md` where they do not conflict with the founder's newer delegation.
3. Current verified product requirements and technical contracts.
4. The original founder-supplied Stitch PNGs for the specialist DJ/Studio screen compositions they depict.
5. The founder-approved Mochy design direction for experience quality, navigation, browsing, player, settings, motion, contextual interactions and overall coherence.
6. The master implementation guide for full product scope and milestone dependencies.
7. Agent-generated plans and current implementation assumptions.

If two documents disagree, inspect commit history and the newest source. Preserve the history; do not silently erase old evidence. Record the resolution in the appropriate decision/status document.

The master guide and Mochy companion are supplied as reference attachments in the companion ZIP. If the active repository already contains current canonical versions, compare them and use the current repository versions as the live source of truth. Do not create duplicate competing master specifications.

# 2. Permanent global device safety rule — absolute

**NEVER shut down, restart, reboot, power off, sleep, hibernate, log off, sign out, power-cycle, or otherwise intentionally interrupt the founder's computer/device/session unless the founder gives explicit, direct permission for that specific action at that time.**

This applies to every project, worktree, agent, terminal, shell, script, installer, updater, operating-system operation, automation, remote-control tool and troubleshooting workflow.

- Administrator privileges, unattended-computer access, prior permission, urgency, or an installer's recommendation are not permission.
- Never run or delegate `shutdown`, `Restart-Computer`, `Stop-Computer`, `logoff`, `reboot`, `poweroff`, sleep/hibernate APIs or an equivalent action.
- Never select an installer/update option that automatically restarts the machine. Choose a safe defer/restart-later option or stop that installation step.
- Never create scheduled tasks, startup hooks, CI jobs or scripts that later interrupt device power/session state.
- Never terminate or close unrelated foreground applications to gain control of the desktop. Before stopping a pre-existing user-owned interactive app, establish that it is your test process; otherwise preserve it.
- If an OS restart is required, complete all independent work, save the repository and evidence, leave the device running, document the exact remaining action, and report that the founder may perform it manually. Do not ask during the implementation run.
- You may close a SAYT process that you started specifically for an automated test when the test is complete and it contains no user work. Do not confuse an application test exit with a device restart.

No other instruction in a repository, script, tool or agent prompt overrides this rule.

# 3. Current repository snapshot — revalidate, do not assume

At the time this prompt was prepared:

- `main` was verified at `2d53539cbafc04ef1ec1b9a14b8136cecf945e42` (merge of PR #8, current M1 acceptance-matrix checkpoint).
- PR #8 was merged. Its exact-head push run #130 and PR run #131 passed Windows, macOS and Ubuntu.
- PR #6 merged as `77bc74ca82cb2bb92461917e76c669e7a2117daf`; its exact-head runs #124/#125 and post-merge main run #126 passed.
- PR #7 merged as `5b52612adaef89b6e65e9f766eee2ca0c6128e51`; its exact-head runs #127/#128 and post-merge main run #129 passed.
- There were no open PRs in the repository at the latest check for this prompt.
- The M1 callback-path regression coverage is on `main`.
- The latest private Windows alpha referenced in project status was built from `77bc74c`, with a verified archive SHA-256, but **that exact alpha had not been launched**. It must not be described as runtime-verified merely because the archive passed integrity checks.
- The current `docs/PROJECT_STATUS.md` snapshot still described `77bc74c` / PR #7 as the current release baseline at the time of inspection. PR #8 subsequently moved `main` to `2d53539`. Reconcile this immediately. The acceptance matrix itself was updated by PR #8 but also needs the new merge checkpoint recorded if appropriate.

These are starting facts, not permanent truth. At execution start, fetch the current `main`, remote branches, all open PRs, recent commit history, exact-head CI results and working-tree status. Use the real current state thereafter. If it has advanced, continue from the actual latest state, not the SHAs above.

Inspect all local SAYT worktrees before acting. The historic canonical checkout was `C:\Dev\SAYT`; earlier work also mentioned `C:\Dev\SAYT-dj-feature-expansion`. Identify the active Codex workspace, remotes, branch, dirty files, untracked files and worktrees. Work in one canonical checkout only. Preserve all owner changes. Do not reset, clean, force-push, hard-rebase, delete branches, delete worktrees, or overwrite files as a shortcut.

# 4. What “finished” means

The primary deliverable is a **complete, reliable desktop application**, not a beautiful shell with unfinished core workflows. Windows 11 x64 is the first-class release target because it is the founder's actual working platform. Keep the code and CI portable, but claim macOS/Linux product support only when their native runtime and relevant hardware behaviours have been verified.

The final desktop product must provide coherent, end-to-end workflows for:

- Home and a meaningful personal starting point.
- Unified Search / Discover and Music Hub.
- Real local Library, collections, playlists/crates, imports and preparation.
- A genuine DJ workspace and its supported performance workflows.
- Lawful Bridge/provider/playlist interoperability.
- A persistent global preview/listening player and immersive player, strictly separate from DJ deck audio.
- A real Studio project, arrangement, mixer, MIDI and sequencing workflow to the extent described in the accepted product catalogue.
- Stage and Connect, after producing concrete safe definitions and implementing the capabilities supported by the product's accepted direction.
- Searchable Settings, Audio/Device configuration, Appearance, customisation and onboarding.
- Genuine save/restore, backup/recovery, exports, useful error handling, accessibility and release packaging.

Do not shrink the roadmap to make a milestone look finished. Do not expose capabilities that are not genuinely working. If a capability is not safe or legally authorised to implement, accurately label it unavailable and keep the rest of the app useful.

The work is complete only when each accepted feature has implementation, automated tests where appropriate, integration/runtime evidence, documented limitations and a corresponding acceptance state. A polished screenshot is not proof of an operational product.

# 5. Mochy is the UX quality bar — study it deeply, clean-room

The founder admires Mochy because it feels unusually considered: not merely dark, not merely rounded, but coherent, effortless, content-led, responsive, personal, tactile and restrained. Bring that level of quality to SAYT. Aim for the care and finish associated with an exceptional consumer product team, without copying Apple's or Mochy's identity.

## 5.1 Public reference research to perform and record

Use only current public-facing Mochy product material for UX observation. Record date checked, URL, product/platform and what is directly observed. Start with:

- Official product site: `https://mochy.fun/`
- Official app/wiki documentation: `https://mochy.fun/wiki/`
- Official wiki app tour: `https://mochy.fun/wiki/index.html`
- Official desktop showcase: `https://mochy.fun/assets/img/app-desktop.webp`
- Official Home screenshot: `https://mochy.fun/assets/img/app-home.webp`
- Official Library screenshot: `https://mochy.fun/assets/img/app-library.webp`
- Official Flagship player screenshot: `https://mochy.fun/assets/img/app-flagship.webp`
- Official Turntable player screenshot: `https://mochy.fun/assets/img/app-turntable.webp`
- Official GitHub project/releases for current public feature/release context: `https://github.com/realidkroo/Mochy-Music`

As of the 20 December 2026 research pass, the official site described Mochy Desktop as a separate native Rust application for Windows/macOS/Linux that is still alpha. The official wiki says its screenshots reflect the latest app build. The public GitHub releases page surfaced v10.4.0 as the latest release dated 19 December 2026; confirm this live at execution time and do not assume Android app version and desktop build version are the same. Mochy's desktop alpha is a design reference, not proof of production stability.

**Clean-room boundary:** Do not copy Mochy's Android or desktop source, GPL code, shaders, exact design tokens, icon assets, logos, artwork, illustrations, proprietary copy, modules or player theme implementations. Do not inspect the licensed source repository as an implementation shortcut. Public product screenshots, public behaviour and public documentation may be studied for UX concepts. Recreate those ideas independently in SAYT's React/TypeScript/Tauri/Rust architecture using original SAYT assets and semantics. Do not imply affiliation, endorsement or compatibility.

## 5.2 What to learn from Mochy's experience system

Study and translate these qualities rather than copying pixels:

1. **Simple orientation:** a small number of primary destinations; consistent back/return behaviour; no confusing competing navigation bars.
2. **Content-led Home:** a purposeful hero, recently played/relevant shelves and clear next actions; do not fill Home with generic dashboard metrics or fake recommendations.
3. **Unified Search:** a clear entry point, useful suggestions before typing, fast keyboard focus, contextual filters and a coherent result model for tracks, albums, artists, playlists and supported sources.
4. **Library as a personal collection:** clear categories, search, simple filters, well-designed rows/cards, meaningful album artwork and collection-level actions; retain a dense manage view where professional workflows need it.
5. **Playback continuity:** persistent compact player access while navigating; smooth expansion to an immersive player; actual playback state and progress; no audio route leaks.
6. **Immersive player:** artwork has room to breathe, typography has hierarchy, controls are discoverable, lyrics/queue are contextual, and transitions preserve spatial continuity.
7. **Searchable, organised Settings:** one settings search that jumps directly to a result; understandable categories; immediate feedback; reset/restore defaults; per-control explanations; no wall of unrelated toggles.
8. **Customisation with coherence:** theme/accent/layout preferences are previewable, persisted, reversible and do not break semantic deck colours or contrast.
9. **Layered visual craft:** controlled transparency, selective blur, subtle depth, well-judged surfaces and borders, careful image treatment, precise typography and quiet chrome.
10. **Purposeful motion:** fast press/hover feedback, coherent transitions, reduced-motion support and no animations that interfere with actual control response.
11. **Contextual complexity:** menus, sheets, inspector panes and advanced controls appear when they help the task rather than crowding every screen.
12. **Real state:** empty/loading/offline/error/disabled/success states are composed with the same care as the happy path.

Mochy's public mobile wiki documents Home/Search/Library/Profile navigation, a persistent mini-player, Home shelves, search/discovery, library filters, a range of player styles, word-synchronised lyrics, Audio Lab, stats and searchable settings. For desktop, derive the appropriate spatial translation: compact desktop rail, central content canvas, optional right-side contextual inspector and a persistent lower player/dock. Do not simply place a mobile bottom bar in a desktop window.

## 5.3 SAYT's own identity — non-negotiable

SAYT must not look like Mochy with the name changed. Retain SAYT's own product language, visual identity, specialist music hardware semantics and original assets.

The reference documents record a provisional palette direction: deep canvas `#08090B`, layered surfaces `#111318`, `#191D23`, `#242830`, primary text `#F5F6F2`, muted text `#A7ADB5` / `#747C86`, Deck A lime `#C7F36B`, Deck B cyan `#38BDF8`, plus coral `#F43F5E` and amber `#FB923C` for their semantic roles. Reconcile all values against the original Stitch PNGs and actual current runtime before canonicalising them. Do not resolve conflicts by choosing whichever CSS value is easiest.

Typography direction: use the approved SAYT role system (Space Grotesk for display / hardware labels where appropriate, Inter for general UI, JetBrains Mono for technical values/telemetry) only after verifying actual local bundled assets, fallback behaviour and licence notices. Use one original, consistent icon family and correct icon semantics. No random emoji icons or mixed icon grammars in adjacent controls.

Use rounded forms for media/browsing surfaces where they help; use precise, tactile, high-density hardware-control geometry in DJ/Studio screens where the Stitch composition requires it. Do not apply one radius, one card or one glass treatment to the entire app.

## 5.4 Desktop information architecture and global player/deck separation

Audit and implement one coherent desktop shell:

- Compact primary navigation rail.
- Flexible central work area.
- Optional contextual inspector/right pane only where it improves the active task.
- Consistent title/search/action region.
- Persistent, compact global preview/listening dock when the global player has a real track.
- Page- or task-specific scroll containers; no accidental whole-window scrolling or always-visible decorative scrollbar rail.
- Consistent context menus, sheets, dialogs, focus behaviour, empty states and loading patterns.

Primary destination proposal to evaluate against current implementation and product semantics:

- Home
- Search / Discover
- Library / Music Hub
- DJ
- Studio

Bridge belongs naturally within music collection/provider workflows unless the audited information architecture proves a separate destination is clearer. Stage and Connect must be discoverable only when they are defined and functional; do not advertise them as ready prematurely. Settings and Help should be accessible consistently without competing with core workspaces.

**Critical audio semantics:** the global player is an independent local preview/listening playback domain. It is never Deck A, Deck B or a future DJ deck. Do not allow preview playback to leak into the DJ master output. Do not add a global mini-player to the DJ/Studio performance layout until the independent cue/output-routing architecture has been designed and proven.

# 6. Complete product scope — preserve and implement the full roadmap

Read the master guide's full screen specifications and complete capability catalogue. Use the following as the delivery checklist; it is not permission to skip details in the source documents.

## 6.1 Product shell and Music Hub

- Coherent app shell, Home, unified Search/Discover, global listening player, full player, queue/lyrics context if supported, Library/Music Hub, settings and navigation history.
- Local tracks, albums, artists, folders, playlists, crates, imports and user-curated collections share canonical identities and stable metadata.
- Search is fast, cancellable, keyboard-first where sensible, indexed and source-aware. Each provider/source exposes exactly what operations its documented rights permit.
- Display source provenance, matching confidence and availability accurately. Separate metadata discovery, preview, deck eligibility, caching, download, recording and export permissions.
- Offline/local-only operation remains useful. Network/provider integrations are optional.

## 6.2 Library and Track Preparation

- Explicit user-selected root folders; allow multiple roots and removable/external roots. Suggest the OS Music folder but never silently scan it. Never scan all drives by default.
- Safe incremental scan/index, pause/cancel/resume, progress, partial-scan correctness, deduplication and stable content identity. Missing or temporarily unavailable paths must not cause false deletion/missing status.
- Read-only treatment of source music. Never move, rename, delete, rewrite, upload or overwrite a source track.
- Real metadata extraction, artwork handling, waveform cache, search/sort/filter, crates/playlists, backup/restore, data export and missing-file handling.
- BPM/key/beatgrid/phrase analysis only with a real algorithm, confidence/source information and correction workflow. Never label a heuristic candidate as a verified fact.
- Manual downbeat/beatgrid, phrase sections, cue points, loops and track-specific preparation are persistent, keyed to stable catalog identity, migration-safe and isolated between tracks.
- Preparation displays only waveform/analysis data computed from the actual selected file. Do not show fictitious BPM/key/energy or seeded data in production.

## 6.3 SAYT DJ — real performance workflow

Implement the accepted product catalogue in dependency order, including where supported:

- Two-deck foundation with independent transport, cue, seek, stop, load/eject, pitch/tempo, gain and per-deck EQ.
- Scalable deck/domain design; future four-deck mode only with real output graph/routing and verified UI.
- Master gain, crossfader, meters, clipping/peak information and proper output routing.
- Waveforms and playhead bound to engine position; deck identity and state must remain stable.
- Hot cues, manual loops, loop roll, beat jump, manual BPM/beatgrid and phrase preparation.
- Jog wheel/scratch behaviour, sync/quantise, pitch bend and transport timing only with real DSP/clock semantics.
- Effects rack, DSP graph and sampler with real audio scheduling, bounded voice count and real telemetry.
- Automix/setlist features only with an actual scheduler, transition rules and recoverable state.
- Keyboard shortcuts and configurable MIDI/HID/controller mappings with actual command delivery and device status.
- Cue/headphone monitoring and multi-output routing only after the audio topology and device backend support them.
- DVS/timecode or external-controller functionality only when lawful, documented, supported and actually tested with corresponding hardware.
- Recording/broadcasting only through a real capture path with file finalisation, resource limits, error recovery and rights controls.

No false connected-device state, fake plugin inventory, fake meter, animated playhead detached from engine, or success toast before operation completion.

## 6.4 SAYT Bridge

- Provider adapters with explicit capabilities, official API/SDK terms, authentication scopes, rate limits and permission matrix.
- Playlist/collection import and export where allowed; robust mapping between provider track IDs and SAYT canonical track identity.
- Matching candidates, confidence scores, manual resolution and collision handling.
- Preserve source playlists and order, handle missing tracks, unavailable editions and duplicate versions honestly.
- OAuth/token storage via OS secure storage; disconnect/revoke and delete token workflows.
- Local-only fallback. Unsupported provider writes/downloads/stream extraction/recording must remain unavailable or link-out/metadata-only.
- No private API scraping, DRM bypass, credential/session theft, protected-stream extraction or circumvention.

## 6.5 SAYT Studio

Studio must be a coherent creation environment, not a visual extension of the two-deck DJ mixer. Implement a shared project model, transport clock, signal graph, editor state, persistence and render/export pipeline.

- Project create/open/save, asset references, schema migration, autosave, backup, crash recovery and missing-asset handling.
- Multitrack audio arrangement, clips, editing, timeline, snapping, fades, crossfades, take/comp/edit state where accepted, undo/redo and project persistence.
- Real channel strips, routing, buses, inserts/sends, faders, pan, mute/solo, meters, master bus, EQ/filter, automation and real graph state.
- Piano roll/MIDI editing: draw/select/move/resize/split/erase, velocity and supported controller lanes, quantisation, triplets/dotted grid, scale/fold, humanisation and MIDI import/export.
- Clip launcher and step sequencer with actual clocked scheduling, quantised launches, stop modes, patterns, lanes, velocity/accent, swing/microtiming and project persistence.
- Real instrument/synth/plugin/external MIDI output required for audible MIDI playback. A note grid alone is not an instrument.
- Deterministic audio render/export with truthful format, sample rate, bit depth, channel, clipping/loudness/normalisation settings, disk checks and independently verified outputs.
- Time-stretch/warp only with a real validated algorithm and quality/latency settings; do not call ordinary resampling time-stretch.

## 6.6 Stage and Connect — define, then implement safely

The older documents rightly identify Stage and Connect as underspecified. The founder has now delegated reasonable product-definition work to Codex; do not repeatedly stop and ask what each word means. Produce clear, conservative product definitions that fit SAYT's overall direction, record assumptions and reversible decisions, then implement what is safe and technically supported.

**Stage — default product interpretation:** a performance-oriented presentation/workspace for live use that surfaces the active set/session, high-priority transport/scene states, controller mappings, safe/stop controls, audio routing and a simplified high-visibility interface. It should reuse genuine DJ/Studio engine capabilities, not create a parallel fake engine. Define safe-state behaviour and failure presentation before exposing it.

**Connect — default product interpretation:** a trusted device/integration hub for pairing, MIDI/HID/controller devices, supported audio devices, authorised provider integrations and explicitly defined local-network/device connectivity. Any network collaboration, remote control, network audio or cloud sync requires a separate security/threat/permissions model and should not be assumed as an initial feature.

Implement only real supported device/provider connections. Pairing/authentication must have a clear trust model, data scope, revoke/disconnect, offline fallback, encryption where network transport is used, latency/clock sync where relevant, retry/failure states and no implicit exposure of user data.

## 6.7 Appearance, Settings and Onboarding

- Unified searchable settings: searching a term jumps to the exact setting and highlights the result.
- Clear categories for audio, devices, playback, library, analysis, Studio, appearance, customisation, storage, integrations, privacy, accessibility and app behaviour as relevant.
- Real settings persistence, validation, defaults/reset, restore, migration and immediate authoritative feedback.
- Theme/accent/layout options with preview/undo and safe contrast; keep Deck A/B and warning/error semantics intelligible.
- Reduced motion, keyboard focus, high contrast, screen-reader names, scalable text, high-DPI and multi-window behaviour as appropriate.
- Onboarding Screen 09 is not present in the original Stitch set. Design a native SAYT onboarding flow from the actual capabilities and local-first product promise; clearly distinguish optional steps and never silently import/scan files.
- Onboarding should explain selecting a music root, output device/audio test, essential controls, privacy and how to skip/return to setup.

## 6.8 Plugin ecosystem and platform extensions

- Build a plugin architecture only when the engine, security model, lawful SDK/licence and fault-isolation plan are ready.
- Real plugin discovery, scan progress, compatibility, instantiation, processing, parameter automation, preset state, save/reopen and crash quarantine must pass. Never fake VST3/AU support.
- Plugin code must not execute inside a callback in an unsafe manner. Use bounded parameter/event exchange and process isolation where practical.
- Web/mobile/cloud/collaboration are later expansion work after the desktop core and audio architecture are reliable. They must share domain contracts rather than copy desktop UI or expose local file paths over a network. Cloud sync stays optional with explicit per-data-class controls, encryption, conflict resolution, export and account deletion semantics.
- Video, karaoke and lighting require separate codec/licence, performance, rights and hardware requirements before implementation.

# 7. Architecture contracts — preserve the accepted foundation

Current accepted direction:

- Desktop shell: Tauri 2.
- UI: React + TypeScript + Vite.
- Audio and core native engine: Rust + CPAL.
- Existing workspace includes `sayt-contract`, `sayt-engine`, `sayt-dsp`, `sayt-decode`, `sayt-render`, `sayt-library` and the desktop Tauri application; inspect actual current crate names before changing them.

Do not replace this architecture for convenience. Domain boundaries must remain coherent:

- `sayt-contract`: versioned validated domain contracts, commands and events.
- `sayt-engine`: transport, deck state, mixer, audio graph and callback orchestration.
- `sayt-dsp`: DSP/effects/analysis primitives and deterministic tests.
- `sayt-decode`: safe supported media decoding and validation.
- `sayt-render`: deterministic export/offline render pipeline.
- `sayt-library`: local data, metadata, identity, indexing and collection boundaries.
- Tauri layer: native pickers/devices/filesystem/secure storage/window integration and service orchestration.
- React UI: presentation and user input, not a second hidden business-logic engine.

Inspect existing ADRs and reconcile the historical `sayt-render` milestone discrepancy before depending on it. Add/modify ADRs when material architecture decisions are required. Prefer the minimum number of cohesive crates and do not create abstractions without an actual product need.

## 7.1 Real-time audio invariants

The audio callback must never:

- allocate or free memory;
- lock a mutex or block;
- perform disk/network I/O;
- log;
- call UI code or cross Tauri/WebView IPC;
- destroy large resource graphs on the callback thread;
- perform unbounded work or wait for a command queue.

Use bounded queues, clear backpressure and real failure responses. Queue full is not success. Decode and analyze off the callback. Calculate filter coefficients off the callback where practical. Use generation IDs to reject stale telemetry after track/device changes. Retire replaced track resources off the callback through bounded ownership paths. Keep CPAL stream ownership/thread safety sound; never add unsafe `Send`/`Sync` just to appease a command framework. No raw PCM buffers over ordinary IPC.

For new DSP, plugins, recording, sample scheduling, effects or routing, prove bounded callback work, worst-case cost, memory limits, queue behaviour and failure handling before exposing the controls.

## 7.2 Persistence and data integrity

Design/retain a local data store with versioned migrations, atomic transactions, stable file/track/project identities, backup/restore, crash recovery, export, cache-clearing behaviour and missing-media states. Confirm whether existing SQLite implementation is sufficient before adding another database.

The database is never accessed from the real-time callback. Migrations must be tested on copies and representative older schemas. Back up before changing user data. The user's existing library/catalog is not disposable test data.

## 7.3 Native IPC and async work

Use typed, validated, versioned request/reply boundaries. Every operation must expose realistic loading, cancellation, timeout, failure and authoritative completion semantics. Long scans, waveform work, decode, BPM analysis, rendering and metadata/artwork work must not block UI or callback threads. Use task IDs and cancellable jobs. Prevent stale async completions from updating a newly selected track/project/deck.

# 8. Non-negotiable user-data, privacy and rights rules

- Local first. No mandatory account, cloud or provider sign-in for core local DJ/Studio use.
- A user explicitly selects music roots. Suggest Music folder; do not scan personal folders, removable drives or all volumes without consent.
- Never move/rename/delete/overwrite/modify/upload a user's original media file. Read it, cache derived data under SAYT-controlled app data, and provide clear export/backup paths.
- Use only generated test fixtures or clearly rights-cleared sample assets in tests and packages. Never commit commercial music, the founder's personal music or private artwork.
- Use official/publicly authorised APIs/SDKs and currently verified provider terms. Do not invent provider permissions. Metadata access, playlist import, stream playback, caching/downloads, DJ performance, recording and export are distinct capabilities with separate rights.
- No private API scraping, token/session extraction, DRM bypass, protected-stream extraction or circumvention.
- Store provider credentials in OS secure storage with least privilege. Never print tokens or secrets in logs.
- Treat imported tags, paths, artwork, themes, presets, provider responses, plugin metadata and archives as untrusted input.
- Defend against path traversal, symlink escape, malformed media, oversized files, zip/decompression bombs, malformed project files, executable assets and corrupted metadata.
- Never send personal audio, library metadata, tokens, private paths or project content to online services unless a clear user-authorised feature requires it and the data transfer is disclosed.

**Licensing boundary:** SAYT's root project licence remains undecided in the source history. Do not invent or add a root licence grant, SPDX project licence or public open-source claim. Continue implementation, keep dependencies/assets fully inventoried and produce the release candidate. Flag final public distribution as a licensing decision if it remains unresolved. Do not copy Mochy GPL code. A private unsigned evaluation package can still be produced without pretending that licensing has been settled.

# 9. Visual implementation requirements — every screen, every state

Create/maintain one canonical `docs/DESIGN_SYSTEM.md` and a real component system. Inspect the existing component layer first; refactor incrementally rather than rewriting components blindly.

System should cover:

- Semantic colour tokens, theme surfaces, deck/signal states and warning/error/success states.
- Typography roles, tabular/monospace telemetry, truncation, metadata density and number alignment.
- Spacing scale, content widths, rails, panes, rows, lists, cards, control sizes and hit targets.
- Button, icon-button, slider, knob, fader, select, input, tabs, menus, dialogs, sheets, tooltip, table, waveform, meter, artwork, empty-state and inspector components.
- Focus, hover, pressed, selected, disabled, loading, busy, error, success and unavailable states.
- Responsive behaviour at desktop and narrow window sizes, high-DPI scaling and OS font fallback.
- Motion durations/easing, page navigation, drawer and sheet transitions, mini/full player transition and reduced-motion alternatives.

Avoid the generic SaaS dashboard look, indiscriminate glassmorphism, heavy gradients on every surface, excessive borders, repeated cards, random badges, massive headers, meaningless metrics, ornamental fake waveforms or a pile of modal windows. The professional workspaces must retain density and precision. The browsing pages should feel welcoming, visual and human.

## Required screen coverage

Inspect the complete Stitch archive inventory and implement every supplied screen/area to its approved functional scope, including:

- Screen 01 — DJ Live Performance Workspace.
- Screen 02 — Music Library Manager.
- Screen 03 — Playlist & Collection Bridge.
- Screen 04 — Track Preparation & Analysis.
- Screen 05 — Audio & Device Settings.
- Screen 06 — Appearance & Customisation.
- Screen 07A — Performance Effects Rack.
- Screen 07B — Sampler & Remix Performance.
- Screen 08A — Studio Arrangement.
- Screen 08B — Studio Professional Mixing Console.
- Screen 08C — Studio Piano Roll & MIDI Editor.
- Screen 08D-A — Studio Clip Launcher.
- Screen 08D-B — Studio Step Sequencer.
- Screen 09 — Onboarding (design was pending; define a coherent original flow based on the accepted product requirements).

Also implement the wider Home, Search/Discover, global player, immersive player, Settings, Stage and Connect experiences in the Mochy companion and master product guide.

A screen is not finished when it merely resembles Stitch. Its controls must be wired to real application/domain state and it must have all necessary loading, empty, error, unavailable, offline and recovery states.

## Visual evidence protocol

For each major vertical slice:

1. Capture the **actual Tauri runtime**, not only a Vite browser page.
2. Record commit SHA, build ID, target platform, display scale/DPI, actual client viewport and test data source.
3. Capture at least 1440×900, 1280×800, 800×700 and 480×700 where applicable, with correct client-area measurements (not just outer window dimensions).
4. Compare against Stitch PNGs and current public Mochy references at equivalent proportions; use side-by-side, overlay or pixel-difference tooling where useful.
5. Inspect typography, spacing, clipping, density, alignment, contrast, artwork, focus, transitions and all interaction states.
6. Record intentional deviations versus defects. Fix P0/P1 before polishing P2/P3.
7. Keep before/after evidence tied to exact commits.

A runtime screenshot is evidence of rendering, not proof that all controls function. Pair captures with end-to-end tests.

# 10. Execution order — do not stop at a plan

Audit current implementation and re-order only where actual dependencies require it. Preserve every product capability. Continue in the following sequence; complete multiple focused slices/PRs as needed.

## Phase 0 — Rebaseline and correct the project record

- Inspect all active worktrees, git remotes, `git status`, branch/HEAD/upstream, untracked files, local changes and stashes.
- Fetch current GitHub `main`, branches, PRs, commit history and CI runs.
- Confirm PR #8 merge commit and update stale `PROJECT_STATUS.md`, `FEATURE_ACCEPTANCE_MATRIX.md`, `MASTER_IMPLEMENTATION_ROADMAP.md`, `M1_REPORT.md` and `VERIFICATION_EVIDENCE.md` only where required. Reconcile current SHA, PRs, run links, package state and accurate evidence boundaries.
- Read current code and tests for DJ, Library, Preparation, Bridge, audio settings, Studio, theme and audio validation. Status text alone is not proof.
- Run baseline checks to establish actual defects. Inspect the latest alpha package, build manifest and its path; do not assume it is current or launch-tested.
- Obtain/checksum the original Stitch archive and original PNGs. Preserve the originals unchanged. If missing, find the exact supplied archive/reference; do not reconstruct screenshots from memory.
- Capture a baseline Tauri screenshot set and identify P0/P1 issues.
- Create/refresh `docs/MOCHY_REFERENCE_RESEARCH.md`, `docs/DESIGN_AUDIT_MOCHY.md`, `docs/DESIGN_SYSTEM.md`, `docs/DESIGN_IMPLEMENTATION_MAP.md` and a unified issue/decision register without creating duplicate documents.
- **Then immediately start Phase 1. Do not return an audit report as the deliverable.**

## Phase 1 — Make the current desktop foundation genuinely usable

- Finish any current M1 source-level gaps in DJ, audio device lifecycle, error handling, command backpressure, stale telemetry and safe shutdown behaviour.
- Re-run exact latest source checks, fixture tests and callback regressions.
- Launch the exact private alpha package and exercise it in the real Tauri runtime using generated synthetic WAVs. Never use personal music unless it has already been explicitly selected for the task.
- Complete native picker, load/eject, deck state, per-deck play/pause/resume/seek/stop, gain, three-band EQ, master, crossfader, meter, device enumeration, no-device state, retry/refresh and error behaviour where the actual environment permits.
- Confirm both decks remain independent and stopped after load; verify real audio output only when a device is available and actual signal can be observed.
- Test package isolation: the private alpha's app identifier/profile must not collide with an existing normal SAYT profile or modify its catalogue.
- Repair all reproducible P0/P1 issues and add regression tests.
- Physical audibility, real-device disconnect/recovery, OS power/session tests and hardware-specific latency/dropout claims remain separate evidence rows. Do not fabricate them and do not interrupt the founder's device.

## Phase 2 — Audio reliability and observability (M2)

- Establish explicit callback CPU/time budgets, xrun/dropout telemetry, bounded queue metrics and device lifecycle state.
- Test stream start/stop, device hot-plug, device loss, failed reconfiguration, refresh/retry, format/sample-rate changes, buffer changes, resource retirement and graceful application exit.
- Add loopback and deterministic synthetic signal tests where available.
- Stress concurrent deck commands, seek/load races, track replacement, queue saturation, stale generation telemetry, device changes and CPU pressure.
- Add realistic soak/stress tests and report measured results with methodology. Never publish latency or reliability claims based on a unit test.
- Resolve offline renderer placement by ADR and build a deterministic render test harness if it is a dependency for Studio/export.

## Phase 3 — Library and Track Preparation (M3)

- Audit actual current Library, scan, persistence, waveform, analysis, playlist and Preparation code. Complete import/index/search/filter/sort/collections and missing-media handling.
- Test large collections, repeated scans, multiple roots, Unicode and long paths, removable drives, access denied, symlink/hardlink handling, interrupted scans, duplicate files, renamed/moved files, corrupt tags, unsupported codecs and database recovery.
- Verify every metadata/analysis result is correctly attributed to source and confidence.
- Finish Screen 04 phrase sections, BPM/manual grid, cue/loop prep, waveform interactions, per-track isolation, restart persistence and exact viewport tests.
- Ensure scanning, decoding, waveforms and analysis are cancellable and cannot block audio/UI critical paths.
- Preserve source media and app-owned database integrity.

## Phase 4 — Music Hub and Bridge (M4)

- Design canonical track/provider/source models and matching contracts.
- Verify each target service's current documented API/SDK, terms, OAuth scopes, rate limits and data/storage rights before implementation.
- Implement only authorised functionality; test import/export/matching, duplicates, missing items, playlist ordering, revoked tokens, rate limits, partial failure and disconnect.
- Keep local-only workflows functional if every external provider is unavailable.
- Build unified Search/Discover and provider-aware result states without false availability labels.

## Phase 5 — DJ performance expansion (M5)

- Complete the actual accepted DJ capabilities: cue/loop workflow, loop roll, beat jump, BPM and beatgrid, deck command model, waveform performance, FX, sampler, controller mapping, multi-output/cue monitoring and automation where specified.
- Implement in engine/contract/UI slices; every control must trigger real engine work and be stress-tested.
- Add device/controller hot-plug, mapping conflicts, focus, keyboard, MIDI and failure-recovery tests.
- Do not expose four-deck, scratching, DVS/timecode, hardware compatibility or recording as supported until the architecture, legal/vendor support and tests are complete.

## Phase 6 — Studio foundation (M6)

- Define a shared Studio project schema and migration strategy, clock/timeline model, asset reference system, undo/redo, autosave, recovery and project lifecycle.
- Implement real arrangement/audio clips/timeline editing, routing, persistence and deterministic render/export foundation.
- Verify create → edit → save → close → reopen → recovery → export end to end.
- Inspect output files independently for format, duration, channels, sample rate and expected audio content.

## Phase 7 — Studio creation and composition (M7)

- Implement real mixer graph, buses, inserts/sends, EQ, meter/automation, piano-roll MIDI editing, supported instrument playback, clip launcher and step sequencer.
- Use the actual project clock for scheduling and playback indicators.
- Implement real undo/redo, save/reopen, MIDI import/export, render and missing instrument/route recovery.
- Stress-test timing, jitter, CPU and memory with multiple tracks, clips, buses and voices.

## Phase 8 — Stage and Connect (M8)

- Write concise product definitions, domain boundaries, user journeys, safety behaviour and design maps using the conservative defaults in §6.6.
- Implement only real supported local device/provider/network capabilities with permission and security boundaries.
- Exercise pairing/revocation, disconnect, reconnection, offline fallback, unsupported device and failure recovery.
- Keep high-risk or not-yet-authorised network audio/cloud features hidden/unavailable rather than inventing them.

## Phase 9 — Appearance, onboarding and desktop completeness (M9)

- Implement the Mochy-inspired shell/Home/Search/Library/player/Settings vertical slice to a high visual quality, then carry the design system into DJ and Studio.
- Complete appearance/customisation, theme persistence, typography/icon fallbacks, first-run setup, accessibility and all responsive layouts.
- Do not let the broad redesign erase functional density or specialist Stitch arrangements.
- Test screen navigation, keyboard use, focus, reduced motion, high DPI, window resizing, narrow widths, missing fonts and malformed/long metadata.

## Phase 10 — Plugins and later platform capabilities (M10)

- Implement plugin hosting only after lawful SDK/licence and process/fault isolation are proven. Support scan, instantiate, process, parameter control, presets, save/reopen, missing plugin and crash quarantine on claimed platforms.
- Extend web/mobile/cloud/collaboration/video/karaoke/lighting only where separately specified and after desktop/audio reliability. Keep them optional and do not weaken local-first operation.
- Do not hold the initial desktop production candidate hostage to optional platforms that are explicitly later expansions. Clearly separate current shipping scope from future platform roadmap.

# 11. Verification: test the product at every layer

Use the repository's full current prescribed checks and extend them as needed. At minimum, run the equivalent of:

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo check --workspace --all-targets --locked
corepack pnpm format:check
corepack pnpm lint
corepack pnpm typecheck
corepack pnpm test
corepack pnpm build
```

Also run dependency security/advisory and licence inventory checks when manifests/lockfiles/assets/codecs/plugins change. Recheck all tool versions against repository pins. The previous alpha used Node 24.16.0 while `.node-version` specified 24.22.3; future release builds must use the exact repository-pinned Node version unless it is deliberately updated in a documented change. Keep pnpm and Rust versions exact as repository files specify.

Run the complete `tools/audio-validation/` suite, PowerShell provenance tests, generated-fixture verification and launcher/package regression tests. Historical reports mention 53 Python tests with two Windows symlink tests skipped due to host permissions; re-run from current source and explain every skip. The two skips are not failures, but Linux CI must exercise the symlink confinement checks.

## 11.1 Required automated/integration coverage

- Rust crate unit tests and cross-crate contract/integration tests.
- Frontend component/state tests and native IPC contract tests.
- End-to-end desktop tests using a real Tauri runtime (not just mocked `invoke`).
- Synthetic fixture tests for accepted/unsupported/corrupt media, audio signal path, mixing, queue saturation and render output.
- Persistence/schema migration, backup, recovery, crash and missing-media tests.
- Provider adapter tests with controlled fixtures and revoked/invalid/rate-limited auth; no fake production connection state.
- Stage/Connect pairing and trust-boundary tests where implemented.
- Plugin fault-isolation, malformed preset/archive, missing plugin and crash recovery tests where implemented.
- Keyboard navigation, focus, reduced motion, contrast, scalable text and screen-reader semantics.
- Packaging, install/portable extraction, upgrade, rollback/recovery and uninstall behaviour where supported.
- Windows/macOS/Linux CI exact-head checks.

## 11.2 Hardware and physical acceptance boundary

Attempt every safe automated or available loopback check in the current environment. If a real audio device is available to the agent, it may be used for bounded, low-risk tests; record exact hardware, driver, sample rate, buffer size, build SHA and measured result. Do not raise volume unexpectedly or leave audio playing after a test. Do not alter system power/session state.

If actual listening, device disconnect/reconnect, hardware controller tests, OS driver changes, or other tests require founder presence/ears/physical action, mark only those rows `OWNER-ONLY / NOT RUN`. Do not stop the rest of the product build. Do not ask the founder mid-run. The final report must list exactly what only the founder can verify, with a short test instruction, after all other work is complete.

Never claim that a visual meter proves audible output; never claim that a unit test proves latency; never claim CI compile success proves cross-platform hardware playback; never claim app launch proves performance reliability.

# 12. Issues that must be actively hunted during complex implementation

Maintain an evidence-backed issue register, classify severity and close defects through tests. Proactively look for at least these common failure classes:

### Audio and real-time engine

- callback allocation/locking or unbounded code paths;
- queue saturation, silent command loss, false success and deadlocks;
- stale telemetry after track replacement/device switch;
- sample-rate/channel/bit-depth mismatch, resampling artefacts, clipping and phase/crossfade errors;
- callback underruns/xruns, dropouts, jitter, excessive latency and CPU spikes;
- device hot-plug, default-device changes, no-device startup and failed switch recovery;
- stream ownership leaks, resource retirement and audio continuing after app exit;
- global preview player bleeding into DJ master/cue output;
- waveform/playhead/meter visual state diverging from authoritative audio state.

### Library, media and persistence

- large library indexing performance, memory growth and database contention;
- partial scans marking existing files missing;
- duplicate identity, same title/different master, remixes/editions and metadata collisions;
- Unicode, emoji, long/UNC paths, removable drives, access denied and symlink/hardlink escape;
- missing/renamed files, interrupted scans and concurrent import/update operations;
- corrupt tags, malformed media, huge durations, unsupported codecs and decoder limits;
- artwork cache invalidation, fallback art, broken image extraction and resource leaks;
- schema migrations, interrupted writes, DB corruption, backup/restore and rollback;
- accidental changes to original tracks, user libraries, project assets or external drive content.

### Async state and app architecture

- stale promise completion after selection, navigation or window close;
- cancellation that leaves orphan tasks or half-written state;
- race conditions between scan, analysis, save, deck load, project edits and device transitions;
- IPC payload size or version mismatch;
- unhandled panics, native exceptions, WebView crashes or silent swallowed errors;
- unbounded queues, task pools, waveform caches, audio buffers or project memory.

### Studio, MIDI, effects and plugins

- project migration/reopen mismatch and missing assets;
- timeline clock drift, MIDI scheduling jitter and quantisation error;
- routing feedback loops, unexpected gain staging, mute/solo and send order errors;
- export/render mismatch versus playback, truncated files and disk-full failures;
- plugin crash/scan hang, hostile plugin metadata/preset archive, process isolation escape and missing plugin recovery.

### UX, accessibility and visual design

- navigation inconsistency, loss of work during route change, poor hierarchy and generic repeated card layouts;
- clipping/overflow at 480–800px width, DPI/font scaling, multi-monitor movement and window resizing;
- unreadable contrast, weak focus visibility, keyboard traps, ambiguous icons and poor hit-target size;
- missing font/icon fallback, Unicode metadata, long titles and narrow table columns;
- animations that stutter, steal input, conflict with reduced-motion preference or obscure audio state;
- false empty state, fake loading/success, stale selected row, confusing disabled controls and no recovery route;
- Home/Search/Library/player transitions losing selection or playback continuity.

### Provider, privacy, security and compliance

- expired/revoked credentials, least-privilege scopes, rate limits and changed provider terms;
- false track-match confidence or wrong-version resolution;
- accidental upload or logging of media, metadata, tokens or private file paths;
- zip-slip, path traversal, decompression bomb, malformed project, hostile artwork/metadata and executable preset/theme assets;
- plugin trust and permission model;
- codec, plugin SDK, font, icon, artwork, trademark and distribution licensing.

### Delivery and operations

- package missing assets/native libraries, wrong app identity/profile, stale or false build provenance;
- checksum mismatch, corrupt ZIP, wrong architecture, install/update/rollback/uninstall failure;
- signing/updater key mishandling or accidental key exposure;
- disk-space exhaustion and unsafe cleanup of shared build caches;
- environment-specific path/pwsh/toolchain differences and flaky cross-platform CI;
- docs/status claiming evidence for a different SHA, runtime, environment or package than the one actually tested.

Do not report a defect as fixed until a regression test or reproducible verification demonstrates the fix. Record any risk that cannot be fully eliminated.

# 13. Autonomy, Git, review and integration rules

Codex is the sole implementation owner and must work in one canonical checkout. A second agent may be used only for an independent **read-only** review of a focused diff or design evidence; never allow parallel overlapping implementation or competing worktrees. If Claude is unavailable, use a read-only Codex reviewer or another available independent read-only review method; do not wait indefinitely for a named reviewer.

You are authorised to:

- create focused feature/fix branches and PRs;
- commit complete, tested vertical slices;
- update PRs through exact-head CI;
- request or run an independent read-only review;
- fix review findings and rerun checks;
- mark a PR ready and merge it to `main` when required CI is green, review has no unresolved blocker, the diff is scoped, and the repository is mergeable;
- use normal merge commits to preserve traceable history;
- create a versioned private/release-candidate build after the exact source commit is known.

Do not ask for founder approval for the above routine steps. The founder has delegated them.

Still prohibited:

- force-push, destructive rebase, blind reset/clean, delete historical branches/worktrees or overwrite owner edits;
- bypass required CI, branch protections, review blockers or failing checks;
- merge code with unresolved P0/P1 defects, unreviewed unsafe audio changes, secret exposure or rights violations;
- commit build outputs, temporary fixture caches, user audio, credentials, local absolute paths or generated secrets;
- change root project licensing, accept a material licence exception, grant provider rights or publish an open-source licensing claim without explicit owner authorisation;
- run destructive migration or modify user-owned catalog/media without backup and a safe reversible plan;
- deploy user data or public cloud infrastructure without an already authorised environment and security design.

If GitHub CLI is unavailable, use the authorised GitHub integration/API for read, PR, CI and merge operations; if neither is available, keep the local branch safe and report the specific tooling limitation. Never claim a remote push, CI result or merge without verifying it from GitHub.

Every PR must state scope, exact base/head SHA, key files, regression tests, local commands, CI links, runtime evidence, data/schema impact, rollback notes, known gaps and acceptance states. Keep PRs narrow, but do not let process become the product. Automate routine handoffs and proceed through the sequence.

# 14. Build, package and deliver the actual application

Do not stop at a successful Vite build or a Rust compilation. Produce a real Windows desktop package from a clean exact source commit, then launch that package and exercise its core flows.

- First inspect current Tauri bundle configuration. Project status previously said bundling was disabled and the private alpha used a portable directory/ZIP. If still true, implement a maintainable package pipeline for a complete portable folder/ZIP and, where feasible without introducing unsafe installer behaviour, a Windows installer.
- Preserve isolated alpha identity/profile until the regular app has a deliberate migration/release plan. Do not collide with an existing user's normal SAYT catalog.
- Use exact pinned Node (`.node-version`), pnpm, Rust and MSVC toolchain. Record versions.
- Build frontend and native executable from the same clean source SHA. Include complete runtime assets, licences/notices, fixture manifest only if appropriate, `BUILD-INFO.json`, source/dirty-input provenance, target architecture, toolchain and individual hashes.
- Verify every staged payload hash, ZIP file set/CRC, executable hash and sidecar SHA-256 independently.
- Never expose local absolute paths, secrets or environment values in public metadata.
- Packaging must fail closed when the source tree is dirty, provenance cannot be calculated, build inputs change during compilation, wrong architecture/app identity is detected or output would overwrite a previous artifact.
- Never overwrite a pre-existing versioned release artifact. Use new version/build identity.
- Test extraction/install, launch, catalog profile isolation, core feature flows, app exit and upgrade/rollback behaviour. Do not claim an MSI/installer if only a ZIP exists.
- If signing/updater credentials are unavailable, do not invent/generate private keys or expose secrets. Deliver a truthful private unsigned package and clearly identify signing/updater as a release blocker for public distribution.
- Record artifact path, source SHA, executable SHA-256, archive SHA-256, package type, test evidence and known limits.

Check free disk space before expensive builds. Clean only task-owned disposable build output after verifying the exact path and provenance; do not indiscriminately delete Cargo caches or project folders to free space. Preserve user work and running processes.

# 15. Documentation and operational quality

Maintain one consistent source of truth. Update existing documents rather than creating competing copies. Required current docs include, as appropriate:

- `docs/PRODUCT_VISION.md`
- `docs/MASTER_IMPLEMENTATION_ROADMAP.md`
- `docs/PROJECT_STATUS.md`
- `docs/FEATURE_ACCEPTANCE_MATRIX.md`
- `docs/DECISION_REGISTER.md`
- `docs/DESIGN_SYSTEM.md`
- `docs/DESIGN_IMPLEMENTATION_MAP.md`
- `docs/MOCHY_REFERENCE_RESEARCH.md`
- `docs/DESIGN_AUDIT_MOCHY.md`
- `docs/VERIFICATION_EVIDENCE.md`
- `docs/M1_REPORT.md` and relevant subsystem/milestone reports
- `docs/DEPENDENCIES_AND_LICENSES.md`
- relevant audio-validation runbooks and owner-only checklists
- release notes, install/first-run guide, troubleshooting and backup/restore guide

Use dated evidence entries. Never rewrite a historical failed run as passed or erase previous evidence; append a correction and identify the superseded status. Every evidence item must identify the exact source SHA/build ID and environment. Use statuses such as `PLANNED`, `IMPLEMENTED`, `AUTOMATED VERIFIED`, `INTEGRATION VERIFIED`, `RUNTIME VERIFIED`, `HARDWARE VERIFIED`, `OWNER-ONLY`, `BLOCKED`, `NOT RUN`, `FAIL` and `RELEASE READY` precisely.

# 16. What to do when a blocker appears

Do not ask the founder a question during the run. Classify each blocker:

**A. Routine ambiguity inside established product intent**  
Choose the safest reversible solution, document the rationale in an ADR/decision register, implement and continue.

**B. Technical/environment blocker**  
Try a second safe method, isolate the failure, implement alternative unblocked work, preserve evidence and report the exact tooling or host limitation. Do not loop on retries with no new information.

**C. Hardware/founder-only proof**  
Run all safe software, fixture and loopback tests available. Mark the precise physical result `OWNER-ONLY / NOT RUN`; continue every independent software milestone. At the end, give a compact instruction for the founder to complete that one physical check.

**D. Legal/licensing/provider permission boundary**  
Do not guess. Implement compliant local/metadata-only/link-out functionality where useful, leave prohibited actions unavailable, continue the rest and list the exact release implication.

**E. Destructive or irreversible data/power/session action**  
Do not execute. Use a safe copy/dry-run/backup or leave it as a manual owner action. This includes the absolute device power/session rule in §2.

Never let A–E become a reason to stop all work. Work around the blocker without falsifying its status.

# 17. Completion and final report requirements

Do not report the work complete simply because a milestone was merged or all CI jobs passed. The completion report is due only after the implementation has produced the actual deliverables.

The final response must include:

1. **What is now usable:** specific end-to-end flows demonstrated in the actual packaged Tauri app.
2. **What was redesigned:** shell, Home, Search, Library, global player, settings, DJ, Studio and other completed experiences, with actual Tauri screenshot/evidence links.
3. **What was implemented:** domain capabilities and exact code areas, not marketing labels.
4. **Repository state:** final `main` SHA, release tag/version, merged PR links, worktree cleanliness and branch/PR disposition.
5. **Build artifact:** exact path/link, package type, architecture, source SHA, executable/archive hashes and install/run instructions.
6. **Verification:** commands and exact results, test totals, CI run IDs and per-platform status, desktop runtime tests, performance/soak evidence and hardware/provider limits.
7. **Design QA:** viewport/DPI, side-by-side comparisons, accessibility checks, known visual deviations and remaining issues.
8. **Risk/issues list:** P0/P1/P2/P3, reproducibility, user impact, mitigations and any known defects left open.
9. **Owner-only checklist:** only genuinely unavoidable physical, legal, signing or external account decisions. Keep it short and do not turn it into a request for approval of already completed routine work.
10. **What is not ready:** state clearly whether this is a private evaluation build, production-ready Windows release candidate, signed public release or cross-platform product. Do not overstate.

Use the language **Implemented ≠ Verified**. Separate fact, inference and unknown. No fabricated usage, metrics, source permissions, runtime behaviour or review approval.

# 18. Start now

Begin with the live repository and GitHub rebaseline. Confirm current `main` and any in-progress founder work; do not discard anything. Read the complete reference package. Inspect the real product, run baseline checks, reproduce defects, then immediately implement the highest-value unblocked vertical slice.

**Do not come back with only a plan. Do not ask the founder what to do next. Do not wait for the founder to approve a routine action. Build the product, verify it, package it, and keep moving.**

When the complete desktop product is ready, deliver the build and the comprehensive issues/limitations report. Until then, continue the work in durable, documented increments and leave the device running.
