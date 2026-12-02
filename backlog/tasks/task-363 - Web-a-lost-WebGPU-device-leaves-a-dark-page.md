---
id: TASK-363
title: 'Web: a lost WebGPU device leaves a dark page'
status: To Do
assignee:
  - '@agent-complex'
created_date: '2026-12-02T17:21:00Z'
labels:
  - ui
milestone: m-6
dependencies: []
references:
  - docs/web.md
  - crates/orb-ui/src/web.rs
  - crates/orb-web/index.html
priority: medium
type: bug
ordinal: 330700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the web page (crates/orb-ui/src/web.rs, crates/orb-web/index.html) draws with eframe 0.37 on wgpu 30, WebGPU where the browser has an adapter, else WebGL2 (docs/web.md section 7.7, task-360). task-360 made a lost WebGL context show the page's error box (index.html listens for webglcontextlost on #orb-canvas), because neither wgpu's GL backend nor eframe recovers one and the canvas stays empty. A lost WebGPU device (GPUDevice.lost resolves: a GPU process crash, a driver reset, the browser reclaiming the device) is not handled: egui-wgpu owns the device (eframe's WebPainterWgpu, RenderState), nothing in eframe 0.37 or egui-wgpu 0.37 reacts to the loss, and the page is left dark with no message.

What to do:
- Find how the page can learn of the loss: the wgpu device's lost callback (wgpu::Device::set_device_lost_callback on the RenderState's device, reachable from eframe's CreationContext.wgpu_render_state) or GPUDevice.lost on the web, and whether eframe 0.37 exposes what is needed.
- On a lost device, show the page's error box (web.rs show_error_box or index.html's showError) with a message like the context-lost one ("The browser lost the page's graphics ... Reload the page to start again."), and remove the loading screen if it is up. A device destroyed by the page itself on unload must not show the box.
- Check it in Brave on the Mac (WebGPU): force a loss (e.g. device.destroy() from the console through a test hook, or chrome://gpucrash) and see the box; and check that the normal page is unchanged.
- Record the result in docs/web.md section 7.7.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A lost WebGPU device shows the page's error box with a message and a Reload button, not a dark page
- [ ] #2 Leaving or reloading the page shows no box
- [ ] #3 Checked in Brave on the Mac with a forced device loss; the normal page is unchanged
- [ ] #4 docs/web.md section 7.7 records how the loss is detected
<!-- AC:END -->
