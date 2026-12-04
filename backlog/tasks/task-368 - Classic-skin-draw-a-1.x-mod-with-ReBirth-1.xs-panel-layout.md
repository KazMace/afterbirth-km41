---
id: TASK-368
title: 'Classic skin: draw a 1.x mod with ReBirth 1.x''s panel layout'
status: To Do
assignee:
  - '@agent-complex'
created_date: '2026-12-03T12:02:00Z'
updated_date: '2026-12-04T08:25:00Z'
labels:
  - ui
  - re
  - rbm
dependencies:
  - TASK-367
references:
  - docs/rbm.md
priority: low
type: feature
ordinal: 335700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the user (2026-12-03) wants a 1.x mod drawn in the classic skin as ReBirth 1.x drew it. A 1.x mod is detected by the prefix "(1.x)" in its name. Its panel bitmaps were made for 1.x's layout, which differs from 2.0's. Not scheduled: the user asked to file this without a milestone. Blocked by task-367 (the user provides the IDA database of ReBirth 1.5's executable).

Reference: the user's screenshot of ReBirth 1.x is kept outside git at ida/ref/rebirth-1x-panel.png, in the local, untracked ida/ folder. Differences from 2.0 visible in it, to be confirmed in the 1.5 disassembly:
- There is no 909: only 303-1, 303-2 and the 808, and the mixer has three channels.
- There is no compressor: no COMP section in the effects column, no COMP switches on the channels and no master COMP.
- The distortion has only AMOUNT (no SHAPE).
- There is no shuffle: no SHUFFLE knob in the transport and no shuffle buttons in the pattern sections.
- The 808 section picks its instrument with a rotary selector (AC..CH). There is no mod or kit display box.
- The effects column is ordered MASTER, PCF, DELAY, DIST.
- The transport has MIDI and Sync LEDs, Tempo, the Pattern/Song mode switch, Bar, and Loop Start/Length. The logo reads ReBirth RB-338 with four round lights.
- Other elements sit in different places, and the overall size differs.

What to do:
- Recover 1.x's panel layout (element positions, the bitmap regions taken from a mod, and which controls exist) from the 1.5 executable's database. Record it in docs/ with addresses, [C]/[G], as for 2.0's classic panel (milestone m-8, the classic skin).
- Draw a "(1.x)" mod in the classic skin with that layout. Controls that 1.x lacks are not drawn.
- Decide (Decide: task for the user if not obvious) how the missing features behave while such a mod is shown: the 909 and the compressor still play from the song or are hidden only, and how the user gets at them.
- The modern skin and 2.0 mods are unchanged.
- The user checks it with their 1.x mods.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 1.x's panel layout is recovered from the 1.5 executable and documented with addresses
- [ ] #2 A mod named with the (1.x) prefix is drawn in the classic skin with 1.x's layout, without the 909, the compressor and the other controls 1.x lacks
- [ ] #3 The behavior of the missing features while a 1.x mod is shown is decided and implemented
- [ ] #4 2.0 mods and the modern skin are unchanged
- [ ] #5 The user checks it with their 1.x mods
- [ ] #6 cargo test --workspace, clippy and nightly fmt pass
- [ ] #7 "(1.x) Standard ReBirth.rbm" is built by an orb command from the 1.5 exe (byte-for-byte reproducible), recrypted, written to ~/rb-mods/mods/ and listed in tests/refs/thirdparty_mods.json
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added on 2026-12-04, when the user started the task:
- The ReBirth 1.5 database is ~/rebirth_1.5/ReBirth_1.5.exe.i64, with ReBirth_1.5.exe next to it, outside the repository. Open a copy read-only and never save it. No test may need the 1.5 exe: the CD image (ORB_CD_ISO) has only 2.01.
- Deliver "(1.x) Standard ReBirth.rbm": ReBirth 1.5's own standard look as a 1.x mod. It holds the 1.5 exe's panel graphics and those of its drum samples that differ from Standard.rbm (assets/Standard.rbm, the 2.01 kit), in the form the user's 1.x mods have.
  - Build it with an orb command from the 1.5 exe, like `orb mod pack-standard`, reproducible byte for byte.
  - Recrypt it as orb loads mods, and write it to ~/rb-mods/mods/. That is the only file the task writes there: never change, delete or commit anything else in ~/rb-mods.
  - Add it to tests/refs/thirdparty_mods.json, as the mods without an original are (task-311).
- The user reviews the result in the app.
<!-- SECTION:NOTES:END -->
