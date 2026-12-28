# Stitch Design Inventory

**Status:** PROPOSED — discovery complete; Phase 1 founder-approved; Phase 2/3 acceptance not recorded; Phase 4 base slice implemented; native checks deferred<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-28<br>
**Version:** 0.6.0

## Discovery evidence

- **Project:** `SAYT DJ & Audio Studio`, `projects/2696436982312098664`, private `TEXT_TO_UI_PRO` project. The live project returned `updateTime` `2026-12-28T10:55:53.737097Z`.
- **Authenticated access:** verified in this session by successful Stitch MCP reads of this exact project. The account listing returned 16 projects and exactly one matching project ID/title.
- **Read tools inspected and used:** `mcp__stitch__list_projects`, `get_project`, `list_screens`, `get_screen`, `list_design_systems`, and `download_file`. The exposed schemas accept project/screen resource names and return project nodes, screen metadata, HTML, image bytes, and image metadata. The registry exposes additional mutation tools; none were called.
- **Version:** the MCP tool registry/result does not declare a server or API version. Do not infer one from tool names. The requested CLI was executed with `npx --yes @google/stitch`; it reported CLI `v0.14.2`. The selected screen was downloaded with `stitch download screen 2869aab137e5401f81fcd7cbb819ab39 --project 2696436982312098664 --html --image --output .stitch/reference/2696436982312098664/2869aab137e5401f81fcd7cbb819ab39`.
- **Reference storage:** existing references are under `.stitch/reference/2696436982312098664/`. The CLI-selected screen keeps its original HTML/JPG and metadata under its ID directory. MCP project/screen metadata, DESIGN.md, screen HTML/Markdown, screenshots, and the standalone image are under `mcp/`.
- **Selected-file parity:** the CLI HTML and MCP HTML have the same SHA-256 (`BD7D5B8C76332F96DACABE59398D745D1F3A684E26A33F2676E7EA3DF8519B7F`); the CLI JPG and MCP JPG also have the same SHA-256 (`2D84A85B036EF39E6BC46C4171728FEC22BAB64886CDB50B11FC99B9B37876B9`). The MCP source itself remains HTML data, not production React code.
- **Prior credential-pattern note:** the previous inventory checkpoint recorded a repository `rg` scan with no common high-confidence credential-assignment patterns and no `gitleaks` executable. That scan was not rerun here and was not exhaustive. No Stitch key was read, printed, or added to repository files in this work.
- **Integration baseline:** `docs/REDESIGN_INTEGRATION_CONTRACT.md` is the source-derived interface boundary for the current app. The working tree also contained in-progress edits in `apps/desktop/src/App.tsx` and `libraryPreparationMarkers.*` during discovery; those edits are preserved and excluded from the visual implementation scope.

## Project and screen inventory

All DESIGN resources report `DESKTOP` as their screen device type. The project envelope itself reports `MOBILE`, so screen-level metadata is the usable target signal; the project-level mismatch remains unresolved. “API size” is the width/height in the screen resource. “Canvas node” comes from the project instance. “Image size” was decoded from the downloaded file.

| Screen ID                          | Title / type                                        |  API size |                                                  Canvas node | Downloaded image | SAYT mapping                                                                                 |
| ---------------------------------- | --------------------------------------------------- | --------: | -----------------------------------------------------------: | ---------------: | -------------------------------------------------------------------------------------------- |
| `2869aab137e5401f81fcd7cbb819ab39` | SAYT DJ — Live Performance Workspace · DESIGN       | 2560×2116 |                                                    1280×1100 |    1280×1100 JPG | **Selected Phase 1** — DJ workspace and shared shell                                         |
| `938775682cc341f4891e479b0a523735` | SAYT DJ — Live Performance Workspace · DESIGN       | 2560×2048 |                                                    1280×1048 |    2560×2048 PNG | Earlier, separate DJ design; no variant link exposed                                         |
| `e1a5ada2c490426781a27caf39fc791f` | SAYT — Music Library Manager · DESIGN               | 2560×2048 |                                                    1280×1024 |    2560×2048 PNG | Library / local catalog                                                                      |
| `d396566b617a4adda288b7c103ae3dab` | SAYT — Playlist & Collection Bridge · DESIGN        | 2560×2048 |                                                    1280×1024 |    1280×1024 JPG | Bridge child view in Library                                                                 |
| `ca6a9be5cc3045b58215b83f699b1a5b` | SAYT — Track Preparation & Analysis · DESIGN        | 2560×2048 |                                                    1280×1024 |    2560×2048 PNG | Preparation view in Library                                                                  |
| `b309c2b48d524c90a82c0bb629030aa7` | SAYT — Audio & Device Settings · DESIGN             | 2560×2478 |                                                    1280×1239 |    1280×1239 JPG | Screen 05 — real output-device controls; unsupported prototype telemetry remains unavailable |
| `c748d504d9b24ae6af88643341a47adc` | SAYT — Appearance & Customisation · DESIGN          | 2560×2894 |                                                    1280×1423 |    1280×1423 JPG | Screen 06 — persisted themes, accents and reduced-motion preference                          |
| `56621d7d38864597ba73fcee29e9ae29` | SAYT — Performance Effects Rack · DESIGN            | 2560×2048 |                                                    1280×1024 |    1280×1024 JPG | Design-only; no current FX workspace/engine                                                  |
| `62fc56f70b7e4f95b6ddd0bd70bf8bf7` | SAYT — Sampler & Remix Performance · DESIGN         | 2560×2048 |                                                    1280×1024 |    1280×1024 JPG | Design-only; no current sampler workspace/engine                                             |
| `65ff384da0c7400eb9c0afdcd763dcd2` | SAYT Studio — Arrangement DAW Workspace · DESIGN    | 2560×2092 |                                                    1280×1772 |    1280×1640 JPG | Studio arrangement; current implementation is an early two-deck arrangement/export slice     |
| `68e8641b059b45fe8daa6d68e6966919` | SAYT Studio — Professional Mixing Console · DESIGN  | 2560×2048 |                                                    1280×1024 |    1280×1024 JPG | Studio; only the current shared two-deck/master state is available                           |
| `3be38bdf12684f09bf81b3f24b341e85` | SAYT Studio — Piano Roll & MIDI Editor · DESIGN     | 2560×2048 |                                                    1280×1024 |    1280×1024 JPG | Design-only; no MIDI editor/instrument engine                                                |
| `881c34d82e824eb985b4e1be93c81698` | SAYT Studio — Clip Launcher · DESIGN                | 2560×2048 |                                                    1280×1024 |    1280×1024 JPG | Design-only; no clip-launcher engine                                                         |
| `fa7152f9822143c89dc564284be87220` | SAYT Studio — Step Sequencer · DESIGN               | 2560×6336 |                                                    1280×3192 |    1280×3168 JPG | Design-only; no pattern/sequencer engine                                                     |
| `775394f299064783af58776333b56f58` | SAYT Interactive Prototype Specification · DOCUMENT |       0×0 |                                                      600×600 |    No screenshot | Design intent and simulated interactions; not a product contract                             |
| `7463512031204004230`              | image.png · IMAGE                                   |   830×458 | 512×283 (canvas node `d73cdd3c-82f3-4aea-90d0-b4153b53d65f`) |      830×458 PNG | Standalone image asset; no screen mapping exposed                                            |

The project has 14 DESIGN screens, one DOCUMENT, and one IMAGE resource. The two DJ screens have the same title but distinct IDs and no `groupId` or `variantScreenInstance` relationship. No explicit navigation graph, prototype links, or asset-to-screen relationship is returned by the project metadata. The prototype document supplies intended flows but describes simulated behavior; it does not establish current SAYT capability.

## Dimensions finding

For the selected screen, the screen resource says **2560×2116**, the canvas node says **1280×1100**, and the downloaded JPG is **1280×1100**. The canvas node and image agree exactly. The resource width is exactly twice the image width, but half of its height is 1058, not 1100. The evidence does not support one uniform scale factor or prove which internal coordinate system produces the resource dimensions. This discrepancy is unresolved. The original values and image are preserved; no reference was resized. Phase 1 comparison should use the downloaded image and a 1280×1100 client viewport because those are the matching canvas/image measurements, while keeping the API values recorded above.

The same pattern is not consistent across the project: several screenshots are 2560×2048 while their canvas nodes are 1280×1024; others match their canvas nodes, and Arrangement and Step Sequencer images differ from their node heights. Use each downloaded image’s decoded size for visual comparison rather than assuming all API or canvas dimensions use a common scaling rule.

## Design system, assets, and source structure

The project exposes design system **SAYT Audio Performance Engine**, asset `88dbb85fd93e45bba01cb51771cd665e`, version 1. Full source files are `.stitch/reference/2696436982312098664/mcp/DESIGN.md` and `design-system.json`.

| Role                    | Stitch reference                                                                                                         |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| Canvas / surfaces       | `#08090B` canvas; `#111318` base; `#191D23` secondary; `#242830` elevated                                                |
| Deck and action signals | Deck A / primary lime `#C7F36B`; Deck B / cyan `#38BDF8`; coral `#F43F5E`; amber `#FB923C`                               |
| Text                    | `#F5F6F2` primary; `#A7ADB5` secondary; `#747C86` muted                                                                  |
| Fonts                   | Space Grotesk headings/hardware labels; Inter body/navigation; JetBrains Mono telemetry; Material Symbols Outlined icons |
| Type scale              | Headlines 28/34, 22/28, 16/22 px; body 14/20, 12/16, 11/14 px; telemetry 20/24, 13/16, 10/12 px; hardware label 9/10 px  |
| Spacing and shape       | 4 px baseline; common spacing 4/8/12/16/24 px; radii 2/4/6/8/12 px and full pills                                        |
| Layout direction        | Desktop-first; compact mixer treatment below 1280 px and browser minimization below 1024 px are prototype guidance       |

The selected HTML has a fixed top header, fixed left rail with two navigation groups, a main workspace and fixed status footer. It contains 57 buttons, one table, three `<img>` elements, four inline SVGs, and no semantic heading elements. It loads Tailwind from `cdn.tailwindcss.com`, Google Fonts/Material Symbols from Google hosts, and three Google-hosted image references. Across the screen HTML, external references include Tailwind, Google font hosts, `lh3.googleusercontent.com`, and `open.spotify.com`. The standalone IMAGE resource is preserved as `mcp/screens/7463512031204004230/image.png`. No dedicated MCP asset-list/download operation is exposed; external image references embedded in HTML remain source references, not locally retrieved files.

SAYT already ships local Inter, Space Grotesk, JetBrains Mono, and Material Symbols assets through `apps/desktop/src/fonts.css` and `MaterialIcon.tsx`. The current desktop frontend uses React/TypeScript and `apps/desktop/src/styles.css`; `apps/desktop/package.json` has no Tailwind dependency. The Stitch HTML’s CDN setup is not the SAYT application architecture. Phase work should use the local font/icon assets and existing CSS rather than load remote prototype resources or copy generated markup.

The selected screen’s visible track names, artists, BPM/key values, recording indicator, sample-rate/buffer telemetry, latency, MIDI state, and artwork are prototype content. SAYT must render the live catalog/deck/device state it actually owns and must not reuse those values as data. Jog/scratch, Booth/Cue Mix, recording, per-deck meters, arbitrary BPM/key analysis, hardware protocol status, and sample-rate/latency controls in the screen are not evidence of implemented SAYT features.

## Existing application mapping

The active integration contract maps eight real workspace IDs: Home, DJ, Library, Preparation, Studio, Stage, Connect, and Settings. `App.tsx` owns the shared mixer snapshot and command dispatch; `AppShell` owns navigation, global search/player/status; `DeckPanel`, `MixerConsole`, and `QuickCrateBrowser` implement the current DJ surface. The engine state comes from the Rust/Tauri `AudioService`; do not add a second engine or move audio buffers across IPC.

- **DJ:** retain real deck load, transport, seek, pitch, EQ/gain, hot cues, loops, and live status as supplied by current components and commands. Preserve their loading/disabled/error and capability-dependent states. No visual restyle should claim features the source capability does not provide.
- **Library / Preparation / Bridge:** reuse `MusicLibrary`, native catalog state, saved preparation records, and its Bridge child view. No Stitch sample tracks, fake counts, simulated provider accounts, or second catalog.
- **Settings / Connect / Appearance:** use actual device enumeration/selection/retry and existing appearance/keyboard preferences. Do not add sample-rate, buffer, latency, controller, or account controls that lack an accepted live interface.
- **Studio / Stage / Home:** retain current arrangement export, shared two-deck state, queue, and existing workspace callbacks. Stitch’s full DAW console, piano roll, clip launcher, step sequencer, and FX/sampler designs are references only where corresponding product capabilities do not exist.
- **No direct Stitch screen:** Home, Stage, and Connect have no one-to-one DESIGN resource; they may share visual tokens and shell without pretending to be copies of a missing screen.

The integration contract also records the native picker boundary, catalog ownership, command IDs, Tauri event lifecycle and existing permissions. Those are fixed during visual work. No component README exists under `apps/desktop`; the root `AGENTS.md`, `docs/REQUIREMENTS.md`, `docs/PRODUCT_BRIEF.md`, applicable ADRs, integration contract, and current component source were inspected.

## Proposed sequential implementation plan

1. **Phase 1 — Shared shell and selected DJ workspace.** Restyle existing shell, two real deck panels, waveform framing, master mixer, and quick crate against `2869aab137e5401f81fcd7cbb819ab39`. Keep all current callbacks and capabilities. Phase 1 is founder-approved; native follow-up remains in its evidence record.
2. **Phase 2 — Library, Preparation, and Bridge.** Reconcile their three screen references with existing catalog, analysis/review, and Bridge flows. Preserve real empty/loading/error/partial states and the local-provider boundary.
3. **Phase 3 — Settings and Appearance.** Restyle actual audio-device, keyboard-shortcut, and appearance controls. Keep unsupported device tuning options absent or clearly documented as unavailable.
4. **Phase 4 — Studio, Stage, and Home.** Apply shared visual tokens to the real arrangement/export and current two-deck/queue workspaces. Use the Studio console reference only for live controls that already exist.
5. **FX and Sampler.** Later scope; do not start until base-release dependencies and product gates permit it. Implement the represented processing, sample slots and triggering only with bounded engine state and real commands.
6. **Studio expansion.** Later scope; do not start until its M6/M7 roadmap dependencies are satisfied. Implement the mixing console, piano roll, clip launcher and step sequencer in dependency order, with real playback and project persistence.

The founder's feature-completeness mandate supersedes the former deferred
capability gate. Track outstanding work in [the implementation matrix](STITCH_IMPLEMENTATION_MATRIX.md).

The phase plan identifies implementation slices; it does not override the active M1 release gates in `MASTER_IMPLEMENTATION_ROADMAP.md`. Current automated checks do not establish native visual acceptance. Physical playback, device reliability, measured latency, and audio quality remain separate hardware acceptance gates.

## Phase 4 — Home, Stage, and Studio base slice

Phase 4 is implemented within the existing base product. Home continues to use
the local catalog, current deck session, queue, setup entry point, and existing
workspace navigation; Home has no one-to-one Stitch DESIGN resource. Stage
continues to use the two existing deck transports, shared mixer, and local
queue. It displays the human-readable output label, bounds invalid meter and
time values, and uses the workspace lime/cyan deck identity. Studio retains the
existing two-deck mixer and bounded local arrangement/WAV export. Its signal
meter handles invalid input and its copy describes the shared engine signal
without implying additional routing. No audio-engine commands, MIDI engine,
clip launcher, sequencer, FX rack, or sampler were added.

Frontend regressions cover Home's current-session/loading/navigation states,
Stage's output label, transport/queue actions and invalid telemetry, and
arrangement export filtering. Phase 4 evidence records the exact current test
and formatting results. Native navigation and visual comparison remain
deferred; M1 physical verification is a separate release gate.

## Change record

- **0.3.0 — 2026-12-28:** implemented the shared shell and selected DJ workspace for Phase 1. Native evidence and remaining comparison limits are recorded in [the Phase 1 review](evidence/STITCH_PHASE_1.md). Founder approval is pending.
- **0.4.0 — 2026-12-28:** recorded founder approval of Phase 1 and the Phase 2 Library/Preparation/Bridge implementation with native verification deferred. Screen 05 Audio & Device Settings is the next Stitch implementation slice; this does not close the separate M1 physical-audio gate.
- **0.6.0 — 2026-12-28:** completed the bounded Phase 4 Home/Stage/Studio base slice. Added human-readable Stage output status and finite-safe Stage/Studio meters, progress, and mixer controls; recorded Home, Stage, and arrangement regression coverage. Native and physical checks remain deferred; M1 remains active. Phase 2/3 owner acceptance is not recorded, and continued implementation is authorized.
- **0.5.0 — 2026-12-28:** implemented Phase 3 Settings and Appearance after preserving Phase 1/2 in local checkpoint `1ffc3fc70e7195deb97af63ec50e93b0988f2732`. Screen 05 uses the existing output-device command path and engine peak meter; Screen 06 carries forward the actual persisted appearance preferences. Automated checks and deferred native verification are recorded separately.
- **0.2.0 — 2026-12-28:** completed source, screenshot, design-system, dimensions, asset-reference, and application-mapping review; recorded current MCP/CLI evidence and the sequential phase plan.
- **0.1.0 — 2026-12-28:** preserved screen-download and dimension-discrepancy checkpoint before full design review.
