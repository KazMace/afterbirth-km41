---
id: TASK-338
title: 'Web: Options > Radio Mode keeps playing random songs from the collection'
status: To Do
assignee:
  - '@agent-worker'
created_date: '2026-11-30T12:05:00Z'
updated_date: '2026-11-30T12:07:00Z'
labels:
  - ui
  - cli
  - docs
milestone: m-6
dependencies: []
references:
  - crates/orb-ui/src/collection.rs
  - crates/orb-ui/src/web.rs
  - crates/orb-cli/src/webindex.rs
  - docs/web.md
  - docs/ui_spec.md
priority: medium
type: feature
ordinal: 308700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the user asked for a radio mode on 2026-11-30: the web page keeps playing random songs from the collection, one after another.

The feature (the user's spec):
- Options > Radio Mode, a check item, with the tooltip "Keep playing random songs."
- Turning it on (unchecked to checked) opens a random song, exactly as File > Open Random from Collection does. If the current song has unsaved changes, the same save prompt comes first. If the user cancels the prompt, radio mode stays off.
- While radio mode is on: when the playing song reaches its loop end (loop start + length), the next random song loads and plays, and so on.
- The random choice is changed, for both radio mode and File > Open Random from Collection:
  - songs in pattern mode are skipped;
  - songs whose loop is off are skipped (the user's change, 2026-11-30);
  - songs shorter than 1 minute or longer than 16 minutes are skipped;
  - only songs whose mod is available are picked (Song::can_open in crates/orb-ui/src/collection.rs already requires that; keep it and test it).

Context:
- The random song is crates/orb-ui/src/collection.rs Index::random_song, called from crates/orb-ui/src/web.rs web_open_random (task-326). File > Open Random from Collection exists only on the web page (natively the key does nothing). Radio mode is web-only too: the native app has no collection. Its Options item does not show natively or in the plugin.
- The collection index (crates/orb-cli/src/webindex.rs, SONG_COLUMNS, VERSION 1) has no song mode, loop or length today. Add what the choice needs, computed by orb web-index from the loaded song (as orb info reports it after task-334): the mode, the loop on flag, loop start and end, and the tempo (already there). Bump VERSION if the format requires it; the Pages cache key already covers webindex.rs (task-322). The page must handle the new columns.
- The length of a song is the time its loop region (loop start to loop end) takes at its tempo. Songs with the loop off are never picked, so they need no length. Give the counts of eligible songs in docs/web.md.
- "Reaches loop end": detect the wrap the player does at the loop end, from the transport position the page already gets. Switch at that moment, with no audible stall beyond the song load. A song the user has edited while radio mode is on is not replaced unasked: at its end, radio mode shows a status message and keeps it (the song loops on), and the next pick happens only after the user saves or turns radio mode off and on. Record this choice; it is the supervisor's default, which the user can change at review.
- Stop turns radio mode off? No: Stop only stops; radio mode resumes picking when the next song ends after Play. Opening another song by hand keeps radio mode on.
- The page title and the address (?song=) follow each new song, as Open Random does.
- Remember the setting per browser (as the other Options items are kept on the web), or not at all if the other Options items are not kept. Follow what the page does today.

Testing:
- Unit-test the choice (pattern mode, the length bounds, the mod) natively, with an index built in the test.
- In Brave (via the extension), on a local serve of the page, use a song with a short loop to check the switch at the loop end. Label the check as Brave's. The user reviews the page before merge.
- Docs: docs/web.md (radio mode, the random choice), docs/ui_spec.md (the Options item).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Options > Radio Mode (web page only) with the tooltip "Keep playing random songs."; turning it on opens a random song as Open Random from Collection does, with the save prompt for a modified song (cancel leaves it off)
- [ ] #2 orb web-index writes the columns the choice needs; the Pages build and the page read them; docs/web.md and docs/ui_spec.md describe radio mode and the choice; cargo test --workspace, clippy (native and wasm32) and nightly fmt pass
- [ ] #3 With radio mode on, the song's loop end loads and plays the next random song; an edited song is kept, with a status message; checked in Brave (via the extension) with a short loop
- [ ] #4 The random choice (radio mode and Open Random) skips pattern-mode songs, songs with the loop off, songs under 1 minute or over 16 minutes, and songs whose mod is not available; unit-tested, with the counts of eligible songs in the notes
<!-- AC:END -->
