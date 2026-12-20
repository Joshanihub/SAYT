# SAYT — Guide Amendment v2.1.1 (Governance)

**Document type:** Governance amendment to `SAYT_CODEX_MASTER_IMPLEMENTATION_GUIDE.md` (v2.1.0) and `SAYT_MOCHY_INSPIRED_UI_UX_DESIGN_DIRECTION.md` (v1.0.0)
**Amendment version:** 2.1.1
**Date:** 16 December 2026
**Prepared by:** Claude (independent co-architect/reviewer). Not an implementation. Codex integrates it; the founder approves it.
**Status:** Founder-approved historical working direction (six defaults, plus sequencing). **No visual findings are asserted in this document.** No Stitch PNGs, Tauri captures or repository access were available when it was written.

> **Supersession note — 20 December 2026:** The adopted autonomous mandate and Master Implementation Guide §39 supersede this amendment's repository-consolidation priority, dated execution sequence and routine founder-approval gates. Physical directory consolidation is complete and is not reopened. The amendment remains historical reference for non-conflicting product and design decisions. In particular, original-PNG sampling and routine colour-token reconciliation are delegated Phase 9 work; founder approval remains for material changes to accepted brand meaning and final product acceptance.

---

## 0. Purpose and how to apply

v2.1.0 appended the Mochy direction (§35) but left earlier sections that contradict it: §2.1 has no place for Mochy or the SAYT brand, §5 and §24.5 still say "implement Stitch faithfully / no rounded cards / avoid blur" for the whole product, and §29 Priority 4 still audits against Stitch only. This amendment resolves those conflicts without reducing scope.

**Application rules for Codex:**

1. Apply this amendment only as a docs-only commit, separate from any code change, **after** repository consolidation is verified (see §2.D).
2. Where this text says "Replace §X with", replace the quoted section wholesale. Where it says "Add", insert without removing neighbouring text.
3. Keep the v2.1.0 text in git history. Do not rewrite history. Update the guide header to `2.1.1`.
4. Run the repository-pinned Prettier on every edited/added Markdown file before committing. (Runs #73/#74 failed on a docs formatting error.)
5. Do not treat this amendment as evidence of implementation state. Status labels below are the only claims it makes.

## 1. Status ledger — approved vs implemented vs verified

| Item                                                                    | Approved                | Implemented         | Verified                | Notes                                                                                                                                                                      |
| ----------------------------------------------------------------------- | ----------------------- | ------------------- | ----------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Mochy is the primary UX reference for the global product experience     | Yes (founder, 12 Dec)   | No                  | n/a                     | Direction document only                                                                                                                                                    |
| Stitch leads specialist DJ/Studio workspaces                            | Yes                     | Partly (reported)   | No (fidelity unaudited) | Founder reports translation is unsatisfactory                                                                                                                              |
| Authority table (§3.A)                                                  | Yes (working direction) | No                  | n/a                     |                                                                                                                                                                            |
| IA mapping (§3.B)                                                       | Yes (working direction) | No                  | n/a                     |                                                                                                                                                                            |
| Global player hidden in DJ/Studio until audio-routing ADR               | Yes                     | No                  | n/a                     | ADR not yet written                                                                                                                                                        |
| First slice: shell, nav, Library browse, Settings shell, empty states   | Yes                     | No                  | n/a                     |                                                                                                                                                                            |
| Clean-room protocol (§3.E)                                              | Yes                     | n/a                 | n/a                     |                                                                                                                                                                            |
| Native Windows window chrome                                            | Working default         | Unknown             | Unknown                 | Not a final decision                                                                                                                                                       |
| Fixed semantic Deck A/B colours                                         | Working default         | Unknown             | Unknown                 | Canonical hex values still unreconciled against PNG pixels                                                                                                                 |
| Canonical colour tokens                                                 | **No**                  | —                   | —                       | Historical status; routine approval gate superseded by the 20 December mandate. Codex samples PNGs and records the mapping; material brand changes remain owner decisions. |
| First-release wedge (Windows local two-deck DJ)                         | **Proposal only**       | —                   | —                       | Owner has not accepted it                                                                                                                                                  |
| Repository consolidation                                                | Founder priority        | In progress/unknown | Unknown                 | Codex reports state; this doc does not                                                                                                                                     |
| Package 0 gates (Prettier, exact-head CI, Screen 04 runtime acceptance) | Yes                     | Unknown             | Unknown                 | Must be reported before Mochy UI work                                                                                                                                      |

## 2. Governing sequencing change

### 2.A Priority order (supersedes guide §29 ordering where they differ)

- **Priority 0 — Repository consolidation (urgent, blocks everything).** Consolidate all three local SAYT development environments into one canonical repository with one active integration branch. Preserve all unique work. Verify the result. No competing implementation, no branch changes by anyone else while it runs.
- **Priority 1–3 (guide §29)** — unchanged in content, but now start from the **exact HEAD produced by consolidation**: reconcile facts; fix the Prettier failure and obtain exact-head three-OS CI; complete Screen 04 functional/runtime acceptance.
- **Priority 4 (rewritten, see §3.D).**

### 2.B Hard gates

No Mochy-inspired UI implementation begins until Priority 0–3 have each been **reported** to the founder with evidence (PASS/FAIL/BLOCKED/NOT RUN per item). Design evidence work (Package 1) begins only when the founder releases it after reading the Package 0 report. Package 2 begins only after Claude's independent audit of the Package 1 bundle and founder acceptance of the resulting plan.

### 2.C Scope containment

The design direction must not expand stabilisation scope. During Priority 0–3, Codex does not change visual design, tokens, layout, navigation or components except where fixing a Screen 04 defect that acceptance testing demonstrates, using the smallest change with a regression test.

### 2.D Order of documentation changes

1. Consolidation completes and is verified.
2. Codex commits this amendment (docs-only, separate commit) from the consolidated HEAD.
3. Package 0 proceeds.

## 3. Amended text

### 3.A Replace guide §2.1 — Authority and precedence

> **2.1 Precedence when requirements conflict**
>
> Use this order of authority:
>
> 1. Explicit current founder decision or signed-off product decision.
> 2. Accepted ADRs and current `AGENTS.md` engineering constraints.
> 3. Approved SAYT brand identity and functional semantics (once canonical tokens are reconciled and founder-approved; until then, existing values are provisional).
> 4. Current verified product requirements and architecture.
> 5. **Reference authority by surface category** (table below). This is a partition, not a ranking: a source is authoritative only for the surfaces it governs.
> 6. The product vision and milestones.
> 7. Exported HTML, current implementation, generated prototypes and agent assumptions.
>
> | Surface category                                                                                                                                                                                 | Authoritative reference                                                                                              |
> | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------- |
> | App shell, navigation, header, menus/overlays, Home, Search/Discover, Library browsing, Music Hub browsing, Settings structure, appearance customisation structure, global player, motion/finish | **Mochy UX** (behavioural and quality reference, clean-room), expressed in SAYT brand                                |
> | Specialist DJ workspaces: Deck/waveform/mixer composition (01), Track Preparation (04), Effects Rack (07A), Sampler (07B)                                                                        | **Stitch PNG** + `DESIGN.md`                                                                                         |
> | Studio workspaces: Arrangement (08A), Mixer console (08B), Piano Roll (08C), Clip Launcher (08D-A), Step Sequencer (08D-B)                                                                       | **Stitch PNG** + `DESIGN.md`                                                                                         |
> | Dense library management (02 "Manage" view), Bridge reconciliation/resolver (03), Audio device matrix (05)                                                                                       | **Stitch PNG** for content and density, hosted inside the Mochy-led shell                                            |
> | Appearance customisation (06)                                                                                                                                                                    | Structure and preview behaviour: Mochy. Controls and semantics: Stitch. Deck A/B identity colours: fixed (see §3.F). |
> | Brand: name, logo, palette semantics, typography roles, iconography, copy                                                                                                                        | SAYT                                                                                                                 |
>
> If two authoritative sources conflict, do not silently choose whichever is easiest to code. Record the conflict, propose a resolution, and request founder approval if it changes product behaviour, navigation, deck identity, data ownership, licensing, privacy, provider access, persistence, accessibility or audio behaviour.

### 3.B Add to guide §35 — Information architecture mapping (working direction)

| Stitch screen                   | Destination                               | Entry                                                                                    |
| ------------------------------- | ----------------------------------------- | ---------------------------------------------------------------------------------------- |
| 01 DJ Live Performance          | **DJ**                                    | Primary destination                                                                      |
| 07A Effects Rack, 07B Sampler   | **DJ** (panels/tabs inside the workspace) | Within DJ                                                                                |
| 04 Track Preparation            | Contextual                                | Library row action; deck "Prepare" action. Not a primary destination                     |
| 02 Music Library Manager        | **Library**                               | "Manage" view (dense table, inspector, integrity). Library browse is the default landing |
| 03 Playlist & Collection Bridge | **Library**                               | Bridge/Import section under Library. Deferred to M4                                      |
| 05 Audio & Device Settings      | **Settings**                              | Category inside the single Settings destination                                          |
| 06 Appearance & Customisation   | **Settings**                              | Category inside Settings                                                                 |
| 08A–08D-B Studio                | **Studio**                                | Sub-workspaces                                                                           |
| Home, Search/Discover           | Primary destinations                      | **Deferred** (not in the first slice)                                                    |

Settings has one consistent entry point in every workspace. Stage and Connect do not appear until defined and implemented.

> **Proposed default needing founder confirmation:** destinations whose slice is not yet implemented are **omitted** from primary navigation (not shown as dead or disabled entries). If a destination is shown, it must be disabled with a precise reason.

### 3.C Add to guide §35 — Global preview player gate

- A global listening/preview player is **not** Deck A or Deck B and must never share their transport state.
- The global player is **hidden** in the DJ and Studio workspaces. It is not built, wired or exposed in the first UI slice.
- Before any global player implementation, an ADR must define: output routing, isolation from the master bus, behaviour when the decks are playing, headphone/cue bus availability, device selection, decode/resource budgets, hotkey ownership (e.g. Space), and failure behaviour. **Until a cue/preview bus exists, preview audio must not be able to reach the master output.**
- Do not implement the mini-player, immersive player, lyrics or artwork-ambient backgrounds in the first slice.

### 3.D Replace guide §29 Priority 4 and extend §35.3

> **Priority 4 — Design evidence and independent audit (after Priority 0–3 have been reported and the founder releases it)**
>
> - Codex produces an evidence bundle only: reference custody, runtime captures, factual measurements, token reconciliation inputs, screen-to-destination inventory and clean-room research notes. Codex does not score design fidelity and does not change UI.
> - Claude independently audits the bundle and returns a P0–P3 severity-ranked gap report. The founder decides which findings become requirements.
> - Only then does Codex implement **one** vertical slice (see §3.F), capture runtime evidence, and return it for independent review before the pattern is applied elsewhere.

Replace the "Required design workflow" paragraph of §35.3 with the above. In the same paragraph, the document `docs/DESIGN_AUDIT_MOCHY.md` is produced **by Claude's report as adopted by the founder**, not as a Codex self-score. Codex may produce `docs/DESIGN_AUDIT_EVIDENCE.md` containing factual measurements only.

### 3.E Add to guide §35 — Clean-room protocol

1. Permitted inputs: the official Mochy website and wiki, official public product images, and screen recordings the founder supplies. Record URL, access date and what was observed.
2. **Prohibited inputs for Codex:** reading, cloning, searching or quoting Mochy's Android or Desktop **source code**. (The Mochy direction document records that source was inspected during research; that inspection is historical and is not repeated by implementers.)
3. No Mochy source, shaders, icons, logo, illustrations, artwork, microcopy, theme implementations or screenshots are copied into SAYT, the repository, tests or docs. Reference images are linked by URL or stored outside the repository.
4. Write behaviour descriptions in SAYT's own words ("search opens from any screen with a shortcut and shows recent queries"), never as transcriptions.
5. Do not imply affiliation, endorsement or compatibility with Mochy.
6. This is an engineering control, not legal advice. Any intent to match a distinctive composition or to reuse any Mochy material requires qualified legal review and an explicit founder decision.

### 3.F Add to guide §35 — First UI slice and explicit deferrals

**In scope for the first slice (Package 2, not yet authorised):**

- Design-token layer (reconciled, founder-approved), motion tokens (after profiling), accessibility baseline.
- `AppShell`, navigation rail, workspace header, consistent overlay/menu primitives; native Windows window chrome; platform-truthful labels and shortcut glyphs.
- Library **browse** view (collections/tiles/filters only where real data exists) with the existing dense Manage view preserved.
- Settings shell with search and categories hosting existing settings content.
- Truthful empty, loading, error and disabled-with-reason states for the above.
- DJ workspace hosted inside the new shell **without changing its Stitch composition** (chrome reduction is a logged deviation requiring approval).

**Deferred (not authorised):** Home, Search/Discover destinations, mini-player, immersive player, lyrics, artwork-derived ambient backgrounds, provider-driven content, Studio shell redesign beyond inheriting the shell, accent-customisation beyond approved presets.

**Fixed semantics:** Deck A and Deck B identity colours remain fixed across every theme (working default). Warning, error/clipping and focus semantics remain distinct. Blur/ambient effects are excluded from dense specialist surfaces (mixer, decks, Studio editors) and require a measured performance budget and a low-performance fallback elsewhere.

### 3.G Scope §5 and §24.5 (do not delete)

- Retitle §5 "**Required Visual System for Specialist Workspaces — Implement the Stitch Reference Faithfully**" and add: "This section governs surfaces assigned to Stitch in §2.1. The global shell, Library browsing, Settings and related surfaces are governed by §35 and the Mochy direction document."
- §5.4: keep compact radii (≈4 px) and recessed/elevated hardware treatment **for hardware controls and specialist surfaces**. Media tiles and global-shell surfaces may use larger radii defined in the approved `docs/DESIGN_SYSTEM.md`. No single global radius.
- §5.5: keep as-is for specialist surfaces. Global-shell motion tokens (durations/easing) are defined only after profiling on target hardware and must honour reduced motion.
- §24.5, first bullet: change to "No generic rounded-card dashboard replacement **of specialist workspaces**." Last bullet: change to "Avoid excessive motion, blur, glow and shadow **on specialist workspaces**; global-shell blur is permitted only within the approved performance budget."

### 3.H Companion amendment — Mochy direction v1.0.0 → v1.0.1

| Mochy doc §              | Amendment                                                                                                                                                     |
| ------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| §1 (inspected materials) | Add: "Items 3–4 (source repositories) are historical research inputs. Implementers do not read them (see guide §3.E)."                                        |
| §4.1                     | Destinations are shown only when implemented (founder to confirm omit-vs-disabled default). Drop "Profile" from any Mochy-derived list: SAYT is local-first.  |
| §5.1, §5.2, §5.4, §5.5   | Marked **deferred**; first slice excludes them.                                                                                                               |
| §5.3                     | Library browse is the landing view; the existing dense Screen 02 view is retained as "Manage".                                                                |
| §5.4 "lyrics"            | Deferred. A lyrics source and licence must be established before any design.                                                                                  |
| §5.2 "Videos" filter     | Excluded. No provider supports it under current rules.                                                                                                        |
| §10 Phase B              | Replace "Score each category 1–5" ownership: Claude scores from Codex-supplied evidence. Codex supplies measurements, not scores.                             |
| §10 Phase D order        | Replace with the first-slice list in §3.F of this amendment.                                                                                                  |
| §13                      | `DESIGN_AUDIT_MOCHY.md` is Claude's adopted report; Codex produces `DESIGN_AUDIT_EVIDENCE.md`. `MOCHY_REFERENCE_RESEARCH.md` follows the clean-room protocol. |
| §15 (Codex directive)    | Replace "Implement one vertical slice (shell + Home/Search/Library/player flow)" with the first-slice scope above and add the gating in §2.B.                 |

## 4. Open items (not decided here)

1. Canonical colour tokens (historical open item; routine founder approval is superseded by the 20 December mandate. Codex samples PNGs and records the mapping; material brand changes remain owner decisions).
2. Omit-versus-disabled rule for unimplemented destinations (default above, needs confirmation).
3. Timing of Home and Search/Discover slices.
4. Audio-routing/preview-bus ADR (author, contents and timing).
5. Whether user accent presets may touch anything other than non-semantic accents.
6. Project licence, business model, first-release date, hardware matrix, supported OS matrix, kill thresholds.
7. Whether native Windows chrome is the final decision or a first-release default.
8. First-release wedge acceptance.

## 5. Knowledge-base housekeeping

- Replace the Project Knowledge copies of `SAYT_PROJECT_MEMORY.md`, `CLAUDE_PROJECT_INSTRUCTIONS.md` (§4, which currently lists "oversized rounded cards" as design drift for all surfaces) and `CODEX_CONTINUATION_PROMPT.md` with versions that cite this amendment. Scope the §4 drift language to specialist workspaces.
- Record the approved decisions in `docs/DECISION_REGISTER.md` with date and "founder-confirmed (conversation)" provenance.

## 6. Change log

**2.1.1 — 16 December 2026.** Reconciled §§2.1, 5, 24.5, 29 and 35 with the founder-approved Mochy direction. Added the surface-category authority table, IA mapping, global-player gate, clean-room protocol, first-slice scope and deferrals, and the consolidation-first sequencing. Moved design-fidelity scoring from Codex to the independent reviewer. No product scope was removed.
