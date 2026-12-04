---
id: TASK-375
title: 'Plugin: the MIDI LED lights for the original''s 300 ms'
status: To Do
assignee:
  - '@agent-chore'
created_date: '2026-12-04T11:24:00Z'
updated_date: '2026-12-04T11:24:00Z'
labels:
  - ui
  - player
milestone: m-7
dependencies:
  - TASK-373
references:
  - docs/midi.md
  - docs/plugin.md
  - crates/orb-ui/src/embed.rs
priority: low
type: enhancement
ordinal: 338700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: task-373 read the original's MIDI LED in the disassembly (docs/midi.md section 6.1): Rebirth.exe lights it green for 300 ms after any message of the input port (sub_4091FE: now > last && now < last + 300 ms of timeGetTime; the stamp sub_4091E5 in the input callback sub_408FD4; the frame set by the transport poll sub_42A058 at 0x42A6AE). The standalone app follows it (orb_player::midi_in::LED_TIME). The plugin's editor lights its MIDI LED for 0.1 s (crates/orb-ui/src/embed.rs MIDI_FLASH, docs/plugin.md section 10, set by task-201 before the original was read). The plugin was outside task-373's area, so it was left as it is.

Change: MIDI_FLASH to the original's 300 ms (orb_player::midi_in::LED_TIME), docs/plugin.md updated, crates/orb-plugin/tests/editor.rs's LED test adjusted.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The plugin's MIDI LED stays lit 300 ms after the snapshot's midi_in count changes, as the standalone's
- [ ] #2 docs/plugin.md says 300 ms and points to docs/midi.md section 6.1
- [ ] #3 cargo test -p orb-plugin passes
<!-- AC:END -->
