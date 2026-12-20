# SAYT global experience implementation audit

**Status:** IN PROGRESS<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-20<br>
**Version:** 0.1.0

## Decision

Use the accepted SAYT Stitch direction as the product-design authority. Use the documented Mochy observations only as clean-room references for visible navigation, searchable settings, and collection browsing. Implement one real, bounded interface slice against the existing local catalog and audio commands before expanding to other product workspaces.

## Audited baseline and changes

- `apps/desktop/src/App.tsx` owns the five existing routes and live output-device state. Its shell now presents a persistent rail, current-page context, engine state, and output selection.
- `apps/desktop/src/MusicLibrary.tsx` and `library.css` retain the existing catalog Manager and Preparation route. The Library route now opens a Browse-first table using real catalog data, filters, collections, sorting, paging, and existing deck-load actions.
- Settings search currently exposes only Audio & devices and Keyboard shortcuts. Search finds categories and the shortcut category opens the existing editor entry point. This is not yet a general search index over every setting control.
- Studio remains the existing M1 shared-mixer shell. It does not provide multitrack buses, routing, inserts, automation, saved projects, or a professional DAW workflow. Bridge, FX, and Sampler remain unavailable at their accepted dependencies.
- No source artwork or demo records were added. Browse rows do not yet show artwork; any future artwork presentation must use bounded local-source reads and must not copy the Stitch examples.

## Design and architecture choices

| Choice                                                       | Reason                                                                                                          | Limitation                                                                                                     |
| ------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| Persistent desktop workspace rail with explicit page context | Keeps the implemented workspaces discoverable at desktop sizes and exposes the current route                    | Narrow-mode labels, keyboard navigation, and actual client-size behavior still require packaged runtime checks |
| Browse-first Library with Manager retained                   | Makes the local collection the first Library surface while preserving collection editing and catalog operations | The Browse layout does not replace the richer right-side inspector or complete the Stitch Screen 02 design     |
| Search only currently implemented Settings categories        | Keeps controls tied to real behavior and existing commands                                                      | The categories do not imply advanced device, appearance, effect, provider, or routing features                 |
| Reuse the existing native boundary and catalog API           | Preserves ADR-001/ADR-003 and the Tauri IPC constraints                                                         | A premium workstation still requires separate accepted, testable DSP and routing capabilities                  |

## Verification state

- **Written:** shell, Browse-first presentation, Settings category search, and regression fixes are in the working tree.
- **Automated:** local frontend format, lint, typecheck, 133 tests across 15 files, production build, and local font/icon verification pass for this source state.
- **Runtime:** the packaged Tauri app has not yet been exercised with this UI slice.
- **Visual/accessibility acceptance:** not established. The palette remains provisional, and full component/state contrast and keyboard checks are open.
- **Audio/hardware:** no physical playback or output-device recovery claim is made.

## Remaining design work

1. Exercise the packaged application at exact desktop and narrow client sizes, and fix layout or accessibility defects found there.
2. Give Library search, result rows, empty/error states, and deck loads a full keyboard and screen-reader pass without adding fabricated artwork or metadata.
3. Define a real professional Studio routing/project model before making the Studio route look or behave like a completed workstation.
4. Continue the accepted milestone order. The new shell does not waive M1 acceptance or authorize M2 work.

## Reference

See [`MOCHY_REFERENCE_RESEARCH.md`](MOCHY_REFERENCE_RESEARCH.md), [`DESIGN_IMPLEMENTATION_MAP.md`](DESIGN_IMPLEMENTATION_MAP.md), and [`DESIGN_SYSTEM.md`](DESIGN_SYSTEM.md).
