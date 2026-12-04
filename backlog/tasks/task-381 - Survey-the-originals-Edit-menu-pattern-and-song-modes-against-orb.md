---
id: TASK-381
title: Survey the original's Edit menu (pattern and song modes) against orb
status: To Do
assignee:
  - '@agent-complex'
created_date: '2026-12-04T17:05:00Z'
labels:
  - re
  - ui
  - docs
dependencies: []
references:
  - docs/ui_spec.md
  - crates/orb-ui/src/app.rs
priority: medium
type: spike
ordinal: 342700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: orb's Edit menu grew piecemeal (its own Cut/Copy/Paste/Duplicate Pattern and a one-level Undo, docs/ui_spec.md section 18; the two Initialize commands of task-306; the pattern editors). What the original's Edit menu items do was read only for song mode's Initialize commands (docs/ui_spec.md, "The Edit menu in song mode [C]"). The user wants a full survey of the original's Edit menu in both pattern mode and song mode, compared with orb, to see what is missing, what matches exactly and what differs.

Scope: every item of Rebirth.exe's Edit menu (resource SMNU 128; command ids 301.. and up), in pattern mode and in song mode: its name in each mode, when it is enabled (the menu update sub_42BC83), what it does (the command handler sub_42C204 and what it calls: song messages to ReBirth.dll, the clipboard format, which device/pattern/section it acts on, focus rules), its shortcut, and any dialog. Read the disassembly (IDA copies only); the test machine's screenshots docs/test_machine/menu_edit.png and menu_edit_song.png show the menus.

Then compare with orb (standalone app, plugin, web app): orb-ui's Edit menu and its commands (crates/orb-ui, crates/orb-player, orb-engine's song messages).

Output: a new section in docs/ui_spec.md (the original's Edit menu, [C] facts with addresses) with a table: item, mode, original behavior, orb status (exact / different: how / missing / orb-only). For each missing or different item, a follow-up task (labels, a description an agent can act on alone, no milestone, To Do, unassigned) — or, where whether to match the original is a choice, a Decide task for @pingw33n with options and a recommendation. A new defect of the original goes into docs/original_bugs.md too.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every item of the original's Edit menu is listed for pattern mode and song mode with its name, enable rule, shortcut and behavior, each [C] with addresses checked against the disassembly
- [ ] #2 docs/ui_spec.md has the survey section and a comparison table with orb's status per item (exact / different / missing / orb-only), covering the standalone app, the plugin and the web app
- [ ] #3 Each missing or different item has a follow-up task or a Decide task for @pingw33n, referenced from the table
- [ ] #4 No code changes; no IDA database saved
<!-- AC:END -->
