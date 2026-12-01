---
id: TASK-348
title: 'orb info: bars as song positions, as in song-json'
status: To Do
assignee:
  - '@agent-worker'
created_date: '2026-12-01T09:22:00Z'
updated_date: '2026-12-01T11:52:00Z'
labels:
  - cli
  - ui
milestone: m-6
dependencies: []
references:
  - crates/orb-cli/src/info.rs
priority: low
type: enhancement
ordinal: 317700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: a test agent composing from `orb help composing` (2026-12-01) found that orb info mixes bar conventions. The text says "Loop: on, start bar 0, 88 bars" (counted from 0) next to "Last event: bar 87" (counted from 1). The JSON has the same mix: loop_start_bar counts from 0, last_event_bar from 1. The song JSON format (orb help song-json) and ReBirth's display use song positions counted from 1, as strings "bar.step" ("1.1", "89.1").

Decided by the user, 2026-12-01:
1. Text output (orb info and the UI's File > Info, which share crates/orb-cli/src/info.rs): show bars as song positions, the same as song-json. For example "Loop: on, 1.1 to 89.1 (88 bars)" and "Last event: 87.4" (bar.step of the latest track event).
2. orb info --json: add loop_start and loop_end (the loop as song-json positions, loop_end exclusive as song-json's "end") and last_event (its position, null when there are none). Drop loop_start_bar and last_event_bar. Keep loop_bars (a length, no base) and last_event_tick. Dropping the two keys is the user's decision, even though they shipped in v2026.1126.0917; add no compatibility alias.
3. The web index (orb web-index, crates/orb-cli/src/webindex.rs) has columns last_event_bar and loop_start_bar. No web app version reads them: checked 2026-12-01 in crates/orb-ui/src/collection.rs, both the current reader and the one before e09ce14, which read columns by name. Drop both columns. Check against task-346 (index-v2.json; index.json kept in format 1 for deployed apps), so the format 1 index the old apps read stays as it is, or verify that the old reader tolerates the missing columns. Update docs/web.md's index column list.
4. Internal names: the Rust field and function last_event_bar (orb-cli info.rs SongFacts, orb-ui info.rs SongInfo, the UI tests) may stay or be renamed to fit. What matters is what is printed and the JSON keys.
5. Update orb info --help (crates/orb-cli/src/main.rs), the doc comments, crates/orb-cli/tests/info.rs, tests/web_index.rs, docs/ui_spec.md (File > Info's Last event row) and any guide text (orb help song-json and orb help composing) that quotes orb info's output.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 orb info's text and File > Info show the loop and the last event as song positions counted from 1 (e.g. 1.1 to 89.1, 87.4)
- [ ] #2 orb info --json has loop_start, loop_end and last_event as song-json positions; loop_start_bar and last_event_bar are gone; loop_bars and last_event_tick are unchanged
- [ ] #3 The web index drops its last_event_bar and loop_start_bar columns without breaking any deployed web app (task-346), and docs/web.md is updated
- [ ] #4 orb info --help, docs/ui_spec.md, the guides and the tests are updated; cargo test --workspace, clippy (native and wasm32 orb-web) and nightly fmt pass
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Note from task-346 (2026-12-01): orb web-index --output-v1 derives the format-1 index.json from the format-2 rows by dropping columns by name (webindex::format_1). Format 1 has last_event_bar, so if task-348 drops last_event_bar from format 2 while index.json is still published (until task-350 removes it), format_1 must still write that column (compute it, don't take it from the v2 row). The format-1 output must stay byte-identical to f796a46's, as task-346's test checks.
<!-- SECTION:NOTES:END -->
