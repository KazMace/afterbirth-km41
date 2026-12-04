---
id: TASK-373
title: 'Standalone MIDI input: Options > MIDI Input..., device and channel, MIDI LED'
status: To Do
assignee:
  - '@agent-complex'
created_date: '2026-12-04T11:03:00Z'
labels:
  - ui
  - player
milestone: m-7
dependencies: []
references:
  - docs/midi.md
  - docs/standard_midi_mapping.md
  - docs/ui_spec.md
priority: medium
type: feature
ordinal: 337700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the first increment of MIDI input in the standalone app (OpenRB-338), split from task-188 by the user on 2026-12-04. task-194 was decided A: notes keep their ReBirth meaning (the Standard Mapping, task-182, docs/midi.md 3, docs/standard_midi_mapping.md); nothing plays live. The plugin already feeds the Standard Mapping layer from the host; this task feeds it from a MIDI port in the standalone app. Quick Mapping, recording MIDI moves and the rest stay in task-188; MIDI clock is task-184.

The user's design (2026-12-04):
- Options > MIDI Input... opens a window (standalone app only; the plugin's MIDI is the host's, so its Options menu has no such item; the web app: only if the browser's Web MIDI makes it cheap, otherwise leave the item out of the web build and say so in docs/web.md).
- A "Device" dropdown: "Any" (the default: listen to every MIDI input, including devices connected later), "None" (MIDI input off: the original's Remote MIDI Control off), then each input device by name.
- A "Channel" dropdown 1..16 (default 1): the Standard Mapping's remote channel (the original's preferences, docs/midi.md 2).
- The mapping is the Standard Mapping only (Quick Mapping later, task-188). MIDI notes follow the existing Options > Program Synth / Select Patterns mode, as in the original.
- The choice is saved in the settings file at once and restored at start.
- If the selected device disappears, the app switches to Any and shows a warning in the status bar; an error talking to the selected device (it fails to open or errors while open) also shows a status-bar warning. No panic, no modal box for these.
- The panel's MIDI LED (docs/ui_spec.md 3, drawn dark today) lights on MIDI input as in the original (find its timing in the disassembly; [C] with addresses or [G]).

Development happens on a Mac without MIDI hardware: a virtual CoreMIDI source, the IAC Driver, sendmidi/receivemidi. Pick the MIDI crate (e.g. midir) and justify it in the notes; Windows (WinMM) and Linux (ALSA) must build in CI (the Linux build may need libasound headers, which CI already has for audio). MIDI input is real-time: the callback must not block the audio thread; feed the Standard Mapping layer through the player's existing command path with timestamps as the plugin does.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Options > MIDI Input... (standalone) has a Device dropdown (Any default, None, each input device) and a Channel dropdown (1..16, default 1); the choice is saved at once and restored at start
- [ ] #2 MIDI from the chosen input drives the Standard Mapping on the chosen channel (patterns, step programming per the Program Synth / Select Patterns mode, switches, CCs), as the plugin's layer does
- [ ] #3 A selected device that disappears switches to Any with a status-bar warning; an open or read error shows a status-bar warning; no panic
- [ ] #4 The panel's MIDI LED lights on input as in the original, documented with addresses or [G]
- [ ] #5 Tests cover the device choice, the fallback to Any and the port-to-layer path without a real port; a manual check with a virtual port and sendmidi on macOS is recorded with its commands
- [ ] #6 docs/ui_spec.md and docs/midi.md describe the window and the behavior; Windows and Linux build in CI
- [ ] #7 The user checks it
- [ ] #8 cargo test --workspace, clippy and nightly fmt pass
<!-- AC:END -->
