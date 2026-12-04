---
id: TASK-376
title: 'Classic skin: no crossfade on a mod change between 1.x and 2.0'
status: To Do
assignee:
  - '@agent-worker'
created_date: '2026-12-04T12:26:00Z'
labels:
  - ui
dependencies: []
references:
  - crates/orb-ui/src/app.rs
  - docs/ui_spec.md
priority: medium
type: enhancement
ordinal: 339700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the user (2026-12-04) wants the crossfade only for a skin change, View > Modern <-> View > Classic (with a 1.x or a 2.0 mod). task-368's review round added a 0.5 s fade when, in Classic, the mod changes between a 1.x and a 2.0 mod (`kit_fade`, `KitFade` in crates/orb-ui/src/app.rs, apply_theme around lines 511-539 and the draw around 1890-1941 at 40b0006; docs/ui_spec.md 27.4). That fade is to go: a mod change in Classic between a 1.x and a 2.0 mod switches at once, as a change between two 2.0 mods already does.

Keep: the Modern <-> Classic crossfade, including the whole-window fade when the panels differ in size (paint_whole, task-368) for Modern <-> 1.x Classic in both directions, and the 2.0 Modern <-> Classic fade as it is.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In View > Classic a mod change between a 1.x and a 2.0 mod (either way) switches at once, with no fade; kit_fade and its state are removed
- [ ] #2 View > Modern <-> View > Classic still crossfades, the whole window for a 1.x mod, as before
- [ ] #3 Tests (crates/orb-ui/tests/classic_1x.rs) and docs/ui_spec.md 27.4 match
- [ ] #4 The user checks it
- [ ] #5 cargo test --workspace, clippy and nightly fmt pass
<!-- AC:END -->
