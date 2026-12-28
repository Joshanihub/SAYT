# Stitch Design Discovery Inventory

**Status:** IN PROGRESS — retrieved assets recorded; full design inventory is not complete<br>
**Owner:** Stitch redesign agent<br>
**Recorded:** 2026-12-28<br>
**Version:** 0.1.0<br>
**Stitch project:** `SAYT DJ & Audio Studio` (`2696436982312098664`)

This inventory records the files observed in the canonical repository and the
results of read-only Stitch MCP discovery on 2026-12-28. It is a preservation
and discovery checkpoint, not a claim that every design detail, dependency,
asset, or interaction has been reviewed. It does not mark a visual phase
complete or approved.

## Discovery and access status

- The local project snapshot is under
  `.stitch/reference/2696436982312098664/mcp/`: project metadata, the 16-entry
  screen index, design-system JSON, and `DESIGN.md`.
- Read-only Stitch MCP access succeeded at 2026-12-28 10:49 UTC. `list_projects`
  succeeded and `list_screens` returned 16 entries for project
  `2696436982312098664`.
- Local inspection found a metadata file and the listed source material for
  each of those 16 entries: HTML plus screenshot for each of the 14 design
  screens, Markdown plus metadata for the prototype specification, and PNG
  plus metadata for the standalone image. This covers the current MCP screen
  list, not necessarily every project asset or linked dependency.
- The selected screen is `SAYT DJ — Live Performance Workspace`
  (`2869aab137e5401f81fcd7cbb819ab39`). Its HTML, JPEG, and metadata are
  present in both the raw-reference directory and the MCP-organized directory.
  Both copies are retained. The HTML copies have SHA-256
  `BD7D5B8C76332F96DACABE59398D745D1F3A684E26A33F2676E7EA3DF8519B7F`; the
  JPEG copies have SHA-256
  `2D84A85B036EF39E6BC46C4171728FEC22BAB64886CDB50B11FC99B9B37876B9`.
- `docs/REDESIGN_INTEGRATION_CONTRACT.md` is preserved with the reference
  materials. It is a source-derived application integration contract, not
  evidence that the redesign has been implemented.
- A local `rg` pattern scan of repository text (excluding `.git`, `target`,
  `node_modules`, `dist`, and `.next`) found no common high-confidence API-key,
  token, private-key, or credential-assignment patterns. The selected screenshot
  was visually inspected and contains illustrative track and device values,
  not credentials. `gitleaks` is not installed, so this is not exhaustive
  secret-scanner coverage.

## Retrieved screen and asset inventory

Paths below are relative to `C:\Dev\SAYT\.stitch\reference\2696436982312098664\mcp\screens\`.
Each listed folder contains `screen-metadata.json` and the source material shown
in the table. The selected screen also has a duplicate-preserved raw-reference
copy at `.stitch/reference/2696436982312098664/2869aab137e5401f81fcd7cbb819ab39/`.

| ID                                 | Stitch entry                                       | Local source material                                                                              | Metadata dimensions / actual image dimensions  |
| ---------------------------------- | -------------------------------------------------- | -------------------------------------------------------------------------------------------------- | ---------------------------------------------- |
| `2869aab137e5401f81fcd7cbb819ab39` | **Selected:** SAYT DJ — Live Performance Workspace | `screen.html`, `screenshot.jpg`, metadata; duplicate raw-reference HTML/JPEG/metadata also present | 2560×2116 / 1280×1100 — unresolved discrepancy |
| `938775682cc341f4891e479b0a523735` | SAYT DJ — Live Performance Workspace               | `source.html`, `screenshot.png`, metadata                                                          | 2560×2048 / 2560×2048                          |
| `e1a5ada2c490426781a27caf39fc791f` | SAYT — Music Library Manager                       | `source.html`, `screenshot.png`, metadata                                                          | 2560×2048 / 2560×2048                          |
| `d396566b617a4adda288b7c103ae3dab` | SAYT — Playlist & Collection Bridge                | `source.html`, `screenshot.jpg`, metadata                                                          | 2560×2048 / 1280×1024                          |
| `ca6a9be5cc3045b58215b83f699b1a5b` | SAYT — Track Preparation & Analysis                | `source.html`, `screenshot.png`, metadata                                                          | 2560×2048 / 2560×2048                          |
| `b309c2b48d524c90a82c0bb629030aa7` | SAYT — Audio & Device Settings                     | `source.html`, `screenshot.jpg`, metadata                                                          | 2560×2478 / 1280×1239                          |
| `c748d504d9b24ae6af88643341a47adc` | SAYT — Appearance & Customisation                  | `source.html`, `screenshot.jpg`, metadata                                                          | 2560×2894 / 1280×1423                          |
| `62fc56f70b7e4f95b6ddd0bd70bf8bf7` | SAYT — Sampler & Remix Performance                 | `source.html`, `screenshot.jpg`, metadata                                                          | 2560×2048 / 1280×1024                          |
| `56621d7d38864597ba73fcee29e9ae29` | SAYT — Performance Effects Rack                    | `source.html`, `screenshot.jpg`, metadata                                                          | 2560×2048 / 1280×1024                          |
| `65ff384da0c7400eb9c0afdcd763dcd2` | SAYT Studio — Arrangement DAW Workspace            | `source.html`, `screenshot.jpg`, metadata                                                          | 2560×2092 / 1280×1640                          |
| `68e8641b059b45fe8daa6d68e6966919` | SAYT Studio — Professional Mixing Console          | `source.html`, `screenshot.jpg`, metadata                                                          | 2560×2048 / 1280×1024                          |
| `3be38bdf12684f09bf81b3f24b341e85` | SAYT Studio — Piano Roll & MIDI Editor             | `source.html`, `screenshot.jpg`, metadata                                                          | 2560×2048 / 1280×1024                          |
| `881c34d82e824eb985b4e1be93c81698` | SAYT Studio — Clip Launcher                        | `source.html`, `screenshot.jpg`, metadata                                                          | 2560×2048 / 1280×1024                          |
| `fa7152f9822143c89dc564284be87220` | SAYT Studio — Step Sequencer                       | `source.html`, `screenshot.jpg`, metadata                                                          | 2560×6336 / 1280×3168                          |
| `775394f299064783af58776333b56f58` | SAYT Interactive Prototype Specification           | `source.md`, metadata; no screenshot listed                                                        | 0×0 in screen metadata                         |
| `7463512031204004230`              | `image.png` standalone image entry                 | `image.png`, metadata                                                                              | 830×458 / 830×458                              |

The 2560×2116 versus 1280×1100 discrepancy on the selected screen remains
unresolved. The two values are not exact 2× dimensions. Other entries also
show metadata/image-size differences, listed above; they have not been
explained or normalized. Do not use metadata dimensions as implementation
acceptance criteria until the source/export behavior is resolved.

The retrieved DJ screenshot contains illustrative track names, artwork, meters,
device labels, and values. Treat these as design sample content, not runtime
evidence or SAYT user-library data.

## Remaining discovery and review

All 16 entries returned by the current MCP screen listing have local source
material. The remaining work is deeper than downloading those listed files:

- Review all screen HTML, screenshots, and prototype specification against
  founder-approved design requirements and identify phase order and approval
  state.
- Inspect HTML and design metadata for linked or external assets and record
  their provenance and whether local copies are present.
- Resolve the selected screen's 1280×1100 versus 2560×2116 discrepancy and the
  other metadata/image-size differences before treating dimensions as binding.
- Map shared components, interaction states, and cross-screen design-system
  consistency; record any screen or asset present in Stitch but absent from the
  16-entry listing.
- Confirm with the Stitch project owner which duplicate reference copies should
  remain long-term. Both selected-screen copies are preserved for this
  checkpoint.

Therefore the current screen-list retrieval is recorded as present, while the
full design and asset inventory remains **in progress**. No visual
implementation, redesign-phase verification, founder inspection, phase
approval, or product integration is claimed.
