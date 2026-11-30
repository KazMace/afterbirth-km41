---
id: TASK-335
title: 'Engine: a 303 tone above about 36 indexes past the pitch table'
status: To Do
assignee:
  - '@agent-complex'
created_date: '2026-11-30T10:00:00Z'
labels:
  - engine
milestone: m-5
dependencies: []
references:
  - crates/orb-engine/src/tb303.rs
  - crates/orb-engine/src/tables/mod.rs
  - docs/original_bugs.md
  - task-319
priority: medium
type: bug
ordinal: 306700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: task-319's format review (2026-11-30, read from the code, not run) found that a 303 step with a large tone can index past the pitch table. In crates/orb-engine/src/tb303.rs (about lines 443-496):
- the note-on computes semis = note + 12*up - 12*down (0x10023E61);
- the pitch is ((tune + semis) * 64 + 3072) * 16;
- the phase increment is PITCH[pitch >> 4], from a table of 6144 entries (tables/mod.rs:42).
Once tune + semis reaches about 48 (a tone of about 36 or more), the index passes the end. The original reads past its table; orb's indexing would panic. Inputs that could cause it:
- a crafted .rbs: the load copies the tone byte unchanged (sub_434309; load.rs:340);
- the clipboard: version 1 takes "note": 200. task-319 closes that path.
No song in the corpus or in ~/rb-songs has a tone above 12.

What to do:
- Reproduce it with a test: a song or engine call with tone 200, plus tune and up.
- Decide the behavior without a crash. Options: what the original reads past the table (the bytes after the table in ReBirth.dll, if they are known and fixed), or clamp the index, or clamp the tone at load. Prefer matching the original if that is deterministic and readable from the DLL. Otherwise clamp, and record it in docs/original_bugs.md with the addresses.
- Check the other tables indexed by song bytes for the same kind of overrun (the 808/909 step bytes, knob values above 127), and list them in the notes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A test plays a 303 step with tone 200 (with tune and up) without a panic, and the behavior is the chosen one
- [ ] #2 The choice (the original's read past the table, or a clamp) is justified with addresses in the notes and recorded in docs/original_bugs.md
- [ ] #3 Other byte-indexed tables are checked for the same kind of overrun, the result in the notes; the corpus golden test, cargo test --workspace and clippy pass
<!-- AC:END -->
