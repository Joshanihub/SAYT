SAYT — Mochy-Inspired UI/UX Design Direction
Document type: Founder-approved design direction and implementation reference
Version: 1.0.1
Prepared: 12 December 2026
Amended: 17 December 2026
Applies to: SAYT desktop shell, Home, Search/Discover, Library, Music Hub, Bridge, global listening player, settings/customisation, and the visual/interaction finish across DJ and Studio workspaces.
Status: Adopt as the primary UX reference; final visual tokens and platform details remain subject to comparison with the supplied Stitch PNGs and founder approval.

## 0. Executive direction — the decision

SAYT's overall user experience should follow Mochy's product experience very closely. The owner is explicitly asking for Mochy's sense of premium polish, ease, visual confidence, fluidity, content presentation, information architecture and interaction design, expressed through SAYT's own visual identity and product language.

This is not a request to borrow one or two visual details. Mochy is now the primary reference for how SAYT should feel to use:

- effortless and inviting rather than technical and intimidating;
- visually rich without being cluttered;
- fluid and tactile without being animated for decoration;
- content-led rather than panel-led;
- coherent across home, search, library, player, settings and customisation;
- personal and configurable without presenting a wall of settings;
- premium through typography, spacing, media presentation, transitions, restraint and consistency.
  SAYT must implement the same level of care and many of the same UX patterns, while remaining recognisably SAYT: original brand, colour system, typography, icons, illustrations, labels, assets, product hierarchy and DJ/Studio workflows.

Core design statement: Mochy's UX sensibility and interaction quality, expressed through SAYT's own brand and professional music-workstation capabilities.

Do not interpret “our own theme” as “keep the current rough UI and just recolour it.” The whole design language, component system, layout behaviour, visual rhythm, motion, feedback and content hierarchy must be brought up to the intended quality level.

## 1. What was inspected

The following public materials were inspected on 12 December 2026:

1. Mochy's official website: https://mochy.fun/.
1. Mochy's official user-facing wiki: https://mochy.fun/wiki/.
1. Mochy's official Android source repository: https://github.com/realidkroo/Mochy-Music.
1. The desktop source repository linked from the official site: https://github.com/ryukeicii/Mochy-Desktop.
1. The official desktop overview image: https://mochy.fun/assets/img/app-desktop.webp.
1. Public product images for Home, Flagship player and Turntable player on the official site.

Items 3–4 (the Android and Desktop source repositories) are historical research inputs only. Implementers must not read, clone, search or quote those repositories; follow the clean-room protocol in §12 and the master guide §35.6. The historical source inspection is not repeated.

### 1.1 Important status limitation

The 12 December 2026 research record states that Mochy's official site described Mochy Desktop as alpha and that its desktop repository README reported a pause in desktop development. These are dated observations, not current product-status claims. Codex and Claude must not assume an alpha implementation is final, stable or suitable for production reuse.

The inspected Mochy Desktop code is a public reference for understanding design intent and layout behaviour. It is not an instruction to copy its source code into SAYT.

### 1.2 High-level interface observations

The public documentation and historical research record describe several UX patterns:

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
  The Android wiki documents Home, Search, Library and Profile navigation, a mini-player, hero content, shelves, a full player, player styles, lyrics, Library filters and categorised settings. The desktop observations recorded during historical research are not permission to access or inspect repository source. Profile is not a SAYT destination; SAYT remains local-first.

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
  Existing documented SAYT colours are provisional until the original Stitch PNGs are checked. Current v1.1 references include #08090B, #111318, #191D23, #242830, text #F5F6F2, #A7ADB5, #747C86, Deck A lime #C7F36B, Deck B cyan #38BDF8, coral #F43F5E and amber #FB923C. Claude's review found that exported HTML also contains different values. Do not silently choose between the HTML and PNG. The approved PNG pixels and a founder decision must establish canonical tokens. The fixed semantic role of Deck A and Deck B must remain consistent; any broader accent-tint customisation must not make deck identity or safety states ambiguous.

### 2.3 Stitch — specialist workstation composition

The supplied Stitch package remains a major reference for professional DJ and Studio workspaces, especially:

- deck geometry and waveform hierarchy;
- central mixer and control placement;
- Effects Rack and Sampler layout;
- Studio arrangement, mixing console, piano roll, clip launcher and sequencer;
- dense functional controls and the machined hardware language.
  Do not discard those specialist workflows to force every screen into a streaming-player layout. Instead, give these workspaces the same Mochy-level fit, finish and interaction quality: consistent shell, beautiful content surfaces, strong type, clean transitions, precise feedback and thoughtful contextual controls.

### 2.4 Authority when sources conflict

Follow the master guide §2.1. Reference authority is partitioned by surface category, not ranked globally: Mochy UX governs the global shell, Library browsing, Settings and related surfaces; Stitch PNGs and `DESIGN.md` govern the specialist compositions and dense-management content assigned to Stitch. SAYT owns its brand and functional semantics. Exported HTML is only a secondary structural clue; current implementation and agent assumptions are not authority.
If a conflict changes product meaning, navigation, deck identity, data ownership, persistence, accessibility, provider permissions or audio behaviour, document the conflict and obtain founder approval. Do not hide it inside CSS.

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

- Media-led composition: genuine artwork and track imagery can create atmosphere and visual identity. Use cover-derived ambient gradients/blur sparingly, never as an excuse to make text low contrast.
- Layering with restraint: use a few well-defined surface levels, translucent overlays and subtle strokes. Do not put a glass card around every control.
- Strong typography: deliberate size/weight hierarchy, readable labels, restrained metadata and consistent numeric/telemetry typography.
- Intentional shapes: rounded surfaces where they communicate browsing/media; precision rectangular or chamfered forms for DJ hardware controls where the Stitch reference requires them. Do not apply one corner radius to everything.
- Real visual focus: the current content, artwork, selected track, active deck or current Studio task should be visually obvious.
- Quiet chrome: navigation and system controls should be available without stealing attention from the work area.
- No decorative noise: remove unnecessary dividers, labels, status pills, huge empty headers, repeated cards, giant scrollbars and redundant titles.
- Consistent icon grammar: one coherent original icon family, consistent strokes, sizing and alignment; no mixed emoji/Material-symbol/Lucide styles in adjacent controls.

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

Working information architecture, subject to implemented functionality:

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

Settings has one consistent entry point in every workspace. Stage and Connect remain absent until defined and implemented. **Proposed default requiring founder confirmation:** omit unimplemented destinations from primary navigation; if shown, disable them with a precise reason. The exact final navigation labels and order require a current code and product-map audit. Avoid exposing screen IDs, environment variables, hashes or developer scaffolding.

### 4.2 Desktop shell

Use the official public desktop product imagery and documentation as high-level references, subject to the clean-room boundary in §12:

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

SAYT may have a global listening/preview player inspired by Mochy's persistent mini-player and immersive full player. That player is not the same thing as Deck A or Deck B. It is deferred from the first UI slice, is hidden in DJ and Studio, and must not be built, wired or exposed in those workspaces before the required audio-routing ADR.

- The global player is for preview/listening/discovery and local music playback under its own state model.
- DJ decks are performance channels with their own loading eligibility, transport, pitch, beatgrid, cue/loop state, mixer routing and audio engine control.
- A search result or global player track must not automatically be deck-loadable.
- Provider capabilities and rights must be checked before a track is allowed into a deck, recording route, cache or export workflow.
- Switching screens must not silently alter deck playback or transport.
- The UI must clearly indicate whether the user is previewing a song or performing it in a deck.

Before future global-player implementation, an ADR must define output routing, isolation from the master bus, behaviour while decks are playing, cue-bus availability, device selection, decode/resource budgets, hotkey ownership and failure behaviour. Until a cue/preview bus exists, preview audio must not reach the master output. The first slice excludes the mini-player, immersive player, lyrics and artwork-derived ambient backgrounds.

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
- after query entry, expose clear type filters such as All, Local, Songs, Albums, Artists and Playlists only where implemented providers can really return those categories. Exclude Videos under the current provider rules.
- local library results should be available without network access;
- distinguish source/provider, local availability, account requirements and capabilities;
- preserve query/filter state when appropriate;
- show useful loading, no-results, partial-results, provider-unavailable, offline and rate-limit states;
- never claim a provider is connected if it is not;
- no search result gains deck-load/caching/recording rights merely because it appears in search.

### 5.3 Library — the user's music, not a fake catalogue

The Library should feel like a comfortable, well-organised personal collection, not a database admin page.

The Library browse view is the default landing. Preserve the existing dense Screen 02 manager as a separate “Manage” view; this direction does not replace or remove its reconciliation and management workflows.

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

The first slice may add a Settings shell and search/categories around already implemented settings. New appearance and accent controls remain deferred until approved.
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
- DESIGN.md values;
- HTML export values;
- exact sampled values from relevant PNG regions;
- owner-approved semantic mapping.
  Preserve clear meanings for Deck A, Deck B, transport, active/selected, warning, error/clipping, success, disabled and focus. Accent customisation must not make status meanings inaccessible or inconsistent. Check WCAG 2.2 AA contrast for text and controls.

### 6.2 Typography policy

Use the SAYT-approved typography rather than blindly adopting Mochy's Inter-only desktop setup. Existing SAYT references call for Space Grotesk for titles/hardware labels, Inter for general UI and JetBrains Mono for telemetry. Verify the actual bundled fonts, available weights, licences, fallback and rendering at Windows DPI settings. Do not depend on remote fonts at runtime. Typography must look deliberate at every supported scale.

### 6.3 Artwork policy

Use original/user/provider-authorised art and metadata. Do not copy Mochy screenshots, sample album art, logo, illustrations, icon assets, shaders or branded player themes into SAYT. Use the public interface as a behavioural and quality reference, then create original SAYT visual treatments.

## 7. Component system Codex should build or reconcile

Codex must inspect the existing component architecture before introducing new abstractions. The target is a coherent system, not a component rewrite for its own sake.

Recommended component families:

- AppShell, NavigationRail, WorkspaceHeader, GlobalSearchLauncher;
- HomeHero, ContentShelf, ArtworkTile, PlaylistTile, TrackRow, CollectionHeader;
- SearchInput, SearchSuggestionList, SearchFilterBar, SearchResultGroup, ProviderBadge;
- MiniPlayer, FullPlayer, PlayerArtwork, PlaybackProgress, LyricsPanel;
- ContextMenu, CommandMenu, Popover, Sheet, Dialog, Toast, Tooltip;
- SettingsShell, SettingsSearch, SettingsCategoryList, SettingsGroup, AppearancePreview;
- EmptyState, LoadingSkeleton, ErrorPanel, OfflineNotice, PermissionNotice;
- DJ/Studio-specific controls based on the current Stitch and domain requirements.
  Each component must define supported states and semantics. Avoid component proliferation when an existing component can be extended safely. Build a token layer first; components must consume semantic tokens rather than hardcoded colours and unrelated radius values.

## 8. Interaction and state rules

For every visible control:

1. Perform the real advertised operation and reflect the authoritative result; or
1. Be disabled with a precise reason and a path to meet the prerequisite; or
1. Be removed until implemented.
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

    Phase A — collect actual references

- Obtain the original Stitch ZIP and verify its recorded SHA-256.
- Capture the current SAYT Tauri application at canonical viewports using real app runtime.
- Capture Home, Search/Discover, Library, global player, Screen 01, Screen 02 and Screen 04 where available.
- Record app commit SHA, build identity, OS, DPI/scaling, viewport, data fixture/real library status and capture timestamp.
- Obtain current public Mochy desktop/phone reference images and record URLs/date; do not rely on stale cached images.
  Phase B — audit without implementing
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
  Codex supplies factual evidence and measurements but does not score design fidelity. Claude independently scores each category 1–5 from that evidence and attaches supporting observations. Scores are review aids, not a substitute for founder judgement. Mark observations as Fact, Inference or Unknown.

Claude performs the independent design review from the released evidence bundle and permitted public references. Codex prepares factual evidence and implements only after the founder releases the phase; Codex does not score its own fidelity. The founder decides which Claude findings become requirements.
Phase C — establish a canonical SAYT design system
Create or update:

- docs/DESIGN_SYSTEM.md — canonical tokens, type, spacing, surfaces, iconography, responsive breakpoints, motion and accessibility;
- docs/DESIGN_IMPLEMENTATION_MAP.md — every page/component and its reference/state/implementation;
- docs/DESIGN_AUDIT_MOCHY.md — observed reference patterns, comparison, gap scores and approved deviations;
- docs/DECISION_REGISTER.md — owner choices such as palette mapping, window chrome and nav labels.
  Do not use conflicting CSS constants as an informal source of truth.
  Phase D — implement one founder-approved first slice
  Package 2 begins only after Claude's independent audit of the Package 1 evidence bundle and founder acceptance of the resulting plan. The first slice is limited to:

1. An approved design-token layer, motion tokens after profiling, and an accessibility baseline.
2. `AppShell`, navigation rail, workspace header and consistent overlay/menu primitives; native Windows window chrome is the working default, not a final platform decision.
3. Library browse using real data while preserving the dense Manage view.
4. A Settings shell with search/categories hosting existing settings.
5. Truthful empty, loading, error and disabled-with-reason states for those surfaces.
6. The DJ workspace hosted in the shell without changing its Stitch composition. Any chrome reduction is a logged deviation requiring approval.

Home, Search/Discover, the mini-player, immersive player, lyrics, artwork-derived ambient backgrounds, provider-driven content, Studio shell redesign beyond inheriting the shell, and accent customisation beyond approved presets remain deferred from this first slice.
Do not replace all screens at once. One vertical slice must be implemented, tested, captured and independently reviewed before applying the pattern broadly.
Phase E — visual comparison
For each completed slice:

- capture the actual Tauri app at the same viewport and DPI as the reference;
- compare side-by-side and via overlay/difference tooling where useful;
- inspect typography, alignment, clipping, spacing, contrast, motion and interactive states;
- record each deviation and whether it is intentional, required by platform, caused by functionality, or a defect;
- fix the highest-impact mismatches before polishing tiny details;
- include a before/after bundle tied to exact commit SHA.
  A browser/Vite-only screenshot is not runtime acceptance for the desktop application.

## 11. Severity and correction priority

- P0 — Blocker: unusable navigation, inaccessible main task, broken layout, severe clipping/overlap, false state, destructive interaction or visually misleading critical controls.
- P1 — Major: clearly incorrect hierarchy/composition, wrong density, large geometry mismatch, inconsistent page shell, unreadable type, missing core player/nav behaviour or nonfunctional primary action.
- P2 — Moderate: inconsistent card/row styles, spacing, motion, icon weights, menu alignment, imperfect cover crop, missing secondary states.
- P3 — Polish: tiny alignment differences, subtle easing, minor hover details or nonessential decorative refinement.
  Fix P0/P1 before broad new feature work. Do not spend time perfecting P3 while a major composition mismatch remains.

## 12. Copyright, licensing and clean-room boundary

    The request is to follow Mochy's UX and premium feel very closely, not to copy its source or ship its artwork/brand. Historical source inspection is recorded in §1; implementers must not repeat it.

- Do not read, clone, search or quote Mochy's Android or Desktop source code.
- Do not copy/paste code, shader files, design tokens, icons, illustrations, artwork, assets, app logo, exact microcopy or distinctive player theme implementations.
- Do not bundle Mochy's app or its third-party modules as part of SAYT.
- Do not present SAYT as affiliated with, endorsed by or compatible with Mochy.
- Reimplement product patterns and interaction concepts clean-room using SAYT's existing React/TypeScript/Tauri/Rust architecture.
- Independently verify licences for fonts, icons, media, shaders, codecs, plugins and other assets used by SAYT.
  A visual/interaction reference does not grant SAYT music catalogue, source, caching, playback, recording or distribution rights. Keep music-provider eligibility and rights controls separate from design decisions.

Clean-room protocol for Codex implementers:

1. Permitted inputs are the official Mochy website and wiki, official public product images, and screen recordings supplied by the founder. Record URL, access date and observation.
2. Do not read, clone, search or quote Mochy's Android or Desktop source code. Historical source inspection recorded in §1 is not repeated by implementers.
3. Do not copy Mochy source, shaders, icons, logo, illustrations, artwork, microcopy, theme implementations or screenshots into SAYT, its repository, tests or docs. Link references or store images outside the repository.
4. Describe behaviours in SAYT's own words; do not transcribe Mochy copy. Do not imply affiliation, endorsement or compatibility.
5. Any proposed reuse of material or matching of a distinctive composition requires qualified legal review and an explicit founder decision. This is an engineering control, not legal advice.

## 13. Required deliverables from Codex before major UI implementation

After founder release, Codex must produce and update these records from the live repository and permitted references: 7. docs/MOCHY_REFERENCE_RESEARCH.md — observations from permitted sources only, with URL, access date and provenance; no source-code inspection. 8. docs/DESIGN_AUDIT_EVIDENCE.md — Codex's factual capture inventory and measurements only. `docs/DESIGN_AUDIT_MOCHY.md` is Claude's independently scored report as adopted by the founder. 9. docs/DESIGN_SYSTEM.md — one canonical SAYT theme and component language. 10. docs/DESIGN_IMPLEMENTATION_MAP.md — page-to-component-to-domain behaviour/state matrix. 11. docs/PROJECT_STATUS.md and docs/VERIFICATION_EVIDENCE.md — exact evidence, capture bundle and remaining work.
Codex must attach a screenshot bundle (or committed evidence paths) for Claude to inspect after the founder releases Package 1. Claude returns a severity-ranked design gap report and proposed changes. The founder decides whether to accept them. Only after Claude's audit and founder acceptance may Codex implement Package 2.

## 14. Acceptance criteria — what “Mochy-level SAYT” means

    These are long-range product acceptance criteria, not permission to skip the package gates or implement deferred surfaces early. A SAYT release candidate meets this design direction only when:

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

    New founder design direction: SAYT's overall UI/UX must follow Mochy very closely in its premium feel, navigation logic, content-led Home, discovery/Search, Library organisation, persistent mini-player, immersive full player, settings/customisation, interaction feedback, transitions, layering and visual polish — but expressed entirely through SAYT's own brand, theme, palette, typography, icons and specialist DJ/Studio workflows. Read SAYT_MOCHY_INSPIRED_UI_UX_DESIGN_DIRECTION.md in full. Treat it as an authoritative supplement to SAYT_CODEX_MASTER_IMPLEMENTATION_GUIDE.md.

Do not interpret this as a superficial recolour, a generic dashboard redesign or permission to copy Mochy's source or assets. Mochy is the primary UX/polish reference for its assigned surface categories; Stitch is the specialist DJ/Studio composition reference; SAYT owns its brand and semantics. Preserve the clear distinction between global preview/listening playback and DJ deck playback.

Follow the package gates in the master guide §29. Do not begin design evidence work until Priorities 0–3 have been reported and the founder releases Package 1. Use only the official Mochy website/wiki, official public product images and founder-supplied recordings; do not read or inspect Mochy source repositories. Codex records factual measurements and prepares actual Tauri captures at exact viewports. Claude independently scores the released evidence bundle; the founder decides which findings become requirements.

Package 2 begins only after Claude's independent audit and founder acceptance. Its first slice is limited to the approved design-token layer, motion tokens after profiling, accessibility baseline, `AppShell` and shell primitives, Library browse with the existing Manage view preserved, a Settings shell around existing settings, truthful states, and the DJ workspace hosted without changing its Stitch composition. Native Windows window chrome is a working default. Home, Search/Discover, global player/mini-player, lyrics, artwork-derived ambient backgrounds, provider-driven content, Studio shell redesign beyond inheriting the shell, and unapproved accent customisation are deferred. Do not expose a global player in DJ or Studio before the routing ADR and cue/preview-bus safety gate. Keep audio/CI/Screen 04 acceptance gates and owner-approved sequencing in force. No main merge, no destructive Git actions, no unapproved architecture or licence changes.

## 16. Reference links and evidence notes

    The source-repository links below are retained as historical provenance only. Codex implementers must not access or inspect them; see §12.

- Official Mochy product site: https://mochy.fun/.
- Official Mochy wiki: https://mochy.fun/wiki/.
- Android source repository (historical link; no implementer access): https://github.com/realidkroo/Mochy-Music.
- Desktop source repository (historical link; no implementer access): https://github.com/ryukeicii/Mochy-Desktop.
- Desktop public showcase image: https://mochy.fun/assets/img/app-desktop.webp.
- Home image: https://mochy.fun/assets/img/app-home.webp.
- Flagship player image: https://mochy.fun/assets/img/app-flagship.webp.
- Turntable player image: https://mochy.fun/assets/img/app-turntable.webp.
  Research notes dated 12 December 2026: historical research described Mochy Desktop as alpha and reported that desktop development was paused. The official wiki was recorded as describing primary navigation, Home shelves, Search, Library filters, mini/full player, styles, lyrics and settings. Desktop observations in the original research are historical only; implementers must not inspect source. These notes are not current product-status claims and are not permission to reuse Mochy's implementations.
  North star: SAYT should feel as effortless, alive, coherent and premium as the experience that made the owner admire Mochy — while being an original, professional, deeply capable music workstation with its own identity.

Change log

**1.0.1 — 17 December 2026.** Applied Governance Amendment v2.1.1. Added the information-architecture map and first-slice gates; marked Home, Search, player, lyrics and ambient treatments deferred; retained Library Manager as “Manage”; excluded Videos; assigned scoring to Claude and factual evidence to Codex; formalised clean-room limits and native Windows chrome as a working default. The v1.0.0 baseline remains preserved in Git history. No long-range product scope was removed.
