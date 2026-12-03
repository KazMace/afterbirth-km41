---
id: TASK-364
title: >-
  Plugin: Output Routing Delay boxes send a separated channel's echoes to its
  own output
status: To Do
assignee:
  - '@agent-complex'
created_date: '2026-12-03T07:49:00Z'
labels:
  - player
  - ui
  - docs
milestone: m-7
dependencies: []
references:
  - crates/orb-plugin/src/routing.rs
  - crates/orb-ui/src/routing_window.rs
  - docs/plugin.md
priority: medium
type: feature
ordinal: 331700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why (the user, 2026-12-03): with a device out of Mix-L/R (Options > Output Routing, docs/plugin.md 13.1), its delay echoes stay in Mix-L/R, as ReBirth's ReWire did ([C], docs/rewire.md sections 4 and 6: the send at 0x1001364A runs for a routed channel, and the delay return at 0x10013844 goes to the master buses only). In a DAW the device is then split across two tracks: muting or processing its track leaves its echoes in the Mix. A Reddit commenter asked for per-machine outputs with the delay kept (their other ReBirth plugin calls it "Effects per Instrument").

What (the user's design, 2026-12-03):
- The Output Routing window gets a "Delay" checkbox under each of the four devices in the "To Mix-L/R" column (303-1, 303-2, 808, 909), shifted right as a sub-item of its device.
  - Tooltip, for example: "Unchecked: this channel's delay echoes go to its own output instead of Mix-L/R."
  - Adjust the window's explanatory text ("Each box is one of the plugin's outputs." and the rest) to describe the Delay boxes.
- Checked (the default): the channel's echoes go to Mix-L/R. With the device unchecked this is today's behavior, unchanged.
- Unchecked: the channel's echoes go to the device's own output (aux bus 1..4) instead of Mix-L/R. Mix-L/R then has nothing of that channel.
- The coupling:
  - checking a device checks its Delay;
  - unchecking a Delay unchecks its device;
  - unchecking a device leaves its Delay as it was;
  - checking a Delay while its device is unchecked is allowed.

  So a checked device always has a checked Delay; the reachable states are (on, on), (off, on) and (off, off).
- The engine: a channel whose echoes leave the Mix needs its own delay line, fed only by its send, returning into its own output.
  - The delay is linear, so the echoes summed over all outputs equal the single delay's, up to f32 rounding of the separate lines.
  - With every Delay checked the output must stay bit-identical to now: the corpus, export_equal, tests/outputs.rs and the routing tests are unchanged.
  - With a Delay unchecked, the Mix keeps the shared delay for the other channels.
  - The separate line uses the same delay settings, pan and feedback as the shared one, and the echo is panned as ReBirth pans the delay return.
- The preview (task-358) ignores Output Routing: all to the Mix, aux outputs silent. It ignores the Delay boxes too.
- The state: new keys default to checked, so released states and projects load and sound as before (the plugin-state rule).
- The drum outputs ("To 808"/"To 909") are unchanged: they carry raw voices, and the delay is per channel.
- Docs: docs/plugin.md 13.1 and docs/plugin_usage.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Output Routing shows a Delay checkbox under each device in To Mix-L/R, indented, with a tooltip, and the window's text describes it
- [ ] #2 Checking a device checks its Delay, unchecking a Delay unchecks its device; the states are kept in the plugin state with checked as the default, and released states load unchanged
- [ ] #3 With a device and its Delay unchecked, its echoes are on its own output and absent from Mix-L/R; the summed outputs match the shared delay within f32 rounding (test)
- [ ] #4 With every Delay checked the output is bit-identical to before (corpus, export_equal, outputs and routing tests unchanged); the preview ignores the Delay boxes
- [ ] #5 docs/plugin.md 13.1 and docs/plugin_usage.md describe it
- [ ] #6 The user reviews the window and the routing in a DAW
- [ ] #7 cargo test --workspace, clippy and nightly fmt pass
<!-- AC:END -->
