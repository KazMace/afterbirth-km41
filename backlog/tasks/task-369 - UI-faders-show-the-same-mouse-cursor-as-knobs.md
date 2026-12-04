---
id: TASK-369
title: 'UI: faders show the same mouse cursor as knobs'
status: To Do
assignee:
  - '@agent-worker'
created_date: '2026-12-04T08:39:00Z'
labels:
  - ui
dependencies: []
references:
  - crates/orb-ui/src/controller.rs
priority: medium
type: enhancement
ordinal: 336700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the user (2026-12-04) wants the mouse cursor over a fader to be the same as over a knob. A knob shows the vertical-resize cursor (egui CursorIcon::ResizeVertical) while hovered or held (crates/orb-ui/src/controller.rs, fn knob, about line 170). A fader (fn fader, about line 199) sets no cursor, so it shows the default arrow.

What: fn fader sets the same cursor as fn knob, under the same condition (hovered or pointer down on it), so every fader in every place that draws the panel's controls shows it: the modern and classic skins, the mixer's channel faders, the master fader, the PCF sliders, the standalone app, the plugin editors (instrument and the effect plugins) and the web app. Nothing else changes: no change to fader behavior, hit areas or other controls' cursors.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Hovering or dragging any fader shows the vertical-resize cursor, as a knob does, in both skins, the standalone app, the plugin editors (instrument and effects) and the web app
- [ ] #2 Fader behavior, hit areas and every other control's cursor are unchanged
- [ ] #3 The user checks it
- [ ] #4 cargo test --workspace, clippy and nightly fmt pass
<!-- AC:END -->
