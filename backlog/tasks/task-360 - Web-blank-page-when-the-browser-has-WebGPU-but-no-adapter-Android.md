---
id: TASK-360
title: 'Web: blank page when the browser has WebGPU but no adapter (Android)'
status: To Do
assignee:
  - '@agent-complex'
created_date: '2026-12-02T16:16:00Z'
labels:
  - ui
milestone: m-6
dependencies: []
references:
  - crates/orb-ui/src/web.rs
  - docs/web.md
priority: high
type: bug
ordinal: 328700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the user's first Android test (2026-12-02, the Android Emulator, Medium Phone API 37, arm64, Chrome 145) shows a blank page after the loading boxes. Chrome's console (read over DevTools, adb forward tcp:9222 localabstract:chrome_devtools_remote) says only "No available adapters." navigator.gpu exists there, WebGL2 is available, and requestAdapter() gives no adapter.

Cause [G]: the web page starts eframe 0.37 with eframe::WebOptions::default() (crates/orb-ui/src/web.rs ~1124), so egui-wgpu picks wgpu's WebGPU backend whenever navigator.gpu exists. When the browser exposes navigator.gpu but has no adapter (an emulator, blocklisted GPUs, older Android drivers, some Linux desktops), there is no fallback to WebGL2, although the build has wgpu's webgl feature. The page shows nothing and no error.

What to do:
- Confirm the cause in the emulator, and record it in docs/web.md.
- Before starting eframe, check for a WebGPU adapter (navigator.gpu.requestAdapter()). Without one, start eframe with WebGL2 (wgpu's GL backend, e.g. the WebOptions wgpu setup's backends limited to GL). Keep WebGPU where an adapter exists. Alternatively use wgpu's own detection helper, if the pinned versions have one that works.
- If neither works, show the page's error box with a clear message, never a blank page.
- Check the result in the emulator's Chrome (the panel draws, the audio plays after a tap) and in Brave on the Mac (still WebGPU, unchanged).
- The page must look the same with WebGL2: compare a screenshot against WebGPU.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Without a WebGPU adapter the page falls back to WebGL2 and draws the panel; in the Android Emulator's Chrome the app loads, draws and plays
- [ ] #2 With a WebGPU adapter (Brave on the Mac) nothing changes
- [ ] #3 If no renderer can start, the page shows its error box with a message, not a blank page
- [ ] #4 docs/web.md records the cause and the fallback
- [ ] #5 cargo test --workspace, clippy (native and wasm32 orb-web) and nightly fmt pass
<!-- AC:END -->
