# Bridge import and Soundiiz handoff

**Status:** PROPOSED<br>
**Owner:** SAYT project owner<br>
**Date:** 2026-12-28<br>
**Version:** 0.1.0

## Scope

This runbook covers user-selected local exports and saved OpenSubsonic JSON
responses. It does not cover provider account login, live synchronization,
streaming playback, or a live OpenSubsonic server connection.

## Import a playlist or collection

1. Open Bridge or the relevant source collection browser and choose the export
   with the native file picker.
2. Review the staged preview before confirming. Check source playlist identity,
   entry order, repeated entries, missing metadata, issues, and local match
   status.
3. Resolve ambiguous entries by selecting the intended existing local track.
   The review reports whether the selected local track can load.
4. Confirm to write the import. Cancel leaves the local catalog unchanged.

The preview is tied to the selected file contents. If the source changes,
disappears, or becomes unavailable before confirmation, the import is rejected;
select the file again to create a fresh preview.

Soundiiz playlist exports use the staged Bridge review. Soundiiz track, album,
artist, and liked-track collection exports use their own paged preview before
they are written to the local source catalog.

## Send a Bridge playlist to Soundiiz

1. Open a local Bridge playlist and inspect the outbound preview.
2. Confirm the handoff only if the listed track metadata is correct. The public
   import endpoint accepts 1–200 tracks.
3. SAYT displays the returned Soundiiz share link and expiry. Open the link and
   finish the transfer in Soundiiz. A returned link means the handoff request
   was accepted; it does not mean the playlist was transferred.
4. If the response is rejected, malformed, or expired, return to the playlist,
   review again, and retry with explicit confirmation.

The handoff sends playlist title and track metadata to Soundiiz. It does not
use the Soundiiz account User API.

## Review an OpenSubsonic snapshot

Choose a previously saved OpenSubsonic JSON response. Use the offline import
preview to inspect server type/name, playlist identity, source positions,
repeats, and unsupported or malformed entries. Confirm to persist the snapshot
in the local catalog.

A getPlaylist snapshot can also be sent through Bridge review to inspect
matches against local files. Imported provider metadata does not make a
remote-only track playable. This workflow does not ask for server credentials
or make a network connection to an OpenSubsonic server.

## Recovery

| What you see                                        | What to do                                                                    |
| --------------------------------------------------- | ----------------------------------------------------------------------------- |
| The selected source changed after review            | Select it again and review the new snapshot.                                  |
| Several local candidates or weak metadata           | Use the manual match picker or leave the item unresolved.                     |
| An unsupported or incomplete source entry           | Check the issue shown on that row; other valid entries can still be reviewed. |
| A local match is not loadable                       | Check the local file in the catalog; provider metadata alone cannot load it.  |
| Soundiiz says the list is too large or too small    | Choose a playlist with 1–200 entries for this handoff.                        |
| Soundiiz link is expired or the response is invalid | Reopen the Bridge playlist, review it, and issue a fresh confirmed handoff.   |

## Native Bridge verification (pending)

The Phase 2 review records three real native screenshots, but none shows a
Bridge workflow. The last Tauri development session exited with code `-1`; the
app is not currently running and the cause of that exit is unknown. Manual
verification is still required:

1. Launch the app with `corepack pnpm desktop dev` and open Bridge at a 1440×900
   client area.
2. Select an existing saved Soundiiz export and inspect the staged preview:
   source identity, original positions, duplicates, incomplete metadata,
   match confidence, manual resolution, and loadability. Cancel once and
   confirm the local catalog did not change.
3. Select a previously saved OpenSubsonic JSON snapshot. Inspect its source
   identity, order, duplicates, malformed or unsupported entries, ambiguous
   matches, and unmatched entries. Do not enter server credentials or start a
   live server request; this flow supports the local snapshot only.
4. If the founder chooses to test persistence, use a copy of the saved export,
   confirm the reviewed import, and check the result summary and source-change
   rejection path. Keep the original export unchanged.
5. Capture the Bridge preview and result screens. Do not send the outbound
   Soundiiz playlist handoff during verification; its external request was not
   authorized for this review.

Record screenshots and any errors in
`docs/evidence/SAYT_PHASE_2_REVIEW.md`. Until then, automated Bridge tests and
source inspection do not establish native workflow acceptance.
