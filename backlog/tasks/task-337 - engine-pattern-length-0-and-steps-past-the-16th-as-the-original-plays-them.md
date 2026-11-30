---
id: TASK-337
title: 'engine: pattern length 0 and steps past the 16th as the original plays them'
status: To Do
assignee:
  - '@agent-complex'
created_date: '2026-11-30T11:59:00Z'
updated_date: '2026-11-30T12:12:00Z'
labels:
  - engine
  - re
milestone: m-5
dependencies:
  - TASK-339
references:
  - docs/song_load.md
  - docs/original_bugs.md
priority: low
type: bug
ordinal: 307700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the original's 303, 808 and 909 step functions do not bound the pattern length or the step (docs/song_load.md 4.6 "The pattern length", docs/original_bugs.md OB-27, found in task-319). A file can hold a length of 0..255 (the exe copies the header unchanged: sub_434202, sub_432E6E, sub_43363E).

- Length 0: the step position is (t - base) mod (48*len) by an unsigned div (303 0x10025423 in sub_100253A0, 808 0x10027713 in sub_10027690, 909 0x1002AB49 in sub_1002AAC0), so the original raises a divide error on every call of the step function, before the bar-line latch, so the device never leaves the pattern; the render call faults as the PCF's does (OB-6, SafeSoundCallback 0x1001AE40) and the export repeats a stale buffer (OB-8) [G: the effect, by analogy with OB-6]. orb instead returns from the step (tb303.rs, tr808.rs, tr909.rs: `if period == 0 { return; }`): that device is silent and the rest of the song plays.
- Length 17..255: the original reads step s at pattern + 2 + 6s (303) or + 12s (drums), i.e. the following pattern's header and steps shifted by two bytes, and past pattern 31 the device's live parameter block (303 +0xC7C, 808 +0x1890, 909 +0x1891) and beyond. orb reads zeros there (`p.get(at + i).copied().unwrap_or(0)` on a slice of one pattern): on a drum no hit, but on the 303 a zero step has rest = 0, so orb plays note 0 (a C) with the gate open, no accent and no slide (`note_on_semis`, tb303.rs). orb's 303 must change to match the original too, not only the drums.

What to do: model both as the original does. For length 0, a fault like frame::Fault::PcfZeroLength (the render call ends; Engine::fault records it; the CLI warns). For steps past 16, read the bytes after the pattern from the device's pattern array and live block laid out as the DLL's object (what to read past the live block, where the object's content is not known, is task-339, a Decide task this one depends on). Confirm on the test machine with rbhost: diag songs with a 303, an 808 and a 909 pattern of length 0 and of length 20 and 255 (the next pattern holding known steps), then add them to the corpus. Update docs/song_load.md 4.6, OB-27 and docs/song_json.md section 3 ("A pattern", the length text) to the new behavior.

No corpus song and no song of the user's third-party collection plays such a pattern (love_sees_no_colour.rbs holds 909 D2/D3 of length 32 but never selects them), so nothing changes for the existing renders.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A pattern of length 0 on the 303, 808 or 909 faults like the original (the render call ends, recorded as a fault), checked against rbhost renders of new diag songs
- [ ] #2 A step past the 16th reads the bytes after its pattern as the DLL does, checked against rbhost renders of diag songs with lengths 20 and 255
- [ ] #3 The new diag songs are in the corpus and the corpus is equal
- [ ] #4 docs/song_load.md 4.6, docs/original_bugs.md OB-27 and docs/song_json.md describe the new behavior
<!-- AC:END -->
