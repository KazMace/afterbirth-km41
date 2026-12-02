---
id: TASK-359
title: 'UI: a slow resize falls back to previews after BEHIND_S (CI failure)'
status: To Do
assignee:
  - '@agent-complex'
created_date: '2026-12-02T14:56:00Z'
labels:
  - ui
milestone: m-7
dependencies: []
references:
  - crates/orb-ui/src/app.rs
  - crates/orb-plugin/tests/frame_time.rs
priority: high
type: bug
ordinal: 327700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the CI run 46906170096 on 43f968b (2026-12-02) failed on ubuntu-latest in crates/orb-plugin/tests/frame_time.rs:333, a_host_resize_never_draws_coarser_after_it_stops (task-351): "instrument: frame 138 after the stop draws coarser images". It passed on macOS and Windows in the same run, and locally.

The sequence of drawn pixel totals after the stop grows as the exact sizes arrive (620088 ... 2864335), then drops at frame 138. The likely cause [G]: the resize-settled path in crates/orb-ui/src/app.rs (line ~1251) keeps the old textures only while `now - until < BEHIND_S` (2.0 s, a wall-clock limit). On a slow machine (the CI runner rasterizing the instrument's 427 parts on a background thread), the window expires before every exact size is rasterized, and the remaining parts fall back to the first-open previews: the blurry swap the user reported in task-351, back on slow machines.

What to do:
- Remove the time cliff. After a resize settles, a part keeps drawing its old texture, scaled, until its exact size is in the cache, however long that takes. No preview after a resize, ever. If a bound is needed (a part whose old texture is gone), use a non-time condition, and document it.
- Confirm the cause first (reproduce it, for example by slowing the background rasterization in a test build, or by running the test under load) and record it in the notes.
- The test must be deterministic: it must not depend on wall-clock speed. Make it fail on the old code with a slowed rasterization, and pass on the new one.
- Keep everything else from task-351: no preview or placeholder after a resize, the reopen fully painted in one frame, the web build unchanged (the cache is native only).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After a resize settles, parts keep their old scaled textures until their exact sizes are rasterized, with no wall-clock limit; no preview appears even when rasterization is slow (test with a slowed rasterizer)
- [ ] #2 a_host_resize_never_draws_coarser_after_it_stops is deterministic and passes on all CI platforms
- [ ] #3 cargo test --workspace, clippy (native and wasm32 orb-web) and nightly fmt pass
<!-- AC:END -->
