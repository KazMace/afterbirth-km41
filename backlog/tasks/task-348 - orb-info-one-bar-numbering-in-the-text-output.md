---
id: TASK-348
title: 'orb info: one bar numbering in the text output'
status: To Do
assignee:
  - '@agent-worker'
created_date: '2026-12-01T09:22:00Z'
labels:
  - cli
  - ui
milestone: m-6
dependencies: []
references:
  - crates/orb-cli/src/info.rs
priority: low
type: enhancement
ordinal: 317700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: a test agent composing from `orb help composing` (2026-12-01) found that orb info's text mixes bar conventions: "Loop: on, start bar 0, 88 bars" (counted from 0) next to "Last event: bar 87" (counted from 1). `orb info --help` documents both, but the default text reads as a contradiction. The song positions in the JSON format and ReBirth's display count bars from 1 ("9.1").

Change: print orb info's text bars as song positions counted from 1, e.g. "Loop: on, 1.1 to 89.1 (88 bars)" and "Last event: 87.x", or label each number's base explicitly. The UI's File > Info shares the code (crates/orb-cli/src/info.rs) and should agree. Keep the --json keys and their values unchanged (they are documented in orb info --help and may be read by scripts); if a 1-based key is added, add it and keep the old one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 orb info's text output and File > Info show every bar in one convention, the song positions counted from 1, or label each number's base
- [ ] #2 The --json keys and values are unchanged (a new key may be added)
- [ ] #3 orb info --help and the tests are updated; cargo test, clippy and nightly fmt pass
<!-- AC:END -->
