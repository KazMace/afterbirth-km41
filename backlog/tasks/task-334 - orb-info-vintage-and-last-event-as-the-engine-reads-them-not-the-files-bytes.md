---
id: TASK-334
title: >-
  orb info: vintage and last event as the engine reads them, not the file's
  bytes
status: To Do
assignee:
  - '@agent-worker'
created_date: '2026-11-30T10:00:00Z'
labels:
  - cli
milestone: m-5
dependencies: []
references:
  - crates/orb-cli/src/info.rs
  - crates/orb-engine/src/load.rs
  - docs/song_load.md
  - task-319
priority: high
type: bug
ordinal: 305700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: task-319's format review (2026-11-30) found that `orb info`, and File > Info, which shares crates/orb-cli/src/info.rs, misreport two facts of RBS 4.x songs. They report the file's bytes, where the original's load reads something else. task-319's round-trip criterion compares orb info whole, so it depends on this task.

1. Vintage. `SongInfo::of_source` (info.rs, `vintage: s.glob.vintage != 0`) reads GLOB byte 482 for every version. But the exe sends 0 before RBS 4.2 (orb-engine load.rs, about line 262), so those songs play the ReBirth 2.0 sound. 19 RBS 4.1 songs in ~/rb-songs/songs hold 2 or 3 there and show "vintage" wrongly.
2. The last event. `last_event_tick` (info.rs) takes the largest file position * 24 over every track event. The exe drops some events:
   - positions of bar 1001 and later (position 32000 and up; sub_42FD60);
   - unnamed controllers and out-of-range values (sub_42FCE5, sub_42FD00).
   After a dropped event the exe does not advance the running position, so later positions differ from the file's (docs/song_load.md 5). 627 corpus events and 68 192 third-party events lie past bar 1000. The 1.x branch (`of_1x`) already uses the engine's track lists.

What to do: make of_source report both as the engine reads them. Take vintage and the events from `orb_engine::load` (convert and track_batches), as the 1.x branch does. Check the other fields for the same kind of difference against the load (for example the loop points and the tempo), and fix any you find, with evidence in the notes. Update docs (docs/song_load.md or the info section of docs/building.md) if they describe these fields.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 orb info shows vintage only where the engine plays the vintage sound: an RBS 4.1 song with GLOB byte 482 = 2 is not vintage (a test with a hand-made song)
- [ ] #2 The last event comes from the events the engine accepts: an event past bar 1000, and the positions after a dropped event, are tested
- [ ] #3 The other SongInfo fields are checked against the load, and the result is in the notes; cargo test --workspace and clippy pass
<!-- AC:END -->
