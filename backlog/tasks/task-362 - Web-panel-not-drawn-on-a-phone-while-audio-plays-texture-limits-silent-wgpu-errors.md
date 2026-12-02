---
id: TASK-362
title: >-
  Web: panel not drawn on a phone while audio plays (texture limits, silent wgpu
  errors)
status: To Do
assignee:
  - '@agent-complex'
created_date: '2026-12-02T17:05:00Z'
labels:
  - ui
milestone: m-6
dependencies:
  - TASK-360
references:
  - crates/orb-ui/src/app.rs
  - crates/orb-ui/src/web.rs
  - docs/web.md
priority: high
type: bug
ordinal: 329700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: a user report relayed by the user (2026-12-02). On a real phone in Vivaldi (mobile, and in its desktop mode) the web app loads and plays, but the panel is never drawn. Audio works, so the page, the engine and the worklet run; only the drawing fails, and the page says nothing.

Suspect [G], to confirm first: the panel's part images are rasterized at the device's pixel size (crates/orb-ui/src/app.rs, the part textures), and a texture larger than the GPU's limit fails. wgpu's WebGL2 limits, and many phones' WebGPU or WebGL2, cap max_texture_dimension_2d at 2048 or 4096. A high device pixel ratio (3 to 3.5), landscape, or a desktop-mode viewport (about 980 CSS px wide) can push panel images, or the background, past that. The failed texture is a wgpu validation error that only reaches the console, so nothing draws while the audio goes on. The Android Emulator test (task-360, 1080 px wide in portrait, DPR 2.625) drew fine.

What to do:
1. Reproduce. Use the Android Emulator (`emulator -avd Medium_Phone_API_37.0 -gpu host`; Chrome and Vivaldi are installed there; adb reverse for a local server; DevTools via adb forward tcp:9222 localabstract:chrome_devtools_remote) in landscape and desktop mode, and/or a tablet-sized virtual device with a high resolution, plus Brave on the Mac with `?webgl` (task-360) in a very large window, or with an emulated high DPR. Find the largest texture the page asks for, and the device's limit. If it doesn't reproduce, report what was tried and what else could stop the drawing (for example a WebGPU adapter that renders nothing), with evidence.
2. Fix. No texture larger than the device's limit (the adapter's or device's max_texture_dimension_2d): clamp a part's raster size to the limit and draw it scaled. The native app and the plugin, whose limits are 8192 or more, must not change.
3. Make failures visible. A wgpu uncaptured error (the device's error callback) in the web page shows in the page's error box (task-360's box) with the error text, not only in the console. One box, not one per frame.
4. Report the renderer, the limit and the largest texture in orbState() (task-360 added `renderer`).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The cause is reproduced, or the attempts are recorded with evidence; docs/web.md states it
- [ ] #2 No texture exceeds the device's max_texture_dimension_2d: the panel draws in the emulator in landscape and desktop mode and on a high-resolution tablet device, and in Brave ?webgl at a large size
- [ ] #3 A wgpu uncaptured error in the web page shows once in the error box with its text
- [ ] #4 orbState() reports the texture limit and the largest texture; the native app and the plugin are unchanged (screenshots byte-identical at their default sizes)
- [ ] #5 cargo test --workspace, clippy (native and wasm32 orb-web) and nightly fmt pass
<!-- AC:END -->
