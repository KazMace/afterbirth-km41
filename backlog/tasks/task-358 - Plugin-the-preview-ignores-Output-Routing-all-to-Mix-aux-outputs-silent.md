---
id: TASK-358
title: 'Plugin: the preview ignores Output Routing (all to Mix, aux outputs silent)'
status: To Do
assignee:
  - '@agent-complex'
created_date: '2026-12-02T12:52:00Z'
labels:
  - player
  - ui
  - docs
milestone: m-7
dependencies: []
references:
  - crates/orb-plugin/src/core.rs
  - crates/orb-plugin/src/routing.rs
  - docs/plugin.md
priority: medium
type: enhancement
ordinal: 326700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why (the user, 2026-12-02): the plugin's preview (the panel's Play, docs/plugin.md 4.2, task-217) is the standalone app's pattern mode inside the plugin, a place to edit patterns. Today it follows Options > Output Routing (docs/plugin.md 13.1, task-300). A device taken out of Mix-L/R is then silent on the main output, and only its aux output carries it. Whether the preview is heard depends on the host:
- REAPER processes receives while stopped;
- an Ableton audio track fed from an aux output passes sound only with Monitor: In (the default Auto is silent unless armed);
- muted, missing or unwired aux tracks lose those devices.

So with routing set up (for example the ReBirth chain of task-351, docs/plugin.md 14.2), the preview can be partly or entirely silent.

What to do (the user's decision, 2026-12-02): the preview ignores Output Routing.
1. During the preview every device is in Mix-L/R and every drum instrument is in its machine's bus, as if every box of the Output Routing window were checked. The routing itself (the document, Shared's bits, the window, the state) is not changed.
2. During the preview every aux output (buses 1..26) is silent. Otherwise a setup that wires the aux outputs hears each routed device twice: dry in Mix, and through the DAW tracks.
3. Entry and exit are clean. A channel out of Mix freezes its level and pan smoothing (the original's quirk Q-6, docs/original_bugs.md; 0x100136B7 skipped). On entering the preview, such a channel must not glide from the stale frozen gains: decide and document how its gains start (for example snapped to the current targets), and make it deterministic. On leaving the preview, the routing applies again as it does today when a box is unchecked. A drum instrument returning to its bus, and leaving it again, follows the existing semantics of 13.1.
4. Outside the preview nothing changes: normal playback and the corpus or export renders are bit-identical to now.

Where: crates/orb-plugin/src/core.rs (the preview's entry and exit, and where the routing goes to the player each block, core.rs:637), crates/orb-plugin/src/routing.rs, and the engine's routing (Frame::block_taps, drums::render_split) only if needed. Docs: docs/plugin.md 4.2 and 13.1, and docs/plugin_usage.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 During the preview every device and drum instrument plays in Mix-L/R as with the full routing checked, and every aux output is silent; tests in crates/orb-plugin cover a routing with devices and drums unchecked
- [ ] #2 Entering and leaving the preview with channels out of Mix gives no glide from stale gains; the behavior is documented and tested
- [ ] #3 Outside the preview the output is bit-identical to before (existing routing and corpus tests pass unchanged)
- [ ] #4 docs/plugin.md 4.2 and 13.1 and docs/plugin_usage.md describe it
- [ ] #5 The user checks the preview in REAPER and Ableton with routed devices
- [ ] #6 cargo test --workspace, clippy and nightly fmt pass
<!-- AC:END -->
