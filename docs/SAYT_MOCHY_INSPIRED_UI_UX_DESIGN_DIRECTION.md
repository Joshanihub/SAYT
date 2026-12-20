# SAYT — Mochy-Inspired UI/UX Design Direction

**Document type:** Founder-approved design direction and implementation reference  
**Version:** 1.0.3<br>
**Prepared:** 12 December 2026<br>
**Amended:** 20 December 2026<br>
**Applies to:** SAYT desktop shell, Home, Search/Discover, Library, Music Hub, Bridge, global listening player, settings/customisation, and the visual/interaction finish across DJ and Studio workspaces.  
**Status:** Adopt as the primary UX reference; resolve visual tokens and platform details from supplied Stitch references and runtime evidence under the autonomous mandate, with final founder product acceptance retained.

---

## 0. Executive direction — the decision

SAYT's overall user experience should follow Mochy's product experience **very closely**. The owner is explicitly asking for Mochy's sense of premium polish, ease, visual confidence, fluidity, content presentation, information architecture and interaction design, expressed through SAYT's own visual identity and product language.

This is not a request to borrow one or two visual details. Mochy is now the primary reference for how SAYT should _feel to use_:

- effortless and inviting rather than technical and intimidating;
- visually rich without being cluttered;
- fluid and tactile without being animated for decoration;
- content-led rather than panel-led;
- coherent across home, search, library, player, settings and customisation;
- personal and configurable without presenting a wall of settings;
- premium through typography, spacing, media presentation, transitions, restraint and consistency.

SAYT must implement the same level of care and many of the same UX patterns, while remaining recognisably SAYT: original brand, colour system, typography, icons, illustrations, labels, assets, product hierarchy and DJ/Studio workflows.

**Core design statement:** _Mochy's UX sensibility and interaction quality, expressed through SAYT's own brand and professional music-workstation capabilities._

Do not interpret “our own theme” as “keep the current rough UI and just recolour it.” The whole design language, component system, layout behaviour, visual rhythm, motion, feedback and content hierarchy must be brought up to the intended quality level.

## 1. What was inspected

The following public materials were inspected on 12 December 2026:

1. Mochy's official website: <https://mochy.fun/>.
2. Mochy's official user-facing wiki: <https://mochy.fun/wiki/>.
3. Mochy's official Android source repository: <https://github.com/realidkroo/Mochy-Music>.
4. The desktop source repository linked from the official site: <https://github.com/ryukeicii/Mochy-Desktop>.
5. The official desktop overview image: <https://mochy.fun/assets/img/app-desktop.webp>.
6. Public product images for Home, Flagship player and Turntable player on the official site.

Items 3–4 (source repositories) are historical research inputs only. Implementers must not read, clone, search or quote them; see the master guide §35.6. Current clean-room research uses only permitted public-facing materials.

### 1.1 Important status limitation

The official site described Mochy Desktop as an alpha product in the 12 December 2026 research. Historical research also recorded an alpha warning and paused-development statement in the desktop repository README. Those are dated observations, not current stability claims. Implementers must use permitted public-facing references only and must not assume that an alpha implementation is final, stable or suitable for production reuse.

Historical source inspection is recorded for provenance only. It is not an instruction or permission to inspect or copy source code into SAYT.

### 1.2 High-level interface observations

Public-facing documentation and historical desktop research recorded here expose several strong UX patterns. Implementers must not repeat source inspection:

- a clear set of primary destinations rather than many competing navigation items;
- persistent access to the current player without forcing the user to remain on the player screen;
- a Home page with a visual hero and horizontally browsable shelves/sections;
- a Search page that supports discovery before typing and useful filtering after typing;
- a Library organised around the user's actual music and collections, with simple filters;
- an immersive Now Playing surface where artwork, playback controls and lyrics have room to breathe;
- multiple player presentations and style customisation;
- settings that are searchable and grouped into understandable categories;
- contextual menus and panels that reveal complexity only when needed;
- layered surfaces, controlled blur, cover-aware ambient colour and carefully eased transitions;
- page-specific content layouts rather than repeating the same generic card grid everywhere.

The Android wiki documents Home, Search, Library and Profile navigation, a mini-player, hero content, shelves, a full player, player styles, lyrics, Library filters and categorised settings. Mochy's Desktop repository separately demonstrates a desktop rail, a content region, optional right-side content, a feed hero, search/library pages, a full-player shell and a category-based settings modal.

## 2. Reference hierarchy: Mochy + SAYT + Stitch

Use three complementary sources of truth. They have different jobs.

### 2.1 Mochy — primary UX and polish reference

Mochy governs the experience patterns and the level of finish for:

- overall app navigation and shell;
- Home, discovery, Search and Library information architecture;
- persistent mini-player and immersive full-player behaviour;
- contextual browsing and media presentation;
- settings structure, quick access and customisation;
- transitions, hover/pressed/selected feedback, blur and layered surfaces;
- how the application feels coherent, responsive and personal.

When a SAYT screen has been implemented as a generic dashboard, a flat admin table, a pile of cards, or an unrelated modal collection, compare it against Mochy's approach and redesign the experience.

### 2.2 SAYT brand — visual identity and product semantics

SAYT must not look like Mochy with the logo changed. Keep a distinct identity:

- SAYT name, logo, voice, terminology and iconography;
- SAYT palette and semantic colour meanings;
- SAYT fonts and type roles;
- original artwork treatment, illustrations and visual assets;
- DJ/Studio-oriented precision, hardware feel and signal semantics;
- original product/navigation structure where SAYT's workflows require it.

Existing documented SAYT colours are provisional until the original Stitch PNGs are checked. Current v1.1 references include `#08090B`, `#111318`, `#191D23`, `#242830`, text `#F5F6F2`, `#A7ADB5`, `#747C86`, Deck A lime `#C7F36B`, Deck B cyan `#38BDF8`, coral `#F43F5E` and amber `#FB923C`. Historical Claude review found that exported HTML also contains different values. Do not silently choose between the HTML and PNG. Reconcile exact PNG samples with runtime and record the semantic mapping under the autonomous mandate; preserve fixed Deck A/Deck B identity and distinct warning, error and focus semantics.

### 2.3 Stitch — specialist workstation composition

The supplied Stitch package remains a major reference for professional DJ and Studio workspaces, especially:

- deck geometry and waveform hierarchy;
- central mixer and control placement;
- Effects Rack and Sampler layout;
- Studio arrangement, mixing console, piano roll, clip launcher and sequencer;
- dense functional controls and the machined hardware language.

Do not discard those specialist workflows to force every screen into a streaming-player layout. Instead, give these workspaces the same Mochy-level fit, finish and interaction quality: consistent shell, beautiful content surfaces, strong type, clean transitions, precise feedback and thoughtful contextual controls.

### 2.4 Priority if sources conflict

1. Explicit current founder decision.
2. Approved SAYT brand and functional semantics.
3. Mochy UX pattern for the applicable experience category.
4. Latest founder-approved Stitch PNG for the specialist screen composition it depicts.
5. Existing exported HTML only as a secondary structural clue.
6. Current implementation and agent assumptions.

If a conflict materially changes accepted product meaning, deck identity, data ownership, persistence contracts, provider permissions or audio safety, document it and seek founder direction. Routine navigation, visual and accessibility choices within this accepted design direction are delegated by the autonomous mandate. Do not hide any conflict inside CSS.

## 3. What “follow Mochy closely” means in practice

### 3.1 Do not merely imitate surface styling

A dark background, translucent card and rounded button are not enough. Mochy's quality comes from the whole system working together:

- clear task hierarchy;
- the right content at the right time;
- purposeful negative space;
- visual continuity between browsing and playback;
- immediate, legible feedback;
- graceful transitions between compact and immersive states;
- consistent navigation and contextual actions;
- controls that are easy to understand without reading a manual;
- personalisation that makes the app feel owned by the user;
- restraint: not every item needs a border, card, glow or badge.

Codex must audit the current SAYT application against these qualities, not just look for missing CSS tokens.

### 3.2 Premium visual language

Adopt these principles through SAYT's palette and assets:

- **Media-led composition:** genuine artwork and track imagery can create atmosphere and visual identity. Use cover-derived ambient gradients/blur sparingly, never as an excuse to make text low contrast.
- **Layering with restraint:** use a few well-defined surface levels, translucent overlays and subtle strokes. Do not put a glass card around every control.
- **Strong typography:** deliberate size/weight hierarchy, readable labels, restrained metadata and consistent numeric/telemetry typography.
- **Intentional shapes:** rounded surfaces where they communicate browsing/media; precision rectangular or chamfered forms for DJ hardware controls where the Stitch reference requires them. Do not apply one corner radius to everything.
- **Real visual focus:** the current content, artwork, selected track, active deck or current Studio task should be visually obvious.
- **Quiet chrome:** navigation and system controls should be available without stealing attention from the work area.
- **No decorative noise:** remove unnecessary dividers, labels, status pills, huge empty headers, repeated cards, giant scrollbars and redundant titles.
- **Consistent icon grammar:** one coherent original icon family, consistent strokes, sizing and alignment; no mixed emoji/Material-symbol/Lucide styles in adjacent controls.

### 3.3 Motion and transitions

Mochy's appeal includes fluid transitions and media-aware visual feedback. SAYT should implement a measured motion system:

- view transitions should feel connected, not like unrelated page reloads;
- expand/collapse from mini-player to full player should preserve spatial continuity;
- selected/pressed/hover states should respond immediately;
- artwork/ambient background transitions should ease rather than flash;
- drawers, sheets, menus and settings panels should open/close with coherent timing;
- waveform and playhead rendering must follow authoritative engine state;
- audio meters must respond to real audio telemetry only;
- no animation may delay a control's actual response or obscure a critical state.

Define shared duration/easing tokens after performance profiling. Use shorter, responsive interaction timings for control feedback and slightly longer transitions for major surface changes. Avoid random, continuous, resource-heavy animations. Honour reduced-motion preferences. The audio callback is never driven by UI animation timing.

### 3.4 Adaptive artwork and ambient surfaces

Where genuine artwork exists:

- use it prominently in Home, collection, album/artist, global player and selected track surfaces;
- support graceful crops and contain/cover rules appropriate to the artwork type;
- derive subtle ambient colours from the actual artwork only where performance and contrast allow;
- cache expensive blur/colour work off the UI hot path;
- blend the ambient surface when the track changes instead of swapping abruptly;
- provide a stable neutral fallback when art is absent or extraction fails.

Do not fabricate artwork. Do not use one generic image for all tracks. Do not let album art obscure navigation or text. Keep the DJ waveform and technical preparation display tied to decoded audio, not to album art.

## 4. SAYT desktop information architecture

The following is the preferred direction to evaluate and implement. It is not permission to expose unimplemented modes or to rewrite the app shell blindly.

### 4.1 Primary destinations

Use a small, coherent primary navigation system adapted from Mochy's simple destination model to a desktop creative platform. Apply the following working information architecture only where each destination is implemented:

| Stitch screen                   | Destination                               | Entry                                                                                    |
| ------------------------------- | ----------------------------------------- | ---------------------------------------------------------------------------------------- |
| 01 DJ Live Performance          | **DJ**                                    | Primary destination                                                                      |
| 07A Effects Rack, 07B Sampler   | **DJ** (panels/tabs inside the workspace) | Within DJ                                                                                |
| 04 Track Preparation            | Contextual                                | Library row action; deck “Prepare” action. Not a primary destination                     |
| 02 Music Library Manager        | **Library**                               | “Manage” view (dense table, inspector, integrity). Library browse is the default landing |
| 03 Playlist & Collection Bridge | **Library**                               | Bridge/Import section under Library. Deferred to M4                                      |
| 05 Audio & Device Settings      | **Settings**                              | Category inside the single Settings destination                                          |
| 06 Appearance & Customisation   | **Settings**                              | Category inside Settings                                                                 |
| 08A–08D-B Studio                | **Studio**                                | Sub-workspaces                                                                           |
| Home, Search/Discover           | Primary destinations                      | Deferred from the first slice                                                            |

Settings has one consistent entry point in every workspace. Stage and Connect do not appear until defined and implemented. **Delegated truthful-state default:** destinations whose slice is not implemented are omitted from primary navigation; if shown, they must be disabled with a precise reason. Bridge appears as collection/provider workflows under the relevant Library/Music Hub experiences unless runtime evidence shows that a separate destination is clearer.

The implementation owner resolves final navigation labels and order from the current code and product-map audit within this accepted direction. Avoid the historical inconsistency where each exported screen has a different navigation order or the UI leaks labels such as `08B`, `ENV: 06`, hashes or developer scaffolding. Final product acceptance remains founder-owned.

### 4.2 Desktop shell

Use Mochy Desktop's general strategy as the reference:

- compact, stable navigation rail;
- a flexible central content area;
- optional right-side contextual/inspector pane when it genuinely improves the task;
- consistent top-level title/search/actions zone;
- persistent playback access in a bottom dock or equivalent compact player surface;
- content-specific scrolling, not one giant page scrollbar;
- overlays/sheets for short contextual tasks and dedicated pages for substantial workflows.

Do not blindly copy Mochy's exact pixel measurements. Derive SAYT's geometry from its target desktop viewport, current Windows window behaviour, accessible targets and Stitch workspace requirements.

Avoid a prominent always-visible scrollbar rail. Use native/overlay scrollbar behaviour appropriate to the platform, reveal scroll affordances on interaction where possible, and preserve keyboard/trackpad access. Separate scroll containers for long content, side panels and tables. Do not make the entire app scroll when only a list or page body should scroll.

### 4.3 Global listening player versus DJ decks

This distinction is mandatory.

SAYT may have a global listening/preview player inspired by Mochy's persistent mini-player and immersive full player. That player is **not** the same thing as Deck A or Deck B.

- The global player is for preview/listening/discovery and local music playback under its own state model.
- DJ decks are performance channels with their own loading eligibility, transport, pitch, beatgrid, cue/loop state, mixer routing and audio engine control.
- A search result or global player track must not automatically be deck-loadable.
- Provider capabilities and rights must be checked before a track is allowed into a deck, recording route, cache or export workflow.
- Switching screens must not silently alter deck playback or transport.
- The UI must clearly indicate whether the user is previewing a song or performing it in a deck.
- The global player is hidden in DJ and Studio and is not built, wired or exposed in the first UI slice. Before implementation, an ADR must define output routing and isolation, behaviour while decks are playing, cue-bus availability, device selection, decode/resource budgets, hotkey ownership and failure behaviour. Until a cue/preview bus exists, preview audio must not reach the master output.

## 5. Screen and experience guidance

### 5.1 Home — welcoming, useful and content-led

**Status: deferred; not in the first UI slice.** The following remains the product direction for a later approved slice.

Follow Mochy's Home pattern closely:

- a prominent hero area with a contextual recommendation, recent project, recent track, pinned playlist, or a genuine next action;
- horizontally browsable shelves/sections such as Recently Played, Most Played, Pinned, Recent Projects, Prepared Tracks, Playlists and Crates;
- section titles that lead to a full collection view;
- media artwork with consistent shapes and graceful loading;
- a persistent compact player when a global preview/listening session is active;
- an empty state that invites the user to import or open music without pretending the library is full;
- a useful first-launch state that explains how to add a folder, start a project or open the DJ workspace.

Do not hardcode fake recommendation shelves or sample tracks. When data is missing, the visual structure should adapt to real recent items, pinned items, useful actions or an intentional empty state.

### 5.2 Search / Discover — fast, clear and unified

**Status: deferred; not in the first UI slice.** The following remains the product direction for a later approved slice.

Learn from Mochy's search experience:

- search is discoverable and easy to open from anywhere;
- an initial state can show useful categories, genres, moods or recent searches when supported by real data;
- suggestions should appear quickly and be keyboard navigable;
- after query entry, expose clear type filters such as All, Local, Songs, Albums, Artists and Playlists only where implemented providers can really return those categories. Exclude Videos under the current provider rules;
- local library results should be available without network access;
- distinguish source/provider, local availability, account requirements and capabilities;
- preserve query/filter state when appropriate;
- show useful loading, no-results, partial-results, provider-unavailable, offline and rate-limit states;
- never claim a provider is connected if it is not;
- no search result gains deck-load/caching/recording rights merely because it appears in search.

### 5.3 Library — the user's music, not a fake catalogue

The Library should feel like a comfortable, well-organised personal collection, not a database admin page.

Library browse is the default landing. Preserve the existing dense Screen 02 manager as a separate “Manage” view; this direction does not replace or remove its reconciliation and management workflows.

Use content-specific filters and views for:

- All;
- Local files;
- Playlists / crates;
- Liked / favourites;
- History / recently played;
- Imported collections;
- Cached / downloaded items only where these concepts are legally supported and genuinely implemented;
- External/removable devices where present.

Use well-composed artwork tiles for playlists/collections and an efficient, readable track list for large libraries. Give the user actions such as open, play/preview, add to playlist/crate, inspect, prepare, locate file, relink or load to deck only when the operation is actually eligible. Keep source path and metadata provenance accessible without overwhelming the main view.

### 5.4 Now Playing — immersive and emotionally engaging

**Status: deferred; not in the first UI slice. Lyrics additionally require an identified source and licence before design or implementation.**

Borrow Mochy's strongest player principles:

- an immersive player surface with large genuine artwork or relevant media visual;
- background/ambient treatment derived from the current cover when available;
- clear song title, artist, album and source/format badges when truthful;
- a clean seek/progress surface;
- clear, generous play/pause/previous/next controls;
- lyrics as a deliberate secondary view/panel if available and synced;
- contextual song actions grouped behind a compact menu;
- a smooth transition from mini-player to full-player and back;
- track changes and ambient colour shifts that feel connected.

Keep the full player focused. Do not add DJ-only controls to the global player. Do not show fake format labels, fake waveforms, fake lyrics or a progress bar disconnected from actual playback position.

### 5.5 Mini-player / persistent playback dock

**Status: deferred; not in the first UI slice.** It remains a later product direction and is hidden in DJ and Studio pending the routing ADR and cue/preview-bus safety gate in §4.3.

The compact player should remain available across Home, Search and Library when a global preview/listening session exists. It should show only the essential information and actions. It should not consume excessive vertical space or cover content. It should support open full player, play/pause, skip when supported and a truthful current state.

It must never be confused with Deck A/B transport. In the DJ workspace, the global player may be hidden, compacted or clearly labelled as Preview so that the decks remain the authoritative performance surface.

### 5.6 Settings and customisation

Follow Mochy's searchable, categorised approach:

- one consistent settings entry point;
- a searchable settings index;
- useful categories rather than one endless scroll;
- current values and control descriptions;
- immediate preview for purely visual options;
- explicit Save/Apply when a setting has side effects or requires restart;
- Reset to defaults with confirmation where needed;
- clear platform/device/provider status and actionable errors;
- no developer scaffolding in normal production settings.

Appearance customisation should be meaningful and visual:

- original SAYT theme presets;
- user-adjustable accent options within accessible constraints;
- light/dark appearance only if both are fully designed and tested;
- surface contrast and density settings where valuable;
- corner/shape options appropriate to the component category;
- blur/ambient visual intensity with a low-performance mode;
- motion intensity and reduced-motion support;
- navigation/toolbar arrangement where practical;
- player layout/style presets;
- real-time preview and persisted preferences.

Do not expose every internal token as a raw hex field to ordinary users. Provide thoughtful presets and advanced controls as a secondary layer.

### 5.7 DJ and Studio workspaces

Mochy is the overall polish reference, not a reason to make professional workspaces look like a streaming music app.

For DJ and Studio:

- maintain the approved Stitch functional composition for decks, waveforms, mixer, effects, sampler and timeline editors;
- borrow Mochy's typography quality, visual restraint, contextual menus, transitions, layered surfaces, clarity, and cohesive navigation;
- make the current workspace state obvious;
- use controls sized and shaped for precision;
- allow panels to collapse, resize or rearrange where the workflow requires it;
- keep critical performance controls visible and avoid hiding transport/tempo/level information behind decorative chrome;
- provide efficient keyboard and hardware access;
- ensure meters, waveforms, positions, BPM, beatgrids, cue states and device states are real.

Do not convert the central mixer into large soft cards or apply artwork-derived blur behind high-density control surfaces where it harms readability.

## 6. SAYT's own theme and brand translation

### 6.1 Colour policy

SAYT must use its approved semantic colour system, not Mochy's accent palette. Existing documented SAYT colours are a starting hypothesis and must be reconciled with original PNG references before becoming canonical. The first design audit must produce a colour-source comparison table including:

- the current runtime CSS/token values;
- `DESIGN.md` values;
- HTML export values;
- exact sampled values from relevant PNG regions;
- evidence-based semantic mapping recorded by Codex and checked by an independent reviewer; founder product acceptance remains final.

Preserve clear meanings for Deck A, Deck B, transport, active/selected, warning, error/clipping, success, disabled and focus. Accent customisation must not make status meanings inaccessible or inconsistent. Check WCAG 2.2 AA contrast for text and controls.

### 6.2 Typography policy

Use the SAYT-approved typography rather than blindly adopting Mochy's Inter-only desktop setup. Existing SAYT references call for Space Grotesk for titles/hardware labels, Inter for general UI and JetBrains Mono for telemetry. Verify the actual bundled fonts, available weights, licences, fallback and rendering at Windows DPI settings. Do not depend on remote fonts at runtime. Typography must look deliberate at every supported scale.

### 6.3 Artwork policy

Use original/user/provider-authorised art and metadata. Do not copy Mochy screenshots, sample album art, logo, illustrations, icon assets, shaders or branded player themes into SAYT. Use the public interface as a behavioural and quality reference, then create original SAYT visual treatments.

## 7. Component system Codex should build or reconcile

Codex must inspect the existing component architecture before introducing new abstractions. The target is a coherent system, not a component rewrite for its own sake.

Recommended component families:

- `AppShell`, `NavigationRail`, `WorkspaceHeader`, `GlobalSearchLauncher`;
- `HomeHero`, `ContentShelf`, `ArtworkTile`, `PlaylistTile`, `TrackRow`, `CollectionHeader`;
- `SearchInput`, `SearchSuggestionList`, `SearchFilterBar`, `SearchResultGroup`, `ProviderBadge`;
- `MiniPlayer`, `FullPlayer`, `PlayerArtwork`, `PlaybackProgress`, `LyricsPanel`;
- `ContextMenu`, `CommandMenu`, `Popover`, `Sheet`, `Dialog`, `Toast`, `Tooltip`;
- `SettingsShell`, `SettingsSearch`, `SettingsCategoryList`, `SettingsGroup`, `AppearancePreview`;
- `EmptyState`, `LoadingSkeleton`, `ErrorPanel`, `OfflineNotice`, `PermissionNotice`;
- DJ/Studio-specific controls based on the current Stitch and domain requirements.

Each component must define supported states and semantics. Avoid component proliferation when an existing component can be extended safely. Build a token layer first; components must consume semantic tokens rather than hardcoded colours and unrelated radius values.

## 8. Interaction and state rules

For every visible control:

1. Perform the real advertised operation and reflect the authoritative result; or
2. Be disabled with a precise reason and a path to meet the prerequisite; or
3. Be removed until implemented.

Required states for every applicable component:

- default;
- hover;
- keyboard focus-visible;
- pressed/active;
- selected/current;
- disabled with reason;
- loading/progress;
- success only after successful operation;
- empty;
- error and retry;
- offline/provider unavailable where relevant.

Keyboard and pointer interaction must both be first-class on desktop. Drag-only or hover-only actions need keyboard/context-menu alternatives. Do not require touch gestures to complete desktop workflows. If swipe/drag gestures are supported, also provide conventional keyboard/mouse controls.

## 9. Performance, accessibility and desktop behaviour

- Target WCAG 2.2 AA for text, controls and focus.
- Provide full keyboard navigation, logical focus order, focus restoration after overlays and accessible names/roles/values.
- Respect Windows high-contrast and reduced-motion preferences.
- Keep blur, shaders, ambient artwork and animation GPU/CPU bounded; provide quality fallback settings.
- Do not run artwork blur, metadata parsing, search requests or layout-heavy work on the audio callback or UI critical path.
- Do not update the whole React application at audio telemetry frequency.
- Maintain stable panel sizes and avoid layout shifts when artwork, fonts or metadata load.
- Test 1440×900 and 1280×800 as baseline desktop sizes, then 1024×768 and narrower widths to define compact layouts. The 480 px layout should be treated as a responsive behaviour test, not a promise that the full DJ workstation is comfortable at phone width.
- Support Windows 11 first for the initial desktop release, while preserving the cross-platform architecture and CI matrix. Do not claim Linux/macOS product support only because CI compiles there.
- Use native Windows window chrome unless an approved, accessible cross-platform custom-chrome design is explicitly chosen. The Mochy desktop reference cannot settle SAYT's window-chrome decision by itself.

## 10. Design implementation and verification protocol

### Phase A — collect actual references

- Obtain the original Stitch ZIP and verify its recorded SHA-256.
- Use only permitted Mochy references: the official website and wiki, official public product images, official GitHub Releases metadata only, and recordings supplied by the founder. Record URL, access date and observation. Do not inspect source code, repository trees, commits or issues.
- During mandate Phases 0, 1 and 9 as applicable, capture the current SAYT Tauri application at canonical viewports using the real app runtime; preserve the baseline before changing the corresponding surface.
- Capture implemented SAYT surfaces and states. Deferred Home, Search/Discover and global-player surfaces are not required evidence for the first slice.
- Record app commit SHA, build identity, OS, DPI/scaling, viewport, data fixture/real library status and capture timestamp.
- Obtain permitted current public Mochy reference images and record URLs/date; do not rely on stale cached images.

### Phase B — audit without implementing

Create a structured comparison matrix for each relevant SAYT surface:

- information hierarchy;
- navigation and discoverability;
- content structure;
- composition and proportions;
- density and negative space;
- typography;
- artwork and media treatment;
- surfaces, borders, blur and elevation;
- interaction/transition behaviour;
- empty/loading/error/offline states;
- accessibility and responsive behaviour.

Attach evidence and mark observations as Fact, Inference or Unknown. Claude, or an independent read-only Codex reviewer when Claude is unavailable, scores design fidelity from implementation-owner-supplied evidence; the implementation owner does not score its own work.

Claude performs the independent design review from captures and permitted reference sources when available; otherwise use a read-only Codex reviewer. Codex prepares evidence and implements choices inside the accepted direction. The founder decides whether any proposed finding that changes product scope or meaning becomes a requirement; final product/milestone acceptance remains founder-owned.

### Phase C — establish a canonical SAYT design system

Create or update:

- `docs/DESIGN_SYSTEM.md` — canonical tokens, type, spacing, surfaces, iconography, responsive breakpoints, motion and accessibility;
- `docs/DESIGN_IMPLEMENTATION_MAP.md` — every page/component and its reference/state/implementation;
- `docs/DESIGN_AUDIT_EVIDENCE.md` — implementation Codex's factual capture inventory and measurements only; `docs/DESIGN_AUDIT_MOCHY.md` — independent review report with the actual reviewer named;
- `docs/DECISION_REGISTER.md` — owner choices such as palette mapping, window chrome and nav labels.

Do not use conflicting CSS constants as an informal source of truth.

### Phase D — rebuild a design vertical slice

The following remains a valid first focused slice within mandate Phase 9; no separate Package 2 release is required:

- design-token layer, motion tokens after profiling, and accessibility baseline;
- `AppShell`, navigation rail, workspace header, consistent overlay/menu primitives, native Windows window chrome, and truthful platform labels/shortcut glyphs;
- Library browse using real data while preserving the existing dense Manage view;
- Settings shell with search and categories hosting existing settings;
- truthful empty, loading, error and disabled-with-reason states;
- DJ workspace hosted inside the shell without changing its Stitch composition. Any chrome reduction is a logged deviation requiring approval.

Home, Search/Discover, mini-player, immersive player, lyrics, artwork-derived ambient backgrounds, provider-driven content, Studio shell redesign beyond inheriting the shell, and unapproved accent customisation are deferred from this first slice. Do not expose a global player in DJ or Studio before the routing ADR and cue/preview-bus safety gate in §4.3.

Do not replace all screens at once. One vertical slice must be implemented, tested, captured and independently reviewed before applying the pattern broadly.

### Phase E — visual comparison

For each completed slice:

- capture the actual Tauri app at the same viewport and DPI as the reference;
- compare side-by-side and via overlay/difference tooling where useful;
- inspect typography, alignment, clipping, spacing, contrast, motion and interactive states;
- record each deviation and whether it is intentional, required by platform, caused by functionality, or a defect;
- fix the highest-impact mismatches before polishing tiny details;
- include a before/after bundle tied to exact commit SHA.

A browser/Vite-only screenshot is not runtime acceptance for the desktop application.

## 11. Severity and correction priority

- **P0 — Blocker:** unusable navigation, inaccessible main task, broken layout, severe clipping/overlap, false state, destructive interaction or visually misleading critical controls.
- **P1 — Major:** clearly incorrect hierarchy/composition, wrong density, large geometry mismatch, inconsistent page shell, unreadable type, missing core player/nav behaviour or nonfunctional primary action.
- **P2 — Moderate:** inconsistent card/row styles, spacing, motion, icon weights, menu alignment, imperfect cover crop, missing secondary states.
- **P3 — Polish:** tiny alignment differences, subtle easing, minor hover details or nonessential decorative refinement.

Fix P0/P1 before broad new feature work. Do not spend time perfecting P3 while a major composition mismatch remains.

## 12. Copyright, licensing and clean-room boundary

The request is to follow Mochy's UX and premium feel very closely, not to copy its source or ship its artwork/brand.

- Do not read, clone, search or quote Mochy's Android or desktop source code. Do not copy its source, shaders, icons, logo, illustrations, artwork, microcopy, theme implementations or screenshots into SAYT. Any future request to use Mochy material requires a separate legal review and explicit founder decision before that work begins.
- Do not copy/paste code, shader files, design tokens, icons, illustrations, artwork, assets, app logo, exact microcopy or distinctive player theme implementations.
- Do not bundle Mochy's app or its third-party modules as part of SAYT.
- Do not present SAYT as affiliated with, endorsed by or compatible with Mochy.
- Reimplement product patterns and interaction concepts clean-room using SAYT's existing React/TypeScript/Tauri/Rust architecture.
- Independently verify licences for fonts, icons, media, shaders, codecs, plugins and other assets used by SAYT.

A visual/interaction reference does not grant SAYT music catalogue, source, caching, playback, recording or distribution rights. Keep music-provider eligibility and rights controls separate from design decisions.

## 13. Required deliverables from Codex before major UI implementation

During mandate Phase 9, Codex produces and updates these records from the live repository and permitted references, alongside implementation rather than as a prerequisite approval package:

1. `docs/MOCHY_REFERENCE_RESEARCH.md` — observations from permitted sources only, with URLs, access date and provenance; no source-code inspection.
2. `docs/DESIGN_AUDIT_EVIDENCE.md` — implementation Codex's factual capture inventory and measurements only. `docs/DESIGN_AUDIT_MOCHY.md` is the independently scored report, attributed to Claude or the read-only Codex reviewer who actually performed it.
3. `docs/DESIGN_SYSTEM.md` — one canonical SAYT theme and component language.
4. `docs/DESIGN_IMPLEMENTATION_MAP.md` — page-to-component-to-domain behaviour/state matrix.
5. `docs/PROJECT_STATUS.md` and `docs/VERIFICATION_EVIDENCE.md` — exact evidence, capture bundle and remaining work.

Codex attaches a screenshot bundle (or committed evidence paths) for independent review as each focused slice is ready. Claude reviews when available; otherwise a read-only Codex reviewer performs the independent pass. Resolve P0/P1 findings before broadening the slice. Routine design choices inside this accepted direction remain delegated to Codex. The founder retains final product/milestone acceptance and authority over material changes to accepted scope, meaning, rights, safety or data ownership.

## 14. Acceptance criteria — what “Mochy-level SAYT” means

A SAYT release candidate meets this design direction only when:

- primary navigation is coherent and stable across all workspaces;
- Home is content-led and genuinely useful with real data and thoughtful empty states;
- Search feels immediate, contextual and discoverable, with truthful source/provider state;
- Library feels like a personal music collection, not a raw admin interface;
- global mini-player and immersive player are visually coherent, responsive and connected to real playback;
- settings and customisation are searchable, organised and previewable;
- artwork/ambient treatments are premium but performant and accessible;
- interactions and transitions are consistent, tactile and non-blocking;
- DJ/Studio screens retain professional control density and all genuine domain capabilities;
- every state has truthful loading, empty, error, offline, disabled and success feedback;
- no fake data, fake meters, fake connection state or ornamental nonfunctional controls exist;
- side-by-side Tauri captures pass independent design review and founder acceptance;
- the application remains responsive under normal use and audio load;
- all bundled assets have documented licences.

## 15. Ready-to-use Codex directive

> **New founder design direction:** SAYT's overall UI/UX must follow Mochy very closely in its premium feel, navigation logic, content-led Home, discovery/Search, Library organisation, persistent mini-player, immersive full player, settings/customisation, interaction feedback, transitions, layering and visual polish — but expressed entirely through SAYT's own brand, theme, palette, typography, icons and specialist DJ/Studio workflows. Read `SAYT_MOCHY_INSPIRED_UI_UX_DESIGN_DIRECTION.md` in full. Treat it as an authoritative supplement to `SAYT_CODEX_MASTER_IMPLEMENTATION_GUIDE.md`.
>
> Do not interpret this as a superficial recolour, a generic dashboard redesign or permission to copy Mochy's source/assets. Mochy is the primary UX/polish reference; Stitch is the specialist DJ/Studio composition reference; SAYT owns its brand and semantics. Preserve the clear distinction between global preview/listening playback and DJ deck playback.
>
> Follow the current autonomous mandate's Phase 9 and the preserved product/technical gates. The older Package 1/2 release sequence in master guide §29 is historical. Use permitted public-facing Mochy product material and founder-supplied recordings; do not inspect source code. Codex records factual measurements and prepares actual Tauri captures at exact viewports. Claude independently reviews the evidence when available; if unavailable, use a read-only Codex reviewer. Founder product and milestone acceptance remains final.
>
> Implement Phase 9 in focused, reviewed slices. The first slice may cover the approved design-token layer, motion tokens after profiling, accessibility baseline, `AppShell` and shell primitives, Library browse with the existing Manage view preserved, a Settings shell around existing settings, truthful states, and the DJ workspace hosted without changing its Stitch composition. Native Windows window chrome remains a working default. Home, Search/Discover, global player/mini-player, lyrics, artwork-derived ambient backgrounds, provider-driven content and Studio shell redesign may follow as later Phase 9 slices; these are not removed from full product scope. Do not expose a global player in DJ or Studio before the routing ADR and cue/preview-bus safety gate. Keep audio/CI/Screen 04 acceptance gates and product-scope decisions in force. Use the normal scoped PR process and merge after required review and exact-head CI pass. Do not use destructive Git actions or make unapproved architecture or licence changes.

## 16. Reference links and evidence notes

- Official Mochy product site: <https://mochy.fun/>.
- Official Mochy wiki: <https://mochy.fun/wiki/>.
- Android source (GPL-3.0): <https://github.com/realidkroo/Mochy-Music>.
- Desktop source (GPL-3.0): <https://github.com/ryukeicii/Mochy-Desktop>.
- Desktop public showcase image: <https://mochy.fun/assets/img/app-desktop.webp>.
- Home image: <https://mochy.fun/assets/img/app-home.webp>.
- Flagship player image: <https://mochy.fun/assets/img/app-flagship.webp>.
- Turntable player image: <https://mochy.fun/assets/img/app-turntable.webp>.

The Android and Desktop source-code repository URLs above are retained for historical provenance; do not open or inspect source code, repository trees, commits or issues. The only permitted GitHub route is the direct [official Android Releases page](https://github.com/realidkroo/Mochy-Music/releases), for public release metadata only. Do not navigate through the repository root, browse source or download source/assets; see the master guide §35.6.

**Research notes (12 December 2026):** the official site described Mochy Desktop as alpha; the official wiki described primary navigation, Home shelves, Search, Library filters, mini/full player, styles, lyrics and settings. The historical desktop-source observations are preserved as provenance only and do not authorise current source access. These are not assertions that Mochy is production-ready or that its implementations should be reused.

**1.0.1 — 17 December 2026.** Applied Governance Amendment v2.1.1. Added the information-architecture map and first-slice gates; marked Home, Search, player, lyrics and ambient treatments deferred; retained Library Manager as “Manage”; excluded Videos; assigned scoring to Claude and factual evidence to Codex; formalised clean-room limits and native Windows chrome as a working default. The v1.0.0 baseline remains preserved in Git history. No long-range product scope was removed.

**1.0.2 — 20 December 2026.** Aligned execution with the founder's autonomous product mandate. Removed the routine Package 1/2 founder-release and intermediate-acceptance gates while preserving the full product direction, focused-slice workflow, independent review, founder final product acceptance, specialist Stitch composition, and global-player/deck safety gate. Clarified that public GitHub Releases metadata is permitted while source-code inspection remains prohibited. The v1.0.0 baseline remains preserved in Git history.

**1.0.3 — 20 December 2026.** Restricted permitted Mochy GitHub research to the direct official Android Releases page and release metadata only. Aligned colour-token reconciliation with delegated routine Phase 9 work while retaining owner escalation for material changes to accepted brand meaning. Preserved the v1.0.0 baseline and full product direction.

---

**North star:** SAYT should feel as effortless, alive, coherent and premium as the experience that made the owner admire Mochy — while being an original, professional, deeply capable music workstation with its own identity.
