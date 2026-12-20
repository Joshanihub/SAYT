# SAYT design system

**Status:** PROPOSED; semantic mappings remain provisional pending original-PNG sampling and runtime reconciliation<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-20<br>
**Version:** 0.1.6

## Authority and preservation

The immutable design reference is [`design/reference/exports/SAYT-Stitch-v1.zip`](../design/reference/exports/SAYT-Stitch-v1.zip), SHA-256 `E97F43E20EDE4BC3993CFB8E4177BB53C3AF6296C58AEE11E0E1DAA347A4B2F1`. Its shared specification is `design/reference/SAYT-Stitch-v1/stitch_sayt_dj_audio_studio/sayt_audio_performance_engine/DESIGN.md`; its 13 screen references are indexed in [`design/reference/README.md`](../design/reference/README.md). Preserve reference images at their native proportions. Generated `code.html` is a reference, not production implementation. Never copy its fictitious telemetry or track data.

## Visual direction and tokens

Precision dark-mode music hardware: dense and tactile, readable in low light, with high-contrast active signals, hairline dividers, recessed controls, and restrained glow. Keep visual telemetry subordinate to real engine state.

| Semantic role            | Stitch reference value (provisional) | Current CSS token / use                              |
| ------------------------ | ------------------------------------ | ---------------------------------------------------- |
| Canvas                   | `#08090B`                            | `--canvas`; window/workspace surround                |
| Surface                  | `#111318`                            | `--surface`; base containers                         |
| Secondary surface        | `#191D23`                            | `--surface-2`; strips and panels                     |
| Recessed / elevated well | `#242830`                            | `--well`; controls and wells                         |
| Main text                | `#F5F6F2`                            | `--text`                                             |
| Secondary text           | `#A7ADB5`                            | `--muted`                                            |
| Subtle / inactive text   | `#747C86`                            | `--subtle`                                           |
| Primary lime             | `#C7F36B`                            | `--lime`; active transport and Deck A identity       |
| Electric cyan            | `#38BDF8`                            | `--cyan`; Deck B identity and secondary signal       |
| Coral                    | `#F43F5E`                            | `--coral`; warning/hot-cue semantics where specified |
| Amber                    | `#FB923C`                            | `--amber`; warning/cue semantics where specified     |

The CSS values are current implementation facts and provisional Stitch references. Under the autonomous mandate, Codex may sample the original Stitch PNGs, reconcile references with runtime usage, and adopt a documented semantic mapping as routine Phase 9 work. Escalate only if the evidence requires a material change to accepted SAYT brand meaning or another retained owner decision; founder product acceptance remains final. Keep Deck A and Deck B identity roles fixed as the working default. The source specification states WCAG AA intent; actual text/control contrast still needs measurement by component and state before accessibility acceptance.

## Typography

The Stitch roles are Space Grotesk for display/hardware labels, Inter for body/navigation, and JetBrains Mono for telemetry with tabular figures. The owner's master implementation instruction approves implementing these roles and the supplied archive's Material Symbols Outlined icon style. Bundle locally versioned WOFF2 subsets with their upstream notices, include the scripts represented by each font's official CSS subsets, and retain system fallbacks for unsupported glyphs. Provenance and icon mapping are recorded in [`DEPENDENCIES_AND_LICENSES.md`](DEPENDENCIES_AND_LICENSES.md) and [`DECISION_REGISTER.md`](DECISION_REGISTER.md). Do not claim visual parity before runtime screenshot verification.

## Layout, spacing, shape, elevation

- Base spacing grid: 4 px; compact margins and gutters should use multiples where the reference permits.
- Reference desktop comparison baseline: 1440×900. DJ composition has two balanced deck areas, central mixer, waveform/transport hierarchy, and lower crate/browser; simplify only when the feature is unavailable, and label that state truthfully.
- Specialist hardware module radius: approximately 4 px; telemetry tags: 2 px; rotary controls remain circular. Media tiles and global-shell surfaces may use larger radii defined in the approved design system; there is no single global radius.
- Elevation uses recessed grooves, fine borders, active edge highlights, and restrained shadow. Avoid generic floating-card treatment.
- Reference active control minimum is 44×36 px; verify pointer, keyboard and touch targets in the actual application before marking accessible.

## Motion and interaction

Reference motion is short and purposeful: active specialist controls gain a visible state, hot-cue flashes decay quickly, and waveform motion follows real playback. The shared Stitch specification describes 60 fps waveform rendering as a target; current evidence does not measure it. Existing control transitions are implementation facts. Define global-shell motion tokens only after profiling on target hardware, and honour reduced-motion preferences. `prefers-reduced-motion: reduce` currently sets CSS animation and transition durations to 0 ms and disables smooth scrolling; keyboard focus outlines remain immediate. The master-meter width follows the engine snapshot, with its smoothing removed for reduced-motion users. A source regression test covers these stylesheet rules; runtime preference behavior and waveform frame rate remain unverified. Never animate a playhead, level, latency or device state independently of engine data. Loading, error, empty, and success states still need component-level acceptance.

## Responsive rules and open comparison

The shared Stitch spec describes mixer adaptation below 1280 px and crate minimisation below 1024 px. Current `apps/desktop/src/styles.css` uses media queries at 1279, 1060, 720, and 480 px. Named grid areas keep deck placement deterministic at the 1060 px two-column transition and 720 px stacked layout. The Tauri minimum width is 480 px so the narrow layout is reachable. Reproduced target-size captures are in [`evidence/m1-responsive/`](evidence/m1-responsive/). At 1440×900 and 1280×800 the workspace uses two decks around the mixer; at 800×700 the decks are side by side above the mixer; at 480×700 deck A, deck B, and mixer stack vertically and the page scrolls. Against the supplied 1600×1200 Screen 01 reference, the current M1 view preserves the overall dark, lime/cyan deck identity and deck/mixer hierarchy but remains a partial screen: pitch/key controls, cue/loop/pad modes, deck metering, FX, recording, and the full library browser are not yet implemented. Do not mark full-screen visual fidelity accepted from these captures.

## Screen-level fidelity

Per-screen references, production components, backend contracts, and limitations are mapped in [`DESIGN_IMPLEMENTATION_MAP.md`](DESIGN_IMPLEMENTATION_MAP.md); acceptance status is in [`FEATURE_ACCEPTANCE_MATRIX.md`](FEATURE_ACCEPTANCE_MATRIX.md). A screen is not visually accepted until its running Tauri view is compared at a matching viewport and all available states are exercised. New approved Stitch archives are versioned and compared screen by screen without replacing earlier references.

**0.1.5 — 20 December 2026.** Delegated routine original-PNG sampling and semantic token reconciliation to Codex under the autonomous mandate; retained owner decisions for material changes to accepted brand meaning and founder final product acceptance.

**0.1.6 — 20 December 2026.** Recorded the first source-level global-rail, Browse-first Library, and searchable Settings slice. Runtime, matched-reference, narrow-layout, and component contrast acceptance remain pending; see [`DESIGN_AUDIT_MOCHY.md`](DESIGN_AUDIT_MOCHY.md) and [`DESIGN_IMPLEMENTATION_MAP.md`](DESIGN_IMPLEMENTATION_MAP.md).
