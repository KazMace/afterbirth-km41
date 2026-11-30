---
id: TASK-341
title: 'engine: song-file bytes above their range panic in table lookups'
status: To Do
assignee:
  - '@agent-complex'
created_date: '2026-11-30T12:30:00Z'
updated_date: '2026-11-30T12:41:00Z'
labels:
  - engine
  - re
milestone: m-5
dependencies:
  - TASK-340
references:
  - docs/original_bugs.md
  - task-335
  - crates/orb-engine/src/tr808.rs
  - crates/orb-engine/src/tr909.rs
  - crates/orb-engine/src/frame/mod.rs
  - crates/orb-engine/src/tb303.rs
priority: low
type: bug
ordinal: 310700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: a crafted .rbs whose pattern-mode chunk bytes are above their range (a knob of 128..255, a pattern number of 32..255) makes orb panic in a table lookup, found by task-335's probe (see its notes for every site, its address in the DLL and what the original reads). The original reads past its tables with no bound. task-335 fixed only the 303 pitch and tune reads.

The panicking sites in crates/orb-engine: tb303.rs pattern(), interpolate() and process_vintage() (resonance); tr808.rs pattern(), TR808_TONE, TR808_DECAY, TR808_SD_SAMPLE; tr909.rs pattern(), TR909_BD_ATTACK, dt(), TR909_SD_SAMPLE; frame/mod.rs the mixer's PAN[level][pan], T[send], T[level], T[master].

What to do: apply the rule the Decide task picks (clamp, or model the original's read where orb knows the memory and zeros elsewhere). Re-read each site's instruction in the disassembly (addresses in docs/original_bugs.md and the notes), add a test that renders a song with each such byte at 128 and 255 without a panic, and record each in docs/original_bugs.md (one entry per device or one shared entry) and its home document. The pattern number past 31 may go with task-337's object model if that task is not done yet.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A test renders a song with each listed byte at 128 and at 255 without a panic, with the behavior task-340 picks
- [ ] #2 Each site's original read is re-read in the disassembly and recorded with addresses in docs/original_bugs.md and its home document
- [ ] #3 The corpus golden test, cargo test --workspace and clippy pass
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-11-30, from task-335's review: also check the 808 and 909 tom tune index (tom_step[tune & 127] in tr808.rs and tr909.rs). orb masks the index, so it cannot panic, but whether the original masks it too or reads past the table is not checked. Treat it like the other sites under task-340's decision.
<!-- SECTION:NOTES:END -->
