# Mochy public-product reference notes

**Status:** RESEARCH NOTE<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-20<br>
**Version:** 0.1.0

## Purpose

Record clean-room observations from Mochy's public product descriptions that inform SAYT's interface work. SAYT's accepted product requirements, architecture, ADRs, and Stitch direction remain authoritative. These observations do not establish demand, feature parity, product quality, or acceptance.

## Sources checked

- [Mochy official website](https://mochy.fun/), read 2026-12-20. It describes desktop as a separate native Rust alpha and lists modular desktop/mobile/TV experiences.
- [Mochy official wiki](https://mochy.fun/wiki/), read 2026-12-20. It describes persistent primary navigation, a mini-player, searchable settings categories, and a Library with filters and imports. The wiki says its illustrations come from the latest app build; this review did not inspect those images, so no screenshot-based visual claim is made.
- [Mochy public releases](https://github.com/realidkroo/Mochy-Music/releases), read 2026-12-20. The page showed a release tagged 10.4.0 as latest at that time. This is the public repository's release listing, not a verified desktop-only build identifier or comparison of SAYT and Mochy versions.

## Transferable interaction observations

- Keep primary destinations visible and make the current location easy to identify.
- Let people search settings and group the available controls into understandable categories.
- Give the Library direct ways to narrow and browse a collection.

These are broad interaction patterns. SAYT maps them to a desktop DJ/Studio product and a local catalog, not to Mochy's mobile tab bar, service integrations, player, modules, or account model.

## Clean-room boundary

No Mochy code, logo, names, screenshots, artwork, track examples, copy, or assets were included in SAYT. The current work uses SAYT's local fonts, Material Symbols subset, product vocabulary, real catalog records, existing Tauri commands, and accepted architecture. No third-party music provider or remote service was added.

## Limits

This was a product-documentation review, not a comparative usability study or an inspection of Mochy's source. It provides no evidence that Mochy's design caused retention or that SAYT's new shell is visually or functionally equivalent. SAYT runtime layout, accessibility, and matched Stitch comparisons remain separate verification tasks.
