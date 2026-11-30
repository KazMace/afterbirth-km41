---
id: TASK-347
title: 'Radio mode: stop at the loop end and prefetch the next song'
status: To Do
assignee:
  - '@agent-worker'
created_date: '2026-11-30T19:22:00Z'
labels:
  - ui
  - player
milestone: m-6
dependencies: []
references:
  - crates/orb-ui/src/web.rs
  - crates/orb-player/src/lib.rs
  - docs/web.md
priority: high
type: bug
ordinal: 316700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the user's report (2026-11-30, iPhone, web app): in radio mode, at the loop end the song wraps and plays its loop start again for a while before the next song begins.

Cause: App::web_radio_frame (crates/orb-ui/src/web.rs) checks the transport once per drawn frame. It sees the loop end only after the position has jumped back to the loop start (collection::loop_wrapped). Only then does it pick the next song and start the download of the song and, if not cached, its mod. Nothing stops the player meanwhile, so the old song plays from its loop start until the new song is downloaded, loaded and its player is ready. On a phone that is a second or more.

Full fix (decided by the user, 2026-11-30):
1. Stop at the loop end itself. Add a player command (orb-player Command, not a message of the original's; e.g. StopAtLoopEnd(bool) or an "end at loop end" flag), applied in the audio thread. While it is set, the song stops at the sample where it would wrap: no tick of the loop start is played. The page tells radio mode the song ended through the snapshot (e.g. a counter or flag), not through frame-sampled position. This also replaces loop_wrapped for radio, which closes task-345 items 1 (a manual locate back to the start counts as a wrap) and 2 (a frame gap longer than a bar misses the wrap).
   - Only radio mode sets it. Off when radio mode is off, so normal looping and the desktop app and plugin are unchanged.
   - A stop by the user still stops, and Play after the auto stop plays the same song (radio waits for the next end).
2. Prefetch the next song. Once a song plays in radio mode, pick the next random song and download it and its mod into the page's cache (the same fetch path and cache as an open; respect the cache LRU). At the end, open the prefetched pick, so the gap is the load only. If the prefetch failed or is not done, fall back to picking and fetching then (as now), with the song stopped.
3. The skip button and the turn-on keep working; the skip may use the prefetched pick.
4. docs/web.md 9.5 describes the stop at the loop end and the prefetch.

Where: crates/orb-player (the command, the engine or player stop at the loop end, snapshot), crates/orb-ui/src/web.rs (web_radio_frame, Radio), crates/orb-ui/src/collection.rs (loop_wrapped if no longer used by radio), docs/web.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In radio mode the song stops at the exact sample of its loop end: a test renders the player with the command set and shows no sample of the loop start after the loop end (silence or the tail of releases only), and normal looping is unchanged with the command off
- [ ] #2 The page learns the end from the player snapshot, not from a frame-sampled position: a manual locate to the loop start does not switch songs, and a frame gap longer than a bar does not miss the end (tests)
- [ ] #3 The next random song and its mod are fetched into the page cache while the current song plays, and the end opens that pick; a failed or unfinished prefetch falls back to picking at the end
- [ ] #4 The skip button, the turn-on and the radio=true link still work
- [ ] #5 docs/web.md 9.5 describes the stop at the loop end and the prefetch
- [ ] #6 The user checks it on the phone (Brave via the extension may do the first check)
- [ ] #7 cargo test --workspace, clippy (native and wasm32 orb-web) and nightly fmt pass
<!-- AC:END -->
