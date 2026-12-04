---
id: TASK-374
title: 'Web: fall back to WebGL2 when WebGPU fails at start, a compatibility button'
status: To Do
assignee:
  - '@agent-complex'
created_date: '2026-12-04T11:10:00Z'
labels:
  - ui
milestone: m-6
dependencies: []
references:
  - docs/web.md
priority: high
type: bug
ordinal: 338700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: a user of the web app (2026-12-04) gets the renderer error box "Vulkan Error (format not supported) RGBA8Unorm" (the box of task-362/363, docs/web.md 7.7): their browser has a WebGPU adapter, but its Vulkan driver rejects a texture or surface format. Before the error box this was a blank page. Today the page falls back to WebGL2 only when WebGPU has no adapter (egui-wgpu's new_instance_with_webgpu_detection); a WebGPU that has an adapter but fails afterwards is not retried with WebGL2. `?webgl` (docs/web.md 7.7) forces wgpu's GL backend and is the manual workaround.

What (the user's request, 2026-12-04):
1. Automatic fallback: when WebGPU fails while the page starts (device creation, the surface configure, an uncaptured error or a lost device before or during the first frames, a short window after start to be chosen and documented), the page switches to WebGL2 by itself: it remembers the choice for this browser (localStorage, wrapped so a blocked storage does not break the page) and reloads with the GL backend, so the user gets a working page and later visits start with WebGL2. No reload loop: if WebGL2 also fails, the existing error boxes show, and a remembered choice is never retried endlessly.
2. A button in the renderer error box for errors after the start: "Try compatibility mode (WebGL)", which does the same (remember, reload with WebGL2).
3. A way back: `?webgpu` in the address clears the remembered choice (and `?webgl` keeps working as now). The About box or the debug info (docs/web.md 7.7, `gpuErrors`, the renderer name) shows which renderer is in use and whether it was chosen by the fallback.
4. If cheap, find which format/usage fails ("RGBA8Unorm": the canvas surface's format or a texture of egui-wgpu or ours, e.g. a storage or render-attachment usage the driver lacks) and whether asking for another format avoids it; record what is known in docs/web.md 7.7 with [C]/[G]. The fallback is the fix either way.

Check in Brave via the extension (the user's Brave; label it "Brave") and with the Android emulator if useful (docs/web.md 7.7 has the emulator notes: -gpu host). A WebGPU failure can be simulated with a debug switch like the existing `?debug-gpu-error` / `?debug-device-lost` (docs/web.md 7.7); use or extend those to test the fallback end to end.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A WebGPU failure during the start (simulated with a debug switch, and as far as reproducible, a real one) makes the page remember WebGL2 for this browser and reload drawing with WebGL2; no reload loop when WebGL2 fails too
- [ ] #2 The renderer error box has a Try compatibility mode (WebGL) button that does the same
- [ ] #3 ?webgpu clears the remembered choice; ?webgl works as before; the renderer in use and whether the fallback chose it are visible in the debug info
- [ ] #4 docs/web.md 7.7 describes the fallback, the switches and what is known about the RGBA8Unorm error
- [ ] #5 The user checks it
- [ ] #6 cargo test --workspace, clippy (native and wasm32 orb-web/orb-worklet) and nightly fmt pass
<!-- AC:END -->
